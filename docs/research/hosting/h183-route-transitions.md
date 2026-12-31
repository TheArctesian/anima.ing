# Record: route transitions after H109 to H114 (task H183)

| Item | Value |
| --- | --- |
| Document | A review record. It adds no requirement (PLN-010). |
| Version | 1.1 (corrections of the independent review) |
| Date | 2026-12-18 |
| Status | Review recorded. H183 waits for its own need, H112 for serving, and H112 waits for OD-HOST-87. The proposals of this record hold other tasks: H114 waits for OD-HOST-108 and OD-HOST-109, and the public redirects of H110 wait for OD-HOST-110 (Section 11). No proposal here serves a route. |
| Task | H183 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) |
| Reviewed | Branch `hosted/h183-route-transitions` from `origin/hosted/h178-delivery-revalidation` at `8ea4e6c44`: the routes domain ([routes.rs](../../../crates/hub/src/work/routes.rs), [model.rs](../../../crates/hub/src/work/routes/model.rs), [kinds.rs](../../../crates/hub/src/work/routes/kinds.rs), [consent.rs](../../../crates/hub/src/work/routes/consent.rs), [serving.rs](../../../crates/hub/src/work/routes/serving.rs), [door.rs](../../../crates/hub/src/work/routes/door.rs), [graphql.rs](../../../crates/hub/src/work/routes/graphql.rs)), the H109, H111 and H113 handoffs (`crates/hub/src/work/hosting/graphql/route_requests/`, `route_checks/`, `route_removals/`), migrations 1060, 1061, 1063, 1124, 1125 and 1126, the route proxy ([serve.rs](../../../crates/route-proxy/src/serve.rs), [https.rs](../../../crates/route-proxy/src/serve/https.rs), [tcp.rs](../../../crates/route-proxy/src/streams/tcp.rs), [listeners.rs](../../../crates/route-proxy/src/streams/listeners.rs), [withdrawal.rs](../../../crates/route-proxy/src/withdrawal.rs), [wire.rs](../../../crates/route-proxy/src/wire.rs)), `anima route` ([routes.rs](../../../crates/anima-cli/src/routes.rs), [remove.rs](../../../crates/anima-cli/src/routes/remove.rs)), the MCP route tools (`crates/anima-cli/src/mcp/tools/devices/applications/routes.rs` and `routes/`), the client ([checks.ts](../../../apps/client/src/lib/application-routes/checks.ts), the H113 review page), K10 Section 4 and 6.4.2 ([work-route.md](../../../contracts/work-route.md)), [hosting-route-requests.md](../../../contracts/hosting-route-requests.md), [hosting-route-check.md](../../../contracts/hosting-route-check.md) and [hosting-route-removal.md](../../../contracts/hosting-route-removal.md) |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Tests removed | 2026-12-30, by decision of the operator, before the real checks land: `h183_a_refused_replacement_keeps_the_old_binding_and_what_serves`. This record still cites them as the evidence of its review. Commit `ea201dfb4a` holds them. On 2026-12-31, by decision of the operator: `h183_a_replacement_after_the_route_changed_is_stale_and_a_proof_read_is_no_change` and the model `rehearse` (commit `ef8180b846` holds them). `h183_each_proof_read_advances_the_proof_generation` keeps the check of production code. |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It did not serve a route, start a proxy for traffic or open a door
to a machine. It used synthetic fixtures, disposable PostgreSQL databases and in-process doubles
only. It made no DNS read, no provider call and no change through the live `anima` command or
MCP tools. Two of the new hub tests test a model of the proposed H114 check, not production
code (Section 8). The other new tests run production code.

This record does not repeat the H172 and H173 records. It cites them:

- [H172](h172-link-channel.md) gives the route door tests and the latency of a withdrawal: the
  door ends a stream only after 300 seconds with no bytes, and the proxy reads the table each
  60 seconds (finding F4 of H172, matrix rows M13 and M23). Its task T3 proposes that the door
  ends the live streams of a withdrawn route.
- [H173](h173-wildcard-draft.md) gives the H109 view of a removed route (finding 4: state
  `REGISTERED` with `waitsFor` null) and the two-machine test: one observation proves only its
  route, and a removal keeps the route of the other machine (finding 7).

## 1. Result in short

- **Today a replacement is a removal and a new route** (SF-233, migration 1060 lines 4 and 5).
  When a rule refuses the new route, the name has no route. The test shows that a refused port
  after a removal leaves nothing that serves and no target. The new route has a new ID, a new
  token, no proof, no certificate and no consent. R-816 point 3 asks for the opposite: keep the
  old valid binding when a replacement fails.
