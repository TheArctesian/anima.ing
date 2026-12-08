"""Only authentic, compatible release metadata may authorize downloaded system code."""
import base64
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
import re
from feed import FEED, USER_AGENT, validate, verify
from package import lifetime

ROOT = Path(__file__).resolve().parents[2]
CASES = json.loads((ROOT/'crates/anima-os-update/tests/feed-cases.json').read_text())


class SharedRules(unittest.TestCase):
    def test_the_publisher_decides_each_shared_feed_case_as_the_updater_does(self):
        for case in CASES['cases']:
            payload = dict(CASES['base'], **case.get('set', {}))
            for field in case.get('remove', []):
                del payload[field]
            with self.subTest(case['name']):
                try:
                    validate(payload, case['now'])
                    accepted = True
                except (ValueError, KeyError, TypeError):
                    accepted = False
                self.assertEqual(accepted, case['accept'])

    def test_the_publisher_names_itself_as_the_device_updater_does(self):
        source = (ROOT/'crates/anima-os-update/src/feed.rs').read_text()
        self.assertEqual(re.search(r'USER_AGENT: &str = "([^"]+)"', source).group(1), USER_AGENT)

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
            subprocess.run(['openssl','genpkey','-algorithm','RSA','-pkeyopt','rsa_keygen_bits:2048','-out',str(key)],check=True,capture_output=True)
            with self.assertRaisesRegex(ValueError,'signature'):
                verify(json.dumps(sign(release)),public)


if __name__=='__main__':
    unittest.main()
