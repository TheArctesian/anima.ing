# Record: the contract text of step H330 a (the sign-in in front of a route)

| Item | Value |
| --- | --- |
| Document | The list of the contract text that step H330 a of [hosting-route-sign-in.md](../../proposals/hosting-route-sign-in.md) (version 2, Section 12) proposes, and of each place where that text differs from the design. It adds no requirement (PLN-010). |
| Version | 4: the answers to the review [h330a-contract-review.md](h330a-contract-review.md), to its re-read and to its confirmation (Section 6) |
| Date | 2026-12-20 |
| Status | Accepted by R-NEW-signintext (operator, 2026-12-22, CON-001), after three reads of a separate reviewer ([h330a-contract-review.md](h330a-contract-review.md), final verdict: ready for the ruling). No code is built from it yet. |
| Decisions | R-NEW-runtipidesigns decides OD-HOST-134 to OD-HOST-138 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md), each as its row recommends. Its item 4 changes item 4 of R-802. Its item 7 says that it accepts no contract text. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Where the text is

Each new text says "proposed by R-NEW-runtipidesigns (H330 a)" and "not contract until its ruling".

| Contract | Where | How |
| --- | --- | --- |
| K1 | [contracts/proposed/h330-k1.graphql](../../../contracts/proposed/h330-k1.graphql) | A new file, because K1 changes only in the same commit as the code of the hub. This is the form of `catalogue-registries.graphql` (R-826), which is kept in `contracts/` until task H7. The SDL composes with `schema.graphql` and passes the schema check of graphql-js. Task H330 b moves it into `schema.graphql` and deletes the file. |
| K2 | [contracts/database.md](../../../contracts/database.md), table "Ownership and ranges", rows 1065 (`open_name`, task H112) and 1066 (task H330 b) | In place. K2 already holds rows that wait for a ruling (row 1041, "waits for a ruling: R-335"). |
| K3 | [contracts/hub-domains.md](../../../contracts/hub-domains.md): the section "access", the two tables of allowed dependencies, and the new section "routes: the sign-in in front of a route" with the wire | In place. K3 already holds rows that wait for a ruling (`compute`, "waits for R-335"). |
| K7 | [contracts/conventions.md](../../../contracts/conventions.md): "Authentication transport" (the route cookies), "HTTP surface" (the row and the headers of `GET /routes/sign-in/go`), "Logging" | In place, with the marker in parentheses that K7 uses for its additions. The new text does not start with "Static file headers", which the browser test of the policy reads (`apps/client/browser/csp/k7-policy.ts`). |
| The proxy | [contracts/proposed/h330-route-proxy.md](../../../contracts/proposed/h330-route-proxy.md) | A new file. No contract of the proxy exists: the rules of the proxy are in Section 12.3 of the stage-2 proposal and in the code. Task H330 c moves it to a contract file of its own. |

## 2. The changes, by contract and section

