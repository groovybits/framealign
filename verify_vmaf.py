#!/usr/bin/env python3
# SPDX-License-Identifier: LGPL-2.1-or-later
"""Offline checks for --vmaf. Use the paired tools and stock FFmpeg with libx264."""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile


def check(ok, message):
    if not ok:
        raise RuntimeError(message)


def check_counts(report):
    validate = runpy.run_path(str(Path(__file__).with_name('vmaf_cli.py')))['validate']
    pairs = report['alignment']['pairs']
    prefix = '[Parsed_framealign_0 @ 0x1] '
    log = prefix + 'framealign reference_count=16 candidate_count=15 matched=15 scope=plan\n'
    lines = [f'{prefix}pair={i} reference={a} candidate={b} distance={d} stage=dispatch\n'
             for i, (a, b, d) in enumerate(pairs)]
    progress = b'frame=15\ndup_frames=0\ndrop_frames=0\nprogress=end\n'
    complete = (log + ''.join(lines)).encode()
    validate(copy.deepcopy(report), (16, 15), complete, progress)
    earlier = progress.replace(b'end', b'continue')
    validate(copy.deepcopy(report), (16, 15), complete, earlier + progress)
    for name, row, trace, end in (
        ('interrupted', report, complete, earlier),
        ('stale counters', report, complete, earlier + b'progress=end\n'),
        ('missing final drops', report, complete, earlier + b'frame=15\nprogress=end\n'),
        ('truncated final line', report, complete, progress.rstrip()),
        ('data after completion', report, complete, progress + b'frame=15\n'),
        ('duplicate final count', report, complete, b'frame=13\n' + progress),
        ('incomplete sink', report, complete, progress.replace(b'frame=15', b'frame=14')),
        ('missing pair', report, (log + ''.join(lines[:-1])).encode(), progress),
        ('duplicate pair', report, complete.replace(b'pair=1 ', b'pair=0 '), progress),
        ('bad order', report, complete.replace(b'reference=1 ', b'reference=0 '), progress),
        ('missing metric row', dict(report, frames=report['frames'][:-1]), complete, progress),
    ):
        try:
            validate(copy.deepcopy(row), (16, 15), trace, end)
        except ValueError:
            continue
        raise RuntimeError(f'Accepted {name}')


def check_cli(binary, folder):
    def run(*args, success=True, **variables):
        result = subprocess.run([binary, *args], cwd=folder, timeout=240, capture_output=True,
                                env={**os.environ, **variables, 'TMPDIR': str(folder)})
        check((result.returncode == 0) == success, (args, result.stderr[-500:]))
        if not success:
            check(not result.stdout and b'Traceback' not in result.stderr, args)
        return result

    def clip(name, src, vf, count=16):
        vf += ',setparams=range=tv:color_primaries=bt709:color_trc=bt709:colorspace=bt709'
        subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-n', '-f', 'lavfi', '-i',
                        f'{src}=s=1920x1080:r=24', '-vf', vf, '-frames:v', str(count),
                        '-pix_fmt', 'yuv420p', '-c:v', 'libx264',
                        '-preset', 'ultrafast', '-threads', '2', name],
                       cwd=folder, timeout=45, check=True)

    check(b'--vmaf' in run('--help').stdout, 'Missing mode in usage')
    check(b'FRAMEALIGN_VMAF_MODEL' in run('--vmaf', '--help').stdout, 'Missing model help')
    clip('a.mp4', 'testsrc2', 'null')
    clip('b.mp4', 'testsrc2', "select='not(eq(n,7))',setpts=N/(24*TB)", 15)
    clip('black.mp4', 'color', 'null')
    clip('long.mp4', 'color', 'null', 65)
    out = folder / 'scores.json'
    run('--vmaf', '-o', out, 'a.mp4', 'b.mp4')
    original = out.read_bytes()
    report = json.loads(original)
    positions = [row[:2] for row in report['alignment']['pairs']]
    check(positions == [[i + int(i >= 7), i] for i in range(15)], positions)
    check(report['source_sha256'] == [
        hashlib.sha256((folder / f'{key}.mp4').read_bytes()).hexdigest() for key in 'ab'
    ], 'Wrong file identity')
    check_counts(report)
    (folder / 'alias.mp4').symlink_to('a.mp4')
    (folder / 'link.json').symlink_to('absent.json')
    before = set(folder.iterdir())
    for dest, candidate, config in (
        ('scores.json', 'b.mp4', {}), ('link.json', 'b.mp4', {}),
        ('failed.json', 'alias.mp4', {}), ('failed.json', 'long.mp4', {}),
        ('failed.json', 'https://example.invalid/test.mp4', {}),
        ('failed.json', 'b.mp4', {'FRAMEALIGN_VMAF_MODEL': str(out)}),
        ('failed.json', 'black.mp4', {}),
    ):
        run('--vmaf', '-o', dest, 'a.mp4', candidate, success=False, **config)
        check(before == set(folder.iterdir()) and out.read_bytes() == original, dest)
    print('Passed alignment, hashes, count validation, input restrictions and output protection.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    options = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='test-vmaf-') as tmp:
        check_cli(options.binary.resolve(strict=True), Path(tmp).absolute())
