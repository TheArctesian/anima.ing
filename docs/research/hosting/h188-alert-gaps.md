# Record: the gaps of the exact-device threshold alerts (task H188)

| Item | Value |
| --- | --- |
| Document | The review of task H188 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md). It adds no requirement (PLN-010). |
| Version | 1.2 (after the independent review, with OD-HOST-121) |
| Date | 2026-12-18 |
| Status | Review done. Disposable tests only. One question is the row OD-HOST-120 in the open decisions of the plan. A second question is the row OD-HOST-121; it holds follow-up task T6 (Section 9). The source, clock, delivery and permission reviews of Section 7 are not done: each is a proposed follow-up task (Section 9). |
| Reviewed at | Branch `hosted/h188-alert-gaps` from `origin/hosted/h178-delivery-revalidation` at `8ea4e6c44`, then merged with it at `170e964d7` (H193 to H196; no threshold file changed) |
| Needs of the row | R-868 (accepted) and the H125 disposable tests (on the branch, all pass) |
| Scope | R-868, R-906 and R-907: review and disposable tests. No external delivery, no host process access, no live CLI or MCP call, no contract change, no migration, no product code change. |
| Language | ASD-STE100 Simplified Technical English (STE) |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. The new tests run the real H125 code of the disposable Hub (the K8
push, the Metrics seal, the Checks decision, the fixture outbox and the Browser approval) with
synthetic devices, synthetic fixture channels and disposable PostgreSQL databases. They are not a
model, and they stay after this review. No test sends a notification: no sender reads the fixture
outbox, and each new test checks that the ordinary outbox and delivery log stay empty.

## 1. Result in short

- **Stale measurements are safe.** A decision uses only the newest three-minute window by the
  Hub clock. A summary counts only when the Hub receives it before the end of its minute plus
  20 seconds. With no new summary the window is incomplete, and an incomplete window keeps the
  incident and opens nothing. A late round does not use an older complete window. Summaries that
  a daemon buffered during a silence do not recover an incident. Two new tests prove this. The
  mutant M1 of the window guard fails both, and the mutant M2 of the receipt limit fails the test of
  buffered summaries (Section 10).
- **The mute expiry is correct for an active incident.** An incident that opens in a mute gets no
  notice of its opening. After the expiry it gets one current notice, on the first complete window
  above the threshold whose last minute begins at or after the expiry. A gap or a mixed window
  after the expiry holds the notice. A Browser-approved mute behaves the same as the mute that the
  H125 tests write with SQL.
- **Recovery is correct after a gap, after a mute and for duplicates.** A recovery needs three
  fresh complete minutes below the threshold; a partial minute after a gap holds the incident. A
  recovery inside the mute sends nothing, then or later. An incident that no notice announced gets
  no recovery notice. Concurrent and repeated rounds of one window close one incident once.
- **No round runs outside the tests, as approved** (F1). The round is compiled only into the Hub
  test build, and only tests call it. Thus the disposable test-support Hub never decides a window
  either, and its read shows each rule as `UNKNOWN` with no incident. Step 1 of HT-410 cannot show a
  complete summary or an incident on such a Hub. OD-HOST-121 asks the operator; it holds
  follow-up task T6.
- **Gaps found** (Section 5):
  - The mute ends by the Hub wall clock (F6). When the device and the Hub share one clock and the
    clock steps forward past the expiry, the current notice comes early. A step back stops all
    evidence until the clock passes the stepped time again. One test reproduces both.
  - The first round after a mute expiry writes an opened intent for an episode whose final minute
    begins before the expiry (F5). R-868 and the contract say this now. The current notice of an
    incident that opened in the mute uses a stricter freshness rule. This is the open question
    OD-HOST-120.
  - The H125 mute test asserts no recovery notice inside the mute, but it passes for a different
    reason: its destinations never saw the opened notice (F7). The guard of the mute on a recovery
    notice had no test that fails without it. A new test closes this.
  - No test approves a clear-mute (F13). No code rechecks an intent before dispatch, and no code
    discards an unsent intent of a closed incident (F9). No delivery exists yet, so neither is a
    fault now. Both are delivery-review items.
- **Reviews still required** before production use (Section 7): the source review (attestation, a
  silent or a constant source, a source on the Hub host), the clock review (forward and backward
  steps, whether the mute needs a monotonic bound, and the round driver of a real Hub), the delivery
  review (recheck, discard or order, retry, duplicates, flapping, the notices around a mute and a
  retirement) and the permission review (one operator, no acknowledge, whether 24 hours is the right
  mute limit, maintenance windows, hosted Hubs).

## 2. Terms

| Term | Meaning in this record |
| --- | --- |
| Summary | One K8 10-second mean of `cpu_percent` or `memory_percent` with no label, at an exact 10-second endpoint. |
| Window | Three whole UTC minutes. It is complete when each minute has six summaries. |
| Round | One call of `evaluate_threshold_fixture`: seal the newest window, decide, recheck, commit. |
| Incident | One row of `checks.threshold_incidents`. It closes by `recovery` or `retired`. |
| Intent | One row of `notifications.threshold_fixture_intents`: one notice (`opened`, `current` or `recovery`) for one destination. No sender reads it. |
| Observed | `fixture_observed_at` is set. A synthetic destination says that it saw the intent. Only test SQL sets it. |
| Pending | `checks.threshold_rules.current_notice_pending`: a current notice is due after the mute. |

