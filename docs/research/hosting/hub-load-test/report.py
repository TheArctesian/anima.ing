#!/usr/bin/env python3
"""Turns the raw files of measure.py and sim.py into the figures of the record.

    RESULTS=<folder> python3 report.py [free,solo,plus] > figures.json

For each slice and step the window is from the `start` snapshot to the `end` snapshot.
"""

import json
import os
import sys
from collections import defaultdict
from pathlib import Path

RESULTS = Path(os.environ["RESULTS"])
CORES = {"free": 0.125, "solo": 0.25, "plus": 1.0, "d8": 0.125}
GROUPS = ("postgres", "anima-hub", "anima-link", "anima-gateway", "anima-daemon", "anima-database",
          "anima-local-hub")


def group_of(command):
    if command.startswith("postgres"):
        return "postgres"
    first = command.split(" ", 1)[0]
    return first if first in GROUPS else "other"


def processes(snapshot):
    found = {}
    for line in snapshot["processes"]:
        pid, rss, pss, ticks, command = line.split("|", 4)
        found[pid] = {"group": group_of(command), "rss": int(rss or 0), "pss": int(pss or 0),
                      "ticks": int(float(ticks or 0))}
    return found


def tables(snapshot):
    found = {}
    for line in snapshot["tables"]:
        name, size, live, inserted, updated, dead = line.split("|")
        found[name] = {"bytes": int(size), "live": int(float(live)), "inserted": int(inserted),
                       "updated": int(updated), "dead": int(dead)}
    return found


def family(table):
    """Day partitions count as their parent."""
    head, _, tail = table.rpartition("_")
    return head if tail.isdigit() and len(tail) >= 6 else table


def percentile(values, share):
    if not values:
        return None
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int(round(share * (len(ordered) - 1))))]


def cgroup_rows(name):
    keys = ("at", "cpu_ns", "throttled", "periods", "usage", "inactive_file", "anon", "file", "shmem", "limit")
    path = RESULTS / name / "cgroup.csv"
    return [dict(zip(keys, map(float, line.split(",")))) for line in path.read_text().splitlines()]


def request_rows(name):
    rows = []
    for line in (RESULTS / name / "out" / "requests.csv").read_text().splitlines():
        at, kind, status, ms, devices = line.split(",")
        rows.append((float(at), kind, int(status), float(ms)))
    return rows


def rolling_cpu(rows, cores, span=600):
    """The highest mean over any `span` seconds, as a share of the slice's processor limit."""
    best, first = 0.0, 0
    for last in range(len(rows)):
        while rows[last]["at"] - rows[first]["at"] > span:
            first += 1
        seconds = rows[last]["at"] - rows[first]["at"]
        if seconds >= span * 0.95:
            best = max(best, (rows[last]["cpu_ns"] - rows[first]["cpu_ns"]) / 1e9 / seconds / cores)
    return best


def memory(rows):
    working = [(row["usage"] - row["inactive_file"]) / 2**20 for row in rows]
    return {"working_mib_mean": sum(working) / len(working), "working_mib_max": max(working),
            "anon_mib_mean": sum(row["anon"] for row in rows) / len(rows) / 2**20,
            "usage_mib_max": max(row["usage"] for row in rows) / 2**20, "limit_mib": rows[-1]["limit"] / 2**20,
            "share_of_limit_max": max(working) * 2**20 / rows[-1]["limit"]}


def step_figures(name, start, middle, end, cgroup, requests):
    seconds = end["at"] - start["at"]
    window = [row for row in cgroup if start["at"] <= row["at"] <= end["at"]]
    cpu = (window[-1]["cpu_ns"] - window[0]["cpu_ns"]) / 1e9 / (window[-1]["at"] - window[0]["at"])
    periods = window[-1]["periods"] - window[0]["periods"]
    figures = {"devices": start["devices"], "minutes": seconds / 60, "cores": cpu,
               "share_of_slice": cpu / CORES[name], "share_of_slice_10min_max": rolling_cpu(window, CORES[name]),
               "throttled_share": (window[-1]["throttled"] - window[0]["throttled"]) / periods if periods else 0,
               **memory(window), "containers": [start["container"], end["container"]]}

    before, after = processes(start), processes(end)
    seen = [processes(snapshot) for snapshot in (middle, end) if snapshot]
    groups = {}
    for group in GROUPS + ("other",):
        members = [[p for p in taken.values() if p["group"] == group] for taken in seen]
        ticks = sum(p["ticks"] - before.get(pid, {"ticks": 0})["ticks"]
                    for pid, p in after.items() if p["group"] == group)
        groups[group] = {"count": max(len(m) for m in members),
                         "rss_mib": max(sum(p["rss"] for p in m) for m in members) / 1024,
                         "pss_mib": max(sum(p["pss"] for p in m) for m in members) / 1024,
                         "cores": ticks / 100 / seconds}
    figures["processes"] = groups

    inside = [row for row in requests if start["at"] <= row[0] <= end["at"]]
    latency = {}
    for kind in ("devices", "tags", "sites", "push"):
        of_kind = [row for row in inside if row[1] == kind]
        good = [row[3] for row in of_kind if row[2] in (200, 204)]
        latency[kind] = {"count": len(of_kind), "failed": len(of_kind) - len(good),
                         "p50_ms": percentile(good, 0.5), "p95_ms": percentile(good, 0.95),
                         "max_ms": max(good, default=None)}
        statuses = defaultdict(int)
        for row in of_kind:
            statuses[row[2]] += 1
        latency[kind]["statuses"] = dict(statuses)
    figures["requests"] = latency

    old, new = tables(start), tables(end)
    growth = defaultdict(lambda: {"bytes": 0, "inserted": 0, "end_bytes": 0, "end_live": 0})
    for table, now in new.items():
        was = old.get(table, {"bytes": 0, "inserted": 0})
        entry = growth[family(table)]
        entry["bytes"] += now["bytes"] - was["bytes"]
        entry["inserted"] += now["inserted"] - was["inserted"]
        entry["end_bytes"] += now["bytes"]
        entry["end_live"] += now["live"]
    figures["seconds"] = seconds
    figures["tables"] = {table: entry for table, entry in growth.items()
                         if entry["bytes"] or entry["inserted"] or table == "=database"}
    figures["disk_kib"] = {"start": start["disk_kib"], "end": end["disk_kib"]}
    return figures


def main():
    result = {}
    for name in (sys.argv[1] if len(sys.argv) > 1 else "free,solo,plus").split(","):
        path = RESULTS / name / "snapshots.jsonl"
        if not path.exists():
            continue
        snapshots = [json.loads(line) for line in path.read_text().splitlines()]
        cgroup, requests = cgroup_rows(name), request_rows(name)
        steps, open_step = [], {}
        for snapshot in snapshots:
            open_step[snapshot["label"]] = snapshot
            if snapshot["label"] == "end" and "start" in open_step:
                steps.append(step_figures(name, open_step["start"], open_step.get("middle"), snapshot, cgroup, requests))
                open_step = {}
        result[name] = steps
    print(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
