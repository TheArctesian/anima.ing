# DEF-NEW-phoneorder: the phone list of Code threads does not put the threads that need the person at the top

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-phoneorder |
| Kind | Defect |
| Owner | [agent-threads.md](../../proposals/agent-threads.md) THR-056 (the order of the list, R-293, as changed by R-353 and OD-THR55); [mobile-plan.md](../../plans/mobile-plan.md) MOB-010 and OD-M11 (Code in the phone bar) |
| Serves | Row 4.24 of the work plan (agent threads) |
| Version | 1.0 |
| Date | 2026-11-28 |
| Origin | The planning session that put the agent multiplexer sweep into the plan (branch `plan/sweep-agent-multiplexers`), from a read of the code of `origin/dev` at `9491da4dd`. Not a GitHub issue (PLN-012). |

## What is wrong

R-293 says: "session that need you input go to the top", and the processing sessions go to the bottom. R-353 kept T3 Code's list for Code, with the threads that need the person on top (OD-THR55: "T3's list, needs-you on top"). R-293 names OD-M11 of the mobile plan, so the phone list is in its scope.

## Cause, from the code

Read in the code at `9491da4dd`. Not run on a phone.

- The desktop Code list puts the threads that need the person first: `activeOrder` in `apps/client/src/lib/code/inbox/inbox.ts:68-72` ("the threads that need the person first (OD-THR55), each group newest first").
- The phone list does not: `apps/client/src/lib/code/mobile/ThreadInbox.svelte:25-26` keeps the threads in the order that the hub gives and only filters them by the search text.
- The hub gives the newest activity first: `crates/hub/src/fleet/agent_threads/store.rs:90` (`ORDER BY activity_at DESC, id DESC`).

Thus on the phone a thread that waits for an approval can be below threads that work.

## To do

- [ ] The phone list puts the threads that need the person first, each group newest first, with the same rule as `activeOrder` (OD-THR55). It does not add the groups of THR-056 that R-353 replaced.
- [ ] If the phone summary does not have the state that the rule needs, the hub summary must give it; a change of the hub schema obeys CON-001.
- [ ] A test that proves a waiting thread comes before a working thread on the phone list.

The sweep proposes more for this row (MOB-076 and MOB-078, not approved); this item corrects only the order that R-293 and R-353 already decide.
