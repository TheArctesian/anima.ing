# Record: the contract text of step H330 a (the sign-in in front of a route)

| Item | Value |
| --- | --- |
| Document | The list of the contract text that step H330 a of [hosting-route-sign-in.md](../../proposals/hosting-route-sign-in.md) (version 2, Section 12) proposes, and of each place where that text differs from the design. It adds no requirement (PLN-010). |
| Version | 1 |
| Date | 2026-12-20 |
| Status | Written. It waits for a read by a reviewer separate from its writer, and then for the ruling of the operator (CON-001). No code is built from it. |
| Decisions | R-NEW-runtipidesigns decides OD-HOST-134 to OD-HOST-138 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md), each as its row recommends. Its item 4 changes item 4 of R-802. Its item 7 says that it accepts no contract text. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Where the text is

Each new text says "proposed by R-NEW-runtipidesigns (H330 a)" and "not contract until its ruling".

| Contract | Where | How |
| --- | --- | --- |
| K1 | [contracts/proposed/h330-k1.graphql](../../../contracts/proposed/h330-k1.graphql) | A new file, because K1 changes only in the same commit as the code of the hub. This is the form of `catalogue-registries.graphql` (R-826), which is kept in `contracts/` until task H7. The SDL composes with `schema.graphql` and passes the schema check of graphql-js. Task H330 b moves it into `schema.graphql` and deletes the file. |
| K2 | [contracts/database.md](../../../contracts/database.md), table "Ownership and ranges", row 1065 | In place. K2 already holds rows that wait for a ruling (row 1041, "waits for a ruling: R-335"). |
| K3 | [contracts/hub-domains.md](../../../contracts/hub-domains.md): the section "access", the two tables of allowed dependencies, and the new section "routes: the sign-in in front of a route" with the wire | In place. K3 already holds rows that wait for a ruling (`compute`, "waits for R-335"). |
| K7 | [contracts/conventions.md](../../../contracts/conventions.md): "Authentication transport" (the route cookies), "HTTP surface" (the row and the headers of `GET /routes/sign-in/go`), "Logging" | In place, with the marker in parentheses that K7 uses for its additions. The new text does not start with "Static file headers", which the browser test of the policy reads (`apps/client/browser/csp/k7-policy.ts`). |
| The proxy | [contracts/proposed/h330-route-proxy.md](../../../contracts/proposed/h330-route-proxy.md) | A new file. No contract of the proxy exists: the rules of the proxy are in Section 12.3 of the stage-2 proposal and in the code. Task H330 c moves it to a contract file of its own. |

## 2. The changes, by contract and section

| Contract | Section | Change |
| --- | --- | --- |
| K1 | `ApplicationRoute`, `ApplicationRouteInput` | `signIn`, only for `WEB`; the refusal of a name that a route had with no gate (OD-HOST-138 A); the R-802 note |
| K1 | `HostingRouteProposalInput`, `HostingRouteRequest` | `signIn`, bound by the request and shown by its review (H109) |
| K1 | New | `RouteSession`, `RouteSignInTicket`, `routeSessions`, `startRouteSignIn`, `endRouteSession`; the commands and the CMD-031 exclusion in the header |
| K2 | Row 1065, `routes` | `route.sign_in`; `open_name`; `sign_in_ticket`; `sign_in_grant`; `route_session` (12 hours at most, `idle_seconds` of HMD-062); `session_ends` with its trigger; the sweep; hashes only |
| K3 | `access` | `Identity::browser_session`, `browser_session_end` (it never writes `last_used_at`, HMD-062), `browser_cookie_session` |
| K3 | Allowed dependencies | `routes` adds `access` (four names), and the guards of the three new roots |
| K3 | `routes`, new section | Who gets a ticket; the ticket, the grant, `Redeem`, `Check`, the ends, the name with no worker, R-802 behind the gate; the Rust interface; the wire (`Named`, `Table`, `Redeem`, `Check`, `End`) |
| K7 | Authentication transport | `__Host-anima-route` and `__Host-anima-route-return`, host-only, set by the proxy |
| K7 | HTTP surface | The row `GET /routes/sign-in/go`, its headers, its `410` page; `/routes/sign-in` is a page of the web client |
| K7 | Logging | No ticket, grant, cookie value, hash or return path in a log |
| Proxy | All | The order of the rules; the paths of the gate; the flow; Fetch Metadata for siblings; the `Origin` of a WebSocket; `X-Frame-Options`; the cookies by exact name; the return path; the reader of the head of an answer; the check and its cache; long connections; the self-removing worker script; who passes (OD-HOST-134 A, OD-HOST-135 A); R-802 behind the gate; the short words |

## 3. Where the text differs from the design