## 3. What was read

- Rulings: R-868 (the disposable implementation; production source attestation, more source
  modes, fresh-factor policy, a real Hub and external delivery need separate review and approval),
  R-906 and R-907. The plan: the H125 row, the handoff line "H125 tests require three complete
  minutes for an alert or recovery. Unknown data cannot close an incident. After mute expiry send
  one current notice only after fresh confirmation" (a paraphrase of R-868 that leaves out "the
  exact active incident"; this record uses the text of R-868), and increment 3B.
- Contracts: [device-threshold-alerts.md](../../../contracts/device-threshold-alerts.md), the
  K1 threshold types in [schema.graphql](../../../contracts/schema.graphql) and the K2 rows 0044,
  0134, 0325, 0326, 0726, 0727 and 0856 of [database.md](../../../contracts/database.md).
- Hub, the evidence: the K8 admission and the seal
  ([threshold.rs](../../../crates/hub/src/fleet/metrics/store/points/threshold.rs),
  [final_fence.rs](../../../crates/hub/src/fleet/metrics/store/points/threshold/final_fence.rs),
  [push/threshold.rs](../../../crates/hub/src/fleet/metrics/ingest/push/threshold.rs)) and the
  idle expiry ([stale.rs](../../../crates/hub/src/fleet/metrics/ingest/stale.rs)).
- Hub, the decision: [decision.rs](../../../crates/hub/src/fleet/checks/scheduler/thresholds/decision.rs),
  [store.rs](../../../crates/hub/src/fleet/checks/scheduler/thresholds/store.rs),
  [thresholds.rs](../../../crates/hub/src/fleet/checks/scheduler/thresholds.rs) and the test-build
  wiring [evaluating.rs](../../../crates/hub/src/schema/threshold_fixture/evaluating.rs).
- Hub, the mute and the authority: [approved.rs](../../../crates/hub/src/fleet/checks/scheduler/thresholds/approved.rs),
  [requests.rs](../../../crates/hub/src/fleet/checks/scheduler/thresholds/requests.rs),
  [proposal.rs](../../../crates/hub/src/fleet/checks/scheduler/thresholds/proposal.rs),
  [prepare.rs](../../../crates/hub/src/schema/threshold_fixture/prepare.rs),
  [authority.rs](../../../crates/hub/src/schema/threshold_fixture/authority.rs),
  [review_authority.rs](../../../crates/hub/src/schema/threshold_fixture/approval/review_authority.rs)
  and [apply.rs](../../../crates/hub/src/schema/threshold_fixture/approval/apply.rs).
- Hub, the notice: [threshold_fixture.rs](../../../crates/hub/src/fleet/notifications/store/threshold_fixture.rs)
  and migration `0856_notifications_threshold_intent_fixture.sql`.
- Hub, the read: [projection.rs](../../../crates/hub/src/fleet/checks/scheduler/thresholds/projection.rs)
  and [read.rs](../../../crates/hub/src/schema/threshold_fixture/read.rs).
- CLI: [threshold.rs](../../../crates/anima-cli/src/devices/threshold.rs) and
  [transport.rs](../../../crates/anima-cli/src/devices/threshold/transport.rs). MCP:
  [thresholds.rs](../../../crates/anima-cli/src/mcp/tools/devices/thresholds.rs). Client:
  [thresholds](../../../apps/client/src/lib/hosting/thresholds) (`MachineThresholds.svelte`,
  `ReviewThreshold.svelte`, `words.ts`).
- The H125 tests: `crates/hub/tests/it/daemon/push/threshold*` (24 tests), the unit tests in
  `decision/tests.rs`, and the CLI and MCP tests in `crates/anima-cli/tests/it/hosting/threshold*`.

## 4. Reproductions

Each reproduction runs the real code. The test clock is the injected `SetClock` of the daemon
harness; no test waits for wall time. A round runs at a chosen time after the end of a minute.
"Minute n" is the n-th whole UTC minute after the start of the test.

### 4.1 Stale measurements

| Case | Steps | Result | Test |
| --- | --- | --- | --- |
| A late round | Minutes 1 to 3 at 80 % (threshold 75 %). No round runs in the 60 seconds after the end of minute 3. The round runs 85 seconds after it. | The round decides the newest window, minutes 2 to 4. Minute 4 has no summary: `unknown`, no incident, no notice. Fresh minutes 5 to 7 then open the incident. | `h188_threshold_late_round_never_opens_an_incident_from_an_older_complete_window` |
| A silence, then buffered summaries | The incident is open and announced. The device is silent and no round runs. 25 seconds after minute 9, the daemon sends its buffered summaries of minutes 7 to 9 at 40 %. | K8 accepts them for the graph (36 samples). The threshold admission refuses each one: its minute ended more than 20 seconds before receipt. The round decides `unknown` and keeps the incident. The same values, received in time in minutes 10 to 12, recover it. | `h188_threshold_buffered_summaries_after_a_silence_never_recover_an_incident` |
| A silent source with rounds | Minutes 4 and 5 have no summary. A round runs after each minute. | Each round decides `unknown`. The incident stays. | `h188_threshold_recovery_after_a_gap_needs_three_fresh_complete_minutes` |

### 4.2 Mute expiry

