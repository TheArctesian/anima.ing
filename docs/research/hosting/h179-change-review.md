# Record: application changes by installation (H179)

| Item | Value |
| --- | --- |
| Document | A review record. It adds no requirement (PLN-010). |
| Version | 1.1 |
| Date | 2026-12-18 |
| Status | Proposed design. The contract points wait for the open decisions OD-HOST-111, OD-HOST-112 and OD-HOST-113 (Section 13). The need "machine owner" of H179 is not met: the machine owner did not read Sections 5.3 and 8.3. It is a need of the follow-up tasks T2, T4 and T5 (Section 12). Version 1.1 has the corrections of the independent review (2026-12-18). |
| Task | H179 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) |
| Reviewed | Branch `hosted/h179-change-review` from `origin/hosted/h178-delivery-revalidation` at `8ea4e6c44`: the removal ([removal.rs](../../../crates/hub/src/work/containers/graphql/removal.rs), [hosting.rs](../../../crates/hub/src/work/jobs/hosting.rs)), the rollback ([back.rs](../../../crates/hub/src/work/containers/graphql/back.rs), [hosting/back.rs](../../../crates/hub/src/work/jobs/hosting/back.rs), [binding.rs](../../../crates/hub/src/work/jobs/store/history/binding.rs)), the adopted project ([adopted.rs](../../../crates/hub/src/work/containers/graphql/adopted.rs), [hosting/adopted.rs](../../../crates/hub/src/work/jobs/hosting/adopted.rs), [store/hosting/adopted.rs](../../../crates/hub/src/work/jobs/store/hosting/adopted.rs)), the H89 read ([configuration.rs](../../../crates/hub/src/work/jobs/store/configuration.rs)), the claim scan ([store/hosting.rs](../../../crates/hub/src/work/jobs/store/hosting.rs)), the end of a host item ([lifecycle.rs](../../../crates/hub/src/work/jobs/lifecycle.rs), [reporting.rs](../../../crates/hub/src/work/jobs/reporting.rs), [claiming.rs](../../../crates/hub/src/work/jobs/claiming.rs)), the CLI, the MCP tools and the client of each workflow (Section 3), K10 Sections 6.4.6 to 6.4.9, 6.4.12 and 7, [hosting-application-history.md](../../../contracts/hosting-application-history.md) (H82, H128) and [hosting-application-configuration.md](../../../contracts/hosting-application-configuration.md) (H89) |
| Machine owner | Not read. This review changes nothing at the machine. Each proposal for the applications program (Sections 5.3 and 8.3) needs that review first. |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Tests removed | 2026-12-30, by decision of the operator, before the real checks land: `h179_model_an_uncertain_adopted_update_admits_another_update_today`, `h179_model_an_uncertain_rollback_admits_a_second_rollback_today` and `h179_model_an_unclaimed_removal_that_ends_orphan_holds_no_rollback`. This record still cites them as the evidence of its review. Commit `ea201dfb4a` holds them. On 2026-12-31, by decision of the operator: the rest of the model, its fixture `application_changes.sql` and `h179_model_an_adopted_approval_binds_the_previewed_adoption`. Commit `ef8180b846` holds them. The other tests with `model` in their name keep only their checks of production code, with new names: `h179_a_removal_goes_to_the_machine_that_now_has_the_installation`, `h179_a_rollback_goes_to_the_machine_that_now_has_the_installation` and `h179_an_uncertain_removal_keeps_the_installation_verified`. |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It used synthetic fixtures and disposable PostgreSQL databases only.
No machine, engine or container ran. The daemons are synthetic rows and tokens of the test Hub.
Some new tests are disposable tests of a model of the proposed check, not production code. Their
names have `model`. Section 10 gives each assumption of the model. Delete the model and its tests
when the tests of the real implementation (T2 and T3 of Section 12) land. The other new tests run
production code only.

## 1. Result in short

- **The four workflows bind different things.** H82 gives each installation a lifetime (the
  history generation). H128 and R-886 use it for a rollback. The removal uses it from the queue
  to the claim. No workflow binds it from the preview to the approval. H89 has no change at all,
  and H90 has no installation.
- **H88 removal.** The preview is a client read of two existing roots (`containers` and
  `applicationRoutes`) with no version. `queueApplicationRemove` takes only the application ID and
  resolves the current machine at the queue. A test replaces the installation on a different
  machine between the preview and the approval: the Hub queues the removal of the replacement on
  the other machine. The claim then stays with the generation of the queue: a test shows that a
  removal queued for one installation never reaches its replacement.
- **H91 rollback.** R-886 locks the verified generation at the queue and at the dispatch. The
  mutation has no device and no expected version, so it binds the generation of the queue, not the
  generation that the operator reviewed. A test reproduces a rollback of a replacement on a
  different machine. The CLI has no preview and no device option. The client compares the device
  only after the queue, when the job exists.
- **H90 adopted project.** The Hub binds the device and the project name only. The machine
  decides by the name. A test shows that the Hub queues an update after the machine reported a
  different folder, and also after the machine reported that the project is no longer adopted.
