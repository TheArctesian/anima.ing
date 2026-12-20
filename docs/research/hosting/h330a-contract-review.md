# Record: review of the contract text of step H330 a (the sign-in in front of a route)

| Item | Value |
| --- | --- |
| Document | The read of the contract text of step H330 a of [hosting-route-sign-in.md](../../proposals/hosting-route-sign-in.md) (task H329, HOST-075, OD-HOST-49 B) by a reviewer separate from its writer, as CON-001 and item 7 of R-NEW-runtipidesigns ask. It adds no requirement (PLN-010). |
| Version | 3: the re-read after `f95f535b6` (Section 7) and the confirmation after `2f6b702e4` (Section 8) |
| Date | 2026-12-20 |
| Status | Confirmation done. Final verdict: ready for the ruling of the operator (Section 8.3). F1 to F12 and N1 to N5 are closed; two minor points remain. The contract text is not changed. |
| Reviewed at | Branch `hosted/runtipi-signin-contract` at `a0093a8ad`, read as `git diff origin/dev...HEAD`; again at `f95f535b6`, read as `git diff a4c2652ba..f95f535b6`; and at `2f6b702e4`, read as `git diff fd9abb7e9..2f6b702e4` |
| Scope | [h330-k1.graphql](../../../contracts/proposed/h330-k1.graphql), [h330-route-proxy.md](../../../contracts/proposed/h330-route-proxy.md), K2 row 1065 of [database.md](../../../contracts/database.md), the parts of [hub-domains.md](../../../contracts/hub-domains.md) (K3) and [conventions.md](../../../contracts/conventions.md) (K7) marked "proposed by R-NEW-runtipidesigns (H330 a)", and the account of the writer [h330a-contract-text.md](h330a-contract-text.md) with its differences D1 to D15. The text is read as a gate in front of applications on public addresses. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Result in short

- **The main flow is correct.** The cookie of the hub stays host-only on the hub origin, and the proxy removes each
  cookie of the hub from each request (AC-D45). Only a grant of one use crosses to the route host, in the body of a
  post with the `Origin` of the hub. The proxy makes the value of the route cookie, so no person can choose it. The
  hub keeps only hashes. The ticket is bound to the browser session and spent in one statement. No API key, no
  command-line token, no builder token and no MCP tool can get a ticket or a grant. HMD-062 stays: no part of the
  text writes `last_used_at` of a browser token for a route request.
- **No path passes the gate** in the order of Section 3 of the proxy text: each request reaches the application only
  with a valid route cookie (OD-HOST-135 A).
- **Four places do not hold as the text says** (F1 to F4): the list of names that served with no gate misses names,
  so a worker that exists can survive; a browser with no Fetch Metadata lets a sibling read the application, not only
  navigate to it; an older proxy keeps its last table, so withdrawals stop; and each request with a new cookie value
  makes one query of the hub, with no limit.
- **R-802 behind the gate** (item 4 of the ruling) holds for a browser with Fetch Metadata and a name with no worker.
  F1 and F2 are the conditions that the text must add before the exception is safe as written.

## 2. What was read and checked

- The changed contracts and the account of the writer, all parts. The design, version 2, and its review
  [h329-design-review.md](h329-design-review.md).
- R-NEW-runtipidesigns on `origin/hosted/runtipi-decisions` at `702216bc7` (items 1, 4 and 7), and the rows
  OD-HOST-134 to OD-HOST-138 of the plan on that branch.
- R-802 and R-815 in [rulings.md](../../rulings.md); SEC-008 and NET-003 in
  [design-spec.md](../../spec/design-spec.md); HMD-062 in [hosted-mode.md](../../proposals/hosted-mode.md); AC-D45
  in Section 12.3 of [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md).
- The code that the text names or changes: `crates/route-proxy/src/head.rs`, `wire.rs`, `serve.rs`, `main.rs`;
  `crates/hub/src/fleet/access/guard.rs` (`person_only`, `operator_only`), `identity.rs` (`is_person_in_browser`),
  `guard/refused.rs`, `login/sign_out.rs`, `login/remote_sessions.rs`; `crates/hub/src/work/routes/names.rs`,
  `model.rs` (`Route::waits`), `serving.rs`; `deploy/compose.yaml`.
- **K1.** The SDL of `h330-k1.graphql` composes with `contracts/schema.graphql`: graphql-js 17.0.2,
  `buildSchema` and `validateSchema` give no error. `ApplicationRoute.waitsFor` and `DateTime` exist.
  `HostingRouteProposalInput.signIn` is nullable with a default, as `access` of the same input.
