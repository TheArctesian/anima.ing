# Record: submission checks of the Catalogue plan and the Catalogue settings (H177)

| Item | Value |
| --- | --- |
| Document | A review record. It adds no requirement (PLN-010). |
| Version | 1.1 |
| Date | 2026-12-19 |
| Status | Review recorded. The contract points wait for the open decisions OD-HOST-122 and OD-HOST-123 (Section 13). Two needs of H177 are not met: no K10 reviewer and no security owner read this record. Section 9 is the reading of this session only. Version 1.1 has the corrections of the independent review (2026-12-19). |
| Task | H177 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) |
| Reviewed | Branch `hosted/h177-submission-checks` from `origin/hosted/h179-h188-reviews` at `d56bb51bf`, with `origin/dev` merged (`2d4795807`; version 1.1: `49c4d2790`, `origin/dev` at `43628e5e7`). The H73 plan and the H74 install ([plan.rs](../../../crates/anima-cli/src/catalogue/plan.rs), [install.rs](../../../crates/anima-cli/src/catalogue/install.rs), [graphql.rs](../../../crates/hub/src/work/catalogue/graphql.rs)), the H65 request ([catalogue_request.rs](../../../crates/hub/src/work/hosting/graphql/catalogue_request.rs), [approval.rs](../../../crates/hub/src/work/hosting/approval.rs)), the H75 settings in the Hub ([catalogue_overrides.rs](../../../crates/hub/src/work/hosting/catalogue_overrides.rs) and its folder, [jobs/catalogue_overrides.rs](../../../crates/hub/src/work/jobs/catalogue_overrides.rs) and its folder), the K10 work items ([overrides.rs](../../../crates/daemon-core/src/wire/work/hosting/overrides.rs)), the applications program ([catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) and [files.rs](../../../crates/anima-applications/src/work/catalogue_override/files.rs)), the CLI and MCP ([overrides/api.rs](../../../crates/anima-cli/src/catalogue/overrides/api.rs), [catalogue_overrides.rs](../../../crates/anima-cli/src/mcp/tools/devices/applications/catalogue_overrides.rs)), the client ([values.ts](../../../apps/client/src/lib/catalogue/overrides/values.ts) and the two H75 routes), [catalogue-overrides.md](../../../contracts/catalogue-overrides.md) (R-856) and K10 Section 6.4.15 |
| K10 review | Not done. Section 7.2 proposes text for catalogue-overrides.md, which K10 Section 6.4.15 names. |
| Security owner | Not read. This record is not the security review that H177 needs. |
| Language | ASD-STE100 Simplified Technical English (STE) |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It used synthetic fixtures and disposable PostgreSQL databases only.
No machine, engine, container, live `anima` CLI or live MCP server ran. The daemon is a
synthetic row and token of the test Hub. No new test is a model: each new test runs production
code. Section 10 gives the synthetic parts and the assumptions.

## 1. Result in short

- **H73 and H74: the plan binds nothing.** `anima catalogue plan` reads the recipe revision
  (`hostingRevision`) and the observed Docker ports, with read times. The direct install
  `installCatalogueEntry(entryId, deviceId, digest)` takes no revision. It queues the recipe of
  the Hub at the queue. Only the H65 request (`--request --recipe-revision`) binds the recipe
  revision and the device revision. No default install has a short-lived machine check. The
  machine checks of H60 at the apply are the only check of sockets. Question:
  OD-HOST-122.
- **H75: the Hub binds the plan to the approval.** The plan digest covers the recipe revision,
  the device revision, each change and the complete effective settings. Prepare, admission and
  approval compare it. The request is immutable. The approval names the digest and needs the
  latest passing machine check. This is the precedent of the preview receipt of OD-HOST-111:
  an immutable row, a digest that the approval names, one use (`queued_job_id`), and the first
  receipt on a replay. The H75 request lives ten minutes. OD-HOST-111 asks five minutes.
- **H75: the machine check binds only its own request.** New tests on the real K10 report
  route show that the Hub refuses a passing check whose probe or proof names a different
  request, revision, plan digest or application, a check of a request that already has an
  apply, and a check that is reported after the end of the request, the browser deadline or the
  requester credential (absolute or idle). The admission ends at the earliest of 45 seconds
  after the claim, the browser deadline and the expiry of the requester credential. Mutants
  prove each of these clauses (Section 11). One clause is not proved: "45 seconds after the
  claim is still in the future" (`$4 > $3`). Two earlier deadlines hide it: the browser
  deadline of the check is 20 seconds after the queue, thus before 45 seconds after the claim,
  and the 12-second lease of the probe ends first too. No test can reach that clause alone.
- **H75: the Hub repeats the checks at the claim, but no test can reach them.** No shipped
  recipe has reviewed override slots. Thus each claim recheck refuses at its recipe clause, and
  no Hub test reaches prepare, the check request, the approval, the apply claim, the file
  release or the lease. A negative control test pins this. Three mutants of the claim rechecks
  survive (Section 11). Follow-up H270 (T1) makes them testable.
- **H75: the applications program repeats the admission.** Before it creates a resource, it
  compares the released Compose ports with the admitted target, the admitted target and the
  admission ID with its stored proof, the file hashes, and it observes the machine again (the
  project, the port collisions, the policy generation). New and existing tests prove each
  comparison with a mutant. No daemon calls this code yet (F3). No code gives the program the
  admitted ports of an apply: `Admission::apply` takes `approved.target` from its caller, no
  caller exists, and the K10 apply item carries no port list (F2). The contract does not say
  which source gives those ports. OD-HOST-123 asks.
- **CLI and MCP refuse a changed receipt; the client checks less.** The CLI and MCP refuse a
  receipt with another port or another digest (new test, two mutants). The client compares the
  digest and the entry, the device and the revision, but not each changed value (F7).

