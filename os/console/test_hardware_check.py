"""The console's read of the hardware check report (AOS-048, OS3-R21)."""
import json
import os
import tempfile
import unittest
from pathlib import Path

from hardware_check import read_frame

REPORT = {'installed': 'amd-intel-nvidia',
          'found': {'set': 'amd', 'profiles': ['amd'], 'unsupported': []},
          'warnings': [{'id': 'os.hardware.profile-unused', 'reason': 'No intel GPU is present.'}]}


class HardwareReport(unittest.TestCase):
    def setUp(self):
        self.directory = Path(tempfile.mkdtemp())
        self.path = self.directory / 'check.json'

    def tearDown(self):
        for child in self.directory.iterdir():
            child.unlink()
        self.directory.rmdir()

    def test_aos_048_report_passes_with_its_warnings(self):
        self.path.write_text(json.dumps(REPORT))
        self.assertEqual(json.loads(read_frame(self.path)), REPORT)

    def test_aos_048_missing_file_is_no_hardware_section(self):
        self.assertEqual(read_frame(self.directory / 'absent.json'), 'null')

    def test_aos_048_unreadable_or_wrong_shapes_are_no_hardware_section(self):
        for text in ('', 'not json', '[]', '{"installed":1}', json.dumps({**REPORT, 'warnings': [{'id': 'x'}]}),
                     json.dumps({**REPORT, 'found': {'set': 'amd'}}), 'x' * 20_000):
            self.path.write_text(text)
            self.assertEqual(read_frame(self.path), 'null', text[:40])

    def test_aos_048_symlink_is_refused(self):
        self.path.write_text(json.dumps(REPORT))
        link = self.directory / 'link.json'
        os.symlink(self.path, link)
        self.assertEqual(read_frame(link), 'null')

    def test_aos_048_unknown_fields_are_dropped(self):
        self.path.write_text(json.dumps({**REPORT, 'extra': 1}))
        self.assertNotIn('extra', json.loads(read_frame(self.path)))


if __name__ == '__main__':
    unittest.main()