| No. | Design | This text | Why |
| --- | --- | --- | --- |
| D1 | Section 12.1: a query `routeSignInTarget(route)` with `RouteSignInTarget` | Not added | `applicationRoute(id)` already gives the name, `signIn` and `waitsFor`. One root less needs no command (CMD-031). The hub keeps no name of an application that `applicationName` could give: the records of applications hold IDs. |
| D2 | `RouteSession` has no field for "this browser" | `RouteSession.current` | K1 has no list of browser sessions, so the client needs a mark for the sessions of the browser in front of the person (Section 12.6 of the design). |
| D3 | `HostingRouteRequest` is not changed | `HostingRouteRequest.signIn` | The H109 request binds what it registers and its review shows it. A request with `signIn` and a review with none would register a value that the person did not see. |
| D4 | Section 5: the hub keeps tickets in memory, and in the database when the hub runs more than one process | Always in the database (`sign_in_ticket`) | One rule, tested in one form; it answers F8 with no mode that a test does not see. |
| D5 | Section 12.2: no table for the names that served with no gate (Section 10.5, part 1, needs one) | `open_name`: each name of a `web` route that the hub added with `sign_in` false, also when the route is removed; the migration adds the names of the `web` routes that exist | The hub keeps no record of what served. A route that was added with no gate can serve, so the list is a little larger than "served", never smaller. It gives the cost that OD-HOST-138 A states: a route that gets the gate later gets a new name. No route serves before H112, so no older name is lost. |
| D6 | Section 7: "the hub raises a number" | `session_ends.generation`, raised by a statement trigger on `route_session` | A cascade from a deleted browser token (a `logout`) or a deleted route runs no code of `routes`; a trigger sees it. |
| D7 | Section 12.2: `route_session` has `hash` as its key and no ID | `id uuid unique` too | K7 asks for a UUID for each entity. The hash is not an ID to show in K1. |
| D8 | `route_session` has no idle field | `idle_seconds`, from the browser token | The 30 minutes of a hosted hub are counted on the route session apart (OD-HOST-137 A), with the same mark that `access.api_tokens` uses (migration 0031). |
| D9 | Section 12.4: `Named` gets only `sign_in` | `Named` gets `sign_in` and `route` (the route ID) | The `303` of step 3 names the route ID, and the proxy knows only the name and the application. |
| D10 | Section 12.4: `hub_origin` and `sessions` in each table; answers `{"refused":null}` and, for `End`, `{"ok":null}` | `hub_origin`, `sessions`, `sign_in` and `route` only when a name has `sign_in` true; `"refused"`; `End` answers the word `ok` | Each member of the wire is `deny_unknown_fields`, so a proxy that does not know a member refuses the table: a gated name never serves through a proxy with no gate, and a hub with no gated route works with an older proxy. `"refused"` is what serde writes for such a variant, and `ok` is what `Count` answers today. |
| D11 | Section 12.3: `GET /routes/sign-in/go` needs the ticket and the browser session that it names | Also the one `__Host-anima` cookie of that same browser session | F8: a ticket copied from a log of a reverse proxy then has no use in a different browser. The cookie is `Strict` and host-only; a navigation has no `Origin`, so the ticket takes the place of the check of `Origin`. |
| D12 | Section 7: `POST /.anima/sign-out` answers `303` to `/` | `200` with "Signed out of this site." | A `303` to `/` sends the browser to the page of the hub, which signs it in again at once while the session of the hub lives. |
| D13 | Section 10.2: the table of `Sec-Fetch-Site` covers the four values and its absence; the paths below `/.anima/` come first | Each other value gets `403`; the table also applies to `/.anima/continue` and `/.anima/sign-out`; only `POST /.anima/sign-in` and the worker script come before it | Fail closed for a value that a later browser could send. A sibling cannot then use `/.anima/continue` with the cookie. |
| D14 | Step 3: a navigation with no `Sec-Fetch-Site` and no cookie gets the continue page | The same, and `/.anima/continue` with no valid cookie always gets the `303` | Without this, the continue page and `/.anima/continue` send an old browser around in a loop. |
| D15 | Section 10.5: the proxy answers `Service-Worker: script` | Also `Sec-Fetch-Dest: serviceworker`; the exact script is written; it also loads each open page again | The header and the destination are both marks of a script of a worker. The design gave only the behaviour. A page that the old worker controls goes through the gate at once. |

## 4. Details that the design did not fix

- Status codes: `429` above the limit of redeems; `410` for a spent or old ticket; `502` for a head of an answer
  above the limits; `403` for a sign-out with no same origin.
- The value of the return cookie is the base64url of the bytes of the path and the query, because a cookie value
  cannot hold each character of a path. The proxy checks the path when it reads the cookie too, because a script of
  the application can write a cookie of that name.
- `Referrer-Policy: no-referrer` on the `303` to the hub, so that the path of the route host never reaches the hub.
- Each hash is the SHA-256 of the 32 bytes, not of the text; `session` on the wire is 64 lower-case hexadecimal
  digits.
- The ticket, the grant and the route cookie are 32 random bytes, sent as 43 base64url characters with no padding.
- `endRouteSession` uses `person_only` (a login, browser or command-line token) and writes an audit entry.
- The proxy reads `X-Frame-Options` and `frame-ancestors` only from enforced headers, not from
  `Content-Security-Policy-Report-Only`.

## 5. Open points for the reviewer

- **The placeholder.** R-NEW-runtipidesigns is defined only on the branch of PR #129. If that branch merges into
  `dev` before this one, the merge gives it a number, and this branch must use that number before its own merge;
  else the merge gives the same placeholder a second number (PLN-021).
- **The migration number.** 1065 is the next free number of 1060–1079 today; task H112 or H114 can take it first.
- **The trigger.** The text expects that a statement trigger on `route_session` fires for the rows that a foreign key
  cascade deletes. PostgreSQL runs triggers for those deletes; the test of H330 b must prove it.
- **An older proxy.** A failed read of the table keeps the last table (`main.rs`). A route that changes from no gate
  to the gate (task H114) can then serve with no gate until the proxy reads a table again. The hub and the proxy come
  in one release, but the text does not make the proxy drop a name when a read fails.
- **Audit.** The design writes no audit entry for a route sign-in. This text adds one only for `endRouteSession`.
  A redeem in `door.rs` has no request of a person, so an entry there needs its own form.
- **Hosted hub.** The return through the account site (Section 11.3 of the design, task H330 f) is for the private
  plan of the cloud service. Until then, on a hosted hub with no browser session, the person opens the application
  again after the sign-in.
