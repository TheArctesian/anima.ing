# Speed scorecard: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The bars are FAS-001 to FAS-009 of the [proposal](../../proposals/faster-and-smaller.md); they tighten DEV-001, MOT-001 and MAT-007 and do not replace them.

Version: 1.2. Date: 2026-12-15 (state at 13:00 PST). State: the metrics, the guards and the controls are defined. The baseline batches ran under the timed lock on `fleet_1000` at commit `3796d7149` (cli and hub in two batches, the client once). Section 5 gives the numbers; each is marked "baseline" or "not a baseline". G4 and G5 are not measured under the lock.

## 1. Rules for a number in this document

- A baseline number is one that was taken under the timed lock, on a release build, pinned to the fast cores, on the fleet of [method.md](method.md), with its load written next to it. Hub metrics have a cold value (after a restart) and a warm value.
- A number from another run is not a baseline. It goes into section 6, with its load.
- A number is a baseline only if two batches agree (charter). The rule: the two medians differ by no more than the larger spread times the larger median, where the spread is (largest minus smallest) over the median of the run medians. A metric measured in one batch is not a baseline.
- A count (statements, rows, bytes, requests, wakeups, instructions) does not change with the load and is preferred to a time.
- A metric is finished at its bar, or at a floor that survived the five questions of FAS-009 (remove, do earlier, do once, do in the background, do in another place).
- A bar that is reached on an empty fleet is not reached. Several tables are empty in the synthetic fleet (events, notifications, sessions, thresholds, secrets); a screen that reads them is measured on empty data, and the row of that metric says so.

## 2. The metrics

"Where" names the process that is measured. The browser build is measured with Playwright (Chromium and WebKit) against a release hub on the fleet. The real Tauri window is not measured by the run (see [HT-434](../../need-human-testing.md)); until a person runs it, a number for the client is a number of the browser build.

