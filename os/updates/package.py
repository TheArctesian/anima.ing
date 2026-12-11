"""Build a signed update delivery directory from a completed local Nix system closure.

With --profiles SET the release goes to the feed of that set of hardware profiles (sets/SET/);
--legacy also signs the same archive for the legacy feed, which devices installed before the
profiles follow (OS3-R21, OD-AOS14 A). With neither, the release goes to the legacy feed alone.
"""
import argparse
import base64
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import subprocess
from feed import EVERY, LONGEST_VALIDITY, digest, feed_url, folder, validate


def lifetime(issued, days):
    """The signed feed lifetime. Old updaters refuse these fields: see os/ISO.md, "Signed feed lifetime"."""
    if days is None:
        return {}
    if not 0 < days <= LONGEST_VALIDITY // 86400:
        raise ValueError('The feed lifetime must be between 1 and 400 days')
    return {'issuedAt': issued, 'expiresAt': issued + days * 86400}


def release_version(chosen, issued):
    """The version that the release build chose before the build, or the issue time for a local package."""
    if chosen is None:
        return issued.strftime('%Y%m%d%H%M%S')
    if not re.fullmatch(r'[0-9]{14}', chosen):
        raise ValueError('The release version must be 14 digits (UTC YYYYMMDDHHMMSS)')
    if chosen > issued.strftime('%Y%m%d%H%M%S'):
        raise ValueError('The release version is later than the time of signing')
    return chosen


def export(system, archive):
    """Write the compressed closure of `system` to `archive` and return its size before compression."""
    paths = subprocess.check_output(['nix-store', '--query', '--requisites', str(system)], text=True).splitlines()
    process = subprocess.Popen(['nix-store', '--export', *paths], stdout=subprocess.PIPE)
    unpacked = 0
    with archive.open('wb') as output:
        compressor = subprocess.Popen(['xz', '--threads=4', '-1', '--stdout'], stdin=subprocess.PIPE, stdout=output)
        try:
            while chunk := process.stdout.read(1024*1024):
                unpacked += len(chunk); compressor.stdin.write(chunk)
            compressor.stdin.close()
            if compressor.wait() or process.wait():
                raise RuntimeError('System export or compression failed')
        finally:
            for child in (process, compressor):
                if child.poll() is None:
                    child.kill(); child.wait()
    return unpacked


def sign(release, directory, envelope, key):
    """Keep the signed payload in `directory` and write its signed envelope to `envelope`."""
    payload = directory / 'manifest.json'
    payload.write_text(json.dumps(release, sort_keys=True))
    signature = subprocess.check_output(['openssl', 'dgst', '-sha256', '-sign', str(key), str(payload)])
    signed = {'payload': base64.b64encode(payload.read_bytes()).decode(), 'signature': base64.b64encode(signature).decode()}
    envelope.write_text(json.dumps(signed)+'\n')


def feeds(destination, profiles, legacy):
    """The feeds that one archive serves: (set or None, folder of the feed). See os/ISO.md, "One feed for each set"."""
    if profiles is None:
        return [(None, destination)]
    if legacy and profiles != EVERY:
        raise ValueError('Only the system with every hardware profile serves the legacy feed')
    folder(profiles)
    return [(profiles, destination / 'sets' / profiles)] + ([(None, destination)] if legacy else [])


def build(system, destination, key, expires_in_days=None, chosen_version=None, profiles=None, legacy=False):
    issued = datetime.now(timezone.utc)
    version = release_version(chosen_version, issued)
    served = feeds(destination, profiles, legacy)
    archive = None
    for name, root in served:
        target = root / version
        target.mkdir(parents=True, exist_ok=False)
        if archive is None:
            archive = target / 'system.nar.xz'
            unpacked = export(system, archive)
            sha256 = digest(archive)
        else:
            # The legacy feed names its own address, so it holds the same bytes under it.
            os.link(archive, target / 'system.nar.xz')
        release = {'format': 1, 'version': version, 'arch': 'x86_64-linux', 'channel': 'preview', 'system': str(system),
                   'sha256': sha256, 'bytes': archive.stat().st_size, 'unpackedBytes': unpacked,
                   'url': folder(name)+version+'/system.nar.xz', **lifetime(int(issued.timestamp()), expires_in_days)}
        if name is not None:
            release['profiles'] = name
        validate(release, int(issued.timestamp()), name)
        sign(release, target, root / 'latest.json', key)
    print(json.dumps({'version': version, 'artifact': str(archive), 'bytes': archive.stat().st_size,
                      'feeds': [feed_url(name) for name, _ in served]}))


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('system', type=Path)
    parser.add_argument('destination', type=Path)
    parser.add_argument('--key', type=Path, required=True)
    parser.add_argument('--expires-in-days', type=int,
                        help='sign a feed lifetime; only after every device runs an updater that accepts it')
    parser.add_argument('--version',
                        help='the release version chosen before the build; the installed system records it')
    parser.add_argument('--profiles',
                        help='the set of hardware profiles of the system; its devices follow sets/SET/latest.json')
    parser.add_argument('--legacy', action='store_true',
                        help='also serve the legacy feed; only for the set with every profile')
    args = parser.parse_args()
    if args.legacy and args.profiles is None:
        parser.error('--legacy needs --profiles ' + EVERY)
    build(args.system.resolve(), args.destination, args.key, args.expires_in_days, args.version,
          args.profiles, args.legacy)