| Contract | Section | Change |
| --- | --- | --- |
| K1 | `ApplicationRoute`, `ApplicationRouteInput` | `signIn`, only for `WEB`; the refusal of a name that a route had with no gate (OD-HOST-138 A); the R-802 note |
| K1 | `HostingRouteProposalInput`, `HostingRouteRequest` | `signIn`, bound by the request and shown by its review (H109) |
| K1 | New | `RouteSession`, `RouteSignInTicket`, `routeSessions`, `startRouteSignIn`, `endRouteSession`; the commands and the CMD-031 exclusion in the header |
| K2 | Rows 1065 and 1066, `routes` | 1065: `open_name` and each path that writes it. 1066: `route.sign_in`; `sign_in_ticket`; `sign_in_grant`; `route_session` (12 hours at most, `idle_seconds` of HMD-062); `session_ends` with its trigger; the sweep; hashes only |
| K3 | `access` | `Identity::browser_session`, `browser_session_expiry` (it never writes `last_used_at`, HMD-062), `browser_cookie_session` |
| K3 | Allowed dependencies | `routes` adds `access` (four names), and the guards of the three new roots |
| K3 | `routes`, new section | Who gets a ticket; the ticket, the grant, `Redeem`, `Check`, the ends, the name with no worker, R-802 behind the gate; the Rust interface; the wire (`Table` unchanged, `GatedTable`, `Redeem`, `Check`, `End`) |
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
| D5 | Section 12.2: no table for the names that served with no gate (Section 10.5, part 1, needs one) | `open_name`: each name that a transaction leaves on a `web` route with `sign_in` false (`add`, the approval of a request, and in H114 a change to false or a new name), also when the route is removed. Task H112 owns the table; if H112 is built first, H330 b makes it and also reads the audit entries of route adds | The hub keeps no record of what served. A route with no gate can serve, so the list is a little larger than "served", never smaller. It gives the cost that OD-HOST-138 A states: a route that gets the gate later gets a new name. No route serves before H112 (only tests set `application_recorded`), so a table that lands with H112 holds each name that ever serves (review F1). |
| D6 | Section 7: "the hub raises a number" | `session_ends.generation`, raised by a statement trigger on `route_session` | A cascade from a deleted browser token (a `logout`) or a deleted route runs no code of `routes`; a trigger sees it. |
| D7 | Section 12.2: `route_session` has `hash` as its key and no ID | `id uuid unique` too | K7 asks for a UUID for each entity. The hash is not an ID to show in K1. |
| D8 | `route_session` has no idle field | `idle_seconds`, from the browser token | The 30 minutes of a hosted hub are counted on the route session apart (OD-HOST-137 A), with the same mark that `access.api_tokens` uses (migration 0031). |
| D9 | Section 12.4: `Named` gets only `sign_in` | `Named` does not change; each entry of the gated table has the members of `Named` and `route` (the route ID) | The `303` of step 3 names the route ID, and the proxy knows only the name and the application. The gated table is D10. |
| D10 | Section 12.4: `sign_in` in `Named`; `hub_origin` and `sessions` in each table; answers `{"refused":null}` and, for `End`, `{"ok":null}` | `Table` does not change and leaves out each gated name; a new request `GatedTable` gives the gated names with `route`, and `hub_origin` and `sessions`; `"refused"`; `End` answers the word `ok` | A proxy of an older image never asks for the gated table, so it serves no gated name and still gets each withdrawal of the other names (R-815, item 2; review F3). A new proxy with an older hub gets no gated table and serves no gated name; such a hub has none. `"refused"` is what serde writes for such a variant, and `ok` is what `Count` answers today. |
| D11 | Section 12.3: `GET /routes/sign-in/go` needs the ticket and the browser session that it names | Also the one `__Host-anima` cookie of that same browser session | F8: a ticket copied from a log of a reverse proxy then has no use in a different browser. The cookie is `Strict` and host-only; a navigation has no `Origin`, so the ticket takes the place of the check of `Origin`. |
| D12 | Section 7: `POST /.anima/sign-out` answers `303` to `/` | `200` with "Signed out of this site." | A `303` to `/` sends the browser to the page of the hub, which signs it in again at once while the session of the hub lives. |
| D13 | Section 10.2: the table of `Sec-Fetch-Site` covers the four values and its absence; the paths below `/.anima/` come first | A request with no `Sec-Fetch-Site`, except a WebSocket upgrade, gets `403`; each other value gets `403`; the table also applies to `/.anima/continue` and `/.anima/sign-out`; only the worker script and the check of the absent header come before `POST /.anima/sign-in` | Fail closed for a value that a later browser could send. A sibling cannot then use `/.anima/continue` with the cookie. With no Fetch Metadata, a sibling could include a script of the application and read it (review F2). |
| D14 | Step 3: a navigation with no `Sec-Fetch-Site` and no cookie gets the continue page | Such a navigation gets the `403` "This browser is too old to open this site."; `/.anima/continue` with no valid cookie gets the `303` | Review F2. The design kept such browsers with a residual that was larger than it said. |
| D15 | Section 10.5: the proxy answers `Service-Worker: script` | Also `Sec-Fetch-Dest: serviceworker`; the exact script is written; it also loads each open page again | The header and the destination are both marks of a script of a worker. The design gave only the behaviour. A page that the old worker controls goes through the gate at once. |

## 4. Details that the design did not fix

- Status codes: `429` above the limit of redeems; `410` for a spent or old ticket; `502` for a head of an answer
  that breaks the rules of Section 8 of the proxy text; `403` for a sign-out with no same origin and for a request
  with no `Sec-Fetch-Site`.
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

## 6. Answers to the review

The review is [h330a-contract-review.md](h330a-contract-review.md) (verdict: ready for the ruling after the listed
changes, no blocker). Each finding is taken. The sections are those of the proxy text
[h330-route-proxy.md](../../../contracts/proposed/h330-route-proxy.md) (version 2) unless a contract is named.

