# DEF-NEW-nodereply: a bot run on a node does not start, never ends by itself, and posts no reply when a person ends it

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-nodereply |
| Kind | Defect |
| Owner | [agent-threads.md](../../proposals/agent-threads.md) Section 4.22 (THR-264, THR-265, THR-266, THR-270; tasks TH192 and TH193) |
| Serves | Row 4.24 of the work plan |
| Version | 2.0 |
| Date | 2026-12-28 |
| Origin | Found in the code of `origin/dev` at `3c31545c93`, then proved by tests with a throwaway PostgreSQL on `5cb12b050c`. Not seen on a real hub. The human check HT-356 is Open |

## Cause, proved by the tests

**The run does not start.** The tests found this first. `launch` in `crates/hub/src/fleet/bots/runs/node.rs` wrote
the audit entry `bot.run`, which holds the lock of the audit chain until its transaction ends. Then it called the
remote start, which writes its own audit entries in a second transaction. The first transaction waited for the second,
and the second waited for the lock of the first. PostgreSQL does not see this as a deadlock, and no time limit ends it.
From then on each change that writes an audit entry waits also, until the hub restarts.

**The run does not end.** `settle` cleared the active run only when the launch ended. When the agent finishes its turn,
the launch stays `started` and `bound`.

**The reply is not posted.** When a person ends the thread, the receipt of the launch names no thread. `settle` posted
only when the receipt named one.

## Effect

- The first run of a bot on a node stopped the audited changes of the hub.
- With the start corrected, the bot stays busy after its first run: each later time is skipped (THR-266), and each
  event waits for 24 hours and is refused (THR-265).
- A mention gets no answer on the issue or the pull request (THR-270).

## Correction

- [x] The entry `bot.run` is written after the remote start, in the same transaction as the active run.
- [x] A run on a node ends when its last turn ended, the thread is idle (so no request to the person is open) and no
      child works, or when its program ended. The daemon already uploads each fact: the state in the summary and
      `turn_ended` in the entries. K1, K8 and K10 do not change.
- [x] The hub knows a child from the answer of the runner to `anima_thread_start` in the entries of the parent. A child
      is finished when it stopped, or when it is idle and its parent worked after it, because the report of a child is a
      later turn of its parent (THR-068). The same rule holds for a child of a child.
- [x] The thread comes from the launch, not from the trigger: when the trigger gets its thread, it loses the identifier
      of the launch, so the trigger cannot be found from the launch. A launch whose sharing the person withdrew, or
      whose device was removed, gives no thread and no reply.
- [x] Only a last turn that completed posts a reply, once.
- [ ] The human check HT-356, step 12: a schedule that comes two times on a real node.

## What stays

- A child that the hub does not hold keeps the run active until the person ends it. This is so for a start that waits
  for the person at a soft limit (THR-114): the answer names no child. The field `parent` in the K8 summary (Section
  6.15.1 of the owner, "What the contract does not change") removes this case.
- A launch whose first prompt was refused or expired leaves an idle thread with no turn. Its run stays active until the
  person ends the thread.
