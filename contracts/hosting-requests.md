# Hosting requests

| Item | Value |
| --- | --- |
| Document | K1 and K10 Hosting additions under CON-001 |
| Version | 1.0 |
| Date | 2026-12-11 |
| Status | Approved by the operator in R-NEW-hostinghandoffcontract and R-NEW-hostingdomainscope. Real action executors and Cloudflare credential scope evidence need the reviews below. |

## H65 operator handoff

The Hub exposes `hostingCapabilities`, `prepareHostingRequest` and
`hostingRequest`. The capabilities query gives each action's availability,
review mode and fixed blocker for the current Hub and credential. Prepare
accepts one action-specific proposal, bounded fields and a revision or version
for the selected target. It returns a request ID, revision, expiry, state and
same-origin review path. A result contains the current handoff state, fixed
reason and permitted action receipt. The observed work state and the handoff
state are separate.

A key must have the explicit `HOSTING_REQUEST` permission and write scope to
prepare a request. The same current permission and the requester principal
are required to read it. An authorized operator signed in to the CLI may
prepare and read their own request. The Hub checks authorization on each
query and returns the same absence for an unknown or foreign ID. An
independent same-tenant browser session can review a request only if the
operator still has the action's existing authority. MCP Ask can permit
preparation. It carries no operator approval. Keep the existing access rules
on the action's direct roots.

The Hub persists the tenant, requester principal, typed intent, revision,
canonical digest, expiry and bounded receipt. The browser posts to the Hub
with a cookie and same-origin check. The self-hosted operator presents a
fresh, unused TOTP code for the reviewed revision. Lock and recheck the
operator session, action authority, target, revision, expiry and requester
scope before the restricted write. Claim the account's TOTP step, apply the
action, and write its single receipt and audit record in one transaction.
Use the existing failed-code throttle and persist failed attempts even if the
action transaction rolls back. A retry after commit returns the authorized
receipt without a second action. Hosted execution remains gated.

The action owner reviews each executor and result shape before enabling it.
Keep private log display in the operator's browser. Its permitted handoff
result is a fixed disposition. Keep code values, credentials, environment
values, raw logs and provider response text out of agent results, traces,
receipts and audit messages.

CLI `hosting capabilities/request/status/watch` and MCP
`anima_hosting_capabilities`, `anima_hosting_request`, `anima_hosting_status`
and `anima_hosting_watch` use those Hub operations. Watch repeats authorized
reads within a client limit. The graphical screen uses the same ID, revision
and receipt. The separate browser review owns the restricted handoff.

## H77 managed apply recovery

R-NEW-hostingapplyrecovery approves this additional K1 read. The existing
known-ID apply read and the H58 per-device feed keep their current contract.

```graphql
extend type Query {
  hostingApplyRecovery(input: HostingApplyRecoveryInput!): HostingApplyRecoveryPage!
}

input HostingApplyRecoveryInput {
  deviceId: ID
  applicationId: ID
  state: WorkJobState
  source: HostingApplyRecoverySource
  first: Int = 25
  after: String
}

enum HostingApplyRecoverySource { HANDOFF DIRECT }

enum HostingApplyRecoveryFailure { APPLY_FAILED APPLY_STOPPED }

enum HostingObservedApplyHealth { HEALTHY UNHEALTHY NO_CHECK NOT_WAITED UNKNOWN }

type HostingApplyRecovery {
  operationId: ID!
  requestId: ID
  applicationId: ID!
  deviceId: ID!
  queuedAt: DateTime!
  source: HostingApplyRecoverySource!
  state: WorkJobState!
  failure: HostingApplyRecoveryFailure
  observedHealth: HostingObservedApplyHealth
}

type HostingApplyRecoveryPage {
  rows: [HostingApplyRecovery!]!
  nextCursor: String
}
```

Authorize every page within the Hub. A key needs write scope and
`HOSTING_REQUEST`. Keys, Login and CommandLine credentials can recover
HANDOFF rows for their exact originating credential. An eligible same-origin
operator browser can recover HANDOFF rows for its own operator. An extant
approved H65 request, active originating credential and exact queued
job/application/device match are required. The existing receipt cleanup still
applies. A read does not change retention or recreate a receipt.

A same-origin signed-in operator browser or bearer Login can read DIRECT
rows for its own stable operator ID. Use the exact job create audit record
with a User actor and Login or Browser token kind. A bearer Login can be an
agent credential and confers only the specified metadata authority. Exclude
jobs with an H65 receipt or its accept audit marker, even after deletion of
the request. An absent owner record gives no result. Hub-followed jobs and
other operators' jobs stay outside this read. An API key or CommandLine
credential requesting DIRECT receives a fixed refusal. The source filter
narrows the authorized set.

Filter by device, application, current job state and source before paging.
Include active operations and terminal operations from the past 30 days,
subject to the existing source record retention. Order by immutable queue
time and job ID descending. Accept 1 to 50 rows per page. Authenticate the
bounded cursor with the Hub vault in a dedicated context bound to the
normalized filters and the current authorization. Carry the initial upper
bound, anchor and expiry in the sealed cursor. Reject expired, tampered and
mismatched cursors with a fixed validation error. Recheck the underlying
ownership on every page. The job state is a current observation.

The result contains no actor identity, files, environment, logs or machine
error text. Health remains null when no observation exists. Use
`containers applies --recover` and the existing
`anima_application_applies` with `recover: true` for this read, and preserve
their existing per-device mode. The browser uses the same projection. Follow
a HANDOFF with its request ID through H65/H76, or a DIRECT operation through
the existing apply status. Recovery and resumption never submit a new job.

## H115 domain connection

The Hub exposes `prepareHostingDomainConnection`, `hostingDomainZones`
and `hostingDomainStatus`. The caller proposes the provider and an optional
zone. The result contains an opaque request ID, expiry, state and same-origin
review path. The operator selects the exact zone in the browser. Manual
mode records the normalized zone in a pending verification state.

An agent key with write scope and explicit `HOSTING_DOMAIN_REQUEST` may
prepare and read its own requests and their zone status. A current browser
operator can manage the zone in their tenant. Scope lookups to the caller and
tenant. The agent never submits a provider credential. Status returns the
selected zone, account when available, observed capabilities, most recent
verification, expiry when known and reconnect reason.

Cloudflare enrollment can open only once security review accepts evidence
that the provider credential is scoped to the selected zone. Provider
verification separately checks token lifecycle, account and zone identity,
and the operational read of the DNS records. Use the Hub vault sealing
primitive with separate custody bound to the tenant, connection and
credential revision. Keep the credential out of any general key read,
daemon delivery or ACME path. Reconnect and capability updates must reject
results from superseded credential revisions. A failed provider check has a
fixed reason. DNS write capability, OAuth enrollment, connector credentials
and serving actions are outside H115.

CLI `domain connect/zones/status` and MCP `anima_domain_connect`,
`anima_domain_zones` and `anima_domain_status` call those Hub operations. All
clients use the same scoped status. The browser handles enrollment. Later
steps keep provider change approval and public route consent separate.