| Case | Steps | Result | Test |
| --- | --- | --- | --- |
| An incident that opens in the mute | A mute until the end of minute 5. Minutes 1 to 5 at 80 %, a round after each of minutes 3 to 5. No summary in minute 6. Minute 7 at 40 %, minutes 8 to 11 at 80 %. | Minute 3: the incident opens with no notice. Minute 5: the round is after the expiry, but the last minute of its window began before it: no notice. Minute 6: `unknown`, no notice. Minute 9: `mixed`, no notice. Minute 10: one current notice for each pinned destination, with the epoch of the mute. Minute 11: no second notice. No opened notice is ever released. | `h188_threshold_current_notice_after_a_mute_waits_for_fresh_complete_evidence` |
| An incident that opens after the expiry | A mute until the end of minute 2. Minutes 1 to 4 at 80 %. | Minute 3: the incident opens with its notice, and the pending current notice is consumed. Minute 4: no current notice. | `h188_threshold_incident_opened_after_a_mute_expired_gets_no_current_notice` |
| A window that ends at the expiry | A mute until the end of minute 3. Minutes 1 to 3 at 80 %. The round runs 20 seconds after minute 3. | Each minute of the window is inside the mute, but the round is after the expiry. The incident opens with an opened intent for each pinned destination, and no current notice is due. This is F5 and option A of OD-HOST-120. | The H125 unit test `threshold_decision_after_replaced_mute_uses_only_fresh_current_episode` (`decision/tests.rs:104-108`) |
| A mute that the Browser approved | The incident opens with its notice. The agent key prepares a mute until 400 seconds after the start; a separately signed-in Browser reviews and approves it. Minutes 4 to 8 at 80 %. | Minute 6: no notice (the window ends before the expiry). Minute 8: one current notice for each pinned destination, with the epoch that the approval wrote. | `h188_threshold_browser_approved_mute_gives_a_known_incident_one_fresh_current_notice` |
| A forward step of a shared clock | A mute until the end of minute 30. The incident opens in the mute. 30 seconds into minute 4, the clock of the Hub and of the device steps forward 30 minutes. The device sends minutes 35 to 37. Then the clock steps back 30 minutes and the device sends minutes 8 to 10. | After the step forward, the mute ends at once by the Hub clock, about 26 minutes 30 seconds before its true expiry. The round after the stepped minute 37 runs at the true time of 7 minutes 20 seconds after the start, and writes one current notice about 22 minutes 40 seconds before the true expiry (F6). After the step back: the Hub admits no summary and the round decides nothing; the last decision stays the stepped one. | `h188_threshold_forward_clock_step_ends_a_mute_early_and_a_step_back_blanks_evidence` |

### 4.3 Recovery

| Case | Steps | Result | Test |
| --- | --- | --- | --- |
| After a gap | The incident is open and announced. Minutes 4 and 5 have no summary, minute 6 has only its last three summaries, minutes 7 to 9 are at 40 %. | The rounds after minutes 4 to 8 decide `unknown`: the window after minute 8 holds the partial minute 6. The round after minute 9 recovers. One recovery notice, to the destination that saw the opened notice. | `h188_threshold_recovery_after_a_gap_needs_three_fresh_complete_minutes` |
| Inside a mute | The incident is announced. A mute until the end of minute 8. Minutes 4 to 9 at 40 %. Then a second incident after the expiry, announced, and its recovery. | The first incident recovers inside the mute with no notice. The round after the expiry releases nothing. The second recovery reaches the same destination: the control. | `h188_threshold_recovery_inside_a_mute_releases_nothing_after_the_expiry` |
| After a mute, unannounced | A mute until the end of minute 4. The incident opens in the mute. Minutes 4 to 6 at 40 %; the round runs after the expiry. | The decision asks for a recovery notice, but the fixture outbox admits a recovery only for a destination that saw an earlier notice of the incident. No intent of any kind. | The H125 test `k8_threshold_decision_serializes_duplicate_rounds_and_sends_nothing` (a destination that saw no notice gets no recovery) and `h188_threshold_current_notice_after_a_mute_waits_for_fresh_complete_evidence` (no opened intent in the mute) |
| Duplicate rounds | Two concurrent rounds of the window that recovers, then a third round of it, then a later window below, then a new episode. | One of the two concurrent rounds decides; the other and the third decide nothing. One recovery notice. The later window has no incident to recover. The new episode is a new incident. | `h188_threshold_duplicate_recovery_rounds_close_one_incident_once` |

## 5. Findings

