#!/usr/bin/env python3
"""Runs the steps of the load test on the Mac and keeps the figures.

    RESULTS=<folder> python3 measure.py --slices free,solo,plus --steps 0:30,10:30

Each step is `devices:minutes`. The minutes start when each slice has its devices. The cgroup of
each hub is read from the Docker engine each 10 seconds (no process of it runs in the hub).
Processes, tables and disk are read at the start, the middle and the end of a step.
"""

import argparse
import http.client
import json
import os
import socket
import subprocess
import threading
import time
from pathlib import Path

PROJECT = "anima-loadtest"
HERE = Path(__file__).resolve().parent
RESULTS = Path(os.environ["RESULTS"])
DOCKER = os.environ.get("DOCKER_SOCKET", str(Path.home() / ".docker/run/docker.sock"))

# One awk process reads /proc, so a reading adds one process to the hub, not hundreds.
PROCESSES = r"""
for (i = 1; i < ARGC; i++) {
  d = ARGV[i]; rss = ""; pss = ""; ticks = ""; line = ""; command = ""
  while ((getline line < (d "/status")) > 0) if (line ~ /^VmRSS/) { split(line, f); rss = f[2] }
  close(d "/status")
  if (rss == "") continue
  while ((getline line < (d "/smaps_rollup")) > 0) if (line ~ /^Pss:/) { split(line, f); pss = f[2] }
  close(d "/smaps_rollup")
  if ((getline line < (d "/stat")) > 0) { sub(/.*\) /, "", line); split(line, f); ticks = f[12] + f[13] }
  close(d "/stat")
  if ((getline command < (d "/cmdline")) <= 0) command = ""
  close(d "/cmdline")
  gsub(/\000/, " ", command); sub(/^.*\/bin\//, "", command)
  sub(/^[0-9]+\/?/, "", d); n = split(ARGV[i], p, "/")
  printf "%s|%s|%s|%s|%s\n", p[n], rss, pss, ticks, substr(command, 1, 90)
}
exit
"""

TABLES = """
select n.nspname || '.' || c.relname, pg_total_relation_size(c.oid),
       coalesce(s.n_live_tup, 0), coalesce(s.n_tup_ins, 0), coalesce(s.n_tup_upd, 0), coalesce(s.n_dead_tup, 0)
from pg_class c join pg_namespace n on n.oid = c.relnamespace
left join pg_stat_user_tables s on s.relid = c.oid
where c.relkind in ('r', 'm') and n.nspname not in ('pg_catalog', 'information_schema', 'pg_toast')
union all select '=database', pg_database_size(current_database()), 0, 0, 0, 0
"""


def run(*command, timeout=300):
    return subprocess.run(command, capture_output=True, text=True, timeout=timeout)


def container(service):
    return f"{PROJECT}-{service}-1"


def engine(path):
    connection = http.client.HTTPConnection("docker", timeout=20)
    connection.sock = socket.socket(socket.AF_UNIX)
    connection.sock.settimeout(20)
    connection.sock.connect(DOCKER)
    connection.request("GET", path)
    answer = json.loads(connection.getresponse().read())
    connection.close()
    return answer


def log(text):
    line = f"{time.strftime('%H:%M:%S')} {text}"
    print(line, flush=True)
    with (RESULTS / "events.log").open("a") as file:
        file.write(f"{time.time():.1f} {text}\n")


def sample(slices, stop):
    """The cgroup of each hub: processor time, throttling, memory."""
    while not stop.is_set():
        begun = time.time()
        for name in slices:
            try:
                stats = engine(f"/containers/{container('hub-' + name)}/stats?stream=false&one-shot=true")
                cpu, memory = stats["cpu_stats"], stats["memory_stats"]
                parts = memory.get("stats", {})
                throttled = cpu.get("throttling_data", {})
                row = [f"{time.time():.1f}", cpu["cpu_usage"]["total_usage"], throttled.get("throttled_periods", 0),
                       throttled.get("periods", 0), memory.get("usage", 0), parts.get("inactive_file", 0),
                       parts.get("anon", 0), parts.get("file", 0), parts.get("shmem", 0), memory.get("limit", 0)]
                with (RESULTS / name / "cgroup.csv").open("a") as file:
                    file.write(",".join(map(str, row)) + "\n")
            except Exception as error:  # a hub that is down has no figures
                log(f"sample {name}: {type(error).__name__}: {error}"[:200])
        try:
            with (RESULTS / "host-load.csv").open("a") as file:
                file.write(f"{time.time():.1f},{os.getloadavg()[0]:.2f}\n")
        except OSError:
            pass
        stop.wait(max(1, 10 - (time.time() - begun)))


