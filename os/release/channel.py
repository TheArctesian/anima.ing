"""Read and promote the OS preview channel after public byte verification."""
import argparse
import io
import json
from pathlib import Path
import sys
from urllib.error import HTTPError
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'updates'))
from feed import FEED, choose, digest, feed_url, fetch, listing_url, verify, verify_listing
from publish import client, ClientError, TransferConfig
from qualification import qualified_baseline
from receipt import signed_candidate

PREFIX = 'os/preview/x86_64-linux/'
BASE = FEED.rsplit('/', 1)[0]
BUCKET = 'anima-releases'
# The set that the installer takes in a VM of the release workflow: its display needs no GPU profile.
VM_SET = 'base'


def feed_name(profiles=None):
    """The object of the feed of a set, or of the legacy feed (None), under PREFIX."""
    return feed_url(profiles).removeprefix(BASE + '/')


def listing_name(profiles=None):
    """The object of the format 2 feed of a set, or of the legacy feed (None), under PREFIX (AOS-027)."""
    return listing_url(profiles).removeprefix(BASE + '/')


def public_json(name):
    body = io.BytesIO()
    fetch(BASE + '/' + name, body, 65536)
    return json.loads(body.getvalue())


def public_feed(profiles=None):
    """The verified release of a public feed, or None when the feed does not exist."""
    try:
        signed = public_json(feed_name(profiles))
    except HTTPError as error:
        if error.code != 404:
            raise
        error.close()
        return None
    return verify(json.dumps(signed).encode(), profiles=profiles)


def baseline(destination):
    release = public_feed()
    if release is None:
        raise ValueError('The public channel has no update feed')
    # An ISO with sets installs the base system in a VM, which then follows the feed of base.
    installed = public_feed(VM_SET)
    if installed is not None and installed['version'] != release['version']:
        raise ValueError('The public feeds of the sets and the legacy feed differ; wait for the publisher to finish')
    iso = public_json('latest-iso.json')
    if iso['version'] != release['version']:
        raise ValueError('The public ISO and update feeds differ; wait for the publisher to finish')
    expected = BASE + '/' + release['version'] + '/anima-os-x86_64.iso'
    if iso['url'] != expected or not 0 < iso['bytes'] <= 32 * 1024**3:
        raise ValueError('Invalid baseline ISO address or size')
    destination.mkdir(parents=True, exist_ok=True)
    path = destination / 'baseline.iso'
    with path.open('wb') as output:
        size = fetch(expected, output, iso['bytes'])
    if size != iso['bytes'] or digest(path) != iso['sha256']:
        raise ValueError('Baseline ISO checksum mismatch')
    record = dict(release, isoSha256=iso['sha256'])
    if installed is not None:
        record['installed'] = installed
    (destination / 'baseline.json').write_text(json.dumps(record))


def previous(storage, name):
    try:
        response = storage.get_object(Bucket=BUCKET, Key=PREFIX + name)
        return response['Body'].read(), {'IfMatch': response['ETag']}
    except ClientError as error:
        if error.response['ResponseMetadata']['HTTPStatusCode'] != 404:
            raise
        return None, {'IfNoneMatch': '*'}


def upload(storage, path, key):
    try:
        storage.head_object(Bucket=BUCKET, Key=PREFIX + key)
    except ClientError as error:
        if error.response['ResponseMetadata']['HTTPStatusCode'] != 404:
            raise
        storage.upload_file(str(path), BUCKET, PREFIX + key,
                            ExtraArgs={'CacheControl': 'public, max-age=31536000, immutable'},
                            Config=TransferConfig(multipart_chunksize=64*1024**2, max_concurrency=3))
    # Hash the entire public response without keeping another multi-GB copy.
    import hashlib
    class Hasher:
        def __init__(self):
            self.hash = hashlib.sha256()
        def write(self, chunk):
            self.hash.update(chunk)
    received = Hasher()
    size = fetch(BASE + '/' + key, received, path.stat().st_size)
    if size != path.stat().st_size or received.hash.hexdigest() != digest(path):
        raise ValueError('Public artifact differs from the qualified local artifact: ' + key)


def baseline_hash(baseline, name):
    """The bytes that a channel object must still have when it is at the qualified baseline version."""
    if name == 'latest.json':
        return baseline['sha256']
    if name == 'latest-iso.json':
        return baseline['isoSha256']
    installed = baseline.get('installed')
    if installed is not None and name == feed_name(installed['profiles']):
        return installed['sha256']
    return None