| ID | Finding | Where | Serves |
| --- | --- | --- | --- |
| F1 | The round is test-only, as approved. `evaluate_threshold_fixture` is compiled only under `cfg(any(test, feature = "test-support"))`, and only `crates/hub/tests` calls it. The contract says that the first slice is off outside the Hub test build, R-868 withholds a real Hub, and the plan keeps H125 deferred beyond approved tests. The effect: the disposable test-support Hub never runs a round either. The read shows only decided state, so on such a Hub each rule reads `UNKNOWN` with no incident. Step 1 of HT-410 ("compare the complete and incomplete summaries, incident and mute") thus cannot show a complete summary or an incident (T6, OD-HOST-121). An observation for a later round driver: a round decides the window that ended at E only when it runs from E + 20 seconds to before E + 80 seconds. A round outside that interval never decides that window (Section 4.1). | `schema/threshold_fixture.rs:5-6`, `:30-31`; `evaluating.rs:19`; `projection.rs:38-48`; `read.rs:67-74` | R-868 (the approved state); HT-410; PLN-009 |
| F2 | The stale guards hold. The window is the newest one by the Hub clock, and the final fence checks it again before the commit. A summary counts only when it arrives before the end of its minute plus 20 seconds, after the last seal, and at or before the Hub time. Slots older than six minutes are removed, also with no traffic. | `threshold.rs:117-118`, `threshold.rs:237-240`, `threshold.rs:142-187`, `final_fence.rs:31-35` | Contract ("Three complete current minutes"); Predictable |
| F3 | An incident survives a silent source with no time limit. `unknown` keeps it; the read shows `STALE` two minutes after the last decided window. No notice tells a destination that the evidence stopped. Increment 3B asks for loss of data coverage reported separately. | `decision.rs:103-110`, `projection.rs:28-32`, `read.rs:68-74` | 3B; delivery and source reviews |
| F4 | The two completeness guards encode one rule. Three complete minute sums need six summaries in each minute, so the slot count check of the decision never decides alone. Its mutant (M7a) passes each integration test and each `--lib` unit test of the decision (3 of 3 passed); each unit test uses 18 slots. The minute check of the seal fails one H125 test of the stored sums (M7b). Only both together let a partial minute recover an incident (M7ab, the new gap test). | `decision.rs:57-59`, `threshold.rs:297`, `decision/tests.rs:23` | Predictable (one rule, one place) |
| F5 | An episode whose final minute begins before the mute expiry gets an opened intent when its round runs after the expiry (Section 4.2). The current notice of an incident that opened in the mute waits for a window whose final minute begins at or after the expiry. R-868 applies its fresh-confirmation rule to "the exact active incident after its mute expires", and the contract suppresses delivery "until its absolute expiry". Today's code thus agrees with both, and the H125 unit test pins it. | `decision.rs:102-104` against `decision.rs:123`; `decision/tests.rs:104-108` | OD-HOST-120; R-868; contract paragraph "Checks and notification intent" |
| F6 | The mute ends by the Hub wall clock. A forward step of a clock that the device shares ends the mute early, and the stepped summaries are fresh evidence. A step back stops admissions, seals and decisions until the clock passes the stepped time. The contract gives the Browser intent a suspend-aware monotonic deadline but gives the mute only an absolute expiry. | `decision.rs:95`, `decision.rs:102`, `decision.rs:123`, `threshold.rs:109`, `threshold.rs:254`, `approved.rs:125`, `read.rs:113` | Contract ("A production rollout requires a reviewed durable clock"); clock review |
| F7 | The H125 test `k8_threshold_new_episode_opened_during_mute_has_one_fresh_current_notice` asserts no recovery notice inside the mute, but no destination observed the opened notice, so the outbox refuses the recovery anyway. The mutant that sends the recovery notice inside the mute (M8) passes each H125 integration test. The new test `h188_threshold_recovery_inside_a_mute_releases_nothing_after_the_expiry` fails on it. | `mute_episode.rs:40`, `decision.rs:106-109`, `threshold_fixture.rs:66-72` | Test value (negative control for a different reason) |
| F8 | An announced incident that recovers inside the mute closes with no notice, and nothing comes after the expiry. The destination saw the opening only. This obeys "No historical notice is released". | `decision.rs:106-109`, `store.rs:114-117` | Delivery review |
| F9 | Nothing rechecks an intent before dispatch, and nothing discards one. Only test SQL writes `fixture_observed_at`; no code writes `discarded_at`. A recovery goes only to a destination that observed an earlier notice of the incident. An opened notice that is still unsent when the incident recovers therefore gets no recovery, and its later delivery would announce a closed incident. | Migration 0856 lines 21-26; `threshold_fixture.rs:66-72`; contract ("Recheck eligibility before dispatch") | Delivery review |
| F10 | Duplicates are refused in layers: the unique intent key, `ON CONFLICT DO NOTHING`, the Metrics source lock, the rule row lock, the window watermark, the read of the open incident after the lock and the close guard. The watermark and the open-incident read each have a failing mutant (M10, M11). The fixture outbox has no retry; the ordinary retry never reads it. | Migration 0856 lines 27-29; `threshold_fixture.rs:80`; `threshold.rs:49-60`; `store.rs:77`; `decision.rs:94`; `store.rs:92`; `store.rs:162` | Contract ("The unique event binds …"); Predictable |
| F11 | There is no damping. The same threshold opens (at or above) and recovers (strictly below). A value near the threshold can open and close an incident every six minutes, each with an opened and a recovery notice. | `decision.rs:63-69` | Delivery review |
| F12 | A retirement (a source switch or a new threshold) closes an announced incident with no notice. The contract says "never as a recovery". | `thresholds.rs:108-111`, `approved.rs:75-82` | Delivery review |
| F13 | No Hub test approves a clear-mute, and no test makes a decision after one. The approval of a mute had only a refusal test before H188. The decision tests write the mute with SQL that copies `set_mute`. The new Browser test kills the mutant that stops `set_mute` from setting the pending notice (M12). | `approved.rs:152-167`; `decisions.rs:217-229`; `timing.rs:97-141` | Test value; permission review |
| F14 | One operator account per Hub. Only an API key with `DEVICE_THRESHOLD_REQUEST` and an exact-device grant, or a linked CLI, can prepare a mute. Only a separately signed-in same-origin Browser session of the same operator, which is not the originating credential, can approve it. A hosted Hub refuses. There is no acknowledge operation. The 24-hour mute limit is in the code, not in the contract. | `0002_access_operators.sql:17`; `prepare.rs:101-110`; `review_authority.rs:35-61`; `proposal.rs:33-48`; `requests.rs:111-115`; `approved.rs:125`; `prepare.rs:154` | Permission review; CON-001 |
| F15 | A failure to record threshold evidence is logged, rolled back, and the K8 push still succeeds. The fault becomes a gap (`unknown`), never a false value. | `push/threshold.rs:41-48` | Predictable (no swallowed error: logged at the boundary); source review |
| F16 | The CLI table heads the mute column `DELIVERY` with `Muted` or `Unmuted`. The disposable Hub delivers nothing, so `Unmuted` can suggest a delivery. The client says "Delivery mute" with "Off". | `crates/anima-cli/src/devices/threshold.rs:80`, `:106` | Domain-based (the word tells the truth) |