- **H89 settings.** Only the read and a local comparison exist. The CLI comparison refuses a
  version that is not current. A production test shows that the version changes at each settled
  Apply and at a reinstall, and that an uncertain rollback makes the read Reconciling and then
  Unavailable. No approval, job or receipt exists.
- **The receipts do not show an uncertain engine result, and no check uses it.** A host item that
  a machine claimed and then lost ends `failed` with the cause `orphan`. The receipt reads
  (`applicationRemove`, `applicationBack`, `adoptedApply`) and the clients show the same `failed`
  and `orphan` as for an item that no machine claimed. Only the generic job read (`job(id)`,
  `anima job get`, `anima_job_get`) shows the difference: `attempt` 1 and a `claimedAt` time,
  against `attempt` 0 and no `claimedAt`. No check of the Hub uses the attempt or the claim time.
  After an uncertain removal the binding stays verified. The Hub then queues a rollback, also from
  an API key, and refuses the late Done, so it never learns what the engine did. After an uncertain
  rollback or adopted update, the Hub queues a second one at once. The Hub thus admits a replay of
  the write by the asker, to learn its outcome.
- **A rollback from an API key is outside the rules of K10 Section 4 for that key** (F6,
  [DEF-024](../../work-items/defects/DEF-024.md)). The queue drops the name of the key. Thus the per-key limit (6 container items a
  minute, 12 not final) never counts a rollback, and the claim order puts it with login work.
- **Proposal.** A preview receipt that the Hub issues and the approval names (Section 5.1), an
  outcome fence after an uncertain result (Section 5.2), and an adoption revision that the machine
  owner records (Section 5.3). The model tests prove the queue part of 5.1 and 5.2 against the real
  queue transactions. Section 5.3 and each machine part are design only.

## 2. Terms

| Term | Meaning in this record |
| --- | --- |
| Installation | One managed application on one machine for one lifetime: the row of `jobs.application_machines` and its `history_generation` (H82). A removal ends it. A new install of the same application ID starts a new one. |
| Replacement | A different installation of the same application ID, on the same or a different machine, or a different adoption of the same project name. |
| Preview | What the operator reviewed before the approval: the observed members and routes (H88), the kept images and the data warning (H91), the recorded folder and files (H90), the recorded declaration and its version (H89). |
| Authority | The credential that may approve the change. K10 Section 6.4.12 gives the kinds. |
| Version | What identifies the reviewed state: the history generation for H88 and H91, the H89 revision, and for H90 an adoption revision that does not exist today. |
| Receipt | The ID that the approval returns, and the read that follows that ID. |
| Uncertain result | A host item that changes Docker, that a machine claimed, and that ended with no result from the machine (`failed`, `orphan`, attempt 1). |

## 3. What exists, by workflow

Hub first, then CLI, MCP and client (CMD-030).

| | H88 removal | H89 settings | H90 adopted control | H91 rollback |
| --- | --- | --- | --- | --- |
| K1 roots | `queueApplicationRemove(input: {applicationId, volumes, images})`, `applicationRemove(id)`. No preview root. | `managedApplicationConfig(applicationId, deviceId)` (R-861). No change root. | `queueAdoptedApply(input: {deviceId, project, action, pull})`, `adoptedApply(id)`. The adoption mark comes from `containers(deviceId)`. | `queueApplicationBack(applicationId)`, `applicationBack(id)`. No preview root. |
| Authorization | Login or browser session only (`operator_only`, then `enqueue_application_remove`). `volumes` also needs the machine setting (R-230). | Login, browser, linked CLI; an agent WRITE key with `APPLICATION_CONFIGURATION` and an exact grant. | Login, browser or the token of the `anima` command (R-823). No API key. | Each write credential: login, browser, API key, MCP tool (R-818, K10 Section 6.4.12). `data` true is never made. |
| K10 kind | `application_remove` (Section 6.4.8) | none; the read settles on `application_apply` and `application_back` | `adopted_apply` (Section 6.4.7) | `application_back` (Section 6.4.9) |
| Version at the queue | The current binding: `machine_of`, then the H82 stamp of the current generation ([hosting.rs](../../../crates/hub/src/work/jobs/hosting.rs) lines 90 to 97). | — | None. | The current verified generation, locked again after the device lock (`rollback_target`, `lock_rollback_target`). |
| Version at the claim | The scan needs the stamped generation to be the current generation ([store/hosting.rs](../../../crates/hub/src/work/jobs/store/hosting.rs) lines 85 to 95). No row lock. | The H89 claim resets the recorded version of the installation ([configuration.rs](../../../crates/hub/src/work/jobs/store/configuration.rs) line 55). | None. The machine checks the name in its list of adoptions. | The scan, then `lock_rollback_dispatch` with `FOR UPDATE` (R-886). |
| CLI | `anima application remove-plan APP --device DEVICE` (reads only), `anima containers remove APP [--volumes] [--images]`, `anima containers remove-status ID` | `anima application config APP --device DEVICE`, `anima application diff APP --device DEVICE --version V --service S --restart R` | `anima containers adopted DEVICE PROJECT up\|stop\|restart [--pull]` with a confirmation before `up`, and its status command | `anima application rollback APP` (also `anima containers back APP`), `anima application rollback-status ID` |
| MCP | `anima_application_remove_plan` (reads only), `anima_application_remove_status` | `anima_application_config`, `anima_application_diff` | `anima_adopted_apply_status` only | `anima_application_back` (write), `anima_application_back_status` |
| Client | [RemoveApplication.svelte](../../../apps/client/src/lib/hosting/removal/RemoveApplication.svelte): type the name; the receipt is compared with the reviewed device after the queue | [RecordedConfiguration.svelte](../../../apps/client/src/lib/hosting/configuration/RecordedConfiguration.svelte), [Draft.svelte](../../../apps/client/src/lib/hosting/configuration/Draft.svelte) | [AdoptedProject.svelte](../../../apps/client/src/lib/hosting/adopted/AdoptedProject.svelte): shows the recorded folder and files | [GoBack.svelte](../../../apps/client/src/lib/hosting/compose/GoBack.svelte): a review step; the receipt is compared with the reviewed device after the queue |