| Id | Metric | Clock starts | Clock stops | Where | Bar | Baseline | Control |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Launch to real content | Start of navigation (`timeOrigin`) | The first device row (`a[data-device-id]` in `tbody tr th.c-name`) is painted: observed by a mutation observer, stamped on the next animation frame | Browser build against a release hub with the fleet; the real window only by a person | 100 ms (FAS-004) | Not a baseline (one batch): 3,795 ms Chromium, 3,607 ms WebKit; 158 requests, 11.8 MB | An empty page (`about:blank`) and `/health` of the hub |
| S2 | Open the Devices screen | Capture-phase click on `a[href="/devices"]`, started from `/settings` | The first device row is painted. A guard fails the run if the row was there before the click. | Browser build | 16.7 ms for what the client knows, 100 ms for what needs the hub (FAS-001, FAS-002) | Not a baseline (one batch): 2,369 ms Chromium, 2,580 ms WebKit | The same click on a screen with no request (Extensions) |
| S3 | Open a device | Click on a device row link | The tab panel with `aria-busy=false` is painted. The selector can be true before the last request lands; the number is a lower bound. | Browser build | 16.7 ms for the header from the row, 100 ms for the body (FAS-001, FAS-002) | Not a baseline (one batch): 388 ms Chromium, 558 ms WebKit | The same click with the answer of the hub already held |
| S4 | Open a heavy screen (Hosting) | Click on `a[href="/hosting"]` | The first `tr.group` is painted | Browser build | 100 ms (FAS-002) | Not a baseline (one batch): 1,378 ms Chromium, 2,133 ms WebKit | Extensions (2 requests, 10 KB) |
| S5 | Frames while devices change | Start of a 10 s window with a pusher that sends new values | End of the window: the gaps between animation frames and the long tasks (`longtask`) | Browser build, Chromium. The long-task count of WebKit is not trusted. | No frame longer than 16.7 ms at p95 and no long task (FAS-001, MAT-007); the charter names 1,000 changing devices | Not a baseline (one batch): p95 frame 256 ms Chromium, 123 ms WebKit with pushes; idle control 16.7 and 30 ms | The same window with no push (the hub also writes about 20 `heartbeatAdded` a second by itself) |
| S6 | Hub start to the first signed-in read | `Bun.spawn` of the release hub on a clone of the fleet, with the token already in the database | The full client `Devices` document (first 200, sort by status) answered with data and no error | Release hub, pinned | 100 ms (FAS-005) | Baseline: 2,869 ms (A), 2,457 ms (B); 7,466 statements before the first read | `c-axum-row`: an axum program that reads one row from the same PostgreSQL; `start-exit`: a program that starts and exits |
| S7 | Hub operations, warm and cold | Just before the POST to `/graphql` | The body is read, over loopback | Release hub, pinned. 15 operations of the heavy screens, 50 warm requests each after 5 warm-ups | Own time of the hub for a read under 1 ms at p95 (FAS-003); 100 ms from tap to content (FAS-002) | Baseline: `Devices` 1,436 ms (A), 1,402 ms (B), 8.76 MB, 27 statements; 12 of 13 operations agree, `DeviceMetrics.DAY` does not (section 5) | `c-axum-row` |
| S8 | A row that ingestion writes, to its change on a screen | The POST to `/daemon/v1/push`, or the push to the socket, or the push to the painted text | The event on the subscription socket (hub), or the changed text painted (client) | Release hub; browser build | No bar in the charter. The scorecard keeps the ratio until the operator names a bar. | Baseline for hub to socket: 3.6 ms (A), 4.3 ms (B). On a screen: not a number (3 of 100 pushes seen) | The acknowledgement of the hub (about 40 to 48 ms in the first readings) |
| S9 | The own time of `anima` | `fork` and `exec` of `anima device list --json` (hyperfine, pinned), the hub replaced by a stub that serves the recorded answers | The process exits | `anima` on the fast cores, with the token in the environment and with the token in the key store; both the default path and the path with the environment set | 10 ms (FAS-006) | Baseline: 3.74 ms (A), 3.97 ms (B); 8.0 M instructions | `/usr/bin/true`, and the Rust `start-exit` once it is built |
| S10 | One MCP tool call | The write of `tools/call anima_fleet_overview` | The answer line with the same id | `anima mcp`, warm and first call | The own share under 10 ms apart from the answer of the hub (FAS-006) | Not a baseline: 264 ms (A), 475 ms (B); the load differed (section 5) | The same GraphQL document sent straight to the hub |
| S11 | Session: open to the first frame | Just before the `startSession` mutation | The first `/terminal` WebSocket message with output of the device stand-in | Release hub with a user-level `sshd` as the device | 100 ms apart from the time of the device (FAS-007) | Baseline: 130 ms (A), 129 ms (B); the device alone 118 ms | OpenSSH straight to the same `sshd` |
| S12 | The daemon at rest | 30 s after `anima-daemon run` starts, enrolled and idle | 120 s later | `anima-daemon` with a counting proxy for the hub requests | No wakeup that does no work (FAS-008). The 2-second sampling stays. | Baseline: 141 (A), 142 (B) wakeups a second | The count of the timers of the code (about 1 to 2 a second, estimate) |

Cost metrics. A gain that raises one of these is reverted or recorded as a trade (FAS-015).

| Id | Metric | What is counted | Where | Baseline |
| --- | --- | --- | --- | --- |
| G1 | The cost of ingestion | Statements and rows for a push of 1 point and of 100 points; the time of the push | Release hub | Baseline: 19 statements (1 point), 14 (100 points); 3.8 and 4.3 ms, 7.2 and 6.7 ms (A, B) |
| G2 | The cost of a write | Statements for the frozen `UpdateDevice` mutation (name only) | Release hub | Baseline: 31 statements; 24.6 ms (A), 24.2 ms (B) |
| G3 | The memory of the hub | `VmRSS` after 5 s of rest and after 20 reads of the Devices screen | Release hub | Baseline: 54.4 MB (A), 54.7 MB (B) at rest; 787 MB and 822 MB after 20 reads |
| G4 | The size of each binary and of the client bundle | Bytes of `anima-hub`, `anima`, `anima-daemon`, the other carried programs, and the client build (JS, gzip, files) | `perf-measure` | not measured under the lock (first reading, section 5) |
| G5 | The build time | Wall time of a cold release build and of a release build after a one-line change in the hub | `perf-measure`, under the timed lock with no other build | not measured yet |

