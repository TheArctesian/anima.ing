# Speed scorecard: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The bars are FAS-001 to FAS-009 of the [proposal](../../proposals/faster-and-smaller.md); they tighten DEV-001, MOT-001 and MAT-007 and do not replace them.

Version: 1.0. Date: 2026-12-14. State: the metrics, the guards and the controls are defined. No baseline is written: the baseline batch has not run under the timed lock. The column "baseline" says "not measured yet" until it does.

## 1. Rules for a number in this document

- A baseline number is one that was taken under the timed lock, on a release build, pinned to the fast cores, on the fleet of [method.md](method.md), with its load written next to it. Hub metrics have a cold value (after a restart) and a warm value.
- A number from another run is not a baseline. It goes into section 5, with its load.
- A count (statements, rows, bytes, requests, wakeups, instructions) does not change with the load and is preferred to a time.
- A metric is finished at its bar, or at a floor that survived the five questions of FAS-009 (remove, do earlier, do once, do in the background, do in another place).
- A bar that is reached on an empty fleet is not reached. Several tables are empty in the synthetic fleet (events, notifications, sessions, thresholds, secrets); a screen that reads them is measured on empty data, and the row of that metric says so.

## 2. The metrics

"Where" names the process that is measured. The browser build is measured with Playwright (Chromium and WebKit) against a release hub on the fleet. The real Tauri window is not measured by the run (see [HT-NEW-taurilaunch](../../need-human-testing.md)); until a person runs it, a number for the client is a number of the browser build.

| Id | Metric | Clock starts | Clock stops | Where | Bar | Baseline | Control |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Launch to real content | Start of navigation (`timeOrigin`) | The first device row (`a[data-device-id]` in `tbody tr th.c-name`) is painted: observed by a mutation observer, stamped on the next animation frame | Browser build against a release hub with the fleet; the real window only by a person | 100 ms (FAS-004) | not measured yet | An empty page (`about:blank`) and `/health` of the hub |
| S2 | Open the Devices screen | Capture-phase click on `a[href="/devices"]`, started from `/settings` | The first device row is painted. A guard fails the run if the row was there before the click. | Browser build | 16.7 ms for what the client knows, 100 ms for what needs the hub (FAS-001, FAS-002) | not measured yet | The same click on a screen with no request (Extensions) |
| S3 | Open a device | Click on a device row link | The tab panel with `aria-busy=false` is painted. The selector can be true before the last request lands; the number is a lower bound. | Browser build | 16.7 ms for the header from the row, 100 ms for the body (FAS-001, FAS-002) | not measured yet | The same click with the answer of the hub already held |
| S4 | Open a heavy screen (Hosting) | Click on `a[href="/hosting"]` | The first `tr.group` is painted | Browser build | 100 ms (FAS-002) | not measured yet | Extensions (2 requests, 10 KB) |
| S5 | Frames while devices change | Start of a 10 s window with a pusher that sends new values | End of the window: the gaps between animation frames and the long tasks (`longtask`) | Browser build, Chromium. The long-task count of WebKit is not trusted. | No frame longer than 16.7 ms at p95 and no long task (FAS-001, MAT-007); the charter names 1,000 changing devices | not measured yet | The same window with no push (the hub also writes about 20 `heartbeatAdded` a second by itself) |
| S6 | Hub start to the first signed-in read | `Bun.spawn` of the release hub on a clone of the fleet, with the token already in the database | The full client `Devices` document (first 200, sort by status) answered with data and no error | Release hub, pinned | 100 ms (FAS-005) | not measured yet | `c-axum-row`: an axum program that reads one row from the same PostgreSQL; `start-exit`: a program that starts and exits |
| S7 | Hub operations, warm and cold | Just before the POST to `/graphql` | The body is read, over loopback | Release hub, pinned. 15 operations of the heavy screens, 50 warm requests each after 5 warm-ups | Own time of the hub for a read under 1 ms at p95 (FAS-003); 100 ms from tap to content (FAS-002) | not measured yet | `c-axum-row` |
| S8 | A row that ingestion writes, to its change on a screen | The POST to `/daemon/v1/push`, or the push to the socket, or the push to the painted text | The event on the subscription socket (hub), or the changed text painted (client) | Release hub; browser build | No bar in the charter. The scorecard keeps the ratio until the operator names a bar. | not measured yet | The acknowledgement of the hub (about 40 to 48 ms in the first readings) |
| S9 | The own time of `anima` | `fork` and `exec` of `anima device list --json` (hyperfine, pinned), the hub replaced by a stub that serves the recorded answers | The process exits | `anima` on the fast cores, with the token in the environment and with the token in the key store; both the default path and the path with the environment set | 10 ms (FAS-006) | not measured yet | `/usr/bin/true`, and the Rust `start-exit` once it is built |
| S10 | One MCP tool call | The write of `tools/call anima_fleet_overview` | The answer line with the same id | `anima mcp`, warm and first call | The own share under 10 ms apart from the answer of the hub (FAS-006) | not measured yet | The same GraphQL document sent straight to the hub |
| S11 | Session: open to the first frame | Just before the `startSession` mutation | The first `/terminal` WebSocket message with output of the device stand-in | Release hub with a user-level `sshd` as the device | 100 ms apart from the time of the device (FAS-007) | not measured yet | OpenSSH straight to the same `sshd` |
| S12 | The daemon at rest | 30 s after `anima-daemon run` starts, enrolled and idle | 120 s later | `anima-daemon` with a counting proxy for the hub requests | No wakeup that does no work (FAS-008). The 2-second sampling stays. | not measured yet | The count of the timers of the code (about 1 to 2 a second, estimate) |

