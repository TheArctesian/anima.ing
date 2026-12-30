# Record: revalidation of a sealed Compose handoff at delivery (H178)

| Item | Value |
| --- | --- |
| Document | A review record. It adds no requirement (PLN-010). |
| Version | 1.1 (corrections of the independent review) |
| Date | 2026-12-18 |
| Status | Proposed design. It waits for the open decisions OD-HOST-99, OD-HOST-100, OD-HOST-101 and OD-HOST-102 (Section 9) and for a K10 and custody review of the corrected proposal. |
| Task | H178 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) |
| Reviewed | Branch `hosted/h178-delivery-revalidation` from `dev` at `a7fe0315e`: the H65 approval ([approval.rs](../../../crates/hub/src/work/hosting/approval.rs), [store.rs](../../../crates/hub/src/work/hosting/store.rs)), the H75 recheck ([placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs)), the apply queue and file release ([application_apply.rs](../../../crates/hub/src/work/jobs/application_apply.rs), [prepare.rs](../../../crates/hub/src/work/jobs/application_apply/prepare.rs), [application_files.rs](../../../crates/hub/src/work/jobs/store/application_files.rs), [secret_route.rs](../../../crates/hub/src/fleet/metrics/ingest/work/secret_route.rs)), the H86 install ([install.rs](../../../crates/hub/src/work/projects/compose_source/graphql/install.rs)), the enrollment change ([enrolment.rs](../../../crates/hub/src/fleet/metrics/ingest/store/enrolment.rs)) and who can start it ([refused.rs](../../../crates/hub/src/fleet/access/guard/refused.rs), [computer.rs](../../../crates/hub/src/fleet/link/graphql/computer.rs)), K10 Sections 6.4.6, 6.4.12 and 8, [hosting-requests.md](../../../contracts/hosting-requests.md) and [catalogue-overrides.md](../../../contracts/catalogue-overrides.md) |
| Language | ASD-STE100 Simplified Technical English (STE) |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It used synthetic fixtures and disposable PostgreSQL databases only.
It did no real enrollment and no execution: the daemon and its enrollment are synthetic rows of
the test Hub. The new tests are disposable. They test a model of the proposed check, not
production code. Section 11 gives each assumption of the model. Delete the model and its tests
when the tests of the real implementation (T2 and T3 of Section 8) land.

## 1. Result in short

- **The H85 rehearsal is not on `dev`.** The handoff says that an H85 rehearsal sealed synthetic
  Compose and environment inputs for one opted-in requester and one machine for at most five
  minutes, with a test receipt only. At `a7fe0315e` no test, record or branch of `origin` holds
  that rehearsal. The sentence came with the task map of `344e2f50a`. This review does not use
  it as evidence. It uses the committed paths of Section 3.
- **The committed protected receipt is H65.** It seals the Compose and environment files of a
  tested catalogue recipe at the browser approval. After the approval the job is ordinary operator
  work. The file release then checks the holder, attempt, state, purpose, lease and machine
  binding. It does not check the owner, the requester, the source, the environment revision, the
  enrollment or a receipt deadline.
- **H75 is the precedent.** The catalogue override apply repeats one query at the claim, at the
  file release and during the lease. That query checks the requester, the request revision and
  digest, the device revision, the binding generation and the K8 credential deadline.
- **The gap of the enrollment is real, and narrow.** The H65 approval compares
  `devices.devices.updated_at`. A new enrollment changes `metrics.daemons` and not that column.
  The negative control test shows that the ordinary release path gives the Compose file and the
  environment file to a replaced enrollment of the same device. Only this daemon can get them: a
  daemon that redeems a fresh enrolment code within its 15 minutes, and that knows the job ID and
  attempt of an apply that the old enrollment claimed and that is `preparing` or `running` under a
  current lease. A code comes from `enrolDaemon` or `recoverExpiredDaemon`, which accept a login or
  a browser session only and refuse an API key ([refused.rs](../../../crates/hub/src/fleet/access/guard/refused.rs)),
  or from a link claim that the operator opened ([computer.rs](../../../crates/hub/src/fleet/link/graphql/computer.rs)).
  An API key, an MCP tool and the old daemon cannot get the files this way. Since W7 step 1 the
  secret route also needs the signature of an enrolled device key
  ([secret_route.rs](../../../crates/hub/src/fleet/metrics/ingest/work/secret_route.rs)), so a
  daemon token alone gets no file. The release obeys K10 Section 8 ("the device is the holder"):
  this is a gap of hardening, not a breach of the contract. T5 (Section 8) closes it for H65
  receipts only. An ordinary H85 or H86 apply and an H75 override apply still release to a
  replaced enrollment: the H75 check reads the currency of the K8 token at the release
  ([placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs) `current`),
  not the generation that claimed the attempt. OD-HOST-102 asks how far to close it.
