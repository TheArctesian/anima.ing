# Record: observability gaps of H10, H79, H80 and H92 (task H180)

| Item | Value |
| --- | --- |
| Document | The review of task H180 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md). It adds no requirement (PLN-010). |
| Version | 1.0 |
| Date | 2026-12-18 |
| Status | Review done. Disposable tests of production code only, no model. The proposed contract of Section 6.2 waits for the open decision `OD-NEW-h180history` and for a security review (follow-up T1). |
| Reviewed at | Branch `hosted/h180-observability-gaps` from `origin/hosted/h178-delivery-revalidation` at `8ea4e6c44` |
| Needs of the row | H57 (built), the H92 fixtures ([follow.rs](../../../crates/hub/tests/it/jobs/follow.rs), [authority.rs](../../../crates/hub/tests/it/jobs/follow/authority.rs)), a security review. The security review is not done. It is now a need of the follow-up tasks T1, T2 and T4 (Section 8). |
| Scope | R-906 and R-907: review and disposable tests. No live operation, no real enrollment, no real Docker, no contract change, no migration. |
| Language | ASD-STE100 Simplified Technical English (STE) |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It used synthetic fixtures and disposable PostgreSQL databases only.
The daemon, its enrollment and its follow lines are synthetic rows and synthetic canary text of
the test Hub. The record copies no log line. The new tests run production Hub code. They are
disposable review tests: keep them while they pass, and change the negative controls of Section 7
when the follow-up tasks change the behaviour that they pin.

## 1. Result in short

- **The split is clean today.** Every log root is closed to each API key, also to a key with a
  grant, and no key permission opens one: `containerLog` (H80), `containerDetail` (H79 details),
  and the four follow roots (H92). The numeric reads are open to each authenticated credential:
  the latest CPU and memory sample of each container (H10, `Container.use`), the machine series
  (`Device.metrics`) and the inventory (H79 summary). The only grant of history is H82. It gives
  job summaries, not numbers and not logs, and it ends at its expiry. A new test proves these
  points on one Hub with the H92 follow and an H82 grant.
- **The granted numeric history does not exist.** No K1 root, no table, no grant and no record of
  a review hold it. The handoff sentence that describes a "separate history experiment" came with
  the task map of `344e2f50a`. This review does not use it as evidence. Section 6.2 proposes its
  contract. The open decision `OD-NEW-h180history` asks who may read it.
- **The follow (H92) withdraws correctly in each tested case.** A replaced container ends the
  follow with `TARGET_LOST`, and the receipt never moves to the new container. A gap of the source
  is explicit (`SOURCE_DROPPED`), and an unexplained jump ends the follow (`SOURCE_RESET`). Only the
  exact session of the owner stops it; the generic `stopJob` cannot reach it. A lost operator
  session ends it at the next worker report, or within the 20-second reader lease when the worker
  is silent. The receipt then gives `EXPIRED`, the same reason as a time expiry.
- **Three narrow gaps.** (F3) An operator session that declares an agent gets no follow, but it
  gets the log snapshot and the details. Only MCP declares an agent, and MCP has no log tool, so
  this is defence in depth. (F10) The latest H10 sample names no enrollment: a new enrollment
  keeps the old sample, and a successor whose clock is behind cannot replace it for up to one
  hour. (F11) The H79 summary holds back uptime and restarts as not measured, but the Docker status
  text in the inventory ("Up 3 hours", "Restarting (1) …") is open to each key.
- **The H92 follow runs only in builds with the feature `test-support`**
  ([routing.rs](../../../crates/hub/src/routing.rs) lines 162 to 169). Each H92 result, also this
  one, is disposable evidence. R-858 keeps production activation separate.

## 2. What was read

- Rulings: R-820 (the daemon reads the use of each container, last sample only), R-843 (the
  container adapter reads one current observation), R-844 (latest observation, 90 seconds), R-858
  (the H92 follow), R-864 (scoped agent application history), R-335 (key permissions), R-383 (the
  command-line token acts as the person), R-906 and R-907.
