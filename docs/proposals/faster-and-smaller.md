---
kind: Proposal
state: Direction decided
evidence: Version 1.0 (2026-12-14). R-881 (operator, 2026-12-14) names the lane tasks W1 to W5. Nothing is built yet.
---

# Proposal: faster and smaller (FAS)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

From: the orchestrating session of the run "faster and smaller", 2026-12-14.
Version: 1.0. Date: 2026-12-14.
Status: the header of this document holds the state (PLN-020). History: Direction decided.
Map: [work-plan.md](../work-plan.md). This proposal serves row 4.26 of [priorities.md](../plan/priorities.md).
Identifiers: FAS-001 to FAS-018. Tasks: W1 to W5. Open decisions: FAS-D1 to FAS-D7.

## 1. Goal

The operator wants the application to be fast and small, with targets that tuning cannot reach
(R-881). Work must be removed: a screen that needs no request, a query that never
runs, a layer that is gone, one thing written one time where three copies were. The three goals
(speed, size, shape) are one goal. A change that adds lines is paid for by a removal in the same lane.

Until the operator approves this proposal, the bars below tighten DEV-001, MOT-001 and MAT-007 of
the [design specification](../spec/design-spec.md) and do not replace them.

## 2. Requirements

### 2.1 Speed

- **FAS-001.** What the client can know before the operator asks (a screen, a list, a detail) is on the screen in the next frame: 16.7 ms.
- **FAS-002.** What needs the hub shows its content 100 ms after the tap.
- **FAS-003.** The own time of the hub for a read is less than 1 ms at p95.
- **FAS-004.** The application shows real content 100 ms after launch.
- **FAS-005.** The hub answers the first signed-in GraphQL read on the full database 100 ms after the start of its process. `/health` does not touch the database and proves nothing.
- **FAS-006.** An `anima` command uses 10 ms of its own time, apart from the answer of the hub.
- **FAS-007.** A session shows its first frame 100 ms after "open", apart from the time of the device.
- **FAS-008.** The daemon at rest has no wakeup that does no work. Its 2-second sampling is a function and stays.
- **FAS-009.** The ratio for each metric: 30 times faster is the least to aim at, 100 times is the stretch. A metric is finished at its bar, or at a floor that survived an attack: the five questions of the research folder (can the work be removed, done earlier, done once, done in the background, or done in a different place?).

### 2.2 Size

- **FAS-010.** The repository ends with less than half of the code lines of the first output of the counter.
- **FAS-011.** Product code and test code each aim at half. Tests do not carry the goal alone.
- **FAS-012.** Each function stays. Each behaviour stays under test.

### 2.3 Shape

- **FAS-013.** Each change moves the code toward CUPID and the UNIX standard of AGENTS.md: each unit has one job, each behaviour has one owner.
- **FAS-014.** A gain that gives a rule ("no request on the path of a tap") gets a check that fails when the rule is broken, proved with one passing case and one failing case.
- **FAS-015.** A gain that makes a different metric worse is reverted, or recorded as a trade for the operator to decide.

### 2.4 Limits of the run

- **FAS-016.** This run adds no function. A change of `contracts/schema.graphql` that only adds is approved; a change that removes a field or changes its meaning is an open decision (R-881).
- **FAS-017.** No security rule is weakened (credential encryption, the audit log, the checks of host keys and certificates, LOG-007) and no live state is shown stale where the specification demands live state.
- **FAS-018.** A bet that needs a change of a requirement of the design specification is spiked, measured, and written here as an open decision. It is not built.

## 3. Method

1. A harness first: the benchmark, a synthetic fleet of 1,000 devices and 10,000 checks with the history of DB-009, and the counter of code lines.
2. A control for each metric: the same stack with no Anima code. The time above the control is reported next to the total.
3. Hub metrics are measured cold and warm. Release builds only; timed runs are pinned to fixed cores under a lock.
4. Keep or revert: five pairs of parent and change (ten below 5 ms). Keep a speed change that wins each pair with a gain of 10 percent or more. A count (queries, rows, bytes, wakeups) is preferred to a time.
5. Each lane proposes bets first. A bet is a local spike that is built only far enough to measure. A spike is never pushed.
6. A floor is written only after the five questions of FAS-009, with its evidence and the redesign that was tried against it.
7. A removal is kept if the counter fell and no metric is worse. A code that moved or a code that a generator writes is no removal.
8. Each pushed branch passes `bun run gates:changed` on the machine of the run; GitHub runs the full gates.

## 4. Tasks

