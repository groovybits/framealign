# SPDX-License-Identifier: LGPL-2.1-or-later
import json
import sqlite3
import subprocess
import tempfile
import unittest
from pathlib import Path

from matched_pairs import MatchedPairs, decoded_pairs


def report(n=350, deleted=347):
    return dict(format='framealign/1', status='partial', left_count=n, right_count=n-1,
                matched_count=n-1, left_timing=dict(pts_us=[i * 1000 for i in range(n)]),
                right_timing=dict(pts_us=[i * 1000 for i in range(n-1)]),
                pairs=[[i, i if i < deleted else i-1, 0] for i in range(n) if i != deleted],
                left_gaps=[[deleted, 'distant']], right_gaps=[], resolved_left=[])


class MatchedPairsTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = Path(self.tmp.name) / 'map.json'

    def write(self, data):
        self.path.write_text(json.dumps(data))

    def test_deletion_and_observed_timestamps(self):
        self.write(report())
        with MatchedPairs(self.path) as reader:
            pairs = list(reader.pairs())
            self.assertEqual(pairs[347], (348, 347, 0, 348000, 347000))
            self.assertEqual(list(reader.gaps('left')), [(347, 'distant')])
            self.assertEqual(reader.meta['status'], 'partial')

    def test_limited_and_missing_timestamps(self):
        data = report()
        data['pairs'] = data['pairs'][:3]
        data['matched_count'] = 3
        data['pair_output'] = dict(limit=3, emitted=3, available=349, omitted=346)
        data['right_timing']['pts_us'] = None
        self.write(data)
        with MatchedPairs(self.path) as reader:
            self.assertEqual(reader.meta['omitted'], 346)
            self.assertEqual(list(reader.pairs())[-1], (2, 2, 0, 2000, None))

    def test_reject_bad_reports(self):
        bad = []
        for change in ('format', 'count', 'order', 'gap', 'timestamps', 'limit', 'range'):
            data = report()
            if change == 'format': data['format'] = 'other'
            if change == 'count': data['matched_count'] += 1
            if change == 'order': data['pairs'][1] = [0, 0, 0]
            if change == 'gap': data['left_gaps'] = [[0, 'flat']]
            if change == 'timestamps': data['left_timing']['pts_us'].pop()
            if change == 'limit': data['pair_output'] = dict(limit=3, emitted=3, available=349, omitted=0)
            if change == 'range': data['pairs'][-1][0] = 350
            bad.append((change, data))
        for name, data in bad:
            with self.subTest(name=name), self.assertRaises((ValueError, sqlite3.IntegrityError)):
                self.write(data)
                MatchedPairs(self.path)

    def test_generated_media_decodes_actual_shift(self):
        # Each lossless grayscale frame has a unique constant 16-bit value.
        left = Path(self.tmp.name) / 'left.mkv'
        right = Path(self.tmp.name) / 'right.mkv'
        for path, ids in ((left, range(350)), (right, (i for i in range(350) if i != 347))):
            raw = b''.join((i % 256).to_bytes(1, 'little') * 64 for i in ids)
            subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'gray',
                            '-s', '8x8', '-r', '25', '-i', 'pipe:0', '-c:v', 'ffv1', str(path)],
                           input=raw, check=True)
        self.write(report())
        with MatchedPairs(self.path) as reader:
            rows = list(decoded_pairs(reader, left, right, 8, 8))
        self.assertEqual(rows[347][0][:2], (348, 347))
        self.assertEqual(rows[347][1], rows[347][2])
        self.assertNotEqual(rows[346][1], rows[347][1])

    def test_truncated_media_fails(self):
        path = Path(self.tmp.name) / 'short.mkv'
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'gray',
                        '-s', '8x8', '-i', 'pipe:0', '-c:v', 'ffv1', str(path)], input=bytes(64), check=True)
        self.write(report())
        with MatchedPairs(self.path) as reader, self.assertRaisesRegex(ValueError, 'ended'):
            list(decoded_pairs(reader, path, path, 8, 8))


if __name__ == '__main__':
    unittest.main()