## 2. Terms

| Term | Meaning in this record |
| --- | --- |
| Plan | The preview. For H73: the advisory `catalogue plan` read. For H75: `catalogueOverridePlan`, a Hub read with a plan digest. |
| Request | The immutable row of `hosting.catalogue_override_requests` that `prepareCatalogueOverride` writes (H75), or the H65 hosting request. |
| Machine check | The `application_admission` work item of H75, and its passing `done` report. |
| Admission | The Hub record of a passing machine check: `admission_id` and `valid_until` in `hosting.catalogue_override_checks`. |
| Proof | The local record of the applications program for one passing check. It expires 60 seconds after the start of the probe. |
| Target | The request, revision, application, device, plan digest and ordered port tuples that the program checks. |
| Substituted | A port, setting, application or digest that is not the one that the operator previewed. |
| Stale | A plan, check or approval after its deadline, or after a change of the recipe or the device. |

## 3. What exists, by workflow

| Workflow | Hub | CLI | MCP | Client |
| --- | --- | --- | --- | --- |
| H73 plan | Existing reads only: the recipe and inventory reads | `anima catalogue plan ENTRY DEVICE` | `anima_catalogue_plan` without overrides | Catalogue target plan |
| H74 direct install | `installCatalogueEntry(entryId, deviceId, digest)` | `anima catalogue install ENTRY --device DEVICE` | `anima_catalogue_install` | Catalogue install |
| H65 request | `prepareHostingRequest`, browser approval | `anima catalogue install ENTRY --device DEVICE --request [--recipe-revision REV]` | `anima_catalogue_install` with `request: true` | Hosting review page |
| H75 plan | `catalogueOverridePlan` | `anima catalogue plan ENTRY DEVICE --port SLOT=N --recipe-revision REV` | `anima_catalogue_plan` with `overrides` | Settings page |
| H75 prepare | `prepareCatalogueOverride` | `anima catalogue apply ENTRY DEVICE --request --port ... --recipe-revision REV --plan-digest D --idempotency-key K` | `anima_catalogue_apply` | Settings page |
| H75 check and approval | `checkCatalogueOverrideAdmission`, `approveCatalogueOverride` (browser only) | None (browser only) | None (browser only) | Review page |
| H75 receipt | `catalogueOverrideRequest` | `anima catalogue override-status ID` | `anima_catalogue_override_status` | Review page |
| H75 machine | K10 `application_admission`, `catalogue_override_apply` | — | — | — |

No daemon advertises the two H75 work types
([source_work/hosting.rs](../../../crates/daemon/src/runtime/source_work/hosting.rs), `available`).
The applications program has the admission and apply code with a synthetic engine only.

## 4. What binds what, from the plan to the start

### 4.1 H75

| Step | What it binds | Where | Test |
| --- | --- | --- | --- |
| Plan to prepare | The plan digest of the client is equal to the digest of a new plan of the Hub. The idempotency digest covers the proposal and the plan digest. | [catalogue_overrides.rs](../../../crates/hub/src/work/hosting/catalogue_overrides.rs) lines 150 to 165 | Not reachable (no eligible recipe); H75 test `h75_request_grant_stays_inert_and_cannot_reach_browser_roots` |
| Prepare receipt to CLI and MCP | The receipt names the entry, revision, device, each requested value as its effective value, and the same digest. | [overrides/api.rs](../../../crates/anima-cli/src/catalogue/overrides/api.rs) lines 136 and 170 to 190 | `h177_cli_and_mcp_refuse_a_receipt_for_another_port_or_plan` (C1, C2) |
| Request to machine check | The check request locks the device revision, the exact recipe and the new compile; the digest must be equal. The probe item carries the ports of that compile. | [approval.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/approval.rs) lines 104 to 131; [probe.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/approval/probe.rs) line 84 | Not reachable |
| Probe to claim | The request, revision, application, device, digest, device revision, not queued, browser deadline, requester credential, current recipe. | [placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs) lines 55 to 98 | `h177_negative_control_no_probe_is_claimed_without_an_eligible_shipped_recipe` (M0); other clauses not proved (S3) |
| Passing report to admission | The proof is equal to the probe item. The probe item names this request, revision, application, device and digest. The request has no apply and is not expired. The browser deadline and the requester credential are current. | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) lines 79 to 129 | `h177_a_passing_machine_check_binds_only_the_reviewed_request` (M1 to M4, Q1, Q2); `h177_a_machine_check_reported_after_a_deadline_gets_no_admission` (E1, E3 to E5); `$4 > $3` not proved (E2) |
| Admission lifetime | The earliest of claim + 45 s, the request expiry, the browser deadline, the credential expiry and its idle limit. | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) lines 100 to 119 | `h177_a_passing_machine_check_ends_at_its_earliest_deadline` (M5 to M7) |
| Admission to approval | The approval names the digest. It repeats the device and recipe check, takes the latest check by sequence, and needs a passing, unexpired check. One apply for each request. | [approval.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/approval.rs) lines 134 to 187; [checks.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/store/checks.rs) line 69; [review.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/store/review.rs) line 69 | Not reachable |
| Approval to apply item | The Hub compiles the files again from the request, hashes them and seals them. The item carries the request, revision, digest, application, admission ID and the two hashes. It carries no port list. | [jobs/catalogue_overrides.rs](../../../crates/hub/src/work/jobs/catalogue_overrides.rs) lines 56 to 97 | H75 test `h75_approved_apply_keeps_the_exact_h82_installation_lifetime` |
| Apply to claim, file release and lease | The approval deadline, the admission (equal ID, consumed, unexpired), the digest, the device revision, the installation generation, the credential and the current recipe. | [placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs) lines 102 to 192 (the recipe clause at line 141) | Not reachable; S1 and S2 survive |
| Apply to engine | The admitted target and admission ID equal the proof; the proof is younger than 60 s; the file hashes; the parsed Compose ports equal the target; the machine is observed again two times; the created containers have the target ports. | [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) lines 227 to 260 and 264 to 317; [files.rs](../../../crates/anima-applications/src/work/catalogue_override/files.rs) lines 12 and 62 | `h177_*` of [substitution.rs](../../../crates/anima-applications/src/work/catalogue_override/tests/substitution.rs) (W1 to W3); H75 tests (W4 to W8; W8 with the new row `ProjectCreated`) |