## 3. The fleet that the numbers use

Section "The fleet" of [method.md](method.md) gives its volumes. The four things that a baseline number needs are the commit (`3796d7149`), the fleet (`fleet_1000`), the batch label and the load at the start.

## 4. Controls

The charter asks for a control for each metric: the same stack with no Anima code. The time above the control is reported next to the total. A control is not an excuse; it is the first floor to attack.

| Control | What it is | State |
| --- | --- | --- |
| `c-axum-row` | An axum program that reads one row from the same PostgreSQL; its time from start to the first answer | Built into the harness; first smoke reading of 18.5 ms from start to the first row, not timed |
| `start-exit` | A binary that starts and exits | In the same harness crate; the cli control uses `/usr/bin/true` until it is built |
| An empty Tauri window | The shell with no Anima code | Not measured |
| `about:blank` and `/health` | The browser with no page, and a plain-text answer of the hub | Measured in the first readings (section 5) |
| OpenSSH direct | The `ssh` program to the same `sshd` | Measured in the first readings (section 5) |

## 5. The baseline

Commit `3796d7149`, `fleet_1000`, release build, under the timed lock, pinned to CPUs 0-3 and 12-15. Source: `~/anima-perf-run/runs/baseline-summary.md` and the run records. A and B are two batches; the median is the median of the run medians (five runs, three for hub B). The load is the 1-minute load at the start of the runs. A person has confirmed none of these numbers, and the Tauri window is not measured (HT-434).

Facts of the fleet that change what a number means (details in [method.md](method.md), section 4):

- Raw samples are cut to about 32 hours. The template is 84 GB.
- The minute and hour uptime rows disagree in 124,904 of 207,000 hours (a defect of the fleet script, not of the hub). The numbers that read uptime (S6, S7 `Devices`, S1 to S4) are numbers of this fleet as made. The handoff file for this defect does not exist yet.
- The double and the skew fleets are not made. The client was measured once.

