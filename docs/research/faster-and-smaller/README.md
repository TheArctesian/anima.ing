# Research: faster and smaller

Part of the proposal [faster-and-smaller.md](../../proposals/faster-and-smaller.md). This folder is a record. A report here must not add a requirement (PLN-010); the requirements are FAS-001 to FAS-018 of the proposal.

Version: 1.2. Date: 2026-12-15. The harness (task W1) measured a first set of numbers, and on 2026-12-15 the baseline batches ran under the timed lock on `fleet_1000`. The speed scorecard marks each number "baseline" or "not a baseline"; the earlier first readings stay in its section 6.

## Documents

| Document | Job |
| --- | --- |
| [method.md](method.md) | The harness commands, the locks and the machine, the keep-or-revert rule, the fleet with its volumes and the decision on the raw history, and the controls. |
| [speed-scorecard.md](speed-scorecard.md) | The metrics S1 to S12 and the cost metrics G1 to G5: clock start, clock stop, where measured, bar, baseline and control. Hub metrics cold and warm. A separate table holds the first readings that are not the baseline. |
| [size-scorecard.md](size-scorecard.md) | The first output of the counter for each lane, product code and test code apart, and the distance to half. The columns "after" are empty. |
| [shape-scorecard.md](shape-scorecard.md) | The results of `quality:limits`, `quality:names` and `quality:imports`, the clone report, and the steps of the paths of each lane with the guesses. |
| [bets.md](bets.md) | Each bet with its state and its numbers so far, counts apart from times, and the handoffs between lanes. |

## What will be added

- The ratio of each bet against the baseline of the speed scorecard, and a second batch of the client numbers.
- The result of each bet, with what was learned from a spike that failed.
- The output of the counter and the shape measurements at the end.
- The final report.

The open decisions that a bet raised are in section 5 of the proposal (FAS-D1 to FAS-D7). The human checks of the run are in [need-human-testing.md](../../need-human-testing.md) (`HT-434`, `HT-433`).