| Task | Lane and paths | State |
| --- | --- | --- |
| W1 | Workspace: the harness first (benchmark, fleet, counter), then the release profile, the small crates, the dependencies, code written twice in two lanes, and the checks in `quality/`. | Not started |
| W2 | Hub: `crates/hub`, `crates/anima-database`, `crates/anima-gateway`, `crates/guac-protocol`. | Not started |
| W3 | Client: `apps/client`, `apps/desktop`, `design/`. | Not started |
| W4 | Command line and MCP: `crates/anima-cli`. | Not started |
| W5 | Machine side: `crates/daemon`, `crates/daemon-core`, `crates/anima-os-*`, `link/`. | Not started |

## 5. Open decisions

| Number | Question | State |
| --- | --- | --- |
| FAS-D1 | May a device status be drawn from the recent copy at launch, muted and with its age, on each launch and not only when the hub cannot be reached? This changes the meaning of R-157 and FND-007. | Open. Gain: not measured yet. The launch to real content (FAS-004) cannot reach its bar while the first row waits for the hub; the numbers so far are in [research/faster-and-smaller/speed-scorecard.md](../research/faster-and-smaller/speed-scorecard.md) (first readings, not the baseline). Evidence: `~/anima-perf-run/reports/bets-client.md`, bet B1b. |
| FAS-D2 | May the desktop application stay resident, so that a launch is only the display of a window that already exists? This changes a function: the application starts hidden at login and the window hides when it closes. | Open. Gain: not measured yet; the control (an empty window of the shell) is not measured. Evidence: `~/anima-perf-run/reports/bets-client.md`, bet B3. |
| FAS-D3 | May the folder `apps/desktop/src-tauri/spikes/od7` be removed? It holds 1,580 code lines and runs on no target. `docs/deferred.md` still holds an open check for it (the line that asks the operator to run the OD-7 spike). | Open. Gain: 1,580 code lines of product code (counter, exact). Nothing else changes. Evidence: `~/anima-perf-run/lanes/client/paths-before.md` and the counter output `~/anima-perf-run/runs/counter-baseline.files.txt`. |
| FAS-D4 | May `anima` read the token once in each login session from the kernel session keyring, and not from the key store at each command (CMD-012)? The keyring is memory only, belongs to the user and ends with the session; logout and a change of token must clear it. | Open. Gain: the key store costs 5 to 16 ms for each command (ad hoc measurement at load 27 to 45, not the baseline); the command with a token in the environment takes about 3.7 to 6.8 ms of its own time. This bet is the way to the bar of FAS-006 on a normal install. Evidence: `~/anima-perf-run/reports/bets-cli.md`, bet B1, and `~/anima-perf-run/lanes/cli/paths-before.md`, path F1. The cost of the macOS keychain is a human check (HT-NEW-keychaincost). |
| FAS-D5 | May the tracked copy `crates/anima-cli/schema.graphql` (6,785 code lines) be replaced by a copy that the build and the package step make from `contracts/schema.graphql`? INS-011 demands a copy that a gate compares, so this changes INS-011. | Open. Gain: 6,785 code lines (exact). Risk: a symbolic link fails on a Windows checkout; the copy must be made by `build.rs` and by a step before `cargo package`. Evidence: `~/anima-perf-run/reports/bets-cli.md`, bet B4; the gate that compares is `crates/anima-cli/tests/it/coverage.rs`. |
| FAS-D6 | Which release profile? Fat LTO, one codegen unit and stripped symbols take the 8 carried programs from 254.6 MB to 129.2 MB (hub 128.4 to 60.9, `anima` 63.4 to 34.8, daemon 39.1 to 21.1), and the cold release build from 1,003 s to 1,928 s. The gates use the dev profile and do not pay; each release job pays about 15 more minutes. | Open. Gain in size: exact (`nm` and file sizes). Build times: estimate (different loads). The speed of the hub, the start time and the cli faults are not measured. The variants (strip only, thin LTO with strip) are being measured. Evidence: `~/anima-perf-run/reports/bets-workspace.md`, bet W1. |
| FAS-D7 | Must the hub domains become crates, so that the compiler holds the boundary and an edit rebuilds one crate? This changes Section 13 of the design specification and moves about 281,000 lines; 875 lines of the text-parsing check in `quality/` can then go. | Open. Gain: estimate only (5 to 10 times faster rebuild of the hub after a one-line change; the hub crate alone takes 718 s in release today). Not spiked, because many sessions edit the hub. Evidence: `~/anima-perf-run/reports/bets-workspace.md`, bet W2. |

A bet that needs a change of a requirement is added here with its measured gain. "Estimate" means that
the number comes from the code or from a different load and is not a measurement of the run.

## 6. Records

Run folder (working state, not the record): `~/anima-perf-run/`

The scorecards, the method and the result of each bet are in [research/faster-and-smaller/README.md](../research/faster-and-smaller/README.md).
