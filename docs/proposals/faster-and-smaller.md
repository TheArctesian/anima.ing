---
kind: Proposal
state: Direction decided
evidence: Version 1.0 (2026-12-14). R-NEW-fasterandsmaller (operator, 2026-12-14) names the lane tasks W1 to W5. Nothing is built yet.
---

# Proposal: faster and smaller (FAS)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

From: the orchestrating session of the run "faster and smaller", 2026-12-14.
Version: 1.0. Date: 2026-12-14.
Status: the header of this document holds the state (PLN-020). History: Direction decided.
Map: [work-plan.md](../work-plan.md). This proposal serves row 4.26 of [priorities.md](../plan/priorities.md).
Identifiers: FAS-001 to FAS-018. Tasks: W1 to W5. Open decisions: none yet.

## 1. Goal

The operator wants the application to be fast and small, with targets that tuning cannot reach
(R-NEW-fasterandsmaller). Work must be removed: a screen that needs no request, a query that never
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

- **FAS-016.** This run adds no function. A change of `contracts/schema.graphql` that only adds is approved; a change that removes a field or changes its meaning is an open decision (R-NEW-fasterandsmaller).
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

None yet. A bet that needs a change of a requirement is added here with its measured gain.

## 6. Records

Run folder (working state, not the record): `~/anima-perf-run/`

The scorecards, the method and the result of each bet are in [research/faster-and-smaller/README.md](../research/faster-and-smaller/README.md).
