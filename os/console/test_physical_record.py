"""The console reads the physical record without trusting its size or shape (OS3-R18)."""
import json
from pathlib import Path
import tempfile
import unittest
from physical_record import RECORD_LIMIT, attachment, environment


class PhysicalRecord(unittest.TestCase):
    def write(self, text):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = Path(folder.name) / 'physical.json'
        path.write_text(text)
        return path

    def test_a_viewer_identity_and_display_are_read(self):
        path = self.write(json.dumps({'DISPLAY': ':0', 'XAUTHORITY': '/x', 'pid': 7, 'bootId': 'b',
                                      'attachment': 2, 'other': 1}))
        self.assertEqual(attachment(path), ('b', 7, 2))
        self.assertEqual(environment(path), {'DISPLAY': ':0', 'XAUTHORITY': '/x'})

    def test_a_missing_damaged_or_oversized_record_gives_nothing(self):
        missing = Path(tempfile.gettempdir()) / 'anima-no-such-physical.json'
        oversized = json.dumps({'pid': 7, 'bootId': 'b', 'attachment': 1, 'pad': 'x' * RECORD_LIMIT})
        for path in (missing, self.write('{'), self.write('[]'), self.write(oversized),
                     self.write(json.dumps({'pid': '7', 'bootId': 'b', 'attachment': 1})),
                     self.write(json.dumps({'pid': 7, 'bootId': 'b', 'attachment': True}))):
            self.assertIsNone(attachment(path))
        self.assertEqual(environment(self.write(json.dumps({'DISPLAY': 0}))), {})


if __name__ == '__main__':
    unittest.main()
