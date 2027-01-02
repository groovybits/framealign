# SPDX-License-Identifier: LGPL-2.1-or-later
"""Opt-in generated 1080p30 end-to-end test (requires FrameAlign and libvmaf)."""
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from bound_map import create
from full_length_vmaf import score


@unittest.skipUnless(os.environ.get('FRAMEALIGN_LONG_TEST') == '1', 'set FRAMEALIGN_LONG_TEST=1')
class FullLengthIntegration(unittest.TestCase):
    def test_drop_after_345(self):
        with tempfile.TemporaryDirectory(prefix='framealign-long-test-') as tmp:
            folder = Path(tmp)
            ref, candidate, mapping, output = (folder / n for n in
                ('reference.mkv', 'candidate.mkv', 'map.json', 'scores.json'))
            common = ['-c:v', 'ffv1', '-pix_fmt', 'yuv420p', '-color_range', 'tv',
                      '-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709']
            subprocess.run(['ffmpeg', '-v', 'error', '-f', 'lavfi', '-i',
                            'testsrc2=size=1920x1080:rate=30', '-frames:v', '352',
                            *common, str(ref)], check=True)
            subprocess.run(['ffmpeg', '-v', 'error', '-i', str(ref), '-vf',
                            "select='lt(n,350)*not(eq(n,347))',setpts=N/(30*TB)", '-fps_mode',
                            'passthrough', *common, str(candidate)], check=True)
            create(mapping, ref, candidate, os.environ.get('FRAMEALIGN_BIN', 'target/debug/framealign'))
            report = json.loads(mapping.read_text())
            pairs = {left: right for left, right, _ in report['pairs']}
            self.assertNotIn(347, pairs)
            self.assertEqual([pairs.get(i) for i in (346, 348, 349, 350, 351)],
                             [346, 347, 348, None, None])
            score(mapping, ref, candidate, output)
            data = json.loads(output.read_text())
            self.assertGreater(data['matched_count'], 345)
            self.assertEqual(len(data['frames']), len(report['pairs']))
            coverage = data['coverage']
            self.assertEqual(coverage['last_pair'], [349, 348])
            self.assertEqual((coverage['left_count'], coverage['right_count']), (352, 349))
            self.assertEqual(coverage['left_scored'], len({p[0] for p in report['pairs']}))
            self.assertEqual(coverage['right_scored'], len({p[1] for p in report['pairs']}))
            self.assertEqual(coverage['left_unscored'], 352 - coverage['left_scored'])
            self.assertEqual(coverage['right_unscored'], 349 - coverage['right_scored'])
            self.assertTrue(all(f['metrics']['neg'] > 95 for f in data['frames']))


if __name__ == '__main__':
    unittest.main()