## 4. What binds what, from the preview to the claim

"Yes" means that a check of the Hub refuses a change of that value. "After" means that a client
compares the value only when the job exists.

| Workflow | Preview | Authority | Version | Receipt |
| --- | --- | --- | --- | --- |
| H88 removal | No. The preview is a client read with no version, and `volumeOwnership`, `bindFolders` and `imageOwnership` are `unknown` ([removal.rs](../../../crates/anima-cli/src/applications/removal.rs) lines 128 to 130). | Yes at the queue: login or browser only. Not bound to the preview. | Queue to claim: yes (the scan). Preview to queue: no; the client checks the device after. | The job ID. A lost answer leaves the client "unverified"; it reads History. No read by preview. |
| H89 settings | The local comparison names the version, and the CLI refuses another version. | Read only. | The read: yes (generation and revision in one snapshot). | None: no change exists. |
| H90 adopted | The client shows the recorded folder and files. The approval sends only the name. | Yes at the queue: no API key. | No. No adoption revision exists. | The job ID. |
| H91 rollback | The client review step shows text. The CLI has no preview. | Yes at the queue: each write credential. Not bound to the preview. | Queue to claim: yes (R-886). Preview to queue: no; the client checks the device after; the CLI checks only the application. | The job ID. |

## 5. Proposal

### 5.1 A preview receipt

The Hub issues the preview. It keeps a row and returns its ID. The approval names that ID. The
preview of a removal or a rollback pins:

- the kind (`remove` or `back`), the application ID, the device ID and the history generation;
- for a removal, the members, the route references and the flags (`volumes`, `images`) that the
  operator reviewed. An approval with other flags does not match the preview;
- the operator account and the credential that asked for the preview;
- the Hub time of the preview. The preview is good for five minutes. The five minutes are a
  detail that this record chose, the same as the open OD-HOST-99 does for the receipt of H178.
  The operator approves five minutes or names another time (OD-HOST-111).

The approval runs the check in the queue transaction, after the device lock and before the
history stamp is committed. It reads the binding again, as `lock_rollback_target` does now. The
check returns the first failed pin in the order of Section 5.4. A passed check writes the job ID
into the preview in the same transaction. The preview then has one use. A second approval of the
same preview gets the receipt of the first, never a second job. A lost answer is thus safe to send
again: the client reads the receipt by the preview ID.

The preview of a settings change (H89, R-816) also pins the H89 revision. Its approval runs the
same check and also refuses a different revision. That change needs its own K10 work type first
(T5).

### 5.2 An outcome fence

When a host item that changes Docker ends `failed` with `orphan` after a claim, the Hub marks the
installation (or the adopted project) "outcome unknown". The status of the item says "Outcome
unknown", not "Failed".

- A new removal or adopted action needs a preview that the Hub made after the end of that item.
  The operator thus looks at the machine again before the next write.
- A rollback and a settings change also need a settled Apply after the end of that item: only the
  machine knows which images it keeps after an uncertain Apply, rollback or removal.
- An agent gets no change of that installation until the mark ends.
- A settled Apply or removal, or a machine receipt for the lost item (H171 layer M), ends the mark.

The fence can only refuse. It never makes or keeps a result.

Option B of OD-HOST-112 (show "Outcome unknown" only) needs no new K1 member: a client can derive
it from `state`, `reason`, `attempt` and `claimedAt` of `job(id)`. Option A also adds the fence.

### 5.3 An adoption revision (machine owner)

The applications program writes a new opaque revision at each adoption, at the machine. The
adopted list sends it for each project. The preview pins it. The item `adopted_apply` carries it,
and the program refuses an item with a different revision with `not_adopted`. Only the machine can
make this check: the list of the Hub can be old. The Hub check of the model (the folder and files
of the stored list) is advisory only.

### 5.4 Reasons

