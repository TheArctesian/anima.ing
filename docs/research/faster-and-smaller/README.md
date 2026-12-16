# Research: faster and smaller

Part of the proposal [faster-and-smaller.md](../../proposals/faster-and-smaller.md). This folder is a record. A report here must not add a requirement (PLN-010); the requirements are FAS-001 to FAS-018 of the proposal.

Version: 1.3. Date: 2026-12-15 (state at 13:00 PST). The harness (task W1) measured a first set of numbers, and on 2026-12-15 the baseline batches ran under the timed lock on `fleet_1000`. The speed scorecard marks each number "baseline" or "not a baseline"; the earlier first readings stay in its section 6.

## Documents

| Document | Job |
| --- | --- |
| [method.md](method.md) | The harness commands, the locks and the machine, the keep-or-revert rule, the fleet with its volumes and the decision on the raw history, and the controls. |
| [speed-scorecard.md](speed-scorecard.md) | The metrics S1 to S12 and the cost metrics G1 to G5: clock start, clock stop, where measured, bar, baseline and control. Hub metrics cold and warm. A separate table holds the first readings that are not the baseline. |
| [size-scorecard.md](size-scorecard.md) | The first output of the counter for each lane, product code and test code apart, and the distance to half. The columns "after" are empty. |
| [shape-scorecard.md](shape-scorecard.md) | The results of `quality:limits`, `quality:names` and `quality:imports`, the clone report, and the steps of the paths of each lane with the guesses. |
| [bets.md](bets.md) | Each bet with its state and its numbers so far, counts apart from times, and the handoffs between lanes. |

## State at Tue 2026-12-15 13:00 PST

Ten branches of the run are in `dev` (documents, the harness, removals and test tables: about 2,900 code lines removed). Five more are pushed and wait for the gates or the train. Eight branches with commits are local only, on the operator's laptop, not measured or not reviewed: [bets.md](bets.md), sections 8 and 9. The speed scorecard (section 7) and the size scorecard (section 5) give the distance to each bar and to half. Open decisions FAS-D8 to FAS-D17 are in section 5 of the proposal. Half of the code is not reachable by this route.

## What will be added

- The ratio of each bet against the baseline of the speed scorecard, and a second batch of the client numbers.
- The result of each bet, with what was learned from a spike that failed.
- The output of the counter and the shape measurements at the end.
- The final report.

The open decisions that a bet raised are in section 5 of the proposal (FAS-D1 to FAS-D17). The human checks of the run are in [need-human-testing.md](../../need-human-testing.md) (`HT-434`, `HT-433`).