### 4.2 H73, H74 and H65

| Step | What it binds | Where |
| --- | --- | --- |
| H73 plan | Nothing. It shows the recipe revision and the observed ports with read times. Its text says "Install is a separate request." | [plan.rs](../../../crates/anima-cli/src/catalogue/plan.rs) line 41 |
| H74 direct install | The entry ID and the device ID. The recipe of the Hub at the queue. `--recipe-revision` needs `--request`; MCP refuses `recipeRevision` without `request`. | [graphql.rs](../../../crates/hub/src/work/catalogue/graphql.rs) lines 78 to 104; [install.rs](../../../crates/anima-cli/src/catalogue/install.rs) line 30; [catalogue_entries.rs](../../../crates/anima-cli/src/mcp/tools/devices/applications/catalogue_entries.rs) line 215 |
| H65 prepare | The recipe revision (CONFLICT "The recipe changed. Read the catalogue entry again.") and the device revision. | [catalogue_request.rs](../../../crates/hub/src/work/hosting/graphql/catalogue_request.rs) line 30 |
| H65 approval | The request revision, the recipe revision, the device revision. | [approval.rs](../../../crates/hub/src/work/hosting/approval.rs) lines 71 and 184 to 204 |
| Apply at the machine | The H60 checks of the applications program (sockets, rendered bind and volume policy, network setting). | H73 row of the plan |

The claim and file release of an H65 apply are the subject of the
[H178 record](h178-delivery-revalidation.md). This record does not repeat them.

## 5. Refusal matrix

"Today" is the code of this branch. Each refusal leaves no apply job.

| Change | Between | Today | Retry rule | Test |
| --- | --- | --- | --- | --- |
| Recipe revision changes (Hub upgrade) | H73 plan and H74 direct install | Queued with the new recipe | — (OD-HOST-122) | None; code reading |
| Recipe or device revision changes | H65 prepare and approval | CONFLICT | Prepare again | H65 tests |
| A different port or setting in the proposal | H75 plan and prepare | CONFLICT "That Catalogue override plan changed." | Plan again | Not reachable |
| The Hub answers a receipt with another port or another digest | H75 prepare and CLI or MCP | CLI exit 6 (`Conflict`), MCP `isError`: "The Hub returned a different Catalogue override binding." The refusal gives no request ID. | Do not send the write again: the Hub would give the same receipt. Read the request by its ID where one is known (`anima catalogue override-status ID`), or plan and prepare again with a new idempotency key | `h177_cli_and_mcp_refuse_a_receipt_for_another_port_or_plan` |
| Device revision or recipe changes | H75 prepare and check, or check and approval | CONFLICT "The target machine changed. Open a new plan." or "The recipe changed. Open a new plan." | Plan again | Not reachable |
| The probe names another request, revision, plan digest or application | H75 probe and its report | `400 MALFORMED`; no admission | Check again | `h177_a_passing_machine_check_binds_only_the_reviewed_request` |
| The proof names another plan digest than the probe | H75 report | `400 MALFORMED`; no admission | Check again | same test |
| The request already has an apply | H75 report | `400 MALFORMED`; no admission | Read the receipt | same test |
| Browser deadline or credential expires first | H75 admission | The admission ends at that deadline | Check again | `h177_a_passing_machine_check_ends_at_its_earliest_deadline` |
| The request, the browser deadline or the requester credential (absolute or idle) ended before the report | H75 report | `400 MALFORMED`; no admission | Plan again for an expired request; check again for a browser deadline; sign in again for a credential | `h177_a_machine_check_reported_after_a_deadline_gets_no_admission` |
| No shipped recipe with override slots | H75 probe claim | The probe is not claimed (`204`) | — | `h177_negative_control_no_probe_is_claimed_without_an_eligible_shipped_recipe` |
| The released Compose file has another port | H75 apply and engine | `file_mismatch`; nothing created | Plan again | `h177_a_released_file_with_another_port_than_the_admitted_target_is_refused` |
| The apply names another target or admission ID than the proof | H75 apply and engine | `check_expired`; nothing created (F4) | Plan again | `h177_an_approved_target_with_another_port_than_the_check_is_refused`, `h177_an_apply_that_names_another_admission_is_refused` |
| A port is in use, the project exists or the policy changed | H75 check and apply | `host_port_in_use`, `project_exists` or `policy_changed`; nothing started | Plan again | H75 tests (W4, W5, W8) |

## 6. Each workflow: command, permission, reason, retry, test

