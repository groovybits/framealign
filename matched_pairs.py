# SPDX-License-Identifier: LGPL-2.1-or-later
"""Disk-backed reader for framealign/1 file-matcher reports.

The database is temporary. Iterate pairs() or gaps(side) while the reader is
open. Timestamps are observed microseconds, or None when unavailable. An
output-limited report remains partial; omitted pairs are never inferred.
"""
import json
import sqlite3
import tempfile
from pathlib import Path


class _JSON:
    """Parse one JSON value at a time, bounding scalar size and nesting."""
    def __init__(self, stream, emit):
        self.stream, self.emit, self.c = stream, emit, ''
        self.next()

    def next(self):
        self.c = self.stream.read(1)

    def ws(self):
        while self.c and self.c in ' \t\r\n':
            self.next()

    def scalar(self):
        s = ''
        if self.c == '"':
            s = self.c
            self.next()
            escaped = False
            while self.c:
                c = self.c
                s += c
                self.next()
                if len(s) > 4096:
                    raise ValueError('JSON scalar too long')
                if c == '"' and not escaped:
                    break
                if c == '\\' and not escaped:
                    escaped = True
                else:
                    escaped = False
            else:
                raise ValueError('unterminated string')
        else:
            while self.c and self.c not in ' \t\r\n,]}:':
                s += self.c
                self.next()
                if len(s) > 4096:
                    raise ValueError('JSON scalar too long')
        try:
            return json.loads(s, parse_constant=lambda _: (_ for _ in ()).throw(ValueError('invalid constant')))
        except (ValueError, TypeError) as exc:
            raise ValueError('invalid JSON scalar') from exc

    def value(self, path=()):
        self.ws()
        if len(path) > 32:
            raise ValueError('JSON nesting too deep')
        if self.c in ('{', '['):
            obj = self.c == '{'
            self.emit(path, 'object' if obj else 'array', None)
            self.next()
            self.ws()
            end = '}' if obj else ']'
            i = 0
            if self.c != end:
                while True:
                    self.ws()
                    if obj:
                        if self.c != '"':
                            raise ValueError('expected object key')
                        key = self.scalar()
                        self.ws()
                        if self.c != ':':
                            raise ValueError('expected colon')
                        self.next()
                    else:
                        key = i
                    self.value(path + (key,))
                    i += 1
                    self.ws()
                    if self.c == end:
                        break
                    if self.c != ',':
                        raise ValueError('expected comma')
                    self.next()
            self.next()
            self.emit(path, 'end', i)
        else:
            self.emit(path, 'scalar', self.scalar())


def _int(value, minimum=0):
    if type(value) is not int or not minimum <= value <= 2**63 - 1:
        raise ValueError('invalid integer in matcher report')
    return value


