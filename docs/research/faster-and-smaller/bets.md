# Bets: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The rules for a bet are in section 3 of the [proposal](../../proposals/faster-and-smaller.md) and in the charter of the run.

Version: 1.1. Date: 2026-12-15. Sections 1 to 7 are the state of 2026-12-14 22:10 PST; sections 8 and 9 give the state at Tue 2026-12-15 13:00 PST and replace them where they differ. State of the run when this was written: about 22:10 PST on the first day. The state of each bet is the state in the working file of the run (`~/anima-perf-run/state.json`) and in the reports named in each row. A bet that needs a change of a requirement is an open decision of the proposal (FAS-D1 to FAS-D7) and is not built.

How to read a row. "Counts" are exact (statements, rows, bytes, requests, frames, wakeups, instructions). "Times" are from a loaded machine and are not baseline numbers unless the row says that they were taken under the timed lock. "Estimate" means that the number comes from the code, or from a different load. A spike is a local branch that is never pushed.

## 1. Hub

| Bet | What it removes | State | Numbers so far |
| --- | --- | --- | --- |
| hub-devices-page: a planned page with no 10 ms batch sleep, status read once, and a thin list (a strip, not 100,000 beats) | The 10 ms windows of two loader levels, two reads of all 1,000 devices for each page, and the beat nodes of the list | Spike in progress. The spike with the planned page and the status read once is measured; the form with a thin list needs the field in [the handoff](#7-handoffs) `hub-and-client-to-hub-recent-beats`. | Counts, one page of 200 devices on the 1,000-device fleet: the parent answers 8,261,607 bytes and 528,878 GraphQL values with 19 statements and 454,655 rows read cold. The spike variants answer the same bytes (8,261,611 and 8,261,559), so the size of the answer is the next step. Warm median wall time: parent 3,138 ms, first spike 2,786 ms, second spike 1,024 ms (load 9 to 19, indicative, not a baseline). Files: `~/anima-perf-run/runs/hub-devices-page-*-counts.json`. |
| hub-start: a start that does only what the first read needs | The serial start of seven steps, 10 statements before "hub started" and 89 more in the next 230 ms from background jobs, and the connection fan-out of the first read | Queued after hub-devices-page | First readings only (section 5 of [speed-scorecard.md](speed-scorecard.md)): 690 and 757 ms, 1,041 statements before the first read (100-device fleet, not timed). |
| hub-pin: the certificate pin checked in the one handshake | A second connection from the hub to the device to read the certificate | Parked. The prize is small on a LAN and the security review costs more. | Not measured. |
| hub test harness: one test hub | 13 domain harnesses (2,753 lines) and 27 hand-built `Dependencies` | Goes to the size sweep | Estimate: a third of the hub test lines. Not spiked. |

Source: `~/anima-perf-run/reports/bets-hub.md`, `critic-hub.md`, `~/anima-perf-run/lanes/hub/`.

## 2. Client

| Bet | What it removes | State | Numbers so far |
| --- | --- | --- | --- |
| client-live-listing: one live Devices list across navigations, and a detail whose header draws from the row | The request and the answer of 9.6 MB each time a person returns to the list, and 2 of the 3 requests when a device opens | Spiked and reproduced by a second agent. The spike is not built. Four defects must be fixed in a build (see below). | Counts, exact: back to the list 4 requests to 1 and 9,627,428 bytes to 761; a tap on a row 3 requests to 1. Pinned and under the timed lock (the reproduction, 5 pairs, load 3.6 to 5.4): back to the list 464 ms to 148 ms (3.1 times), open a device 72 ms to 43 ms (1.7 times); the spike won each pair. The bar of 16.7 ms is not reached: about 0.7 s on a loaded machine is the render of 200 rows with 50 cells each (10,000 `span` elements and a transition on each row). Files: `~/anima-perf-run/reports/spike-client-live-listing.md`, `repro-client-live-listing.md`. |
| client-draw-only-what-is-visible (next, queued) | The render of 10,000 cells, and the freeze while devices change | Not started. It follows the finding of the spike. | Not measured. First readings of S5 show 183 to 217 ms frames and 86 to 138 long tasks in 10 s under pushes ([speed-scorecard.md](speed-scorecard.md), section 5). |
| client-launch-chunk | The modules that the first screen does not need, and a wait for fonts of up to 3,000 ms | Queued; a first smoke build exists | The stringify of the 9.6 MB answer takes 31 ms and the parse 80 ms at 1,000 devices (load 19 to 21, not a baseline). |
| client-copy-at-launch | The wait for the hub before the first row | Open decision FAS-D1. Measure only. | Not measured. |
| client-resident | The start of the process and the window | Open decision FAS-D2. Measure the control only. | Not measured. |
| client tests in tables | Repeated set-up in the tests of the client | Size sweep | Estimate only. |

Defects that a build of client-live-listing must carry (from the spike): the subscription library does not subscribe again after a socket drop, so a list that stays alive goes deaf; a device beyond page 1 that turns down belongs on page 1 and a push cannot add it; the subscription `HeartbeatAdded` has no `message` and no `since` (the handoff `client-to-hub-heartbeat-added-message`); and the held state must be dropped on sign-out and on a change of hub.

## 3. Command line and MCP

| Bet | What it removes | State | Numbers so far |
| --- | --- | --- | --- |
| cli-own-time: no second process start, a lazy tree of commands, and no second store | The re-execution of `anima` for the session bus, and the build of about 95 % of the clap tree | Critic done, then spike (workflow running) | Ad hoc, not a baseline: the key store costs 5 to 16 ms for each command; with the token in the environment `device list` takes 3.7 to 6.8 ms of its own time; the re-exec costs about 0.6 ms and 1.9 million instructions. A token read once in each login session is the open decision FAS-D4. Files: `~/anima-perf-run/runs/spike-cli-own-time-*`, `~/anima-perf-run/lanes/cli/adhoc-times.md`. |
| cli-one-declaration: one declaration for each command and its tool, the checks noun first | 241 input structs of the tools (about 1,350 lines), the nested tool enums (about 620 lines) and the copies of the projections | Queued | Estimate: 9,000 to 13,000 lines. The clone count of the lane (3,516 pairs with 20 shared fingerprints or more) is the evidence of the overlap. |
| cli-schema-copy: no tracked copy of the contract | `crates/anima-cli/schema.graphql`, 6,785 lines | Open decision FAS-D5 | Exact count. |
| cli tests as tables | Repeated fake-hub set-up (607 uses of `FakeHub`) | Size sweep | Estimate: 10,000 to 13,000 of 36,300 test lines. |

Source: `~/anima-perf-run/reports/bets-cli.md`, `critic-cli.md`.

## 4. Machine, Anima OS and link

| Bet | What it removes | State | Numbers so far |
| --- | --- | --- | --- |
| machine-peer-ancestors: no whole-machine `ps` for each connection to `runner.sock` | One `ps` process for each connection (about 12.5 a minute at rest) | Spiked; built on a local branch | Counts: the parent starts 12.5 `ps` a minute at 12.5 accepts a minute; the spike starts none (`~/anima-perf-run/runs/peer-ancestors/count-*-p1.json`). On an installed daemon (60 s, load 27 to 36): 17 `ps` and 4 `df` a minute, about 264 voluntary context switches a second. The callers are not all named ([handoff](#7-handoffs) `machine-to-client-runner-sock-callers`). |
| machine-watch-rows: thread sync watches local state, `statvfs` for `df`, fewer worker threads | The 5 s cycles that read settings and `runner.sock`, and 17 worker threads | Queued | The first reading of S12 is 144 wakeups a second (cause not found) against 1 to 2 timers a second in the code. |
| machine-doorbell: the hub rings and the daemon stops asking | The idle requests of the poll loops | Parked. The prize is limited by the 30 s freshness rule. | Not measured. |
| os: evaluate once and build once; the console host without Python; one owner of the release feed and the sets | 8 of 9 instantiations of the package set; 968 crate entries to 274; the PySide6 host | Reports in `~/anima-perf-run/reports/bets-os.md`. No spike yet. | Counts from a dry run: 613 derivations of one appliance are built locally. Estimate: ISO evaluation from 2 to 2.5 minutes to 30 to 45 s. |
| link (Go): about 100 context switches a second seen on the installed `anima-link` | Not yet known | Scouting. No report yet. | Not measured. |

## 5. Workspace

| Bet | What it removes | State | Numbers so far |
| --- | --- | --- | --- |
| workspace-release-profile (W1): fat LTO, one codegen unit, stripped symbols | Symbol tables, and code that each codegen unit and each crate copies | Size spiked by the lead; speed and the variants being measured. Open decision FAS-D6. | Exact sizes of the 8 carried programs: 254.6 MB to 129.2 MB (hub 128.4 to 60.9, `anima` 63.4 to 34.8, daemon 39.1 to 21.1). `strip` alone gives hub 98.4. Build time (estimate, different loads): 1,003 s to 1,928 s. The speed of the hub and the cli faults are not measured. |
| workspace-hub-crates (W2): hub domains as crates | A rebuild of 281,000 lines for each edit, and 875 lines of the text-parsing check | Open decision FAS-D7. Not spiked. | Estimate only. |
| workspace-clone-gate (W3): a shrink-only clone check | Permission for a copy to grow back | To build after the first removals | Today 663 pairs share 40 fingerprints or more; the cli holds 346 and the hub 246 of them ([handoff](#7-handoffs) `workspace-to-cli-clone-pairs`). |
| workspace tests of the small crates in tables (W4) | Test lines of 52 small crates (30,710) | Size sweep | Estimate: about 10,000 lines. |
| remove the crate `crates/theme` | 73 code lines of a crate with no dependent, the Rust output of the design tokens, and their tests | Built, reviewed (verdict GOOD) and pushed as branch `perf/workspace-remove-theme-crate` | Counter, before and after on the same ref: workspace lane 79,319 to 79,285 lines; the client lane loses 36 lines (the design generator and its test); 70 code lines in all. No metric is worse (design tests 356 pass). Files: `~/anima-perf-run/reports/build-workspace-remove-theme-crate.md`, `review-...`, `verify-...`. |
| hub version with one owner | A second copy of the version type in the hub and in `release-record` | Verified (GO); not built when this was written | Exact count: not yet. Same derives, same parse rule, same text. |
| one multi-role program for the carried binaries | | Killed by measurement | Five of the 8 programs are 0.9 to 13 MB; the shared runtime is small in the symbols. The saving is 20 MB or less of 255 (estimate). |

Source: `~/anima-perf-run/reports/bets-workspace.md`.

## 6. Counts apart from times

| Subject | Count | Time (not a baseline) |
| --- | --- | --- |
| Devices page, 200 devices | 8.26 MB, 528,878 values, 19 statements | 3.1 s warm median at load 9 to 15 |
| Back to the list | 4 requests to 1, 9.6 MB to 761 bytes | 464 ms to 148 ms, pinned |
| Idle `ps` of the daemon | 12.5 a minute to 0 | not timed |
| Release binaries | 254.6 MB to 129.2 MB | build 1,003 s to 1,928 s (estimate) |
| `crates/theme` | 70 code lines | none |

## 7. Handoffs

The notes are in `~/anima-perf-run/handoffs/` (the working folder of the run, not in this repository). Each holds a request, the evidence and an empty answer of the lane lead.

| Note | From and to | Subject |
| --- | --- | --- |
| `hub-and-client-to-hub-recent-beats` | hub and client to hub | A field of the contract that gives the newest beats of a device, so that the list stops asking for 50 beats of each check |
| `machine-to-client-runner-sock-callers` | machine to client | Who connects to `runner.sock` at rest |
| `workspace-to-hub-async-graphql-size` | workspace to hub | 14.7 MB of the hub binary is `async_graphql` |
| `workspace-to-cli-clone-pairs` | workspace to cli | 346 large clone pairs inside `anima-cli` |
| `client-to-hub-heartbeat-added-message` | client to hub | `HeartbeatAdded` has no `message` and no `since` |

## 8. Every bet at Tue 2026-12-15 13:00 PST

"Reproduced" means that a second agent measured the same direction. "Built" means a branch with commits. Times are indicative (load 6 to 25); counts are exact. No gain is confirmed by a person, a real device or a Mac.

| Bet | Spike result | Reproduced | Built | Why |
| --- | --- | --- | --- | --- |
| hub devices page (primed loaders, hour-based uptime, `Device.recentBeats`) | Client page 2.8 / 3.6 / 5.3 s to 0.31 / 0.36 / 1.5 s; 8.26 MB to 1.54 MB | Yes | Part A built and measured KEEP: pushed `perf/hub-devices-page-primed`. Part C (`recentBeats`) built, local `perf/hub-device-recent-beats`, not measured, not reviewed. Part B (hour edges) not built: the builder left uncommitted files and no commit. | CPU -40 %, statements -50 to -70 %; wall equal on STATUS (one uptime statement of 1.6 to 2.3 s is untouched), cold NAME 2,540 to 2,886 ms slower, cause not found. |
| hub ready rows (rows kept ready, no per-field resolution) | Named by the spike: 2 to 3 us per value is the floor | No | No | Started nowhere: usage. Sending rows without resolution is an open decision (FAS-D10). |
| hub start / first read | Statements 7,209 to 911 (8,028 to 1,634); no time gain | Count only | No | The floor is the Devices page. +176 lines for a count. Do not build for time. Scheduler (768 statements, one UPDATE per overdue check) not touched (CHK-001, R-102). |
| hub lost pushes | No push is lost (100 of 100 at every hop); two subscriptions on the page | Yes | None needed | The harness watched a DOWN device (scenario defect). The 503 is by design (2 in flight for each address, K8 Section 6). |
| hub version with one owner | Verified GO | n/a | Local `perf/hub-version-one-owner` (a35b6a806); the gates did not complete: two reviews refused the push for lock starvation | Not measured, not reviewed to the end. |
| hub loaders one shape (size) | | | No | Chain went on to C; not started. |
| hub pin, one test hub | Parked / size sweep | No | No | Small prize; one test hub is the hub test campaign, not started (no build slot). |
| client live listing (one live list, detail from the row) | Back 4 requests to 1, 9.6 MB to 761 B; back 464 to 148 ms; open 72 to 43 ms | Yes | No | Bar 16.7 ms not met (render of 200 rows). Ported by hand into the standing list. |
| client list never leaves | Back 148 to 30 ms, 0 requests; open 5.6 % worse; one-element bar: DOM nodes -63 %, no time gain | Yes | No | The cost is 200 Svelte row components, not cells. Next run: `client-list-kept`; "0 requests" is lost to live state unless the hub adds a device-change event. |
| client standing devices list | Back: 1 Devices request, 9.6 MB; frames to painted 32 to 2 | Measured KEEP | Local `perf/client-standing-devices-list` (ffca1689d), reviewed twice and refused (300-line limit, held rows kept after a hub refusal, stale writes; then a mockup record and a changed measure). Third round started, outcome not known. | Not pushed: not reviewed to the end. |
| client launch chunk | No time gain | Yes | No | The cost is 3 serial fetch waves. |
| client launch one wave | Devices request about 1.07 s earlier, CSS 32 to 1 (small fleet) | Partly | No | +150 lines, removes none; build with the hub page work next run. |
| client copy without `stringify` | Count 1 to 0 | Counts | Pushed `perf/client-copy-no-stringify` (152f5264c, about +10 lines) | Desktop time needs the shell (entry comes with the branch). Estimate 30 to 60 ms for 10 MB, unmeasured. |
| client copy at launch (FAS-D1), resident app (FAS-D2) | Measure only | | No | Open decisions. |
| client remove threads screen, unused files, tests in tables | | | Landed | See [size-scorecard.md](size-scorecard.md), section 5. |
| cli own time | Bar met at baseline (3.74 / 3.97 ms); key-store floor is the 1024-bit DH, 15.2 of 20.8 M instructions | Yes | No | Nothing to gain on the measured path; the key store is an open decision (FAS-D8). |
| cli one noun tree (lazy clap) | | n/a | Built, reverted, not pushed (patch in the run folder) | The completion scripts for bash, zsh and fish could not stay byte-identical (CMD-028). |
| cli no re-exec; own Secret Service read | | | No | +150 and +130 lines, regressions under ssh and cron; hand-written credential transport. |
| cli one declaration; a read tool is its document | 15 % of tool inputs equal a command input; -1.5 % on 4 nouns (bar 15 %), 11.8 lines for a tool | Yes (dead) | No | Dead by measurement: the one owner already exists for 71 of 109 read tools. |
| cli schema copy (-6,785) | Exact count | n/a | No | Open decision FAS-D5. |
| cli tests in tables (23 k family) | | | Local `perf/cli-tests-tables-1` (f855bb529), campaign not finished, not reviewed | The largest test prize of the run. |
| machine peer ancestors (no `ps` for each connection) | 12.5 `ps` a minute to 0; with a client that connects 10 times a second 556 to 0 a minute, children CPU 94 times less | Yes | Local `perf/machine-peer-lines` (180a565ae), waits for measure and the Opus security review (who may call the runner). | The gain is the fork, not a wakeup at rest (switches -3 %). |
| machine runner watch | | | Local `perf/machine-runner-watch` (1705b0d61), not measured, not reviewed | 60 s backstop until agent-threads has Removed. |
| machine one clock (reading as one job) | 141 to 23 wakeups a second (19 with `current_thread`) | Yes | Local `perf/machine-reading-one-job` (0c450020b), not measured with the frozen harness, not reviewed | About 125 wakeups a second had no owner before; about 20 are left. `lsblk` to `/sys/block` needs a change of MET-027 (FAS-D11). |
| machine managed transcripts wake | A 250 ms wake loop in `scheduling.rs` | Paused-time tests and fail cases | Pushed `perf/machine-managed-transcripts-wake` (e9b8f11c5) | A defect fix; +23 product and +35 test lines accepted by the orchestrator. |
| machine threads unix only | -140 lines | n/a | Pushed `perf/machine-threads-unix-only` (840b9f08c) | The 11 local test failures equal on the merge base and the tip (environment: port 443, host memory). |
| machine disk `statvfs` | | | Local `perf/machine-disk-statvfs` (a6ae9bbe7), not measured, not reviewed | A hang rule and the removal signal need a decision at build time. |
| machine worker threads (2) | Threads 59 to 36, not wakeups | | No | Held. |
| machine doorbell | | | No | Parked: the 30 s freshness rule. |
| link rest (beat merge, silence-only beat, kept stream, pool) | Beat merge and silence give nothing; the 85 switches a second are a screen stream (75 to 135 whatever the beat); connection pool -25 % syscalls, 15 to 0.5 connections a minute | Yes | No | The claim about the installed binary needs the operator (FAS-D13). |
| link tests in tables | 1 family kept (92 to 74), 3 reverted | | Landed (`link-tests-tables-1`) | |
| os console host in Rust (WebKitGTK) | PSS 383 to 226 MB (-41 %), processes 4 to 3, first paint -8 %; voluntary switches 101 to 170 a second (worse) | Yes | No | The renderer is the operator's decision (FAS-D12). Estimate: +1.2k Rust, -1.6k product and -1.06k test Python. |
| os one `nix build` | Estimate: half the release evaluations | | No | Not certain by reading; Nix cannot run here at user level; a CI run must show it. |
| deploy tests in tables | | | Landed (`deploy-tests-tables-1`) | The VPS refusal tests were left out of the round. |
| deploy K1 amendment files that the hub serves | | | No | Open decision FAS-D14 (CON-001). |
| workspace release profile | Hub 128.4 to 60.9 MB (fat + strip); strip alone 0.72 to 0.77 | Yes | No | Open decision FAS-D6; thin LTO gives nothing. |
| workspace hub as crates | | | No | Open decision FAS-D7; no spike. |
| workspace clone gate | `quality:clones`, 3.8 s | Replayed | Pushed `perf/workspace-clone-gate` (b4e0c9f2d) as a report command | As a failing gate it was not safe: 4 of 8 foreign merges would have failed, 7 of 7 pairs read were false. |
| workspace one `nix` / multi-role binary | Killed by the measurement of the lead | | No | Saving 20 MB or less of 255 (estimate). |
| workspace remove `crates/theme`; harness | | | Landed | |

## 9. Branch states at Tue 2026-12-15 13:00 PST

Landed in `dev` (10): `documents-faster-and-smaller`, `workspace-remove-theme-crate`, `documents-records-1`, `client-tests-tables-1`, `deploy-tests-tables-1`, `client-remove-threads-screen`, `link-tests-tables-1`, `client-remove-unused-files`, `documents-records-2`, `workspace-harness`.

Pushed to `origin`, gates running or waiting for the train (5): `perf/hub-devices-page-primed` (63097b275, measured KEEP), `perf/machine-managed-transcripts-wake` (e9b8f11c5), `perf/client-copy-no-stringify` (152f5264c), `perf/machine-threads-unix-only` (840b9f08c), `perf/workspace-clone-gate` (b4e0c9f2d; all Linux jobs passed, the macOS runner was cancelled twice for capacity; a rerun of the failed jobs was started). Also: `perf/documents-records-3`, this record.

Local only, with commits, on the operator's laptop and nowhere else (8). A local branch is not in `origin`: if the laptop is lost, the work is lost.

| Branch | Tip | Measured | Reviewed |
| --- | --- | --- | --- |
| `perf/hub-device-recent-beats` | ef8ecb4a4 | No | No |
| `perf/hub-version-one-owner` | a35b6a806 | n/a (a refactor) | No: two reviews refused the push for lock starvation; the finisher did not end |
| `perf/machine-runner-watch` | 1705b0d61 | No | No |
| `perf/machine-reading-one-job` | 0c450020b | Spike reproduced; the branch is not measured | No |
| `perf/machine-peer-lines` | 180a565ae | Spike reproduced; the branch is not measured | No (needs the security review) |
| `perf/machine-disk-statvfs` | a6ae9bbe7 | No | No |
| `perf/client-standing-devices-list` | ffca1689d | Measured KEEP, then the bet changed ("paint held rows, re-read behind"); measure repeated in round 3 | Refused twice; round 3 unfinished |
| `perf/cli-tests-tables-1` | f855bb529 | n/a | No (campaign running) |

The hub ready-rows bet, the client `list-kept` and `launch-one-wave`, and the machine, hub and cli test campaigns were not started. Claims `docs/claims/fas-w1.md` to `fas-w5.md` are still on `dev`; the next session deletes them (AGENTS.md, step 8).

## 10. Human checks of the run

In `docs/need-human-testing.md` on `dev`: HT-434 (the real Tauri window) and HT-433 (the macOS keychain). Carried by its own pushed branch: the entry for the copy without `stringify` (`perf/client-copy-no-stringify`). The checks below have no entry, because their code is neither in `dev` nor pushed. The entry comes with the branch.

| Check | What it needs | Branch |
| --- | --- | --- |
| Wakeups at rest on a real device | A real machine and a counter | `perf/machine-reading-one-job` |
| The runner watch on the desktop | A desktop with a running runner | `perf/machine-runner-watch` |
| Peer lines on Linux and on a Mac | A real daemon, a Mac | `perf/machine-peer-lines` |
| The list that stays alive, in WebKit and in the Tauri window | A window and a flight that runs | `perf/client-standing-devices-list` |
| The installed link under a screen stream (the 85 switches a second) and on Android | The installed binary, a device | none (spike only; FAS-D13) |
| The Tauri launch (control) | The real window | HT-434 covers it |
| The cost of the keychain | A Mac | HT-433 covers it |

## 11. Not placed

- A security note from the cli critic (not acted on): the private key of the Secret Service key exchange in the dependency `dbus-secret-service` comes from `fastrand`, not from a cryptographic generator (`session.rs:318-319`). The operator should know it.
- Fleet defects (not fixed): the minute and hour uptime rows disagree (a defect of `fleet.sql`, handoff `hub-to-workspace-fleet-uptime-rows` not written); check configuration has a `type` key; the double and skew fleets and G5 and the Tauri control were not made.
- The raw rule on pushes: spikes were not pushed as visible branches (a relayed request, not from the operator in this chat, was not acted on).
- Handoff `client-to-hub-device-change-event`: the hub adds a device-change event, or "0 requests on back" is lost to live state.