- **A check of the candidate in a rolled-back transaction keeps the old binding.** The model runs
  the real `routes::add` rules as if the old route had gone, then rolls back. Six refusals and one
  valid candidate leave the stored routes, the served names, the served streams and each target
  equal to the values before. This is a model, not H114.
- **The proxy does not end an open connection when only the target changes.** Its key for a web
  name is the application, the access and the redirect address; for a stream it is the name, the
  application, the transport, the listen port and the access. Neither holds the route or its
  target. The tests show an open WebSocket and an open TCP stream that stay on the earlier machine
  after a replacement that keeps that key, while a new connection reaches the new machine.
- **The Hub does not know which redirects name a route.** A redirect keeps its address after the
  named route is removed, and it then sends visitors to the name of a different application when
  that application takes the name. Only the direct browser removal dialog shows such redirects,
  from its own inventory. The CLI, the MCP tools and the H113 review show none.
- **A redirect to its own name is accepted.**
- **The consent at the machine follows the port, not the name.** A second public name of a listed
  port has the consent at the next claim. K10 accepts this. A public redirect has no port, so no
  claim gives it the consent, and it never serves.
- **The target is fixed at add time and is never observed again.** H109 observes the machine
  again before it commits; the direct add does not. A move of one route of an application to a
  second machine is refused while the application has other routes on the first machine.
- **H111 checks vanish with the route.** The table of the checks cascades from the route. A
  removal or a delete-and-add replacement deletes the check request and its receipt.

## 2. Terms

| Term | Meaning in this record |
| --- | --- |
| Binding | The fields that a review pins: the name, the kind, the access, the application, the device, the port, the listen port, the protocol, the redirect address and the fixed address. |
| Replacement | A change of the hostname, the target (port or machine) or the access of one route (task H114). |
| Candidate | The binding that a replacement proposes. It does not serve before the swap. |
| Swap | The step that makes the candidate the route. Today no swap exists. |
| Inbound reference | Each thing that names a route from outside it: a redirect of this Hub, a link or bookmark of a person, a DNS record, a receipt or an audit entry. |

## 3. What exists for each layer (CMD-030)

| Layer | Replace | Remove | Redirects that name the route |
| --- | --- | --- | --- |
| Hub API | None. `addApplicationRoute` and `removeApplicationRoute` only ([graphql.rs](../../../crates/hub/src/work/routes/graphql.rs)). | Direct `removeApplicationRoute` (R-384); scoped `prepareHostingRouteRemoval` and `approveHostingRouteRemoval` (H113, R-839). | No read. `HostingRouteRemovalTarget` has `redirectHost` for a redirect route itself, not for redirects that point at it. |
| `anima` | None. `anima route remove <id>` then `anima route add`. | `anima route remove <id>` (direct); `anima route remove --request <id> --name --application --device` and `--status <id> [--watch]` (H113). | None. The prompt at [remove.rs:103](../../../crates/anima-cli/src/routes/remove.rs) names the application, its data, DNS and tunnel only. |
| MCP | None. `anima_route_add` prepares only a private web route (H109). | `anima_route_remove` prepares H113; `anima_route_remove_status` reads it. | None. |
| Client | None. "This Hub cannot change an existing route to public." ([checks.ts:62](../../../apps/client/src/lib/application-routes/checks.ts)). | The Remove dialog (direct) and the H113 review page. | The direct dialog only: `removalLinks` and `removalDetails` ([checks.ts:84-106](../../../apps/client/src/lib/application-routes/checks.ts)) list the redirects of its loaded inventory, advisory. The H113 review page shows none. |

## 4. Transition matrix

Each cell gives the behaviour of the code at the reviewed commit. "Test" names a test of
Section 9.