class MatchedPairs:
    def __init__(self, report):
        self.tmp = tempfile.TemporaryDirectory(prefix='framealign-pairs-')
        try:
            self.db = sqlite3.connect(str(Path(self.tmp.name) / 'pairs.sqlite'))
            self.db.executescript('''
                PRAGMA temp_store=FILE;
                CREATE TABLE pairs (n INTEGER PRIMARY KEY, l INTEGER, r INTEGER, distance INTEGER);
                CREATE TABLE pts (side INTEGER, n INTEGER, value INTEGER, PRIMARY KEY(side,n));
                CREATE TABLE gaps (side INTEGER, n INTEGER, reason TEXT, PRIMARY KEY(side,n));
            ''')
            self.meta, self.seen, self.timing = {}, set(), {}
            with open(report, encoding='utf-8') as stream:
                parser = _JSON(stream, self._emit)
                parser.value()
                parser.ws()
                if parser.c:
                    raise ValueError('trailing JSON')
            self._validate()
            self.db.commit()
        except Exception:
            self.close()
            raise

    def _emit(self, path, kind, value):
        if len(path) == 1 and kind != 'end':
            if path[0] in self.seen:
                raise ValueError('duplicate report field')
            self.seen.add(path[0])
        if len(path) == 1 and path[0] in ('format', 'status', 'left_count', 'right_count', 'matched_count'):
            if kind != 'scalar':
                raise ValueError('invalid report field')
            self.meta[path[0]] = value
        if path in (('pairs',), ('left_gaps',), ('right_gaps',)) and kind not in ('array', 'end'):
            raise ValueError('expected report array')
        if len(path) == 2 and path[0] in ('pairs', 'left_gaps', 'right_gaps'):
            if kind == 'array':
                self.row = []
            elif kind == 'end':
                key, n = path
                if key == 'pairs':
                    if len(self.row) != 3:
                        raise ValueError('invalid pair')
                    self.db.execute('INSERT INTO pairs VALUES (?,?,?,?)', (n, *[_int(v) for v in self.row]))
                else:
                    if len(self.row) != 2 or self.row[1] not in ('flat', 'distant', 'ambiguous', 'conflict'):
                        raise ValueError('invalid gap')
                    self.db.execute('INSERT INTO gaps VALUES (?,?,?)', (key == 'right_gaps', _int(self.row[0]), self.row[1]))
            else:
                raise ValueError('invalid report row')
        if len(path) == 3 and path[0] in ('pairs', 'left_gaps', 'right_gaps'):
            if kind != 'scalar':
                raise ValueError('invalid report row')
            self.row.append(value)
            if len(self.row) > 3:
                raise ValueError('invalid report row')
        if len(path) == 2 and path[0] in ('left_timing', 'right_timing') and path[1] == 'pts_us':
            side = path[0] == 'right_timing'
            if side in self.timing and kind != 'end':
                raise ValueError('duplicate timestamps')
            if kind == 'array':
                self.timing[side] = True
            elif kind == 'scalar' and value is None:
                self.timing[side] = False
            elif kind != 'end':
                raise ValueError('invalid timestamps')
        if len(path) == 3 and path[0] in ('left_timing', 'right_timing') and path[1] == 'pts_us':
            if kind != 'scalar':
                raise ValueError('invalid timestamp')
            self.db.execute('INSERT INTO pts VALUES (?,?,?)', (path[0] == 'right_timing', path[2], _int(value, -(2**63))))
        if len(path) == 2 and path[0] == 'pair_output' and path[1] in ('limit', 'available', 'emitted', 'omitted'):
            if kind != 'scalar' or path[1] in self.meta:
                raise ValueError('invalid pair output')
            self.meta[path[1]] = _int(value)

    def _validate(self):
        m = self.meta
        if not {'format', 'status', 'left_count', 'right_count', 'matched_count', 'pairs', 'left_gaps', 'right_gaps', 'left_timing', 'right_timing'} <= self.seen or m.get('format') != 'framealign/1' or m.get('status') not in ('complete', 'partial', 'unresolved') or len(self.timing) != 2:
            raise ValueError('not a framealign/1 matcher report')
        left, right, count = (_int(m[k]) for k in ('left_count', 'right_count', 'matched_count'))
        actual = self.db.execute('SELECT count(*) FROM pairs').fetchone()[0]
        if actual != count:
            raise ValueError('inconsistent matched count')
        if 'pair_output' in self.seen:
            if not all(k in m for k in ('limit', 'available', 'emitted', 'omitted')) or m['limit'] == 0 or m['emitted'] != count or m['available'] != count + m['omitted'] or count != min(m['limit'], m['available']):
                raise ValueError('inconsistent pair output')
        else:
            m.update(available=count, emitted=count, omitted=0)
        for side, size in enumerate((left, right)):
            if self.timing[bool(side)] and self.db.execute('SELECT count(*) FROM pts WHERE side=?', (side,)).fetchone()[0] != size:
                raise ValueError('timestamp count mismatch')
            column = 'l' if side == 0 else 'r'
            if self.db.execute(f'SELECT 1 FROM pairs WHERE {column} >= ? OR distance > 64 LIMIT 1', (size,)).fetchone() or self.db.execute('SELECT 1 FROM gaps WHERE side=? AND n>=? LIMIT 1', (side, size)).fetchone():
                raise ValueError('frame index out of range')
            if self.db.execute(f'SELECT 1 FROM gaps JOIN pairs ON gaps.n=pairs.{column} WHERE gaps.side=? LIMIT 1', (side,)).fetchone():
                raise ValueError('matched frame marked as gap')
        if self.db.execute('SELECT 1 FROM pairs a JOIN pairs b ON b.n=a.n+1 WHERE b.l<a.l OR b.r<a.r OR (b.l=a.l AND b.r=a.r) LIMIT 1').fetchone():
            raise ValueError('unordered pairs')

    def pairs(self):
        """Yield (left index, right index, distance, left pts_us, right pts_us)."""
        yield from self.db.execute('''SELECT p.l,p.r,p.distance,l.value,r.value FROM pairs p
            LEFT JOIN pts l ON l.side=0 AND l.n=p.l LEFT JOIN pts r ON r.side=1 AND r.n=p.r ORDER BY p.n''')

    def gaps(self, side):
        if side not in ('left', 'right'):
            raise ValueError('side must be left or right')
        yield from self.db.execute('SELECT n,reason FROM gaps WHERE side=? ORDER BY n', (side == 'right',))

    def close(self):
        if hasattr(self, 'db'):
            self.db.close()
        self.tmp.cleanup()

    def __enter__(self):
        return self

    def __exit__(self, *args):
        self.close()


def decoded_pairs(mapping, left_path, right_path, width, height, ffmpeg='ffmpeg'):
    """Yield (mapping row, left RGB24 bytes, right RGB24 bytes), sequentially.

    Output is scaled to the caller's explicit dimensions. At most one picture per
    input is retained; omitted matches and gaps are never paired. This does not
    establish that the supplied media are the files used to create the report.
    """
    import subprocess

    if type(width) is not int or type(height) is not int or not (1 <= width <= 8192 and 1 <= height <= 8192) or width * height * 3 > 64 * 1024 * 1024:
        raise ValueError('invalid output dimensions')
    size = width * height * 3
    processes = []
    try:
        for path in (left_path, right_path):
            processes.append(subprocess.Popen(
                [ffmpeg, '-v', 'error', '-nostdin', '-i', str(path), '-map', '0:v:0',
                 '-vf', f'scale={width}:{height}', '-fps_mode', 'passthrough', '-f', 'rawvideo', '-pix_fmt', 'rgb24', 'pipe:1'],
                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL))
        indices, frames = [-1, -1], [None, None]
        for row in mapping.pairs():
            for side, target in enumerate(row[:2]):
                while indices[side] < target:
                    chunks, remaining = [], size
                    while remaining:
                        chunk = processes[side].stdout.read(remaining)
                        if not chunk:
                            raise ValueError('media ended before matched frame')
                        chunks.append(chunk)
                        remaining -= len(chunk)
                    frames[side] = b''.join(chunks)
                    indices[side] += 1
            yield row, frames[0], frames[1]
    finally:
        for process in processes:
            process.stdout.close()
            if process.poll() is None:
                process.terminate()
            process.wait()