| Workflow | Exact command or tool | Permission or refusal | Structured reason | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| H73 plan | `anima catalogue plan ENTRY DEVICE [--also ...]`, `anima_catalogue_plan` | Each reader | Codes of the H176 record, Section 4.10 | A read: retry freely | CLI tests of `plan.rs` |
| H74 direct install | `anima catalogue install ENTRY --device DEVICE`, `anima_catalogue_install` | Typed refusal for a write key or agent; queue needs a Login or Browser token, else `FORBIDDEN` | `INSTALL_NOT_BUILT`, `SHELL_NEEDS_PERSON`, `GENERATED_*`; queue `CONFLICT` | Read the apply ID; never send again blind | H74 tests |
| H65 request | `anima catalogue install ENTRY --device DEVICE --request --recipe-revision REV`, `anima_catalogue_install` with `request: true` | Hosting request permission; browser TOTP approval | `CONFLICT` for a changed recipe or machine | Prepare again | H65 tests |
| H75 plan | `anima catalogue plan ENTRY DEVICE --port SLOT=N --recipe-revision REV --json`, `anima_catalogue_plan` | Login, CLI or browser; a key with `CATALOGUE_OVERRIDE_REQUEST` | `NOT_FOUND` with no eligible recipe; `CONFLICT` for another revision | A read | `h75_request_grant_stays_inert_and_cannot_reach_browser_roots` |
| H75 prepare | `anima catalogue apply ENTRY DEVICE --request --port SLOT=N --recipe-revision REV --plan-digest D --idempotency-key K --json`, `anima_catalogue_apply` | As the plan; MCP change policy | `CONFLICT` "That Catalogue override plan changed."; CLI `Conflict` for a changed receipt | After a lost answer, the same key and proposal give the first request (contract). After a changed receipt, see Section 5 | `h75_cli_and_mcp_submit_and_follow_the_same_typed_proposal`, `h177_cli_and_mcp_refuse_a_receipt_for_another_port_or_plan` |
| H75 check and approval | Review page only | Same-origin self-hosted browser of the same operator, other credential than the requester; fresh TOTP | Admission reasons of [view.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/view.rs); `CONFLICT` "The reviewed plan changed." | Check again after 10 s; plan again after a change | Not reachable |
| H75 receipt | `anima catalogue override-status ID`, `anima_catalogue_override_status` | Requester credential | State, blocker, admission, outcome | A read | H75 CLI test |
| H75 machine check | K10 claim and report, `application_admission` | Current K8 credential, signed report | `400 MALFORMED` for an unbound proof | Check again | Section 11 |
| H75 apply | K10 claim, file release, report, `catalogue_override_apply` | Current K8 credential and enrollment | Causes of [results.rs](../../../crates/hub/src/work/jobs/results.rs) line 116 and after | Plan again; the apply has no second attempt | Section 11 |

A completed apply never proves serving. Health is the reported health.

## 7. Contract

### 7.1 Accepted contract (R-856, catalogue-overrides.md)

The accepted text already gives each binding of Section 4.1. The points that this review read
most closely:

- "The admission payload carries version, request ID and revision, plan digest, application
  ID and ordered port tuples with service, target port and published port. No environment or
  volume value is sent." The machine check covers the ports. The settings are bound by the
  digest and by the hash of the environment file.
- The Hub expires the admission "at the earlier of the request and credential deadlines and 45
  seconds after Hub claim". The code also uses the browser deadline of the check
  (`enqueued_until`). That is shorter or equal, so it is consistent, but the text does not name
  it.
- "Apply carries the exact request/revision, SHA-256 plan digest, application and admission
  IDs, approved Compose/environment hashes" and "the local applications program verifies the
  one unspent generation-bound proof, file hashes, final form and exact admitted projection".
  The item has no port list. The text does not say which source gives the program the
  admitted ports of an apply: the released Compose file (the final form), or the stored proof,
  which holds the ports of the probe item. No code decides it yet (F2). OD-HOST-123, part b,
  asks.

### 7.2 Proposed contract diff (not applied, CON-001)

The text goes into [catalogue-overrides.md](../../../contracts/catalogue-overrides.md),
Section "Admission, approval and worker recheck". It waits for OD-HOST-123 and for the K10
review.

**Part a: two built rules.** These sentences write the behaviour of the Hub that the tests of
Section 11 prove. They add no new check.

After "The Hub accepts only that paired holder and attempt.", add:

> The Hub accepts the admission only when the proof is equal to the request ID, revision,
> plan digest and application of the probe item, and the request of that probe has the same
> device, revision, application and plan digest, has no apply job and is not expired, and the
> browser deadline of the check and the requester credential are current. It refuses each
> other passing report as malformed and records no admission.

Replace "The Hub expires it at the earlier of the request and credential deadlines and 45
seconds after Hub claim." with:

> The Hub expires it at the earliest of the request deadline, the browser deadline of the
> check, the absolute and idle deadlines of the requester credential, and 45 seconds after Hub
> claim.

**Part b: the port source of an apply. This is not built.** `Admission::apply` takes
`approved.target` from its caller, and no caller exists (F2, F3). Each option has its own
text, after "Before any mutation, the local applications program verifies ... exact admitted
projection":

- Option b1, the released Compose file:

  > The program reads the admitted projection of an apply from the ports of the released
  > final Compose form, and it compares the request, revision, application, device, plan
  > digest, admission ID and that projection with the stored proof.

  A changed port of the file then gives the cause `check_expired` (F4).

- Option b2, the stored proof:

  > The program takes the admitted projection of an apply from its stored proof, which holds
  > the ports of the probe item. It compares the request, revision, application, device, plan
  > digest and admission ID of the item with the proof, and the ports of the released final
  > Compose form with that projection.

  A changed port of the file then gives the cause `file_mismatch`
  (`h177_a_released_file_with_another_port_than_the_admitted_target_is_refused`).

In both options the program keeps the two comparisons of F2, and one of them is then always
true. No option changes the K10 work items.

### 7.3 Proposed K1 diff for H74 (not applied, CON-001)

Only for option A of OD-HOST-122:

```graphql
installCatalogueEntry(entryId: String!, deviceId: ID!, digest: String, recipeRevision: String): CatalogueInstall!
```

Add to its description: "When recipeRevision is given and it is not the current
`hostingRevision` of the entry, CONFLICT: the recipe changed; read the entry again. A refusal
keeps nothing."

No K2 change and no migration is proposed.

## 8. Findings