| Transition | Redirects | Live connections and streams | Inbound references | Current target | Consent at the machine |
| --- | --- | --- | --- | --- | --- |
| Removal (direct or H113) | A redirect route that is removed stops at the next table read. A redirect that names the removed route keeps serving (test R1). | The proxy ends open connections of the removed name at the next read, at most 60 s. A UDP stream ends when `keep_streams` stops its listener after that read (F2, code reading only). The door side toward the machine can stay open until the machine closes it or for 300 s with no bytes (H172 F4). | No Hub check. Receipts: H109 shows `REGISTERED` with `waitsFor` null (H173 finding 4); H111 checks cascade away ([1126:21](../../../crates/hub/migrations/1126_hosting_route_check.sql)); the H113 receipt and the audit entries stay. | Removed with the row. | Removed with the row. |
| Replacement today: removal, then a new route | As removal; the new route is a new redirect if its kind is redirect. | As removal. A new connection after the add waits until the new route serves. | As removal. The new ID breaks each receipt that names the old ID. | Observed once at the add ([routes.rs:268](../../../crates/hub/src/work/routes.rs)). | False until the next claim lists the application and port (test C1). |
| Replacement today when the new route is refused | Nothing serves the name. | Ended at the next read. | As removal. | None (test P1). | None. |
| Hostname change (proposed H114) | The old name stops at the swap. A redirect from the old name exists only through a separate reviewed H110 request (proposed). | The old name leaves the table; its connections end at the next read. | Redirects that name the old name keep the old address (F3). | Unchanged. | Kept on the same route, or given at the next claim to a new route, as the port is the same (test C1). |
| Target change with the same name (proposed H114) | Unchanged. | Open WebSockets and TCP streams stay on the earlier target (tests W1 and S1, F2). UDP flows stay until the UDP idle time (F2, code reading only). New connections reach the new target. | Unchanged. | Must be observed again (F6). | A new port or machine needs its own entry in the claim of that machine. |
| Access change (proposed H114) | Unchanged. | Private to public or back changes the key, so open connections end at the next read (control of test W1). | Unchanged. | Unchanged. | Private to public waits for consent. Public to private needs none. |

## 5. Workflows

| Workflow | Exact command or tool | Permission or refusal | Structured reason | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Replace by removal and new route (today) | `anima route remove <id>`, then `anima route add --name --application --device --port [--kind --access]`; GraphQL `removeApplicationRoute`, `addApplicationRoute` | A login, browser or `anima` token (R-384). The add needs the second factor of the account on a self-hosted Hub. An API key and a builder token get `FORBIDDEN`. | The add refuses with the first rule: `Name`, `Kind`, `NoDevice`, `Target`, `Unresolved`, `OtherTarget`, `NameTaken` or `ListenPortTaken` ([routes.rs:67-110](../../../crates/hub/src/work/routes.rs)). | After a refusal the old route is already gone. Correct the input and add again; publish the new token and wait for proof, consent and a certificate. | P1 |
| Replace (proposed H114) | Proposed `anima route plan` and `anima route replace`; MCP `anima_route_plan` and `anima_route_replace` (prepare only) | Proposed: an opted-in requester prepares; a separate same-origin browser approves with a fresh TOTP (the H65 pattern). | Proposed: `STALE` when the binding changed after the review; the add rule of the candidate otherwise. | Prepare again from the current route. The old route stays as it was. | P2, P3 (model) |
| Remove with redirects that name the route | `anima route remove <id>`; `anima route remove --request …`; `anima_route_remove`; the browser dialog | As above. H113 needs the opted-in requester and the browser approval (R-839). | No refusal: the Hub has no inbound read. | Not applicable. | R1 |
| Add a redirect to its own name | `anima route add --kind redirect --redirect-to https://<own name>/` | Accepted. | None. | Not applicable. | R2 |
| Consent after a name change | The claim of the device (`publicPorts`, K10 Section 4) | Set by the claim only. | The consent follows the application and the port. | The next claim, at most the claim interval. | C1 |
| Live connection during a target change | None: the proxy reads the table each 60 s | No withdrawal while the key stays the same. | None. | The connection ends by itself or after 300 s idle. | W1, S1 |
| H111 check of a route that is removed | `anima route check-status <id>`; `anima_route_check_status` | The status read gives the same absence as an unknown request ([hosting-route-check.md:87](../../../contracts/hosting-route-check.md)). | None. The row cascades away. | None. The receipt is gone. | None (from the DDL, Section 15) |

## 6. Findings

