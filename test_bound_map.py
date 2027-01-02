# SPDX-License-Identifier: LGPL-2.1-or-later
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from bound_map import create, identity_path, verify
from full_length_vmaf import score
from test_matched_pairs import report


class BoundMapTests(unittest.TestCase):
    def test_mapping_and_changed_inputs(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            ref, candidate, mapping, output = (folder / n for n in ('ref', 'candidate', 'map', 'out'))
            ref.write_bytes(b'generated original')
            candidate.write_bytes(b'generated candidate')

            def matcher(args, check):
                Path(args[2]).write_text(json.dumps(report(6, 2)))

            with patch('bound_map.subprocess.run', side_effect=matcher):
                create(mapping, ref, candidate)
            verify(mapping, ref, candidate)
            wrong = folder / 'wrong'
            wrong.write_bytes(b'different original')
            for left, right in ((wrong, candidate), (ref, wrong)):
                with self.assertRaisesRegex(ValueError, 'identity'):
                    score(mapping, left, right, output)
                self.assertFalse(output.exists())
            ref.write_bytes(b'changed original!!')
            with self.assertRaisesRegex(ValueError, 'identity'):
                score(mapping, ref, candidate, output)
            self.assertFalse(output.exists())
            ref.write_bytes(b'generated original')
            mapping.write_text(mapping.read_text() + ' ')
            with self.assertRaisesRegex(ValueError, 'identity'):
                verify(mapping, ref, candidate)
            identity_path(mapping).unlink()
            with self.assertRaises(FileNotFoundError):
                score(mapping, ref, candidate, output)

    def test_changed_during_mapping_leaves_no_binding(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            ref, candidate, mapping = (folder / n for n in ('ref', 'candidate', 'map'))
            ref.write_bytes(b'original')
            candidate.write_bytes(b'candidate')

            def matcher(args, check):
                Path(args[2]).write_text('{}')
                ref.write_bytes(b'changed')

            with patch('bound_map.subprocess.run', side_effect=matcher):
                with self.assertRaisesRegex(ValueError, 'changed'):
                    create(mapping, ref, candidate)
            self.assertFalse(mapping.exists())
            self.assertFalse(identity_path(mapping).exists())


if __name__ == '__main__':
    unittest.main()
