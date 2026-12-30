"""The bridge reads the operation kinds that the session publishes at unlock (OS3-R18)."""
import json
from pathlib import Path
import unittest
from operations import reads

FIXTURE = Path(__file__).resolve().parents[1] / 'tests/console/operations.json'


class PublishedReads(unittest.TestCase):
    def test_background_and_operator_reads_run_beside_changes(self):
        value = {'operations': json.loads(FIXTURE.read_text())}
        allowed = reads(value)
        self.assertIn('status', allowed)
        self.assertIn('scan', allowed)
        self.assertIn('displays', allowed)
        self.assertNotIn('update-download', allowed)
        self.assertNotIn('restart', allowed)
        self.assertLessEqual({'folder-details', 'folder-files', 'bring-status', 'bring-browse'}, allowed)
        self.assertTrue(allowed.isdisjoint({'folder-create', 'folder-file-remove', 'bring-start'}))

    def test_without_a_valid_list_every_operation_waits_its_turn(self):
        for value in (None, {}, {'operations': None}, {'operations': ['status']}, 'status'):
            self.assertEqual(reads(value), frozenset())
        self.assertEqual(reads({'operations': {'status': 'Background', 'x': 'read', 'y': None}}), {'x'})


if __name__ == '__main__':
    unittest.main()
