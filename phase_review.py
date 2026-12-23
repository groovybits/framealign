"""Compare mixture review with and without motion phase on generated inputs."""
import argparse
import json
from pathlib import Path
import tempfile

import numpy as np

import holdout as h


def scenes():
    # Three moving bands include horizontal, vertical and diagonal edges.
    y, x = np.indices((h.H, h.W), dtype=np.int32)
    pictures = []
    for i in range(96):
        xx = x + np.where(y < 61, 2*i, np.where(y < 129, -5*i, 7*i))
        yy = y + np.where(y < 61, 4*i, np.where(y < 129, 0, -5*i))
        pattern = ((xx // 19) ^ (yy // 13)) & 1
        lum = 28 + 137*pattern + (xx + 3*yy) % 53
        cb = 80 + (xx + yy//5) % 93
        cr = 75 + (yy - xx//13) % 100
        pictures.append(np.concatenate([lum.ravel(), cb[::2, ::2].ravel(),
                                        cr[::2, ::2].ravel()]).astype('uint8'))
    yield 'tiles', np.array(pictures)
    raw = h.execute(['ffmpeg', '-v', 'error', '-nostdin', '-f', 'lavfi', '-i',
                     f'testsrc2=size={h.W}x{h.H}:rate=25', '-frames:v', '96',
                     '-pix_fmt', 'yuv420p', '-f', 'rawvideo', '-'])
    yield 'testsrc2', np.frombuffer(raw, dtype='uint8').reshape(96, -1)


def edits(src):
    ids = list(range(len(src)))
    yield 'encode', src, src, ids
    drop = [0, 1, 2, 43, 44, 59]
    yield 'trim_drop', src, np.delete(src, drop, axis=0), [v for v in ids if v not in drop]
    for offset, share in ((1, 23), (-1, 32)):
        out = src.copy()
        i = np.arange(19, 54)
        mixed = src[i].astype('int32')*(100-share) + src[i+offset].astype('int32')*share
        out[i] = (mixed + 50) // 100
        yield f'mix_{share}', src, out, ids[:19] + [None]*len(i) + ids[54:]
    yield 'all_mix', src, ((src[1:].astype('int32') + src[:-1] + 1)//2).astype('uint8'), [None]*95
    yield 'disjoint', src[::2], src[1::2], [None]*48


def cases():
    for case, left, right, truth in h.validated():
        fps = '25/2' if case == 'even_vs_odd' else '25'
        yield 'original', case, left, right, truth, fps, h.CRFS
    for name, src in scenes():
        for case, left, right, labels in edits(src):
            ids = {h.sha(frame): i for i, frame in enumerate(left)}
            if len(ids) != len(left) or [ids.get(h.sha(f)) for f in right] != labels:
                raise ValueError(f'Invalid generated mapping in {name} {case}')
            truth = {(i, j) for j, i in enumerate(labels) if i is not None}
            fps = '25/2' if case == 'disjoint' else '25'
            yield name, case, left, right, truth, fps, (26, 40)


def measure(binary, folder):
    for scene, case, left, right, truth, fps, levels in cases():
        ref = folder / f'{scene}_{case}.mkv'
        h.encode(ref, left, fps)
        for crf in levels:
            target = folder / f'{scene}_{case}_{crf}.mkv'
            h.encode(target, right, fps, crf)
            row = dict(scene=scene, case=case, crf=crf, eligible=len(truth))
            previous = None
            for label, flag in [('mix', '--check-mixes'), ('phase', '--check-phase')]:
                command = [binary, *h.COMMON, '--recover-overlays', flag]
                a, b = (ref, len(left)), (target, len(right))
                pairs = h.mapping(command, a, b)
                reverse = {(j, i) for i, j in h.mapping(command, b, a)}
                if pairs != reverse:
                    raise ValueError(f'Input order changed the map in {scene} {case} {crf}')
                if previous is not None and not pairs <= previous:
                    raise ValueError('Phase review introduced new pairs')
                row[label] = dict(correct=len(pairs & truth), missed=len(truth - pairs),
                                  wrong=len(pairs - truth), wrong_sample=sorted(pairs - truth)[:5])
                previous = pairs
            yield row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('--json', type=Path, help='Write per-case counts to a new file')
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    with tempfile.TemporaryDirectory() as folder:
        rows = list(measure(binary, Path(folder)))
    for group, scenes_in_group in [('original', {'original'}), ('additional', {'tiles', 'testsrc2'})]:
        tests = [row for row in rows if row['scene'] in scenes_in_group]
        print(group, len(tests), 'cases,', sum(row['eligible'] for row in tests), 'eligible pairs')
        for mode in ('mix', 'phase'):
            print(mode, {k: sum(r[mode][k] for r in tests) for k in ('correct', 'missed', 'wrong')})
    print('Both directions agreed. Wrong pairs include blended pictures at the expected time.')
    if args.json:
        report = dict(binary_sha256=h.sha(binary.read_bytes()), rows=rows,
                      ffmpeg=h.execute(['ffmpeg', '-version']).decode().splitlines()[0])
        with args.json.open('x') as output:
            json.dump(report, output, indent=2)
            output.write('\n')


if __name__ == '__main__':
    main()
