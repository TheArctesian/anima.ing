#!/usr/bin/python3
"""U3 research fixture, not a product: one program with the two units of ROL-015.

`run` is the daemon (anima-daemon.service). `update` is the replacement
(anima-daemon-update.service). A candidate is this file with VERSION and BEHAVIOUR changed, so
a broken candidate is broken in each mode: the replacement unit must never run it (ROL-030).
`probe-write` and `probe-net` print what the sandbox of the calling unit permits.
No secret is read or written. Each input from the daemon side is hostile: bounded, no link
followed, no FIFO opened, exact fields.
"""
import errno
import hashlib
import json
import os
import re
import signal
import socket
import stat
import subprocess
import sys
import time

VERSION = "1.0.0"
BEHAVIOUR = "good"  # good, silent, exit0, crash

PROGRAMS = "/usr/local/lib/anima-daemon"
CURRENT = PROGRAMS + "/anima-daemon"
PREVIOUS = PROGRAMS + "/anima-daemon.previous"
UPDATER = PROGRAMS + "/anima-daemon.updater"
DAEMON_STATE = "/var/lib/anima-daemon"
INBOX = DAEMON_STATE + "/update"
CHECK = DAEMON_STATE + "/check"
OWN = "/var/lib/anima-daemon-update"
STATE = OWN + "/state.json"
PENDING = OWN + "/pending"
RESULT = OWN + "/result.json"
TRIES = OWN + "/tries.json"
EVENTS = OWN + "/events.jsonl"
CANDIDATE = OWN + "/candidate"
UNIT = "anima-daemon.service"
ACCOUNT = "anima-daemon"

FAILED_STARTS = 3
CHECK_SECONDS = 180.0
ROLLBACK_CHECK_SECONDS = 60.0
MAX_TRIES = 2
MAX_REQUEST = 4096
MAX_PROGRAM = 64 * 1024 * 1024
MAX_MARK = 128
VERSION_FORM = re.compile(r"^(0|[1-9][0-9]{0,5})\.(0|[1-9][0-9]{0,5})\.(0|[1-9][0-9]{0,5})$")
DIGEST_FORM = re.compile(r"^[0-9a-f]{64}$")
INVOCATION_FORM = re.compile(r"^[0-9a-f]{32}$")

stopping = False


def boot_id():
    with open("/proc/sys/kernel/random/boot_id") as stream:
        return stream.read().strip()


def event(name, **fields):
    line = {"event": name, "real": round(time.time(), 3),
            "boot": round(time.clock_gettime(time.CLOCK_BOOTTIME), 3), "boot_id": boot_id()[:8], **fields}
    with open(EVENTS, "a") as stream:
        stream.write(json.dumps(line) + "\n")
        stream.flush()
        os.fsync(stream.fileno())


def fsync_folder(path):
    descriptor = os.open(path, os.O_DIRECTORY | os.O_RDONLY)
    try:
        os.fsync(descriptor)
    finally:
        os.close(descriptor)


def durable(path, content, mode=0o600):
    temporary = path + ".next"
    descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, mode)
    try:
        os.write(descriptor, content if isinstance(content, bytes) else content.encode())
        os.fchmod(descriptor, mode)
        os.fsync(descriptor)
    finally:
        os.close(descriptor)
    os.replace(temporary, path)
    fsync_folder(os.path.dirname(path))


def link_over(source, target):
    """One rename puts `source`'s file at `target`; `source` stays (ROL-016, ROL-017)."""
    temporary = target + ".link"
    try:
        os.unlink(temporary)
    except FileNotFoundError:
        pass
    os.link(source, temporary)
    os.replace(temporary, target)
    fsync_folder(os.path.dirname(target))


def errno_of(action):
    try:
        action()
        return "permitted"
    except OSError as error:
        if error.errno is None:
            return type(error).__name__
        return errno.errorcode.get(error.errno, str(error.errno))


# ---- hostile input from the daemon side -------------------------------------------------------

def read_bounded(folder, name, limit):
    """Read a regular file below a folder that the daemon account owns, or None."""
    try:
        folder_fd = os.open(folder, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    except OSError:
        return None
    try:
        info = os.fstat(folder_fd)
        if info.st_mode & 0o022:
            return None
        descriptor = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=folder_fd)
    except OSError:
        os.close(folder_fd)
        return None
    try:
        info = os.fstat(descriptor)
        if not stat.S_ISREG(info.st_mode) or info.st_size > limit:
            return None
        chunks, total = [], 0
        while total <= limit:
            chunk = os.read(descriptor, min(65536, limit + 1 - total))
            if not chunk:
                break
            chunks.append(chunk)
            total += len(chunk)
        return None if total > limit else b"".join(chunks)
    finally:
        os.close(descriptor)
        os.close(folder_fd)