| ID | Finding | Where | Property or requirement |
| --- | --- | --- | --- |
| F1 | A replacement is break-before-make. A refused new route after a removal leaves the name with no route, and a valid one starts again from no proof, no certificate and no consent, with a new token. Under the token rule the person must publish a new TXT value. | [routes.rs:205-265](../../../crates/hub/src/work/routes.rs), [routes.rs:289](../../../crates/hub/src/work/routes.rs), migration 1060 lines 4 and 5 | Predictable; R-816 point 3 |
| F2 | The proxy key of a name or a stream holds no binding. A replacement that keeps the application, the access and the redirect address (web) or the name, the application, the transport, the listen port and the access (stream) does not end an open WebSocket or TCP stream. The connection stays on the earlier machine or port until it ends, or for 300 s with no bytes (H172 F4). A UDP flow ends only when its listener stops: the listener drops its flows when its task ends ([udp.rs:57](../../../crates/route-proxy/src/streams/udp.rs), [udp.rs:246-255](../../../crates/route-proxy/src/streams/udp.rs)), and `keep` stops only a listener whose key changed or left ([listeners.rs](../../../crates/route-proxy/src/streams/listeners.rs)). So a replacement that keeps the stream key keeps each UDP flow on the earlier machine until the UDP idle time, and a UDP stream that leaves the table ends at the next `keep_streams`. The UDP part comes from code reading only; no test covers it. | [serve.rs:30-35](../../../crates/route-proxy/src/serve.rs), [serve.rs:195-211](../../../crates/route-proxy/src/serve.rs), [https.rs:96](../../../crates/route-proxy/src/serve/https.rs), [tcp.rs:68-75](../../../crates/route-proxy/src/streams/tcp.rs), [udp.rs](../../../crates/route-proxy/src/streams/udp.rs), [wire.rs:80-88](../../../crates/route-proxy/src/wire.rs) | Predictable; R-816 point 3, R-835 |
| F3 | The Hub has no read of the redirects that name a route. A redirect keeps its address after the named route is removed, and then sends to the route of a different application that takes the name. The direct browser dialog shows the redirects of its inventory as advice; the CLI, the MCP tools, the H113 review page and its CLI and MCP status show none. | [kinds.rs:300-322](../../../crates/hub/src/work/routes/kinds.rs), [checks.ts:84-106](../../../apps/client/src/lib/application-routes/checks.ts), [remove.rs:103](../../../crates/anima-cli/src/routes/remove.rs), [hosting-route-removal.md:105-107](../../../contracts/hosting-route-removal.md) | Composable; CMD-030, R-839 |
| F4 | A redirect to its own name, or two redirects to each other, are accepted. The browser follows the loop until it stops. No machine is reached, so the effect is a broken name only. Test R2 covers the redirect to its own name; the two-step loop comes from code reading only. | [kinds.rs:300-322](../../../crates/hub/src/work/routes/kinds.rs) | Predictable; H110 |
| F5 | The consent follows the application and the port of the claim. A second public name of a listed port has the consent at the next claim with no new step at the machine; K10 accepts this ([work-route.md:513-514](../../../contracts/work-route.md)). "Recheck consent" of R-816 for a hostname change is therefore only a new claim. A public redirect has no port, so each claim sets its consent to false, and it never serves. | [consent.rs:58-66](../../../crates/hub/src/work/routes/consent.rs), [work-route.md:211-221](../../../contracts/work-route.md) | Predictable; R-828, R-816 point 3, H110 |
| F6 | The target is resolved once at the add and never observed again. The H109 approval adds the route and then compares the device revision, the application binding, the same-site value and the target address, and rolls back on a change; the direct add does none of this. The one-device rule refuses a move of one route while the application has other routes on the first machine, with "the application already has routes to a different device". The direct removal reads the route for its audit entry outside its transaction, before the delete, on the rule that a target never changes after the add. An in-place H114 change breaks that rule, so that read must move under the lock of the delete. | [routes.rs:219-233](../../../crates/hub/src/work/routes.rs), [approval.rs:190-224](../../../crates/hub/src/work/hosting/graphql/route_requests/approval.rs), [graphql.rs:240-244](../../../crates/hub/src/work/routes/graphql.rs) | Predictable; SF-233, R-816 point 3 |
| F7 | `proof_generation` advances at each proof read, because the trigger covers `proof`, `failed_reads` and `checked_at`. The Hub reads each proof each 10 minutes, so it cannot fence a review that waits for a person. The H113 digest pins the binding fields and the record of a certificate instead. | migration 1126 trigger, [route_removals/approval.rs:181](../../../crates/hub/src/work/hosting/graphql/route_removals/approval.rs) | Predictable |
| F8 | Receipts that name a route ID do not agree after a removal. H109 keeps the ID with no foreign key and reads `REGISTERED` (H173 finding 4). H111 cascades: the request and its 24-hour receipt are deleted with the route. H113 and the audit entries stay. A delete-and-add replacement gives a new ID, so each receipt names a route that is gone. | [1124:8](../../../crates/hub/migrations/1124_hosting_route_requests.sql), [1126:21](../../../crates/hub/migrations/1126_hosting_route_check.sql), [hosting-route-removal.md:14](../../../contracts/hosting-route-removal.md) | Predictable; R-865, R-866 |
| F9 | A staged candidate cannot be a second row of `routes.route` when it keeps the name or the listen port: the name is unique and the listen port has the unique index `route_listen_port`. The model shows that the add rules give the right answer when they run after the removal in the same transaction. | migrations 1060 and 1061 | Composable |

