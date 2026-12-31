# Hosting requests

| Item | Value |
| --- | --- |
| Document | K1 and K10 Hosting additions under CON-001 |
| Version | 1.2 |
| Date | 2026-12-31 |
| Status | Approved by the operator in R-831, R-830, R-832 and R-870. R-NEW-dnswrite approves the DNS accounts. Hosting action executors need the reviews below. |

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

R-860 approves this additional K1 read. The existing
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

`prepareHostingDomainConnection` stays the manual path. A Cloudflare account is connected
as the next section says (R-NEW-dnswrite).

CLI `domain connect/zones/status` and MCP `anima_domain_connect`,
`anima_domain_zones` and `anima_domain_status` call those Hub operations. All
clients use the same scoped status. The browser handles enrollment. Later
steps keep provider change approval and public route consent separate.

## DNS accounts and exact changes

R-NEW-dnswrite approves this section (HOST-076, tasks H354 and H357). It replaces the
Cloudflare gate of H115.

`connectDnsAccount` takes the token of one provider account from a signed-in
person: a login, browser or command-line token, never an API key. The Hub lists
the domains with it first and then keeps it sealed. No answer, error, log or
audit entry holds the token. The Global API Key of Cloudflare is refused. The
Hub cannot see the permissions of a token and says so. `disconnectDnsAccount`
forgets the token; the records stay at the provider.

`dnsAccounts`, `dnsDomains` and `dnsRecords` read. The last two ask the provider
at each call, so a new domain is there with no set-up. A key needs write scope
and the permission `DNS`. A record says whether Anima made it.

`prepareDnsChange` proposes one change: create, replace or remove one `A`,
`AAAA`, `CNAME` or `TXT` record of one domain. Replace and remove accept only a
record that Anima made. Create is refused when a different record holds the same
name in conflict. The answer holds the exact record before and after, a digest
and an expiry of 30 minutes. A key with `DNS` can prepare and read; it never
approves.

`approveDnsChange` takes the ID and the digest that the person saw, from a
signed-in person, never from an API key. The Hub claims the change one time,
reads the records of the name again and refuses when they differ from those of
the proposal. Then it sends one write. A lost answer is not sent again: the Hub
reads the domain and keeps the change as `UNKNOWN` until a read shows the
result. Each approval and result has an audit entry. MCP has no tool that
connects, disconnects or approves (MCP-004, MCP-005).

## H116 manual ingress guidance

An operator-confirmed H115 manual connection can receive ingress guidance
while its DNS verification is pending. An unconfirmed or expired connection
draft cannot advance. The first mode is `MANUAL_DNS`. Public-origin probes,
CNAME targets and Cloudflare tunnel enrollment require separately approved
contracts. The Hub exposes these unavailable modes with fixed reasons.

`prepareHostingDomainIngress` takes the opaque connection ID, requested mode
and expected current ingress revision when one exists. The Hub derives the
selected zone and target from its own state. `hostingDomainIngress` reads the
selection and the caller's scoped request result. These operations accept no
arbitrary destination or credentials. A write-scoped key with explicit
`HOSTING_DOMAIN_REQUEST` can prepare and inspect only for its own confirmed
connection, under the same account. Unknown and foreign requests have the
same absence. The CLI `domain ingress/inspect` and MCP
`anima_domain_ingress` and `anima_domain_inspect` use those operations. MCP
preparation follows Ask policy and status follows scoped Read policy.

`selectHostingDomainIngress` requires the signed-in, write-scoped operator's
same-origin browser. This guidance-only confirmation requires no new TOTP.
It binds the exact request, expected revision, selected zone, mode and target
digest. Recheck the requester, operator session, account, expiry and current
configuration under ordered locks. Commit one versioned selection and receipt
together. Revocation prevents approval of a pending proposal and removes the
requester's access. A current operator can still read or replay the exact
committed receipt. A replacement requires a new reviewed proposal and never
rebinds an older request.

A configured globally routable public routing address can produce A or AAAA
guidance for a future exact route name under the selected zone. The route
determines the owner name. Bind the canonical IPv4 or IPv6 bytes, approved
configuration source, relevant listener configuration and explicit missing
or disabled states in a versioned digest stable across restarts. If an
eligible target is absent, return unconfigured without a record value.
Guidance does not specify apex or wildcard records.

Preparation, selection and inspection make zero outbound connections.
Report DNS proof, origin reachability, certificate and serving separately as
pending or unknown until approved operations observe them. The selection
does not change DNS, create or expose a route, grant consent or issue a
certificate.

## H117 manual wildcard preview, revision 1

The operator approved revision 1 on 2026-12-11 under CON-001 and R-815.
See R-870. Only the read-only manual preview is approved.

