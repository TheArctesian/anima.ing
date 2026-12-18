"""Only authentic, compatible release metadata may authorize downloaded system code."""
import base64
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
import re
from feed import EVERY, FEED, SETS, USER_AGENT, choose, feed_url, listing_url, validate, validate_listing, verify
from package import lifetime

ROOT = Path(__file__).resolve().parents[2]
CASES = json.loads((ROOT/'crates/anima-os-update/tests/feed-cases.json').read_text())
LISTING = json.loads((ROOT/'crates/anima-os-update/tests/feed-2-cases.json').read_text())


class SharedRules(unittest.TestCase):
    def test_the_publisher_decides_each_shared_feed_case_as_the_updater_does(self):
        for case in CASES['cases']:
            payload = dict(CASES['base'], **case.get('set', {}))
            for field in case.get('remove', []):
                del payload[field]
            with self.subTest(case['name']):
                try:
                    validate(payload, case['now'], case.get('feed'))
                    accepted = True
                except (ValueError, KeyError, TypeError):
                    accepted = False
                self.assertEqual(accepted, case['accept'])

    def test_the_publisher_decides_each_shared_format_2_case_as_the_updater_does(self):
        for case in LISTING['cases']:
            payload = dict(LISTING['base'], **case.get('set', {}))
            for field in case.get('remove', []):
                del payload[field]
            with self.subTest(case['name']):
                try:
                    validate_listing(payload, case['now'], case.get('feed'))
                    accepted = True
                except (ValueError, KeyError, TypeError):
                    accepted = False
                self.assertEqual(accepted, case['accept'])

    def test_a_format_2_device_takes_the_lowest_floor_above_it_else_the_target(self):
        floor = dict(LISTING['base']['target'], version='20261101000000',
                     url=FEED.rsplit('/', 1)[0] + '/20261101000000/system.nar.xz')
        listing = dict(LISTING['base'], floors=[floor])
        self.assertEqual(choose(listing, '20261001000000')['version'], '20261101000000')
        self.assertEqual(choose(listing, '20261101000000')['version'], '20261121000000')
        self.assertEqual(choose(listing, None)['version'], '20261101000000')
        self.assertEqual(listing_url(), 'https://releases.anima.ing/os/preview/x86_64-linux/feed-2.json')

    def test_the_publisher_names_itself_as_the_device_updater_does(self):
        source = (ROOT/'crates/anima-os-update/src/feed.rs').read_text()
        self.assertEqual(re.search(r'USER_AGENT: &str = "([^"]+)"', source).group(1), USER_AGENT)

    def test_the_publisher_names_each_set_as_the_flake_and_the_device_do(self):
        nix = (ROOT/'os/profiles/default.nix').read_text()
        names = re.search(r'names = \[([^\]]*)\]', nix).group(1).split()
        self.assertEqual(tuple(name.strip('"') for name in names), ('amd', 'intel', 'nvidia'))
        self.assertEqual(SETS, ('base', 'amd', 'intel', 'nvidia', 'amd-intel', 'amd-nvidia',
                                'intel-nvidia', 'amd-intel-nvidia'))
        self.assertEqual(EVERY, 'amd-intel-nvidia')

    def test_a_device_without_a_set_keeps_the_feed_address_it_always_read(self):
        self.assertEqual(feed_url(), 'https://releases.anima.ing/os/preview/x86_64-linux/latest.json')
        self.assertEqual(feed_url(), FEED)
        self.assertEqual(feed_url('intel-nvidia'),
                         'https://releases.anima.ing/os/preview/x86_64-linux/sets/intel-nvidia/latest.json')
        for unknown in ('nvidia-amd', '../base', '', 'AMD'):
            with self.subTest(unknown=unknown), self.assertRaises(ValueError):
                feed_url(unknown)

    def test_a_signed_lifetime_is_written_only_when_asked_and_always_holds_at_issue(self):
        self.assertEqual(lifetime(1795000000, None), {})
        signed = dict(CASES['base'], **lifetime(1795000000, 60))
        self.assertEqual(signed['expiresAt'] - signed['issuedAt'], 60 * 86400)
        validate(signed, 1795000000)
        for days in (0, 401):
            with self.assertRaises(ValueError):
                lifetime(1795000000, days)


class SignedRelease(unittest.TestCase):
    def test_tampering_wrong_key_and_signed_incompatible_payloads_are_rejected(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            key, public, payload = root/'private.pem', root/'public.pem', root/'manifest.json'
            subprocess.run(['openssl','genpkey','-algorithm','RSA','-pkeyopt','rsa_keygen_bits:2048','-out',str(key)],check=True,capture_output=True)
            subprocess.run(['openssl','pkey','-in',str(key),'-pubout','-out',str(public)],check=True,capture_output=True)
            release = {'format':1,'version':'20261120000000','arch':'x86_64-linux','channel':'preview',
                       'system':'/nix/store/'+'a'*32+'-nixos-system-anima-Preview','sha256':'a'*64,
                       'bytes':1024,'unpackedBytes':4096,'url':FEED.rsplit('/',1)[0]+'/20261120000000/system.nar.xz'}
            def sign(value):
                payload.write_text(json.dumps(value))
                signature=subprocess.check_output(['openssl','dgst','-sha256','-sign',str(key),str(payload)])
                return {'payload':base64.b64encode(payload.read_bytes()).decode(),'signature':base64.b64encode(signature).decode()}
            good=sign(release)
            self.assertEqual(verify(json.dumps(good),public)['system'],release['system'])
            bad=dict(good,payload=base64.b64encode(b'{}').decode())
            with self.assertRaisesRegex(ValueError,'signature'):
                verify(json.dumps(bad),public)
            for field,value in [('arch','aarch64-linux'),('url','https://example.org/system.nar.xz'),('system','/tmp/system'),('bytes',-1)]:
                with self.subTest(field=field),self.assertRaises(ValueError):
                    verify(json.dumps(sign(dict(release,**{field:value}))),public)
            expiring=sign(dict(release,issuedAt=1795000000,expiresAt=1797000000))
            self.assertEqual(verify(json.dumps(expiring),public,now=1796000000)['expiresAt'],1797000000)
            with self.assertRaisesRegex(ValueError,'expired'):
                verify(json.dumps(expiring),public,now=1797000000)
            repeated=json.dumps(good)[:-1]+',"signature":"'+good['signature']+'"}'
            with self.assertRaises(ValueError):
                verify(repeated,public)
            with self.assertRaises(ValueError):
                verify(json.dumps(dict(good,extra='x')),public)
            amd=dict(release,profiles='amd',url=feed_url('amd').rsplit('/',1)[0]+'/20261120000000/system.nar.xz')
            signed_amd=json.dumps(sign(amd))
            self.assertEqual(verify(signed_amd,public,profiles='amd'),amd)
            for profiles in (None,'nvidia',EVERY):
                with self.subTest(profiles=profiles),self.assertRaises(ValueError):
                    verify(signed_amd,public,profiles=profiles)
            with self.assertRaises(ValueError):
                verify(json.dumps(good),public,profiles=EVERY)
            subprocess.run(['openssl','genpkey','-algorithm','RSA','-pkeyopt','rsa_keygen_bits:2048','-out',str(key)],check=True,capture_output=True)
            with self.assertRaisesRegex(ValueError,'signature'):
                verify(json.dumps(sign(release)),public)


if __name__=='__main__':
    unittest.main()