def snapshot(name, label, devices):
    hub = container("hub-" + name)
    taken = {"at": time.time(), "label": label, "devices": devices}
    listed = run("docker", "exec", "--privileged", "--user", "0", hub, "sh", "-c",
                 f"awk 'BEGIN {{ {PROCESSES} }}' /proc/[0-9]*")
    # The shell and the awk that read /proc are the measurement, not the hub.
    taken["processes"] = [line for line in listed.stdout.splitlines() if "|sh -c awk" not in line]
    tables = run("docker", "exec", container("psql"), "psql", "-h", f"/hub/{name}", "-U", "anima_super",
                 "-d", "anima", "-At", "-F", "|", "-c", TABLES)
    taken["tables"] = tables.stdout.splitlines()
    disk = run("docker", "exec", "--privileged", "--user", "0", hub, "sh", "-c",
               # One `du` for each folder: one `du` for all would count each file once only.
               "cd /var/lib/anima/hub && for f in . database database/cluster database/cluster/pg_wal link log files; "
               "do du -sk $f 2>/dev/null; done; true")
    taken["disk_kib"] = disk.stdout.splitlines()
    inspect = run("docker", "inspect", "--format", "{{.RestartCount}} {{.State.OOMKilled}} {{.State.Status}}", hub)
    taken["container"] = inspect.stdout.strip()
    for fault in (listed, tables, disk):
        if fault.returncode:
            log(f"snapshot {name} {label}: {fault.stderr.strip()[:200]}")
    with (RESULTS / name / "snapshots.jsonl").open("a") as file:
        file.write(json.dumps(taken) + "\n")


def status(name):
    try:
        return json.loads((RESULTS / name / "ctl" / "status.json").read_text())
    except (OSError, ValueError):
        return {"devices": 0, "note": "no status"}


def provision(slices, devices, limit):
    begun = time.time()
    waiting = set(slices)
    for name in slices:
        (RESULTS / name / "ctl" / "target").write_text(str(devices))
    while waiting and time.time() - begun < limit:
        for name in list(waiting):
            if status(name)["devices"] >= devices:
                log(f"{name}: has {devices} devices after {time.time() - begun:.0f} s")
                waiting.discard(name)
        time.sleep(3)
    for name in waiting:
        log(f"{name}: only {status(name)['devices']} of {devices} after {limit} s: {status(name).get('note')}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--slices", default="free,solo,plus")
    parser.add_argument("--steps", required=True)
    parser.add_argument("--settle", type=int, default=60)
    parser.add_argument("--provision-limit", type=int, default=900)
    asked = parser.parse_args()
    slices = asked.slices.split(",")
    stop = threading.Event()
    sampler = threading.Thread(target=sample, args=(slices, stop), daemon=True)
    sampler.start()
    try:
        for step in asked.steps.split(","):
            devices, minutes = int(step.split(":")[0]), float(step.split(":")[1])
            log(f"step {devices}: provisioning")
            provision(slices, devices, asked.provision_limit)
            time.sleep(asked.settle)
            for name in slices:
                snapshot(name, "start", devices)
            log(f"step {devices}: window of {minutes} min starts")
            for half in ("middle", "end"):
                time.sleep(minutes * 30)
                for name in slices:
                    snapshot(name, half, devices)
                    now = status(name)
                    log(f"step {devices} {half} {name}: devices={now['devices']} errors={now.get('errors')} "
                        f"ws={now.get('ws_events')} note={now.get('note', '')[:120]}")
            log(f"step {devices}: window ends")
    finally:
        stop.set()
        sampler.join(timeout=30)


if __name__ == "__main__":
    main()