## 6. Workflows

No live CLI or MCP call ran. The commands and tools are from the code and its tests.

| Workflow | Command or tool | Permission or refusal | Structured reason | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Read the evidence, the incident and the mute | `anima device threshold list <device>`; MCP `anima_device_threshold_list {deviceId}`; GraphQL `deviceThresholdAlerts`; the Hosting page of one machine | An API key with `DEVICE_THRESHOLD_REQUEST` and a current grant for the device and the current fixture profile, or the operator's same-origin Browser or linked CLI session | `FORBIDDEN` "This key has no device threshold grant."; `FORBIDDEN` "Open device thresholds in this Hub's browser page."; `NOT_FOUND` "That threshold scope is unavailable." (no grant, an expired grant, a new profile, or a build without the test support: each threshold field is unavailable in a shipping build) | Safe to repeat. The read never decides. `STALE` means that the last decided window ended two minutes or more ago. | `authority_read.rs` (3 tests), `linked.rs`, `bounds.rs`; CLI `h125_threshold_list_keeps_missing_and_zero_observations` |
| Prepare a mute | `anima device threshold prepare <device> --request-id <uuid> mute <rule> --expected-revision <revision> --until <RFC 3339>`; MCP `anima_device_threshold_prepare` (a change tool that needs the permission `DEVICE_THRESHOLD_REQUEST`) | An API key with the grant, or a linked CLI. A Browser cannot prepare. | `FORBIDDEN` "Prepare this request from an opted-in agent or linked CLI."; `VALIDATION` "Choose a mute expiry within 24 hours."; `CONFLICT` "That threshold preparation changed or expired."; `CONFLICT` "There are too many pending threshold preparations." | Send the same request ID with the same values after a lost reply: the same request or receipt comes back. Different values under the same ID get `CONFLICT`. | `approval.rs`, `timing.rs`; CLI `h125_threshold_prepare_sends_one_exact_inert_proposal_and_checks_receipt_id` |
| Approve a mute or a clear-mute | Browser only: the review page, GraphQL `deviceThresholdReview`, then `approveDeviceThresholdChange(requestId, expectedRevision, approvalIntent)`. No CLI command or MCP tool (contract). | A separately signed-in same-origin Browser session of the same operator, not the originating credential, on a self-hosted Hub | `FORBIDDEN` "Review this request in a separately signed-in Hub browser." (not a Browser session, or not same-origin); `NOT_FOUND` "That threshold scope is unavailable." (the originating credential, a different operator, a hosted Hub); `CONFLICT` "That threshold request or its review changed or expired."; `UNAUTHENTICATED` "Sign in to this Hub." | The same session and intent read the same receipt again; the change never applies twice. A different session's intent gets `CONFLICT`. | `approval.rs`, `races.rs`, `timing.rs`; the new `mute_effect.rs` (mute only; F13 for clear-mute) |
| Read the request or receipt | `anima device threshold status <request>`; MCP `anima_device_threshold_status`; GraphQL `deviceThresholdChange` | The same originating credential | `NOT_FOUND` as above; `INELIGIBLE` state for a request of an earlier Hub start | Safe to repeat | `approval.rs`, `timing.rs` |
| Decide a window | No command, no tool, no screen (F1) | Test build only, and only tests call it, as approved (R-868) | — | A round of a decided window decides nothing. A round outside the interval of a window never decides it. | The H125 and H188 decision tests |
| Acknowledge an incident | Does not exist (F14) | — | — | — | — |

## 7. Reviews that are still required

Each review is a proposed follow-up task (Section 9). R-868 already says that production source
attestation, more source modes, fresh-factor policy, a real Hub and external delivery need
separate review and approval.

### 7.1 Source

1. Production attestation of the source profile. Today one seeded fixture profile binds the device,
   the source and the daemon enrollment revisions (K2 0727). A new source never takes earlier
   samples (H125 test `k8_threshold_never_revives_an_exact_scope_after_source_switch_or_reenrollment`).
2. What the value proves. The Hub checks the signer, the enrollment and the timing. It cannot check
   that the value is true: a daemon that repeats one value gives complete current evidence. The
   evidence is coverage of summaries, not continuous sampling (contract).
3. A silent source (F3). Decide what the operator sees when the source stops for a long time, and
   whether a separate notice of lost coverage exists (3B).