Cost metrics. A gain that raises one of these is reverted or recorded as a trade (FAS-015).

| Id | Metric | What is counted | Where | Baseline |
| --- | --- | --- | --- | --- |
| G1 | The cost of ingestion | Statements and rows for a push of 1 point and of 100 points; the time of the push | Release hub | not measured yet |
| G2 | The cost of a write | Statements for the frozen `UpdateDevice` mutation (name only) | Release hub | not measured yet |
| G3 | The memory of the hub | `VmRSS` after 5 s of rest and after 20 reads of the Devices screen | Release hub | not measured yet |
| G4 | The size of each binary and of the client bundle | Bytes of `anima-hub`, `anima`, `anima-daemon`, the other carried programs, and the client build (JS, gzip, files) | `perf-measure` | not measured under the lock (first reading, section 5) |
| G5 | The build time | Wall time of a cold release build and of a release build after a one-line change in the hub | `perf-measure`, under the timed lock with no other build | not measured yet |

## 3. The fleet that the numbers use

Section "The fleet" of [method.md](method.md) gives its volumes. The first four baseline numbers that a metric needs are the commit (`3796d7149`), the fleet (`fleet_1000`), the batch label and the load at the start.

## 4. Controls

The charter asks for a control for each metric: the same stack with no Anima code. The time above the control is reported next to the total. A control is not an excuse; it is the first floor to attack.

| Control | What it is | State |
| --- | --- | --- |
| `c-axum-row` | An axum program that reads one row from the same PostgreSQL; its time from start to the first answer | Built into the harness; first smoke reading of 18.5 ms from start to the first row, not timed |
| `start-exit` | A binary that starts and exits | In the same harness crate; the cli control uses `/usr/bin/true` until it is built |
| An empty Tauri window | The shell with no Anima code | Not measured |
| `about:blank` and `/health` | The browser with no page, and a plain-text answer of the hub | Measured in the first readings (section 5) |
| OpenSSH direct | The `ssh` program to the same `sshd` | Measured in the first readings (section 5) |

## 5. First readings, not the baseline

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

## 6. Results after a bet

| Id | Baseline | After | Ratio | Bar | Reached |
| --- | --- | --- | --- | --- | --- |
| S1 to S12 | | | | | |