| ID | Finding | Where | Serves |
| --- | --- | --- | --- |
| F1 | No shipped recipe has reviewed override slots, so `plan::exact` gives `NOT_FOUND` and `is_current` is false for each recipe. Each H75 Hub step after the plan read is unreachable in a Hub test: prepare, check request, approval, probe claim, apply claim, file release and lease. The claim rechecks have three surviving mutants (S1 to S3). HT-416 names "a disposable Hub and the synthetic Relay recipe", but that recipe is only in the client gallery ([overrides.gallery.ts](../../../apps/client/browser/gallery/hosting/catalogue-install/overrides.gallery.ts)); no Hub build holds it. | [plan.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/plan.rs) lines 168 to 186; [placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs) lines 96 (probe claim), 141 (apply claim) and 192 (lease) | Predictable (a guard with no test can break with no signal); R-856 "Each actual recipe and machine profile needs independent enablement evidence" |
| F2 | No code gives the program the admitted ports of an apply. The K10 apply item has no port list, `Admission::apply` takes `approved.target` from its caller, and no caller exists. The program compares the ports of the file with `approved.target`, and `approved.target` with the proof. Whichever source fills `approved.target`, one of the two comparisons is then always true. The tests of this record give each source. The choice is part b of OD-HOST-123. | [overrides.rs](../../../crates/daemon-core/src/wire/work/hosting/overrides.rs) lines 53 to 66; [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) lines 56 to 63 and 235 to 242; [files.rs](../../../crates/anima-applications/src/work/catalogue_override/files.rs) line 62 | Composable; contract "final form and exact admitted projection" |
| F3 | No daemon advertises `application_admission` or `catalogue_override_apply`. The worker recheck runs only with the synthetic engine of the tests. | [source_work/hosting.rs](../../../crates/daemon/src/runtime/source_work/hosting.rs) `available` | R-856 (disposable implementation) |
| F4 | A target or admission ID of the apply that is not equal to the proof gives the cause `check_expired`. The operator reads "the check expired", but the cause is a substitution. The start does not occur, so this is a note on the cause name only. This record proposes no new cause. Option b2 of OD-HOST-123 reports a changed file port as `file_mismatch`. | [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) lines 233 to 242 | Predictable (names tell the truth) |
| F5 | The H74 direct install binds no recipe revision, no device revision and no machine observation of the H73 plan. The H65 request binds the recipe and device revisions. No default install has a short-lived machine check. | [graphql.rs](../../../crates/hub/src/work/catalogue/graphql.rs) lines 78 to 104; [install.rs](../../../crates/anima-cli/src/catalogue/install.rs) line 30 | H73 "Recheck on submit" |
| F6 | The Hub never compares the ports of the probe item with the ports of the sealed Compose file of the apply. It compiles both from the same immutable request, so they are equal while the compile is deterministic. `admit` does not check the device revision or the recipe; the approval does. | [probe.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/approval/probe.rs) line 84; [jobs/catalogue_overrides.rs](../../../crates/hub/src/work/jobs/catalogue_overrides.rs) line 62; [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) lines 100 to 112 | Predictable |
| F7 | The client checks less of a prepare receipt than the CLI. `exactPlan` compares the entry, device, revision and the form of the digest, and the page compares the digest. It does not compare each requested value with the effective value, as the CLI `plan_matches` does. The Hub is the authority, so this is a parity note. | [values.ts](../../../apps/client/src/lib/catalogue/overrides/values.ts) lines 35 to 38; [overrides/api.rs](../../../crates/anima-cli/src/catalogue/overrides/api.rs) lines 170 to 190 | Predictable; contract "the same typed proposal" |
| F8 | The device revision is `devices.devices.updated_at`. A new enrollment of the same device does not change it. The H178 record and OD-HOST-102 hold this gap; H75 file release also needs the current enrollment. | [devices/store.rs](../../../crates/hub/src/fleet/devices/store.rs) `update_device`; [application_apply.rs](../../../crates/hub/src/work/jobs/application_apply.rs) lines 279 to 287 | Refer to OD-HOST-102 |
| F9 | The review page shows the stored projection of the request, not a new compile. Only a writer of the database can change it, and the approval compiles again and compares the digest. | [view.rs](../../../crates/hub/src/work/hosting/catalogue_overrides/view.rs) line 165 | Note |

No finding breaks an accepted requirement, so this record adds no defect.

## 9. Security reading (not the owner review)

- **Authority.** Plan and prepare need a write credential of the operator; an API key needs
  `CATALOGUE_OVERRIDE_REQUEST`. The check and the approval need a same-origin self-hosted
  browser credential that is not the requester credential, and a fresh TOTP for the approval.
  CLI and MCP have no check or approval.
- **Replay.** The idempotency key returns the first request. The approval of a queued request
  returns the receipt only to the same approver. The Hub accepts only the first final report of
  a probe, and only one admission for each check (`c.admission_id is null`).
- **Cross-binding.** The admission binds the device (`c.device_id`, `r.device_id`), the request
  (`c.request_id`), the revision, the application and the digest. The new tests prove the
  request, revision, digest, application and "no apply yet" clauses, and the clauses of the
  request expiry, the browser deadline and the requester credential. The device clauses are
  not mutation-tested.
- **Lifetime.** The admission cannot outlive the requester credential, the browser deadline or
  45 seconds after the claim. The approval ends at the end of the admission or before it, and
  the apply claim needs both to be current. The local proof expires after 60 seconds.
- **What the machine sees.** The probe carries ports and IDs only. No environment value
  reaches the probe. Files reach the machine only through the one-use sealed file release.
- **Open for the security owner.** F1 (unreachable guards), F2 and F3 (the daemon wiring of the
  program), F6 (no Hub comparison of probe ports and file ports), F8 (enrollment), and the
  trust of a signed report before W7 is complete.

