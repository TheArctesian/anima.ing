# H82 scoped application history

| Item | Value |
| --- | --- |
| Document | Additive K1 and Hub persistence amendment for H82 under CON-001 |
| Date | December 11, 2026 |
| Status | Exact scoped history contract and disposable implementation approved in [R-864](../docs/rulings.md#r-new-hostinghistoryscope--scoped-agent-application-history). |
| Source reviewed | H82 `567353e58`, H65 `0804fedb7`, the H20 history store and managed apply/removal lifecycle |

An operator may opt one credential into application history with one to eight exact currently managed application/device pairs, each with an expiry. The grant belongs to that credential and the current installation binding at issuance. It cannot follow a move, a reinstall on the same machine, a recycled name or a retained volume. Only the bounded summary below is available to the holder. H65 continues to show an authenticated requester its own separately authorized operation receipt.

## K1 addition

Add the following SDL to K1. The granted pairs in `ApiKey.applicationHistory` are visible only through the existing operator-only key administration roots. They describe the originally granted pairs and expiry, including any now inactive binding. They do not give a key permission to enumerate grants or resolve a current binding.

```graphql
extend enum KeyPermission {
  APPLICATION_HISTORY
}

input ApplicationHistoryScopeInput {
  applicationId: ID!
  deviceId: ID!
  expiresAt: DateTime!
}

extend input ApiKeyInput {
  applicationHistory: [ApplicationHistoryScopeInput!]
}

type ApplicationHistoryScope {
  applicationId: ID!
  deviceId: ID!
  expiresAt: DateTime!
}

extend type ApiKey {
  applicationHistory: [ApplicationHistoryScope!]!
}

type ApplicationHistorySummaryItem {
  id: ID!
  kind: ApplicationWorkKind!
  state: WorkJobState!
  reason: String
  queuedAt: DateTime!
  endedAt: DateTime
}

type ApplicationHistorySummaryConnection {
  nodes: [ApplicationHistorySummaryItem!]!
  pageInfo: PageInfo!
}

extend type Query {
  applicationHistorySummary(
    applicationId: ID!
    deviceId: ID!
    first: Int = 20
    after: String
    includeBack: Boolean = false
  ): ApplicationHistorySummaryConnection
}
```

### Issuance and visibility

A key using this grant has `madeFor: AGENT`, scope `WRITE` and the exact added `APPLICATION_HISTORY` permission. These choices reuse R-335's current permission issuance boundary. Previously issued keys stay unchanged. The write scope retains its current independently authorized operations. This scope applies to the new history root. Restricting the entire credential to these application pairs would require a separate credential contract, including restrictions on pre-existing generic reads. A dedicated read-only permission would also need a separate R-335 change.

Only a current Login or Browser operator who can administer the key and access the selected managed application/device may add this grant. For this permission, linked CommandLine cannot issue or extend the grant. Existing CommandLine key creation is unchanged when this permission and its grant list are absent. Browser issuance uses the existing same-origin key creation path and its ordinary authentication requirements. No new TOTP exception or alternate key issuance route is introduced.

Reject an empty explicit list, more than eight entries, duplicates, missing or wrong permission, non-agent or non-write keys, noncanonical/nil UUIDs, and a grant not strictly after the current Hub time or later than the key's expiry. Omission or null without the permission issues an ordinary key. The permission requires a nonempty list. Store each grant as the tuple of Hub tenant, operator principal, credential ID, application UUID, device UUID, private immutable binding generation, distinct grant identifier and absolute expiry. Recheck that exact current binding and device access inside the key creation transaction, along with current credential and operator authorization. If any pair cannot be granted, issue no key, grants or success audit. Administrative reads never expose generation or grant identifier. Grants are immutable, so removal or changes use existing key revocation and explicit new issuance. A different key for the same operator never inherits scopes.

Use the current tenant partition and operator/device authorization. On deployments where separation is at the Hub or database boundary, namespaces, cursors and issuer checks use that existing isolation. Do not infer a tenant relationship from names, routes, Compose labels, request IDs or prior audit entries. Removing access to a device or to the owning operator denies the corresponding read even while the key and grant dates are valid.

### Read authorization and projection

Use the existing authenticated GraphQL root backstop to require `APPLICATION_HISTORY` for API-key access and recheck it in the resolver. Login, Browser and linked CommandLine keep the existing `applicationWork` access contract. This new root accepts the exact opted-in agent key only. Builders, daemons, ordinary/read/user keys, other keys for the same operator and delegated desktop sessions gain no path to the grant. The new root cannot be invoked as a field alias or fragment to bypass the same gate.

Within a single database snapshot, match the still-valid stored credential, exact grant, authorized live device and current managed binding, then project only work stamped with that identical tenant, app, device and generation. Check stored key validity and grant expiry from Hub time for each page. Do not rely on an authorization snapshot supplied by the client or connection cache. A committed revocation, expiry or generation change visible at the read's authorization snapshot returns no protected fields. The authorization query and returned work rows observe the same snapshot. A stale authorization check may not be reused for a later statement or a later read. Results are credential-scoped and are not placed in shared, persistent client, resolver or HTTP caches.

Return a GraphQL `FORBIDDEN` for a valid but unentitled credential. For an otherwise entitled key, return null with identical error-free shape for an unknown, ungranted, expired, foreign, removed, stale or mismatched identity. An eligible scope with no recorded work returns an empty page. Validate request shapes without looking up protected identifiers. For an eligible scope, reject a malformed, oversized, expired or wrong-scope cursor with a generic field validation error. If the scope is no longer authorized, return null before cursor validation. Bound `first` to 1–50 and match existing root limits on requests per key.

`id` is a stable opaque summary identifier, scoped to the grant and binding, with an `ah82_` prefix and a base64url-authenticated digest over the Hub, grant, generation and internal job identity using a dedicated Hub purpose key. It is not the K10 job UUID and is not accepted by any job, apply, removal or receipt query. Do not expose any reverse locator. Returning the actual job UUID would supply selectors to the existing generic `job`, `applicationApply` and `applicationRemove` reads, which have separate policy and results.

By default expose only `INSTALL`, `UPDATE` and `REMOVE` for the existing managed apply/remove work types. Classify apply at queue time within its own generation, using authoritative successful-install state. Record the classification immutably. Unknown or other work types are omitted. Select the fixed state and timestamps. Map stored failure reasons through the existing K10 host-work cause allowlist for these two types and omit anything unrecognized, including arbitrary internal text and unknown codes. The summary reads no audit row, actor name, file contents, parameters exposed to clients, paths, tokens, environment, logs, health or output. The legacy `applicationWork` and generic job root access and output rules are unchanged.

Order by `(queuedAt, internal job ID)` descending. A first page records the highest visible generation-relative enqueue ordinal. Use bounded opaque authenticated-encrypted continuation tokens with a dedicated Hub purpose, at most 512 bytes and 15-minute life no later than the grant. Include the credential/grant, tenant partition, app/device/generation, initial high-water ordinal, and last tuple. Preserve the same logical query across pages. Reject a cursor from another key, grant, pair or incarnation. Later enqueues do not enter an in-progress traversal. Job states may legitimately develop while paging. A subsequent traversal can observe new jobs.

## Binding lifecycle and migration

The existing `jobs.application_machines` row contains only application UUID and device UUID. The Hub creates it when apply queues, and a successful removal deletes it. The application can be installed again under the same UUID on the same or a different machine. A pair check therefore cannot establish an installation lifetime. Existing H20 SQL also selects all jobs by application UUID and joins the queue audit to an operator name. Neither lookup is a safe agent provenance source.

1. Give each new authoritative managed binding an unpredictable generation that never repeats. Capture it in the same transaction that creates the binding and enqueues its initial apply. The generation identifies a lifetime, independent of names and clocks. A queued apply alone does not make history grantable. Only a matching, accepted successful installation result in that generation records installed eligibility. Failed install, adoption, public routes and inventory without managed ownership cannot establish eligibility.
2. Stamp managed apply/removal jobs before queue commit with the exact app/device/generation and an immutable per-generation ordinal and operation kind. Set this at the shared queue boundary used by browser, CLI, scheduled and H65-approved writes. Existing jobs without a trustworthy stamp are ineligible. Queueing and applying results serialize on one binding identity. Job acknowledgement and binding updates must compare their stamped generation. A result from an older job cannot activate, delete or stamp the current binding just because the pair matches.
3. A successful matching removal retires that generation in the same transaction as the valid terminal result. Future reads under its scopes return null. Device deletion, authoritative unbinding or transfer also retires it. Failed removal never starts a new generation. A subsequent install must use a fresh generation, even if it reuses the previous UUID, machine, project or volume. Grants, result rows and cursors from the retired generation cannot match the new one. Never select rows with an absent stamp or infer one from an earlier operation.
4. An additive migration keeps pre-feature managed applies and the operator History working. Pre-feature bindings or job rows without trustworthy generation provenance are unexposed by this feature. Mark such bindings unverified for this grant. An authorized apply using the new queue stamp may establish a verified generation after its own trusted success. If the preceding installed state was unverified, omit that apply from the summary because its install/update classification is unknown. The event verifies eligibility for later accurately classified work. It does not backfill legacy jobs. Importing historical provenance or covering an existing installation without that new verified event needs separately proven lifecycle evidence and is outside the first contract. No old process may run concurrently and enqueue unstamped rows or edit bindings through an unchecked path on a Hub that advertises scoped history. The repository's supported Compose topology has a single fixed-address Hub service and replaces that service on upgrade. For other topologies, stop every older Hub process sharing the database before running a Hub with scoped history. Roll back to an older Hub only after revoking scoped-history keys and restoring the previous database without the newer audit rows. An already dispatched job is still governed by the K10 holder lease. A stale queued stamp cannot be dispatched after its generation retires, and a detached final report cannot publish watches for a replacement.

The existing H65 same-tenant exact-requester receipt can remain readable under its own rules for its original committed job after reinstall or expiry of an unrelated H82 grant. Revoking the requester credential itself remains subject to H65’s own authorization check. It never follows a later operation, adds another history row, authenticates an H82 watch, grants a new scope or proves the current binding. Grant revocation cuts the scoped history read independent of whether a separately authorized receipt remains visible.

## Operators, clients and auditing

Keep H82's existing `application history` operator path on `applicationWork` and keep the existing signed-in UI actor display. The scoped CLI uses the same command with an explicit `--device <uuid>` selector and an opted-in agent credential to call `applicationHistorySummary`. Lacking one of those conditions does not allow an API key to fall back to H20. MCP `anima_application_history` is a read tool for the exact granted key and requires both UUIDs plus bounded pagination. MCP Allow and Ask remain client policy and cannot create server authority. Only an authorized operator can issue the grant via key administration, allowed in the existing graphical key workflow or direct K1 with the permitted token kind. General role, key editing and an agent write tool are outside this scope.

Reuse the API-key issuance and revocation audit trail. The key creation transaction records the public granted pairs and expiry for operator-only audit, with no secret, hash, prefix, internal generation, cursor or job output. Reuse existing access recording and read limits without loading audit rows to build history. Do not populate the existing operator audit log with new agent-readable actor information. The GraphQL audit feed projects that scope list only for a current Login or Browser session. Other credentials receive their existing audit fields with the scoped pairs omitted. The stored hash chain remains intact. No new per-page audit disclosure.

Independent review needs to confirm the opt-in WRITE issuance compatibility with R-335, the exact snapshot and credential scope under concurrent revocation, safe schema and generic-job pivot controls, and all ways a binding is created, retired or established on upgraded data. The additive store may support a later read-key permission, additional work kinds, legacy import or individual grant revocation only through separate review. Exact H65 receipt parity can ship independently.

## Acceptance checks

- Validate the additive K1 SDL against the exact current Hub schema. Exercise API-key issuance with 1, 8 and 9 entries, empty and missing lists, duplicate and invalid selectors, past/over-key expiry, different issuer kind, normal issuance with no grant, and revoked operator access. In one mixed invalid batch, verify no key, grant or success audit commits. Key audit may show pair/expiry and cannot show a credential or internal generation.
- Use a real GraphQL HTTP fixture with operator, enrolled agent, second same-operator key, ordinary write/read key and foreign tenant. Check direct root including aliased/fragments, mixed selections, wrong pairs and exact uniform null. Use synthetic canaries for actors/logs/paths and validate forbidden selections and no provider/read side effect. The opaque summary ID cannot be sent as a valid job, apply or removal selector.
- Close and rebind one UUID first on one machine, then on another, then back to the original machine. Reuse display name, project label, prior job UUID and retained volume in fixtures. Assert no old grant revival, no old cursor acceptance, and no old operation after a new grant. Give legacy jobs null stamps and backdate timestamps to prove that authorization is generation-based. Late reports from retired generations cannot retire or activate a replacement. Test that failed removal preserves the generation and authoritative successful removal retires it. A queued initial apply before known success cannot be granted.
- Exercise removal and grant issuance concurrently, revoke while paging, delete the device, and race page reads with rebinding. Each read is fully one permitted generation or absent. A cursor from a different grant, tenant or key fails. Check stable chronological results for equal timestamps, state transitions during paging and append between pages without duplicates. Assert no raw reason survives a deliberately unexpected stored value.
- Verify normal H65 self-receipt still resolves to its original job independently, and never discloses another operation. Verify the existing operator CLI and UI still select their respective legacy field sets with normal session authorization. CLI/MCP end-to-end tests must exercise the new exact public operation and cannot pass by returning a canned result directly from a client mock.

## H128 rollback history

R-NEW-h128history and R-NEW-h128verified amend K1 and K2 for development builds. Both `applicationWork` and
`applicationHistorySummary` accept `includeBack: Boolean = false`. Omission, null and false preserve
the previous list. True adds `BACK` for `application_back` before pagination. Keep this choice for every page.
An updated reader can retry the same read once without this argument when an older Hub specifically rejects
the unknown argument. It must keep the same identity, root, fields, scope and cursor. Never change to an
operator query after a summary fails. With an ambient browser cookie, do not repeat a lost request or
negotiate automatically. Offer a fresh read without rollbacks only for that specific schema rejection.
Clear history on session reset and discard delayed replies after session or application changes.

The operator list includes older rollbacks. The scoped list includes only new work stamped in the same
transaction as enqueue, with its exact application, device, generation and next ordinal. Never reconstruct
a past stamp. A rollback does not mark a new installation, retire a grant or classify a later apply.
The existing high-water mark, opaque IDs, fixed causes, grant and expiry checks still apply. No data about
files, retained images or approval is added to the summary. Keep the existing operator-only actor field.

For `queueApplicationBack`, require an existing verified installation (`history_installed`).
A pending initial apply, a failed installation and a legacy binding without a verified successful
apply do not qualify. Return `CONFLICT` without a receipt. Record the device and generation on the first
read. After locking the device, lock that exact verified binding again before inserting the job. Refuse
a replacement even if it reuses both IDs. A legacy installation may qualify after a successful matching
stamped apply. Never infer verification from a previous job for the same application and machine.

At dispatch, require the exact job, application, machine, current generation and `back` kind. After selecting
the job, lock the binding and stamp and recheck installation before claiming. Missing, null, stale or wrong
stamps do not permit dispatch. Work that stays ineligible follows the normal queue timeout. These checks
apply to all existing callers. They add no new authority or machine operation.

**Release safeguard.** Apply the [release procedure](../docs/procedures/releases.md) before any upgrade
across migration 1134. Stop new submissions. Reconcile all queued, active and uncertain rollback outcomes.
Expiry alone cannot establish what a worker did. Stop every old Hub reader and writer, prevent reconnects
and restarts, and recheck after outstanding transactions settle. Require forward recovery that recognizes
the complete migration ledger. Keep the upgrade on hold if any evidence is missing. A successful health
check alone is insufficient.
