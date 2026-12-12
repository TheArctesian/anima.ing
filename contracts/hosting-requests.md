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