| Order | Reason | The check |
| --- | --- | --- |
| 1 | `preview_missing` | The approval names no preview. |
| 2 | `preview_mismatch` | The preview is of a different kind, application or project, or of a device other than the device that the approval names. Or the preview of a removal shows other flags (`volumes`, `images`) than the approval asks for. |
| 3 | `preview_used` | The preview already queued a job. The real check returns that receipt. |
| 4 | `expired` | Five minutes or more passed since the preview. |
| 5 | `installation_changed` | The device or the generation of the binding at the queue is not the device or the generation of the preview. |
| 6 | `adoption_changed` | The adoption of the project is different or gone. |
| 7 | `outcome_unknown` | Section 5.2 holds the subject. |

## 6. Refusal matrix

"Today" is the Hub of this branch. "Proposed" is the model, at the queue. Each refusal leaves no
job of the kind.

| Change | Workflow | Today | Proposed | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Installation replaced on a different machine | H88 | Queued on the other machine | `installation_changed` | Preview again | `h179_model_a_removal_approval_binds_the_previewed_installation` |
| The same preview with other removal flags | H88 | — | `preview_mismatch`, also after the preview queued a job | Preview again with those flags | same test |
| The same preview again, with the same flags, after the first job left the queue | H88 | — | `preview_used` (the real check returns the first receipt) | Read the receipt | same test |
| Preview older than five minutes | H88 | — | `expired` | Preview again | same test |
| Installation replaced after the queue | H88 | The removal is never dispatched and ends `orphan` with attempt 0 | — (today is correct) | Preview again | `h179_a_removal_queued_for_one_installation_never_reaches_its_replacement` |
| Installation replaced on a different machine | H91 | Queued on the other machine | `installation_changed` | Preview again | `h179_model_a_rollback_approval_binds_the_previewed_installation` |
| Folder of the adoption changed | H90 | Queued | `adoption_changed` | Preview again | `h179_model_an_adopted_approval_binds_the_previewed_adoption` |
| Project no longer adopted | H90 | Queued; the machine refuses `not_adopted` | `adoption_changed` | Adopt at the machine, preview again | same test |
| Uncertain removal, then a rollback | H88, H91 | Queued, also from an API key; the late Done is refused (`409`) and the binding stays verified | `outcome_unknown` | A fresh removal preview, or a settled Apply | `h179_model_an_uncertain_removal_keeps_the_installation_verified` |
| Uncertain removal, then a removal from an earlier preview | H88 | — | `outcome_unknown` | Preview again; a fresh preview passes | same test |
| Uncertain rollback, then a rollback | H91 | Queued at once, also from an API key | `outcome_unknown` until a settled Apply | Apply, then preview again | `h179_model_an_uncertain_rollback_admits_a_second_rollback_today` |
| Uncertain adopted update, then an action from an earlier preview | H90 | Queued at once | `outcome_unknown`; a fresh preview passes | Preview again | `h179_model_an_uncertain_adopted_update_admits_another_update_today` |
| A removal that no machine claimed ends `orphan` (attempt 0), then a rollback | H88, H91 | Queued | Queued: the engine did nothing, so the fence holds nothing | — | `h179_model_an_unclaimed_removal_that_ends_orphan_holds_no_rollback` |
| Later Apply, reinstall, uncertain rollback | H89 | The version changes; Reconciling, then Unavailable | — (today is correct) | Read again; compare again | `h179_settings_version_follows_one_installation_and_an_uncertain_rollback_withholds_it` |
| An API key queues one rollback, then container actions, in one minute | H91 | The rollback and six container actions are queued; the seventh container action is refused | K10 Section 4: the rollback counts, so the sixth container action is refused; the rollback is claimed after login work of its class ([DEF-024](../../work-items/defects/DEF-024.md)) | Wait one minute | `h179_negative_control_a_key_rollback_is_outside_the_key_container_work_limit` |

## 7. Each workflow: command, permission, reason, retry, test

| Workflow | Exact command or tool | Permission or refusal | Structured reason | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Removal preview (today) | `anima application remove-plan APP --device DEVICE`, `anima_application_remove_plan` | Each credential that reads `containers` and `applicationRoutes` | `NOT_FOUND` when no member is observed; route read `observed`, `scope_mismatch` or `unavailable` | A read: retry freely | CLI tests of `removal.rs`; no Hub root |
| Removal approval (today) | `anima containers remove APP [--volumes] [--images]`; no MCP tool | Login or browser; else `FORBIDDEN`. `CONFLICT` "Anima did not install this application" or an equal waiting item | `CONFLICT` message | On a lost answer, read History; never send again blind (client `unverified`) | `h179_model_a_removal_approval_binds_the_previewed_installation` (today part) |
| Removal approval (proposed) | `anima containers remove APP --preview ID`; no MCP tool | As today, and the credential of the preview | Section 5.4 | Send again with the same preview ID: the same receipt | model tests of Section 6 |
| Removal status | `anima containers remove-status ID`, `anima_application_remove_status` | Each reader | `state`, `reason`; proposed: `outcome_unknown` in place of `orphan` after a claim | A read | `h179_model_an_uncertain_removal_keeps_the_installation_verified` |
| Settings read and comparison | `anima application config`, `anima application diff`, `anima_application_config`, `anima_application_diff` | R-861 | CLI `Conflict` for a version that is not current; `NotDelivered` when unavailable | Read again, compare again | `h179_settings_version_follows_one_installation_and_an_uncertain_rollback_withholds_it` and the H89 tests |
| Adopted control (today) | `anima containers adopted DEVICE PROJECT ACTION [--pull]`; no MCP tool | Login, browser or CLI token; API key `FORBIDDEN` | `VALIDATION` for `pull` without `up` or an `anima-` project; machine `not_adopted` | After `orphan`: preview again (proposed) | `h179_model_an_adopted_approval_binds_the_previewed_adoption` |
| Rollback (today) | `anima application rollback APP`, `anima_application_back` | Each write credential; `CONFLICT` without a verified installation | `CONFLICT` "Rollback requires a verified installation on this machine." or "The installation changed. Review the application again." | On a lost answer, read History | `h179_model_a_rollback_approval_binds_the_previewed_installation` (today part), H128 tests |
| Rollback (proposed) | `anima application rollback APP --device DEVICE --preview ID`, `anima_application_back` with `device_id` and `preview_id` | As today, and the credential of the preview | Section 5.4 | The same preview ID gives the same receipt | model tests of Section 6 |

