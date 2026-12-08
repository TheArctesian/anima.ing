"""The kinds of console operations, as the local session publishes them in its unlock reply.

The session (`crates/anima-os-session/src/linux/session/operations.rs`) owns the one list. The
bridge lets reads run beside a change; without the list it runs one operation at a time.
"""
KINDS = ('background', 'read', 'change', 'destructive')
READS = ('background', 'read')


def reads(unlock_value):
    """The names of the operations that may run beside others."""
    operations = unlock_value.get('operations') if isinstance(unlock_value, dict) else None
    if not isinstance(operations, dict):
        return frozenset()
    return frozenset(name for name, kind in operations.items()
                     if isinstance(name, str) and kind in READS)