- Contracts: [hosting-container-follow.md](../../../contracts/hosting-container-follow.md),
  [hosting-application-history.md](../../../contracts/hosting-application-history.md), K8
  [daemon-push.md](../../../contracts/daemon-push.md) (the member `containers`), K1
  [schema.graphql](../../../contracts/schema.graphql) (`Container`, `ContainerUse`,
  `ContainerDetail`, `containerLog`, the follow roots, `Device.metrics`, `audit`).
- The parent rows H10, H57, H79, H80, H82 and H92 of the plan, the H64 handoff design
  ("Operator handoff design (H64)" in the plan) and the "Monitoring" item of "Application and machine
  boundaries".
- Hub code, in the order of CMD-030: the refused roots
  ([refused.rs](../../../crates/hub/src/fleet/access/guard/refused.rs)), the token-kind rule
  ([guard.rs](../../../crates/hub/src/fleet/access/guard.rs)), the key permissions
  ([permission.rs](../../../crates/hub/src/fleet/access/keys/permission.rs)), the container roots
  ([containers/graphql.rs](../../../crates/hub/src/work/containers/graphql.rs),
  [usage.rs](../../../crates/hub/src/work/containers/graphql/usage.rs)), the latest observation
  ([container_usage.rs](../../../crates/hub/src/fleet/metrics/store/container_usage.rs)), the follow
  ([follow.rs](../../../crates/hub/src/work/jobs/follow.rs),
  [active.rs](../../../crates/hub/src/work/jobs/follow/active.rs),
  [ring.rs](../../../crates/hub/src/work/jobs/follow/ring.rs),
  [reader.rs](../../../crates/hub/src/work/jobs/follow/registry/reader.rs),
  [worker.rs](../../../crates/hub/src/work/jobs/follow/registry/worker.rs),
  [graphql/follow.rs](../../../crates/hub/src/work/jobs/graphql/follow.rs),
  [follow_session.rs](../../../crates/hub/src/fleet/access/recheck/follow_session.rs)), the audit
  projection ([events/graphql.rs](../../../crates/hub/src/fleet/events/graphql.rs)) and the H82
  grant read ([summary.rs](../../../crates/hub/src/work/jobs/store/history/summary.rs)).
- CLI and MCP: `containers list --usage`, `containers inspect --summary`
  ([summary.graphql](../../../crates/anima-cli/src/containers/summary.graphql)), `containers logs`,
  `containers follow`, `application history`; the tools `anima_container_list`
  ([containers.rs](../../../crates/anima-cli/src/mcp/tools/devices/containers.rs)),
  `anima_container_inspect`, `anima_device_metrics`, `anima_application_history`, and the list of
  absent tools in [hosting.rs](../../../crates/anima-cli/tests/it/containers/hosting.rs).
- Client: the container details (`restartCount` comes from `containerDetail`) and the log view.

## 3. Terms

| Term | Meaning in this record |
| --- | --- |
| Operator session | A Login or Browser token of the operator, or a linked CommandLine token whose parent is such a token (R-383). |
| Key | An API key. A key of scope READ or WRITE, made for USER or AGENT. |
| Granted agent | An AGENT key of scope WRITE with the permission `APPLICATION_HISTORY` and an exact pair grant (R-864). |
| Declared agent | A request with the header `Anima-Actor: agent`. The caller sets it. Only MCP sends it. |
| Log | Text that a container wrote: the snapshot (H80), the follow lines (H92). Also the command, labels and environment names of the details (H79), because they can hold a secret (K1). |
| Numeric read | Numbers and fixed words only: CPU, memory, times, counts, states. |
| Withdrawal | The Hub drops the data and every later read gives a fixed reason or nothing. |

## 4. Hub roots and their authorization

The table gives the result for each credential. "Refused" is `FORBIDDEN` before the resolver
(the refused roots of [refused.rs](../../../crates/hub/src/fleet/access/guard/refused.rs) lines
141 to 146), and again in the resolver.

