"""One disposable Mac guest. No GitHub login or repository code runs on the host."""
import fcntl
import hashlib
import re
import sys
import threading
import os
from pathlib import Path
import signal
import subprocess
import time
import uuid

HOME = Path.home() / ".anima-test-builder"
BASE = "anima-gate-base"
PREPARE = r"""
set -eu
umask 077
cd "$HOME/actions-runner"
test -x ./run.sh
openssl req -x509 -newkey rsa:3072 -nodes -days 1 -subj /CN=anima-test \
    -keyout "$HOME/job.key" -out "$HOME/job.crt" 2>/dev/null
cat "$HOME/job.crt"
"""
START = r"""
set -eu
cd "$HOME/actions-runner"
export PATH=$(cat .path)
config=$(/opt/homebrew/opt/openssl@3/bin/openssl cms -decrypt -binary -inform DER \
    -recip "$HOME/job.crt" -inkey "$HOME/job.key")
rm "$HOME/job.key" "$HOME/job.crt"
exec ./run.sh --jitconfig "$config"
"""


def tart(*args, timeout=90):
    return subprocess.run(["tart", *args], stdout=subprocess.PIPE, timeout=timeout, check=True).stdout


def boot(vm):
    tart("clone", BASE, vm)
    tart("set", vm, "--cpu", "4", "--memory", "6144")
    return subprocess.Popen(["tart", "run", "--no-graphics", vm], stdout=subprocess.DEVNULL)


def wait_for_boot(vm, process):
    for _ in range(60):
        if process.poll() is not None:
            raise RuntimeError("Guest stopped during boot")
        try:
            tart("exec", vm, "/usr/bin/true", timeout=5)
            return
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
            time.sleep(2)
    raise TimeoutError("Guest did not boot")


def offer(vm, process, folder):
    wait_for_boot(vm, process)
    cert = tart("exec", vm, "/bin/sh", "-c", PREPARE)
    ticket = hashlib.sha256(cert).hexdigest()
    temp = folder / "pending"
    temp.write_bytes(cert)
    temp.replace(folder / "offer")
    print("Guest ready", vm, flush=True)
    envelope = folder / (ticket + ".cms")
    for _ in range(600):
        if process.poll() is not None:
            return
        if envelope.is_file():
            with envelope.open("rb") as stream:
                subprocess.run(["tart", "exec", "-i", vm, "/bin/sh", "-c", START],
                               stdin=stream, check=True, stdout=subprocess.DEVNULL,
                               stderr=subprocess.DEVNULL, timeout=900)
            return
        time.sleep(1)
    raise TimeoutError("No job arrived")


def stop_requested(_signum, _frame):
    raise SystemExit(0)


def atomic(path, data):
    temp = path.with_name("." + path.name + "-" + uuid.uuid4().hex)
    with temp.open("xb") as stream:
        stream.write(data)
    temp.replace(path)


def recover(folder):
    # The exclusive supervisor lock must be held across recovery and the next offer.
    if folder.is_symlink():
        raise PermissionError("Invalid guest folder")
    if not folder.exists():
        return
    marker = folder / "vm"
    if not marker.exists():
        folder.rmdir()
        return
    vm = marker.read_text()
    if not re.fullmatch("anima-trial-[0-9a-f]{32}", vm):
        raise ValueError("Unrecognised guest")
    if vm in tart("list", "--source", "local", "--quiet").decode().splitlines():
        subprocess.run(["tart", "stop", "--timeout", "15", vm], timeout=30, check=False)
        tart("delete", vm)
    cert = folder / "offer"
    if cert.exists():
        ticket = hashlib.sha256(cert.read_bytes()).hexdigest()
        (folder / (ticket + ".cms")).unlink(missing_ok=True)
        atomic(HOME / (ticket + ".removed"), b"removed\n")
        cert.unlink()
    (folder / "pending").unlink(missing_ok=True)
    marker.unlink()
    folder.rmdir()


def serve_one(folder):
    folder.mkdir()
    vm = "anima-trial-" + uuid.uuid4().hex
    atomic(folder / "vm", vm.encode())
    process = None
    try:
        process = boot(vm)
        offer(vm, process, folder)
    finally:
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
        if process and process.poll() is None:
            subprocess.run(["tart", "stop", "--timeout", "15", vm], timeout=30, check=False)
            process.wait(timeout=30)
        recover(folder)
        signal.signal(signal.SIGTERM, stop_requested)
        print("Guest removed", vm, flush=True)


def parent_watch():
    sys.stdin.buffer.read(1)
    os.kill(os.getpid(), signal.SIGTERM)


def supervise(folder, device):
    ready = HOME / ("ready-" + str(uuid.UUID(device)))
    request = HOME / ("request-" + device)
    threading.Thread(target=parent_watch, daemon=True).start()
    while True:
        nonce = uuid.uuid4().hex.encode()
        atomic(ready, nonce)
        try:
            while True:
                if request.is_file() and not request.is_symlink() and request.stat().st_size == 32:
                    if request.read_bytes() == nonce:
                        request.unlink()
                        break
                time.sleep(1)
        finally:
            ready.unlink(missing_ok=True)
        serve_one(folder)


def main():
    os.umask(0o077)
    HOME.mkdir(mode=0o700, exist_ok=True)
    if HOME.is_symlink() or HOME.stat().st_uid != os.getuid() or HOME.stat().st_mode & 0o077:
        raise PermissionError("Builder directory must be private")
    with (HOME / "lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        signal.signal(signal.SIGTERM, stop_requested)
        folder = HOME / "current"
        recover(folder)
        if len(sys.argv) == 3 and sys.argv[1] == "--serve":
            supervise(folder, sys.argv[2])
        else:
            serve_one(folder)


if __name__ == "__main__":
    main()