Use H115/H116 authority. The connection owner must match the caller's operator ID.
A write API key must have `HOSTING_DOMAIN_REQUEST` and be the exact requester
credential for the selected connection. A non-browser signed-in credential also
matches that requester. A write-scoped browser cookie for the same operator can
read the connection through the existing same-origin check. Use the same absence
for unknown and foreign connections. No outbound calls, provider credentials,
or persisted or executable preview are permitted. Omit Hub route inventory.

Derive the candidate `*.<selected-zone>` from the selected zone and current matching
H116 `MANUAL_DNS` receipt. The input has no zone, owner, type, target, TTL,
resolver, provider endpoint, credential, or publication option. Validate the DNS
name on normalized label boundaries. Reject equal, ancestor or descendant overlaps
with the trusted Hub host or cookie namespace. A protected conflict names no host
or cookie scope. Keep the existing wildcard refusal for the name of an application
route. The apex and all explicit names remain outside the proposed change.

```graphql
extend type Query {
  hostingDomainWildcardPreview(
    connectionId: ID!
    expectedIngressRevision: Int!
  ): HostingDomainWildcardPreview
}

enum HostingWildcardPreviewState {
  DESIRED_RECORD
  TARGET_UNCONFIGURED
}

enum HostingWildcardPreviewAction {
  PREVIEW_ONLY
}

type HostingWildcardDesiredRecord {
  owner: String!
  kind: HostingIngressRecordKind!
  value: String!
  ttlSeconds: Int
}

type HostingWildcardPreviewEvidence {
  ownership: HostingIngressEvidence!
  wildcard: HostingIngressEvidence!
  apex: HostingIngressEvidence!
  explicitRecords: HostingIngressEvidence!
  delegation: HostingIngressEvidence!
  originReachability: HostingIngressEvidence!
  certificateCoverage: HostingIngressEvidence!
  serving: HostingIngressEvidence!
}

type HostingDomainWildcardPreview {
  connectionId: ID!
  zone: String!
  ingressRevision: Int!
  digest: String!
  state: HostingWildcardPreviewState!
  action: HostingWildcardPreviewAction!
  desired: HostingWildcardDesiredRecord
  evidence: HostingWildcardPreviewEvidence!
}
```

Resolve operator owner, requester authorization, positive expected revision, current H116 revision and digest, and selected zone in one coherent Hub read. If an implementation holds the result across I/O outside that read, recheck requester/browser revocation and expiry, connection owner and current ingress revision before returning it. A superseded authorization or snapshot never returns the preview.

The `extend` block shows the reviewed K1 addition. The repository SDL declares this field in the existing `Query` block. No mutation, persisted preview, or provider credential is introduced. `expectedIngressRevision` must be positive. Authenticate and scope the approved connection before reporting any target-specific conflict. A revoked or unscoped key gets `FORBIDDEN`. An eligible scoped credential querying a missing or foreign connection gets the same `null`. After the connection is verified, a missing, superseded or drifted H116 selection gets `CONFLICT`. Missing trusted protected identity yields `UNAVAILABLE`. A protected namespace gets fixed `FORBIDDEN` copy containing no names.

`ttlSeconds` is always null in this phase. The selected connection's ownership steps remain `PENDING`; all DNS inventory, origin, certificate, and serving observations are `UNKNOWN`. A target with no eligible configuration produces `TARGET_UNCONFIGURED` and `desired: null`. `PREVIEW_ONLY` applies to every result, including `DESIRED_RECORD`. The digest is lower-case SHA-256 over a versioned canonical snapshot with the connection ID, selected zone, current H116 revision and configuration digest, preview state, desired record if any, and normalized evidence. The same snapshot produces the same digest in all three clients. The digest does not represent an approval, device consent, or a record version. For a desired record the nested result includes `"desired": {"owner":"*.example.test","kind":"A","value":"8.8.8.8","ttlSeconds":null}`. There is no prior-record field.

Use `anima domain plan <connection> --expected-ingress-revision <revision> --json` and `anima_domain_plan` with `connection` and `expectedIngressRevision`. Both use the same `{"preview": object | null}` result with the nested K1 fields preserved. The graphical workflow opens from the selected ingress view, shares the scoped query, labels the desired record as preview only, and reports separately pending ownership and unknown observations. There is no Apply, Approve or Retry write action.

Release proof includes ordinary-key refusal, revocation and a second scoped key receiving the same absence as an unknown ID, same-revision/digest cross-client JSON, configuration drift with no new desired record, protected namespace refusals without disclosure, and K1 schema and root-coverage checks. The browser fixture shows both the unconfigured target and the desired record with no DNS/certificate check or apply action. The delegated/exact-record fixtures below are designs for future provider-backed comparison and remain synthetic.

The selected-zone credential proof and independent security approval specified in
H115 are prerequisites for any future provider-backed comparison. A future record
snapshot must establish complete relevant records or report unknown, and keep
provider configuration separate from DNS observation, consent, certificates, and
serving. No preview changes provider records or establishes an executable rollback.