The H113 contract says "Existing connections may run until their own session ends"
([hosting-route-removal.md:14](../../../contracts/hosting-route-removal.md)). The proxy ends them
earlier, at the next table read. The code is stricter than the text; there is no conflict.

## 7. Accepted contract (in force)

- SF-233: the target is fixed when the route is added; a change is a removal and a new route.
- R-816 point 3: H114 may replace a hostname, a target or the access after operator review,
  rechecks proof and consent as required, and keeps the old valid binding when a replacement fails.
- R-828 (K10 0.8): the consent follows the application and the port of the claim; the list is
  never a reason to add a route, to change a target or to make a private route public; the proxy
  closes open connections and streams when the consent becomes false.
- R-839 (H113): removal by the exact route ID; inbound redirects need their own review; the
  first request has no dependency links.
- R-865 (H109): private web only; public submission, redirects, streams and replacement stay
  outside it.
- R-866 (H111): unknown, foreign and unreadable requests give the same absence.
- R-815, R-835: a public route needs an observed port and a separate revocable consent; serving
  needs a connection bound to the exact deployment, machine and port. H112 is not approved.

## 8. The model of the failed replacement

The tests `h183_a_refused_replacement_keeps_the_old_binding_and_what_serves` and
`h183_a_replacement_after_the_route_changed_is_stale_and_a_proof_read_is_no_change` in
[replacement.rs](../../../crates/hub/tests/it/route_transitions/replacement.rs) test a model, not
production code. The file header says so. The function `rehearse` locks the reviewed route by
its ID, compares its binding with the review, runs the real `routes::remove` and `routes::add` in
one transaction, and always rolls the transaction back.

Assumptions of the model:

1. The review pins the route ID and the fields of its binding (Section 2). A proof read is not a
   change of the binding.
2. The candidate meets the rules of `routes::add` of today, unchanged, as if the old route had
   gone.
3. A candidate that passes is only a candidate. The model does not make the swap, and nothing
   serves the candidate before its own proof, consent, record and certificate.
4. One transaction holds the lock and the check.

The model has no stream candidate: no case keeps the listen port of a stream or meets
`ListenPortTaken`. The add rules give those refusals (`routes/tests/streams.rs`), but this
record does not rehearse them in the model.

Delete the model and its two tests when the tests of the real H114 replacement land.

Results:

| Case | Candidate | Result | Old binding and serving |
| --- | --- | --- | --- |
| A public service port | photos, docker-host, public, 5432 | `Rule(Target)` | Unchanged |
| A session port | photos, docker-host, private, 22 | `Rule(Target)` | Unchanged |
| No such device | photos, a random device | `Rule(NoDevice)` | Unchanged |
| A second machine | photos, ollama, public, 3000, while a private stream of the application stays on docker-host | `Rule(OtherTarget)` | Unchanged |
| A name of another application | `blog.example.com` | `Rule(NameTaken)` | Unchanged |
| The name of the hub | `hub.anima.ing` | `Rule(Name)` | Unchanged |
| A valid candidate, not swapped | photos, docker-host, public, 3001 | Accepted, address `10.10.0.21:3001`, waits for proof | Unchanged |
| The route was removed and added again after the review | photos, 3001 | `Stale` | The new route unchanged |
| A proof read after the review | photos, 3001 | Accepted | Not compared: the dry run is rolled back |
| A different replacement changed the port in place after the review (SQL stands in for its swap) | photos, 3001 | `Stale` | Not compared |

"Unchanged" means that four values are equal before and after: each stored `Route` (with its
token, proof, consent and certificate state), the names that `served` gives, the streams that
`served_streams` gives, and the target that `target_of` gives for each route.

## 9. Tests

New tests:

| ID | Test | Kind | File |
| --- | --- | --- | --- |
| P1 | `h183_a_removal_then_a_refused_route_leaves_the_name_with_nothing` | Production code | [replacement.rs](../../../crates/hub/tests/it/route_transitions/replacement.rs) |
| P2 | `h183_a_refused_replacement_keeps_the_old_binding_and_what_serves` | Model | same |
| P3 | `h183_a_replacement_after_the_route_changed_is_stale_and_a_proof_read_is_no_change` | Model | same |
| R1 | `h183_a_redirect_keeps_its_destination_when_the_named_route_leaves_or_changes_hands` | Production code | [references.rs](../../../crates/hub/tests/it/route_transitions/references.rs) |
| R2 | `h183_a_redirect_to_its_own_name_is_accepted` | Production code | same |
| C1 | `h183_the_claim_gives_consent_by_port_so_a_new_name_has_it_and_a_redirect_never` | Production code | same |
| W1 | `h183_a_websocket_stays_on_the_replaced_machine_while_the_entry_is_unchanged` | Production proxy code, double of the hub | [replacement.rs](../../../crates/route-proxy/src/tests/replacement.rs) |
| S1 | `h183_a_tcp_stream_stays_on_the_replaced_machine_while_its_stream_route_is_unchanged` | Production proxy code, double of the hub | same |

