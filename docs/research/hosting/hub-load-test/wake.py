#!/usr/bin/env python3
"""Stop and start times of one hub, and the disk of the stopped hub (HM-D8).

    RESULTS=<folder> python3 wake.py --label devices-0 --times 5

It stops and starts `hub-d8` and reads, for each start, the seconds from the start of the
container (Docker's own clock) to the `ready` line of `anima-local-hub run`, and to the line
of `anima-link` that says that the link is ready, and to the first answer to a daemon push on
the socket of the hub. The last is read from the running container of `sim-d8`.
"""

import argparse
import json
import os
import subprocess
import time
from datetime import datetime
from pathlib import Path

HUB = "anima-loadtest-hub-d8-1"
SIM = "anima-loadtest-sim-d8-1"
# A push with a token that no device has: the hub must ask its database to refuse it.
PROBE = """
import asyncio, time
from hubwire import Peer
async def main():
    until = time.time() + 120
    while time.time() < until:
        peer = Peer("/run/anima/link.sock", 0xFFFE)
        try:
            status, _, _ = await peer.request("POST", "/daemon/v1/push", b"{}",
                                              [("Authorization", "Bearer anima_daemon_probe")], 2)
            if status == 401:
                print(time.time())
                return
        except Exception:
            pass
        peer.close()
        await asyncio.sleep(0.05)
asyncio.run(main())
"""
RESULTS = Path(os.environ["RESULTS"])


def run(*command):
    return subprocess.run(command, capture_output=True, text=True, timeout=600)


def when(text):
    return datetime.fromisoformat(text.strip().replace("Z", "+00:00")).timestamp()


def started_at():
    return when(run("docker", "inspect", "--format", "{{.State.StartedAt}}", HUB).stdout)


def ready_after(since, limit=300):
    """The time of the first `ready` line that the hub wrote after `since`."""
    deadline = time.time() + limit
    while time.time() < deadline:
        logs = run("docker", "logs", "--timestamps", "--since", f"{since - 1:.3f}", HUB)
        for line in (logs.stdout + logs.stderr).splitlines():
            stamp, _, text = line.partition(" ")
            if text.strip() == "ready" and when(stamp) >= since:
                return when(stamp)
        time.sleep(0.5)
    raise SystemExit(f"no ready line within {limit} s")


def link_ready_after(since, limit=90):
    """The time of the first line after `since` that says that the link is ready, else None."""
    deadline = time.time() + limit
    while time.time() < deadline:
        for line in run("docker", "exec", HUB, "cat", "/var/lib/anima/hub/log/anima-link.log").stdout.splitlines():
            if "the hub link is ready" in line:
                stamp = when(line.split(" ", 1)[0].removeprefix("time="))
                if stamp >= since:
                    return stamp
        time.sleep(1)
    return None


def disk():
    """The bytes of the data volume, read with the hub stopped."""
    measured = run("docker", "run", "--rm", "--network", "none", "--volumes-from", HUB, "--entrypoint", "sh",
                   "--label", "com.docker.compose.project=anima-loadtest", "anima-loadtest-hub:local", "-c",
                   # One `du` for each folder: one `du` for all would count each file once only.
                   "cd /var/lib/anima/hub && for f in . database/cluster database/cluster/pg_wal link log files; "
                   "do du -sk $f 2>/dev/null; done; true")
    return measured.stdout.splitlines()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--label", required=True)
    parser.add_argument("--times", type=int, default=5)
    parser.add_argument("--pause", type=int, default=20)
    asked = parser.parse_args()
    for turn in range(1, asked.times + 1):
        begun = time.time()
        run("docker", "stop", "--time", "90", HUB)
        stop_seconds = time.time() - begun
        kib = disk()
        probe = subprocess.Popen(["docker", "exec", "--workdir", "/loadtest", SIM, "python3", "-c", PROBE],
                                 stdout=subprocess.PIPE, text=True)
        time.sleep(1)
        begun = time.time()
        run("docker", "start", HUB)
        since = started_at()
        ready = ready_after(since)
        answered, _ = probe.communicate(timeout=150)
        link = link_ready_after(since)
        result = {"label": asked.label, "turn": turn, "stop_s": round(stop_seconds, 2),
                  "link_ready_s": round(link - since, 2) if link else None,
                  "ready_s": round(ready - since, 2), "ready_with_docker_s": round(ready - begun, 2),
                  "answers_s": round(float(answered) - since, 2) if answered.strip() else None,
                  "disk_kib": kib}
        print(json.dumps(result), flush=True)
        with (RESULTS / "wake.jsonl").open("a") as file:
            file.write(json.dumps(result) + "\n")
        time.sleep(asked.pause)


if __name__ == "__main__":
    main()
