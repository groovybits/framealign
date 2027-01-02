# SPDX-License-Identifier: LGPL-2.1-or-later
"""Validation for measured and positional VMAF paths. Uses no external tools."""
import json
import subprocess
import unittest
from unittest.mock import patch

import vmaf_cli as cli


TAG = b'[Parsed_framealign_0 @ 0xabc] '
POSITION = (TAG + b'position=0 reference=0 candidate=0 source=index alignment=off measured=0 '
            b'reference_pts=10 candidate_pts=-9 stage=dispatch\n')
TOTALS = (TAG + b'framealign alignment=off source=index measured=0 reference_count=1 '
          b'candidate_count=2 paired=1 dispatched=1 omitted=0 reference_tail=0 candidate_tail=1\n')
MEASURED = (TAG + b'framealign reference_count=1 candidate_count=2 matched=1 scope=plan\n' +
            TAG + b'pair=0 reference=0 candidate=1 distance=7 stage=dispatch\n')
END = b'frame=1\ndrop_frames=0\ndup_frames=0\nprogress=end\n'


def scores():
    return dict(frames=[dict(frameNum=0, metrics={k: 1.0 for k in cli.METRICS})],
                pooled_metrics={k: dict(mean=1.0) for k in cli.METRICS})


class VmafModeTests(unittest.TestCase):
    def test_full_probe_checks_limits_and_last_frame(self):
        def probe(n, last=None, declared=None):
            stream = dict(avg_frame_rate='30/1')
            if declared is not None:
                stream['nb_frames'] = str(declared)
            frames = [cli.FORMAT] * n
            if last:
                frames[-1] = dict(cli.FORMAT, **last)
            info = json.dumps(dict(streams=[stream], frames=frames)).encode()
            result = subprocess.CompletedProcess([], 0, info, b'')
            with patch.object(cli.subprocess, 'run', return_value=result) as run:
                count = cli.probe('ffprobe', 'input.mp4', 'reference', '.')
                self.assertNotIn('-read_intervals', run.call_args.args[0])
                return count

        self.assertEqual(cli.LIMIT, 256 * 1024**2)
        self.assertEqual(probe(129), 129)
        self.assertEqual(probe(345, declared=345), 345)
        for args in [(0,), (346,), (345, dict(color_transfer='unknown')), (345, None, 346)]:
            with self.subTest(args=args), self.assertRaises(ValueError):
                probe(*args)

    def test_regional_recovery_is_bounded_on_both_sides(self):
        route, short = cli.scoring_route((64, 64), 'on')
        self.assertEqual(route, 'full-frame+regional')
        self.assertIn('regional_recovery=1:', short)
        for counts in [(64, 65), (65, 64), (345, 345)]:
            with self.subTest(counts=counts):
                route, long = cli.scoring_route(counts, 'on')
                self.assertEqual(route, 'full-frame')
                self.assertEqual(long, short.replace('regional_recovery=1:', ''))
                self.assertEqual(cli.scoring_route(counts, 'off'), ('index', cli.INDEX_GRAPH))
        with self.assertRaisesRegex(ValueError, 'Decoded counts'):
            cli.mapping((345, 345), MEASURED, 'on')

    def test_default_requires_matching(self):
        result = scores()
        cli.validate(result, (1, 2), MEASURED, END)
        self.assertEqual(result['alignment'], dict(reference_count=1, candidate_count=2,
                                                  pairs=[[0, 1, 7]]))
        with self.assertRaises(ValueError):
            cli.validate(scores(), (1, 2), POSITION + TOTALS, END)

    def test_positions_never_count_as_matches(self):
        result = scores()
        cli.validate(result, (1, 2), POSITION + TOTALS, END, 'off')
        self.assertEqual(result['alignment'], dict(mode='off', source='index', measured=False,
                                                  assumed=True, position_count=1, matched_count=0,
                                                  reference_count=1, candidate_count=2,
                                                  positions=[[0, 0]], reference_tail=0,
                                                  candidate_tail=1))
        self.assertEqual(result['pooled_metrics']['vmaf'], result['pooled_metrics']['neg'])

    def test_reject_mixed_or_invalid_dispatch(self):
        ok = POSITION + TOTALS
        bad = [MEASURED, ok + MEASURED, ok + TOTALS, ok + POSITION, TOTALS, POSITION,
               ok.replace(b'position=0', b'position=1'), ok.replace(b'candidate=0', b'candidate=1'),
               ok.replace(b'measured=0', b'measured=1'), ok.replace(b'paired=1', b'paired=2'),
               ok.replace(b'dispatched=1', b'dispatched=0'), ok.replace(b'candidate_tail=1', b'candidate_tail=0'),
               ok.replace(b'stage=dispatch', b'stage=dispatch distance=0')]
        for log in bad:
            with self.subTest(log=log), self.assertRaises(ValueError):
                cli.validate(scores(), (1, 2), log, END, 'off')
        with self.assertRaises(ValueError):
            cli.validate(scores(), (1, 2), MEASURED + ok, END, 'on')

    def test_both_modes_check_progress_and_metrics(self):
        for mode, log in [('off', POSITION + TOTALS), ('on', MEASURED)]:
            for progress in [END[:-1], END.replace(b'dup_frames=0', b'dup_frames=1'),
                             END.replace(b'frame=1', b'frame=2')]:
                with self.subTest(mode=mode, progress=progress), self.assertRaises(ValueError):
                    cli.validate(scores(), (1, 2), log, progress, mode)
            for key in ('frameNum', 'nonfinite', 'pool'):
                data = scores()
                if key == 'frameNum':
                    data['frames'][0][key] = 1
                elif key == 'nonfinite':
                    data['frames'][0]['metrics']['neg'] = float('nan')
                else:
                    data['pooled_metrics']['neg']['mean'] = 0
                with self.subTest(mode=mode, key=key), self.assertRaises(ValueError):
                    cli.validate(data, (1, 2), log, END, mode)

    def test_ambiguous_alignment_flags_are_rejected(self):
        args = ['vmaf_cli.py', '--alignment', 'off', '--alignment', 'on', 'x.mp4', 'y.mp4']
        with patch.object(cli.sys, 'argv', args), self.assertRaisesRegex(ValueError, 'only once'):
            cli.main()


if __name__ == '__main__':
    unittest.main()