| Id | Metric | A | B | Spread A and B | Bar | Control | Load A and B | State |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| S6 | Hub start to first read | 2,869 ms | 2,457 ms | 24 %, 10 % | 100 ms | `c-axum-row.start` 13.8 and 9.5 ms | 5.9 to 11.8; 8.1 to 11.4 | Baseline |
| S7 | `Devices`, warm | 1,436 ms | 1,402 ms | 2 %, 6 % | 1 ms own time | `c-axum-row.row` 0.032 ms | 7.1 to 9.2; 6.2 to 6.8 | Baseline |
| S7 | `Device` | 16.7 ms | 17.1 ms | 3 %, 10 % | 1 ms | the same | 7.1 to 8.8; 6.2 to 6.8 | Baseline |
| S7 | `DeviceChecks` | 27.1 ms | 27.0 ms | 4 %, 1 % | 1 ms | the same | 6.8 to 8.8; 5.7 to 6.8 | Baseline |
| S7 | `DeviceMetrics.WEEK` | 11.6 ms | 11.7 ms | 2 %, 3 % | 1 ms | the same | 6.7 to 8.9; 5.7 to 6.4 | Baseline |
| S7 | `DeviceMetrics.DAY` | 30.4 ms | 27.5 ms | 3 %, 8 % | 1 ms | the same | 6.7 to 8.8; 5.7 to 6.4 | Not a baseline (a difference of 9.5 % against a tolerance of 8 %) |
| S7 | `HostingMachines` | 21.3 ms | 20.9 ms | 3 %, 3 % | 1 ms | the same | 6.3 to 8.9; 5.3 to 6.3 | Baseline |
| S7 | `Events`, `Extensions`, `Me`, `RunningWork`, `Sites`, `Tags`, `Vpn` | 0.18 to 0.88 ms | 0.16 to 0.88 ms | 13 to 43 % | 1 ms | the same | 6.3 to 12.7; 5.3 to 11.1 | Baseline (wide spread; they are near the control) |
| S8 | Push to the subscription socket | 3.6 ms | 4.3 ms | 32 %, 13 % | 100 ms | none | 11.0 to 12.8; 13.6 to 16.8 | Baseline |
| S8 | Push to a changed row on a screen | 0 to 2 of 20 pushes seen in each run | | | 100 ms | | 2.6 to 4.7 | Not a number: 97 of 100 pushes were not seen (cause not found) |
| S9 | `anima device list --json`, own time | 3.74 ms | 3.97 ms | 54 %, 38 % | 10 ms | `/usr/bin/true` 0.31 ms | 6.2 to 7.1; 10.5 to 14.1 | Baseline (8.0 M instructions) |
| S10 | MCP fleet overview | 264 ms | 475 ms | 9 %, 7 % | 10 ms own | the same document to the hub 443 ms | 5.8 to 6.1; 12.3 to 13.2 | Not a baseline: the batches differ and the load differed |
| S11 | Session open to first output | 130 ms | 129 ms | 1 %, 4 % | device plus 100 ms | OpenSSH direct 118 ms | 6.6 to 7.1; 13.7 to 14.7 | Baseline |
| S12 | The daemon at rest | 141 wakeups a second | 142 | 7 %, 1 % | 0 idle wakeups | none | 0.4 to 22.8; 0.3 to 4.8 | Baseline |
| G1 | Push of 1 point; of 100 points | 3.8 ms; 7.2 ms | 4.3 ms; 6.7 ms | 32 %, 27 %; 25 %, 41 % | guard | none | 10.9 to 13.0; 10.6 to 12.1 | Baseline: 19 and 14 statements |
| G2 | `UpdateDevice` name | 24.6 ms | 24.2 ms | 8 %, 2 % | guard | none | 11.3 to 12.9; 11.3 to 12.0 | Baseline: 31 statements |
| G3 | Hub memory at rest; after 20 reads | 54.4 MB; 787 MB | 54.7 MB; 822 MB | 3 %, 3 %; 10 %, 13 % | guard | none | 7.6 to 10.0 | Baseline |
| S1 | Launch to the first row | 3,795 ms Chromium; 3,607 ms WebKit | not run | 22 %; 21 % | 100 ms | `about:blank` 20 and 27 ms; `/health` 17 and 46 ms | 6.4 to 8.9; 6.8 to 7.9 | Not a baseline (one batch) |
| S2 | Open Devices | 2,369 ms; 2,580 ms | not run | 36 %; 30 % | 100 ms | none | 7.2 to 9.4; 4.9 to 7.1 | Not a baseline (one batch) |
| S3 | Open a device | 388 ms; 558 ms | not run | 26 %; 22 % | 100 ms | none | 9.9 to 11.9; 6.2 to 8.4 | Not a baseline (one batch) |
| S4 | Open Hosting | 1,378 ms; 2,133 ms | not run | 56 %; 28 % | 100 ms | none | 4.0 to 9.9; 11.0 to 13.4 | Not a baseline (one batch) |
| S5 | Frames, with pushes | p95 frame 256 ms; 123 ms | not run | | p95 16.7 ms, no long task | idle p95 16.7 ms; 30 ms | 5.1 to 7.1 | Not a baseline (one batch; Chromium 4 runs) |

Where each clock starts and stops is in the column "Clock starts" and "Clock stops" of section 2. The run records hold the exact text for each variant.

What does not agree, and why:

