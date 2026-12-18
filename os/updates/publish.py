"""Publish immutable OS artifacts, verify public bytes, then atomically replace the signed feed."""
import argparse
import io
import json
from pathlib import Path
import shlex
import re
import urllib.parse
import tempfile
import boto3
from boto3.s3.transfer import TransferConfig
from botocore.exceptions import ClientError
from feed import CHANNEL, choose, digest, feed_url, fetch, folder, listing_url, verify, verify_listing


def client(path):
    values={}
    for line in path.read_text().splitlines():
        line=line.strip().removeprefix('export ')
        if not line or line.startswith('#') or '=' not in line:
            continue
        name,value=line.split('=',1)
        values[name.strip()]=shlex.split(value)[0] if value else ''
    account=values['ACCOUNT_ID']
    endpoint=values.get('S3_API') or (account if account.startswith('https://') else 'https://'+account+'.r2.cloudflarestorage.com')
    parsed=urllib.parse.urlsplit(endpoint)
    if parsed.scheme!='https' or not re.fullmatch(r'[a-f0-9]{32}\.r2\.cloudflarestorage\.com',parsed.netloc):
        raise ValueError('The R2 endpoint configuration is invalid')
    endpoint='https://'+parsed.netloc
    return boto3.client('s3',endpoint_url=endpoint,region_name='auto',
                        aws_access_key_id=values['ACCESS_KEY_ID'],aws_secret_access_key=values['SECRET_KEY'])


def publish(package, credentials, profiles=None):
    """Publish the feed of the set `profiles` from `package`, or the legacy feed (None)."""
    local=package if profiles is None else package/'sets'/profiles
    release=verify((local/'latest.json').read_bytes(),profiles=profiles)
    archive=local/release['version']/'system.nar.xz'
    if archive.stat().st_size!=release['bytes'] or digest(archive)!=release['sha256']:
        raise ValueError('Local artifact does not match its signed manifest')
    bucket='anima-releases';prefix='os/preview/x86_64-linux/'+folder(profiles).removeprefix(CHANNEL)
    key=prefix+release['version']+'/system.nar.xz'
    storage=client(credentials)
    try:
        storage.head_object(Bucket=bucket,Key=key)
    except ClientError as error:
        if error.response['ResponseMetadata']['HTTPStatusCode']!=404:
            raise
        storage.upload_file(str(archive),bucket,key,ExtraArgs={'ContentType':'application/octet-stream','CacheControl':'public, max-age=31536000, immutable'},
                            Config=TransferConfig(multipart_threshold=64*1024**2,multipart_chunksize=64*1024**2,max_concurrency=3))
    with tempfile.TemporaryDirectory() as temporary:
        downloaded=Path(temporary)/'artifact'
        with downloaded.open('wb') as output:
            fetch(release['url'],output,release['bytes'])
        if digest(downloaded)!=release['sha256']:
            raise ValueError('Public artifact verification failed; feed was not changed')
    storage.put_object(Bucket=bucket,Key=prefix+'latest.json',Body=(local/'latest.json').read_bytes(),
                       ContentType='application/json',CacheControl='no-cache')
    response=io.BytesIO();fetch(feed_url(profiles),response,65536)
    if verify(response.getvalue(),profiles=profiles)!=release:
        raise ValueError('Public feed did not return the published release')
    # The format 2 feed of the same release, which the updaters with withdrawals read (AOS-027).
    listing=verify_listing((local/'feed-2.json').read_bytes(),profiles=profiles)
    if choose(listing,None)['version']!=release['version'] or listing['floors']:
        raise ValueError('The format 2 feed does not offer the published release')
    storage.put_object(Bucket=bucket,Key=prefix+'feed-2.json',Body=(local/'feed-2.json').read_bytes(),
                       ContentType='application/json',CacheControl='no-cache')
    response=io.BytesIO();fetch(listing_url(profiles),response,65536)
    if verify_listing(response.getvalue(),profiles=profiles)!=listing:
        raise ValueError('Public format 2 feed did not return the published release')
    print(json.dumps({'published':release['version'],'feed':feed_url(profiles),'sha256':release['sha256']}))


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('folder',type=Path)
    parser.add_argument('--credentials',type=Path,required=True)
    parser.add_argument('--profiles',help='publish the feed of this set of hardware profiles (sets/SET/)')
    args=parser.parse_args()
    publish(args.folder,args.credentials,args.profiles)