- **Proposal.** One check runs in the same transaction at the claim, at the queue and at each
  file release of a handoff job (Section 4). A handoff job carries a mark in its immutable
  parameters, so a lost stamp makes the check refuse, not pass. A refusal at the queue leaves no job, binding,
  stamp, sealed file or queue audit entry. A refusal at a release gives no file and queues
  nothing more. The requester gets one fixed reason. The model tests prove the queue and release
  parts against the real transactions of the Hub, and each of the ten reasons occurs in a test.
  The fixed reason on the CLI, MCP and screen is design only.

## 2. Terms

| Term | Meaning in this record |
| --- | --- |
| Receipt | The record that a separate signed-in browser confirmed with a fresh one-use code (H65). For H85 and H86 it also holds the pins below. |
| Delivery | The two points where the Hub acts on a receipt: the queue of the job, and the one-use release of each sealed file to the machine. |
| Owner | The operator account that owns the receipt, the requester credential and the target machine. |
| Requester | The opted-in credential that prepared the receipt (an API key with `HOSTING_REQUEST`, or a login or linked CLI of the owner). |
| Service | The exact installation: the application UUID and the generation of its machine binding. When a Projects service exists (A2ah), also that service. |
| Source | The repository, branch, commit, regular file path and the SHA-256 of the Compose file. For H85 text, only the SHA-256. |
| Environment revision | The SHA-256 of the sealed environment file that the operator entered in the browser. The agent never gives it. |
| Machine | The device, its revision and the generation of its daemon enrollment (`metrics.daemons.threshold_enrollment_generation`). |
| Expiry | At most five minutes from the sealing of the inputs to the last file release. |

## 3. What the Hub checks today

| Path | Queue point | Release point |
| --- | --- | --- |
| H65 catalogue install ([approval.rs](../../../crates/hub/src/work/hosting/approval.rs)) | Same-origin self-hosted browser, write scope, fresh unused TOTP. The requester token must still be write-scoped with `HOSTING_REQUEST` (or a login or CLI) and not idle. Request revision, recipe revision, device revision and request expiry. Then a fresh application UUID. | The ordinary `application_apply` rules below. |
| H75 override ([placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs)) | The H65 checks plus the admission proof, under ordered locks. | `current()` again: requester, request revision and digest, device revision, check validity, binding generation and the K8 credential deadline. Also at the claim (`fit_claim`) and during the lease (`still_authorized`). |
| H85 direct Compose (`queueApplicationApply`) | A login or browser operator only. Size and Compose rules. The machine binding. | The ordinary rules below. |
| H86 direct repository (`queueApplicationApplyFromRepository`) | A login or browser operator only. A fresh read of the branch head and of the file at that commit. The exact path gives the immutable stamp `jobs.application_repository_work`. | The ordinary rules below. |
| Ordinary `application_apply` release ([application_apply.rs](../../../crates/hub/src/work/jobs/application_apply.rs)) | — | Work type, machine, holder, attempt, no stop, state `preparing` or `running`, the purpose, the lease deadline and the machine binding. One use: the row is deleted when it is released, and the release is audited. |

The K10 actor table (Section 6.4.12) lets an API key or an MCP tool ask only for the first install
of a tested catalogue entry. The key gives no Compose file and no environment file. H85 and H86
have no handoff today. CLI `anima containers apply` refuses a credential that is not a login. MCP
has no submission tool. The Deploy Compose dialog submits as the signed-in operator.

## 4. The proposed delivery check

### 4.1 What the receipt pins

