# Hosting route ownership check (H111)

The operator approved this addition to K1 under CON-001 through
[R-NEW-hostingroutecheck](../docs/rulings.md#r-new-hostingroutecheck--approve-one-scoped-route-dns-check).
The SDL in this section specifies the new roots for the Hub implementation.

```graphql
input HostingRouteCheckApprovalInput {
  id: ID!
  revision: Int!
  totpCode: String!
}

enum HostingRouteCheckState {
  PENDING_REVIEW
  CHECKING
  CHECKED
  EXPIRED
  NOT_APPLIED
  INDETERMINATE
}

enum HostingRouteCheckBlocker {
  OPERATOR_APPROVAL_REQUIRED
  HOSTED_APPROVAL_UNAVAILABLE
  DNS_POLICY_UNAVAILABLE
  REVIEW_STALE
  CHECK_IN_PROGRESS
  CHECK_OUTCOME_UNAVAILABLE
}

enum HostingRouteCheckRule {
  CONFIGURED_PUBLIC_ADDRESS
  HUB_BOUND_TXT
}

enum HostingRouteCheckObservation {
  VERIFIED
  NOT_VERIFIED
}

type HostingRouteCheckReceipt {
  routeId: ID!
  checkedAt: DateTime!
  observation: HostingRouteCheckObservation!
  proof: ApplicationRouteProof!
  failedReads: Int!
  waitsFor: ApplicationRouteWait
}

type HostingRouteCheckRequest {
  id: ID!
  revision: Int!
  expiresAt: DateTime!
  state: HostingRouteCheckState!
  blocker: HostingRouteCheckBlocker
  reviewPath: String!
  routeId: ID!
  name: String!
  kind: ApplicationRouteKind!
  access: ApplicationRouteAccess!
  applicationId: ID!
  deviceId: ID!
  port: Int
  listenPort: Int
  protocol: String
  rule: HostingRouteCheckRule!
  receipt: HostingRouteCheckReceipt
}

extend type Query {
  hostingRouteCheckRequest(id: ID!): HostingRouteCheckRequest
  hostingRouteCheckReview(id: ID!): HostingRouteCheckRequest
}

extend type Mutation {
  prepareHostingRouteCheck(routeId: ID!): HostingRouteCheckRequest!
  approveHostingRouteCheck(input: HostingRouteCheckApprovalInput!): HostingRouteCheckRequest!
}
```

## Authorization and review

A write API key with `HOSTING_ROUTE_REQUEST` or an eligible Login or
CommandLine session can prepare and read its own request, using its current
credential and existing authority to read the exact route. Unknown, foreign
and no-longer-readable requests return the same absence. Preparation accepts
only the existing route UUID, captures a local snapshot, and performs zero
DNS, provider or device reads. Reuse a current exact pending request for the
same origin and reviewed identity. Allow 32 pending requests per operator,
30 minutes to approve, and 24 hours to read a terminal result.

Only a separate current same-account Browser write session on the Hub's
origin can approve. It must have the existing authority for a direct check.
Approval requires a fresh unused account TOTP code for the reviewed revision.
The existing failed-code throttle applies. Hosted execution is unavailable.
The CLI and MCP may prepare and read scoped results. Direct check and saved
diagnosis retain their existing authorization and meaning.

Review shows the route's canonical name, kind, visibility, application,
device, applicable ports and protocol, proof rule and current observation.
Approval can withdraw serving eligibility. Existing certificate renewal has
its own checks and schedule. H112 application binding and public consent
remain separate.

## DNS boundary

Default to disabled. The operator sets `ANIMA_ROUTES_CHECK_PUBLIC_NAMESPACE`
and `ANIMA_ROUTES_CHECK_PUBLIC_RESOLVER` to an approved public DNS suffix and
a fixed public IP address for the external recursive resolver. The resolver
uses DNS port 53. Set both values to enable the executor. Scope uses a DNS label boundary and excludes protected Hub and
cookie namespaces. Reject absent or incompatible configuration, private and
split-horizon resolver policy, and unprovable external scope. The caller
cannot supply the resolver, hostname, address, port, record type or DNS
provider.

Bind the review to the exact route registration, complete stored shape,
enrolled endpoint version if applicable, proof generation, rule and token
generation, and Hub DNS policy. Use protected comparison values for redirect
destinations, machine addresses, resolver addresses and proof tokens. Recheck
the binding after locks and before committing an observation.

The configured public address rule asks A and AAAA for the absolute
registered name and compares all replies from both families with its exact
canonical public address. One matching answer cannot override a different
answer or unresolved family. The Hub-bound token rule asks TXT for the
validated absolute `_anima.<route>` owner and checks the exact current
challenge. There is no fallback. Use at most two questions, one attempt per
question and one DNS-over-TCP fallback per question to the same configured
resolver. Allow up to 64 retained answers and 16 KiB decoded answer data in
total. Exceeding a bound produces a failed observation. The Hub performs no
alias chasing, device checks, HTTP/TLS probes or DNS writes.

## One attempt and one result

In one short transaction, lock and recheck the account, originating grant,
browser session, route snapshot, policy and revision. Read authoritative time
after locks. Consume the unused TOTP step and persist one attempt. Its
deadline is the earliest applicable request or credential expiry or the
10-second action budget. Release database locks before resolving. The attempt
owner rechecks time before any query. A duplicate approval or process restart
has no right to execute the attempt. An expired in-flight attempt becomes
terminal INDETERMINATE. It has no proof update.

Finish in one transaction after checking attempt ownership, generation,
originating permission and idle or absolute expiry, reviewer session,
current route and policy, and authoritative clock. Discard a result if the
authorization window closes. A stale but authorized attempt may record
NOT_APPLIED without a proof change. A resolver timeout within the authorized
window counts as one unsuccessful observation. Use the existing proof
transition and consecutive failure rules. The same version fence applies to
the direct and scheduled proof writers. A superseded or missing route cannot
commit any proof observation.

CHECKED alone has a receipt. The proof update, check time, observed blocker,
bounded receipt and audit entry commit together. Audit failure rolls back the
proof update. NOT_VERIFIED states only that this observation failed to verify
ownership. A null blocker means the committed snapshot reported none.
Current serving state comes from the existing route query. A same-ID read or
approval retry reauthorizes and returns the original immutable result. A new
check needs a new explicit request and operator review.

Request and result surfaces omit DNS answers, proof token, resolver address,
provider response, redirect destination, target address, certificates and
credentials. Audit records carry bounded IDs, revision, timestamps, fixed
outcome and proof only. CLI `route check --prepare` and `route check-status`,
MCP `anima_route_check` and `anima_route_check_status`, and browser review all
use the same Hub request and receipt.

## Verification

Use disposable DNS fixtures for authority, same-origin and step-up, bounded
name and resolver policy, route or credential drift, all proof transitions,
and competing proof writers. Verify atomic rollback on audit or receipt
failure. Cover concurrent approvals, loss before or after DNS, no repeated
calls, version-matched replay and the exact CLI and MCP projections. Live DNS
checks require separate authorization.
