"""Publication must not promote corrupt bytes, stale versions or raced channel heads."""
import base64
import io
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import channel
import receipt
from feed import EVERY, SETS, digest, feed_url, verify, verify_listing
from package import listing


class Storage:
    def __init__(self):
        self.objects = {}
        self.writes = []
        self.corrupt = False
        self.race = False

    def get_object(self, Bucket, Key):
        if Key not in self.objects:
            raise channel.ClientError({'ResponseMetadata': {'HTTPStatusCode': 404}, 'Error': {'Code': '404'}}, 'GetObject')
        return {'Body': io.BytesIO(self.objects[Key]), 'ETag': str(hash(self.objects[Key]))}

    def head_object(self, Bucket, Key):
        return self.get_object(Bucket, Key)

    def upload_file(self, path, bucket, key, **kwargs):
        self.objects[key] = Path(path).read_bytes()
        if self.corrupt and key.endswith('.iso'):
            self.objects[key] = b'corrupt image'
        if self.race:
            self.objects[channel.PREFIX + 'latest-iso.json'] = json.dumps({'version': '20990101000000'}).encode()

    def put_object(self, Bucket, Key, Body, **kwargs):
        self.writes.append(Key)
        self.objects[Key] = Body

    def fetch(self, url, output, limit):
        name = channel.PREFIX + url.removeprefix(channel.BASE + '/')
        if name not in self.objects:
            raise channel.HTTPError(url, 404, 'Not Found', {}, io.BytesIO())
        payload = self.objects[name]
        if len(payload) > limit:
            raise ValueError('Too large')
        output.write(payload)
        return len(payload)


class Candidate(unittest.TestCase):
    """A signed candidate with the release of each set, its build receipt and passing VM reports."""

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.folder = Path(self.temp.name)
        self.key = self.folder / 'key.pem'
        public = self.folder / 'public.pem'
        subprocess.run(['openssl', 'genpkey', '-algorithm', 'RSA', '-pkeyopt', 'rsa_keygen_bits:2048', '-out', str(self.key)], check=True, capture_output=True)
        subprocess.run(['openssl', 'pkey', '-in', str(self.key), '-pubout', '-out', str(public)], check=True, capture_output=True)
        self.version = version = '20260101000000'
        image = self.folder / 'anima-os-x86_64.iso'
        image.write_bytes(b'qualified ISO fixture')
        self.systems = {name: '/nix/store/' + f'{index:032d}' + '-nixos-system-anima-AnimaOS'
                        for index, name in enumerate(SETS)}
        self.sets = {name: self.package(name, system) for name, system in self.systems.items()}
        release = self.package(None, self.systems[EVERY])
        inputs = self.folder / 'build-inputs.json'
        inputs.write_text(json.dumps(dict(sourceRevision='b'*40, payloadSha256={})))
        (self.folder / 'release.json').write_text(json.dumps(dict(
            version=version, system=release['system'], sets=self.systems, sourceRevision='b'*40,
            isoSha256=digest(image), buildInputsSha256=digest(inputs))))
        baseline = self.folder / 'baseline.json'
        baseline_system = '/nix/store/'+'c'*32+'-nixos-system-anima-AnimaOS'
        baseline.write_text(json.dumps(dict(version='20250101000000', system=baseline_system,
                                            sha256='d'*64, isoSha256='e'*64)))
        self.release = release
        self.qualify(image, release, baseline)
        self.storage = Storage()
        signed = lambda body, **kwargs: verify(body, public, **kwargs)
        for name, replacement in [('client', lambda _: self.storage), ('fetch', self.storage.fetch),
                                  ('verify', signed),
                                  ('verify_listing', lambda body, **kwargs: verify_listing(body, public, **kwargs))]:
            patcher = patch.object(channel, name, replacement)
            patcher.start(); self.addCleanup(patcher.stop)
        verifier = patch.object(receipt, 'verify', signed)
        verifier.start()
        self.addCleanup(verifier.stop)

    def package(self, profiles, system):
        """Sign one release of the feed of `profiles` (None: the legacy feed) as package.py does."""
        feed = self.folder / 'package' if profiles is None else self.folder / 'package/sets' / profiles
        archive = feed / self.version / 'system.nar.xz'
        archive.parent.mkdir(parents=True)
        archive.write_bytes(b'signed system archive of ' + system.encode())
        release = dict(format=1, version=self.version, arch='x86_64-linux', channel='preview', system=system,
                       sha256=digest(archive), bytes=archive.stat().st_size, unpackedBytes=100,
                       url=feed_url(profiles).rsplit('/', 1)[0]+'/'+self.version+'/system.nar.xz')
        if profiles is not None:
            release['profiles'] = profiles
        self.sign(release, feed / 'latest.json')
        self.sign(listing(release, 1795000000, []), feed / 'feed-2.json', 'feed-2-manifest.json')
        return release

    def sign(self, release, envelope, name='manifest.json'):
        payload = envelope.parent / name
        payload.write_text(json.dumps(release))
        signature = subprocess.check_output(['openssl', 'dgst', '-sha256', '-sign', str(self.key), str(payload)])
        envelope.write_text(json.dumps(dict(payload=base64.b64encode(payload.read_bytes()).decode(),
                                            signature=base64.b64encode(signature).decode())))

    def qualify(self, image, release, baseline):
        proof = self.folder / 'qualification'
        proof.mkdir()
        previous = json.loads(baseline.read_text())
        reports = [
            ('fresh-install', dict(iso_sha256=digest(image), installed_system=self.systems['base']), [
                'installed-candidate-generation', 'installed-recorded-data-volume',
                'installed-storage-capacity', 'installed-private-ssh-rdp-vnc',
                'installed-podman-to-docker-cutover-and-reboot',
                'installed-hosting-and-application-terminal',
                'installed-hosting-pressure-outage-and-recovery', 'unselected-disk',
            ]),
            ('railpack', dict(iso_sha256=digest(image), installed_system=self.systems['base']), [
                'offline-install', 'installed-candidate-generation',
                'railpack-node-build-export-run', 'railpack-python-build-export-run',
                'railpack-rust-build-export-run', 'railpack-unsupported-source-refusal',
                'clean-shutdown', 'unselected-disk',
            ]),
            ('upgrade', dict(iso_sha256=previous['isoSha256'], baseline_system=previous['system'],
                             baseline_manifest_sha256=digest(baseline),
                             update_system=release['system'], update_sha256=release['sha256']), [
                'installed-baseline-ready-for-upgrade', 'signed-https-download-staging-without-live-activation',
                'updated-system-health-and-persistence', 'private-ssh-rdp-vnc-desktop-reboot-owner-choice',
                'owner-rollback-preserves-data', 'unselected-disk',
            ]),
        ]
        for lane, fields, cases in reports:
            fields['results'] = [dict(case=case, result='Passed') for case in cases]
            (proof / f'{lane}.json').write_text(json.dumps(fields))