The receipt of a Compose handoff keeps these values. It keeps no file text and no environment
value in clear.

- The owner operator ID and the requester credential ID.
- The application UUID, given at preparation. For an update, also the binding generation that
  the preparation read.
- The device ID, the device revision and the enrollment generation.
- For a repository source: the repository ID, the branch, the full commit SHA and the path.
- The SHA-256 of the Compose file and of the environment file.
- The time of sealing and the deadline, at most five minutes later.

### 4.2 Where the check runs

The check is one function of the receipt, the job and the Hub time, as `current()` of H75 is.
It runs in the same transaction as the action that it guards, after the locks of that action.

**The handoff mark.** The executor writes the member `handoff` (the request ID) into the
parameters of the job in the same insert as the job. The parameters do not change after the
insert. The check refuses a marked job that has no handoff stamp (`handoff_unproven`), so a writer
or a restore that loses the stamp cannot turn the job into ordinary work. A job with no mark is
ordinary operator work and keeps the K10 rules of today. The member changes K10 Section 6.4.6
(Section 7.1). A daemon that does not know it refuses the item with `member_unknown` (K10 Section
5), which also fails closed. The shared wire type `ApplicationApply` of `daemon-core` refuses a
member that it does not know (`deny_unknown_fields`), so the member goes into that type too.

**Locks.** The check takes no lock that the action before it can hold in the other order:

- At the release, the order is the order of the secret route today
  ([secret_route.rs](../../../crates/hub/src/fleet/metrics/ingest/work/secret_route.rs)): the
  device (metrics source), then the daemon token of the asking enrollment, then the job and its
  sealed files. A handoff job uses this K8 lock as a catalogue override apply does.
- Then the check reads the stamp, the requester token, the owner, the binding and the daemon row
  with `for share ... skip locked`, as H75 `current()` does
  ([placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs)).
- A row that a different transaction holds (a revocation, a re-enrollment or a review in progress)
  is skipped. The check then finds no current row and refuses. It never waits for that row.
  At the claim, a skipped row leaves the item queued for a later claim, as in H75. At a release,
  the answer is `SECRET_REFUSED`, and the attempt fails with `secret_failed`.

1. **Queue.** In the enqueue transaction, after the binding, the history stamp and the source stamp
   exist and before the commit. A refusal rolls back the job, the binding, the stamps, the sealed
   files and the factor step. The fresh provider read of H86 happens before this transaction; the
   check compares its result.
2. **Claim.** The Hub does not give a handoff item whose check fails. A failed pin ends the item
   with its fixed reason; a skipped lock leaves the item for a later claim (as H75 `fit_claim`).
3. **Release.** In the file release transaction, before the delete of the sealed row. A refusal
   gives `SECRET_REFUSED` (K10 Section 8), as each other failed test of that section does.
4. **Lease.** A report of a running handoff item checks the owner, the requester and the service
   (as H75 `still_authorized`). A failure stops the item. It does not undo a final outcome.

The release check reads no provider. It compares the immutable job evidence (the sealed digests
in the job parameters and the stamp `jobs.application_repository_work`) with the receipt. A
provider call inside a transaction that holds the job lock would hold that lock across the
network.

### 4.3 Order of the checks and the reasons

The check returns the first failed pin, in this order. The requester sees only the reason.

| Order | Reason | The check |
| --- | --- | --- |
| 0 | `handoff_unproven` | The job has the handoff mark, and its handoff stamp is missing. |
| 1 | `expired` | The Hub time is at or after the receipt deadline. |
| 2 | `owner_changed` | The owner account of the receipt does not exist, or the requester credential belongs to a different account. |
| 3 | `requester_withdrawn` | The requester credential is revoked, expired, idle, read-only, or lost its grant. The kinds and rules are those of H75: an API key with the grant, or a login, linked CLI or browser credential. |
| 4 | `service_changed` | The job is not stamped for the receipt application and device, or the binding generation is different. |
| 5 | `machine_changed` | The device revision or the enrollment generation is different. |
| 6 | `source_unproven` | A repository receipt has no exact-path source stamp for the job. |
| 7 | `source_moved` | The stamped commit is not the receipt commit. |
| 8 | `source_substituted` | The stamped repository or path, or the SHA-256 of the sealed Compose file, is different. |
| 9 | `environment_changed` | The SHA-256 of the sealed environment file is different, or one side has no environment. |

