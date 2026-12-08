"""When the shared console must lock by itself (OS3-R18).

The physical screen and each RDP or VNC viewer show the same console, so an unlock by one
viewer is an unlock for all of them. The console locks after a time with no input, when the
last remote connection ends, and when a physical viewer attaches while it is unlocked. The
caller gives the time; nothing here reads a clock.
"""

IDLE_LIMIT_SECONDS = 600
REMOTE_PROTOCOLS = ('rdp', 'vnc')


def remote_count(sample):
    """The RDP and VNC transports in one telemetry sample, or None when they are unknown."""
    observation = sample.get('remoteConnections') if isinstance(sample, dict) else None
    if not isinstance(observation, dict):
        return None
    counts = [observation.get(name) for name in REMOTE_PROTOCOLS]
    if not all(type(count) is int and 0 <= count < 2**32 for count in counts):
        return None
    return sum(counts)


class AutoLock:
    """Decide when an unlocked console must lock; each method returns True to lock now."""

    def __init__(self, idle_limit=IDLE_LIMIT_SECONDS):
        self.idle_limit = idle_limit
        self.active = False
        self.last_input = 0.0
        self.remote_seen = False
        self.attachment = None

    def unlocked(self, now, remote, attachment):
        self.active = True
        self.last_input = now
        self.remote_seen = bool(remote)
        self.attachment = attachment

    def locked(self):
        self.active = False
        self.remote_seen = False
        self.attachment = None

    def input(self, now, idle_seconds=0.0):
        """Record input that happened `idle_seconds` before `now`."""
        if self.active and 0 <= idle_seconds:
            self.last_input = max(self.last_input, now - idle_seconds)
        return self.idle(now)

    def idle(self, now):
        # Without a fresh observation of input, the time since the last one keeps
        # growing, so a failed idle probe locks rather than keeps the console open.
        return self.active and now - self.last_input >= self.idle_limit

    def remote(self, count):
        if not self.active or count is None:
            return False
        if count > 0:
            self.remote_seen = True
            return False
        return self.remote_seen

    def physical(self, attachment):
        """A physical viewer that was not attached at the unlock locks the console."""
        if not self.active or attachment is None:
            return False
        return attachment != self.attachment