| Finding | Answer |
| --- | --- |
| F1 | Taken. K2 1065 and K3 "A name with no worker": each transaction that leaves a `web` route with `sign_in` false under a name writes that name: `add`, the approval of a route request (it calls `routes::add`, `route_requests/approval.rs`), and in task H114 a change of `sign_in` to false and a change of the name of such a route. Each transaction that leaves a gated route under a name refuses a name in `open_name`: `add`, and in H114 a change to true and a new name. Task H112 owns the table and its write in `add`: they land in the commit that first sets `application_recorded`, and before that no route serves (only tests set it today). Thus a name that serves after H112 and is removed before H330 b is in the table. If H112 is built before the ruling of this text, task H330 b makes the table, and its migration also writes the `web` names of the audit entries of route adds (`trail::added` writes `change.name` and `change.kind`; one year of entries, LOG-006). The row of H112 in the plan gets this line with the ruling; it is not changed now, because the text is not contract. |
| F2 | Taken for each gated route, not only for the routes of R-802. Rule 2 of Section 3: a request with no `Sec-Fetch-Site` gets `403` "This browser is too old to open this site." and never reaches the application or makes a route session. A WebSocket upgrade is the one exception: it keeps the exact `Origin` rule, which a browser always sends on a handshake, until the browser test shows that each engine sends Fetch Metadata there. Thus "from no page of a sibling" holds (Section 13). The cost (Section 6): Chrome before 76, Firefox before 90 and Safari before 16.4 cannot open a gated route. One rule for each gated route is simpler to build and to test than a rule that depends on the mark of R-802. |
| F3 | Taken. K3, the wire: `Table` and its answer do not change, and the answer leaves out each gated name. A new request `GatedTable` (`"gated_table"`) gives the gated names with `route`, and `hub_origin` and `sessions`. Section 9: a proxy reads both at each refresh; a failed read of `GatedTable`, also from a hub of an older image, makes it serve no gated name until a read succeeds. A proxy of an older image never asks for the gated table: it serves no gated name and still gets each withdrawal of the other names (R-815, item 2). The test of H330 b: an older proxy and a hub with a gated route; a removed route stops serving. |
| F4 | Taken. Section 9, "A limit on refused checks": for each client address (for IPv6, its `/64`), above 30 checks in one minute that the hub answers `refused`, each route cookie of that address with no `ok` in the cache is not valid until the minute ends, with no `Check`. An `ok` does not count and has no limit. A redeem also puts its `ok` in the cache. The cost is stated: a person who shares the address can lose the route for the rest of that minute. |
| F5 | Taken. K3 `Redeem`: `ends_at` is the first of 12 hours and the `expires_at` of the browser token. The idle end of the browser session stays a live condition of `Check` (`browser_session_expiry` is `None`). K3 `access` gives the `expires_at` (`browser_session_expiry`, after N4). K1 `RouteSession.endsAt` says what can end a session before it. K1 `ApplicationRoute.signIn` states the cost on a hosted hub: with HMD-062, a person who uses only the application signs in again after 30 minutes. HMD-062 is not changed. |
| F6 | Taken. K1 and K3: `routeSessions` uses `person_only`, as `commandLineSessions` (THR-149). It has the command `anima route sessions` and no MCP tool, because an MCP tool runs with an API key. |
| F7 | Taken. Section 9: the key of the cache is the name and `H(S)`. K3 `Check` and `Redeem` refuse while the route waits for something (`Route::waits`, also a consent of the machine that ran out). A route session survives such a wait and passes again when it ends. The text no longer says that the loss of consent deletes the sessions in a transaction, because that loss comes by time. |
| F8 | Taken. K3 `Redeem` and K2 1066: the redeem spends the grant with one `UPDATE … SET spent_at = $now WHERE hash = $1 AND route_name = $2 AND spent_at IS NULL AND expires_at > $now RETURNING …`, and writes a route session only when it returns a row. The test of H330 b: two redeems of one grant at the same time give one session. |
| F9 | Taken. Section 8: the proxy reads the head of an answer with the rules of `head::header` (a line ends only at CRLF; else `502`) and writes it again as `head::rewrite` does. It removes a `Set-Cookie` whose text before the first `;`, with leading white space and `=` removed, starts with `__host-anima` or `anima_`, with no case, and a `Clear-Site-Data` that holds `"cookies"` or `"*"`. |
| F10 | Taken, each line. K7 "Browser" names the one exception of `GET /routes/sign-in/go`. K3 `spend_ticket(conn, ticket, now) -> Option<(TokenId, RouteId)>`, then the compare with the cookie, then `grant`. The proxy text defines "Cleared" with the full `Set-Cookie` of each `__Host-` cookie. The `200` and the `410` of `/routes/sign-in/go` and the `200` of the sign-out give a `Content-Type`. Section 7.2 allows only the bytes 0x21 to 0x7E in a return path. |
| F11 | (a) Not taken in the text: the residual is stated in Sections 6 and 13. The design asks for no extra click, and the flow already starts with no click from each link to the route; the site gets no cookie and no handle, and the browser lands on `/`. The operator can choose the button "Open" at the ruling; its cost is one click at each sign-in. (b) Taken: the continue page sends `Cross-Origin-Opener-Policy: same-origin`. A sibling that opened the route with `window.open` loses its handle before the application loads. No answer of the application gets the header: an application that needs its opener (a sign-in in a pop-up) keeps it, but such a return from a different site already lands on `/` (Section 6, the cost). The page of `GET /routes/sign-in/go` keeps its own `Cross-Origin-Opener-Policy: same-origin` (K7). |
| F12 | Taken. (a) Section 6, "The residuals", and Section 13: a link that a different program opens reaches its deep path, and a `GET` of the application that changes a state is open to it. (b) With F2, no browser with no Fetch Metadata reaches the application, so the frame rule no longer depends on `X-Frame-Options`. Section 6 says that `X-Frame-Options` is a second layer and that an answer with its own header keeps it. |
| Audit (Section 4 of the review) | Taken. K1 and K3: `startRouteSignIn` writes an audit entry with the route and the client address, never the ticket. `endRouteSession` writes one. A redeem writes none. |
| The migration number | `open_name` is 1065 (H112) and the rest is 1066 (H330 b), each the next free number of 1060–1079 at its build. |