### 4.4 Custody of the sealed inputs

1. The requester proposes only identifiers: device, repository, branch, commit, path. It gives no
   environment text, now or later (H85). The CLI and MCP have no field for it.
2. The separate browser of the owner shows the exact pins and the fresh branch observation. The
   owner enters the environment file there. The Hub seals the inputs at once with the vault, in a
   context bound to the request, its revision, the device and the purpose. The receipt keeps the
   SHA-256 of each input. The deadline starts.
3. The browser confirms with a fresh one-use code. In one transaction the Hub runs the check
   (Section 4.2 step 1), opens the staged inputs, seals them again in the job context of K10
   (`jobs.application_files:<job>:<device>:<purpose>`), deletes the staged rows and writes the
   receipt, the job with its handoff mark, the handoff stamp and the audit entry.
4. The machine claims the item. The Hub runs the check again.
5. At each file release the Hub runs the check, deletes the sealed row, audits the job, purpose and
   device, never the value, and answers once.
6. On a refusal after the queue, the Hub ends the item, deletes each sealed row of it and audits
   the fixed reason. The model keeps the rows in place (Section 11); the real check deletes them
   with the existing stop path.
7. After the deadline a sweep deletes staged and sealed rows of each handoff that did not finish.

The model tests prove the check of steps 3 and 5 against the real transactions: a refusal rolls
back the whole queue, and a refused release gives no file. Steps 1 and 2, the staging and the
second sealing of step 3, and steps 4, 6 and 7 are design.

### 4.5 A move of the branch after the queue

The release gives the bytes of the confirmed commit. A move of the branch after the queue changes
no sealed byte. The recommendation is to release the confirmed commit and let H87 show the new
head as a pending observation (OD-HOST-100). The positive control test shows this
behaviour of the model.

## 5. Refusal matrix

Each row is one change between the receipt and the delivery. "Today" is the existing Hub with no
model, from the code review. The mutant run of Section 10 (version 1.0 of the model) also shows
that the existing Hub refuses none of the eight changes that the model then refused. "Proposed" is the model. Each refusal leaves no job row
(queue point), or no released file and no other queued job (release point). The test audit of
2026-12 removed five of the model tests named here: the queue test of expiry, enrollment and
requester, and the release tests of a replaced owner, a withdrawn requester, a replaced
installation and a lost handoff stamp. Commit `c3dfd8ad8` holds them.