def parse_version(text):
    match = VERSION_FORM.match(text) if isinstance(text, str) else None
    return tuple(int(part) for part in match.groups()) if match else None


def parse_request(raw):
    """The daemon asks for a version; the request is data, never a path or a command (ROL-009)."""
    try:
        request = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        return None, "malformed"
    if not isinstance(request, dict) or set(request) != {"version", "sha256", "size"}:
        return None, "malformed"
    size = request["size"]
    if (parse_version(request["version"]) is None or not isinstance(request["sha256"], str)
            or not DIGEST_FORM.match(request["sha256"]) or type(size) is not int
            or not 0 < size <= MAX_PROGRAM):
        return None, "malformed"
    return request, None


def read_mark():
    raw = read_bounded(CHECK, "good", MAX_MARK)
    if raw is None:
        return None
    parts = raw.decode("ascii", "replace").split()
    if len(parts) != 2 or parse_version(parts[0]) is None or not INVOCATION_FORM.match(parts[1]):
        return None
    return parts[0], parts[1]


# ---- systemd ----------------------------------------------------------------------------------

def systemctl(*arguments):
    return subprocess.run(["/usr/bin/systemctl", *arguments], capture_output=True, text=True, timeout=30)


def show():
    result = systemctl("show", UNIT, "--property=InvocationID,ActiveState,SubState,Result,NRestarts")
    return dict(line.split("=", 1) for line in result.stdout.splitlines() if "=" in line)


def notify(text):
    address = os.environ.get("NOTIFY_SOCKET")
    if not address:
        return
    if address.startswith("@"):
        address = "\0" + address[1:]
    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as stream:
        stream.sendto(text.encode(), address)


# ---- the replacement (anima-daemon-update.service) ---------------------------------------------

def load(path, default):
    try:
        with open(path) as stream:
            return json.load(stream)
    except (FileNotFoundError, ValueError):
        return default


def save(state):
    durable(STATE, json.dumps(state, sort_keys=True))


def finish(state, outcome, cause, **fields):
    result = {"state": outcome, "cause": cause, "version": state.get("version"),
              "previous": state.get("previous"), "starts": state.get("starts", 0),
              "failed": state.get("failed", 0), "elapsed": round(state.get("elapsed", 0.0), 1), **fields}
    durable(RESULT, json.dumps(result, sort_keys=True), mode=0o644)
    state["phase"] = "done"
    save(state)
    try:
        os.unlink(PENDING)
    except FileNotFoundError:
        pass
    fsync_folder(OWN)
    event("finished", outcome=outcome, cause=cause)


def take_request(state):
    raw = read_bounded(INBOX, "request", MAX_REQUEST)
    if raw is None:
        if os.path.lexists(INBOX + "/request"):
            finish(state, "refused", "request is not a regular file of at most %d bytes" % MAX_REQUEST)
        return None
    digest = hashlib.sha256(raw).hexdigest()
    if digest == state.get("request"):
        return None
    state["request"] = digest
    request, problem = parse_request(raw)
    installed = load(OWN + "/version.json", {}).get("version", "0.0.0")
    tries = load(TRIES, {})
    if problem is None and parse_version(request["version"]) <= parse_version(installed):
        problem = "not higher than %s (ROL-012)" % installed
    if problem is None and tries.get(request["version"], 0) >= MAX_TRIES:
        problem = "tried %d times: waits for Try again (ROL-032)" % MAX_TRIES
    if problem is None:
        problem = stage(request)
    if problem is not None:
        state.update({"version": request and request["version"], "previous": installed})
        finish(state, "refused", problem)
        return None
    state.update({"phase": "replacing", "version": request["version"], "previous": installed,
                  "sha256": request["sha256"], "starts": 0, "failed": 0, "elapsed": 0.0,
                  "invocation": show().get("InvocationID", ""), "ended": True, "boot_id": boot_id(),
                  "tick": time.clock_gettime(time.CLOCK_BOOTTIME)})
    durable(PENDING, b"", mode=0o600)
    save(state)
    event("request taken", version=request["version"])
    return request


def stage(request):
    """Copy the staged file into this unit's own folder first, then check the copy (no TOCTOU)."""
    raw = read_bounded(INBOX, "staged", request["size"])
    if raw is None or len(raw) != request["size"]:
        return "staged file missing, not regular or of a different size"
    if hashlib.sha256(raw).hexdigest() != request["sha256"]:
        return "digest differs (ROL-010)"
    durable(CANDIDATE, raw, mode=0o600)
    return None


