# Hosting web-route requests

| Item | Value |
| --- | --- |
| Document | H109 K1 private pending-route handoff under CON-001 |
| Version | 1.0 |
| Date | 2026-12-11 |
| Status | Approved by the operator in [R-NEW-hostingprivateroute](../docs/rulings.md#r-new-hostingprivateroute--review-a-pending-private-web-route). |

## Proposed operation and scoped receipt

```graphql
input HostingRouteProposalInput {
  name: String!
  applicationId: ID!
  deviceId: ID!
  publishedPort: Int!
  access: ApplicationRouteAccess = PRIVATE
}

input HostingRouteApprovalInput {
  id: ID!
  revision: Int!
  totpCode: String!
}

enum HostingRouteRequestState { PENDING_REVIEW EXPIRED REGISTERED }

enum HostingRouteRequestBlocker { OPERATOR_APPROVAL_REQUIRED HOSTED_APPROVAL_UNAVAILABLE }

type HostingRouteRequest {
  id: ID!
  revision: Int!
  expiresAt: DateTime!
  state: HostingRouteRequestState!
  blocker: HostingRouteRequestBlocker
  reviewPath: String!
  name: String!
  applicationId: ID!
  deviceId: ID!
  deviceName: String!
  publishedPort: Int!
  access: ApplicationRouteAccess!
  sameSiteAsHub: Boolean!
  routeId: ID
  waitsFor: ApplicationRouteWait
}

extend type Query {
  hostingRouteRequest(id: ID!): HostingRouteRequest
  hostingRouteReview(id: ID!): HostingRouteRequest
}

extend type Mutation {
  prepareHostingRouteRequest(input: HostingRouteProposalInput!): HostingRouteRequest!
  approveHostingRouteRequest(input: HostingRouteApprovalInput!): HostingRouteRequest!
}
```

A key needs write scope and the explicit `HOSTING_ROUTE_REQUEST` grant to
prepare and read its own request. An authorized Login or CommandLine session
can prepare and read its exact originating request. Check the current
credential on each read. A missing and a foreign ID have the same absence.
The exact review and submit roots are browser-only and refuse every API key.
Use the existing same-origin and separate signed-in browser requirements
from [H65](hosting-requests.md#h65-operator-handoff). The result exposes
only the request and exact route receipt. It contains no workstation address,
proof token, provider credential, file or log.

## Pending private registration

The first executor accepts private HTTPS web routes only and uses existing
protected-name rules. Compare the managed application registry identity and
the machine record with the authorized inventory's published host TCP port.
An exposed-only port, UDP port, container-side port or the same port on a
different application member does not qualify. Bind the reviewed hostname,
application, machine, port, stored endpoint version and visibility. Review
shows the same-site warning if it applies. An absent or ambiguous observation
refuses the request.

On a self-hosted Hub the operator presents a fresh one-use authenticator
code for the reviewed revision. Recheck the current account, browser,
requester scope, expiry, binding, inventory and endpoint version. Apply the
existing route admission rules. If the existing target resolver looks up
the enrolled machine's hostname, recheck the stored endpoint version
afterwards. Reject drift without replacing the target. Commit one pending
route ID and audit receipt together. Replay returns the committed receipt.
Requests on a hosted Hub cannot execute through this approval path.

Registration returns the authoritative route blocker. Keep the new
`application_recorded` flag false. The trusted serving record belongs to
H112. A synthetic test advances proof and checks the application-record
blocker. This operation triggers no DNS checks, DNS changes, certificates,
provider action, machine consent or serving. Public submission, redirect and
stream requests and route replacement stay outside this executor.

CLI `route add --prepare` and MCP `anima_route_add` prepare one exact request.
`route request-status` and `anima_route_request_status` read the same ID. Existing direct CLI submission and
its existing authority stay available. The browser shows the exact pending
route and its authoritative blocker after approval.