| Change | Point | Today | Proposed reason and answer | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Receipt older than five minutes | Queue | H65 has 30 minutes | `expired`; the queue is refused | Prepare again | `h178_queue_refuses_expiry_a_replaced_enrollment_and_a_withdrawn_requester` |
| Receipt older than five minutes | Release | Released while the lease is current | `expired`; `SECRET_REFUSED` | Prepare again | `h178_release_refuses_after_the_five_minute_receipt` |
| Owner account replaced | Queue | H65 request goes with the account (cascade) | — | Sign in, prepare again | Existing Hub behaviour; no new test |
| Owner account replaced | Release | Released | `owner_changed`; `SECRET_REFUSED` | Prepare again as the new owner | `h178_release_refuses_a_replaced_owner` |
| Requester revoked | Queue | H65 refuses (`NOT_FOUND`) | `requester_withdrawn` | A new key prepares again | `h178_queue_refuses_expiry_a_replaced_enrollment_and_a_withdrawn_requester` |
| Requester revoked | Release | Released | `requester_withdrawn`; `SECRET_REFUSED` | A new key prepares again | `h178_release_refuses_a_withdrawn_requester` |
| Application bound to another machine | Queue | Refused (`CONFLICT`) before the files exist | — | Choose the bound machine, prepare again | `h178_queue_of_an_installation_bound_elsewhere_is_refused_before_sealing` |
| Installation replaced | Release | Released | `service_changed`; `SECRET_REFUSED` | Prepare again for the new installation | `h178_release_refuses_a_replaced_installation` |
| Branch moved | Queue | Queued at the new head | `source_moved` | Review the new commit, prepare again | `h178_queue_refuses_a_moved_branch_a_substituted_file_and_a_changed_environment` |
| File substituted at the commit | Queue | Queued | `source_substituted` | Prepare again | same test |
| Path served from a sibling file | Queue | Queued with no source stamp | `source_unproven` | Prepare again | same test |
| Environment changed | Queue | Queued | `environment_changed` | Confirm the new revision in the browser | same test |
| Source stamp lost | Release | Released | `source_unproven`; `SECRET_REFUSED` | Prepare again | `h178_release_refuses_a_lost_source_stamp` |
| Handoff stamp lost (the job keeps its mark) | Release | No handoff exists; an ordinary apply is released | `handoff_unproven`; `SECRET_REFUSED` | Prepare again | `h178_release_refuses_a_marked_job_whose_stamp_is_lost` |
| Enrollment replaced | Queue | H65 queues (device revision is the same) | `machine_changed` | Prepare again for the new enrollment | `h178_queue_refuses_expiry_a_replaced_enrollment_and_a_withdrawn_requester` |
| Enrollment replaced | Release | Both files released to the new enrollment (only reachable as Section 1 says) | `machine_changed`; `SECRET_REFUSED` | Prepare again | `h178_release_refuses_a_replaced_enrollment`; negative control `h178_negative_control_an_ordinary_apply_reaches_a_replaced_enrollment` (an apply with no receipt and no mark) |
| No change | Both | Queued once, each file released once | Queued once, each file released once; a later branch move releases the confirmed bytes | — | `h178_unchanged_receipt_queues_once_and_releases_each_file_once` |

Retry rules. A refusal for a changed pin is final for that receipt. The request keeps the fixed
reason, and the Hub never binds the receipt to a new pin. The requester reads the reason with the
original request ID and prepares a new request, which needs a new browser review. A failure of the
Hub before the queue commits (for example a database error) leaves the request pending: before the
deadline the browser operator can confirm again with a new fresh code, and the check runs again.
At a release, the daemon does not ask again after `SECRET_REFUSED`: the attempt fails with the
cause `secret_failed` (K10 Section 8). A new attempt of the item is a new delivery, and the check
runs again.

## 6. CLI, MCP and screen

These are proposals for T4. They wait for OD-HOST-99 and OD-HOST-101. With OD-HOST-101 C, no key or MCP tool prepares a Compose handoff, and only the Browser row applies.

| Surface | Prepare | Status | Refusal |
| --- | --- | --- | --- |
| CLI | `anima hosting request --compose-repository REPO --branch BRANCH --commit SHA --path PATH --device DEVICE [--application APP]` with an opted-in key or the owner's login or linked CLI. No environment option. | `anima hosting status ID` and `anima hosting watch ID` show the handoff state, the job ID and the delivery state. | The fixed reason of Section 4.3, with exit code 1 and a hint: "Prepare the request again." |
| MCP | `anima_hosting_request` with the same identifiers under the Ask policy. No environment member. | `anima_hosting_status`, `anima_hosting_watch` | The same fixed reason. No owner, requester, file or machine text. |
| Browser | The owner reviews the exact pins and the fresh observation, enters the environment file and confirms with a fresh code. | The Hosting request view and the apply row show the request, the job and the delivery state separately. | The reason and the pin that changed, for example the new branch head. A button prepares a new request with the new value for a new review. |

A completed job never proves serving (R-906 handoff rule). The status keeps the job state, the
delivery state and the observed health apart.

## 7. Proposed contract diff (not applied, CON-001)

### 7.1 K10 (`contracts/work-route.md`)

The diff has two parts. OD-HOST-99 asks about part 1. OD-HOST-101 asks about part 2. Part 1 alone
adds no path that an agent starts: it applies only to a job that a Compose handoff receipt queued,
and such a receipt exists only with OD-HOST-101 A or B.

Part 1, the delivery check:

- Section 6.4.6, the parameters of `application_apply`: add the optional member `handoff`, the
  request ID of the Compose handoff receipt that queued the item. The hub writes it in the insert
  of the item and never changes it.