| Parent | Data | Root | Operator session | Key, also with a grant | Declared agent on an operator session | MCP | CLI |
| --- | --- | --- | --- | --- | --- | --- | --- |
| H10 | Latest CPU and memory of each container, current for 90 s by Hub receipt time | `containers { use }` ([graphql.rs](../../../crates/hub/src/work/containers/graphql.rs) lines 67 to 98, [usage.rs](../../../crates/hub/src/work/containers/graphql/usage.rs) lines 16 to 48) | Yes | Yes | Yes | `anima_container_list` with `usage: true` | `containers list --usage` |
| H79 | Inventory summary: state, health, ports, creation time, managed identity | `containers` | Yes | Yes | Yes | `anima_container_inspect` | `containers inspect --summary` |
| H79 | Docker status text, for example "Up 3 hours (healthy)" | `containers { status }` | Yes | Yes | Yes | `anima_container_list` | `containers list` |
| H79 | Details: `restartCount`, `startedAt`, command, labels, mounts, processes, environment names | `containerDetail` (lines 209 to 221) | Yes | Refused | Yes (F3) | None | `containers inspect` |
| H80 | Log snapshot, 1 to 1000 lines, 4 MiB | `containerLog` (lines 180 to 204) | Yes | Refused | Yes (F3) | None | `containers logs` |
| H92 | Follow receipt, pages, stop | `startContainerFollow`, `containerFollowStatus`, `pageContainerFollow`, `stopContainerFollow` ([graphql/follow.rs](../../../crates/hub/src/work/jobs/graphql/follow.rs) lines 159 to 178) | Yes. Browser only with same origin; CommandLine only when linked; one exact JSON POST for a page | Refused | Refused | None | `containers follow` (foreground terminal only) |
| H92 | Follow audit entry: device, container, outcome | `audit` ([events/graphql.rs](../../../crates/hub/src/fleet/events/graphql.rs) lines 116 to 130) | Login and Browser: the change. Linked CommandLine: an empty change | An empty change. The entry, its time, operator name, address and opaque follow ID stay | An empty change | `anima_audit_list`: an empty change | `events audit` |
| Machine | CPU, memory, disk, network, GPU series of the device | `Device.metrics` | Yes | Yes | Yes | `anima_device_metrics` | `devices metrics` |
| H82 | Job summaries of one installation: kind, state, fixed reason, times | `applicationHistorySummary` ([summary.rs](../../../crates/hub/src/work/jobs/store/history/summary.rs) lines 43 to 75) | Uses `applicationWork` instead | Only the granted agent, for the exact pair, until the grant expiry; then a uniform null | — | `anima_application_history` | `application history --device` |
| — | Granted numeric history of an installation | None | — | — | — | None | None |

No key permission opens a log root: the gated roots of
[permission.rs](../../../crates/hub/src/fleet/access/keys/permission.rs) lines 40 to 100 name none.
The follow roots also refuse a Builder and a daemon token, and the worker reaches the follow only
through the signed K10 report.

## 5. Findings

Each finding names the CUPID property or the requirement that it serves.

