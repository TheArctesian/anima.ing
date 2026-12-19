# Record: one durable staging authority per project service (task A2ah)

| Item | Value |
| --- | --- |
| Document | The review of task A2ah of [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md) (OD-W64) |
| Version | 1.0 |
| Date | 2026-12-18 |
| Status | Proposed. The contract changes in Section 9 wait for a ruling (CON-001). |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Kind | Record. It adds no requirement (PLN-010). |

## 1. Question

Task A2ah must agree the service key, operator entitlement, confirmation, withdrawal,
continuity and lock order of one durable staging authority across K1, K2, K3 and K7. It must
also rehearse the restore cases of the plan section "Evidence and refusal cases" (Continuity).

## 2. Authority and limits

- R-890 and R-906 (OD-W64) allow the registration of an exact project service and self-hosted
  staging review on the development branch. The operator opts in with a fresh code and
  separately confirms the exact installation. A linked command line can only inspect.
- R-906 does not allow grants, secret reads, deployment or live activation.
- R-907 says that an applied commit is unavailable while continuity is uncertain. A restore of
  both records can reproduce a stale match. A protected check outside the restore is necessary.
- This task changed no contract, no migration and no runtime path. The new tests use disposable
  PostgreSQL databases and synthetic records only. No live hub, key, code or account was used.
- The new tests exercise a SQL model of the proposed design, not production code. Section 7
  gives the assumptions of the model and when to delete the tests.

## 3. Starting point

| Task | Evidence | What it proves |
| --- | --- | --- |
| A2t | [project_staging.sql](../../../crates/hub/tests/fixtures/project_staging.sql), [schema staging query](../../../crates/hub/src/schema/staging.rs) | One exact review. Inspection by the original browser or a linked CLI with its parent. |
| A2u, A2y | [staging_confirmation.sql](../../../crates/hub/tests/fixtures/staging_confirmation.sql), [staging_recovery.sql](../../../crates/hub/tests/fixtures/staging_recovery.sql) | One-use five-minute intent, supersession, exact-attempt retry, a tenant witness. |
| A2h | [staging_fence.sql](../../../crates/hub/tests/fixtures/staging_fence.sql), [staging_restore.sql](../../../crates/hub/tests/fixtures/staging_restore.sql) | A supervised fence, a new epoch and an explicit reopening. |
| A2i | [access staging tests](../../../crates/hub/src/fleet/access/tests/staging.rs) | Opt-in with a fresh code, disable with no code, linked inspection. |
| A2n, A2ad | [registration.rs](../../../crates/hub/src/work/projects/store/staging/registration.rs) | Exact registration of one project service and repository. |

All of this code is `#[cfg(test)]`. It uses fixture numbers (`slot`, `session_id`, actor `11`,
application `31`, device `41`) and fixed UUIDs. The plan removes these numbers from any proposed
runtime path.

## 4. Findings

1. **Lock order.** The A2n statement
   [select.sql](../../../crates/hub/src/work/projects/store/staging/registration/select.sql)
   ends with `FOR SHARE OF n,x,p,r,a`. One statement locks the rows of each result in the order of
   its row marks, so it can lock `projects.repositories` before `sources.accounts`. Source synchronization locks the account
   with `FOR UPDATE` (`engine/sources/store.rs`, `lock_claim`) and then the repository with
   `FOR UPDATE` (`work/projects/store.rs`, `known`). The two orders can deadlock. PostgreSQL
   then stops one transaction with `40P01`. This is a liveness fault, not a safety fault. The
   finding comes from the code. No test reproduced it.