- Section 4: "The hub gives no item with the member `handoff` when the delivery check of
  [hosting-requests.md](../../../contracts/hosting-requests.md) fails. It ends that item with the
  stop reason `operator`. When a row of the check is locked by a different transaction, the hub
  gives no item in that turn."
- Section 8, after the list of tests: "For an item with the member `handoff`, the hub also runs
  the delivery check in the transaction of the release, after the lock of the K8 token. A failure,
  also a missing handoff stamp, is `SECRET_REFUSED`, ends the item and deletes each sealed file of
  it."
- Section 11: no new error code.

Part 2, the actor table of Section 6.4.12, row `application_apply`, column "An API key or an MCP
tool". Today the row permits only the first install of a tested catalogue entry, with no Compose
file and no environment file.

- OD-HOST-101 A: add "Or the preparation of an install or update from a Compose handoff receipt.
  The key or the tool gives only identifiers of a repository source: device, application,
  repository, branch, commit and path. It gives no Compose text, no environment file and no value
  of a variable. A separate signed-in browser operator confirms the receipt with a fresh code and
  gives the environment file. The queued item is the act of that operator."
- OD-HOST-101 B: the text of A, but the key or the tool can also give the text of one Compose
  file. It never gives an environment file or a value of a variable.
- OD-HOST-101 C: no change. Part 1 then guards no job.

### 7.2 K1 (`contracts/schema.graphql`)

```graphql
# Part 1 (OD-HOST-99)
enum HostingDeliveryRefusal {
  HANDOFF_UNPROVEN EXPIRED OWNER_CHANGED REQUESTER_WITHDRAWN SERVICE_CHANGED MACHINE_CHANGED
  SOURCE_UNPROVEN SOURCE_MOVED SOURCE_SUBSTITUTED ENVIRONMENT_CHANGED
}
# Added to HostingRequest: deliveryRefusal: HostingDeliveryRefusal
# Browser only, write scope, same origin:
#   stageHostingEnvironment(id: ID!, revision: Int!, environmentFile: String!): HostingRequest!
# Added to HostingApprovalInput: environmentSha256: String

# Part 2 (OD-HOST-101 A or B)
enum HostingAction { CATALOGUE_INSTALL COMPOSE_APPLY }

input HostingComposeApplyInput {
  deviceId: ID!
  applicationId: ID
  repository: ID!
  branch: String!
  commit: String!
  path: String!
  # With OD-HOST-101 B only: composeFile: String
}

# Added to the oneof HostingRequestInput: composeApply: HostingComposeApplyInput
```

### 7.3 K2 (`contracts/database.md`, migration: next free number at implementation)

- `hosting.requests.action` also permits `compose_apply` (part 2).
- A new table of staged inputs: request ID, revision, purpose, sealed bytes, SHA-256 and deadline,
  deleted at the queue or by the sweep.
- A new table `jobs.application_handoffs`, the handoff stamp: the job ID (cascade with the job),
  the request ID and revision, and each pin of Section 4.1. It has no foreign key to
  `hosting.requests`: a deleted receipt leaves the stamp. A lost stamp leaves the mark `handoff`
  in the parameters of the job, and the check refuses with `handoff_unproven`. Thus the check
  fails closed in both cases.
- The candidate SQL is the disposable fixture
  [hosting_delivery.sql](../../../crates/hub/tests/fixtures/hosting_delivery.sql). It is not a
  migration. Section 11 gives where it differs from this proposal.

### 7.4 Hosting requests (`contracts/hosting-requests.md`)

A new section "H178 delivery" with Sections 4.1 to 4.4, the reasons of Section 4.3 and the retry
rules of Section 5.

## 8. Proposed follow-up tasks

The coordinator gives the numbers.