The hub tests share [route_transitions.rs](../../../crates/hub/tests/it/route_transitions.rs):
the devices fixture (literal addresses, no DNS), a DNS double that holds the proof record of each
route, an issuer double and the test vault. As in the tests of the routes domain, SQL sets
`application_recorded` (task H6 is not built) and, where a test says so, the consent at the
machine. C1 uses the real `consent::at_claim`. W1 and S1 drive the proxy through `answer` with an
in-memory client and through a stream listener on a loopback port that the system chooses; the
hub and the two machines are doubles. No test serves a route to a network.

P1, R1, R2, W1 and S1 record a gap of today. When H114, T1, T2 or T3 land, those tests change with
the code. C1 records an accepted rule (the second name) and a fail-closed rule (the redirect).

Existing tests that this record uses and does not repeat: the consent tests of the routes domain
(`crates/hub/src/work/routes/tests/consent.rs`), the redirect and stream tests
(`routes/tests/streams.rs`), the H113 tests
(`crates/hub/tests/it/browser/hosting/removals.rs`, also
`h113_direct_deletion_and_same_name_replacement_refuse_the_stale_review`), the H173 two-machine
test (`route_check/two_machines.rs`), the H172 door test (`routes/tests/door.rs`) and the client
test "H113: review names only the relevant known inbound redirects"
(`apps/client/src/lib/application-routes/tests/route.test.ts`).

## 10. Mutations

Each mutation was made in place, the named tests ran with `--no-fail-fast`, and the file was
restored. M1 and M2 ran one at a time. M3 ran alone, before the test files were committed, and
the test file was restored from a saved copy and compared with it. M4, M5 and M6 touch three
different tests and ran together in one build; each failure is at the assertion of its own
mutation, and the other three tests passed. After M1, M2 and M4 to M6 each file was restored
with `git checkout -- <file>`, and the clean runs passed again.

| ID | File and change | Guard | Tests run | Result |
| --- | --- | --- | --- | --- |
| M1 | [serve.rs](../../../crates/route-proxy/src/serve.rs) `withdrawn`: `self.entry(name).as_ref() == Some(entry)` to `self.entry(name).is_some()` | A changed entry ends an open connection | W1, S1 | W1 failed: "a changed entry ends the open WebSocket at the read: Elapsed(())". S1 passed. |
| M2 | [serve.rs](../../../crates/route-proxy/src/serve.rs) `stream_withdrawn`: the presence check to `true` | A stream that leaves the table ends | W1, S1 | S1 failed: "a stream that leaves the table ends at the read". W1 passed. |
| M3 | Model `rehearse`: `tx.rollback()` to `tx.commit()` | The check keeps nothing | P1, P2, P3, R1, R2, C1 | P2 failed at its first case: "assertion `left == right` failed: a public service port", as the committed removal took the old route. The other five passed. |
| M4 | Model `rehearse`: `binding(&current) != binding(old)` to `false`, so only a missing route ID is stale | A changed binding is stale | same | P3 failed at its last case (`replacement.rs:262`): the candidate was accepted after the port changed in place. The other five passed. |
| M5 | [routes.rs:230-233](../../../crates/hub/src/work/routes.rs): the one-device check removed | `OtherTarget` | same | P2 failed at the case "a second machine": the candidate on `ollama` was accepted. The other five passed. |
| M6 | [consent.rs:64](../../../crates/hub/src/work/routes/consent.rs): `is_some_and` to `is_none_or`, so a route with no port has the consent | A public redirect never has the consent | same | C1 failed (`references.rs:149`): "a public redirect has no port, so no claim gives it the consent". The other five passed. |

## 11. Questions for the operator

These are rows of the open decisions of the plan. Each holds a task until the operator decides.

- **OD-HOST-108.** The form of the H114 replacement. A: a staged candidate outside
  `routes.route`, checked with the add rules after a removal in a rolled-back transaction,
  proven, consented and certified on its own, then swapped in one locked transaction that keeps
  the route ID and advances a binding revision. B: the same, but the swap makes a new route ID
  and the old ID ends with a receipt. C: no replacement; keep removal and a new route.
  Recommendation: A. A and B change SF-233 and the text "fixed when the name is added; a change
  is a removal and a new route" (migration 1060 lines 4 and 5, K2 `database.md`). C goes against
  R-816 point 3 and against "Avoid delete and recreate" of the H114 row.
