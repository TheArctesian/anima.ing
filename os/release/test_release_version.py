"""A signed release carries one version: the one that its installed system records (OS3-R20)."""
from datetime import datetime, timezone
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock
import receipt
from package import release_version

ISSUED = datetime(2026, 12, 8, 12, 30, tzinfo=timezone.utc)


class ChosenVersion(unittest.TestCase):
    def test_a_local_package_takes_its_version_from_the_time_of_signing(self):
        self.assertEqual(release_version(None, ISSUED), '20261208123000')

    def test_a_release_package_takes_the_version_chosen_before_the_build(self):
        self.assertEqual(release_version('20261208120000', ISSUED), '20261208120000')

    def test_a_malformed_or_future_version_is_refused(self):
        for chosen in ('2026120812', '2026-12-08T12', '20261208123001', ' 20261208120000'):
            with self.subTest(chosen=chosen), self.assertRaises(ValueError):
                release_version(chosen, ISSUED)


class SignedReceipt(unittest.TestCase):
    def write(self, recorded, signed):
        with tempfile.TemporaryDirectory() as scratch:
            folder = Path(scratch)
            inputs = {'sourceRevision': 'a' * 40}
            if recorded is not None:
                inputs['releaseVersion'] = recorded
            (folder / 'build-inputs.json').write_text(json.dumps(inputs))
            (folder / 'package').mkdir()
            (folder / 'package/latest.json').write_text('{}')
            built = {'sourceRevision': 'a' * 40, 'system': '/nix/store/system'}
            release = {'version': signed, 'system': '/nix/store/system'}
            with mock.patch.object(receipt, 'built', return_value=dict(built)), \
                    mock.patch.object(receipt, 'verify', return_value=release):
                receipt.write(folder)
            return json.loads((folder / 'release.json').read_text())

    def test_the_receipt_names_the_version_that_the_installed_system_records(self):
        self.assertEqual(self.write('20261208120000', '20261208120000')['version'], '20261208120000')

    def test_a_package_version_other_than_the_installed_one_is_refused(self):
        for recorded in ('20261208115959', None):
            with self.subTest(recorded=recorded), self.assertRaisesRegex(ValueError, 'installed release version'):
                self.write(recorded, '20261208120000')


if __name__ == '__main__':
    unittest.main()
