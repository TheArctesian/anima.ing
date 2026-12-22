"""Run the production helper against a throwaway home and an inert Tart substitute."""
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest
import uuid

FAKE = """#!/bin/sh
set -eu
case "$1" in
  clone) touch "$HOME/$3";;
  set) exit 0;;
  list) for vm in "$HOME"/anima-trial-*; do [ ! -f "$vm" ] || basename "$vm"; done;;
  run) while [ ! -e "$HOME/$3.stop" ]; do sleep .1; done;;
  exec) echo test-only;;
  stop) touch "$HOME/$4.stop";;
  delete) rm "$HOME/$2"; rm -f "$HOME/$2.stop";;
  *) exit 12;;
esac
"""


def wait_for(path):
    for _ in range(150):
        if path.exists():
            return
        time.sleep(.05)
    raise TimeoutError(str(path))


class Supervisor(unittest.TestCase):
    def test_restart(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            fake = base / "tart"
            fake.write_text(FAKE)
            fake.chmod(0o700)
            device = str(uuid.uuid4())
            root = base / ".anima-test-builder"
            ready = root / ("ready-" + device)
            request = root / ("request-" + device)
            current = root / "current"
            args = [sys.executable, "-I", "-c", Path(__file__).with_name("guest.py").read_text(), "--serve", device]
            env = {"PATH": tmp + ":/bin:/usr/bin", "HOME": tmp}
            for crash in (True, False):
                with subprocess.Popen(args, env=env, stdin=subprocess.PIPE, start_new_session=True) as process:
                    try:
                        wait_for(ready)
                        self.assertFalse(current.exists())
                        self.assertFalse(list(base.glob("anima-trial-*")))
                        request.write_bytes(ready.read_bytes())
                        wait_for(current / "offer")
                        other = subprocess.run(args, env=env, capture_output=True, timeout=4, check=False)
                        self.assertIn(b"BlockingIOError", other.stderr)
                        if crash:
                            os.killpg(process.pid, signal.SIGKILL)
                        else:
                            process.stdin.close()
                        process.wait(timeout=8)
                    finally:
                        if process.poll() is None:
                            os.killpg(process.pid, signal.SIGKILL)
            self.assertFalse(current.exists())
            self.assertFalse(ready.exists())
            self.assertFalse(list(base.glob("anima-trial-*")))


if __name__ == "__main__":
    unittest.main()