A completed job never proves serving. A rollback that is `done` proves only that the machine
reported it. The health is the reported health. The data stays as the newer version left it.

## 8. Proposed contract diff (not applied, CON-001)

### 8.1 K1 (`contracts/schema.graphql`)

```graphql
# OD-HOST-111
enum ApplicationChangeKind { REMOVE BACK }
enum ApplicationChangeRefusal {
  PREVIEW_MISSING PREVIEW_MISMATCH PREVIEW_USED EXPIRED INSTALLATION_CHANGED OUTCOME_UNKNOWN
}
# PREVIEW_MISMATCH also covers a removal whose flags (volumes, images) are not the flags that the
# preview shows. The Hub checks the flags before PREVIEW_USED.
type ApplicationChangePreview {
  id: ID!
  kind: ApplicationChangeKind!
  applicationId: ID!
  deviceId: ID!
  observedAt: DateTime!
  expiresAt: DateTime!
  "The receipt: the job that the one approval queued. Null until then."
  jobId: ID
}
# Query: the same credential rules as the mutation of the kind. The generation is never returned.
#   applicationChangePreview(kind: ApplicationChangeKind!, applicationId: ID!, deviceId: ID!): ApplicationChangePreview
# Added to ApplicationRemoveInput: previewId: ID
# Added to Mutation.queueApplicationBack: previewId: ID
# A missing previewId keeps the rules of today until the release that makes it required (T2).

# OD-HOST-112
# Added to ApplicationRemoveRequest, ApplicationBackRequest and AdoptedApplyRequest:
#   outcomeUnknown: Boolean!   (true for failed/orphan after a claim)
# Option B (show only) needs no member: attempt and claimedAt of job(id) give it.

# OD-HOST-113
# Added to AdoptedApplyInput: adoption: ID   (the revision that the preview showed)
```

### 8.2 K2 (`contracts/database.md`, migration: next free number at implementation)

- A table `jobs.application_change_previews`: ID, kind, application ID, device ID, generation,
  pins of the removal flags, operator ID, credential ID, observed time, expiry and job ID (unique,
  cascade with the job). No foreign key to the binding: a removal deletes the binding, and the
  preview must still give its receipt.
- A table `jobs.application_outcome_fences`: job ID, device ID, application ID and generation or
  project, end time. A settled Apply or removal of the same subject, or a machine receipt, deletes
  it.
- The candidate SQL is the disposable fixture
  `application_changes.sql`. It is
  not a migration. Section 10 gives where it differs from this proposal.

### 8.3 K10 (`contracts/work-route.md`)

- Section 6.4.12: no new actor. The proposal changes no row of the table.
- Section 7, "The end of a container item": add "An item that a machine claimed and that ends
  with the cause `orphan` has an unknown outcome. The hub marks its installation or adopted
  project. It refuses a rollback of that installation until an apply of it is `done`, and each
  other change of it until the operator previews it again."
- Section 6.4.7 and Section 7, "The adopted list" (OD-HOST-113, machine owner):
  each project of the list has a member `revision`, new at each adoption. `adopted_apply` has the
  optional member `adoption`. The applications program refuses an item whose `adoption` is not the
  revision that it recorded, with `not_adopted`. A daemon that does not know the member refuses the
  item with `member_unknown` (Section 5), so an older machine fails closed.

### 8.4 H82 and H128 history

No change. The preview receipt reads the generation of H82. It adds no history row and no grant.

## 9. Findings

