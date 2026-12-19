# Record: H173 review of the manual wildcard and hostname draft

| Item | Value |
| --- | --- |
| Document | H173 review of the manual wildcard path (H115–H117) and the hostname draft of H118 and H119 |
| Version | 1.1 |
| Date | 2026-12-18 |
| Status | Review complete with disposable tests only. The proposed contract below is not approved (CON-001). OD-HOST-89 to OD-HOST-94 in the plan hold H118 and H119. Version 1.1 applies the independent review: one operator account, the H116 receipt in the snapshot, and tests for the rows that had none. |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Kind | Record. It adds no requirement (PLN-010). |

## Scope and approval

The task is H173 in the [hosted applications plan](../../plans/hosted-applications-plan.md#what-to-build-next).
The handoff bullets "H173 and H184", "H118–H121" and "Hold each canonical hostname" in
[Routes and wildcard automation](../../plans/hosted-applications-plan.md#routes-and-wildcard-automation)
give the cases. [R-906](../../rulings.md#r-906--self-hosted-build-and-staging-safeguards) permits review
and restricted development after review. [R-907](../../rulings.md#r-907--keep-the-applied-commit-unavailable-when-continuity-is-uncertain)
keeps a result unavailable when continuity is uncertain. This review recommends the same rule for a
hostname hold.

This review did not do these things: provider calls, DNS reads or changes, real keys, real enrollment,
serving, new grants, migrations, or changes through the live `anima` command or MCP server. All tests use
disposable PostgreSQL databases, synthetic keys and synthetic DNS observations.

## What exists at the baseline

The baseline is `ba08c95e1` on `dev`.

- **H115** ([contract](../../../contracts/hosting-requests.md#h115-domain-connection)). A key with
  `HOSTING_DOMAIN_REQUEST` prepares a manual connection. A separate signed-in browser selects the zone.
  The state is `PENDING_DNS_PROOF`. Cloudflare is unavailable.
- **H116** ([contract](../../../contracts/hosting-requests.md#h116-manual-ingress-guidance)). The key
  prepares manual ingress guidance. The browser confirms one revision and its digest.
- **H117** ([contract](../../../contracts/hosting-requests.md#h117-manual-wildcard-preview-revision-1)).
  `hostingDomainWildcardPreview` returns the desired `*.zone` record for the exact current ingress
  revision. The action is always `PREVIEW_ONLY`. Ownership evidence is `PENDING`. All other evidence is
  `UNKNOWN`. No root can apply, approve or retry a DNS change.
- **H109** ([contract](../../../contracts/hosting-route-requests.md)). A pending private route request
  holds no hostname. Approval admits one route. Only the unique constraint on `routes.route.name`
  excludes a second route with the same name.
- **H111** ([contract](../../../contracts/hosting-route-check.md)). One approved check makes one synthetic
  or real DNS read for one route and one proof generation.

## Findings

1. **Zones are not exclusive across connections.** No constraint or check stops two keys from
   selecting the same zone or two zones that overlap. In the tests, one key confirms `example.test`
   and a second key confirms `apps.example.test`. Each key reads its own H117 preview,
   `*.example.test` and `*.apps.example.test`. Both wildcards cover `git.apps.example.test`. Nothing
   holds a hostname before route admission. The handoff asks for one hold across keys, connections and
   overlapping zones. OD-HOST-93 asks how to treat the overlap.
2. **The zone list hides duplicate connections.** `hostingDomainZones` uses `distinct on (zone)` in
   [the domain store](../../../crates/hub/src/work/domains/store.rs). Two connections for one zone show
   as one zone. A caller cannot see which connection owns a name. This review recommends that a draft
   refuses a name below more than one current connection. This finding comes from the source. No test
   pins it.
3. **The preview digest does not identify a receipt.** The H117 digest covers the connection, the
   revision number, the guidance digest, the owner and the target. It does not cover the H116 receipt
   ID. After a restore of the ingress records, the Hub refuses revision 2 with `CONFLICT` and accepts
   revision 1. The browser then confirms a new revision 2 with a new receipt ID. The preview of the new
   revision 2 is identical to the preview of the old revision 2. A revision number and a preview digest
   are not rollback resistant. This agrees with the handoff: the preview digest cannot authorize a change.
   It agrees with the H117 contract, and no root uses the digest as authority today, so it is no
   defect now. It is a hazard for H118. For this reason the proposed snapshot also binds the H116 receipt ID.
4. **The H109 wait is ambiguous after removal.** The H109 view returns `waitsFor: null` when the route
   is missing or does not match the receipt ([view](../../../crates/hub/src/work/hosting/graphql/route_requests/view.rs)).
   It also returns `null` when nothing waits. The state stays `REGISTERED`. This review recommends that
   H119 and H120 do not read `null` as ready. This finding comes from the source.
5. **The route name rules are necessary but not sufficient.** `RouteName` refuses the Hub name, the cookie
   domains, a `*`, an underscore label, an address and a name with fewer than two labels. It accepts the
   zone apex and a name two or more labels below the wildcard. A wildcard does not cover the apex. A
   certificate wildcard covers one label only (RFC 6125). An explicit record, or a name below the
   requested name, stops wildcard synthesis for that name (RFC 4592). This review recommends these checks
   in addition to `RouteName`. OD-HOST-91 asks about the depth.
6. **The restore counterexamples occur for a hold in the database.** The
   [candidate tests](#counterexample-reproductions) show each case of the handoff on a model. In the
   model, a witness outside both stores and a snapshot that binds the H116 receipt prevent each case.
7. **Two machines stay separate.** One H111 observation proves only its own route. The other machine's
   route keeps its proof state, its H109 receipt and its blocker. The removal of the observed route keeps
   the other. The test makes one observation only: the second route is seeded, and it is never approved or
   observed. "One wildcard" here means one H111 namespace, `apps.example.net`. No H117 connection or
   wildcard preview takes part.

## Counterexample reproductions

Most of these tests exercise a model of the proposed hold, not Hub code. The model is in
[ledger.rs](../../../crates/hub/tests/it/browser/hosting_domains/ingress/wildcard/ledger.rs) and
[recovery.rs](../../../crates/hub/tests/it/browser/hosting_domains/ingress/wildcard/recovery.rs). The
disposable schema is [hostname_holds.sql](../../../crates/hub/tests/fixtures/hostname_holds.sql). It has
three schemas. The receipts schema and the recovery schema (holds) are the two stores. The witness
schema stands for evidence outside both stores. A test restores one or both stores. It never restores
the witness. The keys, the connections, the overlapping zones, the ingress revisions with their H116
receipts, the previews and the revocation are real Hub calls. The model takes the canonical name from the real `RouteName`. Delete the model tests when the
tests of a real hostname hold land.

The model writes in this order: the witness intent, the hold, the receipt, the witness seal. An attempt
is uncertain when its witness entry is not sealed, or when its hold or receipt is missing from a store.

### Assumptions of the model

- One writer at a time. No live writer runs during a restore, and no two drafts run at the same time.
- A restore replaces one whole store with an older copy of the same store. It never mixes rows.
- The witness is append-only and is never restored. Its write is durable before the store writes.
  Its sequence only increases.
- Each step is one statement. An interruption stops after a whole step, never inside a step.
- The requester credential is the row in `access.api_tokens`. A revocation deletes that row. A draft of a
  revoked requester gets only `UNAUTHENTICATED`, as a revoked key gets from the Hub.
- A Hub has exactly one operator account (OD-2, the unique index `operators_single` of migration 0002). A
  recovery revision names that operator. Independence is a second signed-in browser session of the same
  operator (OD-HOST-90, option B). The session IDs are synthetic. The model does not authenticate a
  session. A confirmation and the flag "verified" stand for a fresh authenticator code that the model does
  not check.
- The snapshot is the H117 preview digest and the H116 receipt ID of the reviewed ingress revision. The
  model refuses a draft as stale when that receipt is not the newest confirmed revision of its connection.
  The model does not read the installation, deployment, machine or port.
- A store row with no witness entry comes from a writer without the witness, such as an older Hub, or from
  a store of a different installation. The model withholds all drafts and has no release for such a row.
- The model has no DNS conflict, delegation, hold expiry or provider.

### Results

| Case | Design | Result | Test |
| --- | --- | --- | --- |
| Ingress restore | Real H116 and H117 Hub path | A new revision 2 gets a new receipt ID and the same preview digest. | `h173_restored_ingress_records_reissue_revision_two_under_the_same_preview_digest` in [restore.rs](../../../crates/hub/tests/it/browser/hosting_domains/ingress/wildcard/restore.rs) |
| Restore the recovery store alone | Model, hold only | The second key's draft of `GIT.Apps.Example.Test.` is held. After the restore, the same draft gets a second receipt for the same canonical name. | `h173_restoring_the_recovery_store_alone_erases_an_unguarded_hold` |
| Restore one store alone: the receipts, then the recovery store | Model with witness | For each store, the other key gets `NAME_UNCERTAIN`. A sibling name stays available. Manual H117 guidance stays available. The exact retry gets the original receipt. A Hub with no witness withholds all drafts. | `h173_outside_evidence_keeps_a_name_when_either_store_alone_is_restored` |
| Store rows without a witness entry | Model with witness | Every draft of each key gets `RECOVERY_UNVERIFIED`. Manual H117 guidance stays available. | `h173_a_store_row_without_a_witness_entry_withholds_every_draft` |
| Restore both stores | Model, hold only | The exact retry of the same attempt gets a second receipt ID. | `h173_restoring_both_stores_lets_an_unguarded_retry_duplicate_the_receipt` |
| Restore both stores | Model with witness | A new attempt, another requester, a changed snapshot and a changed connection get `NAME_UNCERTAIN`. A sibling stays available. Only the exact retry gets the original receipt. | `h173_outside_evidence_returns_the_original_receipt_only_to_the_exact_retry` |
| Restore the ingress records and both stores | Model with witness | The Hub confirms a new revision 2 with the same preview digest and a new H116 receipt. The exact retry with the old snapshot gets `STALE_EVIDENCE`. The same attempt with the new receipt, and a new attempt, get `NAME_UNCERTAIN`. A sibling stays available. Nobody gets the original receipt. | `h173_outside_evidence_refuses_the_retry_whose_ingress_receipt_a_restore_replaced` |
| Interrupt after the hold | Model, hold only | The exact retry is held and no receipt exists. The name is lost. | `h173_an_unguarded_commit_interrupted_after_the_hold_strands_the_name` in [commit.rs](../../../crates/hub/tests/it/browser/hosting_domains/ingress/wildcard/commit.rs) |
| Interrupt after each step | Model with witness | Only the interrupted name is uncertain. Siblings stay available. The exact retry gets the receipt ID that the witness recorded before the stores. A second retry gets the same ID. | `h173_each_interrupted_step_holds_only_its_name_until_the_exact_retry` |
| Two uncertain names | Model with witness | All drafts are withheld, also exact retries. The session that prepares a recovery revision cannot confirm it. After a second session of the same operator confirms it, drafts continue. A later interruption needs a fresh revision. | `h173_two_uncertain_names_withhold_all_drafts_until_a_second_session_confirms` |
| Revoked orphan | Model with witness | Only the confirming session retires the orphan, with a fresh verification, only after revocation, and only under a revision that lists it. A new draft gets a new receipt ID. The orphan's receipt is not returned or transferred. | `h173_only_the_confirming_session_retires_a_listed_revoked_orphan_without_its_receipt` |
| Retry of a sealed attempt | Model with witness | Only the exact retry gets the receipt. A changed snapshot is held. After a newer ingress revision, the old snapshot is stale and the new snapshot is held. | `h173_only_the_exact_retry_of_a_sealed_attempt_gets_its_receipt` in [retry.rs](../../../crates/hub/tests/it/browser/hosting_domains/ingress/wildcard/retry.rs) |
| Revoked requester | Model with witness | The retries of its sealed attempt and of its uncertain attempt get `UNAUTHENTICATED`. The other key finds the names held and uncertain. | `h173_a_revoked_requester_gets_no_receipt_on_any_retry` |
| Two machines | Real H109 and H111 Hub path | `photos.apps.example.net` on one machine is checked and proven. `media.apps.example.net` on a second machine keeps `waiting`, generation 0, no consent and no application record. Its H109 receipt stays `REGISTERED` with `waitsFor: PROOF`. A check of media is a separate request on its own machine. The removal of photos keeps media. | `h173_one_observation_proves_only_its_route_and_removal_keeps_the_other_machine` in [two_machines.rs](../../../crates/hub/tests/it/browser/hosting/route_check/two_machines.rs) |

The two-machine test seeds the registered H109 receipt and both routes directly. The real H109 approval
needs a machine inventory observation, which these fixtures do not have. The test makes one observation:
the media route is never approved or observed. Its namespace is the H111 namespace `apps.example.net`. No
H117 connection or wildcard preview takes part.

### Mutation checks

In version 1.0, two temporary changes to the model showed that the witness tests detect the loss of the
guard. Both changes were reverted before the commit.

- The draft ignores the result of the witness check. The five tests with a witness fail. The five tests
  of the real path and of the hold-only design pass.
- The exact retry ignores the snapshot. `h173_outside_evidence_returns_the_original_receipt_only_to_the_exact_retry`
  fails on the draft with a changed snapshot.

The independent review of version 1.0 found five changes that no test detected (M1 to M5). Version 1.1
adds the tests above and one more change, M6, for the H116 receipt. Each change was made in place in the
committed model. Then the 14 H173 tests ran, and `git checkout --` restored the file. Each change makes
only the test in the last column fail.

| Change | File | Failed tests |
| --- | --- | --- |
| M1: the draft skips the credential check. Version 1.1 makes this check once, at the start of each draft, for the paths of the uncertain and the sealed attempt. | `ledger.rs` | `h173_a_revoked_requester_gets_no_receipt_on_any_retry` |
| M2: the check for store rows without a witness entry is off | `ledger.rs` | `h173_a_store_row_without_a_witness_entry_withholds_every_draft` |
| M3: the replay of a sealed attempt ignores the snapshot and the H116 receipt | `ledger.rs` | `h173_only_the_exact_retry_of_a_sealed_attempt_gets_its_receipt` |
| M4: the retirement ignores whether the revision lists the attempt | `recovery.rs` | `h173_only_the_confirming_session_retires_a_listed_revoked_orphan_without_its_receipt` |
| M5: an attempt counts as certain when its receipt is missing | `witness.rs` | `h173_outside_evidence_keeps_a_name_when_either_store_alone_is_restored` |
| M6: the draft skips the check that its H116 receipt is current | `ledger.rs` | `h173_outside_evidence_refuses_the_retry_whose_ingress_receipt_a_restore_replaced`, `h173_only_the_exact_retry_of_a_sealed_attempt_gets_its_receipt` |

## Refusal matrix

These codes are proposals. "Evidence" names a test above, or says that no test exists yet.

| Condition | Proposed result | Retry rule | Evidence |
| --- | --- | --- | --- |
| Key without `HOSTING_DOMAIN_REQUEST`, or without the private route grant for a private name | `FORBIDDEN` | No retry until the operator grants both. One grant does not imply the other. | H117 test `h117_exact_owner_and_protected_namespace_are_checked_without_disclosure`; route grant: no test yet |
| Missing or foreign connection | `null`, the same for both | None | H117 test above |
| Revoked requester | `UNAUTHENTICATED` | None. The revoked requester never gets its receipt again. | `h173_a_revoked_requester_gets_no_receipt_on_any_retry` |
| Hub name, cookie domain, `*`, underscore, address | `PROTECTED_NAME` or `VALIDATION` | Correct the name | `RouteName`; `h173_restoring_the_recovery_store_alone_erases_an_unguarded_hold` (wildcard) |
| Zone apex, or the wildcard owner itself | `PROTECTED_NAME` | None | No test yet |
| Two or more labels below the wildcard | `CERTIFICATE_DEPTH` (OD-HOST-91) | Use one label below the wildcard | No test yet |
| Name below more than one current connection | `AMBIGUOUS_NAME` (OD-HOST-93) | The operator removes one connection | Finding 1; no test yet |
| Delegation at or above the name below the zone | `DELEGATED` | None | No test yet |
| Explicit record at the name | `EXPLICIT_CONFLICT` | None. The record stays unchanged. | No test yet |
| Record or empty non-terminal below the name | `DESCENDANT_CONFLICT` | None | No test yet |
| Canonical name held by another attempt, key or connection | `HELD_ELSEWHERE` | After expiry or release of that hold (OD-HOST-92) | `h173_restoring_the_recovery_store_alone_erases_an_unguarded_hold` |
| Snapshot older than the current requester, zone, connection, wildcard, ingress revision, H116 receipt, installation, deployment, machine or port | `STALE_EVIDENCE` | Read a fresh snapshot and prepare a new draft | H116 receipt: `h173_outside_evidence_refuses_the_retry_whose_ingress_receipt_a_restore_replaced`, `h173_only_the_exact_retry_of_a_sealed_attempt_gets_its_receipt`. The other parts: no test yet |
| Snapshot without one of those parts | `PARTIAL_EVIDENCE` | Read a full snapshot | No test yet |
| No rollback-resistant authority, foreign store rows, or more than one uncertain attempt without a confirmed recovery revision | `RECOVERY_UNVERIFIED`, for all drafts (OD-HOST-89) | After a second signed-in session of the operator confirms a fresh revision (OD-HOST-90). The model has no release for foreign rows. | `h173_outside_evidence_keeps_a_name_when_either_store_alone_is_restored`, `h173_a_store_row_without_a_witness_entry_withholds_every_draft`, `h173_two_uncertain_names_withhold_all_drafts_until_a_second_session_confirms` |
| The name of the one uncertain attempt, and the request is not its exact retry | `NAME_UNCERTAIN` | Only the exact retry, or retirement by the confirming session | `h173_outside_evidence_returns_the_original_receipt_only_to_the_exact_retry`, `h173_outside_evidence_keeps_a_name_when_either_store_alone_is_restored` |
| Exact retry: same attempt, requester, connection and snapshot (digest and H116 receipt), requester still valid, receipt still current | The original receipt | Any number of times | `h173_each_interrupted_step_holds_only_its_name_until_the_exact_retry`, `h173_only_the_exact_retry_of_a_sealed_attempt_gets_its_receipt` |

## Command line, MCP and UI behaviour

The existing workflows keep their contracts. This review adds no root, command, tool or screen.

| Workflow | Command | MCP tool | Permission or refusal | Retry | Test |
| --- | --- | --- | --- | --- | --- |
| Connect a zone (H115) | `anima domain connect --provider manual --zone <zone>`, `anima domain zones`, `anima domain status <id>` | `anima_domain_connect`, `anima_domain_zones`, `anima_domain_status` | `HOSTING_DOMAIN_REQUEST`; Cloudflare `UNAVAILABLE`; foreign ID `null` | A replay returns the same selection | [Hub](../../../crates/hub/tests/it/browser/hosting_domains.rs), [CLI and MCP](../../../crates/anima-cli/tests/it/domains.rs) |
| Manual ingress (H116) | `anima domain ingress`, `anima domain inspect` | `anima_domain_ingress`, `anima_domain_inspect` | Same grant; the browser confirms the revision | Drift needs a fresh browser review | [Hub](../../../crates/hub/tests/it/browser/hosting_domains/ingress.rs), [CLI and MCP](../../../crates/anima-cli/tests/it/domains/ingress.rs) |
| Manual wildcard preview (H117) | `anima domain plan <connection> --expected-ingress-revision <revision> --json` | `anima_domain_plan` (read) | Same grant; `FORBIDDEN` for a protected namespace; `CONFLICT` for drift; `UNAVAILABLE` without a public origin | Read again with the current revision | [Hub](../../../crates/hub/tests/it/browser/hosting_domains/ingress/wildcard.rs), [CLI and MCP](../../../crates/anima-cli/tests/it/domains/wildcard.rs) |
| Private route request (H109) | `anima route add --prepare`, `anima route request-status` | `anima_route_add`, `anima_route_request_status` | `HOSTING_ROUTE_REQUEST`; browser approval with a fresh code | A replay returns the committed receipt | [Hub](../../../crates/hub/tests/it/hosting_requests/routes.rs) |
| Route check (H111) | `anima route check`, `anima route check-status` | `anima_route_check`, `anima_route_check_status` | Browser approval with a fresh code; DNS policy off by default | The replay returns the same receipt | [Hub](../../../crates/hub/tests/it/browser/hosting/route_check.rs) |
| Hostname draft (proposed for H119) | `anima domain assign` (proposed) | `anima_domain_assign` (proposed) | Both grants; codes in the refusal matrix | Exact retry only | Model tests only |

The H117 UI page shows "Preview only" and has no apply control. This review recommends a browser review
page for the hostname draft with the same separate signed-in browser rule. The page shows the uncertain
state and the recovery revision. It keeps the manual H117 guidance visible when drafts are withheld.

## Proposed contract diff

This diff is a proposal for `contracts/hosting-requests.md`. It is not applied. OD-HOST-94 asks
for its approval.

~~~diff
+## H119 hostname draft (proposed)
+
+```graphql
+enum HostingHostnameDraftState { HELD PENDING_REVIEW UNCERTAIN WITHHELD RETIRED EXPIRED }
+
+enum HostingHostnameRefusal {
+  PROTECTED_NAME AMBIGUOUS_NAME DELEGATED EXPLICIT_CONFLICT DESCENDANT_CONFLICT
+  CERTIFICATE_DEPTH HELD_ELSEWHERE STALE_EVIDENCE PARTIAL_EVIDENCE
+  RECOVERY_UNVERIFIED NAME_UNCERTAIN
+}
+
+input HostingHostnameDraftInput {
+  attemptId: ID!
+  connectionId: ID!
+  name: String!
+  expectedIngressRevision: Int!
+  expectedIngressReceiptId: ID!
+  snapshotDigest: String!
+}
+
+type HostingHostnameDraft {
+  id: ID!
+  attemptId: ID!
+  connectionId: ID!
+  canonicalName: String!
+  state: HostingHostnameDraftState!
+  refusal: HostingHostnameRefusal
+  expiresAt: DateTime
+  receiptId: ID
+}
+
+extend type Query { hostingHostnameDraft(id: ID!): HostingHostnameDraft }
+extend type Mutation {
+  prepareHostingHostnameDraft(input: HostingHostnameDraftInput!): HostingHostnameDraft!
+}
+```
+
+A key needs `HOSTING_DOMAIN_REQUEST` and, for a private name, `HOSTING_ROUTE_REQUEST`.
+The Hub reads one fresh authenticated snapshot of the requester, zone, connection, wildcard,
+ingress revision and its H116 receipt, installation, deployment, machine and port. The snapshot
+binds the H116 receipt ID, because a revision number and a preview digest repeat after a restore
+of the ingress records. It refuses the conditions of the refusal matrix. One hold covers each canonical name across keys, connections and overlapping zones.
+The Hub writes the intent to rollback-resistant evidence outside its database before the hold,
+and seals it after the receipt. Without that evidence, every draft is `WITHHELD` with
+`RECOVERY_UNVERIFIED`. One uncertain attempt makes only its name `UNCERTAIN`. Only its exact
+eligible retry gets the original receipt. More uncertain attempts withhold all drafts until a
+fresh recovery revision is confirmed in a second signed-in session of the one operator, with a
+fresh authenticator code. Only that session can retire a revoked orphan that the revision lists,
+after fresh verification. Retirement never returns or transfers its receipt.
+Manual H117 guidance stays available in every state. The draft writes no DNS record and admits no route.
+
+Storage: one hold table and one receipt table in a new migration with the next free number at
+implementation. The witness is not in these tables.
~~~

## Operator questions

Each question is a row in the
[open decisions of the plan](../../plans/hosted-applications-plan.md#open-decisions). H118 and H119 name
them in their column "Needs".

1. **OD-HOST-89. Where is the rollback-resistant evidence?** A: an append-only witness on a separate
   host, such as the hosted control plane or a second Hub. B: a counter that only increases, outside the
   database on the Hub host. C: a recovery confirmation that the operator keeps. D: none, so all drafts
   stay withheld and only manual guidance is available. The recommendation is D now and A for automation.
2. **OD-HOST-90. Who confirms a recovery revision independently?** A Hub has exactly one operator account
   (OD-2 in the [design spec](../../spec/design-spec.md), the unique index `operators_single` of migration
   0002). Version 1.0 of this record proposed a second operator account, which no Hub can have. Built so,
   the preparing and the confirming operator are always the same, and every confirmation is refused.
   A: a second operator account. This needs a change of the single-operator contract first. B: the same
   operator in a separate signed-in browser session with a fresh authenticator code, as
   [R-906](../../rulings.md#r-906--self-hosted-build-and-staging-safeguards) permits for OD-W62. The
   recommendation is B, the option that a Hub can have today. The review page says that the same person
   confirms.
3. **OD-HOST-91. Certificate depth.** Refuse names two or more labels below the wildcard in the first
   scope? The recommendation is yes.
4. **OD-HOST-92. Hold lifetime.** How long does a hold stay without a receipt? The recommendation is
   30 minutes, the same as an H109 request.
5. **OD-HOST-93. Overlapping zones.** A: permit overlapping connections and refuse a name below more
   than one as `AMBIGUOUS_NAME`. B: refuse the overlapping zone at the H115 selection. The recommendation is
   A, because B changes an approved contract.
6. **OD-HOST-94. The proposed contract.** Approve the proposed contract diff above for H119? The
   recommendation is to decide it after OD-HOST-89, and to keep it proposed if the answer there is D.

## Proposed follow-up tasks

These tasks have no numbers and no plan rows. The coordinator adds numbered follow-up rows after this wave
lands. T3 and T4 get their plan rows then.

- **T1.** Implement the hostname hold and receipt in the Hub after OD-HOST-89 and OD-HOST-94. Replace the
  model tests with tests of the real roots. Design a release for foreign store rows and for an uncertain
  attempt whose snapshot became stale while its requester is active. The model has neither.
- **T2.** Add the DNS conflict checks for the apex, the depth, delegation, explicit records and descendants,
  with synthetic DNS answers.
- **T3.** Show which connection owns a zone in `hostingDomainZones`, or refuse duplicate zones, after
  OD-HOST-93.
- **T4.** Give the H109 view a distinct value for a removed or replaced route.
- **T5.** Add the `anima domain assign` command, the `anima_domain_assign` tool and the browser review page
  in the order of CMD-030, after T1.

## Human checks

This review adds no entry to [the human checks](../../need-human-testing.md). It builds no function that a
person can use. The model is not Hub code.

## What remains unproven

- No provider guarantee for an atomic absence check or recovery by attempt ID is known.
- The witness exists only as a disposable schema. Its storage, signature and availability are not designed.
- No test reads real DNS. The delegation, explicit and descendant checks have no test.
- The model does not test concurrent writers, a restore during a write, or hold expiry.
- In the model, an uncertain attempt whose H116 receipt a restore replaced keeps its name uncertain while
  its requester is active. Nothing releases it except retirement after revocation.
- The model does not authenticate a session or check a fresh authenticator code.
- The two-machine test makes one observation. No test observes two routes, or two routes under one H117
  connection.
- Independent attestation of the account, connector, token, policy and zone (H184) is not reviewed here.

## Commands and results

### Version 1.0

| Command | Result |
| --- | --- |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it h173` | 10 passed, 0 failed |
| The same command with the first mutation of the model | 5 passed, 5 failed (the five tests with a witness) |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it h173_outside_evidence h173_each_interrupted` with the second mutation | The exact-retry test failed on the changed snapshot |
| `cargo fmt -p anima-hub --check` | Pass |
| `cargo clippy -p anima-hub --all-targets -- -D warnings` | The first run found one `clippy::assert_is_empty` in `commit.rs`. After the correction, the run passes. |
| `CARGO_INCREMENTAL=0 bun run gates:changed` | Documents, format and Clippy pass. The Hub tests stop at the first failure, in a timing test of a different domain: `sec_007_an_unreachable_rdp_port_is_503_gateway_error`. A previous run stopped at `not_004_a_test_to_a_silent_apprise_server_ends_within_the_time_limit`. The load average of the computer was between 30 and 140. |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --no-tests=pass --no-fail-fast` | 5316 tests run: 5315 passed, 1 failed, 4 skipped. The ten H173 tests pass. The failed test is `listening::bundled::db_002_r_016_the_hub_migrates_and_serves_on_the_bundled_database`. |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub -E` with the three failed tests | The two `sec_007` tests pass. `not_004` passed alone before. `db_002_r_016` fails again: after `migrate`, `migrate --check-history` replies "rollback history upgrade held". That test starts the `anima-hub` binary on the local PostgreSQL 17. This change edits no file that the test or the binary reads. The failure is not examined here. |
| `bun test --timeout 30000` with the five deploy map tests of `quality/src/gates/tier.ts` | 98 passed, 0 failed |
| `bun deploy/bin/docker-patches-check.ts`, `bun run quality:limits`, `bun run quality:names`, `bun run quality:imports`, `bun run quality:baseline -- --base origin/dev` | Pass |
| `bun run quality:register`, then `bun run quality:documents` | The register writes no change to the queue, because the six rows had no numbers yet. Documents: pass. |

### Version 1.1

The review asked for focused builds only, with no `gates:changed`.

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --test it -- -D warnings` | The first run found one `clippy::type_complexity` in `ledger.rs`. After the correction, the run passes. |
| `cargo fmt --check -p anima-hub` | Pass |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it --no-fail-fast -E 'test(/h173/)'` | The first run: 13 passed, 1 failed. The changed connection of the exact-retry test now needs its own current H116 receipt, else the draft is stale. After the correction: 14 passed, 0 failed. |
| The same command for each of M1 to M6 | 13 passed and 1 failed for M1 to M5, 12 passed and 2 failed for M6, as in the table of mutation checks. Each file was restored. |
| `bun run quality:limits` | `ledger.rs` had 305 lines. The witness row and queries moved to `witness.rs`. Then pass. |
| `bun run quality:names`, `bun run quality:register`, `bun run quality:documents` | Pass. The register lists OD-HOST-89 to OD-HOST-94 in `docs/operator-queue.md`. |