4. Buffered and late summaries. They stay in the graph and never count as threshold evidence
   (Section 4.1). Accept that a recovery after an outage waits for three fresh minutes.
5. A source on the Hub host shares the Hub clock (F6).
6. A database fault during admission becomes a gap (F15). Decide whether a counter is necessary.

### 7.2 Clock

1. The clock of each rule. The Hub wall clock selects the window, applies the 20-second grace, the
   2-minute age, the receipt limit, the mute expiry and the `STALE` state. Only the Browser intent
   uses the suspend-aware monotonic clock.
2. The round driver of a real Hub (F1): what runs a round, its cadence and its behaviour under load.
   This is a real-Hub item: it needs the separate real-Hub approval that R-868 withholds. When no
   round runs in the interval of a window, that window is never decided, so an alert or a recovery
   comes at least one minute later.
3. A forward step (F6). Decide whether the mute needs a monotonic bound, for example the remaining
   duration measured from its approval on the same Hub boot, beside the absolute expiry.
4. A backward step (F6). The clock floor and the decision watermark stop all evidence for as long
   as the step. The incident and the mute stay. Decide whether this is acceptable and what the
   operator sees.
5. The clock of the device. The Hub admits a summary only from its endpoint to 20 seconds after
   the end of its minute (`threshold.rs:116-118`). A device clock ahead of the Hub, or more than
   about 20 seconds behind it, gives incomplete minutes and `unknown` evidence: never a false
   alert, but no alert (H125 test `k8_threshold_seals_only_exact_ten_second_endpoints`).
6. The durable production clock and deployment trust policy that the contract asks for.

### 7.3 Delivery

1. External delivery needs separate approval (R-868). No sender reads the fixture outbox.
2. A recheck before dispatch (F9): the rule, revision, evaluation epoch, the incident still open
   for `opened` and `current`, the mute, and the pinned grant generation.
3. A discard or an order (F9). Decide what happens to an unsent `opened` or `current` intent when its
   incident closes or retires: the decision transaction discards it (`discarded_at`), or the sender
   delivers it and then the recovery, in order.
4. Observed (F9). Today a recovery goes only to a destination that observed an earlier notice of
   the incident. Decide what "observed" means for a real sender: a confirmed delivery, or a dispatch.
   With the answer to item 3, this decides the recovery of a destination whose opened notice is
   still in retry.
5. Retry (F10). Decide the attempts, the stop and the idempotency key at the destination (for
   example the intent ID). The accepted unique intent key already prevents a second intent.
6. Flapping (F11): hysteresis, a minimum time between notices, or neither.
7. The notices around a mute: F5 (OD-HOST-120) and F8 (a recovery inside the mute). Around a
   retirement: F12.
8. The text of a notice. Recommendation: no raw operator data, and the same fixed words as the read.

### 7.4 Permission

1. Who may mute (F14): an agent or a linked CLI prepares, the separate Browser approves. Keep the
   two parties. An agent can ask for a mute of up to 24 hours; the Browser approval is the control.
2. The mute limit. The code refuses a mute expiry more than 24 hours ahead (`approved.rs:125`,
   `requests.rs:112`, `prepare.rs:154`), but the contract states no limit. Is 24 hours the right
   limit, and does the contract then state it?
3. Acknowledge: none exists. Recommendation: add none before delivery exists; a mute already stops
   delivery and keeps the incident visible.
4. Check and Maintenance operations take no threshold authority (contract). A maintenance window
   does not mute a rule; the operator prepares an explicit mute.
5. A Hub with more than one person (hosted mode, teams): the review is unavailable on a hosted Hub
   today. Review who may approve a mute of a rule when that changes.
6. Clear-mute (F13): add a test of the approved clear-mute and of the next decision.

## 8. Contract

### 8.1 Accepted (R-868, device-threshold-alerts.md)

This review confirms these accepted points in the code and the tests: three complete current
minutes at or above the threshold open an incident; three fresh complete minutes strictly below it
recover; a mixed or unknown window keeps the incident; the seal grace of 20 seconds and the decision
age of two minutes; a later round cannot use a time before the last committed decision; a mute
suppresses only that rule's delivery until its absolute expiry; one current notice on the first
qualifying complete positive window whose last minute begins at or after the expiry; no historical
notice; one intent for each exact rule, evaluation epoch, incident, notice kind, mute epoch and
destination; disposable destinations send nothing.

### 8.2 Proposed (not applied, CON-001)

These lines are proposals for the contract owner. Each needs its ruling.

- OD-HOST-120, option A needs no text: R-868 and the contract say A now, and T5 then does nothing.
- OD-HOST-120, option B. In the paragraph "Checks and notification intent", after the sentence that
  ends "until its absolute expiry", add: "An incident that opens on a window whose final minute
  begins before the mute expiry gets no opened notice. It gets the one current notice of that
  mute." B also needs a ruling that widens this sentence of R-868: "The earlier approved "Send one
  current notice after fresh confirmation" applies to the exact active incident after its mute
  expires." The widened text adds ", and to an incident that opens on a window whose final minute
  begins before the mute expiry". In K2 nothing changes.
- If the permission review keeps the 24-hour limit (Section 7.4, item 2): "A mute expiry is later
  than the approval and at most 24 hours after it."