| ID | Finding | Where | Serves | Disposition |
| --- | --- | --- | --- | --- |
| F1 | No granted numeric history exists. R-820 (b) chose the last sample only, and R-844 adds no history. The H92 row says that "resource history has its own contract review"; no such review is on `origin`. The handoff sentence about the history experiment came with `344e2f50a` and has no record, test or branch. | Plan, "Monitoring"; H92 row | Predictable; HOST-018 | Proposal in Section 6.2; `OD-NEW-h180history`; T1 and T2 |
| F2 | Logs and numbers are separate today. Every log root is refused to each key; the numeric reads are open to each credential. No permission opens a log root. | Section 4 | Domain-based; MCP-004, D-23 | Accepted. New test `h180_a_granted_agent_reads_job_history_until_expiry_and_never_a_log` |
| F3 | The follow refuses an operator session that declares an agent ([graphql/follow.rs](../../../crates/hub/src/work/jobs/graphql/follow.rs) line 163). `containerLog` and `containerDetail` check only the token kind ([graphql.rs](../../../crates/hub/src/work/containers/graphql.rs) lines 193 and 215, [guard.rs](../../../crates/hub/src/fleet/access/guard.rs) lines 227 to 266). The H64 design noted the same. The caller sets the declaration, and only MCP sends it; MCP has no log tool. So this is defence in depth, not a breach. | As named | Predictable; MCP-004, LOG-016 | Negative control test; T4 |
| F4 | The audit projection empties the change of a follow entry for each credential that is not Login or Browser. The entry, its time, the operator name, the client address and the opaque follow ID stay. This guard had no test. | [events/graphql.rs](../../../crates/hub/src/fleet/events/graphql.rs) lines 116 to 130 | Composable; LOG-005 | Accepted. New test and mutation M10 |
| F5 | A lost operator session does not end the follow on the page path: the read refuses it, and the ring stays ([reader.rs](../../../crates/hub/src/work/jobs/follow/registry/reader.rs) lines 257 to 263). The next worker report ends the follow with `EXPIRED` ([worker.rs](../../../crates/hub/src/work/jobs/follow/registry/worker.rs) lines 268 to 278). With a silent worker, the reader lease ends it within 20 seconds of the last page ([active.rs](../../../crates/hub/src/work/jobs/follow/active.rs) lines 44 to 50). The contract bound holds. `EXPIRED` does not tell a session loss from a time expiry; nobody can read the receipt after the loss, so only the audit entry shows it. | As named | Predictable; R-858 | Accepted. Two new tests, mutations M7 and M8 |
| F6 | The Hub learns about a replaced container only from the fixed cause `follow_target_lost` of the worker ([worker.rs](../../../crates/hub/src/work/jobs/follow/registry/worker.rs) lines 165 to 175). The owner check of the daemon detects the replacement; the isolated owner check of the contract is the only evidence for that part. The receipt never moves to a different container: the same request with a new container is `CONFLICT` ([reader.rs](../../../crates/hub/src/work/jobs/follow/registry/reader.rs) lines 203 to 206). | As named | Predictable; R-858 | Accepted. New test, mutations M1 and M2 |
| F7 | A gap of the source and a reset are explicit through the real route. The retention gap is proved only by the ring unit test ([ring.rs](../../../crates/hub/src/work/jobs/follow/ring.rs) lines 187 to 220). | As named | Predictable; R-858 | Accepted. New test, mutations M3 and M4 |
| F8 | Only the exact session of the owner stops a follow. A different session of the same operator gets null, and `stopJob` cannot reach it, because a follow is not a row of `jobs.jobs`. A stop drops the ring before the answer, the worker then gets `NOT_HOLDER`, and a second stop gives the same receipt. | [reader.rs](../../../crates/hub/src/work/jobs/follow/registry/reader.rs) lines 155 to 188 | Predictable; R-858 | Accepted. New test. Three checks stop the other session; no single mutation removes the refusal, so no guard is claimed for it |
| F9 | The follow registry exists only in builds with the feature `test-support`. A production build answers `UNAVAILABLE`. | [routing.rs](../../../crates/hub/src/routing.rs) lines 162 to 169 | Predictable; R-858 | Accepted. No human check is possible before activation |
| F10 | The latest H10 sample has no enrollment. A new enrollment keeps the sample of the replaced one, current for the rest of its 90 seconds. A successor whose clock is behind cannot replace it until its own clock passes the old sample time, up to the one hour of the K8 range. The join by the full 64-character ID makes a wrong join unlikely, but a history built on this store cannot withdraw on replacement. | [container_usage.rs](../../../crates/hub/src/fleet/metrics/store/container_usage.rs) lines 17 to 22; K8 member `containers` | Predictable; R-844 | Negative control test; the history contract binds the enrollment (Section 6.2); T3 |
| F11 | H79 holds back uptime and restart counts from the summary as not measured. The Docker status text in the inventory gives each key an uptime estimate and the last exit code ("Exited (137) 2 minutes ago"). Docker makes this text; it is not a log and holds no secret. The measured `startedAt` and `restartCount` stay in the details. | K1 `Container.status`; [containers.rs](../../../crates/anima-cli/src/mcp/tools/devices/containers.rs) lines 74 to 106 | Predictable; H79 | T5 |
| F12 | K1 says "Login or browser token only" for `containerLog` and `containerDetail`. The Hub also admits a linked CommandLine token (R-383), and `anima containers logs` needs it. | K1 descriptions of the two roots; [guard.rs](../../../crates/hub/src/fleet/access/guard.rs) lines 227 to 233 | Predictable; CON-001 | Text fix in T4 |
| F13 | A Hub restart loses each ring, and a receipt then reads `SOURCE_RESET` or `UNAVAILABLE` ([reader.rs](../../../crates/hub/src/work/jobs/follow/registry/reader.rs) lines 272 to 290). This review did not test it: the harness cannot restart the served Hub with the same sessions, and the harness is at the file limit. | As named | Predictable; R-858 | T6 |