## 10. Synthetic parts and the limits of this review

- **Hub rows.** The request, check and probe rows are written by
  [fixture.rs](../../../crates/hub/tests/it/jobs/catalogue_custody/fixture.rs), because no
  GraphQL root can prepare a request on this tree (F1). The rows have the shape of migrations
  1127 and 1128. The recipe revision is `disposable`. The report and claim routes, the signing
  of the daemon and the SQL of the Hub are production code. When H270 lands, start the tests from
  `prepareCatalogueOverride` (H270) and remove the row inserts.
- **Approval.** The test "the request already has an apply" writes the four approval columns of
  the request directly, as `bind_apply` would. It does not run the approval.
- **Applications program.** [substitution.rs](../../../crates/anima-applications/src/work/catalogue_override/tests/substitution.rs)
  runs the production module with the synthetic engine of
  [fixture.rs](../../../crates/anima-applications/src/work/catalogue_override/tests/fixture.rs).
  Assumption: the daemon gives the program an `Approved` value whose target comes from either
  the proof or the released Compose file (F2; options b2 and b1 of OD-HOST-123). Each test
  gives one of the two. The synthetic engine reports an existing project only for the new
  table row `ProjectCreated`, after the check (W8). When H271 lands, add daemon tests of the
  same substitutions; keep these tests while the module exists.
- **CLI and MCP.** The CLI binary and the stdio MCP server are production code. The Hub is the
  fake Hub of the test kit.
- **Not proved:** each H75 Hub step that F1 makes unreachable; the claim recheck clauses S1 to
  S3; these clauses of the admission (`admit`): `$4 > $3` (E2: the browser deadline, 20 seconds
  after the queue, and the 12-second lease both end before 45 seconds after the claim, so no
  report reaches it), the device clauses
  (`c.device_id = $6`, `r.device_id = $6`), `c.admission_id is null`, and the scope and kind
  clauses of the requester credential; the MCP half of the receipt test under C1 and C2; the
  client (code reading only); a real daemon, engine or machine; the other packages of the
  workspace (left to GitHub).

## 11. Tests and commands

New tests:

- [admission.rs](../../../crates/hub/tests/it/jobs/catalogue_custody/admission.rs):
  `h177_a_passing_machine_check_binds_only_the_reviewed_request`,
  `h177_a_passing_machine_check_ends_at_its_earliest_deadline`,
  `h177_a_machine_check_reported_after_a_deadline_gets_no_admission` (version 1.1),
  `h177_negative_control_no_probe_is_claimed_without_an_eligible_shipped_recipe`. Version 1.1
  adds the cases "another request" and "another revision" to the first test. The fixture gets
  the helper `probe_in` (the existing `probe` now calls it) and the `finishing` state.
- [substitution.rs](../../../crates/anima-applications/src/work/catalogue_override/tests/substitution.rs):
  `h177_a_released_file_with_another_port_than_the_admitted_target_is_refused`,
  `h177_an_approved_target_with_another_port_than_the_check_is_refused`,
  `h177_an_apply_that_names_another_admission_is_refused`.
- [receipt.rs](../../../crates/anima-cli/tests/it/catalogue/overrides/receipt.rs):
  `h177_cli_and_mcp_refuse_a_receipt_for_another_port_or_plan`.
- Version 1.1: one new row `ProjectCreated` in the existing table test
  `h75_disposable_launch_does_not_start_on_unconfirmed_identity_or_retry_ambiguous_effects`
  of [tests.rs](../../../crates/anima-applications/src/work/catalogue_override/tests.rs). The
  synthetic engine reports the project of the application after the check.

Each command ran in the worktree of the branch with `DATABASE_URL` unset. The applications
program and the CLI used their own target folders inside the worktree (`target/h177-apps`,
`target/h177-cli`), so that their builds did not wait for the Hub mutants.

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 cargo build -p anima-hub --tests` | Pass |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/h177/)' --no-fail-fast` | 3 of 3 passed |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub -E 'test(/h75\|h177/)' --no-fail-fast` | 11 of 11 passed (the H75 Hub tests and the new tests) |
| `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=target/h177-apps cargo nextest run -p anima-applications -E 'test(/h75\|h177/)' --no-fail-fast` | 7 of 7 passed |
| `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=target/h177-cli cargo nextest run -p anima-cli --test it -E 'test(/h75_cli\|h177/)' --no-fail-fast` | 2 of 2 passed |
| `cargo fmt -p anima-hub -p anima-applications -p anima-cli -- --check` | Pass, after `rustfmt --edition 2024` of the new files |
| `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=target/h177-apps cargo clippy -p anima-applications --tests -- -D warnings` | First run: 3 errors (`assert_is_empty` in the new tests). After the correction to `assert_eq!(engine.started_ids, [] as [String; 0])`, as the neighbouring tests do: pass, and 7 of 7 tests passed again |
| `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=target/h177-cli cargo clippy -p anima-cli --tests -- -D warnings` | Pass |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --tests -- -D warnings` | Pass |
| The Hub nextest command with `test(/h75\|h177/)` again, after the fixture correction | 11 of 11 passed |
| `bun run quality:limits`, `quality:names`, `quality:imports` | Pass |
| `bun run quality:register`, `quality:documents` | Pass |
| `bun run quality:baseline -- --base origin/hosted/h179-h188-reviews` | Pass |
| `gates:changed` and the full gates | Not run here: the whole test suites of the three crates are left to GitHub |
| Version 1.1, after `git merge --no-edit origin/dev` at `43628e5e7`: the Hub nextest command with `test(/h75\|h177/)` | 12 of 12 passed (one new test) |
| Version 1.1: `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=target/h177-apps cargo nextest run -p anima-applications -E 'test(/h75\|h177/)' --no-fail-fast` and its Clippy command | 7 of 7 passed; Clippy pass |
| Version 1.1: `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=target/h177-cli cargo nextest run -p anima-cli --test it -E 'test(/h75\|h177/)' --no-fail-fast` and `cargo clippy -p anima-cli --tests -- -D warnings` | 3 of 3 passed; Clippy pass |
| Version 1.1: `cargo fmt -p anima-hub -p anima-applications -p anima-cli -- --check` | Pass, after `rustfmt --edition 2024` of the changed files |
| Version 1.1: `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --tests -- -D warnings`, then the Hub nextest command again | Clippy pass; 12 of 12 passed |
| Version 1.1: `bun run quality:register`, `quality:documents`, `quality:limits`, `quality:names`, `quality:imports` | Pass. The operator queue lists OD-HOST-122 and OD-HOST-123 |

