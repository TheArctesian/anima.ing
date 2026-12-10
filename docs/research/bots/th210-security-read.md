# Record: The security read of a session on the hub (task TH210, 2026-12-09)

| Field | Value |
|---|---|
| Document | TH210 record: the separate security read of `startAgentSession` on the hub and of the commands of a session in the runner, its findings and their corrections |
| Date | 2026-12-09 |
| Code read | Commit f89cd20e2 of `sessions/th210-hub` |
| Corrections | Branch `sessions/th210-hub`, commit e8118a404 |
| Kind | Record. It adds no requirement (PLN-010). It answers the condition of R-NEW-hubsessions and OD-THR151 that TH210 merges only after a security read ([agent-threads.md](../../proposals/agent-threads.md), Section 6.16.1). Its findings are entries of [security-findings.md](../../security-findings.md). |

How to read this record. A separate reviewer agent read the code. It could not commit, so the session that built TH210 records the read here and builds the corrections. The reviewer wrote proof tests: each failed on the code that it read and passes after the correction.

## 1. The threat model

What a session on the hub is: a start of an agent program by a person or a token of the Write tier, in the runner container of the hub (K12), with the copied sign-in of THR-264, in a worktree of a project. The person then sends prompts, answers the requests of the program and stops the session through the hub.

Hostile input:

- The output of the agent program: its requests (each one asks a person for a decision), its events and the number of its requests. A prompt or a file can turn the program.
- A token of the hub in the hands of an AI agent, also a login that declares the agent (`Anima-Actor: agent`).
- A frame of the runner: its lengths, its IDs and its order. The runner holds no secret of the hub, but it runs a program with full access.
- A restart of the hub while sessions live.

What must never be in a log, an error, an audit entry or an MCP result (LOG-007): the text of a prompt, the text of an answer, a copied sign-in, a git token, a token of the hub.

What must never happen:

- An AI agent answers a request of a program, so that it approves its own action (MCP-005, item 3 of R-NEW-hubsessions).
- A `commandResult` is lost, so that the person sees a prompt as not delivered when it was.
- A command row names a launch that does not exist, or a launch of a different account.
- A session that a new runner took is ended as an orphan of the hub before it.
- A program waits for ever for an answer that no person can give.

## 2. Findings

| # | Severity | Finding | Entry | State |
|---|---|---|---|---|
| 1 | Medium | `answerAgentThreadRequest` takes a login that declares an AI agent | SF-NEW-th210answer | Built: commit e8118a404 |
| 2 | Low | The frame of a command leaves before its receipt commits | SF-NEW-th210receipt | Built: commit e8118a404 |
| 3 | Low | A command on the hub names no launch that the database checks | SF-NEW-th210launch | Built: commit e8118a404 |
| 4 | Low | The hub ends its orphans after the runner can take a new session | SF-NEW-th210orphans | Built: commit e8118a404 |
| 5 | Info | A session that no runner holds cannot be stopped | (none) | Recorded. No action. |
| 6 | Info | The runner drops a request of the program over the cap of 16 with no answer | (none) | Built: commit e8118a404 |

### 2.1 Finding 1: a declared agent answers a request (Medium)

Where: `crates/hub/src/fleet/agent_threads/graphql/remote.rs` (`answer_agent_thread_request`). The root refused an API key, but took a login that declares an AI agent. The root serves a session on a node and a session on the hub.

Effect: an AI agent with the login of the person approves a request of a program, also its own request.

Correction (commit e8118a404): the root refuses with `FORBIDDEN` when the actor of the request is of the kind Agent, before it reads the input. This covers the node path and the hub path. Tests: `th210_a_declared_agent_cannot_answer_a_request_on_the_hub` (`tests/it/bots/runs/sessions/security.rs`) and `th210_a_declared_agent_cannot_answer_a_request_on_a_node` (`tests/it/daemon/remote_threads/thread_tiers.rs`). The declaration is voluntary; the risk that stays is the one that R-771 accepts.

### 2.2 Finding 2: the frame leaves before the receipt commits (Low)

Where: `crates/hub/src/fleet/bots/runs/sessions/command.rs`. The hub queued the frame `command` before the transaction of the receipt committed. A quick `commandResult` found no row and was dropped.

Correction (commit e8118a404): the receipt commits first, then the frame goes. If the queue refuses the frame, a second statement marks the receipt as not delivered. Test: `th210_a_result_soon_after_the_send_is_recorded`.

### 2.3 Finding 3: a command on the hub names no launch (Low)

Where: `crates/hub/migrations/1087_agent_thread_hub_launches.sql`. A command on the hub has no device, so the foreign key through the device did not hold, and a row could name a launch that does not exist.

Correction (commit e8118a404): a foreign key on (account, launch, placement) to `agent_threads.launches`, so a command names a launch of its own account with the same placement. The note of 1087 in K2 (`contracts/database.md`) says so. Test: `th210_a_hub_command_must_name_a_launch`.

### 2.4 Finding 4: the orphans end after the runner can take a session (Low)

Where: `crates/hub/src/fleet/bots/runs.rs`. `Starter::new` served the place of the hub, and the end of the orphans ran after it. A session that started in that gap could be ended as an orphan.

Correction (commit e8118a404): `Starter::take_sessions` ends the orphans first and then serves the place of the hub. Test: `th210_the_hub_ends_its_orphans_before_it_takes_a_session`.

### 2.5 Finding 5: a session that no runner holds cannot be stopped (Info)

A session whose run is not bound to a live runner refuses `stop`. The end of the orphans at the next start of the hub ends it. No action.

### 2.6 Finding 6: a request over the cap waits for ever (Info)

Where: `crates/anima-runner/src/supervisor/life/control.rs`. The offer holds at most 16 open requests (`OPEN_MOST`). The runner dropped a request over the cap with no answer, so the program waited for ever.

Correction (commit e8118a404): the runner answers such a request at once with a denial ("Too many open requests") in the form of its program. The offer still holds 16. Test: `th210_a_request_over_the_cap_of_the_offer_is_declined`.

## 3. Risks that stay

- A login that does not declare an AI agent is taken as a person (R-771, decision 4).
- A session on the hub is a second exception to THR-010 (OD-THR151, R-770).