- S10: the hub read of 1,000 devices is most of the time and moves with the load. The share of `anima mcp` above a direct read of the hub (36 ms in batch B) is the number to follow until two batches agree at one load.
- S7 `DeviceMetrics.DAY`: the two medians are 9.5 % apart; the larger spread is 8 %. By the rule it is not a baseline.
- Hub batch B has three runs and batch A five. The control rows have spreads up to 110 %: they are floors, not exact values.
- S8 on a screen: the harness saw the row change for 3 of 100 pushes in Chromium and for none of 80 in WebKit. Either the screen does not show a pushed value, or the harness pushes for a device that is not in view (50 of 1,000 devices could not be enrolled). The cause is not found.
- The client numbers (S1 to S5) are one batch: they are the first complete reading, not a baseline. A bet on the client must run its parent and its change in pairs.

## 6. First readings, not the baseline

These numbers were taken outside the timed lock, mostly on a small fleet (100 devices) or on the synthetic hub of the client, at the load written in the row. They show that the harness works and in which direction the metrics point. They must not be compared with a later number. They are the only numbers that exist when this document was written.

| Id | Reading | Fleet and build | Load (1 min) | Source |
| --- | --- | --- | --- | --- |
| S6 | 690 and 757 ms from start to the first signed-in read; 1,041 SQL statements before the first read | Release hub, 100 devices | about 17 | `~/anima-perf-run/lanes/workspace/progress.md` (status 20:58) |
| S7 | `Devices` warm p50 571 ms for 3.9 MB; `DeviceMetrics` (day) 120 ms; `Device` 37 ms with 19 statements | Release hub, 100 devices | about 17 | the same |
| S7 | One page of `Devices` (200 devices): 8,261,607 bytes, 528,878 values, 19 statements and 454,655 rows read cold; warm median 3,138 ms | Release hub, 1,000 devices (spike harness) | 9 to 15 | `~/anima-perf-run/runs/hub-devices-page-parent-counts.json` |
| G3 | The hub uses 52 MB at rest and 375 MB after 20 reads | Release hub, 100 devices | about 17 | `progress.md` |
| G1 | 19 statements for a 1-point push and 14 for a 100-point push | Release hub, 100 devices | not recorded | `progress.md` (smoke) |
| G2 | 30 statements for one write | Release hub, 100 devices | not recorded | `progress.md` (smoke) |
| S9 | `anima device list --json` 6.5 and 6.8 ms of own time with a token in the environment (8.0 M instructions); `--version` 3.4 ms; control `/usr/bin/true` 0.17 ms. The key-store path is not in these numbers. | 100 devices, stub | about 22 | `~/anima-perf-run/lanes/workspace/w8-cli-daemon.md` |
| S9 | The key store costs 5 to 16 ms for each command (ad hoc) | Linux, Secret Service | 27 to 45 | `~/anima-perf-run/lanes/cli/paths-before.md` |
| S10 | Warm call 73 and 97 ms, of which 69 ms is the hub read | 100 devices | 16 to 21 | `w8-cli-daemon.md` |
| S11 | 151 to 166 ms from open to the first byte; OpenSSH direct 142 to 144 ms; about 9 ms above the device (estimate) | 100 devices, stand-in `sshd` | about 22 | `w8-cli-daemon.md` |
| S12 | 144.9 and 143.5 voluntary wakeups a second on 17 worker threads; 380 and 400 ms of CPU a minute; 14.5 hub requests a minute. The cause is not found: the code holds about 1 to 2 timers a second. | Release daemon | about 30 | `w8-cli-daemon.md` |
| S1 | Launch to the first row 2.1 to 2.2 s in Chromium and 6 to 7 s in WebKit (with TLS); control `about:blank` 20 ms; 158 requests and 7.0 MB | 100 devices, browser build | 13 to 27 | `~/anima-perf-run/lanes/workspace/w7-client.md` |
| S2 | 1.2 to 1.4 s (Chromium) | the same | the same | the same |
| S3 | 0.4 s (Chromium) | the same | the same | the same |
| S4 | 0.42 to 0.48 s for Hosting, with 46 to 97 requests | the same | the same | the same |
| S5 | Frame p95 16.7 ms idle; 183 to 217 ms with pushes; 86 to 138 long tasks in 10 s | the same, 95 changing devices | the same | the same |
| S8 | A push to the painted text 87 to 552 ms; 1 to 4 of 12 pushes were not seen on the screen (cause not found) | the same | the same | the same |
| G4 | `anima` 63.4 MB, `anima-daemon` 39.1 MB, hub 128.4 MB, the client build 31.8 MB (JS 16.5 MB, 3.85 MB gzip, 804 files) | Release, default profile | not relevant | `~/anima-perf-run/runs/G4-sizes-3796d7149-*.json`, `~/anima-perf-run/reports/bets-workspace.md` |
| G5 | A cold release build of 3 programs 1,000 s; the hub crate alone 718 s after a touch | Release | 6 to 34 | `bets-workspace.md` (estimate) |