### 6.1 After the re-read (Section 7 of the review)

| Finding | Answer |
| --- | --- |
| F4 (again) | Taken as Section 7.4 gives it. Section 9 of the proxy text counts values, not checks: for each client address the set of the `H(S)` that the hub refused in the current minute (at most 31 values for each address, 4,096 addresses). A value in the set is not valid until the minute ends, with no `Check`, so one ended cookie in an open tab costs one value and one check in each minute. Above 30 values, each new value of that address is not valid until the minute ends. That rule never applies to a value that this proxy saw with `ok` (at most 4,096, also each redeem), so a person with a session, a new sign-in and the checks of Section 10 still pass. The cost is restated: above the limit only a value that this proxy never saw with `ok`, for example a cookie from before a restart of the proxy, needs a new sign-in with no click. The residual of many `/64` is stated. Test 9 of the design: a tab that sends one ended value each second does not trip the limit; 31 new values in one minute do; a value with an `ok` passes while its address is above the limit. |
| N1 | Taken. Section 8: the status line is `HTTP/1.0` or `HTTP/1.1`, three digits, one space and a reason of zero or more bytes of HTAB, SP, VCHAR or obs-text (RFC 9112, Section 4). The proxy writes the version that the application sent. |
| N2 | Taken. Section 1 defines "WebSocket upgrade" (a `GET` with `Upgrade: websocket` and the token `upgrade` in `Connection`, with no case); rules 2 and 6 use it. Section 6 gives the evidence of Section 7.3 of the review (WebKit bug 237550, the forbidden headers, only `http/1.1`) in place of "until the test shows". It says that the tests of H330 b follow this text: item 8 for rule 2, also a `POST` with the `Origin` of the route host, and item 11 with Firefox as well, before the exception can end. |
| N3 | Taken. K2 1065: H114 needs H112, so when H112 makes the table, each change of H114 writes it. In the other case, the migration of H330 b reads each audit entry of a route whose `change` holds `routeId`, `name` and the kind `web` (adds, checks and the changes of H114, which write the new name with the same fields), not only the adds. K2 states that a name removed or renamed more than one year before that migration is not in the table (LOG-006, LOG-025). |
| N4 | Taken. K3 and the proxy text: `until` is the `ends_at` of the route session, for the `Max-Age` of the cookie and for the cache; the idle ends stay conditions of `Check`. `BrowserSessionEnds` and its `idle_at` had no user: K3 `access` now gives only `browser_session_expiry`, the `expires_at` of a current browser session, `None` when it ended, also by its idle end. |
| N5 | Taken as the reviewer proposes. Section 10: when a check of an open connection or a read of the tables gets no answer, the connection stays open until the `until` of its last `ok`, and then the proxy closes it (`withdrawal.rs`). A gated name that a read of the gated table that succeeds no longer holds closes its connections at once. |

### 6.2 After the confirmation (Section 8 of the review)

| Point | Answer |
| --- | --- |
| N5 (8.1) | Taken. Section 10 of the proxy text: with no answer, an open connection closes at the first of the `until` of its last `ok` and 10 minutes after the last answer of the hub. The checks go on each 60 seconds, and the first answer applies. A door that stops while the hub still records ends thus keeps an ended session open for at most 10 minutes, not 12 hours. |
| The redeem residual (8.2) | Stated. Section 9 of the proxy text: anyone on the same IPv4 address can block new sign-ins of that address and route with 11 grants that it made up in each minute (`429`); people who already have a session still pass. |
| The F5 row (8.2) | Corrected. The row names `browser_session_expiry`, the name that K3 uses. |
