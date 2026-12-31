"""The kinds of console operations, as the local session publishes them in its unlock reply.

The session (`crates/anima-os-session/src/linux/session/operations.rs`) owns the one list. The
bridge lets reads run beside a change; without the list it runs one operation at a time.
"""
import json

KINDS = ('background', 'read', 'change', 'destructive')
READS = ('background', 'read')
# The most bytes of one request, with its line end, for a session that does not publish it. The
# owner is `crates/anima-os-session/src/linux/frame.rs`, and a test there compares the two.
REQUEST_BYTES = 65536


def reads(unlock_value):
    """The names of the operations that may run beside others."""
    operations = unlock_value.get('operations') if isinstance(unlock_value, dict) else None
    if not isinstance(operations, dict):
        return frozenset()
    return frozenset(name for name, kind in operations.items()
                     if isinstance(name, str) and kind in READS)


def request_limit(unlock_value):
    """The most bytes of one request, as the session publishes it."""
    limit = unlock_value.get('requestBytes') if isinstance(unlock_value, dict) else None
    return limit if type(limit) is int and limit > 0 else REQUEST_BYTES


def framed(request, limit):
    """The one line of a request, or None when it is longer than the session reads."""
    line = (json.dumps(request, ensure_ascii=False) + '\n').encode()
    return line if len(line) <= limit else None