def promotion_conditions(storage, feeds, iso, baseline):
    """The conditional write of each feed object and of the ISO pointer; `feeds` maps each feed
    object to its set (None for the legacy feed) and the release that replaces it."""
    conditions = {}
    for name, (profiles, desired) in [*feeds.items(), ('latest-iso.json', (None, iso))]:
        body, condition = previous(storage, name)
        if body:
            old = json.loads(body) if name == 'latest-iso.json' else verify(body, profiles=profiles)
            if old['version'] not in (baseline['version'], desired['version']):
                raise ValueError('Channel changed since upgrade qualification; refusing to regress or replace it')
            expected_hash = baseline_hash(baseline, name)
            if old['version'] == baseline['version'] and expected_hash is not None and old.get('sha256') != expected_hash:
                raise ValueError('Channel bytes changed since upgrade qualification')
            if old['version'] > desired['version'] or (old['version'] == desired['version'] and old != desired):
                raise ValueError('Refusing to regress or replace an existing release')
        conditions[name] = condition
    return conditions


def publish_listings(storage, package, feeds):
    """The format 2 feed beside each format 1 feed, after it: each offers the same release (AOS-027)."""
    for name, (profiles, desired) in feeds.items():
        local = package / listing_name(profiles)
        body = local.read_bytes()
        if choose(verify_listing(body, profiles=profiles), None)['version'] != desired['version']:
            raise ValueError('The format 2 feed does not offer the published release: ' + local.name)
        storage.put_object(Bucket=BUCKET, Key=PREFIX + listing_name(profiles), Body=body,
                           ContentType='application/json', CacheControl='no-store')
        if verify_listing(json.dumps(public_json(listing_name(profiles))).encode(), profiles=profiles)['target'] \
                != verify_listing(body, profiles=profiles)['target']:
            raise ValueError('Public format 2 feed verification failed')


def publish(folder, credentials):
    receipt, release, sets = signed_candidate(folder)
    baseline = qualified_baseline(folder, receipt, release, sets)
    version = release['version']
    image = folder / 'anima-os-x86_64.iso'
    package = folder / 'package'
    iso = dict(version=version, fileName=image.name, url=BASE+'/'+version+'/'+image.name,
               sha256=receipt['isoSha256'], bytes=image.stat().st_size)
    # Each set feed first and the legacy feed after them, so that a published ISO finds the feed of each set.
    feeds = {feed_name(name): (name, sets[name]) for name in sorted(sets)}
    feeds[feed_name()] = (None, release)
    uploads = [(image, version + '/' + image.name), (package / version / 'system.nar.xz', version + '/system.nar.xz'),
               (folder / 'release.json', version + '/release.json')]
    uploads += [(package / 'sets' / name / version / 'system.nar.xz', f'sets/{name}/{version}/system.nar.xz')
                for name in sorted(sets)]
    storage = client(credentials)
    conditions = promotion_conditions(storage, feeds, iso, baseline)
    for path, key in uploads:
        upload(storage, path, key)
    # A concurrent manual publisher must not be overwritten after a long upload.
    if conditions != promotion_conditions(storage, feeds, iso, baseline):
        raise ValueError('Channel changed during upload; retry qualification against the new baseline')
    bodies = {name: (package / name).read_bytes() for name in feeds}
    bodies['latest-iso.json'] = (json.dumps(iso)+'\n').encode()
    for name, body in bodies.items():
        storage.put_object(Bucket=BUCKET, Key=PREFIX + name, Body=body,
                           ContentType='application/json', CacheControl='no-store', **conditions[name])
    for name, (profiles, desired) in feeds.items():
        if verify(json.dumps(public_json(name)).encode(), profiles=profiles) != desired:
            raise ValueError('Public channel verification failed')
    if public_json('latest-iso.json') != iso:
        raise ValueError('Public channel verification failed')
    publish_listings(storage, package, feeds)
    print(json.dumps({'published': version, 'sets': sorted(sets), 'source': receipt['sourceRevision']}))


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('action', choices=['baseline', 'publish'])
    parser.add_argument('folder', type=Path)
    parser.add_argument('--credentials', type=Path)
    args = parser.parse_args()
    if args.action == 'baseline':
        baseline(args.folder)
    else:
        if args.credentials is None:
            parser.error('--credentials is required for publication')
        publish(args.folder, args.credentials)
