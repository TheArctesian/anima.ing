"""A signed release carries one version: the one that its installed system records (OS3-R20)."""
from datetime import datetime, timezone
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock
import receipt
from feed import EVERY, SETS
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
                    mock.patch.object(receipt, 'verify', return_value=release), \
                    mock.patch.object(receipt, 'signed_sets', return_value={}) as checked:
                receipt.write(folder)
            checked.assert_called_once()
            return json.loads((folder / 'release.json').read_text())

    def test_the_receipt_names_the_version_that_the_installed_system_records(self):
        self.assertEqual(self.write('20261208120000', '20261208120000')['version'], '20261208120000')

    def test_a_package_version_other_than_the_installed_one_is_refused(self):
        for recorded in ('20261208115959', None):
            with self.subTest(recorded=recorded), self.assertRaisesRegex(ValueError, 'installed release version'):
                self.write(recorded, '20261208120000')

    def test_a_signed_release_without_the_system_of_each_set_is_refused(self):
        with tempfile.TemporaryDirectory() as scratch:
            folder = Path(scratch)
            (folder / 'package').mkdir()
            with self.assertRaisesRegex(ValueError, 'each set of hardware profiles'):
                receipt.signed_sets(folder, {'version': '20261208120000'})


class SetSystems(unittest.TestCase):
    def systems(self, names):
        """A build folder whose `systems/<set>` links to `store/<set>`, and its every-profile system."""
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        folder = Path(scratch.name)
        (folder / 'systems').mkdir()
        for name in names:
            target = folder / 'store' / name
            target.mkdir(parents=True)
            (folder / 'systems' / name).symlink_to(target)
        return folder, str((folder / 'store' / EVERY).resolve())

    def test_a_build_without_sets_records_none(self):
        with tempfile.TemporaryDirectory() as scratch:
            self.assertIsNone(receipt.set_systems(Path(scratch), '/nix/store/every'))

    def test_a_build_records_the_system_of_each_set(self):
        folder, every = self.systems(SETS)
        sets = receipt.set_systems(folder, every)
        self.assertEqual(sorted(sets), sorted(SETS))
        self.assertEqual(sets['base'], str((folder / 'store/base').resolve()))

    def test_a_missing_set_or_another_every_profile_system_is_refused(self):
        folder, every = self.systems([name for name in SETS if name != 'nvidia'])
        with self.assertRaisesRegex(ValueError, 'no system for each set'):
            receipt.set_systems(folder, every)
        folder, _ = self.systems(SETS)
        with self.assertRaisesRegex(ValueError, 'every hardware profile differs'):
            receipt.set_systems(folder, '/nix/store/other')


if __name__ == '__main__':
    unittest.main()
