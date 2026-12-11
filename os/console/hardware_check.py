"""Read the start report of the hardware check (AOS-048, AOS-050) for the console."""
import json
import os
from pathlib import Path
import stat

SOURCE = Path('/run/anima-hardware/check.json')
FRAME_LIMIT = 16_384
WARNING_LIMIT = 16


def _words(value):
    return isinstance(value, list) and all(isinstance(word, str) for word in value)


def _report(value):
    """The report in the shape the console shows, or None when the file has another shape."""
    if not isinstance(value, dict) or not isinstance(value.get('installed'), str):
        return None
    found, warnings = value.get('found'), value.get('warnings')
    if not (isinstance(found, dict) and isinstance(found.get('set'), str)
            and _words(found.get('profiles')) and _words(found.get('unsupported'))):
        return None
    if not (isinstance(warnings, list) and len(warnings) <= WARNING_LIMIT
            and all(isinstance(w, dict) and isinstance(w.get('id'), str) and isinstance(w.get('reason'), str)
                    for w in warnings)):
        return None
    return {'installed': value['installed'],
            'found': {key: found[key] for key in ('set', 'profiles', 'unsupported')},
            'warnings': [{'id': w['id'], 'reason': w['reason']} for w in warnings]}


def read_frame(path=SOURCE):
    """The report as one JSON line; the text `null` when the file is missing or unreadable."""
    try:
        flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC
        with os.fdopen(os.open(path, flags), 'rb') as source:
            info = os.fstat(source.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_size > FRAME_LIMIT:
                return 'null'
            report = _report(json.loads(source.read(FRAME_LIMIT + 1)))
    except (OSError, ValueError, RecursionError):
        return 'null'
    return 'null' if report is None else json.dumps(report, allow_nan=False)