## 6. Contract

### 6.1 Accepted today

- K1 `containerLog`, `containerDetail` and the four follow roots: no key, no MCP tool (D-23,
  MCP-004, R-858). The follow also refuses a declared agent, a Builder and an unlinked
  CommandLine token, and it needs one exact JSON POST for a page.
- K1 `Container.use`: the latest sample, current for 90 seconds after the Hub receipt, null when it
  is missing, expired or in the apparent future (R-844). Any credential that reads the inventory
  reads it (R-843).
- K8 member `containers`: numbers and the full container ID only, also of a protected container
  (R-820 (a)). The Hub keeps only the last sample and writes no series and no history.
- H82: the scoped job summary for one exact pair, bound to the binding generation, with a uniform
  null after expiry, removal or reinstall (R-864). R-864 also says that a history-only credential
  needs a separate review.

### 6.2 Proposed: granted numeric history of one installation (not applied, CON-001)

This is the "separate history experiment" of the handoff, written as a contract proposal. It waits
for `OD-NEW-h180history` and for a security review.

1. **Scope.** One managed installation: the application UUID, the device and the binding
   generation of `jobs.application_machines` (the H82 lifetime). The members are the containers that
   the machine owner proves belong to that installation.
2. **Proof.** With each K8 `containers` sample, the daemon also gives, signed by the device key
   (W7), the full IDs of the members of each managed installation as the applications service of
   the machine owner verified them, at most 30 seconds old. A container that no proof names is not
   a member. Machine metrics never stand in for a member.
3. **Points.** One point for each member and minute: the last accepted sample of that minute. At
   most 24 hours, so at most 1,440 points for each member. The Hub keeps the points in memory only:
   no table, no logical backup, no restore.
4. **Totals.** A total of the installation for a minute exists only when each member that the proof
   names for that minute has a point. Otherwise the minute is `PARTIAL`, with the count of members
   and of points.
5. **Gaps.** A minute with no point is an explicit gap with a fixed reason (`NO_SAMPLE`, `NO_PROOF`
   or `PARTIAL`). The Hub never fills a gap.
6. **Withdrawal.** The Hub drops all points of the installation, and the read gives the fixed
   reason, when one of these occurs: the installation stops or is removed; the binding generation
   changes (reinstall); a member is replaced (a new container ID for the same service); the
   enrollment of the device changes (F10); the Hub restarts; or 90 seconds pass with no proof.
7. **Read.** The holder of the grant and the operator read the same projection: times, numbers,
   counts and fixed words only. No name, label, image, command, path, log line or text from the
   device. The authorization follows H82: in one snapshot, the still-valid key, the exact grant,
   the live device and the current binding generation; a uniform null for an unknown, foreign,
   expired or retired scope.

Proposed K1 (with `OD-NEW-h180history` A):

