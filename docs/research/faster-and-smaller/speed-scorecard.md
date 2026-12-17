# Speed scorecard: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The bars are FAS-001 to FAS-009 of the [proposal](../../proposals/faster-and-smaller.md); they tighten DEV-001, MOT-001 and MAT-007 and do not replace them.

Version: 1.3. Date: 2026-12-16 (state at 07:11 PST; section 7 is the end state of the run). State: the metrics, the guards and the controls are defined. The baseline batches ran under the timed lock on `fleet_1000` at commit `3796d7149` (cli and hub in two batches, the client once). Section 5 gives the numbers; each is marked "baseline" or "not a baseline". G4 and G5 are not measured under the lock.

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

## 7. Results after a bet (end state of the run)

State at Wed 2026-12-16 07:11 PST. `origin/dev` is at `998e84627`. A gain is "in dev" (merged, `git merge-base --is-ancestor` true), or "pushed, waits for the train" (on `origin` with its branch name; the gates run or the train has it ready), or "local only". The train plan at 07:11 says: ready for the next train are `perf/client-standing-devices-list`, `perf/cli-tests-tables-1` and `perf/machine-kept-hub-connection`; the gates still run for `perf/hub-device-recent-beats`, `perf/hub-uptime-hour-edges`, `perf/machine-peer-lines`, `perf/machine-runner-watch` and `perf/workspace-clone-gate`.

Times were taken at a machine load of 4 to 37, as the load is written in each report; they are indicative and are not baselines. Counts are exact. No gain here has been confirmed by a person, a real device, a Mac or the real Tauri window. Every "after" was measured by the run on a Linux laptop, in a browser build or with a private daemon, against the parent of the branch, in pairs taken in turns.

### 7.1 The bars that are NOT reached

| Id | Bar | Baseline | Now (best measured) | True distance | Why |
| --- | --- | --- | --- | --- | --- |
| S6 hub start to first read | 100 ms | 2,869 / 2,457 ms | Not measured again on the fleet after the branches. The hub half of the page is in `dev` (S7). Count only: statements before the first answer 7,209 to 911 (8,028 to 1,634 in the second reproduction), no time gain on `dev` (1,295 against 1,326 ms). | About 2.4 s | The floor is the Devices page (1.2 to 1.4 s at baseline), a cold page cache of a new database and the first request. The branch (+176 lines) was not built. |
| S1 app launch to the first row | 100 ms | 3,795 ms Chromium, 3,607 ms WebKit (one batch) | Not measured again. No branch in `dev` or pushed changes it. | About 3.7 s | The cost is 3 serial fetch waves and the wait for the hub; `client-launch-one-wave` (the Devices request about 1.07 s earlier on the small fleet) and `client-launch-chunk` are not built. FAS-D1 and FAS-D2 are open. |
| S2 Devices cold | 16.7 ms known, 100 ms from the hub | 2,369 / 2,580 ms | Hub half: in `dev`, CPU -40 %, wall equal on STATUS, cold NAME slower (see 7.2). Client half: back to the list paints in 214 ms (parent 1,114 ms), pushed, not in `dev`. A first open still waits for the 9.6 MB page. | About 2.3 s for a first open; about 0.2 s for a return | The Devices read is 1.4 s at baseline and the sort by uptime on a store of 1,000 devices is the rest (FAS-D10). |
| S12 daemon, "no wakeup that does no work" | 0 idle wakeups | 141 / 142 wakeups a second | 137.7 to 25.3 a second (median of 5 pairs, load 8 to 37), in `dev` | About 25 wakeups a second | The 2-second sampling stays (FAS-008), the rest is pushes, the claim, the reads of sessions, children and named timers. The floor estimate is 5 to 8 a second (not measured); `lsblk` to `/sys/block` needs FAS-D11. |
| S7 `Devices` own time | 1 ms | 1,436 / 1,402 ms | About 1.4 s wall at STATUS (equal); UPTIME page 2,658 to 2,963 ms to 735 to 795 ms on the pushed branch | About 0.7 s above the bar even on UPTIME | 2 to 3 us for each of 70 k values is 134 to 212 ms of CPU (FAS-D10); one statement for the uptime of STATUS is 1.6 to 2.3 s. |
| S3 open a device | 16.7 ms header, 100 ms body | 388 / 558 ms | Header 70.7 to 36.5 ms (5 of 5 pairs), local branch `perf/client-device-open` | 20 ms above 16.7 ms | The header is drawn in 2 frames from the held row; the bar of one frame is not met. |
| S5 frames, S4 Hosting | p95 16.7 ms; 100 ms | 256 ms p95; 1,378 ms | Not changed | About 240 ms; 1.3 s | The cost is 200 Svelte row components (spike `list-never-leaves`); no bet built. |

