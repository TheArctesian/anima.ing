# Hosting route removal requests

| Item | Value |
| --- | --- |
| Document | H113 K1 private operator handoff under CON-001 |
| Version | 1.0 |
| Date | 2026-12-11 |
| Status | Exact K1 and disposable implementation authorized under [R-NEW-hostingrouteremoval](../docs/rulings.md#r-new-hostingrouteremoval--exact-route-removal-handoff). |

## Existing authority and effects

The existing K1 mutation `removeApplicationRoute(id)` returns the deleted route ID. API keys and builder credentials cannot invoke it. R-384 deliberately allows the ordinary Login path without fresh step-up, even when the caller declares an agent. H113 would add a separate browser-reviewed request path. It would carry no new bearer execution authority and leave the direct mutation unchanged unless the operator separately revises R-384.

The existing transaction deletes one `routes.route` row and writes its removal audit entry. Its route-bound local certificate, sealed private key and traffic counters cascade from that row. There is no certificate revocation, DNS write, tunnel operation, daemon job, application deletion or volume operation. Browser review should disclose the local cascade without promising deletion or cleanup of shared resources. The receipt proves removal of the stored route ID. Existing connections may run until their own session ends.

Removal does not change the managed application registry. An application ID identifies the linked application and does not assert that an application-removal blocker was cleared. The route target is immutable under SF-233. Re-adding a name creates a new route ID. H108 provides the route kind, access, hostname, app and machine IDs, ports, proof, current blocker, observed certificate expiry and traffic. These observations can inform review. A running proof or certificate job, a missing managed-application record, or a route that never served does not by itself prevent safe deletion of that exact route. The browser labels the application and machine as the route’s stored association.

## Exact K1 contract

```graphql
extend type Query {
  hostingRouteRemovalCapability: HostingRouteRemovalCapability!
  hostingRouteRemovalRequest(id: ID!): HostingRouteRemovalRequest
  hostingRouteRemovalReview(id: ID!): HostingRouteRemovalReview
}

extend type Mutation {
  prepareHostingRouteRemoval(input: HostingRouteRemovalInput!): HostingRouteRemovalRequest!
  approveHostingRouteRemoval(input: HostingRouteRemovalApproval!): HostingRouteRemovalRequest!
}

input HostingRouteRemovalInput {
  routeId: ID!
  expectedName: String!
  applicationId: ID!
  deviceId: ID!
}

input HostingRouteRemovalApproval {
  id: ID!
  revision: Int!
  reviewDigest: String!
  totpCode: String!
}

enum HostingRouteRemovalState { PENDING_REVIEW REMOVED EXPIRED }
enum HostingRouteRemovalBlocker { OPERATOR_APPROVAL_REQUIRED HOSTED_APPROVAL_UNAVAILABLE }
enum HostingRouteRemovalReviewIssue { TARGET_CHANGED_OR_MISSING }
enum HostingRouteLocalRecord { CERTIFICATE_AND_KEY TRAFFIC_COUNTERS }

type HostingRouteRemovalCapability {
  canPrepare: Boolean!
  canApprove: Boolean!
  blocker: HostingRouteRemovalBlocker
}

type HostingRouteRemovalRequest {
  id: ID!
  revision: Int!
  expiresAt: DateTime!
  reviewPath: String!
  state: HostingRouteRemovalState!
  blocker: HostingRouteRemovalBlocker
  receipt: HostingRouteRemovalReceipt
}

type HostingRouteRemovalReceipt {
  routeId: ID!
  removedAt: DateTime!
}

type HostingRouteRemovalReview {
  request: HostingRouteRemovalRequest!
  target: HostingRouteRemovalTarget
  reviewDigest: String
  issue: HostingRouteRemovalReviewIssue
}

type HostingRouteRemovalTarget {
  routeId: ID!
  name: String!
  kind: ApplicationRouteKind!
  access: ApplicationRouteAccess!
  applicationId: ID!
  deviceId: ID!
  port: Int
  listenPort: Int
  protocol: String
  redirectHost: String
  waitsFor: ApplicationRouteWait
  localRecords: [HostingRouteLocalRecord!]!
}
```

### Preparation and scoped reads

The dedicated write-key permission `HOSTING_ROUTE_REMOVAL_REQUEST` is new non-execution authority, beyond the direct API-key capabilities under R-384. It permits blind proposal creation and exact-credential status only. Existing Hosting, route-add and read permissions grant no removal-request access. Login and linked CommandLine credentials can prepare and read their own request under the H65 principal rules. Builder, read-only and ordinary key credentials refuse. Use MCP Ask/Off as for H65 preparation. Preparation accepts one exact route ID, normalized expected hostname, application ID and machine ID supplied through previously authorized context. Apply existing name syntax, a 30-minute expiry, an operator/requester binding and a canonical proposal digest. Use H65’s maximum of 50 live proposals per operator and single-target inputs. Store no secret or provider input. Keep the target IDs as inert values without live route, application or machine foreign keys or target-based uniqueness. The route cascade must preserve the receipt.

Preparation does not resolve the route or report whether the ID or name exists. The requester obtains all four target identifiers through an existing authorized read or from their operator. Valid-looking unknown and foreign targets have the same preparation result. Status is available only to the exact live originating credential and returns null for an unknown or foreign request ID. The result exposes neither route inventory nor the reviewer’s details. A request with no committed receipt expires. Retain a successful receipt under the bounded H65 cleanup policy while its exact originating credential remains eligible.

### Browser review and execution

Only an independent same-origin User browser with write scope and existing removal authority can read review details or approve. Match the existing route ID, normalized hostname, and the app and machine IDs stored on that route to the operator’s proposal. An absent or mismatched target yields the same fixed issue and provides no approvable digest. The browser shows the exact hostname, application and machine linkage, listening endpoint or redirect destination hostname, existing serving blocker, and per-route certificate/key and counter deletion when those records are observed. Redirect paths and query strings, proof tokens, sealed material and machine or provider errors stay out of the new projection.

Review carries a domain-separated authenticated digest bound to the Hub, operator, request ID and revision, the exact route and its stored app/machine endpoint, and the presence of any reviewed route-local certificate/key record. Proof, counts and the resulting serving blocker are current observations. The first exact request does not enumerate dependency links, resolve an external hostname, or query credentials. If an application no longer has a live registry entry, present its stored route association as such and avoid promising live app metadata. Remove only by the original route ID.

A later browser-only review enhancement may show authoritative inbound redirects, with a separately approved bounded host lookup and a decision about a dependency fence. An inventory snapshot in the existing direct browser flow may show links it already read as advisory context. The first handoff omits dependency observations from its request and approval inputs.

On a self-hosted Hub use [H65’s approval policy](hosting-requests.md#h65-operator-handoff) for a separate signed-in browser, a fresh unused TOTP and failed-code throttle. Retain H65’s existing restriction to browser tokens without idle expiry. Lock the requester before the request, then recheck the requester’s current grant and effective expiry, including any idle deadline. Verify the reviewer session and action authority. Sample time after acquiring these locks. Recheck the minimum of the request, effective credential deadlines and fresh-factor window before commit.

For pending approval, lock the original route, compare every target field and recompute the exact revision and reviewed digest. Read certificate/key presence under the route lock and fence its change through existing transaction locks. Then call the existing single-route delete. Commit the deletion, one bounded receipt, the accepted digest and the audit together. Hosted execution awaits separate fresh-approval review. On replay, require the same request ID, revision and accepted digest under the current requester and reviewer checks. Return the committed receipt without reading the old route or consuming another TOTP. A concurrent direct deletion, changed target or newly registered route of the same name refuses the pending request.

### Transport, completion and acceptance

CLI `anima route remove --request <route-id> --name <hostname> --application <id> --device <id>` and MCP `anima_route_remove` with `{routeId, expectedName, applicationId, deviceId}` prepare the same request. CLI `anima route remove --status <request-id> [--watch]` and MCP `anima_route_remove_status` with `{id, watch?}` read the same scoped request and receipt. Preparation is a write tool and status is a read tool under the existing MCP policy. The underlying Hub still requires the explicit write-key grant for both. A watch reuses H65’s bounded polling rules and stops on `REMOVED`, `EXPIRED` or the client deadline. The direct CLI form keeps R-384. Neither MCP tool accepts direct execution or a TOTP. Generic execution remains outside the tool. The browser submits the exact reviewed request. After a successful receipt, the browser and ordinary direct CLI re-read the exact old route ID through the existing route read. Scoped agents re-read only their request/receipt. Failure to confirm the fresh read cannot be promoted to verified removal. A rebuilt route with the same name and a different ID remains untouched.

Test with disposable records. Cover same-operator sibling key, ordinary and builder refusal, read-only scope, cross-Hub browser credentials, hosted gating, revoked requester and reviewer, idle deadlines, mismatched digest and revision on replay, two concurrent approvals, response loss, direct removal during review, same-name replacement, a pending route and retained dependent records. Verify only the selected route and local route-owned material cascade, while a peer route, managed application, volumes and provider records stay unchanged. Record zero calls to DNS, certificate-provider, tunnel and daemon adapters. Compare the owner-side fresh read and agent-side scoped receipt without touching live routes.