```graphql
extend enum KeyPermission { APPLICATION_RESOURCE_HISTORY }
extend input ApiKeyInput { applicationResourceHistory: [ApplicationHistoryScopeInput!] }

enum ApplicationResourceMinute { TOTAL PARTIAL NO_SAMPLE NO_PROOF }
enum ApplicationResourceWithdrawal { STOPPED REINSTALLED MEMBER_REPLACED ENROLLMENT_CHANGED HUB_RESTARTED PROOF_LOST }

type ApplicationResourcePoint {
  minute: DateTime!
  state: ApplicationResourceMinute!
  members: Int!
  sampled: Int!
  cpuPercent: Float
  memoryBytes: Float
}

type ApplicationResourceHistory {
  withdrawn: ApplicationResourceWithdrawal
  since: DateTime
  points: [ApplicationResourcePoint!]!
  nextCursor: String
}

extend type Query {
  applicationResourceHistory(applicationId: ID!, deviceId: ID!, since: DateTime, first: Int = 60, after: String): ApplicationResourceHistory
}
```

Proposed K2 and K3: no table for the points. The grant table of H82 gets a column `purpose`
(`summary` or `resource`), or a second table with the same columns (migration: next free number at
implementation). K3 gets one edge, as R-843 did: the jobs domain asks the metrics domain for the
points of one installation after the grant check.

Proposed K8 or K10: the signed member proof of point 2. Its exact form needs the review of the
machine owner and of the daemon contract.

CLI and MCP: `anima containers stats APP_ID --device DEVICE_ID --json` and
`anima_container_stats` (the names that the H92 row proposes), for the granted key and the
operator. The MCP tool refuses a key without the grant with the Hub's `FORBIDDEN`.

### 6.3 Proposed: the actor check of the snapshot (F3) and the K1 text (F12)

- `containerLog` and `containerDetail` refuse a declared agent as the follow does, with
  `FORBIDDEN`.
- The K1 description of both roots says "Login, browser or linked command-line token only".

## 7. Workflows

| Workflow | Command or tool | Permission or refusal | Structured reason | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Follow a replaced container | Browser follow, `anima containers follow` | The worker ends the attempt | Receipt `ENDED`, reason `TARGET_LOST`; the old holder gets `NOT_HOLDER` | Start a new follow with a new request ID. The same request with a different container is `CONFLICT`; the same request again gives the ended receipt | `h180_a_replaced_container_ends_the_follow_and_the_receipt_never_moves` |
| Read across a source gap | The same | Permitted | Page gap `SOURCE_DROPPED` with the earliest sequence after it | Read on with the cursor | `h180_a_source_gap_stays_explicit_and_an_unexplained_jump_resets_the_follow` |
| Read after an unexplained jump | The same | The follow ends | Receipt `SOURCE_RESET`, page gap `SOURCE_RESET`, no entries; the worker gets `nextSourceSequence` 0 | Start a new follow | The same test |
| Stop from a different session | `stopContainerFollow` | No effect | `null`, the same answer as an unknown follow | Stop from the session that started it | `h180_only_the_owner_session_cancels_and_a_job_stop_cannot_reach_the_follow` |
| Stop through the job root | `stopJob(id: followId)` | No effect on the follow | Not `true` | Use `stopContainerFollow` | The same test |
| Stop as the owner | `stopContainerFollow`, Stop in the follow view | Permitted | Receipt `ENDED`, reason `STOPPED`; the worker then gets `NOT_HOLDER` | A second stop gives the same receipt | The same test |
| Sign out during a stream | `logout` | The page is refused | The next worker report gets `NOT_HOLDER`; the follow row records `expired`; another session gets null | Sign in, start a new follow | `h180_sign_out_during_a_stream_ends_the_follow_at_the_next_chunk` |
| Session expiry with a silent worker | — | The page is refused | Within the 20-second reader lease the Hub records `expired`; a later report gets `NOT_HOLDER` | Sign in, start a new follow | `h180_a_silent_worker_cannot_keep_the_ring_after_the_session_expires` |
| A key or a granted agent asks for a log | Any log or follow root | Refused | `FORBIDDEN`, no line | None: the operator reads it | `h180_a_granted_agent_reads_job_history_until_expiry_and_never_a_log` |
| A key reads the audit of a follow | `audit`, `anima_audit_list` | Permitted | The follow entry has an empty change | — | The same test |
| A granted agent reads job history | `application history --device`, `anima_application_history` | Permitted for the exact pair | An empty page for a scope with no work | Read again before the grant expiry | The same test |
| The grant expires | The same | No access | A uniform `null`, no error | The operator issues a new key with a new grant | The same test |
| A declared agent on an operator session | `startContainerFollow` | Refused | `FORBIDDEN` | Not as an agent | `h180_a_declared_agent_on_the_operator_session_gets_no_follow_but_reaches_the_snapshot` |
| A declared agent asks for the snapshot | `containerLog` | Not refused (F3) | The device answer; in the fixture `CONFLICT` (no accepted host key) | — | The same test (negative control) |
| A new enrollment and the latest sample | K8 push | The old sample stays | The new sample is ignored while it is not later (F10) | Wait for the clock of the successor | `h180_a_new_enrollment_keeps_the_old_sample_and_an_earlier_clock_cannot_replace_it` (negative control) |