| Task | Content | Needs |
| --- | --- | --- |
| T1 | Write the K1, K2 and K10 text of Section 7 and get an independent contract and security review of the custody chain. | OD-HOST-99, OD-HOST-101 |
| T2 | Build the release and claim check for handoff jobs, with the mark, the locks of Section 4.2, the stop and the deletion of sealed rows. Replace the model tests of this record. | T1 and its ruling |
| T3 | Build the `compose_apply` executor in the H65 approval: fresh H86 read, browser environment staging, re-sealing, the mark and the queue check. | T1, T2, H86 |
| T4 | CLI, MCP and browser surfaces of Section 6, with the fixed reasons. | T3, CMD-030 |
| T5 | Bind the enrollment generation in the H65 catalogue receipt at preparation, approval and release. It covers H65 receipts only. | OD-HOST-102 A or B |
| T6 | The sweep that deletes staged and sealed inputs after the deadline, with its audit. | T2 |
| T7 | Stamp the enrollment generation that claims each `application_apply` and `catalogue_override_apply` attempt, and refuse a file release to a different generation (a K10 Section 8 change). It covers ordinary H85 and H86 applies and H75. | OD-HOST-102 B |

No human check is added. Nothing in this review runs on a real machine.

## 9. Questions for the operator

The rows are in the open decisions of the plan.

- **OD-HOST-99.** Approve part 1 of Section 7: the delivery check of Section 4 at the claim, the
  queue and each file release of a job with the handoff mark, with the ten fixed reasons of
  Section 4.3, the locks of Section 4.2, and the K1 and K2 parts for it? A: yes. B: at the queue
  and the claim only. C: no. A and B approve no path that an agent starts; OD-HOST-101 decides
  that. Recommendation: A.
- **OD-HOST-100.** When the branch moves after the queue, does the release give the confirmed
  commit? A: yes; H87 shows the new head as pending. B: no; the release refuses with
  `source_moved` and must read the provider. Recommendation: A.
- **OD-HOST-101.** Part 2 of Section 7: what may an API key or an MCP tool give for a Compose
  handoff? A: identifiers of a repository source only. B: also the text of one Compose file. C:
  nothing; the actor table does not change, and H85 and H86 stay operator-only. Each option keeps
  the environment file with the browser operator. Section 7.1 gives the exact text of the actor
  table for each option. Recommendation: A first.
- **OD-HOST-102.** A replaced enrollment of the same device can get the files of an apply that the
  old enrollment claimed (Section 1 gives who can reach this). How far to close it? A: bind the
  enrollment in the H65 receipt only (T5). B: also stamp the enrollment that claims each apply
  attempt and refuse a release to a different one (T5 and T7). C: accept the gap; the release
  obeys K10 Section 8, a fresh enrolment code needs the owner's login or browser session, and
  since W7 step 1 a daemon token alone gets no file. Recommendation: B. The cost: an apply whose
  daemon enrolls again during the attempt fails with `secret_failed`, and the operator applies
  again.

## 10. Tests and commands

The model is in
[delivery.rs](../../../crates/hub/tests/it/projects/forge/code/compose_source/delivery.rs). Its tests
are in [queue.rs](../../../crates/hub/tests/it/projects/forge/code/compose_source/delivery/queue.rs)
(the queue point) and
[release.rs](../../../crates/hub/tests/it/projects/forge/code/compose_source/delivery/release.rs)
(the release point),
with the fixture [hosting_delivery.sql](../../../crates/hub/tests/fixtures/hosting_delivery.sql).
Each test reads the Hub tables `jobs.jobs`, `jobs.application_files`, `jobs.application_machines`
and `events.audit_log`, the K10 claim answer and the K10 secret answer.

The commands ran in the worktree of the branch with `DATABASE_URL` unset. The wrapper
`quality/bin/with-postgres.ts` gives each run its own throwaway PostgreSQL server.

Version 1.1 (after the independent review):

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub -E 'test(/h178/)' --no-fail-fast` | 12 tests run: 12 passed, 5310 skipped. The new test is `h178_release_refuses_a_marked_job_whose_stamp_is_lost`. The negative control now queues an apply with no receipt and no mark. |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --all-targets -- -D warnings` | Passed. |
| `cargo fmt --check -p anima-hub` | Passed. |
| `bun run quality:limits`, `quality:names`, `quality:register`, `quality:documents` | Each passed. The register now lists OD-HOST-99 to OD-HOST-102 in `docs/operator-queue.md`. |

The mutant run was not repeated for version 1.1.

