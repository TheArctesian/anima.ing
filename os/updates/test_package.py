"""One archive serves the feed of its set, and the system with every profile also serves the legacy feed (OS3-R21)."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest import mock
from feed import EVERY, feed_url, verify
import package

SYSTEM = Path('/nix/store/' + 'a' * 32 + '-nixos-system-anima-AnimaOS')


def fake_export(system, archive):
    archive.write_bytes(b'closure of ' + str(system).encode())
    return 4096


class SetPackages(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.key, self.public = self.root / 'private.pem', self.root / 'public.pem'
        subprocess.run(['openssl', 'genpkey', '-algorithm', 'RSA', '-pkeyopt', 'rsa_keygen_bits:2048',
                        '-out', str(self.key)], check=True, capture_output=True)
        subprocess.run(['openssl', 'pkey', '-in', str(self.key), '-pubout', '-out', str(self.public)],
                       check=True, capture_output=True)
        self.out = self.root / 'package'
        patcher = mock.patch.object(package, 'export', fake_export)
        patcher.start()
        self.addCleanup(patcher.stop)

    def build(self, profiles=None, legacy=False):
        with mock.patch('builtins.print'):
            package.build(SYSTEM, self.out, self.key, chosen_version='20261208120000',
                          profiles=profiles, legacy=legacy)

    def signed(self, *parts, profiles=None):
        return verify((self.out.joinpath(*parts) / 'latest.json').read_bytes(), self.public, profiles=profiles)

    def test_a_package_without_a_set_writes_only_the_legacy_feed_as_before(self):
        self.build()
        release = self.signed()
        self.assertNotIn('profiles', release)
        self.assertEqual(release['url'], feed_url().rsplit('/', 1)[0] + '/20261208120000/system.nar.xz')
        self.assertFalse((self.out / 'sets').exists())

    def test_a_set_package_names_its_set_under_its_own_address(self):
        self.build('intel')
        release = self.signed('sets', 'intel', profiles='intel')
        self.assertEqual(release['profiles'], 'intel')
        self.assertTrue(release['url'].endswith('/sets/intel/20261208120000/system.nar.xz'))
        self.assertTrue((self.out / 'sets/intel/20261208120000/system.nar.xz').is_file())
        self.assertFalse((self.out / 'latest.json').exists())

    def test_the_every_profile_set_also_serves_old_devices_with_the_same_bytes(self):
        self.build(EVERY, legacy=True)
        legacy = self.signed()
        current = self.signed('sets', EVERY, profiles=EVERY)
        self.assertNotIn('profiles', legacy)
        self.assertEqual({key: value for key, value in current.items() if key not in ('profiles', 'url')},
                         {key: value for key, value in legacy.items() if key != 'url'})
        self.assertEqual((self.out / '20261208120000/system.nar.xz').read_bytes(),
                         (self.out / f'sets/{EVERY}/20261208120000/system.nar.xz').read_bytes())

    def test_only_the_every_profile_set_may_serve_the_legacy_feed(self):
        for profiles in ('base', 'amd-nvidia'):
            with self.subTest(profiles=profiles), self.assertRaisesRegex(ValueError, 'every hardware profile'):
                self.build(profiles, legacy=True)
        with self.assertRaises(ValueError):
            self.build('nvidia-amd')
        self.assertFalse(self.out.exists())


if __name__ == '__main__':
    unittest.main()
