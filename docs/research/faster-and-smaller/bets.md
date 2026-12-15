# Bets: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The rules for a bet are in section 3 of the [proposal](../../proposals/faster-and-smaller.md) and in the charter of the run.

Version: 1.0. Date: 2026-12-14. State of the run when this was written: about 22:10 PST on the first day. The state of each bet is the state in the working file of the run (`~/anima-perf-run/state.json`) and in the reports named in each row. A bet that needs a change of a requirement is an open decision of the proposal (FAS-D1 to FAS-D7) and is not built.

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
