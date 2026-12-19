# Record: H184 review of provider evidence and rotation before enrollment

| Item | Value |
| --- | --- |
| Document | H184 review of the provider evidence, rotation and revocation that a Cloudflare enrollment of H115 to H117 needs |
| Version | 1.0 |
| Date | 2026-12-18 |
| Status | Review complete with disposable tests only. The proposed review and the proposed contract are not approved (CON-001). OD-NEW-providerverifier, OD-NEW-providerrules and OD-NEW-providercontract hold the follow-up tasks of Section 11. |
| Task | H184 of the [hosted applications plan](../../plans/hosted-applications-plan.md#what-to-build-next) |
| Reviewed | Branch `hosted/h184-provider-evidence` from `origin/hosted/h178-delivery-revalidation` at `8ea4e6c44`: the H115 connection ([graphql.rs](../../../crates/hub/src/work/domains/graphql.rs), [store.rs](../../../crates/hub/src/work/domains/store.rs), [credentials.rs](../../../crates/hub/src/work/domains/credentials.rs), migration [1121](../../../crates/hub/migrations/1121_hosting_domain_requests.sql)), the H116 receipt ([ingress.rs](../../../crates/hub/src/work/domains/graphql/ingress.rs), [view.rs](../../../crates/hub/src/work/domains/graphql/ingress/view.rs), [ingress/store.rs](../../../crates/hub/src/work/domains/ingress/store.rs), migration [1122](../../../crates/hub/migrations/1122_hosting_domain_ingress.sql)), the H117 preview ([preview.rs](../../../crates/hub/src/work/domains/graphql/ingress/preview.rs), [store/preview.rs](../../../crates/hub/src/work/domains/ingress/store/preview.rs)), the H22 issuer token ([certificates.rs](../../../crates/hub/src/config/routes/certificates.rs), [cloudflare.rs](../../../crates/hub/src/work/routes/certificates/cloudflare.rs)), the `anima domain` commands ([domains.rs](../../../crates/anima-cli/src/domains.rs)), the MCP tools ([tools/domains.rs](../../../crates/anima-cli/src/mcp/tools/domains.rs)) and the client ([domains/api.ts](../../../apps/client/src/lib/hosting/domains/api.ts), [IngressPanel.svelte](../../../apps/client/src/lib/hosting/domain-ingress/IngressPanel.svelte)) |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Kind | Record. It adds no requirement (PLN-010). |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It called no provider, read no real token, read no provider
documentation and changed no DNS. The tests use disposable PostgreSQL databases, synthetic keys,
synthetic credential strings and synthetic attestations. Most new tests exercise a model of the
proposed review, not Hub code. Section 6 gives each assumption of the model. Delete the model and its
tests when the tests of the real review (T2 of Section 11) land.

## 1. Result in short

- **No provider evidence exists today.** H115 to H117 accept the manual path only. The Hub refuses
  `CLOUDFLARE` at H115 and `CLOUDFLARE_TUNNEL` and `PUBLIC_ORIGIN` at H116 with `UNAVAILABLE`. No table
  holds a provider, an account, a credential or a credential revision. The K1 fields `account`,
  `capabilities`, `lastVerifiedAt`, `credentialExpiresAt` and `reconnectReason` are always empty. Thus
  nothing on the real path can be broad, replayed or rotated yet. This review specifies what must
  exist before an enrollment opens, and tests it on a model.
- **A zone read proves access, not a limit.** A read of the selected zone succeeds for a credential of
  that zone, of each zone of the account, and of the whole provider user. The model refuses each broad
  credential although its zone read succeeds. Only the exact policy of the credential, as a verifier
  outside the Hub reads it from the provider, can show the limit.
- **The attestation must bind the sealed credential.** A provider token ID alone does not name the bytes
  that the Hub seals. Without a binding, a narrow attestation of one token covers a broad token that the
  operator gave the Hub. The proposal binds a keyed hash of the credential under the Hub challenge. The
  model refuses the substitution.
- **Replay.** One challenge gives at most one receipt. It lives five minutes on the Hub clock. The exact
  retry of an accepted attestation gets the original receipt, and never a second one. A different body
  for a used challenge, a challenge that the Hub never issued, an old attestation and a predated
  attestation are refused.
- **Rotation and revocation.** A new credential revision supersedes the earlier one at once. The old
  receipt stays readable and authorizes nothing. Evidence of the old revision is refused, also when it is
  fresh. A revoked or expired token and a revoked requester key get no receipt.
- **The preview digest cannot authorize a change.** The H117 digest has no credential input. On the real
  path it is the same under the old and the new receipt. This agrees with the H117 contract and with
  finding 3 of the [H173 record](h173-wildcard-draft.md).
- **Manual verification stays available.** After the real H115 and H116 refusals and after a refused
  attestation, the same key prepares a manual connection, and the browser confirms manual ingress. The
  H117 preview then shows the desired record.
- **Acceptance proves the credential only.** Operator ownership of the zone, the ingress revision, tunnel
  or origin health, certificates, consent and serving stay separate. Each needs its own fresh
  confirmation.

## 2. Terms

| Term | Meaning in this record |
| --- | --- |
| Provider credential | The token that the Hub would use to read the selected zone at the provider. The H115 contract seals it with the Hub vault primitive, bound to the tenant, connection and credential revision. |
| Credential revision | The version number of the provider credential of one connection. Only the highest revision is current. |
| Verifier | A program outside the Hub that reads the policy of the provider credential at the provider and signs what it read. |
| Verifier credential | The credential with which the verifier reads the policy. It is broader than the provider credential. It never goes to the Hub. |
| Attestation | The signed statement of the verifier (Section 5.2). |
| Challenge | A one-use value that the Hub issues for one connection and one credential revision. The attestation names it. |
| Binding | HMAC-SHA-256 of the provider credential, keyed by the challenge ID. The verifier and the Hub each compute it. It names the sealed bytes and does not carry them. |
| Receipt | The Hub record of one accepted attestation. |
| Zone read | A read of the selected zone with the provider credential. It shows that the credential reaches the zone. |

## 3. What exists at the baseline

| Surface | What it does | Evidence of the provider |
| --- | --- | --- |
| H115 Hub | `prepareHostingDomainConnection` refuses `CLOUDFLARE` with `UNAVAILABLE` before any write ([graphql.rs:139](../../../crates/hub/src/work/domains/graphql.rs)). The browser selects a manual zone. The state is `PENDING_DNS_PROOF`. | None. `HostingDomainConnection::new` always gives `MANUAL`, `account: null`, `capabilities: []` and null times ([graphql.rs:69-83](../../../crates/hub/src/work/domains/graphql.rs)). Migration 1121 has no provider or credential column. |
| Requester | An API key needs write scope, a current expiry and idle time, and `HOSTING_DOMAIN_REQUEST`; a login, browser or command-line token also requests ([credentials.rs:34-53](../../../crates/hub/src/work/domains/credentials.rs)). A revocation deletes the key, and the request keeps a null requester ([1121:6](../../../crates/hub/migrations/1121_hosting_domain_requests.sql)). | — |
| H116 Hub | Only `MANUAL_DNS` prepares. `PUBLIC_ORIGIN` and `CLOUDFLARE_TUNNEL` get `UNAVAILABLE` ([ingress.rs:191-205](../../../crates/hub/src/work/domains/graphql/ingress.rs)). `modes` lists them as unavailable with `PUBLIC_PROBE_REVIEW_REQUIRED` and `PROVIDER_SCOPE_REVIEW_REQUIRED` ([view.rs:64-83](../../../crates/hub/src/work/domains/graphql/ingress/view.rs)). The browser confirms one revision; the confirmed row is the H116 receipt. | None. Preparation, selection and inspection make zero outbound connections ([R-832](../../rulings.md#r-832--manual-hosting-ingress-guidance)). |
| H117 Hub | `hostingDomainWildcardPreview` reads one coherent snapshot ([store/preview.rs:14-43](../../../crates/hub/src/work/domains/ingress/store/preview.rs)). The digest covers the connection, the revision, the guidance digest, the owner and the target ([preview.rs:184-209](../../../crates/hub/src/work/domains/graphql/ingress/preview.rs)). | None. `ownership` is `PENDING`; each other observation is `UNKNOWN` ([R-870](../../rulings.md#r-870--manual-wildcard-preview-for-review-h117)). |
| H22 issuer | The ACME issuer reads one Cloudflare token from `ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE` at start ([certificates.rs:20-22](../../../crates/hub/src/config/routes/certificates.rs)). | A comment says that the token edits one zone only ([cloudflare.rs:1-5](../../../crates/hub/src/work/routes/certificates/cloudflare.rs)). No code checks it (F8). |
| CLI | `anima domain connect --provider <provider> --zone <zone>` with the provider `manual` or `cloudflare`; `zones`; `status`; `ingress <connection> --mode <mode>` with the mode `manual-dns`, `public-origin` or `cloudflare-tunnel`; `inspect`; `plan` ([domains.rs:15-52](../../../crates/anima-cli/src/domains.rs)). No argument takes a credential. | The Hub refusal, with its code. |
| MCP | `anima_domain_connect` and `anima_domain_ingress` (Ask, `HOSTING_DOMAIN_REQUEST`), `anima_domain_zones`, `anima_domain_status`, `anima_domain_inspect` and `anima_domain_plan` (Read). Each input has `deny_unknown_fields` ([tools/domains.rs:30-49](../../../crates/anima-cli/src/mcp/tools/domains.rs)). The plan tool says that the digest is informational. | The Hub refusal, with its code. |
| Client | The connection form always sends `MANUAL` ([api.ts:39](../../../apps/client/src/lib/hosting/domains/api.ts)). The ingress panel shows "Provider scope review pending" for Cloudflare Tunnel ([IngressPanel.svelte:110-116](../../../apps/client/src/lib/hosting/domain-ingress/IngressPanel.svelte)). | The client asks for `account`, `capabilities`, `credentialExpiresAt` and `reconnectReason` ([api.ts:14](../../../apps/client/src/lib/hosting/domains/api.ts)) and shows none of them (F10). |

## 4. Findings

Each finding names the CUPID property or the requirement that it serves.

- **F1. No provider evidence path exists.** [graphql.rs:69-83](../../../crates/hub/src/work/domains/graphql.rs),
  [1121](../../../crates/hub/migrations/1121_hosting_domain_requests.sql). This is no defect: R-815 point 3
  says "Support manual verification first". The K1 fields promise facts that the Hub cannot have yet.
  Recommendation: fill them only from an accepted attestation of the current revision (T4). Predictable;
  H115 contract ("Status returns ... account when available").
- **F2. A zone read cannot bound a credential.** The same zone read succeeds for a narrow and a broad
  credential. The H115 contract lists "the operational read of the DNS records" as a check of its own,
  apart from scope. Recommendation: never use a zone read, a DNS write or any other successful call as
  scope evidence. Test: `h184_an_account_wide_credential_is_refused_although_its_zone_read_succeeds`.
  R-815 point 3 (scope to the selected zone); Predictable.
- **F3. A provider token ID does not bind the sealed bytes.** The verifier reads a token at the provider;
  the Hub seals what the operator types. Without a binding they can be two tokens. Recommendation: the
  attestation carries HMAC-SHA-256 of the credential keyed by the challenge ID, and the Hub compares it
  with the sealed credential. The attestation then names the credential and holds no secret. Test:
  `h184_a_narrow_attestation_of_another_credential_cannot_cover_the_staged_one`. H115 contract (custody bound
  to the credential revision); Predictable.
- **F4. Only the Hub clock bounds a replay after a restore.** A restore of the Hub database can erase the
  receipt of a challenge. Within the five minutes of the challenge, the exact attestation can then be
  accepted again: the same evidence, no new authority. After the five minutes it is stale. The clock is
  not in the restored store. From analysis; no test restores the model. R-907 (withhold a result when
  continuity is uncertain).
- **F5. A restore can make a superseded credential current again.** If the credential revisions are in the
  Hub database, a restore can bring back revision 1 and its receipt as current. If the old token is still
  active at the provider, the Hub can use it. Recommendation: a rotation is complete only when the verifier
  attests that the old token is revoked (OD-NEW-providerrules, item d), and a provider operation (H118)
  needs evidence within the challenge life, not an old receipt. The rollback-resistant evidence of
  OD-HOST-89 applies to credential revisions too. From analysis; no test. R-907; H115 contract ("reject
  results from superseded credential revisions").
- **F6. The preview digest has no credential input.** [preview.rs:184-209](../../../crates/hub/src/work/domains/graphql/ingress/preview.rs).
  The real preview is the same before and after a rotation. The H117 contract says that the digest
  "does not represent an approval". Recommendation: an H118 approval binds the credential revision and the
  evidence receipt ID, in addition to the H116 receipt ID that the H173 record asks for. Test:
  `h184_a_new_credential_supersedes_the_old_receipt_and_the_preview_cannot_tell_them_apart`. Predictable.
- **F7. Revocation of a requester has one rule.** The H115 and H116 requests keep a null requester after a
  revocation, and H116 refuses approval of such a proposal
  ([ingress/store.rs:283-288](../../../crates/hub/src/work/domains/ingress/store.rs)). The model applies the
  same rule to a pending challenge. Test: `h184_a_revoked_token_or_requester_gets_no_receipt`. H116 contract
  ("Revocation prevents approval of a pending proposal"); Predictable.
- **F8. The scope of the H22 issuer token is not checked.** [certificates.rs:20-22](../../../crates/hub/src/config/routes/certificates.rs)
  and [cloudflare.rs:1-5](../../../crates/hub/src/work/routes/certificates/cloudflare.rs) say "one zone only".
  The Hub trusts the operator for this. Its successful writes prove only that it reaches the zone (F2).
  The H115 contract keeps the enrollment credential out of the ACME path. Recommendation: the inverse also
  holds. The issuer token and its results are never evidence for an enrollment. T5 reviews the issuer token
  with the same rules. From the source; no test. Predictable; SEC-004.
- **F9. The CLI and MCP take no credential.** `ConnectArgs` has `--provider` and `--zone` only
  ([domains.rs:44-52](../../../crates/anima-cli/src/domains.rs)). Each MCP input refuses an unknown member
  ([tools/domains.rs:30-49](../../../crates/anima-cli/src/mcp/tools/domains.rs)). They forward `cloudflare`,
  and the Hub refuses it. The submission of an attestation is a trust decision, so no MCP tool submits one
  (MCP-004, MCP-005 of the [CLI and MCP plan](../../plans/cli-mcp-plan.md)). Composable; CMD-030.
- **F10. The client asks for fields that it does not show.** [api.ts:14 and 28](../../../apps/client/src/lib/hosting/domains/api.ts)
  ask for the provider fields; the request page shows only "Waiting for DNS proof". When T4 fills the
  fields, the page must show the evidence state, the revision, the fixed reason and the manual guidance.
  Composable; Domain-based.
- **F11. The H116 provider refusals had no Hub test.** The refusals at [ingress.rs:193-204](../../../crates/hub/src/work/domains/graphql/ingress.rs)
  and the real `modes` list had no Hub test; only the CLI fixture reads `modes` from a fake Hub. The test
  `h184_manual_verification_stays_available_after_each_provider_refusal` now covers both (mutations P1 to P3).
  H116 contract ("The Hub exposes these unavailable modes with fixed reasons").

## 5. The proposed review

### 5.1 Parties and custody

1. The requester asks for a challenge: an API key with `HOSTING_DOMAIN_REQUEST`, or a login or linked CLI.
   It never sends a credential (H115 contract).
2. The operator stages the provider credential in the signed-in browser ("The browser handles
   enrollment", H115 contract). The Hub seals it with the vault primitive at a new credential revision. The
   new revision supersedes the earlier one at once. A revision without an accepted attestation authorizes
   nothing.
3. The verifier runs outside the Hub (OD-NEW-providerverifier). It holds its own verifier credential and its
   signing key. The operator gives it the provider credential only to compute the binding. It sends neither
   credential to the Hub. The Hub keeps only the public keys of the verifiers that the operator pinned.
4. The operator submits the signed attestation in the same-origin browser (OD-NEW-providerrules, item a).
   An API key and an MCP tool read the scoped result only.

### 5.2 What an attestation binds

The challenge ID; the credential revision; the time of the observation; the provider account; the token
(provider ID, status, not-before time, expiry); the binding; the exact policy (each statement with its
effect, permissions and resources); the zone (provider ID, name, account); for tunnel mode, the connector
(ID, account); and the flag "zone read succeeded", which the review never uses. The verifier signs the body
with Ed25519. The Hub refuses a body with a member that it does not know, so a body cannot carry a
credential.

### 5.3 The order of the checks

The first failed check gives the one fixed reason. A refusal writes nothing and does not use the challenge.

| Order | Reason | The check |
| --- | --- | --- |
| 1 | `UNTRUSTED_VERIFIER` | The key ID is not pinned, or the signature does not verify. |
| 2 | `UNREADABLE` | The body is not an attestation, or it has an unknown member. |
| 3 | `REPLAYED` | This Hub never issued the challenge. |
| 4 | `INCOMPLETE` with the part | The first missing part: account, token, binding, expiry, policy (absent or empty), zone, connector (tunnel mode). |
| 5 | `REPLAYED` | The attestation names a revision other than its challenge. |
| 6 | `SUPERSEDED` | The revision of the challenge is not current. |
| 7 | The original receipt, or `REPLAYED` | The challenge has a receipt. The same signed body gets that receipt. A different body is refused. |
| 8 | `STALE` | The Hub time is at or after the end of the five minutes, or the observation is before the challenge or after the Hub time. |
| 9 | `REQUESTER_UNAVAILABLE` | The requester key of the challenge was revoked. |
| 10 | `CREDENTIAL_MISMATCH` | The binding is not the HMAC of the sealed credential under this challenge. |
| 11 | `ZONE_MISMATCH` | The zone name is not the selected zone of the connection. |
| 12 | `ACCOUNT_MISMATCH` | The zone is in an account other than the account of the token. |
| 13 | `FOREIGN_CONNECTOR` | The connector is in an account other than the account of the token. |
| 14 | `REVOKED` | The provider says the token is not active. |
| 15 | `EXPIRED` | The token expired at the Hub time, or it is not valid yet. |
| 16 | `BROAD_RESOURCE` | An allow statement names a resource other than exactly the selected zone. A deny statement never makes it narrow. |
| 17 | `EXTRA_PERMISSION` | An allow statement names a permission other than the zone read and the DNS read. |

### 5.4 What acceptance does not prove

An accepted attestation proves one thing only: a pinned verifier stated, within the life of the challenge,
that the sealed credential of the current revision has exactly this policy on the selected zone of one
account. It does not prove ownership of the zone, so DNS proof stays `PENDING`. It does not change or
confirm the ingress revision: the H116 receipt stays separate. It does not prove tunnel or origin health,
certificate coverage, consent or serving: these stay `UNKNOWN`. Each needs its own fresh confirmation by the
operator, as the handoff says. The H117 digest never authorizes a change (F6).

### 5.5 Rotation and revocation

- A new revision supersedes the earlier one at once. Its receipts stay readable as superseded. They
  authorize nothing.
- An attestation for an earlier revision gets `SUPERSEDED`, also when it is fresh, and also the exact retry
  of its receipt.
- A challenge of an earlier revision cannot serve a later revision.
- A token that the provider reports as revoked or expired gets `REVOKED` or `EXPIRED`. The connection then
  shows a reconnect reason (T4).
- A revoked requester key loses its pending challenges and gets no new challenge.
- Proposed: a rotation is complete only when the verifier attests that the old token is revoked (F5).

## 6. The model and its assumptions

The model is a test device, not the proposed implementation. It is in
[review.rs](../../../crates/hub/tests/it/browser/hosting_domains/ingress/provider/review.rs) (storage and
order), [checks.rs](../../../crates/hub/tests/it/browser/hosting_domains/ingress/provider/checks.rs) (pure
checks) and [attestation.rs](../../../crates/hub/tests/it/browser/hosting_domains/ingress/provider/attestation.rs)
(synthetic evidence and the verifier), with the disposable schema
[provider_evidence.sql](../../../crates/hub/tests/fixtures/provider_evidence.sql). The keys, the connection,
the selected zone, the requester revocation, the H116 receipt, the H117 preview and the provider refusals are
real Hub calls.

- The provider, its IDs, its permission names (`zone.read`, `dns_records.read`, `dns_records.edit`) and its
  resource kinds are inventions. No provider was called and no provider documentation was read. T1 confirms
  which provider read gives the exact policy and which credential that read needs.
- The binding is the member `credential` of the model attestation, and its missing part is
  `Part::Credential`. The proposed contract calls it `BINDING`.
- The verifier is a test object with a fresh Ed25519 key. It is not a separate host. The Hub side gets only
  its public key.
- The credential is a synthetic string in the fixture table in place of the sealed vault bytes. No vault
  takes part.
- `rotate` stands for the browser step that stages a credential. It authenticates no operator.
- `challenge` checks only that the requester key exists for the operator with `HOSTING_DOMAIN_REQUEST`. It
  does not check the expiry, idle time or scope of the key as `credentials.rs` does.
- `submit` authenticates no submitter. The proposal is a browser operator (OD-NEW-providerrules, item a).
- One writer at a time. The model takes no lock and has no concurrent submission.
- The Hub time is a parameter of each call. The H116 and H117 calls use the fixed clock of the test Hub.
- Tunnel mode needs the connector facts. The model checks no connector health.
- No test restores a model table. F4 and F5 come from analysis.

Delete the model (`attestation`, `checks`, `review`), the model tests (`broad`, `incomplete`, `replay`,
`rotation`) and the fixture when the tests of T2 land. Keep the real-path part of `manual.rs` (the H115 and
H116 refusals and the manual path) until a provider mode opens, and remove its one model refusal then.

## 7. Refusal matrix

These codes are proposals. "Test" names the test that observes the result.

| Condition | Proposed result | Retry rule | Test |
| --- | --- | --- | --- |
| Credential for each zone of the account, for each resource of the user, or for two zones; also with a deny of the other zone | `BROAD_RESOURCE` | Make a credential for the selected zone only, rotate, and get a new challenge | `h184_an_account_wide_credential_is_refused_although_its_zone_read_succeeds` |
| DNS edit or another permission beyond the reads | `EXTRA_PERMISSION` | As above | Same test |
| Narrow attestation of another credential, or the binding of another challenge | `CREDENTIAL_MISMATCH` | The verifier binds the staged credential under this challenge | `h184_a_narrow_attestation_of_another_credential_cannot_cover_the_staged_one` |
| A part is missing: account, token, binding, expiry, policy, zone, connector in tunnel mode | `INCOMPLETE` with the part | Attest again with the same challenge | `h184_incomplete_evidence_names_the_first_missing_part` |
| Zone, account or connector of another account | `ZONE_MISMATCH`, `ACCOUNT_MISMATCH`, `FOREIGN_CONNECTOR` | None for this credential | `h184_evidence_of_another_zone_or_account_or_without_a_pinned_signature_is_refused` |
| Key not pinned, wrong key with the pinned ID, body changed after signing | `UNTRUSTED_VERIFIER` | The operator pins the verifier first | Same test |
| A member that the review does not know, such as a credential | `UNREADABLE` | Remove the member | Same test |
| Attestation older than the five minutes of its challenge, or observed before the challenge | `STALE` | Get a new challenge | `h184_an_old_or_replayed_attestation_never_gets_a_new_receipt` |
| A challenge that this Hub never issued, or a different body for a used challenge | `REPLAYED` | Get a new challenge | Same test |
| Exact retry of an accepted attestation, also after the five minutes | The original receipt; no second receipt | Any number of times while the revision is current | Same test |
| Attestation of a superseded revision, also its exact retry | `SUPERSEDED` | Attest the current revision | `h184_a_new_credential_supersedes_the_old_receipt_and_the_preview_cannot_tell_them_apart` |
| Challenge of a later revision, attestation names an earlier one | `REPLAYED` | Attest the revision of the challenge | Same test |
| Token not active, expired, or not valid yet | `REVOKED` or `EXPIRED` | Make a new credential and rotate | `h184_a_revoked_token_or_requester_gets_no_receipt` |
| Requester key revoked: pending challenge, and a new challenge | `REQUESTER_UNAVAILABLE` | A current key asks again | Same test |
| Any refusal above | The manual connection, ingress and preview stay available | Use manual DNS | `h184_manual_verification_stays_available_after_each_provider_refusal` |
| Cloudflare connection (H115), Cloudflare tunnel or public origin (H116) | `UNAVAILABLE` today (real Hub) | Use manual DNS | Same test |

## 8. Command line, MCP and client

The existing workflows keep their contracts. This review adds no root, command, tool or screen.

| Workflow | Command | MCP tool | Permission or refusal | Structured reason | Retry | Test |
| --- | --- | --- | --- | --- | --- | --- |
| Cloudflare connection (H115, today) | `anima domain connect --provider cloudflare --zone <zone>` | `anima_domain_connect` with `"provider": "cloudflare"` | `HOSTING_DOMAIN_REQUEST`; refused | `UNAVAILABLE`, "Cloudflare connection is unavailable pending provider scope review." | None until enrollment opens; use `--provider manual` | `h115_the_browser_confirms_the_exact_zone_and_dns_proof_remains_pending`, `h184_manual_verification_stays_available_after_each_provider_refusal` |
| Cloudflare tunnel or public origin (H116, today) | `anima domain ingress <connection> --mode cloudflare-tunnel` or `--mode public-origin` | `anima_domain_ingress` | Same grant; refused | `UNAVAILABLE`; `modes` gives `PROVIDER_SCOPE_REVIEW_REQUIRED` or `PUBLIC_PROBE_REVIEW_REQUIRED` | Use `--mode manual-dns` | `h184_manual_verification_stays_available_after_each_provider_refusal` |
| Manual path after a refusal | `anima domain connect --provider manual --zone <zone>`, `anima domain ingress <connection> --mode manual-dns`, `anima domain plan <connection> --expected-ingress-revision <n> --json` | `anima_domain_connect`, `anima_domain_ingress`, `anima_domain_plan` | Same grant; the browser confirms the zone and the revision | `PENDING_DNS_PROOF`; preview `PREVIEW_ONLY` | A replay returns the same selection | Same test |
| Challenge (proposed) | `anima domain challenge <connection>` | `anima_domain_challenge` (Ask) | Same grant; `REQUESTER_UNAVAILABLE` for a revoked key | The challenge ID, revision and expiry | A new challenge after five minutes | Model test `h184_a_revoked_token_or_requester_gets_no_receipt` |
| Submit an attestation (proposed) | None: the browser only (OD-NEW-providerrules, item a) | None (MCP-005) | Signed-in browser operator | The reasons of Section 5.3 | Section 7 | Model tests only |
| Evidence state (proposed) | `anima domain evidence <connection> --json` | `anima_domain_evidence` (Read) | Same grant, scoped to the requester | Revision, current, receipt, observed time, reason | Read again | None yet (T4) |

The client keeps the manual form and the "Provider scope review pending" line. When T4 lands, the request
page shows the evidence state of the current revision, the fixed reason, the superseded receipts and the
manual guidance in the same view (F10).

## 9. Contract

### 9.1 Accepted

- H115 ([contract](../../../contracts/hosting-requests.md#h115-domain-connection)): the agent never submits
  a provider credential. Cloudflare enrollment opens only after security review accepts evidence that the
  credential is scoped to the selected zone. Provider verification checks token lifecycle, account and zone
  identity, and the operational read separately. The vault seals the credential with custody bound to the
  tenant, connection and credential revision. Reconnect and capability updates reject results from superseded
  revisions. A failed provider check has a fixed reason.
- [R-815](../../rulings.md#r-815--operator-handoff-public-route-consent-and-cloudflare-zone-scope) point 3:
  manual verification first; scope access to the selected zone and connector; separate approval of provider
  changes and separate consent for public routes.
- [R-832](../../rulings.md#r-832--manual-hosting-ingress-guidance): H116 guidance makes zero outbound
  connections. The proposal keeps this: the review makes no outbound connection either.
- [R-870](../../rulings.md#r-870--manual-wildcard-preview-for-review-h117): provider discovery, provider
  access, DNS operations and approvals that can execute stay outside H117. The
  [H117 contract](../../../contracts/hosting-requests.md#h117-manual-wildcard-preview-revision-1) adds that
  the digest does not represent an approval.

### 9.2 Proposed (not applied, CON-001)

A proposal for `contracts/hosting-requests.md`. OD-NEW-providercontract asks for its approval.

~~~diff
+## H184 provider evidence before enrollment (proposed)
+
+```graphql
+enum HostingProviderEvidenceRefusal {
+  UNTRUSTED_VERIFIER UNREADABLE INCOMPLETE REPLAYED SUPERSEDED STALE REQUESTER_UNAVAILABLE
+  CREDENTIAL_MISMATCH ZONE_MISMATCH ACCOUNT_MISMATCH FOREIGN_CONNECTOR REVOKED EXPIRED
+  BROAD_RESOURCE EXTRA_PERMISSION
+}
+enum HostingProviderEvidencePart { ACCOUNT TOKEN BINDING EXPIRY POLICY ZONE CONNECTOR }
+
+type HostingProviderChallenge {
+  id: ID!
+  connectionId: ID!
+  credentialRevision: Int!
+  expiresAt: DateTime!
+}
+
+type HostingProviderEvidence {
+  connectionId: ID!
+  credentialRevision: Int!
+  current: Boolean!
+  receiptId: ID
+  verifier: String
+  observedAt: DateTime
+  acceptedAt: DateTime
+  refusal: HostingProviderEvidenceRefusal
+  missing: HostingProviderEvidencePart
+}
+
+extend type Query {
+  hostingDomainProviderEvidence(connectionId: ID!): [HostingProviderEvidence!]!
+}
+extend type Mutation {
+  prepareHostingProviderChallenge(connectionId: ID!): HostingProviderChallenge!
+  submitHostingProviderEvidence(
+    challengeId: ID!, attestation: String!, signature: String!, verifier: String!
+  ): HostingProviderEvidence!
+}
+```
+
+A key with `HOSTING_DOMAIN_REQUEST`, a login or a linked CLI prepares a challenge for its own confirmed
+connection. A challenge names the current credential revision and lives five minutes on the Hub clock.
+Only the signed-in same-origin browser operator submits an attestation (OD-NEW-providerrules). The Hub
+verifies the signature with a pinned verifier key, refuses an unknown member, and applies the checks of
+Section 5.3 of the H184 record in that order. The attestation carries HMAC-SHA-256 of the staged credential
+keyed by the challenge ID, never the credential. One challenge has at most one receipt. The exact retry
+returns it. A new credential revision supersedes each earlier receipt. An accepted attestation sets
+`account`, `capabilities`, `credentialExpiresAt` and `lastVerifiedAt` of the connection. It sets no
+ownership, ingress, origin, certificate, consent or serving state. The H117 preview and its digest do not
+change. Manual guidance stays available in each state. The review makes no outbound connection.
+
+Storage (K2): credential revisions, challenges and receipts, in a new migration with the next free
+number at implementation. Pinned verifier keys are public keys only. No verifier credential is stored.
~~~

## 10. Operator questions

Each question is a row in the [open decisions of the plan](../../plans/hosted-applications-plan.md#open-decisions).
H115 and H118 name the first in their column "Needs".

1. **OD-NEW-providerverifier. Where does the independent verifier run?** A: on the operator's own
   computer, as a separate command that keeps the verifier credential there. B: in the hosted control plane
   of Anima.ing, which then holds a credential that reads the policies of the customer's tokens. C: on a
   second Hub. D: nowhere for now: Cloudflare enrollment stays closed and only manual verification is
   available. The recommendation is D now and A when enrollment opens. B makes the control plane hold a
   broad credential of each customer.
2. **OD-NEW-providerrules. Four rules of the review.** a: only the signed-in browser operator submits an
   attestation (A), or the requester key may submit, because the signature is the authority (B). b: a
   challenge lives five minutes (A), or a different time (B). c: the provider credential must have an expiry
   of at most 90 days, and the Hub shows a reconnect reason 14 days before (A), or a credential without
   expiry is accepted (B). d: a rotation is complete only when the verifier attests that the old token is
   revoked (A), or the operator revokes it with no evidence (B). The recommendation is A for each.
3. **OD-NEW-providercontract. The proposed contract.** Approve the contract diff of Section 9.2 as K1 and
   K2 text for H115 (CON-001)? A: approve it with the answers above. B: change it first. C: no. The
   recommendation is to decide it after OD-NEW-providerverifier, and to keep it proposed if the answer there
   is D.

## 11. Proposed follow-up tasks

These tasks have no numbers and no plan rows. The coordinator numbers them. The review of the security
owner, which the H184 row needs, is a need of T2, T3 and T5: it is not done here.

| Task | Content | Needs |
| --- | --- | --- |
| T1 | Confirm the provider facts that the design assumes, from the provider documentation and, only with the operator's approval, a disposable provider account: which read gives the exact policy of a token, which credential that read needs, whether a connector permission can be limited to one connector, and how a token states its status, not-before time, expiry and revocation. Write the results in this record. | Operator approval for any provider access |
| T2 | Build the review in the Hub: credential revisions in the vault, challenges, pinned verifier keys, receipts, the order and the reasons of Section 5.3, reconnect and capability updates that refuse a superseded revision. K1 and K2 by ruling; a migration with the next free number at implementation. Replace the model tests. | OD-NEW-providerverifier, OD-NEW-providerrules, OD-NEW-providercontract, T1, security owner review |
| T3 | Build the verifier outside the Hub where OD-NEW-providerverifier says, with its own signing key and its own verifier credential. It prints a signed attestation and sends no credential. | OD-NEW-providerverifier A, T1, security owner review |
| T4 | The `anima domain challenge` and `anima domain evidence` commands, the MCP tools `anima_domain_challenge` (Ask) and `anima_domain_evidence` (Read), and the browser submission and evidence view, in the order of CMD-030. Fill the K1 provider fields only from an accepted attestation of the current revision. Keep the manual guidance visible in each refusal. | T2 |
| T5 | Review the H22 issuer token of `ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE` with the same rules (F8). | T2, security owner review |
| T6 | Bind the credential revision and the evidence receipt ID in the H118 approval, together with the H116 receipt of T1 of the H173 record, and require evidence within the challenge life for each provider operation (F5, F6). | T2, OD-HOST-89 |

## 12. Human checks

This review adds no entry to [the human checks](../../need-human-testing.md). It builds no function that a
person can use. The model is not Hub code. The provider facts of T1 need provider access, which the operator
has not approved; T1 adds its own check if it gets that approval.

## 13. What remains unproven

- No provider read is known that gives the exact policy of a token. The design depends on T1.
- The verifier exists only as a test object. Its host, its custody of the verifier credential and its key
  pinning are not designed.
- No vault seals a provider credential. The binding is tested against a synthetic string.
- The model authenticates no submitter, no browser session and no fresh code.
- No test restores the model tables (F4, F5). No test has concurrent submissions.
- Connector health, origin reachability and certificate coverage are not modelled. Tunnel mode only needs the
  connector facts.
- The scope of the H22 issuer token is unproven (F8).

## 14. Tests, mutations and commands

### 14.1 Tests

| Test | Kind | What it shows |
| --- | --- | --- |
| `h184_an_account_wide_credential_is_refused_although_its_zone_read_succeeds` | Model | Account-wide, user-wide, two-zone and allow-and-deny policies get `BROAD_RESOURCE`; DNS edit gets `EXTRA_PERMISSION`. Each has a successful zone read. The narrow policy is accepted. |
| `h184_a_narrow_attestation_of_another_credential_cannot_cover_the_staged_one` | Model | A binding of a different credential, and the binding of the staged credential under another challenge, get `CREDENTIAL_MISMATCH`. |
| `h184_incomplete_evidence_names_the_first_missing_part` | Model | Each of the seven parts gives `INCOMPLETE` with that part (the policy twice: absent and empty). The same challenge then accepts the complete attestation. |
| `h184_evidence_of_another_zone_or_account_or_without_a_pinned_signature_is_refused` | Model | Zone, account and connector mismatches; a wrong key with the pinned ID, an unpinned key and a changed body; a member `secret` gets `UNREADABLE`. |
| `h184_an_old_or_replayed_attestation_never_gets_a_new_receipt` | Model | Late and predated attestations are `STALE`; an unknown challenge and a different body for a used challenge are `REPLAYED`; the exact retry gets the same receipt, also after 30 minutes; one receipt in total. |
| `h184_a_new_credential_supersedes_the_old_receipt_and_the_preview_cannot_tell_them_apart` | Model and real H116 and H117 | The exact retry of the old receipt and a fresh attestation of revision 1 are `SUPERSEDED`; a renamed revision is `REPLAYED`; the old receipt stays as not current; the real preview is the same before and after. |
| `h184_a_revoked_token_or_requester_gets_no_receipt` | Model and real revocation | A token that is not active, expired or not valid yet; a pending challenge of a revoked key, and a new challenge for it. |
| `h184_manual_verification_stays_available_after_each_provider_refusal` | Real Hub path, with one model refusal | Real H115 and H116 refusals, the real `modes` list, a refused broad attestation, then a manual connection, a manual ingress revision and a preview with `PREVIEW_ONLY`; empty provider fields; no route. |

### 14.2 Mutations

Each change was made in place in a committed file. Then the eight H184 tests ran with the command of row 3
of Section 14.3, and `git checkout --` restored the file. The script that applied the changes is not kept:
each row gives its change.

| ID | File | Change | Guard | Failed tests | Other H184 tests |
| --- | --- | --- | --- | --- | --- |
| M1 | `provider/checks.rs` | `if false && !statement.resources.iter().all(zone_only)` | Refuse a resource other than the selected zone | `h184_an_account_wide_credential_is_refused_although_its_zone_read_succeeds`, `h184_manual_verification_stays_available_after_each_provider_refusal` | 6 passed |
| M2 | `provider/checks.rs` | `if false && !statement.permissions...` | Refuse a permission beyond the reads | `h184_an_account_wide_credential_is_refused_although_its_zone_read_succeeds` | 7 passed |
| M3 | `provider/review.rs` | `scope(&facts)?` only when `zone_read` is false | Never use the zone read as scope evidence | `h184_an_account_wide_credential_is_refused_although_its_zone_read_succeeds`, `h184_manual_verification_stays_available_after_each_provider_refusal` | 6 passed |
| M4 | `provider/review.rs` | `if false && facts.credential != bind(...)` | Bind the attestation to the staged credential | `h184_a_narrow_attestation_of_another_credential_cannot_cover_the_staged_one` | 7 passed |
| M5 | `provider/checks.rs` | `if false && tunnel && connector.is_none()` | Tunnel mode needs the connector | `h184_incomplete_evidence_names_the_first_missing_part` | 7 passed |
| M6 | `provider/checks.rs` | The filter that refuses an empty policy removed | An empty policy is incomplete | `h184_incomplete_evidence_names_the_first_missing_part` | 7 passed |
| M7 | `provider/review.rs` | The result of the signature check ignored | Only a pinned key signs | `h184_evidence_of_another_zone_or_account_or_without_a_pinned_signature_is_refused` | 7 passed |
| M8 | `provider/attestation.rs` | `#[serde(deny_unknown_fields)]` removed from `Attestation` | Refuse an unknown member | `h184_evidence_of_another_zone_or_account_or_without_a_pinned_signature_is_refused` | 7 passed |
| M9 | `provider/review.rs` | `let _ = fresh(...)` | The challenge life and the observation time | `h184_an_old_or_replayed_attestation_never_gets_a_new_receipt` | 7 passed |
| M10 | `provider/review.rs` | `earlier == digest || true` | A different body for a used challenge | `h184_an_old_or_replayed_attestation_never_gets_a_new_receipt` | 7 passed |
| M11 | `provider/review.rs` | `if false && issued.revision != issued.current` | Refuse a superseded revision | `h184_a_new_credential_supersedes_the_old_receipt_and_the_preview_cannot_tell_them_apart` | 7 passed |
| M12 | `provider/review.rs` | `if false && issued.revision != evidence.revision` | The revision of the attestation is the revision of the challenge | `h184_a_new_credential_supersedes_the_old_receipt_and_the_preview_cannot_tell_them_apart` | 7 passed |
| M13 | `provider/checks.rs` | `if false && !facts.token.active` | Refuse a revoked token | `h184_a_revoked_token_or_requester_gets_no_receipt` | 7 passed |
| M14 | `provider/review.rs` | `if false && issued.requester_id.is_none()` | Refuse the challenge of a revoked requester | `h184_a_revoked_token_or_requester_gets_no_receipt` | 7 passed |
| M15 | `provider/checks.rs` | `if false && selected != Some(facts.zone.name...)` | Refuse a zone other than the selected zone | `h184_evidence_of_another_zone_or_account_or_without_a_pinned_signature_is_refused` | 7 passed |
| P1 | `crates/hub/src/work/domains/graphql/ingress.rs` | The `CloudflareTunnel` arm becomes `{}` | H116 refuses Cloudflare Tunnel (real Hub) | `h184_manual_verification_stays_available_after_each_provider_refusal` | 7 passed |
| P2 | `crates/hub/src/work/domains/graphql/ingress/view.rs` | `ManualDns` gets `PROVIDER_SCOPE_REVIEW_REQUIRED` | Manual DNS stays available (real Hub) | `h184_manual_verification_stays_available_after_each_provider_refusal` | 7 passed |
| P3 | `crates/hub/src/work/domains/graphql/ingress.rs` | The `PublicOrigin` arm becomes `{}` | H116 refuses public origin (real Hub) | `h184_manual_verification_stays_available_after_each_provider_refusal` | 7 passed |

Each mutation made exactly the expected tests fail, and no other H184 test. After each run, `git checkout --` restored
the file, and `git status --short` was empty after the last run. The run was on the merged tree at
`1bb31100c`. A first run on `9beb5e732`, before the merge, gave the same results for M1 and M2 and was then
stopped. The paths `provider/` are in `crates/hub/tests/it/browser/hosting_domains/ingress/`.

### 14.3 Commands and results

The commands ran in the worktree with `DATABASE_URL` unset. The wrapper `quality/bin/with-postgres.ts`
gives each run its own throwaway PostgreSQL server.

| Row | Command | Tree | Result |
| --- | --- | --- | --- |
| 1 | `bun install --frozen-lockfile` | `8ea4e6c44` | Pass |
| 2 | `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --tests -- -D warnings` | `9beb5e732` | Pass |
| 3 | `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it --no-fail-fast -E 'test(/h184/)'` | `9beb5e732` | Pass: 8 run, 8 passed |
| 4 | The command of row 3 with `-E 'test(/h184\|h173\|h117\|h116\|h115/)'` | `9beb5e732` | Pass: 29 run, 29 passed |
| 5 | The command of row 4 | `1bb31100c` (merged) | Pass: 29 run, 29 passed |
| 6 | The mutations of Section 14.2 | `1bb31100c` | Each mutation fails the expected tests |
| 7 | `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --all-targets -- -D warnings` | `1bb31100c` | Pass |
| 8 | `cargo fmt --check -p anima-hub` | `1bb31100c` | Pass |
| 9 | `bun run quality:limits`, `quality:names`, `quality:imports` | Final tree | Pass |
| 10 | `bun run quality:register`, then `bun run quality:documents` | Final tree | Pass; the register wrote no change |

No command ran `bun run gates`: the brief of the task leaves the full gates to GitHub. No command called a
provider, read a secret file or used the live `anima` command or MCP server.