## 8. Proposed follow-up tasks

The coordinator gives the numbers.

| Task | Content | Needs |
| --- | --- | --- |
| T1 | Write the K1, K2, K3 and K8 or K10 text of Section 6.2 for the granted numeric history, with the member proof of the machine owner. Get an independent contract and security review. | `OD-NEW-h180history`, the machine owner, a security review |
| T2 | Build the granted numeric history of T1: the Hub store in memory, the read, the withdrawal, then the `anima` command, the MCP tool and the client (CMD-030). Tests for each withdrawal of Section 6.2 point 6, gaps and partial minutes. | T1 and its ruling, a security review of the final diff |
| T3 | Bind the latest H10 sample to the enrollment: delete it in the transaction that changes the enrollment, and accept the first sample of the new enrollment at any time in the K8 range. This changes R-844 ("only the normal authenticated K8 push can replace it"). Change the negative control test of F10. | A CON-001 ruling on R-844 |
| T4 | Refuse a declared agent on `containerLog` and `containerDetail` (F3), and correct their K1 text (F12). Change the negative control test of F3. | A CON-001 ruling on the K1 text, a security review |
| T5 | H79: decide a numeric summary of uptime and restarts for keys (`startedAt`, `restartCount` with Docker as the source), and whether the status text stays open to keys (F11). | The disclosure rules that H79 asks for, a CON-001 ruling |
| T6 | Test the follow across a Hub restart with the same sessions: the receipt gives `SOURCE_RESET` or `UNAVAILABLE`, the worker gets `NOT_HOLDER`, and the same request never starts collection again (F13). It needs a harness function that restarts the served Hub. | — |

No human check is added. Nothing in this review runs on a real machine, and nothing new is built.

## 9. Questions for the operator

The row is in the open decisions of the plan.

- **`OD-NEW-h180history`.** Who may read the granted numeric history of Section 6.2? A: the
  operator, and an AGENT key of scope WRITE with a new permission `APPLICATION_RESOURCE_HISTORY` and
  an exact pair grant on the H82 issuance path (at most eight pairs, binding generation, expiry).
  B: the operator, and the existing H82 grant `APPLICATION_HISTORY` also opens the numbers. C: the
  operator only. D: each credential that reads the inventory, as for the latest sample of H10.
  Recommendation: A. A keeps one purpose for each grant and the H82 rules. R-864 keeps a history-only
  credential for a separate review, so A gives no READ key.

## 10. Tests and commands

TO BE COMPLETED.

## 11. What this review does not prove

- The daemon side of the follow: the owner check that detects a replaced container, the 2-second
  cadence and the stop of the reader. The worker in these tests is a synthetic signed producer.
- Real Docker, a real engine, a real machine, a real enrollment, the production memory profile.
- A Hub restart (F13, T6).
- The retention gap through the real route (F7; only the ring unit test).
- The client and the CLI against a real Hub for these cases. The existing CLI and MCP tests use a
  fake Hub; this review did not change them.
- The granted numeric history: nothing of it exists. Section 6.2 is a proposal.
- The security review that the row needs. It is a need of T1, T2 and T4.