class Publication(Candidate):
    def test_complete_public_bytes_promote_each_set_then_the_legacy_feed_then_the_iso(self):
        channel.publish(self.folder, self.folder / 'credentials')
        sets = [channel.PREFIX + f'sets/{name}/latest.json' for name in sorted(SETS)]
        listings = [channel.PREFIX + f'sets/{name}/feed-2.json' for name in sorted(SETS)] + [channel.PREFIX + 'feed-2.json']
        self.assertEqual(self.storage.writes,
                         sets + [channel.PREFIX+'latest.json', channel.PREFIX+'latest-iso.json'] + listings)
        for name in SETS:
            archive = self.storage.objects[channel.PREFIX + f'sets/{name}/{self.version}/system.nar.xz']
            self.assertEqual(archive, b'signed system archive of ' + self.systems[name].encode())

    def test_old_devices_keep_the_legacy_feed_of_the_system_with_every_profile(self):
        channel.publish(self.folder, self.folder / 'credentials')
        legacy = verify(self.storage.objects[channel.PREFIX+'latest.json'], self.folder / 'public.pem')
        self.assertEqual(legacy, self.release)
        self.assertNotIn('profiles', legacy)
        self.assertEqual(legacy['system'], self.systems[EVERY])

    def test_each_format_2_feed_offers_the_release_of_its_format_1_feed(self):
        channel.publish(self.folder, self.folder / 'credentials')
        for name in [*SETS, None]:
            prefix = channel.PREFIX + ('' if name is None else f'sets/{name}/')
            offered = verify_listing(self.storage.objects[prefix + 'feed-2.json'], self.folder / 'public.pem',
                                     now=1795000000, profiles=name)
            legacy = verify(self.storage.objects[prefix + 'latest.json'], self.folder / 'public.pem', profiles=name)
            self.assertEqual(offered['target']['sha256'], legacy['sha256'])
            self.assertEqual(offered['withdrawn'], [])

    def test_a_candidate_without_each_set_cannot_publish(self):
        for name in ('base', EVERY):
            with self.subTest(name=name):
                envelope = self.folder / f'package/sets/{name}/latest.json'
                original = envelope.read_bytes()
                envelope.unlink()
                try:
                    with self.assertRaises(OSError):
                        channel.publish(self.folder, self.folder / 'credentials')
                    self.assertEqual(self.storage.objects, {})
                finally:
                    envelope.write_bytes(original)

    def test_a_release_signed_for_another_set_cannot_publish(self):
        envelope = self.folder / 'package/sets/amd/latest.json'
        self.sign(self.sets['nvidia'], envelope)
        with self.assertRaises(ValueError):
            channel.publish(self.folder, self.folder / 'credentials')
        self.assertEqual(self.storage.objects, {})

    def test_a_set_release_of_another_system_cannot_publish(self):
        envelope = self.folder / 'package/sets/intel/latest.json'
        self.sign(dict(self.sets['intel'], system=self.systems['amd']), envelope)
        with self.assertRaisesRegex(ValueError, 'differs from the build of that set'):
            channel.publish(self.folder, self.folder / 'credentials')
        self.assertEqual(self.storage.objects, {})

    def test_a_newer_set_feed_is_never_replaced(self):
        newer = dict(self.sets['amd'], version='20990101000000',
                     url=feed_url('amd').rsplit('/', 1)[0] + '/20990101000000/system.nar.xz')
        scratch = self.folder / 'scratch'
        scratch.mkdir()
        self.sign(newer, scratch / 'latest.json')
        self.storage.objects[channel.PREFIX + 'sets/amd/latest.json'] = (scratch / 'latest.json').read_bytes()
        with self.assertRaisesRegex(ValueError, 'regress'):
            channel.publish(self.folder, self.folder / 'credentials')
        self.assertEqual(self.storage.writes, [])

    def test_a_baseline_of_the_base_set_qualifies_the_update_of_the_base_set(self):
        baseline = self.folder / 'baseline.json'
        previous = json.loads(baseline.read_text())
        installed = dict(system='/nix/store/'+'f'*32+'-nixos-system-anima-AnimaOS', sha256='9'*64, profiles='base')
        baseline.write_text(json.dumps(dict(previous, installed=installed)))
        path = self.folder / 'qualification/upgrade.json'
        report = json.loads(path.read_text())
        report.update(baseline_manifest_sha256=digest(baseline))
        path.write_text(json.dumps(report))
        with self.assertRaisesRegex(ValueError, 'Upgrade report does not match'):
            channel.publish(self.folder, self.folder / 'credentials')
        report.update(baseline_system=installed['system'], update_system=self.systems['base'],
                      update_sha256=self.sets['base']['sha256'])
        path.write_text(json.dumps(report))
        channel.publish(self.folder, self.folder / 'credentials')
        self.assertIn(channel.PREFIX+'latest-iso.json', self.storage.writes)

    def test_corrupt_public_iso_keeps_feeds_unchanged(self):
        self.storage.corrupt = True
        with self.assertRaisesRegex(ValueError, 'Public artifact differs'):
            channel.publish(self.folder, self.folder / 'credentials')
        self.assertEqual(self.storage.writes, [])

    def test_passing_reports_for_different_bytes_cannot_publish(self):
        cases = [('fresh-install', 'installed_system', '/nix/store/wrong'),
                 ('fresh-install', 'iso_sha256', 'f'*64),
                 ('railpack', 'iso_sha256', 'f'*64),
                 ('upgrade', 'update_sha256', 'f'*64),
                 ('upgrade', 'iso_sha256', 'f'*64),
                 ('upgrade', 'baseline_manifest_sha256', 'f'*64)]
        for lane, field, value in cases:
            with self.subTest(lane=lane, field=field):
                path = self.folder / f'qualification/{lane}.json'
                original = path.read_text()
                report = json.loads(original)
                report[field] = value
                path.write_text(json.dumps(report))
                try:
                    with self.assertRaisesRegex(ValueError, 'report does not match'):
                        channel.publish(self.folder, self.folder / 'credentials')
                    self.assertEqual(self.storage.objects, {})
                finally:
                    path.write_text(original)
                    self.storage.objects.clear()
                    self.storage.writes.clear()

    def test_qualification_requires_cutover_pressure_recovery_and_rollback(self):
        for lane, case in [('fresh-install', 'installed-podman-to-docker-cutover-and-reboot'),
                           ('fresh-install', 'installed-hosting-pressure-outage-and-recovery'),
                           ('upgrade', 'owner-rollback-preserves-data')]:
            with self.subTest(case=case):
                path = self.folder / f'qualification/{lane}.json'
                original = path.read_text()
                report = json.loads(original)
                report['results'] = [entry for entry in report['results'] if entry['case'] != case]
                path.write_text(json.dumps(report))
                try:
                    with self.assertRaisesRegex(ValueError, 'requires every release check'):
                        channel.publish(self.folder, self.folder / 'credentials')
                    self.assertEqual(self.storage.objects, {})
                finally:
                    path.write_text(original)

    def test_qualification_requires_the_railpack_build_and_refusal_cases(self):
        path = self.folder / 'qualification/railpack.json'
        original = path.read_text()
        for case in ('railpack-rust-build-export-run', 'railpack-unsupported-source-refusal'):
            with self.subTest(case=case):
                report = json.loads(original)
                report['results'] = [entry for entry in report['results'] if entry['case'] != case]
                path.write_text(json.dumps(report))
                with self.assertRaisesRegex(ValueError, 'Railpack report requires every release check'):
                    channel.publish(self.folder, self.folder / 'credentials')
                self.assertEqual(self.storage.objects, {})

    def test_changed_generated_inputs_cannot_publish(self):
        (self.folder / 'build-inputs.json').write_text('{"sourceRevision":"' + 'b'*40 + '"}')
        with self.assertRaisesRegex(ValueError, 'Generated build inputs differ'):
            channel.publish(self.folder, self.folder / 'credentials')
        self.assertEqual(self.storage.objects, {})

    def test_changed_same_version_baseline_iso_keeps_feeds_unchanged(self):
        self.storage.objects[channel.PREFIX+'latest-iso.json'] = b'{"version":"20250101000000","sha256":"changed"}'
        with self.assertRaisesRegex(ValueError, 'Channel bytes changed'):
            channel.publish(self.folder, self.folder / 'credentials')
        self.assertEqual(self.storage.writes, [])

    def test_newer_channel_is_never_replaced(self):
        self.storage.objects[channel.PREFIX+'latest-iso.json'] = b'{"version":"20990101000000"}'
        with self.assertRaisesRegex(ValueError, 'regress'):
            channel.publish(self.folder, self.folder / 'credentials')
        self.assertEqual(self.storage.writes, [])

    def test_manual_release_during_upload_keeps_its_pointer(self):
        self.storage.race = True
        with self.assertRaisesRegex(ValueError, 'regress|changed during upload'):
            channel.publish(self.folder, self.folder / 'credentials')
        self.assertEqual(self.storage.writes, [])