- If the delivery review chooses the discard (Section 7.3, item 3): "In the transaction that closes
  or retires an incident, each unsent intent of that incident is discarded." If it chooses a
  confirmed delivery for "observed" (item 4): "An intent is observed only after a confirmed
  delivery." The sentence "Recheck eligibility before dispatch" is already accepted text.
- If the clock review decides that a mute needs a monotonic bound (Section 7.2, item 3): the bound,
  in the words that the review chooses.

## 9. Proposed follow-up tasks

The coordinator gives the numbers.

| Task | Content | Needs |
| --- | --- | --- |
| T1 | Clock review of Section 7.2: forward and backward steps, the clock of the device, and whether a mute needs a monotonic bound, with tests on the injected clock for each step case of Section 4.2. The round driver of a real Hub (its cadence and its clock) stays in T1 as a real-Hub item: that part needs the separate real-Hub approval that R-868 withholds. | Clock owner; R-868 approval of a real Hub for the round driver |
| T2 | Delivery review of Section 7.3 with the answers to its items 3 and 4, then the threshold sender: recheck, discard or order, observed, retry with an idempotency key, the flapping rule and the notices around a mute and a retirement. | R-868 approval of external delivery, T1 |
| T3 | Source review of Section 7.1: production attestation of the source profile, a silent and a constant source, a source on the Hub host, and the notice of lost coverage of 3B. | R-868 approval of production attestation |
| T4 | Permission review of Section 7.4. It asks whether 24 hours is the right mute limit and whether the contract states it, and it reviews acknowledge, hosted Hubs and maintenance windows. It adds a Hub test of an approved clear-mute and of the next decision. | Contract owner |
| T5 | After OD-HOST-120. If A: nothing changes, and T5 closes with no work. If B, after its ruling: change the opened notice of `decision.rs` to the rule of the current notice (the final minute begins at or after the expiry), change the H125 unit test `threshold_decision_after_replaced_mute_uses_only_fresh_current_episode` (`decision/tests.rs:104-108`), and write the B text of Section 8.2 into the contract. | OD-HOST-120 |
| T6 | The round of the disposable Hub (F1). No round runs in the test-support Hub, so step 1 of HT-410 can show only `UNKNOWN` evidence and no incident. One of: a round driver for the disposable test-support Hub only, or a correction of the steps of HT-410 to what such a Hub can show. | OD-HOST-121: "Does R-868's disposable approval cover a round driver in the test-support Hub?" |

No human check is added. This review built no function: HT-410 stays open for the H125 screens, and T6 (after OD-HOST-121) decides whether its step 1 changes.

## 10. Tests and commands

The new tests are in
[gaps.rs](../../../crates/hub/tests/it/daemon/push/threshold/decisions/gaps.rs) and its children
[stale_evidence.rs](../../../crates/hub/tests/it/daemon/push/threshold/decisions/gaps/stale_evidence.rs),
[mute_expiry.rs](../../../crates/hub/tests/it/daemon/push/threshold/decisions/gaps/mute_expiry.rs) and
[recovery.rs](../../../crates/hub/tests/it/daemon/push/threshold/decisions/gaps/recovery.rs), and in
[mute_effect.rs](../../../crates/hub/tests/it/daemon/push/threshold/authority_read/approval/mute_effect.rs).
They test production code, not a model. They write the rules and the fixture destinations with the
H125 helper `configured_rule`, and the mute with the H125 helper `mute` except in `mute_effect.rs`.
The test `h188_threshold_forward_clock_step_ends_a_mute_early_and_a_step_back_blanks_evidence`
reproduces F6. Change it when T1 gives the mute a monotonic bound.

The commands ran in the worktree with `DATABASE_URL` unset. The wrapper
`quality/bin/with-postgres.ts` gives each run its own throwaway PostgreSQL server.

| Command | Result |
| --- | --- |
| `bun install --frozen-lockfile` | Passed (1470 packages). |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/k8_threshold\|h188_/)' --no-fail-fast` | 34 tests run: 34 passed, 2038 skipped (the 24 H125 tests and the 10 H188 tests). Two earlier runs did not compile (an import of the test crate); the fault was corrected before this run. |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --tests -- -D warnings` | Passed, no warning. |
| The same nextest command after the merge with `170e964d7` | 34 tests run: 34 passed, 2039 skipped. |
| `cargo fmt --check -p anima-hub`, `git diff --check` | Passed. |
| `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:register`, `quality:documents` | Each passed. The register lists OD-HOST-120 in `docs/operator-queue.md`. |
| Version 1.1, after the independent review: the same nextest command | 35 tests run: 35 passed, 2039 skipped (with the new test of F5). |
| Version 1.1: `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --lib -E 'test(/threshold_decision/)' --no-fail-fast` | 3 tests run: 3 passed, 3297 skipped. |
| Version 1.1: Clippy, `cargo fmt --check -p anima-hub`, `git diff --check` and the five quality gates | Each passed. |
| `df -h /` before each build | 88 GB to 143 GB free. |

`bun run gates:changed` did not run: the load of the computer was above 60 during the mutation runs,
and the full Hub suite is left to the `gates` workflow on GitHub.

### 10.1 Mutations

Each mutant changed one guard in place. The run used
`CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/k8_threshold|h188_/)' --no-fail-fast`
(the 24 H125 tests and the 10 H188 tests). `git checkout -- crates/hub/src` restored the file
after each run.