The first readings show three things that the baseline must settle: the Devices answer is about 39 KB for each device (3.9 MB for 100), the page does not answer while 1,000 devices change, and a screen that stays open can miss a pushed row (S8).

## 7. Results after a bet

State at Tue 2026-12-15 13:00 PST. No branch of the run that changes a speed metric is in `dev` yet: the landed branches are documents, tests and removals of dead code (see [bets.md](bets.md), section 8). Every "after" below is therefore "measured on branch X, not yet in `dev`" or a spike on a local branch. No gain here has been confirmed by a person, a real device or a Mac. Times were taken at a machine load of 6 to 25 and are indicative; counts are exact. "Control" is the control of section 4.

| Id | Baseline | Bar | State now | Distance to the bar | Control |
| --- | --- | --- | --- | --- | --- |
| S1 launch | 3,795 ms Chromium, 3,607 ms WebKit (one batch) | 100 ms | Not reached. No branch changes it. `client-launch-one-wave` partly reproduced (the Devices request starts about 1.07 s earlier on the small fleet, CSS files 32 to 1, "31 fewer requests" not reproduced); not built. `client-launch-chunk` not built: the cost is 3 serial fetch waves, not parse. | About 3.7 s | `about:blank` 20 ms, `/health` 17 ms |
| S2 open Devices | 2,369 ms Chromium, 2,580 ms WebKit (one batch) | 16.7 / 100 ms | Not reached. The hub half is a gain measured on branch `perf/hub-devices-page-primed` (63097b275), not yet in `dev` (see S7). The client half (standing list, kept list) is local only. | About 2.3 s | none |
| S3 open a device | 388 ms Chromium, 558 ms WebKit (one batch) | 16.7 / 100 ms | Not reached. Spike only: detail from the row 3 requests to 1, 72 ms to 43 ms (pinned, 5 pairs, load 3.6 to 5.4). Not built. | 370 ms above 16.7 ms | none |
| S4 Hosting | 1,378 ms, 2,133 ms (one batch) | 100 ms | Not reached. No bet built. | About 1.3 s | Extensions |
| S5 frames | p95 256 ms Chromium, 123 ms WebKit with pushes | p95 16.7 ms, no long task | Not reached. No branch changes it. The spike `list-never-leaves` did not touch it. Cause named by the spike: the render of 200 rows. | p95 about 240 ms | idle p95 16.7 ms |
| S6 hub start | 2,869 / 2,457 ms; 7,466 statements | 100 ms | Not reached, and not reachable by start work. The spike removed the stale watch: statements before the first answer 7,209 to 911 (reproduced as a count, 8,028 to 1,634 in the second reproduction), no time gain on `dev` (1,295 against 1,326 ms). Not built (+176 lines). The floor is the Devices page, 1.2 to 1.4 s. | About 2.4 s | `c-axum-row.start` 9.5 to 13.8 ms |
| S7 `Devices` | 1,436 / 1,402 ms, 8.76 MB, 27 statements | 1 ms own time | Gain measured on branch `perf/hub-devices-page-primed`, not yet in `dev`: CPU 40 % less, statements 50 to 70 % less, every pair; wall time on STATUS equal (2,111 and 2,182 ms: one SQL statement for uptime, 1.6 to 2.3 s, is not touched), UPTIME 35 % less; cold NAME slower in 5 of 5 pairs (2,540 to 2,886 ms, cause not found). Cost: +346 product lines, +154 test lines. The spike (hub A, B and the `recentBeats` field together, not built as one branch) went 2.8 / 3.6 / 5.3 s to 0.31 / 0.36 / 1.5 s and 8.26 MB to 1.54 MB. `Device`, `DeviceChecks`, `DeviceMetrics`, `HostingMachines` (11 to 30 ms): no bet. The 7 small reads (0.16 to 0.88 ms) are at the bar at baseline. | `Devices` about 1.4 s; per-field resolution alone is 134 to 212 ms of CPU for 70 k values | `c-axum-row.row` 0.032 ms |
| S8 push to socket | 3.6 / 4.3 ms | 100 ms | Met at baseline. On a screen: not a number. The hub loses no push (100 of 100 at every hop); the harness watched a DOWN device whose row never changes its text. | none | none |
| S9 cli own time | 3.74 / 3.97 ms (stub hub, token in the environment) | 10 ms | Met at baseline. The key-store path is not in this number (5 to 16 ms for each command, ad hoc, not a baseline). `cli-one-noun-tree` reverted: the completion scripts could not stay byte-identical. | none on this path | `/usr/bin/true` 0.31 ms |
| S10 MCP call | not a baseline (264 / 475 ms) | 10 ms own | Not a baseline; the own share is 36 ms above a direct hub read (batch B). 71 of 109 read tools already read through the operation of the command. | 26 ms above the bar (batch B) | the same document to the hub 443 ms |
| S11 session | 130 / 129 ms | device + 100 ms | Met at baseline (about 12 ms above the device). | none | OpenSSH 118 ms |
| S12 daemon at rest | 141 / 142 wakeups a second | 0 idle wakeups | Not reached. Spike `one-clock`: 140 to 23 wakeups a second (6.1 to 6.3 times, quiet; 5.6 times loaded), reproduced; local branch `perf/machine-reading-one-job`, not measured with the frozen harness, not reviewed. About 20 are left (named timers, children, hub requests); floor 5 to 8 a second (estimate). Pushed: `perf/machine-managed-transcripts-wake` (a 250 ms wake loop corrected; +23 product, +35 test lines), `perf/machine-threads-unix-only` (-140 lines); neither has a wakeup number of its own. `ps` for each `runner.sock` connection 12.5 a minute to 0 (reproduced; local branch `perf/machine-peer-lines`, needs the security review). | 141 wakeups a second at baseline; 23 on the spike | timers of the code 1 to 2 a second (estimate) |
| G1 to G3 | see section 5 | guard | Not measured after any change. | | |
| G4 sizes | hub 128.4 MB, `anima` 63.4, daemon 39.1 | none | Spike only (open decision FAS-D6): fat LTO, one codegen unit and strip give hub 60.9, `anima` 34.8, daemon 21.1 MB; strip alone 0.72 to 0.77 of the size, backtraces lose function names. Build 1.3 to 1.9 times longer (estimate). Not built. | | |
| G5 build time | not measured under the lock | none | Not measured. | | |

A metric that is "met at baseline" (S8 to the socket, S9, S11) had no distance to close; the run kept them as guards.

A check that only a person can do stays open: the real Tauri window ([HT-434](../../need-human-testing.md)), the macOS keychain ([HT-433](../../need-human-testing.md)), and the time of the desktop shell for the copy without `stringify` (entry comes with the branch `perf/client-copy-no-stringify`).