class Baseline(Candidate):
    """The upgrade lane installs the public ISO and follows the feed that its VM install follows."""

    def publish_public(self, *, with_sets):
        image = b'public ISO fixture'
        self.storage.objects[channel.PREFIX + self.version + '/anima-os-x86_64.iso'] = image
        iso = dict(version=self.version, url=channel.BASE + '/' + self.version + '/anima-os-x86_64.iso',
                   bytes=len(image), sha256=__import__('hashlib').sha256(image).hexdigest())
        self.storage.objects[channel.PREFIX + 'latest-iso.json'] = json.dumps(iso).encode()
        self.storage.objects[channel.PREFIX + 'latest.json'] = (self.folder / 'package/latest.json').read_bytes()
        if with_sets:
            for name in SETS:
                self.storage.objects[channel.PREFIX + f'sets/{name}/latest.json'] = \
                    (self.folder / f'package/sets/{name}/latest.json').read_bytes()

    def test_an_iso_from_before_the_sets_follows_the_legacy_feed(self):
        self.publish_public(with_sets=False)
        channel.baseline(self.folder / 'public')
        recorded = json.loads((self.folder / 'public/baseline.json').read_text())
        self.assertNotIn('installed', recorded)
        self.assertEqual(recorded['system'], self.systems[EVERY])

    def test_an_iso_with_sets_installs_and_follows_the_base_system_in_a_vm(self):
        self.publish_public(with_sets=True)
        channel.baseline(self.folder / 'public')
        recorded = json.loads((self.folder / 'public/baseline.json').read_text())
        self.assertEqual(recorded['installed'], self.sets['base'])
        self.assertEqual(recorded['sha256'], self.release['sha256'])

    def test_set_feeds_of_another_version_wait_for_the_publisher(self):
        self.publish_public(with_sets=True)
        older = dict(self.sets['base'], version='20251231000000',
                     url=feed_url('base').rsplit('/', 1)[0] + '/20251231000000/system.nar.xz')
        scratch = self.folder / 'scratch'
        scratch.mkdir()
        self.sign(older, scratch / 'latest.json')
        self.storage.objects[channel.PREFIX + 'sets/base/latest.json'] = (scratch / 'latest.json').read_bytes()
        with self.assertRaisesRegex(ValueError, 'wait for the publisher'):
            channel.baseline(self.folder / 'public')


if __name__ == '__main__':
    unittest.main()