### 7.2 Each metric: baseline, bar, state now, true distance, control

| Id | Baseline | Bar | State now | Distance to the bar | Control |
| --- | --- | --- | --- | --- | --- |
| S7 `Devices` page, hub work | 1,436 / 1,402 ms, 8.76 MB, 27 statements | 1 ms own time | In dev (`perf/hub-devices-page-primed`, merge `3d077b0e4`): hub CPU 40 % less and statements 50 to 70 % less in every pair; wall on STATUS equal (2,111 and 2,182 ms: the one uptime statement of 1.6 to 2.3 s is untouched); UPTIME 35 % less; cold NAME slower in 5 of 5 pairs (2,540 to 2,886 ms, cause not found). Cost: +346 product and +154 test lines. | About 1.4 s | `c-axum-row.row` 0.032 ms |
| S7 UPTIME sort | Parent 2,658 to 2,963 ms for the page | 1 ms | Pushed, waits for the gates (`perf/hub-uptime-hour-edges`, d90e508c3): 735 to 795 ms for the page (5 pairs, load 4 to 9); rows read 2.88 M to 0.28 M (the builder's estimate; 2x short on rows in the fixture window). Answers differ from the parent for 948 of 950 devices by at most 0.44 points on the bench fleet, because that fleet's hour rows disagree with its minute rows (section 8). | About 0.7 s | none |
| S7 `Device.recentBeats` | Today's document: 8,559,741 bytes, 548,803 values, 91,800 rows read for the beats of 200 devices | smaller | Pushed, gates run (`perf/hub-device-recent-beats`, 6df7f075a): the field exists in the contract. On a document that asks only for the bars: bytes 8.56 to 1.35 MB, values 548,803 to 60,803, rows 91,800 to 10,000, hub CPU 86 to 90 % less, wall 3x less (5 of 5). On the full page the same bytes are 8.75 to 1.64 MB only if the client draws from the field. **The client does not use the field yet, so no user gain exists yet.** | n/a until the client asks | none |
| S2 back to the list (paint) | 1,114 ms, 24 frames, 7 long tasks of 739 ms | 16.7 ms | Pushed, ready for the train (`perf/client-standing-devices-list`, 62756ab3c): tap to painted rows 214 ms (181 to 215; 5 of 5 pairs), frames 24 to 2, long tasks 2 of 245 ms. **Paint only.** Bytes are unchanged (9,640,803 to 9,640,458 B) and the hub still builds the whole page on each return; the list requests go 3 to 1. The "0 requests, 808 B" of the first spike does not hold. | About 200 ms | none; load 6.9 to 8.9 |
| S3 open a device | 70.7 ms (68.5 to 94.8), 3 requests, 4 frames | 16.7 ms | Built and measured, **local only** (`perf/client-device-open`, 2f66a7a0c; it sits on the standing list, which is not in `dev`): header 36.5 ms (35.0 to 37.8; 5 of 5 pairs, -48 %), 1 request (`DeviceOpen`) in 5 of 5, 2 frames. A failed answer costs 1 + 3 requests (before: 3). +68 product lines. Chromium only. | About 20 ms | none; load 3.6 to 7.4 |
| Copy without `stringify` (desktop) | One `JSON.stringify` of the answer for each copy | 0 | In dev (`perf/client-copy-no-stringify`, merge `ef90c1231`, about +10 lines): count 1 to 0 for an answer above the limit. **No time was measured**: the copy exists only in the desktop shell; estimate 30 to 60 ms for 10 MB, unmeasured. Check: [HT-436](../../need-human-testing.md). | not measurable here | short answer: 1 before, 1 after |
| S12 daemon at rest | 141 / 142 wakeups a second | 0 idle wakeups | In dev (`perf/machine-reading-one-job`, merge `bf72f7136`, +83 product, +230 test lines): the reading of `/proc`, the power supplies and the GPU is one blocking job. Pairs on private daemons, laptop with 5 power supplies: median 137.7 to 25.3 wakeups a second (5 pairs, load 8 to 37; the first spike: 140 to 23); 1,792 value checks equal. A fix removed a flag shared by the sampling task and the hardware probe. Check: [HT-439](../../need-human-testing.md). | About 25 a second | timers of the code 1 to 2 a second (estimate) |
| S12 peer lines (fork for each `runner.sock` connection) | 12.5 `ps` a minute | 0 | Pushed, gates run (`perf/machine-peer-lines`, 566a2a754): `ps` count 0 at rest and under load; a `List` call 17.6 to 1.03 ms (10 of 10 pairs, load 16.3). Wakeups unchanged (-3 %): the gain is the fork, not a wakeup. Linux only; macOS built, not run. | none | the same call to the parent |
| S12 runner watch | 12 accepts a minute | 0 | Pushed, gates run (`perf/machine-runner-watch`, bb781d6bb): 12 to 1 accepts a minute (the 60 s backstop); a policy change reaches the cycle in under 0.04 s (parent 0.96 to 4.98 s); wakeups -7 %, **under the 10 % rule**, so a count win and not a wakeup win. A 17th watcher evicts the daemon's own watch; no loop after the fix. | none | the parent |
| S12 managed transcripts wake | A 250 ms wake loop | none | In dev (`perf/machine-managed-transcripts-wake`, merge `46e70f8b3`): a defect fix with paused-time tests; no wakeup number of its own. | none | none |
| S12 kept hub connection | A new connection to the hub for each request (13 to 14 connections in 35 s of the restart check) | none | Pushed, ready for the train (`perf/machine-kept-hub-connection`, e991b3ed3): the link processes make 31 % to 39 % fewer voluntary switches (device link 48.3 to 29.9 a second, hub link 41.6 to 25.5; every pair) and 26 to 29 % fewer read and write calls for each request; the daemon itself wakes as often (142.7 to 143.6). Linux only. | none | the parent |
| Lines of `threads` on Linux | | none | In dev: `perf/machine-threads-unix-only`, merge `10387e292`: 173 product lines fewer by the counter (the branch reported 140); no speed number. | | |
| S8, S9, S11 | 3.6 / 4.3 ms; 3.74 / 3.97 ms; 130 / 129 ms | 100 ms; 10 ms; device + 100 ms | Met at baseline, not changed. `cli-one-noun-tree` reverted (completion scripts could not stay byte-identical). | none | `/usr/bin/true` 0.31 ms; OpenSSH 118 ms |
| S10 MCP call | not a baseline (264 / 475 ms) | 10 ms own | Not a baseline; the own share is about 36 ms above a direct hub read (batch B). | about 26 ms | the same document to the hub, 443 ms |
| G1 to G3 | see section 5 | guard | Not measured after any change. The hub branches in `dev` and pushed can move G1 and G3; no run was made. | | |
| G4 sizes | hub 128.4 MB, `anima` 63.4, daemon 39.1 | none | Spike only (FAS-D6): fat LTO, one codegen unit and strip give hub 60.9, `anima` 34.8, daemon 21.1 MB. Not built. | | |
| G5 build time | not measured under the lock | none | Not measured. | | |

A metric that is "met at baseline" (S8 to the socket, S9, S11) had no distance to close; the run kept them as guards.

## 8. What the bars do not say

- The Devices page gains (S7) are measured on a fleet whose minute and hour uptime rows disagree. The answers of `perf/hub-uptime-hour-edges` differ from the parent's on that fleet for that reason (a fixture fault, not a new kind of answer). On data that the hub wrote, the minute and the hour rows are written in one transaction.
- The bench fleet template needs the human review step of ROL-036 before a hub at `377c48a53` or newer serves it. Two migrations (1054, 2224) were added after the baseline commit; a run database made from the older template needs `anima-hub migrate`.
- GitHub gave the train runs no macOS arm64 runner several times (capacity); jobs were cancelled and the gates were run again. That is a cost of the pipeline, not of a branch.
- A check that only a person can do stays open: the real Tauri window ([HT-434](../../need-human-testing.md)), the macOS keychain ([HT-433](../../need-human-testing.md)), the desktop copy ([HT-436](../../need-human-testing.md)) and the daemon at rest on a laptop with batteries ([HT-439](../../need-human-testing.md)). The checks of the pushed branches have no entry yet; the entry comes with the branch.