Version 1.0:

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it h178 --no-fail-fast` (at `42d8f27a5`) | 11 tests run: 11 passed, 2023 skipped. |
| The same command with both triggers changed to refuse nothing (a mutant of the fixture; restored after the run) | 11 tests run: 3 passed, 8 failed. The 8 refusal tests fail. The positive control, the control of the machine binding and the negative control pass. The refusal tests thus depend on the candidate check and not on a refusal of the existing Hub. |
| `CARGO_INCREMENTAL=0 bun run gates:changed` (at `42d8f27a5`) | documents, fmt and Clippy (`anima-hub`, `anima-daemon`, `anima-cli`, `anima-app`) passed. `rust-test` (`cargo nextest run -p anima-hub`) stopped at the first failures: 2108 passed, 2 failed of 2110 run. The two failures are wall-clock limits of `fleet::notifications` (`not_004_a_test_to_a_silent_ntfy_server_ends_within_the_time_limit`, 11.75 s, and the apprise case), at a machine load near 60. This change does not touch that code. |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --lib not_004_a_test_to_a_silent` | 4 tests run: 4 passed. |
| The rest of `gates:changed` by hand: `bun test` of the five deploy-map files, `bun deploy/bin/docker-patches-check.ts`, `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:baseline -- --base origin/dev` | Each passed. |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --no-tests=pass --no-fail-fast` | Stopped by this session when the shared disk had 4.5 GB free: 3269 passed of 3297 run. The other 28 were the tests that ran at the stop; no test reported a failure before it. The run on GitHub is the gate (R-254). |
| `bun run quality:register`, then `bun run quality:documents` | No generated file changed (the generator lists no `OD-NEW-` row). Documents: ok. |

## 11. The model and the limits of this review

The model is a test device. It is not the proposed implementation.

- The receipt is a row of `h178.receipts` that the test writes. It stands in for an H65 receipt with
  the pins of Section 4.1 and also for the handoff stamp of the job. The H65 tests prove the
  browser review, the same-origin check and the fresh code. This model does not repeat them.
- The handoff mark is a row of `h178.marks` that a trigger writes in the statement that inserts
  the job, not a member of the parameters: the wire type `ApplicationApply` of the Hub refuses a
  member that it does not know. The tests never delete a mark.
- The operator mutation `queueApplicationApplyFromRepository` stands in for the executor of T3.
  It does the real fresh read of the branch and the file, the real sealing and the real queue.
- Two triggers attach the candidate check to the real transactions: one before the insert of the
  sealed Compose file (the queue), and one before the delete of a sealed row by the one-use release.
  The release trigger knows the release by its `RETURNING sealed` statement
  (`store/application_files.rs` `take`). A clean-up delete passes. The queue trigger needs the
  insert order of `application_apply/prepare.rs` (the job and its stamps before the files). If
  either changes, change or delete the model.
- The model raises an error at the queue. The Hub then answers `INTERNAL` ("Something went wrong
  on the hub."); the tests check that code. The real check answers `CONFLICT` with the fixed
  reason.
- The model takes no lock. Its check is one SQL function with outer joins, and `for share` cannot
  lock the nullable side of an outer join. The real check takes the locks of Section 4.2.
- The requester rules are those of H75 `current()`: write scope, an expiry that is null or later,
  the idle limit, and an API key with the grant or a login, linked CLI or browser credential. A
  requester credential of a different account gives `owner_changed`.
- The model checks at the queue and at the release only. It does not check at the claim or during
  the lease (Section 4.2 steps 2 and 4).
- A change of the owner before the queue is not tested: the operator mutation of the model needs
  the session of that owner.
- A refused transaction rolls back. A sequence keeps the index of the last reason, because a
  sequence ignores rollback. The tests read the reason from it.
- The test keeps the model clock equal to the Hub clock. The real check takes the sampled Hub time
  as a parameter.
- A release refusal of the model keeps the sealed rows. The real check deletes them (Section 4.4
  step 6).
- One Hub runs. No older writer, supervisor, worker or restore runs beside it. A restore of the
  receipt and the job together is H171 and R-907 work, not this review.
- The device, the daemon and its enrollment are synthetic rows of the disposable Hub.

Delete the module `delivery`, its children `queue` and `release` and the fixture when T2 and T3
land with tests of the real check.