| ID | Guard | Mutation | Tests that fail (of 34) |
| --- | --- | --- | --- |
| M1 | The newest window by the Hub clock (`threshold.rs:238`) | The round seals the window one minute older | 20: each of the 10 H188 tests, also both stale tests, and 10 H125 tests |
| M2 | The receipt limit of a summary (`threshold.rs:118`) | The limit is removed | 1: `h188_threshold_buffered_summaries_after_a_silence_never_recover_an_incident`. No H125 integration test fails. |
| M3 | A current notice only on an `above` window (`decision.rs:105`) | A `mixed` window also gives the current notice | 1: `h188_threshold_current_notice_after_a_mute_waits_for_fresh_complete_evidence` |
| M4 | The last minute of the window begins at or after the expiry (`decision.rs:123`) | `ends_at - MINUTE >= mute.until` becomes `ends_at >= mute.until` | Not a valid mutant: the build failed, because the constant `MINUTE` was then unused and warnings are errors. M4b replaces it. |
| M4b | The same guard | `ends_at - MINUTE + MINUTE >= mute.until` | 3: `h188_threshold_current_notice_after_a_mute_waits_for_fresh_complete_evidence` and two H125 tests |
| M5 | An opened notice consumes the pending current notice (`store.rs:116`) | Only a current notice or a recovery consumes it | 1: `h188_threshold_incident_opened_after_a_mute_expired_gets_no_current_notice` |
| M6 | Only a `below` window recovers (`decision.rs:106`) | An `unknown` window also recovers | 3: `h188_threshold_current_notice_after_a_mute_waits_for_fresh_complete_evidence`, `h188_threshold_recovery_after_a_gap_needs_three_fresh_complete_minutes`, `h188_threshold_buffered_summaries_after_a_silence_never_recover_an_incident`. No H125 integration test fails. The `--lib` run fails the H125 unit test `threshold_decision_counts_exact_equality_and_preserves_incidents_on_gaps_and_mixed_windows` at `decision/tests.rs:51`. |
| M7a | 18 slots in the window (`decision.rs:57`) | Fewer than 18 slots pass | None: 34 passed. The `--lib` run: 3 of 3 passed. The minute check below holds the rule alone (F4). |
| M7b | Six slots in each minute (`threshold.rs:297`) | A partial minute gives a sum | 1: the H125 test `k8_threshold_seals_only_exact_ten_second_endpoints` (it reads the stored sums). The decision stays `unknown` because of M7a's guard. |
| M7ab | Both completeness guards | M7a and M7b together | 2: `h188_threshold_recovery_after_a_gap_needs_three_fresh_complete_minutes` and `k8_threshold_seals_only_exact_ten_second_endpoints` |
| M8 | No recovery notice inside the mute (`decision.rs:108`) | The recovery notice is always due | 1: `h188_threshold_recovery_inside_a_mute_releases_nothing_after_the_expiry`. Each H125 integration test passes (F7). |
| M9 | A recovery only to a destination that saw an earlier notice (`threshold_fixture.rs:66`) | Each pinned destination gets the recovery | 6: five H188 recovery and stale tests and the H125 test `k8_threshold_decision_serializes_duplicate_rounds_and_sends_nothing` |
| M10 | The window watermark (`decision.rs:94`) | `ends_at <= last` becomes `ends_at < last` | 3: `h188_threshold_duplicate_recovery_rounds_close_one_incident_once` and two H125 tests |
| M11 | The open incident is read with `closed_at IS NULL` (`store.rs:92`) | A closed incident of the epoch is read as active | 3: `h188_threshold_duplicate_recovery_rounds_close_one_incident_once`, `h188_threshold_recovery_inside_a_mute_releases_nothing_after_the_expiry` and one H125 test |
| M12 | An approved mute sets the pending current notice (`approved.rs:142`) | It sets it to false | 1: `h188_threshold_browser_approved_mute_gives_a_known_incident_one_fresh_current_notice`. No H125 integration test fails (F13). |

After each run, `git status` showed no change in `crates/hub/src`. The diffs and logs of the mutants
are not part of the branch. The unit tests in `decision/tests.rs` ran only for M7a and M6, with
`CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --lib -E 'test(/threshold_decision/)' --no-fail-fast`.
With no mutant, 3 of 3 passed. The same mutation of `clear_mute` (`approved.rs:159`) was not run: no
test approves a clear-mute (F13). An integration test of F5 came after the mutation runs. A later
test audit removed it, because the H125 unit test pins the same behaviour (option A of OD-HOST-120).
The audit also removed the test of a recovery that no notice announced, one of the 10 H188 tests above.

## 11. Limits of this review

- One Hub runs. No older writer, no restore and no second Hub runs beside it.
- The devices, daemons, enrollments, fixture profile, channels and grants are synthetic rows.
- The clock steps are steps of the test clock. No real NTP step, suspend or monotonic clock was
  observed.
- The decision tests other than `mute_effect.rs` write the mute with SQL that copies `set_mute`.
- No test reads the GraphQL projection after a stale decision; the `STALE` state is from the code
  (`read.rs:68-74`) and the H125 read tests.
- No live CLI, MCP tool or client ran. Section 6 is from the code and the H125 CLI and MCP tests.
- This record does not prove that a notice reaches anyone: nothing sends.
