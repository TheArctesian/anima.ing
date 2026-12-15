# Method: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The method is in section 3 of the [proposal](../../proposals/faster-and-smaller.md); this document gives the commands and the data.

Version: 1.1. Date: 2026-12-15.

## 1. The harness

The harness lands first, before each other change (task W1). Its place is `quality/src/bench/` with the runner `quality/src/bench/main.ts`; section 13 of the design specification names it. The harness is counted apart from the product. After the baseline it is frozen at its commit. Only the operator approves a change to it, and then both sides are measured again.

Commands (run from a worktree that holds the harness; `--tree` names the worktree that holds the release build):

```sh
bun quality/src/bench/main.ts count --ref <ref> [--out <prefix>] [--json] [--files]
bun quality/src/bench/main.ts fleet --tree <tree> --kind small|normal|double|skew [--raw-days N]
bun quality/src/bench/main.ts fleet-advance --kind normal
bun quality/src/bench/main.ts <metric> --tree <tree> --fleet fleet_1000 --runs 5
```

Metrics: `s1-launch`, `s2-devices-open`, `s3-detail-open`, `s4-heavy-open`, `s4-survey`, `s5-frames`, `s8-screen` (client; add `--browser chromium|webkit`, `--changing N`, `--window-ms N`, `--tls on|off`), `s6-hub-start`, `s7-operations`, `g1-ingest`, `g2-write`, `g3-hub-memory`, `s8-ingest-to-socket`, `c-axum-row` (hub and controls), `s9-cli`, `s10-mcp`, `s11-session`, `s12-daemon-rest` (cli, session and daemon), and `sizes` for G4. Each run writes one record with the metric, the commit, the samples, the counts and the load into the run folder. The client metrics measure the browser build with Playwright; the real Tauri window is a human check ([HT-434](../../need-human-testing.md)).

The baseline batch is one script (`baseline.sh <label>`): `fleet-advance`, then each metric five times, each area under one timed lock, pinned to the fast cores. Two batches run, so that the first can be checked against the second. Section 8 gives the rule and the result.

## 2. The machine and the locks

- The machine of the run is a laptop with 24 threads. The fast cores are CPUs 0 to 3 and 12 to 15 (5.1 GHz). Each timed process is pinned with `taskset -c 0-3,12-15`. The governor is `performance` and the power source is AC; both are written in the records.
- The operator and other sessions use the same machine. The load is written next to each number. A timed run waits for a load of the last minute below 4, for 20 minutes at most; then it runs and records the load.
- A build lock allows two cargo builds and `bun run gates:*` at one time. A timed lock allows one timed run at a time and no build of the run at that moment. A timed run announces itself, and no new build starts while it waits or runs. Timed runs are short and are batched: one lock for the five pairs, not one for each sample.
- Release builds only. Timed builds come from one measuring worktree with its own `target/`, built before the clock starts. Each worktree keeps its own `target/`; no `CARGO_TARGET_DIR` is shared. `sccache` is installed.
- Synthetic data only, on a PostgreSQL 17 that the harness starts and removes (the same Nix store binary that the gates use, with `pg_stat_statements`). No real hub, VPS, Headscale or cloud account is used. The `anima` MCP tools of the session are not used, because they talk to the real hub.
- Gates on this machine are `bun run gates:changed` under the build lock. The full gates run on GitHub (ruling of the run).

## 3. Keep or revert

- Run the parent and the change in turns: five pairs at least, ten for a metric below 5 ms.
- Keep a speed change only if it wins each pair and the gain of the medians is 10 percent or more.
- Where a count exists (statements, rows, bytes, requests, wakeups, instructions), record it and prefer it. A count does not change with the load.
- Keep a removal if the counter fell and no metric is worse.
- A gain that makes another metric worse is reverted, or it is recorded as a trade for the operator to decide (FAS-015).
- A spike is a local branch `spike/<lane>-<name>`, built only far enough to measure. It is never pushed. A real change is its own branch from `origin/dev`, named `perf/<lane>-<name>`.

## 4. The fleet

The fleet has 1,000 devices on 20 sites and 10,000 checks (10 for each device), with the history that DB-009 keeps. It is made inside PostgreSQL by `generate_series` and `COPY` (`fleet.sql`, no `random()`), one time, as a template database (`fleet_normal`, called `fleet_1000` by the metric commands). Each run makes its database from the template (a file copy of 56 GB took 83 s at a load of 20, before the clock starts). The data ends at a fixed time, and the hub reads "latest" relative to its clock; `fleet-advance` (`advance.sql`) moves the end to the present right before a timed batch.

The raw history is shortened. The charter says: if the raw rows take more than 20 minutes to make, shorten the raw history, not the number of devices and checks. Thirty days of heartbeats at full density are 277 million rows (about 20 minutes with the keys, over the limit), and thirty days of raw samples at 10 s are 3.4 billion rows (about 2 hours, estimate from the measured rate). The orchestrator decided, as the charter allows, to shorten the raw history by density and not by the number of partitions:

