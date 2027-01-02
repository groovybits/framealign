# SPDX-License-Identifier: LGPL-2.1-or-later
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from bound_map import identities, identity_path
from full_length_vmaf import score
from matched_pairs import MatchedPairs, decoded_pairs
from test_matched_pairs import report


class FullLengthVmafTests(unittest.TestCase):
    def test_generated_drop_preserves_pair_order(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            paths = [folder / 'reference.mkv', folder / 'candidate.mkv']
            for path, ids in zip(paths, (range(6), (0, 1, 3, 4))):
                # Spatial texture differs per picture and survives lossless encoding.
                raw = b''.join(bytes((x * 3 + y * 5 + i * 37) % 256
                                     for y in range(64) for x in range(64)) for i in ids)
                subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'gray',
                                '-s', '64x64', '-r', '25', '-i', 'pipe:0', '-c:v', 'ffv1', str(path)],
                               input=raw, check=True)
            mapping = folder / 'map.json'
            mapped = report(6, 2)
            mapped['right_count'] = 4
            mapped['right_timing']['pts_us'].pop()
            mapped['pairs'].pop()
            mapped['matched_count'] = 4
            mapped['left_gaps'].append([5, 'distant'])
            mapping.write_text(json.dumps(mapped))
            with MatchedPairs(mapping) as pairs:
                decoded = list(decoded_pairs(pairs, *paths, 64, 64))
            self.assertEqual([row[0][:2] for row in decoded], [(0, 0), (1, 1), (3, 2), (4, 3)])
            self.assertTrue(all(left == right for _, left, right in decoded))
            identity_path(mapping).write_text(json.dumps(identities(mapping, *paths)))
            output = folder / 'scores.json'
            score(mapping, *paths, output)
            data = json.loads(output.read_text())
            self.assertEqual(data['matched_count'], 4)
            self.assertEqual([f['frameNum'] for f in data['frames']], list(range(4)))
            self.assertEqual(data['coverage'], dict(status='partial', left_count=6, right_count=4,
                             left_scored=4, right_scored=4, left_unscored=2,
                             right_unscored=0, last_pair=[4, 3]))
            self.assertTrue(all(f['metrics']['neg'] > 95 for f in data['frames']))


if __name__ == '__main__':
    unittest.main()