| ID | Finding | Where | Serves |
| --- | --- | --- | --- |
| F1 | The approval of a removal binds the installation of the queue, not the one that the operator reviewed. A replacement on a different machine gets the removal. | [removal.rs](../../../crates/hub/src/work/containers/graphql/removal.rs) lines 20 to 30 (no device or version input); [hosting.rs](../../../crates/hub/src/work/jobs/hosting.rs) line 90 | Predictable; H88 "compare-at-submit" |
| F2 | The approval of a rollback binds the verified generation of the queue, not the reviewed one. R-886 refuses only a change during the admission. | [hosting/back.rs](../../../crates/hub/src/work/jobs/hosting/back.rs) lines 28 to 38; [binding.rs](../../../crates/hub/src/work/jobs/store/history/binding.rs) lines 11 to 48 | Predictable; H91 "no expected-version input" |
| F3 | The client and the CLI compare the device of a receipt only after the queue. The job then exists and can run. The CLI rollback has no device option. | [GoBack.svelte](../../../apps/client/src/lib/hosting/compose/GoBack.svelte) lines 35 and 50; [RemoveApplication.svelte](../../../apps/client/src/lib/hosting/removal/RemoveApplication.svelte) lines 98 to 110; [back.rs](../../../crates/anima-cli/src/containers/apply/back.rs) line 61 | Predictable, Composable |
| F4 | An adopted action binds only the name of a project. A re-adoption with a different folder, or the end of the adoption, does not change the approval. Only the machine can check this. | [hosting/adopted.rs](../../../crates/hub/src/work/jobs/hosting/adopted.rs) lines 17 to 47; [adopted.rs](../../../crates/anima-applications-wire/src/adopted.rs) lines 21 to 27 (no revision) | Predictable; R-211, R-235 |
| F5 | An item that a machine claimed and lost ends as `failed`, `orphan`. The receipt reads (`applicationRemove`, `applicationBack`, `adoptedApply`) and the clients show the same state and reason as for an item that no machine claimed. The generic `job(id)` read ([work.graphql](../../../crates/anima-cli/src/jobs/work.graphql) lines 39 and 40; `anima job get`, `anima_job_get`) shows `attempt` 1 and `claimedAt` for the first and `attempt` 0 and no `claimedAt` for the second, but no check of the Hub uses them. After an uncertain removal the binding stays verified, and the Hub queues a rollback. The late Done gets `409 NOT_HOLDER`, so the Hub never learns the outcome. After an uncertain rollback or adopted update, the Hub admits another at once. | [lifecycle.rs](../../../crates/hub/src/work/jobs/lifecycle.rs) lines 220 to 230; [reporting.rs](../../../crates/hub/src/work/jobs/reporting.rs) lines 292 to 305; [claiming.rs](../../../crates/hub/src/work/jobs/claiming.rs) lines 217 to 220; [store.rs](../../../crates/hub/src/work/jobs/store.rs) lines 245 to 250 | Predictable; "never replay a write to learn its outcome" |
| F6 | A defect ([DEF-024](../../work-items/defects/DEF-024.md)). The queue of a rollback discards the name of the API key that `admit` returns (line 31) and writes no name (`store::insert(..., None)`, line 39). Two effects: the per-key limit (6 container items a minute and 12 not final, for one key and one machine) never counts a rollback, and the claim order (`host_api_key IS NOT NULL`) puts the rollback of a key with login work. `application_back` is a container type (K10 Section 6.4.9). R-818 approves only the right of the key to ask. The queues of a removal and an adopted action also write no name, but their GraphQL roots refuse an API key. | [hosting/back.rs](../../../crates/hub/src/work/jobs/hosting/back.rs) lines 31 and 39; [store/hosting.rs](../../../crates/hub/src/work/jobs/store/hosting.rs) lines 44 to 62 and 108; compare [enqueue.rs](../../../crates/hub/src/work/jobs/enqueue.rs) `insert_queued` | Predictable; K10 Section 4 ([work-route.md](../../../contracts/work-route.md) lines 228 to 230: an item of a login is before an item of an API key, and the limit for one API key and one machine) |
| F7 | The removal preview is not a Hub read. It joins two generic reads in the client and cannot know the generation, the volumes, the bind folders or the images. Its result cannot be bound. | [removal.rs](../../../crates/anima-cli/src/applications/removal.rs) lines 78 to 135; [api.ts](../../../apps/client/src/lib/hosting/removal/api.ts) `review` | Composable, Domain-based; H88 |
| F8 | The removal claim checks the generation in the scan, without a row lock. The rollback also locks the rows (`lock_rollback_dispatch`). No writer that this review found changes the generation between the scan and the claim save, so this is a note, not a gap. A removal that waits after a replacement ends `orphan` with attempt 0 after ten minutes. | [store/hosting.rs](../../../crates/hub/src/work/jobs/store/hosting.rs) lines 85 to 95; [hosting.rs](../../../crates/hub/src/work/jobs/hosting.rs) lines 236 to 239 | Predictable |

## 10. The model and the limits of this review

The model is a test device. It is not the proposed implementation.

- A preview is a row of `h179.previews` that the test makes from the real binding
  (`h179.preview_installation`) or the real stored adopted list (`h179.preview_adopted`). It pins
  the kind, device, application and generation, the flags of a removal, or the project and an
  MD5 of its folder and files. It does not pin the members, routes, operator or credential of
  Section 5.1.
- The approval names the preview through one row of `h179.approval`. The real mutations have no
  such member. With no row, the job is ordinary work of today, and the model does not apply. The
  real check has no such way around it once `previewId` is required (T2).