Each guard that this record claims has a mutation. A script changed the guard in place, ran the
command of its crate, and restored the file with `git checkout -- <file>`. After the last mutant,
`git status` showed no change of a mutated file.

| Mutant | Change | Failed tests | Failure |
| --- | --- | --- | --- |
| M1 | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 109: no `r.intent->>'digest' = $10` | `h177_a_passing_machine_check_binds_only_the_reviewed_request` | The probe with another plan digest gets an admission |
| M2 | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 108: no `r.application_id = $9` | `h177_a_passing_machine_check_binds_only_the_reviewed_request` | The probe with another application gets an admission |
| M3 | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 97: no `!proof.matches(&input)` | `h177_a_passing_machine_check_binds_only_the_reviewed_request` | The proof with another plan digest than its probe gets an admission |
| M4 | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 108: no `r.queued_job_id is null` | `h177_a_passing_machine_check_binds_only_the_reviewed_request` | The check of a request with an apply gets an admission |
| M5 | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 103: no `c.enqueued_until` in `least` | `h177_a_passing_machine_check_ends_at_its_earliest_deadline` | The admission ends 45 s after the claim, after the browser deadline of 15 s |
| M6 | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 103: no `t.expires_at` in `least` | `h177_a_passing_machine_check_ends_at_its_earliest_deadline` | The admission ends after the expiry of the requester credential |
| M7 | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 119: 60 s in place of 45 s after the claim | `h177_a_passing_machine_check_ends_at_its_earliest_deadline` | The admission ends 60 s after the claim |
| M0 | [placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs) line 96: no `current_recipe` (each recipe is current) | `h177_negative_control_no_probe_is_claimed_without_an_eligible_shipped_recipe` | The probe is claimed: the recipe clause is the only clause that refuses it, so the control does not pass for a different reason |
| S1 (survived) | [placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs) line 122: the apply claim without the device revision | None of the 11 H75 and H177 Hub tests | Not proved (F1, H270) |
| S2 (survived) | [placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs) line 123: the apply claim without `c.admission_id = $8` | None of the 11 H75 and H177 Hub tests | Not proved (F1, H270) |
| S3 (survived) | [placement.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/placement.rs) line 78: the probe claim without the device revision | None of the 11 H75 and H177 Hub tests | Not proved (F1, H270) |
| W1 | [files.rs](../../../crates/anima-applications/src/work/catalogue_override/files.rs) line 62: no comparison of the file ports with the target | `h177_a_released_file_with_another_port_than_the_admitted_target_is_refused` | The file with port 41002 reaches the engine |
| W2 | [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) line 237: no `proof.target == approved.target` | `h177_an_approved_target_with_another_port_than_the_check_is_refused` | The apply with port 41002 reaches the engine |
| W3 | [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) line 238: no `proof.admission_id == approved.admission_id` | `h177_an_apply_that_names_another_admission_is_refused` | The apply with another admission ID reaches the engine |
| W4 | [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) line 290: no port collision check | `h75_disposable_launch_does_not_start_on_unconfirmed_identity_or_retry_ambiguous_effects` (existing) | A collision is not refused |
| W5 | [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) line 277: no comparison of the policy generation | `h75_disposable_launch_does_not_start_on_unconfirmed_identity_or_retry_ambiguous_effects` (existing) | A changed generation is not refused |
| W6 | [files.rs](../../../crates/anima-applications/src/work/catalogue_override/files.rs) line 12: no comparison of the environment hash | `h75_disposable_recheck_refuses_changed_files_and_stale_probe` (existing) | A changed environment file is not refused |
| W7 | [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) line 313: no comparison of the created ports with the target | `h75_disposable_launch_does_not_start_on_unconfirmed_identity_or_retry_ambiguous_effects` (existing) | A container with another port is started |
| Q1 (version 1.1) | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 107: `c.request_id = $7` becomes `$7::uuid is not null` | `h177_a_passing_machine_check_binds_only_the_reviewed_request` | The probe that names another request gets an admission |
| Q2 (version 1.1) | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 107: `r.revision = $8` becomes `$8::int4 is not null` | `h177_a_passing_machine_check_binds_only_the_reviewed_request` | The probe that names revision 2 gets an admission |
| E1 (version 1.1) | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 109: no `r.expires_at > $3` | `h177_a_machine_check_reported_after_a_deadline_gets_no_admission` | The check of an expired request gets an admission |
| E2 (version 1.1, survived) | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 109: no `$4 > $3` | None of the 4 H177 Hub tests | Not proved: the browser deadline (20 seconds after the queue) and the 12-second lease end before 45 seconds after the claim, so no report reaches the clause alone |
| E3 (version 1.1) | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 110: no `c.enqueued_until > $3` | `h177_a_machine_check_reported_after_a_deadline_gets_no_admission` | The check reported after its browser deadline gets an admission |
| E4 (version 1.1) | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 111: no absolute expiry clause of the requester credential | `h177_a_machine_check_reported_after_a_deadline_gets_no_admission` | The check of an expired requester gets an admission |
| E5 (version 1.1) | [reports.rs](../../../crates/hub/src/work/jobs/catalogue_overrides/reports.rs) line 112: no idle clause of the requester credential | `h177_a_machine_check_reported_after_a_deadline_gets_no_admission` | The check of an idle requester gets an admission |
| W8 (version 1.1) | [catalogue_override.rs](../../../crates/anima-applications/src/work/catalogue_override.rs) line 284: `if !inventory.project_absent && false` | `h75_disposable_launch_does_not_start_on_unconfirmed_identity_or_retry_ambiguous_effects` (its new row `ProjectCreated`) | A project that exists after the check is not refused. Before the new row, the independent review found that this mutant survived |
| C1 | [overrides/api.rs](../../../crates/anima-cli/src/catalogue/overrides/api.rs) line 136: no `plan_matches` | `h177_cli_and_mcp_refuse_a_receipt_for_another_port_or_plan` | The CLI exits 0 and prints the receipt with port 41002 |
| C2 | [overrides/api.rs](../../../crates/anima-cli/src/catalogue/overrides/api.rs) line 136: no comparison of the receipt digest | `h177_cli_and_mcp_refuse_a_receipt_for_another_port_or_plan` | The CLI exits 0 and prints the receipt with the other digest |

