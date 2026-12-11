"""Record the source and matching artifacts from one completed build."""
import json
from pathlib import Path
import subprocess
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'updates'))
from feed import EVERY, SETS, digest, verify

PRIVATE_ACCESS_FILES = ('private-access.test', 'test-tools.json', 'test-tools.nar')


def private_access_hashes(folder):
    return {name: digest(folder / 'package' / name) for name in PRIVATE_ACCESS_FILES}


def fingerprint():
    import hashlib
    tree = subprocess.check_output(['git', 'ls-tree', '-r', 'HEAD', '--',
                                    'os', 'crates', 'link', 'Cargo.toml',
                                    'Cargo.lock', 'rust-toolchain.toml', '.cargo', 'quality/bin/rustc-cache.sh',
                                    '.github/workflows/os-release.yml'])
    return hashlib.sha256(tree).hexdigest()


def built(folder):
    revision = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
    inputs = folder / 'build-inputs.json'
    if json.loads(inputs.read_text())['sourceRevision'] != revision:
        raise ValueError('Generated build inputs belong to a different candidate')
    receipt = dict(sourceRevision=revision, sourceFingerprint=fingerprint(),
                   system=str((folder / 'system').resolve()),
                   isoSha256=digest(folder / 'anima-os-x86_64.iso'), buildInputsSha256=digest(inputs))
    sets = set_systems(folder, receipt['system'])
    if sets is not None:
        receipt['sets'] = sets
    return receipt


def set_systems(folder, system):
    """The system of each set of hardware profiles that assemble.sh linked under `systems/`, or None
    for a build without sets (the upgrade rehearsal)."""
    systems = folder / 'systems'
    if not systems.is_dir():
        return None
    sets = {path.name: str(path.resolve()) for path in sorted(systems.iterdir())}
    if sorted(sets) != sorted(SETS):
        raise ValueError('The build has no system for each set of hardware profiles')
    if sets[EVERY] != system:
        raise ValueError('The system with every hardware profile differs from the built system')
    return sets


def vm_system(receipt):
    """The system that the installer takes in a VM: its display needs no GPU profile, so the set is base."""
    return receipt['sets']['base'] if 'sets' in receipt else receipt['system']


def write(folder, unsigned=False, test_tools=False):
    receipt = built(folder)
    if test_tools:
        receipt['testToolsSha256'] = private_access_hashes(folder)
    if unsigned:
        path = folder / 'candidate.json'
    else:
        release = verify((folder / 'package/latest.json').read_bytes())
        if release['system'] != receipt['system']:
            raise ValueError('ISO system and update system differ')
        chosen = json.loads((folder / 'build-inputs.json').read_text()).get('releaseVersion')
        if chosen != release['version']:
            raise ValueError('The signed package version differs from the installed release version')
        receipt['version'] = release['version']
        signed_sets(folder, receipt)
        path = folder / 'release.json'
    path.write_text(json.dumps(receipt, indent=2) + '\n')


def read_candidate(folder, *, unsigned=False, test_tools=False):
    name = 'candidate.json' if unsigned else 'release.json'
    receipt = json.loads((folder / name).read_text())
    inputs = folder / 'build-inputs.json'
    if (digest(inputs) != receipt['buildInputsSha256'] or
            json.loads(inputs.read_text())['sourceRevision'] != receipt['sourceRevision']):
        raise ValueError('Generated build inputs differ from the candidate receipt')
    if digest(folder / 'anima-os-x86_64.iso') != receipt['isoSha256']:
        raise ValueError('Candidate ISO bytes differ from the build receipt')
    tools = receipt.get('testToolsSha256')
    if test_tools and tools is None:
        raise ValueError('Candidate has no recorded private-access test tools')
    if tools is not None and tools != private_access_hashes(folder):
        raise ValueError('Private-access test tools differ from the candidate receipt')
    return receipt


def matching_archive(feed, release):
    archive = feed / release['version'] / 'system.nar.xz'
    if archive.stat().st_size != release['bytes'] or digest(archive) != release['sha256']:
        raise ValueError('Candidate update bytes differ from the signed package')


def signed_update(folder, *, key=None):
    """The signed release of the legacy feed, which devices installed before the profiles follow."""
    envelope = (folder / 'package/latest.json').read_bytes()
    release = verify(envelope) if key is None else verify(envelope, key=key)
    matching_archive(folder / 'package', release)
    return release


def signed_sets(folder, receipt, *, key=None):
    """The signed release of each set of hardware profiles, checked against the system that the
    build recorded for the set, the release version and the archive bytes (OS3-R21)."""
    systems = receipt.get('sets')
    if systems is None:
        raise ValueError('A signed release needs the system of each set of hardware profiles')
    releases = {}
    for name, system in sorted(systems.items()):
        feed = folder / 'package/sets' / name
        envelope = (feed / 'latest.json').read_bytes()
        release = verify(envelope, profiles=name) if key is None else verify(envelope, key=key, profiles=name)
        if release['system'] != system or release['version'] != receipt['version']:
            raise ValueError('The signed release of a set differs from the build of that set')
        matching_archive(feed, release)
        releases[name] = release
    return releases


def signed_candidate(folder, *, test_tools=False):
    """The receipt, the signed legacy release and the signed release of each set."""
    receipt = read_candidate(folder, test_tools=test_tools)
    release = signed_update(folder)
    if receipt['version'] != release['version'] or receipt['system'] != release['system']:
        raise ValueError('Build provenance does not match signed package')
    return receipt, release, signed_sets(folder, receipt)


if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument('folder', type=Path)
    parser.add_argument('--unsigned', action='store_true')
    parser.add_argument('--test-tools', action='store_true')
    args = parser.parse_args()
    write(args.folder, args.unsigned, args.test_tools)
