# DEF-NEW-codexsubagent: events of a Codex sub agent can change the session, the state or the turn of its lead thread

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-codexsubagent |
| Kind | Defect |
| Owner | [agent-threads.md](../../proposals/agent-threads.md) THR-089 (events of a sub agent do not change the state of its lead); task TH16 holds its gate |
| Serves | Row 4.24 of the work plan (agent threads) |
| Version | 1.0 |
| Date | 2026-11-28 |
| Origin | The planning session that put the agent multiplexer sweep into the plan (branch `plan/sweep-agent-multiplexers`), from a read of the code of `origin/dev` at `9491da4dd`. Not a GitHub issue (PLN-012). |

## What is wrong

THR-089 says: "Events of a sub agent do not change the state of its lead." The Codex decoder does not look at the thread of an event.

## Cause, from the code

Read in the code at `9491da4dd`. Not run against Codex.

- `crates/agent-threads/src/drive/codex_out.rs:62-104` (`notification`): `thread/started` sets the session, `turn/started` sets Working and starts a turn, and `turn/completed` ends the turn. None of the three reads the thread ID of the event (`params["threadId"]` or the thread of `params["turn"]`).
- If the app server sends the events of a sub agent on the same connection as the events of its lead, a sub agent that starts or ends a turn changes the session, the state or the turn of the lead. Not verified: which events of a sub agent the app server sends on the connection of the lead, and with which thread ID.
- Task TH16, the gate of THR-089, is "Not started (held)", so no test covers this.

## To do

- [ ] Record the events of a Codex turn that starts a sub agent, at the tested version of Codex, as a replay fixture.
- [ ] The decoder keeps the thread ID of its lead, and an event of a different thread does not change the session, the state or the turn of the lead. Where the events of a sub agent go is the tree of threads of Section 4.11.1 (stage 7), not this item.
- [ ] A replay test that proves that the end of a sub agent's turn does not end the turn of the lead.

The sweep found the same rule in other tools (the vault note Ideas from Agent Multiplexers, row 2); THR-190 (proposed, not approved) adds the Claude side.
