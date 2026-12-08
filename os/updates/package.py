"""Build a signed update delivery directory from a completed local Nix system closure."""
import argparse
import base64
from datetime import datetime, timezone
import json
from pathlib import Path
import re
import subprocess
from feed import CHANNEL, LONGEST_VALIDITY, digest, validate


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


def build(system, destination, key, expires_in_days=None, chosen_version=None):
    issued = datetime.now(timezone.utc)
    version = release_version(chosen_version, issued)
    folder = destination / version
    folder.mkdir(parents=True, exist_ok=False)
    paths = subprocess.check_output(['nix-store', '--query', '--requisites', str(system)], text=True).splitlines()
    archive = folder / 'system.nar.xz'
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
    release = {'format': 1, 'version': version, 'arch': 'x86_64-linux', 'channel': 'preview', 'system': str(system),
               'sha256': digest(archive), 'bytes': archive.stat().st_size, 'unpackedBytes': unpacked,
               'url': CHANNEL+version+'/system.nar.xz', **lifetime(int(issued.timestamp()), expires_in_days)}
    validate(release, int(issued.timestamp()))
    payload = folder / 'manifest.json'
    payload.write_text(json.dumps(release, sort_keys=True))
    signature = subprocess.check_output(['openssl', 'dgst', '-sha256', '-sign', str(key), str(payload)])
    envelope = {'payload': base64.b64encode(payload.read_bytes()).decode(), 'signature': base64.b64encode(signature).decode()}
    (destination/'latest.json').write_text(json.dumps(envelope)+'\n')
    print(json.dumps({'version': version, 'artifact': str(archive), 'bytes': release['bytes']}))


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('system', type=Path)
    parser.add_argument('destination', type=Path)
    parser.add_argument('--key', type=Path, required=True)
    parser.add_argument('--expires-in-days', type=int,
                        help='sign a feed lifetime; only after every device runs an updater that accepts it')
    parser.add_argument('--version',
                        help='the release version chosen before the build; the installed system records it')
    args = parser.parse_args()
    build(args.system.resolve(), args.destination, args.key, args.expires_in_days, args.version)