- **K2.** After `git fetch origin`, the 1,301 remote branches were read: no branch holds a migration 1065 to 1079.
  `origin/dev` holds 1060 to 1064. The range 1060–1079 belongs to `work/routes`, so 1065 is free and allowed. A
  foreign key into `access.api_tokens` points into a lower range, which K2 allows (database.md, "Cross-domain
  references"), and other tables do it already (migrations 1120, 1124, 1125). Outside this change: 1062, 1063 and
  1064 exist on `dev` with no text in the row 1060–1079 of K2.
- **The trigger of K2.** Tested on PostgreSQL 17.12 in a throwaway server: an `AFTER DELETE … REFERENCING OLD TABLE …
  FOR EACH STATEMENT` trigger on `route_session` fires once for the cascade of one `DELETE` of `access.api_tokens`,
  with each cascaded row in the transition table (two rows of one token: one firing with two rows; two tokens in one
  statement: one firing with both rows). A `DELETE` that matches no row fires with an empty table, so the condition
  must be on the rows, as K2 says. `logout` deletes the row of the token (`login/sign_out.rs`,
  `store::delete_token`), and a new browser sign-in deletes the token that it replaces (`retire`), so the cascade is
  the usual path.
- Browser facts come from the standards, with the URL of each in the findings.

## 3. Findings

### F1 (important): the list of names that served with no gate misses names

- **Finding.** Part 1 of OD-HOST-138 A (a name with no worker) is the one stop for a worker that a browser keeps from
  before the gate. Such a worker reads the grant in the post of step 7, and a program on a different computer can then
  redeem it with any `Origin`. Item 4 of the ruling makes the R-802 exception depend on these rules. The text writes
  `open_name` only in `add` of a `web` route with `sign_in` false. Nothing writes the name when:
  - task H114 sets `sign_in` to false on a gated route: the name then serves with no gate, the application can
    register a worker, and a later change back to true finds no row;
  - task H114 gives a route with no gate a new name (K3 "Ends" lists a change of name);
  - the approval of a route request (H109) registers a route with no gate, if that path does not call `add` (K3 names
    the approval apart from `add` for the refusal, but not for the write).

  The migration writes the names of the `web` routes that exist when it runs. D5 says "No route serves before H112",
  but H330 b needs H112, so H112 lands first: a route that serves after H112 and is removed before H330 b leaves no
  row.
- **Evidence.** K3, the bullet "A name with no worker"; K2 row 1065, `open_name`; D5 of
  [h330a-contract-text.md](h330a-contract-text.md); plan rows H112 and H114 (Not started);
  `crates/hub/src/work/routes/model.rs` (`Route::waits`: a route serves when it waits for nothing).
  [Service Workers](https://w3c.github.io/ServiceWorker/) (a worker stays while its update check fails, and handles
  each navigation of its scope).
- **Change.** One rule in K3 and K2: each transaction that leaves a `web` route with `sign_in` false under a name
  writes that name to `open_name` (`add`, the approval of a request, and H114 for a change to false and for a new
  name). Put the table `open_name` and its write in the same commit as H112, or let migration 1065 also write each name
  that the audit entries of route adds hold (`crates/hub/src/work/routes/graphql.rs` writes one entry for each change).
  Add both to test 13.
- **Serves.** Predictable (the rule must hold on each path, not only on one).

### F2 (important): with no Fetch Metadata, a sibling can read the application, not only navigate to it

- **Finding.** Section 6 of the proxy text lets each `GET` and `HEAD` with no `Sec-Fetch-Site` go on to the check of
  the cookie. A browser with no Fetch Metadata (Chrome before 76, Firefox before 90, Safari before 16.4, which
  includes each iPhone that cannot update past iOS 15) sends the `Strict` route cookie on each request that a
  same-site page starts: also a `<script src>`, an `<img>` and a `<link rel=stylesheet>`. A script that the
  application serves with data in it (some applications put their API key in a script that sets a global variable)
  runs in the page of the sibling, and the sibling reads it: cross-site script inclusion. The residual of Section 6
  names only a navigation to a deep path. Section 13 of the proxy text and item 4 of the ruling say that each request
  that reaches the application comes "from no page of a sibling". For such a browser that is false, and the marked
  entries of R-802 are the applications that ask for no sign-in at all.
- **Evidence.** Proxy text Section 6, the row "Absent" and "The residual"; Section 13; R-NEW-runtipidesigns item 4.
  [MDN, Sec-Fetch-Site](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Sec-Fetch-Site)
  (available in each browser since March 2023, and sent on each request to a potentially trustworthy URL);
  [Lekies and others, The Unexpected Dangers of Dynamic JavaScript, USENIX Security 2015](https://www.usenix.org/conference/usenixsecurity15/technical-sessions/presentation/lekies)
  (data read through a script inclusion).
- **Change.** On a gated route, a request with no `Sec-Fetch-Site` goes only to the gate (the paths of Section 4, the
  `303`, and `POST /.anima/sign-in` with its `Origin` check) and never to the application; a navigation gets a short
  page "This browser is too old for the Anima sign-in." Only browsers older than the baseline then lose the route. If
  the operator wants to keep such browsers, apply the rule at least to a route of a marked entry (the R-802
  exception), and correct the residual to "a sibling can load each `GET` of the application with the cookie, and read
  what a script gives". Add it to tests 8 and 11.
- **Serves.** Predictable (the threat text must say what holds).

### F3 (important): an older proxy keeps its last table, so withdrawals stop

- **Finding.** D10: each member of the wire is `deny_unknown_fields`, so a proxy that does not know `sign_in`,
  `route`, `hub_origin` or `sessions` refuses the whole table. The text takes this as fail closed for the gated name.
  But `Proxy::refresh` returns at the error before it changes its names, and the loop only logs a warning. Such a
  proxy keeps its last table for as long as the hub has a gated route: the removal of a different route, the loss of
  the consent of a machine and a new certificate never reach it. R-815 item 2 asks the hub to withdraw serving when a
  record becomes invalid. The hub and the proxy are two images (`anima-hub` and `anima-route-proxy` in
  `deploy/compose.yaml`), so a person can rebuild one and not the other.
- **Evidence.** `crates/route-proxy/src/serve.rs` (`refresh`), `main.rs` (the loop), `wire.rs` (`Table`, `Named`);
  D10; the writer's open point "An older proxy"; R-815 item 2.
- **Change.** Keep the request `Table` as it is: its answer leaves out each gated name and has no new member. A new
  request of the proxy (for example `gated_table`) gets the gated names with `sign_in`, `route`, `hub_origin` and
  `sessions`. An older proxy then serves no gated name and still gets each withdrawal. Add a test: an older proxy and a
  hub with a gated route; a removed route stops serving.
- **Serves.** Predictable (an old part must fail closed for the new name and stay correct for the others).

### F4 (important): each request with a new cookie value makes one query of the hub

- **Finding.** Section 9 keeps a `refused` for 1 second and gives the check "no limit of its own beyond the cache".
  Any client on the internet can send requests to a public gated route, each with a new well-formed value of 43
  characters. Each one opens a connection on the socket of `door.rs` (one request on each connection, K3) and runs a
  query of `route_session`. On a hub that a person hosts, SEC-008 keeps the hub off the internet; this gives each
  client on the internet a way to make the hub work at the rate of the client. The limit that broke applications in
  Runtipi (runtipi/runtipi#2581, Section 10.3 of the design) counted the checks of valid sessions; a limit on refused
  checks does not touch them.
- **Evidence.** Proxy text Sections 3 (rule 6) and 9; K3, the wire; SEC-008.
- **Change.** The proxy counts, for each client address (for IPv6, each `/64`), the checks that the hub refused.
  Above 30 in one minute, it treats each route cookie of that address as not valid (Section 3, rules 7 and 8) with no
  `Check`, until the minute ends. A check that the hub answers `ok` does not count. Add it to test 9.
- **Serves.** Unix philosophy (the gate decides access; it must not also be a free path to the database of the hub).

### F5 (minor): `ends_at` keeps the idle end of the browser session

- **Finding.** `Redeem` sets `ends_at` to the first of 12 hours and `browser_session_end`, which includes
  `last_used_at` plus `idle_seconds` of the browser token. On a hosted hub that is about 30 minutes after the sign-in,
  because the person just used the hub. Thus each route session of a hosted hub ends 30 minutes after it starts, also
  when the person uses the hub in that time; the idle count of the route session never acts; and the K1 text of
  `endsAt` ("At most 12 hours") reads wrong. Also, the cost of OD-HOST-137 A with HMD-062 on a hosted hub is not
  stated: a person who uses only the application lets the browser session idle out after 30 minutes, so the next
  request needs the password again. The design says "once each day".
- **Change.** `ends_at` is the first of 12 hours after now and the `expires_at` of the browser token. The idle end of
  the browser session stays a live condition of `Check` (`browser_session_end` is `None`), as K3 says already. State
  the cost on a hosted hub in the K1 text of `signIn` or in the form of task H330 e.

### F6 (minor): any token may read the list of route sessions

- **Finding.** `routeSessions` is open to "each token of the operator", API keys and MCP tools included. The list of
  command-line sessions uses `person_only`, whose text says that personal data goes to the person's own clients and
  not to a key made for a program (THR-149). A route session shows when the person opened which application, and the
  ID of each browser session.
- **Evidence.** K1 `routeSessions`; `crates/hub/src/fleet/access/login/remote_sessions.rs` (`list` uses
  `person_only`); `guard.rs` (`person_only`).
- **Change.** `person_only` on `routeSessions`, or a sentence in K1 that says why it is different.

### F7 (minor): the key of the check cache, and a time-based end of consent

- **Finding.** Section 9 does not say what the cache is keyed by. A cache keyed by `H(S)` alone passes a stolen
  cookie of route A on route B for 15 seconds. K3 also says that the loss of the consent of the machine deletes the
  route sessions "in the same transaction", but consent ends by time (`machine_consent_at` counts for 10 minutes,
  migration 1063), with no transaction. The sessions then survive the gap and serve again when consent comes back,
  because `Check` does not ask whether the route serves.
- **Change.** The key of the cache is the name and `H(S)`. `Check` also refuses when the route waits for something
  (`Route::waits`), or K3 says that a route session survives a gap of consent and drops "in the same transaction" for
  that case.

### F8 (minor): the redeem must spend the grant with one conditional statement

- **Finding.** "In one transaction the hub finds the grant by its hash … marks it spent". In `READ COMMITTED`, two
  redeems of one grant can each read `spent_at` as null and each write a route session. The ticket uses one
  `DELETE … RETURNING`; the grant has no such rule.
- **Change.** The redeem starts with `UPDATE … SET spent_at = $now WHERE hash = $1 AND spent_at IS NULL AND
  expires_at > $now RETURNING …`, and writes the route session only when it returns a row. Add to test 1: two redeems
  of one grant at the same time give one session.

### F9 (minor): the reader of the head of an answer

- **Finding.** Section 8 gives the limits of the head (16 KiB, 100 headers) but not how the proxy reads it. If it
  finds lines only at CRLF and copies the head as it is, a bare LF, which a browser may take as the end of a line,
  hides a `Set-Cookie` from the proxy. A nameless `Set-Cookie: =__Host-anima-route=…` has no name that starts with
  `__host-anima`; rfc6265bis-22 refuses it, but an older browser can keep it and send it as
  `__Host-anima-route=…`. The application can also send `Clear-Site-Data: "cookies"`, which removes the cookies of the
  whole registered domain: on a hub on the same site, the cookie of the hub too.
- **Evidence.** [RFC 9112, Section 2.2](https://www.rfc-editor.org/rfc/rfc9112#section-2.2) (a recipient may take a
  bare LF as a line end);
  [rfc6265bis-22, Section 5.7](https://datatracker.ietf.org/doc/html/draft-ietf-httpbis-rfc6265bis) (the empty name
  with a `__Host-` value);
  [MDN, Clear-Site-Data](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Clear-Site-Data) (the
  whole registered domain); `head.rs` (`header` refuses NUL, CR and LF in a value and a name that is not a token, and
  `rewrite` writes the head again).
- **Change.** Read the head of an answer with the rules of `head::header` (else `502`) and write it again, as
  `head::rewrite` does for a request. Remove a `Set-Cookie` whose text before the first `;`, with leading `=` and
  white space removed, starts with `__host-anima` or `anima_` with no case. Remove `Clear-Site-Data` when it holds
  `"cookies"` or `"*"`.

### F10 (minor): text that a builder can read in two ways

- **Finding and change, one for each line.**
  - K7, "Authentication transport", the bullet **Browser**, says that a cookie with no `Origin` is ignored. The new
    row of `GET /routes/sign-in/go` reads it with no `Origin`. Add the exception to that bullet.
  - K3 gives `spend_ticket(conn, ticket, browser, now)`: the browser token is an input, so a builder reads the cookie
    first. K3 and K7 say that the ticket is spent before any other step. Change it to
    `spend_ticket(conn, ticket, now) -> Option<(TokenId, RouteId)>`, then the compare with the cookie, then the grant.
  - Steps 9 and 10 clear a cookie with `Max-Age=0`. A browser refuses a `__Host-` cookie with no `Secure` and no
    `Path=/`, also to delete it. Give the header: `__Host-anima-route=; Path=/; Secure; HttpOnly; SameSite=Strict;
    Max-Age=0`, and the same for the return cookie.
  - The `200` of `/routes/sign-in/go`, its `410` and the `200` of `/.anima/sign-out` have no `Content-Type`. Give
    `text/html; charset=utf-8` or `text/plain; charset=utf-8`, as the continue page has.
  - Section 7.2 of the proxy text allows the bytes from U+0080 up in a return path. A request target is ASCII
    ([RFC 9112, Section 3.2](https://www.rfc-editor.org/rfc/rfc9112#section-3.2)). Allow only the bytes 0x21 to 0x7E.

### F11 (minor): two small hardenings of the flow

- **Finding.** (a) Each site can start the flow. A top-level navigation to `<hub origin>/routes/sign-in?route=<id>`
  in a browser with a session of the hub gives a route session with no click, because the page calls
  `startRouteSignIn` at once. The attacker gets no cookie, but the browser then holds a route session that the person
  did not ask for, which the residuals of F2 and F12 can use. (b) A sibling that opens the route with `window.open`
  keeps a handle to the window of the application after the continue page (`postMessage`, the count of frames).
- **Evidence.** Proxy text Section 5, steps 4 and 5; Section 6, the continue page.
  [HTML, Cross-origin opener policies](https://html.spec.whatwg.org/multipage/browsers.html#cross-origin-opener-policies).
- **Change.** (a) The operator chooses: the page shows the name of the route and one button "Open", or the text
  states the residual. The cost of the button is one click at each sign-in. (b) The continue page gets
  `Cross-Origin-Opener-Policy: same-origin`. It changes no answer of the application.

### F12 (minor): two residuals to state

- **Finding.** (a) A link that a different program opens (a mail or chat application) is a navigation with
  `Sec-Fetch-Site: none`. It goes to its deep path with the cookie, as a bookmark does; Fetch Metadata cannot tell the
  two apart. For a marked entry, a `GET` of the application that changes a state is then open to such a link.
  (b) An answer of the application with its own `X-Frame-Options` or `frame-ancestors` that allows other origins
  keeps it. Section 6, "The residual", says that a browser with no Fetch Metadata "still gets … `X-Frame-Options`";
  that is not true for such an answer (if F2 is not taken).
- **Evidence.** [Fetch Metadata, `Sec-Fetch-Site`](https://w3c.github.io/webappsec-fetch-metadata/) (`none` for a
  navigation that the user starts); proxy text Sections 6 and 13.
- **Change.** Add both to the residual of Section 6 and to Section 13 of the proxy text.

## 4. The open points of the writer

| Open point | View of the reviewer |
| --- | --- |
| The placeholder R-NEW-runtipidesigns | Agree with the writer. If PR #129 merges first, this branch takes that number before its own merge (PLN-021). |
| The migration number 1065 | Free on each branch today (Section 2). F1 asks that `open_name` lands with H112, which can change the number of that part. |
| The statement trigger on a cascade | Holds on PostgreSQL 17.12 (Section 2). Keep the test of H330 b. |
| A failed read of the table keeps the last table | With F1, a gated name never served with no gate, so a stale table never serves it with no gate, and a stale table after a change to `sign_in` false keeps the gate (fail closed). What is left is the older proxy of F3. |
| Audit only on `endRouteSession` | Add one entry at `startRouteSignIn`: it is a request of the person, with the client address and the route. `logout` and `revokeCommandLineSession` write entries already (`login/sign_out.rs`, `login/remote_sessions.rs`). The redeem needs none. |
| Hosted hub, the return through the account site | Agree: task H330 f. |

D12, a `200` for the sign-out in place of a `303`: agree. A `303` to `/` starts the flow again at once while the
session of the hub lives. The next navigation still signs the browser in again with no click (F11 a), so the real end
is the `logout` of the hub; the text "Signed out of this site." is true until that navigation. The other differences
D1 to D11 and D13 to D15 are correct and need no change. D13 (each other value of `Sec-Fetch-Site` gets `403`) and D15
(also `Sec-Fetch-Dest: serviceworker`) make the text stricter than the design.

## 5. The questions of the task

| No. | Question | Result |
| --- | --- | --- |
| 1 | Cookies | The `__Host-` rules, host-only scope, `SameSite=Strict` and `Path=/` are correct (rfc6265bis-22, Section 5.7, steps 21 and 22). A `Strict` cookie set on the answer to a cross-site top-level post is kept (step 18). The application cannot read the route cookie (`HttpOnly`, and the proxy removes it from each request), cannot overwrite it from a script (a non-HTTP API cannot replace an `HttpOnly` cookie, step 23), and cannot set it in an answer (Section 8, with F9). A sibling cannot toss it (no `Domain` with `__Host-`); a nameless or a second cookie only makes the "exactly one" rule refuse, which is a denial of service. No value that the hub did not make can become a session. The cookie of the hub never reaches an application (AC-D45; `names.rs`; `head.rs`). |
| 2 | The ticket and the grant | One use each, bound to the browser session and the route (the grant also to the name), hashes at rest, the ticket spent first (F10), the grant only in a post body. The windows of 30 and 60 seconds and `until` use the clock of the hub only, and the cookie uses `Max-Age`, so the clock of the browser has no effect. The `Origin` of the post is the hub origin with `strict-origin` ([Fetch, "append a request `Origin` header"](https://fetch.spec.whatwg.org/#origin-header)). No login CSRF: a grant belongs to the operator of this hub. No session fixation: the proxy makes `S`. The return path stays on the route host (F10 for the bytes). The redeem needs F8. |
| 3 | Siblings | With Fetch Metadata the rule is enough: a sibling gets the continue page for a top-level navigation and `403` for each other request; the `Strict` cookie then goes only with a navigation that the route host starts. Without it: F2. The WebSocket rule is correct (RFC 6455 Section 10.2: a browser always sends `Origin`). F11 b and F12 add small parts. |
| 4 | Service workers | The application cannot register a worker through the gate: each request of a worker script gets the fixed script (rule 2 comes before each other rule, also for `/.anima/`). The fixed script cannot loop: it calls no `clients.claim()`, so a page that registered it is not controlled and is not loaded again. A worker that exists ends at its next update check, after it has handled that navigation; with `updateViaCache: 'all'` the browser can use its cache for up to 24 hours ([Service Workers](https://w3c.github.io/ServiceWorker/)). Thus the new name of part 1 is the stop, and F1 must hold. |
| 5 | Session and sign-out | 12 hours: correct. HMD-062: kept. The end with the hub session: correct, through the cascade and the live `browser_session_end`; each open connection within 60 seconds. F5 for `ends_at`. Sign-out and the open points: Section 4. |
| 6 | R-802, item 4 | No path passes the gate. The exception is safe as written only with F1 and F2. |
| 7 | K1 and access | Composes (Section 2). `startRouteSignIn` only for `is_person_in_browser` (a browser token with no declared agent); `endRouteSession` `person_only` (login, browser, command-line; it also admits a request that declares an agent, which is acceptable because an end only removes access); both join `API_KEY_REFUSED_ROOTS`. No API key, builder token or agent can mint a ticket or a grant. F6 for `routeSessions`. |
| 8 | Migration 1065 | Free on each of the 1,301 remote branches, and in the range of `work/routes` (Section 2). |

## 6. Verdict

Ready for the ruling of the operator after the listed changes. F1 to F4 change the text of K2 row 1065, K3 (the
section on the sign-in and the wire) and Sections 6 and 9 of the proxy text, and must be in the text before the
ruling. F5 to F12 are small and can be in the same revision.

No finding goes to [security-findings.md](../../security-findings.md) before a ruling gives it a number. The reviewer
approved nothing and changed no contract.

## 7. Re-read after f95f535b6

The writer revised the text in `f95f535b6` and answered each finding in Section 6 of
[h330a-contract-text.md](h330a-contract-text.md). This section reads the change `git diff a4c2652ba..f95f535b6` (six
files) as the same separate reviewer. Sections 1 to 6 stay as the record of the first read.

### 7.1 What was checked again

- K1 at `f95f535b6` composes with `contracts/schema.graphql`: graphql-js 17.0.2, `extendSchema` and `validateSchema`
  give no error.
- After `git fetch origin`, none of the 1,302 remote branches holds a migration 1065 to 1079. The rows 1065 and 1066
  are in the range of `work/routes`.
- The code that the answers name:
  - the approval of a route request calls `routes::add`
    (`crates/hub/src/work/hosting/graphql/route_requests/approval.rs`, line 203);
  - `trail::added` writes `name` and `kind` (`crates/hub/src/work/routes/graphql/trail.rs`, `fields`);
  - no code outside the tests sets `application_recorded` (`crates/hub/src/work/routes.rs`, line 252, writes
    `false`), so no route serves before H112;
  - a hub of today closes the connection with no answer for a request that it does not know (`door.rs`, `answer`,
    `wire::parse_request`);
  - the proxy offers only `http/1.1` (`crates/route-proxy/src/tls.rs`, line 35);
  - on a hosted hub the proxy takes the client address from the PROXY header of the door
    (`crates/route-proxy/src/door_header.rs`), so the limit of F4 sees the real client.

### 7.2 The status of each finding

| Finding | Status | Evidence |
| --- | --- | --- |
| F1 | Closed | K2 row 1065 and K3 "A name with no worker": each transaction that leaves a `web` route with no gate under a name writes the name (`add`, the approval through `add`, and the two changes of H114). Each transaction that leaves a gated route under a name refuses a name of the table. The table lands with the first write of `application_recorded` (H112). Section 13 of the proxy text and the R-802 bullet of K3 name the rule as a condition. One gap in the seed: N3. |
| F2 | Closed | Rule 2 of Section 3 refuses each request with no `Sec-Fetch-Site` before the redeem (rule 3). Thus a browser with no Fetch Metadata never gets a route cookie and never reaches the application. The row "Absent" of Section 6 is gone. Sections 12 and 13 say "a browser with Fetch Metadata". The exception for a WebSocket is correct and necessary (7.3); its text needs N2. |
| F3 | Closed | `Table` does not change and leaves out each gated name; `GatedTable` is a new request. An older proxy serves no gated name and gets each withdrawal. An older hub closes the connection, so the proxy serves no gated name. Two reads in one refresh cannot open a gated name with no gate: a name that served with no gate never becomes gated under the same name (F1). N5 for open connections. |
| F4 | Partly closed | The limit exists, but a normal client trips it, and the cost is larger than the text says (7.4). |
| F5 | Closed | `ends_at` is the first of 12 hours and `expires_at`. The idle end stays a live condition of `Check`. K1 `signIn` and `endsAt` state the cost on a hosted hub. N4 for `until`. |
| F6 | Closed | `person_only` on `routeSessions` (K1, and the composition table of K3), and no MCP tool, as `commandLineSessions`. |
| F7 | Closed | The key of the cache is the name and `H(S)`. `Check` and `Redeem` refuse while `waits` is not `None`. The gated table holds only names that serve, so the proxy also withdraws the name. |
| F8 | Closed | One conditional `UPDATE … RETURNING` in K3 and K2 1066, also bound to `route_name`. |
| F9 | Closed | Section 8: the rules of `head::header`, the head written again, and the removal of a nameless `Set-Cookie` and of `Clear-Site-Data`. N1 for the status line. |
| F10 | Closed | Each of the five lines is in the text: K7 "Browser"; `spend_ticket(conn, ticket, now)` and then `grant`; the term "Cleared"; a `Content-Type` on the three answers; the bytes 0x21 to 0x7E. |
| F11 | Closed | (b) `Cross-Origin-Opener-Policy: same-origin` on the continue page. (a) The residual is stated, and the reviewer accepts it (7.5). |
| F12 | Closed | Both residuals are in Sections 6 and 13. Part (b) no longer applies, because of F2. |
| Audit | Closed | `startRouteSignIn` writes an entry with the route and the client address, never the ticket (K1, K3). |

### 7.3 F2: the exception for a WebSocket

- **The standards send the headers.** The WebSockets Standard,
  ["establish a WebSocket connection"](https://websockets.spec.whatwg.org/), makes a
  request with the mode "websocket" and runs "fetch" on it (step 11). In the Fetch Standard,
  ["HTTP-network-or-cache fetch"](https://fetch.spec.whatwg.org/#http-network-or-cache-fetch) appends the Fetch
  metadata headers with no condition. [Fetch Metadata](https://w3c.github.io/webappsec-fetch-metadata/) lists
  `websocket` as a value of `Sec-Fetch-Mode`, and sets no header only for a URL that is not potentially trustworthy.
  Thus, by the standards, a handshake to a route carries `Sec-Fetch-Site`.
- **Not each engine sends them.** In [WebKit bug 237550](https://bugs.webkit.org/show_bug.cgi?id=237550), a test of
  March 2022 found that Chromium sent no Fetch Metadata on a handshake and Firefox did. WebKit added them in November
  2022 (256527@main). The folder `fetch/metadata` of the web platform tests has no WebSocket test (read with the
  GitHub API), and the reviewer found no record that Chromium changed. Thus, with no exception, rule 2 would refuse
  each WebSocket of Chrome and Edge.
- **The exception opens no path for a page.**
  - Fetch makes `Upgrade` and `Connection` forbidden request headers. A page cannot make a request that looks like an
    upgrade: only a real handshake of `new WebSocket` is one.
  - A handshake always carries `Origin` (RFC 6455, Section 10.2), and no page can set it. Rule 6 then needs the exact
    route origin. In Firefox and Safari, rule 4 already refuses a handshake that a sibling starts.
  - A program that is not a browser can send each header, but it still needs a valid route cookie (rule 7).
  - The proxy offers only `http/1.1`, so a WebSocket over HTTP/2 (RFC 8441), which has no `Upgrade` header, cannot
    arrive.
- **Result.** The exception is necessary and safe. Its text needs N2.

### 7.4 F4 (important, partly closed): a normal client trips the limit

- **Finding.** The writer took the change of F4 as this review gave it. The defect is in that change, which counts
  each refused check:
  1. **A normal client trips it.** The proxy does not clear a route cookie that the hub refuses (Section 3, rules 8
     and 9), so the browser keeps it to its `Max-Age`, up to 12 hours. After an end (the sign-out of the hub,
     `endRouteSession`, or the idle end of 30 minutes on a hosted hub), each request of an open tab sends the ended
     value. A `refused` stays in the cache for 1 second, so one value gives up to 60 refused checks in one minute.
     One tab that asks each 2 seconds, or two tabs that ask each 4 seconds, give more than 30. A wall screen with a
     dashboard, or a second computer that stays open, does this for hours.
  2. **The lockout comes again in each minute** while that tab sends. An `ok` stays in the cache for at most 15
     seconds, so each other person at the address then loses the route for the rest of the minute. A navigation
     signs in again with no click, but the new cookie also passes for 15 seconds only, and the requests of the
     application get `401` (rule 9). Above 10 redeems in one minute for one address and route, the redeem gives
     `429`.
  3. **Open connections.** Section 10 does not say if its checks are under the limit. If they are, the limit also
     closes each WebSocket and each long answer of that address.
  4. **A shared address.** A party on the same IPv4 address (a mobile network with carrier-grade NAT, an office, a
     hotel) can keep each person at that address out with 31 requests in each minute. The text gives the cost only
     as "for the rest of that minute".
  5. **Many addresses.** A client with many `/64` (a `/48` holds 65,536) makes 30 checks in each minute from each.
     The limit bounds one address, not the hub.
- **Evidence.** Proxy text Section 9 ("The cache", "A limit on refused checks"), Section 3 (rules 7 to 9), Section 5
  (step 7), Section 10; K3 `Check` and "Ends"; HMD-062 (the idle end of a hosted hub).
- **Change.**
  - Count values, not checks. For each client address the proxy keeps the set of `H(S)` that the hub refused in the
    current minute (at most 31 values for each address and 4,096 addresses; the oldest goes out first). A value in
    that set is not valid until the minute ends, with no `Check`. Above 30 values in the set, each new value of that
    address is not valid until the minute ends, with no `Check`. A tab with one ended cookie then costs one value.
  - Never apply the second rule to a value that this proxy saw with `ok`. The proxy keeps the `H(S)` of each `ok` (at
    most 4,096; the oldest goes out first) and checks such a value as usual, also above the limit. Then a person with
    a session, a new sign-in (the redeem puts its `ok`) and the checks of Section 10 pass. This weakens nothing: only
    a browser of the operator can hold such a value, and an `ok` already has no limit.
  - Correct the cost: above the limit, only a value that this proxy never saw with `ok` (for example a cookie from
    before a restart of the proxy) needs a new sign-in, with no click. State the residual of many `/64`.
  - Test 9 of the design: a tab that sends one ended value each second does not trip the limit; 31 new values in one
    minute do; a value with an `ok` passes while its address is above the limit.
- **Serves.** Predictable (normal use must not trip a defence) and Unix philosophy (the limit stops a flood and does
  nothing else).

### 7.5 F11 (a): the stated residual

The reviewer accepts the stated residual in place of the button:

- The site gets no cookie, no grant and no handle (the opener policy of the continue page). The session is the
  person's own on this hub, so it is no sign-in to an account of a different person. The browser lands on `/`.
- With F2, no browser with no Fetch Metadata reaches the application, so a session that a site starts gives a sibling
  nothing to read.
- It adds nothing to F12 (a). A site cannot make a navigation with `Sec-Fetch-Site: none`: only the person can, from a
  bookmark, the address bar or a different program. Such a link reaches its deep path also with no session, because
  step 3 keeps the return path and the sign-in needs no click.
- Each start writes an audit entry, and at most 16 route sessions stay for one browser token and one route, so a site
  cannot fill the table.

Sections 6 and 13 of the proxy text say this correctly. The button stays a choice of the operator; its cost is one
click at each sign-in, and on a hosted hub at each sign-in after 30 minutes with no use of the hub.

### 7.6 New points of the revision

#### N1 (minor): the status line of an answer

- **Finding.** Section 8 says "The status line must be `HTTP/1.1`, three digits and a reason." An application can
  answer with `HTTP/1.0`: the `http.server` of Python does so by default (`protocol_version`). The status line of
  RFC 9112 can also have an empty reason. The relay of today takes each `HTTP/1.` (`crates/route-proxy/src/relay.rs`,
  `status`). Thus such an answer gets `502` on a gated route only.
- **Evidence.** [RFC 9112, Section 4](https://www.rfc-editor.org/rfc/rfc9112#section-4) (`HTTP-version SP
  status-code SP [ reason-phrase ]`);
  [Python, http.server](https://docs.python.org/3/library/http.server.html) (`protocol_version`).
- **Change.** The status line is `HTTP/1.0` or `HTTP/1.1`, three digits, one space, and a reason of zero or more bytes
  of HTAB, SP, VCHAR or obs-text. The proxy writes the version that the application sent.

#### N2 (minor): the text of the exception for a WebSocket

- **Finding.** Section 6 waits for "the test of the design (Section 14, item 8)". Item 8 is a test of the proxy. The
  browser test is item 11 (Section 11 of the proxy text cites it so), and it runs only WebKit and Chromium, so it
  cannot show "each engine". Item 8 of the design also says that a `POST` with no `Sec-Fetch-Site` passes with the
  `Origin` of the route host, which rule 2 now refuses. Section 1 has no term "WebSocket upgrade", but rules 2 and 6
  must use the same test.
- **Change.** Add the term: a `GET` with `Upgrade: websocket` and the token `upgrade` in `Connection`, with no case.
  Give the evidence of 7.3 in place of "until the test shows". Say that the tests of H330 b follow this text: item 8
  for rule 2 (a request with no `Sec-Fetch-Site` gets `403`; a handshake with none and the exact `Origin` passes), and
  item 11 with Firefox as well before the exception can end.

#### N3 (minor): the seed of `open_name`

- **Finding.** If H112 is built before the ruling, the migration of H330 b reads only the audit entries of a route add.
  If H114 is also built before H330 b, a new name that a change of H114 gave is in no add entry. The audit entries
  also go after one year (LOG-006, LOG-025).
- **Change.** The migration reads each audit entry of a route whose change holds a name with the kind `web` (adds and
  changes). K2 states that a name removed more than one year before the migration is not in the table. Or H114 is
  built after the table.

#### N4 (minor): `until` has no definition

- **Finding.** K3 does not say what `until` of `Verdict::Ok` is. The proxy uses it for the `Max-Age` of the route
  cookie (Section 5, step 8) and for the cache. If a builder takes the first of all ends (with `last_used_at` plus
  `idle_seconds`, or `idle_at`), the cookie on a hosted hub lives for 30 minutes, and F5 comes back in the browser.
  `BrowserSessionEnds.idle_at` has no user in the text.
- **Change.** "`until` is the `ends_at` of the route session." Name the user of `idle_at`, or remove it.

#### N5 (minor): open connections when the hub does not answer

- **Finding.** "A failed read of `GatedTable` … makes the proxy serve no gated name" does not say if the proxy also
  closes the open connections of the gated names. Section 10 closes a connection only when the hub answers
  `refused`, not when it does not answer. Thus, while the hub is down, an open WebSocket of a gated route stays open
  with no limit, also after the end of its session.
- **Change.** Say what an open connection does when a read or a check gets no answer. The reviewer proposes: it stays
  open until the `until` of its last `ok`, and then the proxy closes it (`withdrawal.rs`).

### 7.7 Verdict after the re-read

Not ready for the ruling as written, for one reason: the limit of F4 (7.4). A tab that keeps an ended cookie trips
it, and then each person at that address loses the application for a part of each minute, for as long as that tab
stays open. The text that the operator rules on also states a smaller cost than the real one. The change is one
bullet of Section 9 and one sentence of Section 10. The cause is the change that this review gave in F4.

With that change, the text is ready for the ruling of the operator. F1 to F3 and F5 to F12 are closed. The exception
for a WebSocket is correct and necessary. The R-802 exception (item 4 of the ruling) holds as Section 13 of the proxy
text states it. N1 to N5 are minor: they can be in the same revision, and they do not stop the ruling.

No finding goes to [security-findings.md](../../security-findings.md) before a ruling gives it a number. The reviewer
approved nothing and changed no contract.

## 8. Confirmation after 2f6b702e4

The writer answered Section 7 in `2f6b702e4` (Section 6.1 of [h330a-contract-text.md](h330a-contract-text.md)). This
section reads only `git diff fd9abb7e9..2f6b702e4` (four files).

| Point | Status | Evidence |
| --- | --- | --- |
| F4 | Closed | Proxy text Section 9, "A limit on refused values": for each address and minute, a set of the refused `H(S)` (31 values, 4,096 addresses). A value in the set gets no `Check` until the minute ends, so one ended cookie costs one check in each minute. Above 30 values, only a new value is not valid. A value seen with `ok`, also from a redeem, is exempt from that rule. The cost and the residual of many `/64` are stated. Section 10 says that its checks are of values seen with `ok`. |
| N1 | Closed | Section 8: `HTTP/1.0` or `HTTP/1.1`, an empty reason is allowed, and the version of the application stays. |
| N2 | Closed | Section 1 defines "WebSocket upgrade" for rules 2 and 6. Section 6 gives the evidence and says that the tests follow the text (item 8, and item 11 with Firefox). |
| N3 | Closed | K2 1065: the seed reads adds, checks and the changes of H114, and states the residual of one year. |
| N4 | Closed | `until` is `ends_at` (Section 1, K3 `Verdict`, the wire). `BrowserSessionEnds` is gone; `browser_session_expiry` stays. |
| N5 | Closed, with one advised change | Section 10; see 8.1. |

### 8.1 N5: the window for an ended session

- The connection does not always stay open to `until`. The checks of Section 10 go on each 60 seconds, and the first
  `refused` closes it. Thus the window is the time with no answer, and at most to `until` (up to 12 hours).
- New requests fail closed in that time (`503`). The window applies only to a connection that was open before.
- While the hub is down, nothing can end a session. Thus an end in the window comes just before the outage (at most
  60 seconds before), or the hub records it while only its door does not answer (the task of `door.rs` stopped, and
  the GraphQL API works). In that last case the person sees the end as done, and the window can be 12 hours.
- **View.** Acceptable for an outage of the hub. Not acceptable with no bound for a door that stops alone. The
  review proposed this rule in N5, so the gap comes from the review.
- **Advised change (minor).** "until the first of the `until` of its last `ok` and 10 minutes after the last answer
  of the hub", and a sentence that the checks go on each 60 seconds and the first answer applies. The cost: a
  WebSocket of a gated route closes after 10 minutes with no answer, and it cannot open again in that time anyway
  (`503`). A restart of the hub that takes less than 10 minutes closes no connection.

### 8.2 New points

- **A residual to state (minor).** The redeem limit of Section 5, step 7 counts each well-formed redeem. A party on
  the same IPv4 address can send 11 grants that it made up in each minute, and each new sign-in of that address and
  route then gets `429`. People with a session still pass (F4). This was in the text before the re-read; the change
  of F4 makes it the last cost of a shared address. State it beside the cost of Section 9.
- **A nit of the account.** The row F5 of Section 6 of [h330a-contract-text.md](h330a-contract-text.md) still names
  `browser_session_ends`. No contract names it.
- No other new defect: `until` and the `Max-Age` of the cookie agree; no client can put a value in the set of values
  seen with `ok`; the status line follows RFC 9112.

### 8.3 Final verdict

Ready for the ruling of the operator. F1 to F12 and N1 to N5 are closed. Two minor points remain: the bound of 10
minutes of 8.1 and the residual of 8.2. The writer can add each as one sentence before the ruling, or the operator
can rule with them as conditions. Neither stops the ruling, and neither opens a path past the gate: each new request
still fails closed.

The reviewer approved nothing and changed no contract.
