"""Read the record that the physical side (physical.py) writes for the console: its display and its viewer."""
import json
from pathlib import Path

SOCKET = '/run/anima-console/physical.sock'
RECORD = Path('/run/anima-console/physical.json')
RECORD_LIMIT = 4096


def read(path=RECORD):
    try:
        with open(path, 'rb') as source:
            text = source.read(RECORD_LIMIT + 1)
    except OSError:
        return {}
    if len(text) > RECORD_LIMIT:
        return {}
    try:
        data = json.loads(text)
    except ValueError:
        return {}
    return data if isinstance(data, dict) else {}


def environment(path=RECORD):
    return {key: value for key, value in read(path).items()
            if key in ('DISPLAY', 'XAUTHORITY') and isinstance(value, str)}


def attachment(path=RECORD):
    """The identity of the physical viewer: a new identity means that a screen attached."""
    data = read(path)
    identity = (data.get('bootId'), data.get('pid'), data.get('attachment'))
    if not (isinstance(identity[0], str) and type(identity[1]) is int and type(identity[2]) is int):
        return None
    return identity
