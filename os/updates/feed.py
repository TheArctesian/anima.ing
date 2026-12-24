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
    """The format 1 feed, which the updaters before format 2 read."""
    return folder(profiles) + 'latest.json'


def listing_url(profiles=None):
    """The format 2 feed (AOS-027), the only feed that a format 2 updater reads."""
    return folder(profiles) + 'feed-2.json'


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
            or type(release['format']) is not int or release['format'] not in (1, 2)
            or (release['format'] == 2 and 'issuedAt' not in release)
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


ENTRY = ('version', 'system', 'sha256', 'bytes', 'unpackedBytes', 'url')
FLOORS = 32
WITHDRAWN = 256


def _incompatible():
    return ValueError('The signed update feed is not compatible with this preview.')


def release_of(listing, entry):
    """The release that one entry of a format 2 feed offers, as the device updater builds it."""
    if not isinstance(entry, dict) or not set(ENTRY) <= entry.keys():
        raise _incompatible()
    release = {'format': 2, 'arch': listing['arch'], 'channel': listing['channel'],
               'issuedAt': listing['issuedAt'], 'expiresAt': listing['expiresAt'],
               **{name: entry[name] for name in ENTRY}}
    if listing.get('profiles') is not None:
        release['profiles'] = listing['profiles']
    return release


def validate_listing(listing, now, profiles=None):
    """Decide one format 2 payload (AOS-027) exactly as the device updater does: members that it
    does not know are ignored, each offered release follows the release rules, the floors rise
    below the target and no offered release is withdrawn."""
    if not isinstance(listing, dict) or not {'format', 'arch', 'channel', 'issuedAt', 'expiresAt', 'target'} <= listing.keys():
        raise _incompatible()
    floors, withdrawn = listing.get('floors', []), listing.get('withdrawn', [])
    if (type(listing['format']) is not int or listing['format'] != 2
            or not isinstance(floors, list) or len(floors) > FLOORS
            or not isinstance(withdrawn, list) or len(withdrawn) > WITHDRAWN
            or not all(isinstance(v, str) and re.fullmatch(r'[0-9]{14}', v) for v in withdrawn)):
        raise _incompatible()
    versions = []
    for entry in [*floors, listing['target']]:
        release = release_of(listing, entry)
        validate(release, now, profiles)
        if release['version'] in withdrawn:
            raise _incompatible()
        versions.append(release['version'])
    if any(low >= high for low, high in zip(versions, versions[1:])):
        raise _incompatible()
    return listing


def choose(listing, installed):
    """The lowest floor above `installed`, else the target; with no known version, the lowest floor."""
    for floor in listing.get('floors', []):
        if installed is None or floor['version'] > installed:
            return release_of(listing, floor)
    return release_of(listing, listing['target'])


def _signed(envelope, key):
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
    return json.loads(payload, object_pairs_hook=_unique)


def verify_listing(envelope, key=KEY, now=None, profiles=None):
    try:
        return validate_listing(_signed(envelope, key), int(time.time()) if now is None else now, profiles)
    except (KeyError, TypeError, json.JSONDecodeError) as error:
        raise ValueError('The update feed is invalid.') from error


def verify(envelope, key=KEY, now=None, profiles=None):
    try:
        release = _signed(envelope, key)
        return validate(release, int(time.time()) if now is None else now, profiles)
    except (KeyError, TypeError, json.JSONDecodeError) as error:
        raise ValueError('The update feed is invalid.') from error


def digest(path):
    with path.open('rb') as source:
        return hashlib.file_digest(source, 'sha256').hexdigest()