- Triggers attach the check to the real queue transactions: before the insert of the H82 stamp
  for a removal and a rollback, and after the insert of the job for an adopted action.
- The model raises an error. The Hub then answers `INTERNAL`; the tests check that code. A
  sequence keeps the index of the reason, because a sequence ignores rollback. The real check
  answers `CONFLICT` with the fixed reason.
- The time of the preview is the Hub test clock. The expiry compares it with `created_at` of the
  job, which the Hub writes from the same clock.
- The fence is a trigger on the update of a job to `failed` with `orphan` after a claim. It
  writes `h179.uncertain`. Both ways to such an end occur: the daemon claims again without the
  item (`restarted`), and the end of `limits.seconds` and five minutes (`silence`). An item that no
  machine claimed and that ends `orphan` after ten minutes (attempt 0) is not marked.
- In the removal test, the receipt is claimed before the same preview is sent again. Today the
  Hub refuses an equal removal that still waits (`CONFLICT`) before the model can answer.
- A rollback after the fence needs a settled Apply after it. The model accepts any `done` Apply of
  the application on the machine. It reads no machine receipt.
- The model takes no lock. The real check reads the binding after the device lock, as
  `lock_rollback_target` does.
- The model checks only at the queue. The claim keeps the checks of today. The machine part of
  Section 5.3 is not modelled: no applications program runs.
- One Hub runs. No older writer, restore or second Hub runs beside it.
- The devices, the daemons and the adopted lists are synthetic rows of the disposable Hub.

Delete the model tests (the tests of the module `changes` whose names have `model`), their
helpers, the fixture `application_changes.sql` and this section when T2 and T3 land with tests
of the real check. Keep the production tests
`h179_a_removal_queued_for_one_installation_never_reaches_its_replacement` and
`h179_settings_version_follows_one_installation_and_an_uncertain_rollback_withholds_it`. Invert
`h179_negative_control_a_key_rollback_is_outside_the_key_container_work_limit` when T6 lands.

## 11. Tests and commands

The tests are in
[changes.rs](../../../crates/hub/tests/it/jobs/application_apply/changes.rs) and its modules
[removal.rs](../../../crates/hub/tests/it/jobs/application_apply/changes/removal.rs),
[back.rs](../../../crates/hub/tests/it/jobs/application_apply/changes/back.rs),
`adopted.rs` and
[settings.rs](../../../crates/hub/tests/it/jobs/application_apply/changes/settings.rs), with the
fixture `application_changes.sql`.
Each test runs the real GraphQL mutations and reads, and the real K10 claim and report routes.