2. **One tenant witness is too coarse.** The A2u witness holds the whole tenant for each
   disagreement. When the record names the exact registration, the hold can stay on that
   service. The hostname rule of the Hosting plan says the same ("keep independent siblings
   available"). The new tests show this with a per-registration record.
3. **A restore of both stores is not detectable.** A restore of both stores to a matching past
   passes every check. The tests show two receipts for one attempt, and a withdrawn receipt that
   becomes readable again. Only an administrator fence after a known restore prevents this.
4. **A restore of the continuity record alone can erase a hold.** The tests show that the record
   finds the disagreement again when the stamps differ. When the restored stamp agrees with the
   staging store, the result is the same as a restore of both stores.
5. **Sign-in revocation is outside the per-service stamp.** A restore of the hub database can
   bring back a browser session that the operator signed out, an operator that was removed, or an
   authenticator secret that was reset. These three changes are one access class. The service
   stamp does not change, so the continuity record cannot see them. A fence retires all sessions.
   This stays a stated limit. OD-W-NEW-stagingcontinuitystore asks if the continuity record also
   carries one generation for this access class.

## 5. Proposed design

Each point of this section is a proposal for A2ai. Where no ruling states a point, an open
decision of Section 11 holds it until the operator decides.

### 5.1 Service key

- The key of the authority is the registration: `(project_id, service_id, registration_id)`.
  Each is a UUID. `service_id` is made at registration. `registration_id` changes at each new
  registration or retirement.
- The exact registered name obeys `^[a-z0-9][a-z0-9-]{0,63}$` and is unique in the project. A
  retired or lost registration keeps its name reserved (A2n `reserved_names`). The continuity
  record also keeps the project ID, service ID and exact name of each registration that it
  named, retired ones too. A new registration gets a new service ID, so the record checks the
  project ID and the exact name, not the service ID. A new registration needs a name that is
  free in both stores, so a restore of the staging store alone cannot free a name.
- The review target, not the key, binds the repository association: repository ID, source
  account ID, forge, numeric forge ID, association generation and account eligibility
  generation. A changed association invalidates the review. The hub refuses reparenting, a
  paused account and source replacement.
- A receipt binds one registration. A new registration never gets an earlier receipt.

### 5.2 Operator entitlement

- One row for each project, service and operator, with a generation and `eligible`.
- Opt-in needs the sole self-hosted operator, a current same-origin browser session with write
  scope and a fresh authenticator code (`access::fresh_hosting_totp`).
- Disable needs no code and applies at once. Each opt-in and each disable increments the
  generation. Discovery, membership and resource type give no entitlement.
- Login tokens, API keys, agent keys, MCP and linked command lines cannot opt in or disable.

### 5.3 Confirmation

- A preview makes a one-use intent for the reviewing browser session. It expires after five
  minutes. Its target holds the project, service, registration and its generation, operator,
  entitlement generation, repository association, tenant recovery epoch and the installation
  binding. The installation binding is the `jobs.application_machines` application ID, device ID
  and `history_generation`, and the enrollment identity of A2ae Section 4.4. The target does not
  hold `history_ordinal`, which each apply, back, remove and catalogue override raises. The
  predecessor is the current head.
- R-906 says that the operator separately confirms the exact installation. In this proposal that
  confirmation is the confirmation of the review intent, whose target binds the installation. The
  service confirmation (`staging_services.confirmed`) binds no installation. If A2ai needs a
  separate stored installation confirmation, OD-W-NEW-stagingsurface names its table.
- The confirmation sends only the intent ID and an attempt UUID. The hub checks the service,
  operator, tenant recovery epoch and eligibility in the same transaction. It writes revision
  `head + 1`.
  A retry of the same intent and attempt returns the same receipt. Another attempt gets nothing.
- Before the hub returns a page, a new read-only staging transaction checks the same values
  again (the A2t `observe` pattern). The continuity record must then say `ready` for the stamp of
  that same staging snapshot. The model reads the page and the stamp in one statement.

### 5.4 Withdrawal

- A withdrawal names `(service_id, registration_id, revision, review_id)`. It is a compare and set
  on the current head. A stale revision or review gives `CONFLICT` and changes nothing.
- A current same-origin browser session of the reviewing operator can withdraw. It needs no
  code. Inspection stops at once. A retry gives the same answer and writes no second row.
- The tombstone stays. Disable and re-enable change the entitlement generation, but they cannot
  revive a withdrawn receipt or use its proposal again. Only a new review gives access.

### 5.5 Continuity

The continuity record is a second store. Proposed: a restore of the hub database does not restore
it (OD-W-NEW-stagingcontinuitystore).

- One tenant row holds the tenant recovery epoch and `ready` or `hold`. One row for each
  registration holds its project ID, service ID, exact name, a stamp and `ready`, `reserved`,
  `hold` or `retired`.
- The tenant recovery epoch is one value for the tenant. It is not the per-subject owner epoch of
  A2ae Section 4.4. Only a fence changes it.
- The stamp is a SHA-256 digest of the registration row, its entitlement rows, its reviews, its
  withdrawals and the authority-reducing generations of its binding. Proposals are not in the
  stamp. A proposal can only follow the current head, so a restored proposal cannot make a second
  receipt by itself.
- The authority-reducing generations are the installation binding (application ID, device ID,
  `history_generation`), the enrollment identity, the repository association generation and the
  account eligibility generation. They live in the hub database, so a restore of the hub database
  alone could bring back a receipt that one of these rare events made unreadable: a
  re-enrollment or revocation (Metrics), a removal of a binding row or a new binding (Jobs), a
  device deletion, which removes the installation and enrollment rows through cascades (Devices),
  a repository that goes private, archived, fork or gone in source intake
  (`work/projects/store.rs`), an operator's leave-out (`store/choices.rs`), and an account pause
  or source replacement (Sources). The stamp therefore holds them, and the continuity record keeps
  the values that it saw. Each such writer reserves and settles every registration that the row
  binds (proposed K3 text). A mismatch after a restore of the hub database alone holds the service.
- `history_ordinal` is not in the stamp. Each apply, back, remove and catalogue override raises
  it outside a reservation, so an ordinary apply changes nothing. The review target also binds the
  installation binding, the enrollment identity and the source generations. A settled change of
  them makes the receipt unreadable and holds nothing. A new review is necessary.
- A change of them without a reservation holds the service only when a read or a settle sees the
  change before a restore. A restore before that read removes the change and leaves no trace, and
  the receipt reads again. This is why the proposal has each such writer reserve. A writer that
  cannot reserve still goes ahead (proposed K3 text), so this gap stays for that case.
- A change has three commits: reserve the registration for the exact attempt (30 seconds in the
  fixture), commit the staging change, then settle. The reservation keeps the stamp that it
  reserved. The staging transaction reads the stamp before it applies the change and again after
  it. The settle accepts only when the stamp before the change is the reserved stamp. Otherwise it
  holds the registration. The two stores never have a transaction open at the same time.
- A live reservation lets only its own attempt continue, and only while the staging store shows
  the reserved stamp. Another stamp holds the registration. Other callers get `UNAVAILABLE`. When
  a reservation ends unsettled, the hub cannot know if the staging commit happened. It holds that
  registration and no sibling. A resume after a staging commit whose settle was lost also holds,
  because the hub cannot tell its own commit from a restore.
- A stamp disagreement holds the named registration. A staging store that names no registration
  for a service that the continuity record names holds that service. An epoch disagreement or a
  missing tenant row names no registration, so it holds the tenant. Nothing creates a lost record
  again.
- A hold stays until a fence. A retired registration never becomes ready again.
- After a known restore, the administrator fences before any caller can read restored rows. The
  fence sets a new tenant recovery epoch and holds all registrations. The reconciliation then
  retires all sessions, entitlements and service confirmations, and makes one fresh browser
  session. It writes no Jobs row: the new epoch is in each review target, so no earlier receipt or
  proposal is current. The fresh session reopens explicitly, once, within five minutes. Reopening
  adopts only the registrations that the staging store names. It restores no authority. The
  operator must opt in, confirm the service and confirm a new review of the exact installation
  again.
- Orphans stay held for a retirement that is reviewed separately. The hub never transfers a
  receipt.
- The design cannot detect a silent restore of both stores to a matching past (finding 3).

### 5.6 Lock order

Every staging write uses one order. A staging read uses `REPEATABLE READ READ ONLY` and takes no
staging row lock. The continuity verdict of a read is a separate continuity transaction: it locks
the tenant row and the registration row `FOR UPDATE` and can write a hold.

1. `access.operators`, the operator row (`lock_factor_account`, `FOR NO KEY UPDATE`).
2. `access.api_tokens`, the browser session (`lock_hosting_browser`, `FOR UPDATE`).
3. `access.permitted_networks`, the matching network (`FOR SHARE`).
4. The staging authority row (tenant recovery epoch and hold). `FOR SHARE` for a service write.
   `FOR UPDATE` for a fence, a reconciliation and an epoch change.
5. `extensions.switches`, the `projects` row (`FOR SHARE`).
6. `sources.accounts`, then `projects.projects`, then `projects.repositories` (`FOR SHARE`). The
   account comes before the repository, as in source synchronization.
7. The registration row, then the entitlement row, then the review head (`FOR UPDATE`).
8. `devices.devices`, the device row (`FOR SHARE`). Then the owner subject of the device
   (`FOR SHARE`, A2ae). Then `metrics.daemons`, the enrollment (`FOR SHARE`). Then
   `jobs.application_machines`, the installation (`FOR SHARE`). Daemon enrollment and revocation
   take the device, then `metrics.daemons`, then `jobs.application_machines`, in this order
   (`fleet/metrics/ingest/enrolment.rs`, `ingest/store/enrolment.rs`,
   `work/jobs/store/configuration.rs`).
9. The fresh code claim, if the operation needs one: an `UPDATE` of the operator row of step 1.
10. Insert the review or withdrawal.
11. The audit entry, last. `events::audit` holds the advisory lock of the chain until the end
    (LOG-024).

Steps 1, 2 and 8 to 11 keep the relative order of A2ae Section 4.3. A2ae takes no staging row, so
steps 3 to 7 do not cross it. Proposed: a transaction that holds a lock of step 8 takes no lock
of steps 1 to 7.

The continuity record locks the tenant row and then the registration row. Its transactions never
overlap a staging transaction, so the two stores cannot deadlock each other. Recommendation: A2ai
changes the A2n statement to this order. OD-W-NEW-staginglockorder holds this point.

## 6. Workflows

Each workflow is a proposal for A2ai. No MCP tool and no agent key can use any of them.

| Workflow | Command or tool | Permission or refusal | Structured reason | Retry rule | Supporting test |
| --- | --- | --- | --- | --- | --- |
| Register a service | Browser mutations `prepareProjectServiceRegistration`, `confirmProjectServiceRegistration` | Sole self-hosted operator, same-origin browser with write scope, permitted network, Projects on | `FORBIDDEN` for another token kind, agent or origin. `CONFLICT` for a taken name, stale evidence, a paused account or a changed association | The same attempt returns the same result. A `CONFLICT` needs a new preview | A2n `registration/tests.rs`, A2ad |
| Opt in | Browser mutation `setProjectServiceStaging` with `enabled: true` and `totpCode` | As above, and a fresh code | As `approveHostingRequest` for a used or wrong code | A lost reply cannot spend a second code or apply twice | `a2u_lost_enable_response_cannot_spend_a_second_code_or_reapply` |
| Disable | The same mutation with `enabled: false` | The browser session alone, no code | `FORBIDDEN` for another token kind | Idempotent | A2i access staging tests |
| Prepare a review | Browser mutation `prepareProjectStagingReview` | Eligible operator, confirmed service, current installation binding and enrollment | `CONFLICT` when the target is not current | A new preview after five minutes | `a2u_staging_confirmation_and_recovery` |
| Confirm a review | Browser mutation `confirmProjectStagingReview` with `intentId` and `attempt` | The previewing browser session | `CONFLICT` for a used, expired or superseded intent. `UNAVAILABLE` while reserved or held | The same attempt returns the same receipt | `a2ah_a_lost_staging_commit_resumes_only_by_its_exact_attempt` |
| Withdraw | Browser mutation `withdrawProjectStagingReview` | A current browser session of the reviewing operator, no code | `CONFLICT` for a stale revision or review | The same answer, no second row | `a2ah_a_withdrawal_binds_the_current_revision` |
| Inspect | Query `projectStagingBinding`, and a linked CLI read (name at implementation) | The reviewing browser session, or a linked CLI whose parent is that session | `FORBIDDEN` with one message for every identity refusal. `UNAVAILABLE` while held | None while held | A2ad, `a2ah_receipts_never_move_and_orphans_stay_held` |
| Fence after a known restore | A host command of `anima-hub` (name at implementation), run by the administrator | Host access only, never a network session | None. It holds the tenant | Run again for each restore | `a2ah_a_fenced_restore_retires_approvals_and_reopens_without_authority` |
| Reopen | Browser mutation (name at implementation) | The fresh session of the fence, within five minutes, once | `CONFLICT` for a used or late confirmation | A new fence | The same test |

Retirement of a registration and of an orphan is not in A2ai. It needs a separate review.

## 7. Restore rehearsal

The tests are in
[staging/](../../../crates/hub/tests/it/projects/staging.rs) (`interrupted.rs`, `restores.rs`,
`withdrawal.rs`, with the helpers in `lab.rs`). The fixture is
[staging_continuity.sql](../../../crates/hub/tests/fixtures/staging_continuity.sql). It reuses
`staging_source.sql` and `staging_confirmation.sql`. The `staging_lab` tables are the staging
store. The separate schema `continuity_lab` is the continuity record. Each store commits by itself.

| Plan case | Test | Result |
| --- | --- | --- |
| Interrupted staging commit | `a2ah_a_lost_staging_commit_resumes_only_by_its_exact_attempt` | Another attempt waits. The exact attempt finishes with one receipt. A sibling stays readable. |
| Interrupted settle | `a2ah_an_unsettled_change_holds_only_the_named_service` | After the reservation ends, the service is held. A late settle is refused. A sibling stays readable. A rolled-back commit holds too. |
| Restore of either store | `a2ah_restoring_either_store_holds_the_changed_service` | The changed service is held. The withdrawal does not come back. The unchanged sibling stays ready. A lost record holds the tenant and is not made again. |
| Restore inside a reservation | `a2ah_a_restore_inside_a_reservation_holds_the_service` | A staging store restored to before a withdrawal, after the reservation, holds the service at the settle and at a resume of the exact attempt. The withdrawal does not come back. |
| Restore that undoes a new binding | `a2ah_a_restore_that_undoes_a_new_binding_holds_the_service` | After a settled re-enrollment, a restore of the staging store alone holds the service and the receipt stays unreadable. The sibling stays readable. |
| Restore that removes a registration | `a2ah_a_registration_lost_in_a_restore_holds_and_keeps_its_name` | The lost registration holds its service. Its exact name stays reserved in the continuity record, also for a new service UUID. Another name is free. The sibling stays ready. A name that was never registered holds nothing. |
| Restore of both stores | `a2ah_a_silent_restore_of_both_stores_is_not_detected` | Not detected. One attempt gets two receipts. A withdrawn receipt is readable again. |
| Fence, retirement and reopening | `a2ah_a_fenced_restore_retires_approvals_and_reopens_without_authority` | Only the fresh session reopens, once, within five minutes. Earlier proposals, receipts and entitlements stay retired. Each service opts in again. A restore from before the fence holds the tenant. |
| Withdrawal and re-enable | `a2ah_a_withdrawal_binds_the_current_revision` | Stale revisions and the wrong callers are refused. A withdrawal applies at once and a retry writes no second row. A disable stops a current receipt, and a re-enable does not revive it. |
| Binding writes | `a2ah_an_apply_holds_nothing_and_a_new_binding_needs_a_new_review` | An apply holds nothing and keeps the receipt. A settled re-enrollment holds nothing, but the receipt is unreadable until a new review. A binding change outside a reservation holds the service. |
| No transfer and orphans | `a2ah_receipts_never_move_and_orphans_stay_held` | No receipt moves to a sibling, another sign-in, another operator or a new registration. A retired registration and an orphan stay held after reopening. |

The independent review of 2026-12-18 found that the first model accepted a restore of the
staging store alone inside a reservation: the settle and a resume did not compare the stamp
before the change, so a withdrawn receipt became readable again. Section 5.5 and the model now
hold the registration in that case. The review also put the daemon enrollment order into step 8
and the lost registration into a hold. The model then took the Jobs installation out of the
stamp. The second review found that this let a restore of the hub database alone bring back a
receipt that a re-enrollment had made unreadable. The stamp now holds the authority-reducing
generations of the binding, but not `history_ordinal`, and the continuity record keeps the exact
name of each registration.

A mutation check put faults into the model and ran the staging tests:

- First model, three faults, one at a time or together. A verdict that ignores the stamp failed
  `a2ah_restoring_either_store_holds_the_changed_service`. A withdrawal that ignores the revision
  failed `a2ah_a_withdrawal_binds_the_current_revision`. A reconciliation that keeps
  entitlements failed `a2ah_a_fenced_restore_retires_approvals_and_reopens_without_authority`.
- Model after the first review, four faults together. Each failed its own test at its own
  assertion, and the other 11 tests passed. A settle that ignores the stamp before the change
  failed `a2ah_a_restore_inside_a_reservation_holds_the_service`. The whole Jobs row, with
  `history_ordinal`, in the stamp failed the test of an apply. A lost registration that holds
  nothing failed `a2ah_a_registration_lost_in_a_restore_holds_and_keeps_its_name`. A re-enable
  that gives back the earlier entitlement generation failed
  `a2ah_a_withdrawal_binds_the_current_revision`.
- Model after the first review, one fault. A resume that ignores the stamp failed
  `a2ah_a_restore_inside_a_reservation_holds_the_service` at the resume.
- Model after the second review, two faults together. The other 13 tests passed. A stamp without
  the installation binding failed `a2ah_a_restore_that_undoes_a_new_binding_holds_the_service` at
  the hold after the restore, and
  `a2ah_an_apply_holds_nothing_and_a_new_binding_needs_a_new_review` at the hold for a change
  outside a reservation. A name check on the service UUID failed
  `a2ah_a_registration_lost_in_a_restore_holds_and_keeps_its_name` at the new service UUID.

Each time, `git checkout --` restored the files. All 16 staging tests pass on the committed
model. No mutation checks the single snapshot of a read, because the model has no concurrent
writer.

These are model tests. They exercise the SQL model of Section 5, not production code. Delete them
when the A2ai implementation tests land. The model has these assumptions:

- One tenant and one operator. No live writer other than the test.
- Ticks are fixture inputs, not a clock. A reservation lasts 30 ticks and a reopening 300 ticks.
- Both stores are schemas of one disposable database. Each commit is its own transaction.
- A restore copies one whole store from a snapshot while nothing else writes.
- The test is the trusted first writer of the continuity record, of a new registration in both
  stores, and the only administrator.
- A request names its project service. The model gives it from the slot, not from the staging
  store.
- A restore of the staging store copies the `staging_lab` tables, which hold the model
  installation and enrollment. It does not copy the Sources tables, so no test restores an
  account pause. The stamp holds the source generations all the same.
- Browser transport, the fresh code, lock waits, PostgreSQL deadlocks and a store on another
  machine are not modelled.

## 8. Shared assumptions for A2ae and A5f

- The lock order of Section 5.6. A2n takes step 1 and then step 2. Hosting approval takes step 1,
  then the requester's token (`FOR SHARE`) and its request row (`FOR UPDATE`), and then step 2 and
  the device row. It takes no staging row, so its request row does not cross the staging order.
  Steps 1, 2 and 8 to 11 keep the relative order of A2ae Section 4.3.
- The tenant recovery epoch is one value for each tenant. Only a fence changes it. It is not the
  per-subject owner epoch of A2ae Section 4.4.
- A fence is an administrator action on the host, before callers can read restored rows.
- The continuity record is outside the hub database restore.
- No shared schema changed. No migration file was added.

## 9. Proposed contract changes

These texts wait for a ruling. They do not adopt a detail that no ruling states.

### K1 (`contracts/schema.graphql`)

```graphql
"Register one exact project service. A self-hosted browser session only."
prepareProjectServiceRegistration(input: ProjectServiceRegistrationInput!): ProjectServiceProposal!
confirmProjectServiceRegistration(input: ProjectServiceConfirmation!): ProjectService!
"Opt in with a fresh authenticator code, or disable with no code."
setProjectServiceStaging(input: ProjectServiceStagingInput!): ProjectService!
"Make a one-use five-minute review intent for the exact installation."
prepareProjectStagingReview(input: ProjectStagingReviewInput!): ProjectStagingIntent!
confirmProjectStagingReview(input: ProjectStagingConfirmation!): ProjectStagingBinding!
"Withdraw the exact current review. The same answer on a retry."
withdrawProjectStagingReview(input: ProjectStagingSelector!): ProjectStagingBinding!

input ProjectServiceStagingInput { serviceId: ID! registrationId: ID! enabled: Boolean! totpCode: String }
input ProjectStagingConfirmation { intentId: ID! attempt: ID! }
```

`ProjectStagingSelector` and `ProjectStagingBinding` keep the A2ad fields: `bindingId`,
`revision`, `reviewId`, `projectId`, `serviceId`, `environment`, `applicationId`, `deviceId`.
The query `projectStagingBinding` becomes part of K1. The reopening mutation and the remaining
input types get their names at implementation.

### K2 (`contracts/database.md`)

| Number | Domain | Schema | Change |
| --- | --- | --- | --- |
| The next free number in 2200–2299 at implementation (A2ai, OD-W64) | work/projects | `projects` | `staging_authority` (one row: tenant recovery epoch, held). `staging_services` (registration UUID key, project, service UUID, exact name unique in the project for every row, repository, source account, association and eligibility generations, generation, confirmed, retired time). `staging_entitlements` (project, service, operator, generation, eligible). `staging_intents` (UUID, registration, browser token, target digest, issue and expiry time, predecessor). `staging_reviews` (UUID, registration, revision, unique intent, unique attempt, confirmation time). `staging_withdrawals` (review key, registration, revision, time, browser token). `anima_runtime` cannot delete reviews or withdrawals. |

The continuity record is not in this table. Its place is OD-W-NEW-stagingcontinuitystore.

### K3 (`contracts/hub-domains.md`)

A new subsection after "A2s":

> ### A2ah · Staging authority of one project service (OD-W64)
>
> Projects owns the staging tables. Each staging write takes its locks in this order:
> (1) `access.operators`, the operator row, `FOR NO KEY UPDATE`; (2) `access.api_tokens`, the
> browser session, `FOR UPDATE`; (3) `access.permitted_networks`, the matching network,
> `FOR SHARE`; (4) the staging authority row, `FOR SHARE`, or `FOR UPDATE` for a fence, a
> reconciliation and an epoch change; (5) `extensions.switches`, the `projects` row, `FOR SHARE`;
> (6) `sources.accounts`, then `projects.projects`, then `projects.repositories`, `FOR SHARE`;
> (7) the registration row, then the entitlement row, then the review head, `FOR UPDATE`;
> (8) `devices.devices`, then the owner subject of the device, then `metrics.daemons`, then
> `jobs.application_machines`, each `FOR SHARE`; (9) the fresh code claim, an `UPDATE` of the
> operator row of step 1; (10) the review or withdrawal insert; (11) the audit entry, last. A
> transaction that holds a lock of step 8 takes no lock of steps 1 to 7.
>
> Access gives `lock_factor_account`, `lock_hosting_browser` and `fresh_hosting_totp`, and for
> inspection the session check of A2t. Jobs gives the installation binding read (application ID,
> device ID and `history_generation`) and Metrics the enrollment read, each with the caller's
> transaction. Projects writes no Jobs or Metrics row. Extensions gives `require_on`. A continuity
> leaf gives `reserve`, `settle`, `verdict`, `fence`, `reopen` and the exact-name check on the
> project ID and the name. It has its own store, and no transaction of it overlaps a staging
> transaction. Each write records an audit entry with the operator, the service target and the
> revision, and no code, token or intent.
>
> Each writer of an authority-reducing generation calls `reserve` and `settle` for each
> registration that the row binds: Metrics at a re-enrollment and a revocation; Jobs at the
> removal of a binding row and at a new binding; Devices at a device deletion, whose cascades
> remove the installation and enrollment rows; Projects source intake when a repository goes
> private, archived, fork or gone; Projects at an operator's leave-out; and
> Sources at an account pause and a source replacement. An apply, back, remove or catalogue
> override that raises only `history_ordinal` takes no reservation.
>
> A writer never waits for the continuity step and never fails because of it. When `reserve`
> answers that the registration is busy or held, or the continuity store does not answer, the
> writer commits its change without a reservation, and the registration is held when the next
> settle or verdict sees the unsettled stamp.

### K7 (`contracts/conventions.md`)

- Errors: no new codes. An identity refusal is `FORBIDDEN` with one message. A stale or used
  value is `CONFLICT`. A reservation or a hold is `UNAVAILABLE`.
- Logging: never log the authenticator code, a token value or an intent ID.
- Authentication transport: a staging write needs a self-hosted browser session and a
  same-origin request. A linked command line can only read.

## 10. Follow-up tasks

The coordinator gives these proposals their numbers.

- T1. A deadlock test: registration and source synchronization at the same time, in the A2n
  order and in the order of Section 5.6. It needs OD-W-NEW-staginglockorder.
- T2. The continuity store at run time, with the access-class generation and the binding generations
  if the operator accepts them, and the reservations of the Metrics, Jobs, Devices, Projects and
  Sources writers.
  It needs OD-W-NEW-stagingcontinuitystore.
- T3. A separately reviewed retirement of a registration and of an orphan. It needs
  OD-W-NEW-stagingservicekey.

A2ai stays as planned. Its Needs cell now names the open decisions of Section 11.

## 11. Open decisions

OD-W-NEW-stagingcontinuitystore, OD-W-NEW-stagingholdscope, OD-W-NEW-stagingwithdrawal,
OD-W-NEW-staginglockorder, OD-W-NEW-stagingservicekey and OD-W-NEW-stagingsurface are in Section 7
of [decisions.md](../../plan/decisions.md).

## 12. Human checks

None. The gates prove each test result above. The limit of finding 3 is a design limit, not a
check that a person can do.

## 13. Not proved

Browser transport, the fresh code at run time, a runtime continuity store, rollback-resistant
evidence, the deadlock of finding 1, the order of step 8 against daemon enrollment under load, and
any live hub. The reservations of the Metrics, Jobs, Devices, Projects and Sources writers are
proposed only. No test in this branch restores an account pause or a source intake change, because
the model restore does not copy the Sources and Projects tables. A change without a reservation
that a restore removes before any read is not detected (Section 5.5). The model does not run the
A2n registration protocol: the test writes a new registration in both stores itself.
