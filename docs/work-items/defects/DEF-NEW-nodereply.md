# DEF-NEW-nodereply: a bot run on a node seems never to end by itself, and posts no reply when a person ends it

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-nodereply |
| Kind | Defect |
| Owner | [agent-threads.md](../../proposals/agent-threads.md) Section 4.22 (THR-266, THR-270; tasks TH192 and TH193) |
| Serves | Row 4.24 of the work plan |
| Version | 1.0 |
| Date | 2026-12-28 |
| Origin | Found in the code during the comparison with Factory AI ([record](../../research/workstreams/factory-and-humanlayer.md)). Not seen on a real hub. The human check HT-356 is Open |

## Cause, from the code

Read on `origin/dev` at `3c31545c93`. No test and no real run proved it. The daemon was searched for a signal of a normal end, and not traced in full.

**The run does not end.**

1. `settle` in `crates/hub/src/fleet/bots/runs/node.rs` clears the active run only when `choice::ended_on_node` is true: the launch was refused, failed, stopped, expired or retired, or its binding is `unavailable`.
2. A launch that started has the state `started` and the binding `bound`. When the agent finishes its turn, nothing was found that changes them.
3. `control_closed`, which gives the binding `unavailable`, is set for a node only when the daemon records a stop with the target `end` (`crates/hub/src/fleet/agent_threads/remote/commands/delivery.rs`).

**The reply is not posted.**

4. When a person ends the thread, `Launch::receipt` (`remote/model.rs`) gives the binding `unavailable` and no thread. `settle` posts the reply only when the receipt names a thread. The trigger holds the thread, but `settle` does not read it from there.
5. The tests of the reply (`crates/hub/tests/it/bots/runs/replies.rs`) use runs on the hub. No test finishes a run on a node.

## Effect

- After its first run on a node, the bot stays busy. Each later time of its schedule is skipped with "the last run is still working" (THR-266). Each event waits for 24 hours and is refused (THR-265).
- A mention gets no answer on the issue or the pull request (THR-270).
- What helps today: the person ends the thread of the run.

## To do

- [ ] First a test: a bot run on a node finishes its turn with nothing open, and no person stops it. The active run must be cleared. If this test passes on the code of today, this item is wrong: close it with that test.
- [ ] A run on a node ends when its last turn ended, no request to the person is open, and no child works. The hub gets the result of that turn.
- [ ] Take the thread from the trigger when the receipt no longer names it.
- [ ] Post only when the last turn ended well. A run that failed or was stopped posts nothing, as on the hub.
- [ ] Do the human check HT-356 with a schedule that comes two times.
