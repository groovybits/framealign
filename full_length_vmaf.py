# SPDX-License-Identifier: LGPL-2.1-or-later
"""Experimental second pass: score a framealign/1 map in one libvmaf session.

Uses temporary disk proportional to emitted pairs; pictures are decoded in order
and kept in bounded memory. Inputs must be the same streams used for the map.
"""
import argparse
import json
import math
import subprocess
import tempfile
from pathlib import Path

from bound_map import verify
from matched_pairs import MatchedPairs, decoded_pairs
from vmaf_cli import METRICS, MODELS, QUALITY, copy_model, require


def score(report, reference, candidate, output, ffmpeg='ffmpeg'):
    output = Path(output).absolute()
    binding = verify(report, reference, candidate)
    with MatchedPairs(report) as mapping, tempfile.TemporaryDirectory(prefix='framealign-score-') as tmp:
        folder = Path(tmp)
        copy_model(folder)
        count = 0
        with (folder / 'reference.rgb').open('wb') as ref, (folder / 'candidate.rgb').open('wb') as cand:
            for _, left, right in decoded_pairs(mapping, reference, candidate, 1920, 1080, ffmpeg):
                ref.write(left)
                cand.write(right)
                count += 1
        if verify(report, reference, candidate) != binding:
            raise ValueError('Map binding changed while scoring')
        require(count > 0, 'No matched pairs to score.')
        inputs = []
        for name in ('reference.rgb', 'candidate.rgb'):
            inputs += ['-f', 'rawvideo', '-pixel_format', 'rgb24', '-video_size', '1920x1080',
                       '-framerate', '25', '-i', name]
        graph = ('[0:v]format=yuv420p[vr];[1:v]format=yuv420p[vc];' + QUALITY)
        subprocess.run([ffmpeg, '-v', 'error', '-nostdin', '-y', '-filter_complex_threads', '1',
                        *inputs, '-filter_complex', graph, '-map', '[q]', '-fps_mode', 'passthrough',
                        '-f', 'null', '-'], cwd=folder, check=True)
        data = json.loads((folder / 'quality.json').read_text())
        frames = data['frames']
        require(len(frames) == count, 'Incomplete VMAF output.')
        for index, frame in enumerate(frames):
            require(frame['frameNum'] == index and all(math.isfinite(frame['metrics'][k]) for k in METRICS),
                    'Invalid or unordered VMAF output.')
            frame['metrics']['vmaf'] = frame['metrics']['neg']
        for key in METRICS:
            mean = math.fsum(f['metrics'][key] for f in frames) / count
            require(math.isclose(data['pooled_metrics'][key]['mean'], mean, rel_tol=0, abs_tol=1.1e-6),
                    'Inconsistent pooled VMAF output.')
        data['pooled_metrics']['vmaf'] = data['pooled_metrics']['neg']
        left_scored, right_scored = mapping.db.execute(
            'SELECT count(DISTINCT l), count(DISTINCT r) FROM pairs').fetchone()
        last = mapping.db.execute('SELECT l, r FROM pairs ORDER BY n DESC LIMIT 1').fetchone()
        data.update(models=MODELS, vmaf_alias='neg', matched_count=count,
                    pair_output={k: mapping.meta[k] for k in ('available', 'emitted', 'omitted')},
                    coverage=dict(status=mapping.meta['status'],
                                  left_count=mapping.meta['left_count'],
                                  right_count=mapping.meta['right_count'],
                                  left_scored=left_scored, right_scored=right_scored,
                                  left_unscored=mapping.meta['left_count'] - left_scored,
                                  right_unscored=mapping.meta['right_count'] - right_scored,
                                  last_pair=list(last)))
        with output.open('x', encoding='utf-8') as result:
            json.dump(data, result, allow_nan=False, separators=(',', ':'))
            result.write('\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('report')
    parser.add_argument('reference')
    parser.add_argument('candidate')
    parser.add_argument('output')
    args = parser.parse_args()
    score(args.report, args.reference, args.candidate, args.output)


if __name__ == '__main__':
    main()