- Heartbeats and samples keep 31 daily partitions each, so the per-partition index probes of the latest-beat query are those of DB-009.
- Heartbeats are dense (every row) for the newest 7 days; samples are dense for the newest 1 day. Older days keep 1 row in 60.
- The minute rows are complete for 7 days, the hour rows for 90 days and the day rows for 730 days.
- Full-density raw history (about 3 hours more and about 340 GB, estimate) was not made.

Volumes of the first full build (`~/anima-perf-run/lanes/workspace/r3-fleet.md`; one run, wall 2,196 s at a load of 12 to 42, so the times are slow figures):

| Table | Rows | Bytes (data and indexes) |
| --- | ---: | ---: |
| `metrics.samples` (31 partitions) | 187,939,800 | 18.96 GB |
| `metrics.minute` (7 days) | 138,096,000 | 17.27 GB |
| `checks.uptime_minute` (7 days) | 64,680,000 | 8.09 GB |
| `checks.heartbeats` (31 partitions) | 69,702,918 | 7.06 GB |
| `metrics.hour` (90 days) | 29,605,700 | 3.70 GB |
| `checks.uptime_hour` (90 days) | 19,449,000 | 2.43 GB |
| `metrics.day` (730 days) | 10,001,000 | 1.25 GB |
| `checks.uptime_day` (730 days) | 6,570,000 | 0.82 GB |
| `checks.checks` and `metrics.series` | 10,000 and 13,700 | 4.5 MB and 2.9 MB |
| The whole database | | 56 GB |

Not made and not measured: the skewed fleet (one device with 100 times the checks; tested at 60 devices, not built at 1,000, estimate about 40 minutes and 61 GB), and the fleet of double size (estimate 112 GB and 73 minutes). A gain that depends on the data must be measured again on both. The small fleet (100 devices, 1 raw day, 4.6 GB, built in 207 s) is for smoke tests only and is never a baseline.

Tables that stay empty: `events.event_log`, notifications, thresholds, `metrics.device_keys`, secrets, sessions and the other schemas. A screen that reads them is measured on empty data, and the scorecard says so for each metric. A defect of the first fleet was fixed before the baseline: the store keeps the settings of a check without the key `type`, so a fleet that wrote the key made each check unreadable (`device get` and `check list` failed).

## 5. The controls

Each metric has a control: the same stack with no Anima code. The time above the control is reported next to the total, and the control is the first floor to attack. [speed-scorecard.md](speed-scorecard.md) lists each control and its state. An empty Tauri window is not measured yet.

## 6. Floors

A floor is written only after five questions: can the work be removed, done earlier, done once, done in the background, or done in another place? The record of a floor holds its evidence and the redesign that was tried against it. "A network round trip" is a floor only if the screen needs the network at that moment, and "process start" only if a new process is necessary.

## 7. The raw history of the run

The run folder `~/anima-perf-run/` holds the working state, the records of each timed run (one file for each run), the reports and the notes. It is not the record. This folder in the repository is the record. A number that is not here, or not in a file that this folder names, is not a result.

## 8. The baseline batches and the rule

The baseline ran on 2026-12-15 on `fleet_1000` at commit `3796d7149`, in release builds, under the timed lock, pinned to CPUs 0-3 and 12-15. Each area (cli, hub, client) holds the timed lock once. The cli and the hub ran in two batches (A and B); hub B ran three runs of each metric and not five, because the window was short. The client ran once. The numbers are in section 5 of [speed-scorecard.md](speed-scorecard.md).

- A number is a baseline if two batches agree: the two medians of the run medians differ by no more than the larger spread times the larger median. The spread is the largest run median minus the smallest, over the median. This rule is a tool of the run; the charter gives only the demand that two batches agree.
- A metric that ran in one batch is not a baseline, and a metric whose batches differ is not a baseline. The scorecard says so in its column "State".
- The load of each batch is written next to each number. A count (statements, rows, bytes, wakeups, instructions) is preferred to a time.
- No word "verified" is used for what only a person or a Mac can confirm. The Tauri window is not measured (`HT-434`), and no macOS number exists.
- The minute and hour uptime rows of the fleet disagree in 124,904 of 207,000 hours. This is a defect of the fleet script (`record_beat` writes the three rows in one transaction). The numbers that read uptime are numbers of this fleet as made. The defect is not repaired in the baseline template. A bet that depends on uptime must measure its parent and its change on a repaired copy and say so.
- Not made: the fleet of double size and the skewed fleet. A gain that depends on the size of the data stays unmeasured against them.
- The raw samples cover about 32 hours. The 30 days of raw samples (3.4 billion rows, 346 GB) were cut by `TRUNCATE` after the build (the template is 84 GB), because the build took 3 hours. Reads of raw samples older than 32 hours return nothing.