def digest_of(path):
    with open(path, "rb") as stream:
        return hashlib.sha256(stream.read()).hexdigest()


def replace(state):
    """Idempotent, so a stop at any point resumes: keep the previous file, then one rename."""
    if digest_of(CURRENT) != state["sha256"]:
        if not (os.path.exists(PREVIOUS) and os.path.samefile(PREVIOUS, CURRENT)):
            link_over(CURRENT, PREVIOUS)
        with open(CANDIDATE, "rb") as stream:
            durable(CURRENT + ".new", stream.read(), mode=0o755)
        os.replace(CURRENT + ".new", CURRENT)
        fsync_folder(PROGRAMS)
    state["phase"] = "checking"
    save(state)
    event("replaced", version=state["version"])
    systemctl("reset-failed", UNIT)
    systemctl("restart", "--no-block", UNIT)
    event("restart asked")


def roll_back_files(state, cause):
    link_over(PREVIOUS, CURRENT)
    state.update({"phase": "rolled-back", "cause": cause})
    save(state)
    tries = load(TRIES, {})
    tries[state["version"]] = tries.get(state["version"], 0) + 1
    durable(TRIES, json.dumps(tries, sort_keys=True))
    event("rolled back files", cause=cause)


def await_previous(state, start):
    if start:
        # The trial "no-reset" leaves this out to show that a unit at its start limit refuses the start.
        if not os.environ.get("U3_NO_RESET"):
            systemctl("reset-failed", UNIT)
        systemctl("restart", "--no-block", UNIT)
        event("restart of previous asked")
    deadline = time.monotonic() + ROLLBACK_CHECK_SECONDS
    while time.monotonic() < deadline and not stopping:
        properties = show()
        mark = read_mark()
        if mark == (state["previous"], properties.get("InvocationID")) and properties.get("ActiveState") == "active":
            event("previous passed its check")
            return True
        time.sleep(0.2)
    return False


def tick(state):
    now = time.clock_gettime(time.CLOCK_BOOTTIME)
    if state.get("boot_id") != boot_id():
        state["boot_id"] = boot_id()
        event("resumed after a start of the machine", elapsed=round(state["elapsed"], 1),
              starts=state["starts"], failed=state["failed"])
    else:
        state["elapsed"] += max(0.0, now - state["tick"])
    state["tick"] = now


def observe(state, properties):
    """Count each start and each start that ended with no good check; True when a count changed."""
    invocation = properties.get("InvocationID", "")
    changed = False
    if invocation and invocation != state["invocation"]:
        if not state["ended"]:
            state["failed"] += 1
            event("failed start", failed=state["failed"], seen="late")
        state.update({"invocation": invocation, "starts": state["starts"] + 1, "ended": False})
        event("start", starts=state["starts"])
        changed = True
    ended = properties.get("SubState") in ("auto-restart", "failed", "dead") or \
        properties.get("ActiveState") in ("failed", "inactive")
    if invocation and not state["ended"] and ended:
        state["ended"] = True
        state["failed"] += 1
        event("failed start", failed=state["failed"], substate=properties.get("SubState"))
        changed = True
    return changed


def verdict(state, properties, quiet_since):
    """The rollback decision reads only systemd and this unit's state (ROL-030)."""
    mark = read_mark()
    if not state["ended"] and mark == (state["version"], state["invocation"]) and \
            properties.get("ActiveState") == "active":
        return "updated", None
    if properties.get("ActiveState") == "failed":
        return "rollback", "systemd gave up: " + properties.get("Result", "")
    if state["failed"] >= FAILED_STARTS:
        return "rollback", "%d failed starts" % FAILED_STARTS
    if quiet_since is not None and time.monotonic() - quiet_since >= 2:
        return "stopped", "stopped by a person"
    if state["elapsed"] >= CHECK_SECONDS:
        return "rollback", "no good check in %d s" % CHECK_SECONDS
    return None, None