Each command ran in the worktree of the branch, with `DATABASE_URL` unset. Each test run got its
own disposable PostgreSQL. The machine was loaded (load average 50 to 86), so only the crate
`anima-hub` was built and tested.

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 cargo build -p anima-hub --tests` | Pass |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/h179/)' --no-fail-fast` | First run: 8 of 9 passed. The production removal test used the token of the daemon from before `token_for` gave the daemon a new token (`401 TOKEN_REFUSED`), a fault of the test. After the correction: 9 of 9 passed. |
| The same nextest command after the merge of `origin/hosted/h178-delivery-revalidation` at `170e964d7` | 9 of 9 passed |
| The same nextest command after the corrections of version 1.1 (the removal flags and the new test of an unclaimed item) | 10 of 10 passed |
| `cargo fmt -p anima-hub -- --check` | Pass, after `rustfmt --edition 2024` of the new files |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --tests -- -D warnings` | Pass |
| `bun run quality:limits`, `quality:names`, `quality:imports` | Pass |
| `bun run quality:register`, `quality:documents` | Pass |

Each guard that a test claims has a mutation. A script changed the guard in place, ran the same
nextest command, and restored the file with `git checkout -- <file>`. Each mutant failed the
named tests, and only those tests. After the last mutant, `git status` showed no change of a
mutated file. Version 1.0 ran M1 to M9 against 9 tests. Version 1.1 changed the fixture and the
removal model test, so it ran M4 to M9 again and the new M10 and M11, against 10 tests, with the
same results for M4 to M9. M1 to M3 did not run again: of their tests, only the name of one
variable and one comment changed.

| Mutant | Change | Failed tests | Failure |
| --- | --- | --- | --- |
| M1 (production) | [store/hosting.rs](../../../crates/hub/src/work/jobs/store/hosting.rs): the claim scan accepts a removal of each generation (`queued.work_type = 'application_remove' OR binding.history_generation = work.generation`) | `h179_a_removal_queued_for_one_installation_never_reaches_its_replacement` | The replacement claims the earlier removal: `200` in place of `204` |
| M2 (production) | [configuration.rs](../../../crates/hub/src/work/jobs/store/configuration.rs): the H89 claim does not reset the recorded version, the time, the services, the signer and the evidence | `h179_settings_version_follows_one_installation_and_an_uncertain_rollback_withholds_it` | The second settled Apply still shows the first declaration (`ALWAYS` in place of `NO`) |
| M3 (production, the correction of F6) | [hosting/back.rs](../../../crates/hub/src/work/jobs/hosting/back.rs): the queue keeps the key name from `admit` | `h179_negative_control_a_key_rollback_is_outside_the_key_container_work_limit` | The sixth container action is refused, because the rollback counts |
| M4 (model) | No `installation_changed` clause | `h179_model_a_removal_approval_binds_the_previewed_installation`, `h179_model_a_rollback_approval_binds_the_previewed_installation` | The approval of the replaced installation is queued |
| M5 (model) | No settled-Apply clause for a rollback after an uncertain result | `h179_model_an_uncertain_rollback_admits_a_second_rollback_today`, `h179_model_an_uncertain_removal_keeps_the_installation_verified` | The fresh rollback preview is accepted |
| M6 (model) | No `adoption_changed` clause | `h179_model_an_adopted_approval_binds_the_previewed_adoption` | The action from the earlier adoption is queued |
| M7 (model) | No `preview_used` clause | `h179_model_a_removal_approval_binds_the_previewed_installation` | A second removal from one preview is queued |
| M8 (model) | No clause for a preview from before the uncertain result | `h179_model_an_uncertain_removal_keeps_the_installation_verified`, `h179_model_an_uncertain_adopted_update_admits_another_update_today` | The earlier preview is accepted |
| M9 (model) | No `expired` clause | `h179_model_a_removal_approval_binds_the_previewed_installation` | A preview of five minutes ago is accepted |
| M10 (model, version 1.1) | No check of the removal flags in `preview_mismatch` | `h179_model_a_removal_approval_binds_the_previewed_installation` | The approval with other flags gets `preview_used` in place of `preview_mismatch` |
| M11 (model, version 1.1) | The fence also marks an item that no machine claimed (no `attempt >= 1` and no condition on the earlier state) | `h179_model_an_unclaimed_removal_that_ends_orphan_holds_no_rollback` | The rollback after the unclaimed removal is refused (`INTERNAL`, `outcome_unknown`) |

Not proved here: each machine part (Sections 5.3 and 8.3), the CLI, the MCP tools and the client
of the proposal, a second Hub or an older writer beside the model, and the other packages of the
workspace (`gates:changed` and the full gates are left to GitHub).

## 12. Proposed follow-up tasks

The coordinator gives the numbers.

| Task | Content | Needs |
| --- | --- | --- |
| T1 | Write the K1, K2 and K10 text of Section 8.1, 8.2 and the first part of 8.3 (the preview receipt and the outcome fence). Get an independent contract and security review. | OD-HOST-111, OD-HOST-112 |
| T2 | Build the preview receipt for H88 and H91 in the Hub: the read, the check in the queue transaction after the device lock, one use, the receipt by preview ID. Replace the model tests of this record. Then the CLI (`--preview`, `--device` for the rollback), the MCP tool `anima_application_back` with `device_id` and `preview_id`, and the client, in the order of CMD-030. Move the device comparison of F3 before the queue. Make `previewId` required in a later release, after the clients send it. | T1 and its ruling, machine owner (the removal preview of members, volumes and bind folders reads the machine) |
| T3 | Build the outcome fence and the `outcomeUnknown` state. | T1 and its ruling |
| T4 | Write the K10 text of the adoption revision (Section 8.3, last part) with the machine owner, then build it in the applications program, the daemon, the Hub and the clients. | OD-HOST-113, machine owner |
| T5 | Write the K10 work type and the K1 change of an H89 settings change bound to a preview with the H89 revision as its base: one sole writer, a conflict refusal, a verified reset on a later Apply or rollback (R-816). | T1, machine owner, K10 review |
| T6 | Correct F6 ([DEF-024](../../work-items/defects/DEF-024.md)): keep the name of the API key on a queued rollback, so that the per-key limit and the claim order of K10 Section 4 apply to it. Invert the negative control test. | none (a defect, no new function) |

No human check is added. Nothing in this review runs on a real machine.

## 13. Questions for the operator

The rows are in the open decisions of the plan.

- **OD-HOST-111.** Approve the preview receipt of Section 5.1 and its K1 and K2 text
  (Section 8) for the removal (H88) and the rollback (H91)? A: yes, as Section 5.1 gives it.
  B: no stored preview; the mutations get an expected `deviceId` and an opaque version of the
  installation, and the Hub refuses a different one. B binds the version but no receipt, and a lost
  answer cannot be read by its preview. C: no. Recommendation: A. The five minutes of the preview
  are a detail that this record chose, the same as the open OD-HOST-99: approve five minutes or
  name another time.
- **OD-HOST-112.** When a claimed host item that changes Docker ends `orphan`, does
  the Hub mark the installation as in Section 5.2? A: yes: show "Outcome unknown" and fence the
  subject. B: show "Outcome unknown" only, with no fence; the clients can derive it from `attempt`
  and `claimedAt` of `job(id)`, with no new K1 member. C: no change. Recommendation: A.
- **OD-HOST-113.** Does the machine record an adoption revision that each adopted
  action carries, as in Section 5.3? A: yes, with the review of the machine owner. B: the Hub
  compares only the folder and files of its stored list; this is advisory, because the list can be
  old. C: no. Recommendation: A.