- **OD-HOST-109.** The redirects that name a route, at removal and at a hostname change.
  A: a Hub read of the redirect routes of this Hub whose address host is the name, shown as advice
  in the browser, `anima route show` and `remove`, `anima_route_get` and the H113 and H114
  reviews. B: A, and the removal is refused while such a redirect exists. C: keep the advice of
  the client inventory only. Recommendation: A. Links, bookmarks and DNS records outside this Hub
  stay unknown, and the review says so.
- **OD-HOST-110.** A public redirect has no port, so no claim gives it the
  consent, and it never serves. A: a public redirect takes the consent of its application on its
  device when the claim lists any port of that application. B: a public redirect needs no consent
  at the machine, as it reaches no machine. C: keep it as it is: no public redirect serves.
  Recommendation: A. It keeps a public redirect behind the consent of the machine for its
  application (the scope of R-828). A new redirect name needs no new step at the machine: it gets
  the consent from any listed port of its application, as a second public name does (F5, C1).

## 12. Proposed contract diff (not applied, CON-001)

### 12.1 A new contract for H114 (`contracts/hosting-route-replacement.md`)

Task H114 builds this section, in the order Hub API, `anima route plan` and `replace`, MCP tools,
client. Its tests replace the model tests P2 and P3.

- Prepare names the route ID, the reviewed binding and the candidate: the name, the device, the
  port and the access. The kind stays the same in the first form.
- The Hub checks the candidate with the rules of a new route after the removal of the old one, in
  a transaction that it rolls back. For a new target it observes the machine, the container and
  the address as the H109 approval does.
- The Hub stores the candidate in a table of its own, not in `routes.route` (F9), with a new
  token when the name changes and the same token when the name stays.
- The candidate serves nothing before the swap. A new name needs its proof and its certificate. A
  public candidate needs the consent of its application and port in the claim of its device.
- The approval is the H65 form: a separate same-origin browser with a fresh TOTP and the review
  digest, as the H113 approval input has.
- The swap locks the route, compares the binding digest (the H113 form, F7), checks that the
  candidate is ready, and changes the route in one transaction with one audit entry.
- The swap copies the consent state of the candidate (`machine_consent` and
  `machine_consent_at`) into the route, because the consent is a value of each row. It never keeps
  the consent of the old binding for a new port or machine.
- A refusal, a stale binding or an expiry ends the request with a typed reason. The old route
  stays as it was.
- The receipt survives the route.

### 12.2 K1 (`contracts/schema.graphql`)

```graphql
# Proposed for H114 (OD-HOST-108). Not in the schema.
enum HostingRouteReplacementState { PENDING READY REPLACED REFUSED STALE EXPIRED }
enum HostingRouteReplacementBlocker {
  OPERATOR_APPROVAL_REQUIRED PROOF MACHINE_CONSENT APPLICATION_RECORD CERTIFICATE
}
input HostingRouteReplacementInput {
  routeId: ID!
  name: String
  deviceId: ID
  port: Int
  access: ApplicationRouteAccess
}
type HostingRouteReplacement {
  id: ID!
  revision: Int!
  state: HostingRouteReplacementState!
  blocker: HostingRouteReplacementBlocker
  current: HostingRouteRemovalTarget!
  candidate: HostingRouteRemovalTarget!
  # OD-HOST-109 A: advice only.
  inboundRedirects: [String!]!
  refusal: String
  expiresAt: DateTime!
}
# Mutation.prepareHostingRouteReplacement(input: HostingRouteReplacementInput!): HostingRouteReplacement!
# The same shape as HostingRouteRemovalApproval (H113).
input HostingRouteReplacementApproval {
  id: ID!
  revision: Int!
  reviewDigest: String!
  totpCode: String!
}
# Mutation.approveHostingRouteReplacement(input: HostingRouteReplacementApproval!): HostingRouteReplacement!
# Query.hostingRouteReplacement(id: ID!): HostingRouteReplacement
# OD-HOST-109 A, on ApplicationRoute: inboundRedirects: [String!]!
```

### 12.3 K2 (`contracts/database.md`; migration: next free number at implementation)

- A table `hosting.route_replacements` for the candidate, its state and its receipt, with no
  cascade from `routes.route`.
- A column `binding_revision` on `routes.route` that a trigger advances only when a binding field
  changes, not at a proof read.

