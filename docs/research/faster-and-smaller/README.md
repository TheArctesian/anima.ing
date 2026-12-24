# Research: faster and smaller

Part of the proposal [faster-and-smaller.md](../../proposals/faster-and-smaller.md). This folder is a record. A report here must not add a requirement (PLN-010); the requirements are FAS-001 to FAS-018 of the proposal.

Version: 1.4. Date: 2026-12-16 (state at 07:11 PST, the end of the run). The harness (task W1) measured a first set of numbers, and on 2026-12-15 the baseline batches ran under the timed lock on `fleet_1000`. The speed scorecard marks each number "baseline" or "not a baseline"; the earlier first readings stay in its section 6.

## Documents

| Document | Job |
| --- | --- |
| [method.md](method.md) | The harness commands, the locks and the machine, the keep-or-revert rule, the fleet with its volumes and the decision on the raw history, and the controls. |
| [speed-scorecard.md](speed-scorecard.md) | The metrics S1 to S12 and the cost metrics G1 to G5: clock start, clock stop, where measured, bar, baseline and control. Hub metrics cold and warm. A separate table holds the first readings that are not the baseline. |
| [size-scorecard.md](size-scorecard.md) | The first output of the counter for each lane, product code and test code apart, the output on `dev` at the end of the run, the lines that the landed merges removed, and the distance to half. |
| [shape-scorecard.md](shape-scorecard.md) | The results of `quality:limits`, `quality:names` and `quality:imports`, the clone report, and the steps of the paths of each lane with the guesses. |
| [bets.md](bets.md) | Each bet with its state and its numbers so far, counts apart from times, and the handoffs between lanes. |

## State at Wed 2026-12-16 07:11 PST (end of the run)

Seventeen branches of the run are in `dev` (documents, the harness, removals, test tables and the speed branches for the Devices page, the copy of an answer and the daemon at rest). Eight more are pushed and wait for the gates or the train. Four things exist only on the operator's laptop: [bets.md](bets.md), sections 9 to 13. Half of the code was not reached: the counter on `dev` reads product 622,800 and test 433,389 (baseline 605,289 and 424,918); the run removed a net 2,226 lines; other sessions added about 28,000 in the same time ([size-scorecard.md](size-scorecard.md), sections 4 to 6). Four speed bars are not reached: hub start to first read, launch of the app, the cold open of Devices, and a daemon at rest with no wakeup that does no work ([speed-scorecard.md](speed-scorecard.md), section 7.1). Open decisions FAS-D8 to FAS-D20 are in section 5 of the proposal. No gain is confirmed by a person, a real device, a Mac or the real window.

## What the next run starts with

[bets.md](bets.md), section 13 holds the ordered list: land what waits, push `perf/client-device-open`, use `Device.recentBeats` in the client, then the bets that were not started, each with its measured expectation.

## What will not be added to this record

This is the last record of the run "faster and smaller". The next run starts from these documents and from the open decisions of the proposal. The human checks of the run are in [need-human-testing.md](../../need-human-testing.md) (`HT-433`, `HT-434`, `HT-436`, `HT-439`).
