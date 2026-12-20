"""Classify false accepts by position inside a generated blend run."""
import argparse
import json
from pathlib import Path
import tempfile

import numpy as np

import holdout as h


def scene(pan):
    """Move a textured chart, with or without a second independent motion."""
    y, x = np.indices((h.H, h.W), dtype=np.int32)
    frames = []
    for t in range(96):
        u, v = x + 3*t, y + t//2
        if not pan:
            mask = (x - 55 - 2*t)**2 + (y - 105 + t//2)**2 < 42**2
            u = np.where(mask, x - 2*t + 37, u)
            v = np.where(mask, y + 2*t, v)
        white = (u//31 + v//27) % 2
        luma = 30 + white*115 + (3*u + v + (u*v)//89) % 67
        cb, cr = 89 + (u//4 + v) % 83, 88 + (v//2 - u) % 85
        frames.append(np.concatenate([luma.ravel(), cb[::2, ::2].ravel(),
                                      cr[::2, ::2].ravel()]).astype('uint8'))
    return np.array(frames)


def score(binary, ref, dest, truth, start, stop, mode):
    cmd = [binary, *h.COMMON, '--recover-overlays', mode]
    pairs = h.mapping(cmd, ref, dest)
    if pairs != {(j, i) for i, j in h.mapping(cmd, dest, ref)}:
        raise ValueError('Asymmetric alignment')
    bad = pairs - truth
    off = sum(i != j for i, j in bad)
    edge = sum(i == j and i in (start, stop-1) for i, j in bad)
    inside = sum(i == j and start < i < stop-1 for i, j in bad)
    if off + edge + inside != len(bad):
        raise ValueError('Unclassified error')
    return pairs, dict(correct=len(truth & pairs), missed=len(truth - pairs),
                edge=edge, interior=inside, off_diagonal=off)


def run(binary, folder):
    for name in ('pan', 'object'):
        src = scene(name == 'pan')
        ref = folder / f'{name}.mkv'
        h.encode(ref, src, '25')
        ids = {h.sha(f): i for i, f in enumerate(src)}
        if len(ids) != len(src):
            raise ValueError('Repeated source')
        for start, length in [(31, 5), (27, 21)]:
            stop = start + length
            truth = {(i, i) for i in range(len(src)) if not start <= i < stop}
            idx = np.arange(start, stop)
            for offset in (-1, 1):
                dst = src.copy()
                blend = src[idx].astype('int32')*3 + src[idx+offset].astype('int32')
                dst[idx] = (blend + 2)//4
                if {(ids.get(h.sha(f)), i) for i, f in enumerate(dst)
                        if h.sha(f) in ids} != truth:
                    raise ValueError('Invalid blend labels')
                for crf in (28, 41):
                    cand = folder / f'{name}-{length}-{offset}-{crf}.mkv'
                    h.encode(cand, dst, '25', crf)
                    row = dict(scene=name, start=start, length=length,
                               offset=offset, crf=crf, eligible=len(truth))
                    maps = {}
                    for key, flag in [('mix', '--check-mixes'), ('phase', '--check-phase')]:
                        maps[key], row[key] = score(
                            binary, (ref, len(src)), (cand, len(dst)), truth, start, stop, flag)
                    if not maps['phase'] <= maps['mix']:
                        raise ValueError('Phase review introduced new pairs')
                    lost = (maps['mix'] - maps['phase']) & truth
                    row['lost_genuine_indices'] = sorted(i for i, _ in lost)
                    row['remaining_blends'] = sorted(i for i, j in maps['phase'] - truth if i == j)
                    yield row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('--json', type=Path, help='Write per-case counts to a new file')
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    with tempfile.TemporaryDirectory() as folder:
        rows = list(run(binary, Path(folder)))
    for length in (5, 21):
        subset = [r for r in rows if r['length'] == length]
        print(length, 'frames,', len(subset), 'cases,', sum(r['eligible'] for r in subset), 'eligible')
        for mode in ('mix', 'phase'):
            print(mode, {k: sum(r[mode][k] for r in subset) for k in subset[0][mode]})
    if args.json:
        with args.json.open('x') as output:
            json.dump(dict(binary_sha256=h.sha(binary.read_bytes()), rows=rows,
                           ffmpeg=h.execute(['ffmpeg', '-version']).decode().splitlines()[0]),
                      output, indent=2)
            output.write('\n')


if __name__ == '__main__':
    main()