def check(state):
    quiet_since = None
    last_save = 0.0
    seen = False
    while not stopping:
        tick(state)
        properties = show()
        before = state["invocation"]
        if observe(state, properties):
            save(state)
        seen = seen or state["invocation"] != before
        # A stop of the machine also stops the daemon first (this unit is Before= it): not a person.
        dead = properties.get("ActiveState") == "inactive" and properties.get("SubState") == "dead" and seen \
            and systemctl("is-system-running").stdout.strip() != "stopping"
        quiet_since = (quiet_since or time.monotonic()) if dead else None
        outcome, cause = verdict(state, properties, quiet_since)
        if outcome == "updated":
            link_over(CURRENT, UPDATER)
            durable(OWN + "/version.json", json.dumps({"version": state["version"]}), mode=0o644)
            event("passed its check")
            finish(state, "updated", None)
            return
        if outcome is not None:
            roll_back_files(state, cause)
            start = outcome == "rollback"
            # A daemon that a person stopped stays stopped (as WDG-025): nothing to check.
            healthy = await_previous(state, start) if start else None
            finish(state, "rolled back" if start else "rolled back, left stopped", cause,
                   previous_passed=healthy)
            return
        if time.monotonic() - last_save >= 1:
            save(state)
            last_save = time.monotonic()
        time.sleep(0.2)
    save(state)
    event("stopped while checking; resumes at the next start")


def update():
    os.umask(0o022)
    signal.signal(signal.SIGTERM, lambda *_: globals().__setitem__("stopping", True))
    durable(OWN + "/network-probe.json", json.dumps(network_probe(), sort_keys=True), mode=0o644)
    state = load(STATE, {})
    resumed = state.get("phase") in ("replacing", "checking", "rolled-back")
    if resumed:
        tick(state)
        if state["phase"] == "checking" and (state["failed"] >= FAILED_STARTS or state["elapsed"] >= CHECK_SECONDS):
            roll_back_files(state, "limit reached before this start")
        save(state)
    notify("READY=1")
    if not resumed and take_request(state) is None:
        return
    if state["phase"] == "replacing":
        replace(state)
    if state["phase"] == "checking":
        check(state)
    elif state["phase"] == "rolled-back":
        healthy = await_previous(state, start=True)
        finish(state, "rolled back", state.get("cause"), previous_passed=healthy)


# ---- the daemon fixture (anima-daemon.service) ------------------------------------------------

def probe_write():
    return {
        "uid": os.getuid(),
        "open_program_for_write": errno_of(lambda: os.close(os.open(CURRENT, os.O_WRONLY))),
        "create_in_programs": errno_of(lambda: os.close(os.open(PROGRAMS + "/probe", os.O_WRONLY | os.O_CREAT, 0o600))),
        "rename_previous_over_program": errno_of(lambda: os.rename(PREVIOUS, CURRENT)),
        "unlink_previous": errno_of(lambda: os.unlink(PREVIOUS)),
        "create_in_update_state": errno_of(lambda: os.close(os.open(OWN + "/probe", os.O_WRONLY | os.O_CREAT, 0o600))),
        "start_update_unit": systemctl("start", "--no-ask-password", "anima-daemon-update.service").returncode,
    }


def network_probe():
    result = {}
    for family, name, address in ((socket.AF_INET, "inet", ("10.0.2.15", 7777)),
                                  (socket.AF_INET6, "inet6", ("::1", 7777))):
        def connect():
            with socket.socket(family, socket.SOCK_STREAM) as stream:
                stream.settimeout(3)
                stream.connect(address)
        result[name] = errno_of(connect)
    result["netlink"] = errno_of(lambda: socket.socket(socket.AF_NETLINK, socket.SOCK_RAW).close())
    with open("/proc/net/dev") as stream:
        result["interfaces"] = sorted(line.split(":")[0].strip() for line in stream.read().splitlines()[2:])
    return result


def run():
    if BEHAVIOUR == "crash":
        os.abort()
    if BEHAVIOUR == "exit0":
        sys.exit(0)
    durable(DAEMON_STATE + "/probe-%s.json" % VERSION, json.dumps(probe_write(), sort_keys=True))
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
    time.sleep(1)
    if BEHAVIOUR == "good":
        os.makedirs(CHECK, exist_ok=True)
        durable(CHECK + "/good", "%s %s\n" % (VERSION, os.environ.get("INVOCATION_ID", "")))
    while True:
        time.sleep(3600)


if __name__ == "__main__":
    # A broken candidate is broken in every mode, also as the replacement.
    if BEHAVIOUR == "crash":
        os.abort()
    if BEHAVIOUR == "exit0":
        sys.exit(0)
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "run":
        run()
    elif mode == "update":
        update()
    elif mode == "probe-write":
        print(json.dumps(probe_write(), sort_keys=True))
    elif mode == "probe-net":
        print(json.dumps(network_probe(), sort_keys=True))
    else:
        sys.exit("usage: program.py run|update|probe-write|probe-net")
