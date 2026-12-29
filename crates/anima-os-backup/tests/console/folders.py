#!/usr/bin/python3
"""The answers of anima-os-folders, with plain folders in place of Btrfs subvolumes."""
import json, pathlib, shutil, sys, uuid

ROOT = pathlib.Path('/persist/folders')


def known():
    return [json.loads(path.read_text()) for path in sorted(ROOT.glob('*/record.json'))]


def answer(words):
    match words:
        case ['list']:
            return {'folders': known()}
        case ['create', '--name', name, '--limit', limit]:
            made = str(uuid.uuid4())
            data = ROOT / made / 'data'
            data.mkdir(parents=True, mode=0o770)
            record = {'id': made, 'name': name, 'path': str(data), 'filesId': 60600, 'limitBytes': int(limit),
                      'usedBytes': 1, 'createdAt': None, 'removed': None, 'access': [], 'points': 0}
            (ROOT / made / 'record.json').write_text(json.dumps(record))
            return record
        case ['restore-point', 'add', folder]:
            point = str(uuid.uuid4())
            shutil.copytree(ROOT / folder / 'data', ROOT / folder / 'points' / point, symlinks=True)
            return {'id': point}
        case ['restore-point', 'list', folder]:
            return {'points': [{'id': path.name, 'complete': True} for path in (ROOT / folder / 'points').iterdir()]}
        case ['restore-point', 'remove', folder, point, '--confirm', _]:
            shutil.rmtree(ROOT / folder / 'points' / point)
            return {}
        case ['remove', _, '--confirm', _]:
            return {}
        case ['purge', folder, '--confirm', _]:
            shutil.rmtree(ROOT / folder)
            return {}
    sys.exit(2)


print(json.dumps({'version': 1, 'ok': True, 'data': answer(sys.argv[1:])}))
