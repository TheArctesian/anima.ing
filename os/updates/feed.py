"""Authenticate the hosted preview manifest before trusting any release fields.

The rules match the device updater (crates/anima-os-update/src/feed.rs); both decide
crates/anima-os-update/tests/feed-cases.json the same way (OS3-R15). A device of a set of hardware
profiles follows sets/<set>/latest.json; a device installed before the profiles follows the
legacy feed, whose release names no set (OS3-R21, OD-AOS14 A).
"""
import base64
import hashlib
import json
from itertools import combinations
from pathlib import Path
import re
import subprocess
import tempfile
import time
import urllib.request

FEED = 'https://releases.anima.ing/os/preview/x86_64-linux/latest.json'
CHANNEL = FEED.rsplit('/', 1)[0] + '/'
KEY = Path(__file__).resolve().parents[1] / 'release/signing/preview-public.pem'
USER_AGENT = 'AnimaOS-Updater/2'
LONGEST_VALIDITY = 400 * 86400
REQUIRED = {'format', 'version', 'arch', 'channel', 'system', 'sha256', 'bytes', 'unpackedBytes', 'url'}
LIFETIME = {'issuedAt', 'expiresAt'}
# The hardware profiles in the order of os/profiles/default.nix; a set joins its names with '-'
# and the empty set is 'base', as crates/anima-os-hardware names them.
PROFILES = ('amd', 'intel', 'nvidia')
SETS = tuple('-'.join(chosen) or 'base' for size in range(len(PROFILES) + 1)
             for chosen in combinations(PROFILES, size))
# The set of the system with every profile: the legacy feed carries it.
EVERY = '-'.join(PROFILES)


def folder(profiles=None):
    """The address under which the feed of a set, or the legacy feed (None), keeps its files."""
    if profiles is None:
        return CHANNEL
    if profiles not in SETS:
        raise ValueError('The set of hardware profiles is unknown.')
    return CHANNEL + 'sets/' + profiles + '/'


def feed_url(profiles=None):
    return folder(profiles) + 'latest.json'


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def fetch(url, output, limit):
    if not url.startswith(CHANNEL):
        raise ValueError('The update address is outside the Anima OS preview channel.')
    request = urllib.request.Request(url, headers={'User-Agent': USER_AGENT})
    with urllib.request.build_opener(NoRedirect()).open(request, timeout=30) as response:
        count = 0
        while chunk := response.read(1024 * 1024):
            count += len(chunk)
            if count > limit:
                raise ValueError('The update exceeded its declared size.')
            output.write(chunk)
    return count


def _unique(pairs):
    names = [name for name, _ in pairs]
    if len(names) != len(set(names)):
        raise ValueError('The update feed repeats a field.')
    return dict(pairs)


def _whole(value, low, high):
    return type(value) is int and low <= value <= high


def _lifetime(release, now):
    issued, expires = release.get('issuedAt'), release.get('expiresAt')
    if issued is None and expires is None:
        return
    if not (_whole(issued, 0, 2**64 - 1) and _whole(expires, 0, 2**64 - 1)
            and issued < expires and expires - issued <= LONGEST_VALIDITY):
        raise ValueError('The signed release is not compatible with this preview.')
    if now >= expires:
        raise ValueError('The signed update feed has expired.')


def validate(release, now, profiles=None):
    """Decide one signed payload at Unix time `now` for a device of the set `profiles`, or for a
    device installed before the profiles (None), exactly as the device updater does."""
    if (not isinstance(release, dict) or not REQUIRED <= release.keys() <= REQUIRED | LIFETIME | {'profiles'}
            or release.get('profiles') != profiles
            or type(release['format']) is not int or release['format'] != 1
            or release['arch'] != 'x86_64-linux' or release['channel'] != 'preview'
            or not isinstance(release['version'], str) or not re.fullmatch(r'[0-9]{14}', release['version'])
            or not isinstance(release['system'], str)
            or not re.fullmatch(r'/nix/store/[a-z0-9]{32}-nixos-system-anima-[A-Za-z0-9.+_-]+', release['system'])
            or not isinstance(release['sha256'], str) or not re.fullmatch(r'[a-f0-9]{64}', release['sha256'])
            or not _whole(release['bytes'], 1, 32 * 1024**3)
            or not _whole(release['unpackedBytes'], 1, 80 * 1024**3)
            or release['url'] != folder(profiles) + release['version'] + '/system.nar.xz'):
        raise ValueError('The signed release is not compatible with this preview.')
    _lifetime(release, now)
    return release


def verify(envelope, key=KEY, now=None, profiles=None):
    try:
        signed = json.loads(envelope, object_pairs_hook=_unique)
        if not isinstance(signed, dict) or signed.keys() != {'payload', 'signature'}:
            raise ValueError('The update signature envelope is invalid.')
        payload = base64.b64decode(signed['payload'], validate=True)
        signature = base64.b64decode(signed['signature'], validate=True)
        with tempfile.TemporaryDirectory() as directory:
            data, proof = Path(directory)/'payload', Path(directory)/'signature'
            data.write_bytes(payload); proof.write_bytes(signature)
            result = subprocess.run(['openssl', 'dgst', '-sha256', '-verify', str(key), '-signature', str(proof), str(data)], capture_output=True)
            if result.returncode:
                raise ValueError('Update signature verification failed.')
        release = json.loads(payload, object_pairs_hook=_unique)
        return validate(release, int(time.time()) if now is None else now, profiles)
    except (KeyError, TypeError, json.JSONDecodeError) as error:
        raise ValueError('The update feed is invalid.') from error


def digest(path):
    with path.open('rb') as source:
        return hashlib.file_digest(source, 'sha256').hexdigest()