### 12.4 The interface of the proxy (Section 12.3 of the stage 2 proposal, SF-231)

- `Named` and `StreamRoute` get the member `binding`, an opaque number that changes only when the
  binding changes. The proxy keeps it in its key, so a replacement ends the open connections and
  streams of the earlier binding at the next read (T2).
- `Table`, `StreamRoute` and `Named` are `#[serde(deny_unknown_fields)]`
  ([wire.rs:68, 81 and 100](../../../crates/route-proxy/src/wire.rs)). An older proxy refuses the
  table of a newer hub that sends `binding`. That fails closed, but it stops each route. Ship the
  hub and the proxy together, or give the member `#[serde(default)]` and send it only when the
  proxy is new enough.

### 12.5 K10 (`contracts/work-route.md`)

- No change for H114. OD-HOST-110 A or B adds one sentence to Section 4 for a
  public redirect.

## 13. Proposed follow-up tasks

The coordinator gives the numbers.

| ID | Task | Needs |
| --- | --- | --- |
| T1 | A Hub read of the redirects that name a route, in the browser, `anima route show` and `remove`, `anima_route_get`, the H113 review page and the H114 review. | OD-HOST-109 |
| T2 | The binding revision on the proxy table (Section 12.4), with H172 T3 for the live streams of the door. | H114 |
| T3 | Refuse a redirect to its own name with a typed reason; show a two-step loop as advice in the T1 read. | H110 |
| T4 | An H111 check of a removed or replaced route ends with a receipt "route removed" that lasts its 24 hours; no cascade. | R-866 owner |
| T5 | A move of an application with several routes to a second machine: one reviewed change of all its routes, or a refusal that names the other routes. | H114 |

No task is proposed for the H114 build itself: the H114 row already holds it (Section 12.1). No
task is proposed for the consent of a public redirect: it belongs to the separate redirect and
stream contract of the H110 row, which waits for OD-HOST-110.

## 14. Human checks

None. This record builds no function for a person to use. A check of a live WebSocket and a live
stream during a replacement through a real proxy, door and machine belongs to H114 and T2 after
H112 is approved.

## 15. What this review does not prove

- UDP flows during a replacement or a removal (F2) come from code reading only; no test sends a
  datagram.
- No real proxy process, door socket, link, machine, engine or container took part. W1 and S1
  use a double of the hub; the hub tests do not start the door.
- The H111 cascade (F8) comes from the DDL; no new test deletes a check row.
- The latency of a withdrawal on a real proxy (60 s read, 300 s idle) is H172 F4; this record did
  not measure it.
- The model does not prove the swap, the readiness of a candidate, or an expiry. It proves only
  that a check of the candidate with today's rules keeps the old binding and what serves.
- Links, bookmarks and DNS records outside this Hub are not readable by the Hub. No test covers
  them.
- No public route served in any test. Serving stays withheld until H112 is approved.

## 16. Commands and results

Each cargo command ran with `CARGO_INCREMENTAL=0` in the worktree of the branch, with
`DATABASE_URL` unset. `df -h /` showed more than 100 GB free before each build.

| Command | Result |
| --- | --- |
| `cargo nextest run -p anima-hub --test it --no-run` | Pass (warm build) |
| `cargo nextest run -p anima-route-proxy -E 'test(/h183/)'` | Pass: 2 tests |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/h183/)'` | Pass: 6 tests |
| `cargo fmt -p anima-hub -p anima-route-proxy` | Formatted the new files only |
| `cargo clippy -p anima-route-proxy -p anima-hub --tests -- -D warnings` | First runs failed (`trivially_copy_pass_by_ref`, `unnecessary_wraps`, `type_complexity` in the new tests); after the corrections: pass |
| The same nextest commands with `--no-fail-fast` under M1 to M6 | Fail as Section 10 gives |
| The same nextest commands after the restore | Pass: 2 and 6 tests |
| `bun run quality:limits`, `quality:names`, `quality:imports` | Pass |
| `bun run quality:register`, then `bun run quality:documents` | Pass. The OD-NEW rows reach the operator queue when the merge numbers them. |
| `git merge --no-ff origin/hosted/h178-delivery-revalidation` (the base moved to `170e964d7`) | No conflict. The H183 hub tests pass again on the merged tree: 6 tests. |
| Version 1.1, after the corrections of the independent review: `cargo fmt --check`, the H183 proxy and hub tests, the same Clippy command, `quality:register`, `quality:documents`, `quality:limits`, `quality:names`, `quality:imports` | Pass: 2 and 6 tests; the operator queue lists OD-HOST-108, OD-HOST-109 and OD-HOST-110 |