Notes on the mutants:

- The Hub mutants M1 to M7 and M0 ran the command
  `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/h177/)' --no-fail-fast`
  on version 1.0 of the tests; Q1, Q2 and E1 to E5 ran the same command on version 1.1, which
  adds cases and one test and makes `probe` call `probe_in`;
  S1 to S3 ran `-E 'test(/h75\|h177/)'` over each test binary of `anima-hub`. Each killed
  mutant failed only its named test.
- The first mutants W2 to W5 replaced a comparison with `true` or `false`. The compiler then
  refused the code (a value that nothing reads, `-D warnings`), so these runs proved nothing.
  The later runs kept each comparison and joined `|| true` or `&& false`; the second W4 also
  did not compile, so its third run has no brackets. The table gives the later runs.
- C1 and C2 fail at the CLI half of the test, so the MCP half did not run under the mutants.
  The MCP tool calls the same function `api::prepare`
  ([catalogue_overrides.rs](../../../crates/anima-cli/src/mcp/tools/devices/applications/catalogue_overrides.rs)
  line 84), but the MCP refusal itself is proved only by the passing test.
- After the mutants, two corrections of the tests changed no behaviour: the three
  `assert!(engine.started_ids.is_empty())` became `assert_eq!(engine.started_ids, [] as [String; 0])`
  (Clippy), and the fields `application` and `digest` of the Hub fixture became private again.
  The tests passed again after each.

## 12. Proposed follow-up tasks

The coordinator gave the numbers. The rows are in the task table of the plan. No existing row
owns T1, T2, T3 or T5. H73 owns T4: its "Recheck on submit" is the open part of that task, so
T4 has no row of its own (PLN-016), and H273 is not used.

| Task | Row | Content | Needs |
| --- | --- | --- | --- |
| T1 | H270 | A synthetic override recipe with reviewed override slots, compiled only under `cfg(any(test, feature = "test-support"))`, so that Hub tests run prepare, check, approval, probe claim, apply claim, file release and lease from GraphQL and K10. Add tests that kill S1 to S3 and test the admission clauses of Section 10 that are not proved, and start the tests of `admission.rs` from `prepareCatalogueOverride`. No installed Hub lists the recipe: the Hub image is never built with `test-support` (the deploy test [compose-hub.test.ts](../../../deploy/test/compose-hub.test.ts) line 219 refuses it), so only a Hub that a test or a developer builds with that feature lists it. The per-recipe enablement of R-856 stays as it is: no shipped recipe gets slots. | R-856 (disposable fixtures); security owner |
| T2 | H271 | The daemon wiring of H75: advertise the two types only on a supported profile, make `Approved` from the K10 item and the port source that OD-HOST-123 part b chooses, keep both comparisons of F2, and test the substitutions of Section 5 through the daemon. | OD-HOST-123; H270; machine owner; security owner; enablement evidence for each recipe and machine profile (R-856, H37) |
| T3 | H272 | Write the text of Section 7.2, as OD-HOST-123 decides it, into catalogue-overrides.md, which K10 Section 6.4.15 names. | OD-HOST-123; the K10 review |
| T4 | H73 | Option A of OD-HOST-122: the optional `recipeRevision` of `installCatalogueEntry` in the Hub, then the CLI (`--recipe-revision` without `--request`), the MCP tool and the client, in the order of CMD-030. | OD-HOST-122 (already in the Needs of H73); CMD-030 |
| T5 | H274 | Compare each requested value of a prepare receipt with its effective value in the client, as the CLI does (F7). Add a client test. | None (no new function) |

No human check is added. No shipped recipe has override slots and no daemon advertises the
types, so no person can run these paths. HT-416 stays Open.

## 13. Questions for the operator

The rows are in the open decisions of the plan.

- **OD-HOST-122.** Does the direct default install bind the recipe revision that its H73 plan
  read? A: an optional `recipeRevision` on `installCatalogueEntry` (Section 7.3); B: no
  change, and the H65 request stays the only bound path; C: a machine check and a browser
  approval for each default install, as H75. Recommendation: A.
- **OD-HOST-123.** Part a: do you approve the two built rules of Section 7.2 as an amendment
  of catalogue-overrides.md? A: yes; B: yes, without the browser deadline; C: no.
  Recommendation: A. Part b: which source gives the applications program the admitted ports
  of an apply? b1: the released Compose file; b2: the stored proof (the ports of the probe
  item). Recommendation: b2.
