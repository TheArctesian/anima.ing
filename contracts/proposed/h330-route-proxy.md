# Proposed: the proxy in front of a route with the sign-in of Anima (H330 a)

| Item | Value |
| --- | --- |
| Document | The proxy part of step H330 a of [hosting-route-sign-in.md](../../docs/proposals/hosting-route-sign-in.md) (version 2, HOST-075): what `anima-route-proxy` does on a route with `signIn`, its cookies, its pages and the flow with the hub. |
| Version | 4 (draft): the changes of the review [h330a-contract-review.md](../../docs/research/hosting/h330a-contract-review.md), of its re-read (Section 7) and of its confirmation (Section 8) |
| Date | 2026-12-20 |
| Status | Proposed by R-NEW-runtipidesigns (H330 a). Not contract: a reviewer separate from its writer reads it, and then the operator rules on it (CON-001). No contract of the proxy exists, so the text is in `contracts/proposed/`. After the ruling, task H330 c moves it to a contract file of its own. |
| The other parts | K1: [h330-k1.graphql](h330-k1.graphql). K2: migrations 1065 and 1066 of `routes` in [database.md](../database.md). K3: the section "routes: the sign-in in front of a route" and the wire in [hub-domains.md](../hub-domains.md). K7: the route cookies and `GET /routes/sign-in/go` in [conventions.md](../conventions.md). |
| Decisions | R-NEW-runtipidesigns: OD-HOST-134 A, OD-HOST-135 A, OD-HOST-136 A, OD-HOST-137 A, OD-HOST-138 A of [hosted-applications-plan.md](../../docs/plans/hosted-applications-plan.md). |

## 1. Terms

| Term | Meaning |
| --- | --- |
| Gated route | A `web` route whose name is in the gated table (`GatedTable`, K3). |
| Route origin | `https://<name>`, as a browser writes it. |
| Hub origin | `hub_origin` of the gated table: the value of `ANIMA_PUBLIC_ORIGIN`. The proxy never takes it from a request. |
| Client address | The address of the client that the proxy writes in `X-Forwarded-For`. For IPv6, the `/64` of that address. |
| Navigation | A request with `Sec-Fetch-Mode: navigate`. |
| Top-level navigation | A navigation with `Sec-Fetch-Dest: document`. |
| Route cookie | The one cookie with the exact name `__Host-anima-route` (names are case-sensitive). |
| Valid route cookie | Exactly one route cookie in the request, with a value of 43 base64url characters, for which `Check` gives `ok` (Section 9). |
| `until` | The `ends_at` of the route session, as the hub gives it with `ok` (K3). |
| WebSocket upgrade | A `GET` with `Upgrade: websocket` and the token `upgrade` in `Connection`, with no case. Rules 2 and 6 of Section 3 use this one test. |
| `S` | The value of a route cookie: 32 random bytes that the proxy made, as 43 base64url characters with no padding. |
| `H(S)` | The SHA-256 of the 32 bytes of `S`, as 64 lower-case hexadecimal digits. |
| Cleared | A cookie that the proxy removes with `Set-Cookie: <name>=; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=0`. A browser refuses a `__Host-` cookie with other attributes, also to delete it. |

## 2. What stays

- A route with `signIn` false is served as today. It passes each path, `/.anima/` included, to the application.
- On each route, the rules of the head of a request stay (`head.rs`): `421` when `Host` is not the SNI name; the
  removal of `Forwarded`, `X-Real-IP`, `X-Forwarded-*` and `X-Anima-*`; the removal of each cookie whose name, with no
  case, starts with `__host-anima` or `anima_`; new `X-Forwarded-For` and `X-Forwarded-Proto`; one request on each
  connection to the application. Thus the application never gets the route cookie or the return cookie.
- The proxy logs no path, query, header, cookie or body (Section 12.3 of
  [hosted-applications-stage-2.md](../../docs/proposals/hosted-applications-stage-2.md)).

## 3. The order of the rules for one request of a gated route

After the rules of Section 2, the proxy applies the first rule that matches:

1. A request with `Service-Worker: script` or `Sec-Fetch-Dest: serviceworker`: the script of Section 11.
2. A request with no `Sec-Fetch-Site` that is not a WebSocket upgrade: `403` with `Cache-Control: no-store`,
   `Content-Type: text/plain; charset=utf-8` and the text "This browser is too old to open this site." Such a request
   never reaches the application and never makes a route session.
3. `POST /.anima/sign-in`: the redeem (Section 5, steps 7 and 8).
4. A request with a `Sec-Fetch-Site` that is not `same-origin` and not `none`: the table of Section 6. This rule
   applies to each path, `/.anima/` included.
5. Each other path below `/.anima/`: the table of Section 4. It never goes to the application.
6. A WebSocket upgrade whose one `Origin` is not exactly the route origin: `403` (Section 6).
7. A request with a valid route cookie: the proxy passes it to the application. A request for which the hub does
   not answer `Check`: `503` (fail closed).
8. A navigation with no valid route cookie: Section 5, step 3.
9. Each other request with no valid route cookie: `401` with `Cache-Control: no-store`,
   `Content-Type: text/plain; charset=utf-8` and the text "Sign in to Anima to open this."

## 4. The paths of the gate

| Path | Method | Answer |
| --- | --- | --- |
| `/.anima/sign-in` | `POST` | Section 5, steps 7 and 8 |
| `/.anima/continue` | `GET`, `HEAD` | Section 5, step 9; with no valid route cookie, the `303` of step 3 with no return cookie |
| `/.anima/sign-out` | `POST` | Section 5, step 10 |
| Each other path or method below `/.anima/` | Each | `404` |

## 5. The flow

1. **No route cookie, not a navigation.** Section 3, rule 9.
2. **A top-level navigation that a sibling or a different site starts.** Section 6.
3. **A navigation from the route host, a bookmark, a typed address or a different program.** For a `GET` or `HEAD`
   navigation whose `Sec-Fetch-Site` is `none` or `same-origin`, the proxy sets the return cookie with the path and the
   query of the request (Section 7.2). It then answers `303` with
   `Location: <hub origin>/routes/sign-in?route=<route id>`, `Cache-Control: no-store` and
   `Referrer-Policy: no-referrer`, so that the path of the route host never reaches the hub in a `Referer`. The route
   ID comes from the gated table. A navigation with a different method gets the `401` of Section 3, rule 9.
4. **The page of the hub.** `/routes/sign-in` is a page of the web client of the hub. The route ID is not a secret.
   With no browser session the page shows the sign-in of the hub, which then returns to this one page with its route
   ID, and to no other address. The sign-in form of Anima is only on the hub origin (OD-HOST-134 A): the proxy never
   serves a form that asks for a password. On a hosted hub, the return through the account site is task H330 f.
5. **The ticket.** With a browser session the page calls `startRouteSignIn(route)` (K1), a same-origin request with
   the cookie of the hub. It then loads `/routes/sign-in/go?ticket=<ticket>` with `location.replace`.
6. **The grant.** `GET /routes/sign-in/go` (K7) spends the ticket, then checks the cookie of the browser session,
   makes the grant (K3) and answers with a page that posts the grant to `https://<name>/.anima/sign-in`.
7. **The redeem.** The proxy refuses with `400` and no detail a post whose `Content-Type` is not
   `application/x-www-form-urlencoded`, a body above 512 bytes, an `Origin` that is not exactly the hub origin, or a
   body that is not exactly one field `grant` of 43 base64url characters. Above 10 redeems in one minute for one client
   address and one route, it answers `429`. It then makes `S` and sends `Redeem` with the name, the grant and `H(S)`
   (K3). When the hub does not answer: `503`.
8. **The cookie.** On `ok`, the proxy puts the `ok` in its cache (Section 9) and answers `200` with
   `Set-Cookie: __Host-anima-route=<S>; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=<seconds to until>` and the
   continue page of Section 6. A redirect does not work here: after a post from a different site, the next request of
   a redirect is still cross-site, so the browser would not send a `Strict` cookie. On `refused`, or when the seconds
   to `until` are not above 0, the proxy answers the `303` of step 3 with no return cookie, at most two times in one
   minute for one client address, and then `403`.
9. **The continue.** `GET /.anima/continue` with a valid route cookie: the proxy reads the return cookie, clears it,
   checks its path (Section 7.2) and answers `303` to that path, or to `/`.
10. **The sign-out.** `POST /.anima/sign-out` with `Sec-Fetch-Site: same-origin`: the proxy sends `End`, clears the
    route cookie and answers `200` with `Cache-Control: no-store`, `Content-Type: text/plain; charset=utf-8` and the
    text "Signed out of this site." Each other such post: `403`. The next navigation signs the browser in again with
    no click while the browser session of the hub lives (step 5): the real end is the sign-out of the hub.

## 6. Requests that a sibling or a different site starts

A route cookie is `SameSite=Strict`, so a browser sends it with no request that a different site starts. A host
below the same registered domain is the same site: a page of `sonarr.example.com` gets the cookie of
`photos.example.com` sent with its requests. A name that Anima gives is below a domain on the Public Suffix List, so it
is its own site; a name below a domain of the person is not. Thus the proxy uses Fetch Metadata. Rule 2 of Section 3
refuses a request that has none, so each request that gets to this table has the header:

| `Sec-Fetch-Site` | `Sec-Fetch-Dest` | What the proxy does |
| --- | --- | --- |
| `same-origin` or `none` | Each | The next rule of Section 3 |
| `same-site` or `cross-site` | `document` | The continue page, with or without a route cookie. The browser lands on `/`: the proxy keeps no path and no body of such a request |
| `same-site` or `cross-site` | Each other value (`iframe`, `frame`, `embed`, `object`, `image`, `script`, `style`, `empty`, `websocket`, and the others) | `403`, before the check. No sibling can frame the application, load a deep path in a frame, include a script of it or read it with a request of its own |
| Each other value | — | `403` |

- **The continue page.** `200`, `Cache-Control: no-store`, `Content-Type: text/html; charset=utf-8`,
  `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Cross-Origin-Opener-Policy: same-origin` and the
  policy `default-src 'none'; script-src 'sha256-<hash of the script>'; base-uri 'none'; form-action 'none';
  frame-ancestors 'none'`. Its one script is `location.replace('/.anima/continue')`. That navigation starts on the
  route host, so the browser sends the `Strict` cookie with it. The opener policy cuts the handle of a sibling that
  opened the route with `window.open`, before the application loads. It changes no answer of the application.
- **A WebSocket.** The proxy accepts a WebSocket upgrade only when its one `Origin` is exactly the route origin
  (Section 3, rule 6). A browser always sends `Origin` on the handshake (RFC 6455, Section 10.2), no page can set it,
  and a WebSocket has no rule that stops a different origin from reading its messages. Rule 2 does not apply to a
  WebSocket upgrade, because not each engine sends Fetch Metadata on a handshake: in 2022 Chromium sent none
  ([WebKit bug 237550](https://bugs.webkit.org/show_bug.cgi?id=237550)), and no record shows a change. The exception
  opens no path for a page: Fetch makes `Upgrade` and `Connection` forbidden request headers, so only a real handshake
  of `new WebSocket` is an upgrade, and the proxy offers only `http/1.1`, so a WebSocket over HTTP/2 (RFC 8441)
  cannot arrive. A program that is not a browser still needs a valid route cookie (rule 7).
- **The tests of H330 b follow this text**, also where item 8 of Section 14 of the design says otherwise. Item 8:
  a request with no `Sec-Fetch-Site` gets `403`, also a `POST` with the `Origin` of the route host; a WebSocket
  upgrade with no `Sec-Fetch-Site` and the exact `Origin` passes. Item 11 runs with Firefox as well as WebKit and
  Chromium, and the exception can end only when it shows that each of them sends Fetch Metadata on a handshake.
- **Frames.** On each answer of the application with no `X-Frame-Options` and no `frame-ancestors` in a
  `Content-Security-Policy` header (a `Content-Security-Policy-Report-Only` header does not count), the proxy adds
  `X-Frame-Options: SAMEORIGIN` (Section 8). This is a second layer: the table above already refuses each frame that
  a sibling starts. An answer that sets its own `X-Frame-Options` or `frame-ancestors` keeps it.
- **The cost.** An application behind the gate cannot be in a frame of a different route, and a page of a different
  route cannot load a resource of it in the browser. A link or a redirect from a different site, for example the
  return of a sign-in of the application through a different site, lands on `/`. A browser with no Fetch Metadata
  (Chrome before 76, Firefox before 90, Safari before 16.4) cannot open a gated route.
- **The residuals.**
  - A link that a different program opens (a mail or chat application) is a navigation with `Sec-Fetch-Site: none`,
    as a bookmark is: Fetch Metadata cannot tell the two apart. It goes to its deep path with the cookie, or through
    the sign-in with its return path. A `GET` of the application that changes a state is open to such a link.
  - Each site can start the flow: a navigation to the route, or to `<hub origin>/routes/sign-in?route=<id>`, in a
    browser with a session of the hub, gives a route session with no click. The site gets no cookie and no handle,
    and the browser lands on `/` of the application.

## 7. The cookies

### 7.1 The three cookies

| Cookie | Host | Attributes | Life | Holds |
| --- | --- | --- | --- | --- |
| `__Host-anima` (exists, K7) | The hub origin only | `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain` | 7 days, or 12 hours on a hosted hub | The browser token of the hub |
| `__Host-anima-route` (new) | The host of one gated route only | `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain` | `Max-Age` to the `until` of its route session, at most 12 hours | `S` |
| `__Host-anima-route-return` (new) | The host of one gated route only | `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain` | `Max-Age=300`; cleared by `/.anima/continue` | The base64url, with no padding, of the bytes of one path and query of that host |

- The prefix `__Host-` makes a browser refuse each of them with a `Domain` attribute, from a page that is not
  `https`, or with a `Path` that is not `/`. No host below the same domain can set one for a different host.
- The proxy reads the route cookie and the return cookie only by their exact names. It takes a route cookie only when
  the request has exactly one cookie of that exact name. A cookie `__host-anima-route` that a script of the
  application makes does not count, and the removal of Section 2, which compares names with no case, still removes
  it from the request.
- The proxy makes `S` itself, from a random source of the operating system, and never takes it from a request: a
  value that a different person chose cannot become a session.

### 7.2 The return path

The proxy keeps a return path only when it starts with `/`, does not start with `//` or `/\`, has only the bytes 0x21
to 0x7E (a request target is ASCII, RFC 9112 Section 3.2), is at most 2,048 bytes, and does not start with
`/.anima/`. Each other path is `/`. It checks the path when it sets the cookie and again when it reads it, because a
script of the application can write a cookie of that name. The host is always the route host, so the return never
goes to a different host.

## 8. Answers of the application

On a gated route only, the proxy reads the head of each answer of the application, interim heads (`1xx`) and the
`101` of an upgrade included:

- It reads the head with the rules of `head::header` for a request: a line ends only at CRLF; a bare CR or LF, a
  NUL, a name that is not a token, more than 16 KiB or more than 100 headers give `502`, and the proxy closes the
  connection. The status line is `HTTP/1.0` or `HTTP/1.1`, one space, three digits, one space and a reason of zero
  or more bytes of HTAB, SP, VCHAR or obs-text (RFC 9112, Section 4). Each other status line gives `502`. The proxy
  writes the version that the application sent.
- It writes the head again, as `head::rewrite` does for a request. Thus the browser gets only lines that the proxy
  read.
- It removes each `Set-Cookie` whose text before the first `;`, with leading white space and `=` removed, starts with
  `__host-anima` or `anima_`, with no case. Thus the application cannot set, replace or fix a gate cookie, also with a
  nameless cookie. A script of the application cannot write an `HttpOnly` cookie that exists; it can write one that
  does not exist, but the hub never made its value, so `Check` refuses it.
- It removes each `Clear-Site-Data` header that holds `"cookies"` or `"*"`. Such a header removes the cookies of the
  whole registered domain, so on a hub on the same site also the cookie of the hub.
- It adds `X-Frame-Options: SAMEORIGIN` as Section 6 says.

After the head, the proxy copies the bytes as today.

## 9. The tables, the check and its cache

- **Two tables.** At each refresh the proxy reads `Table`, as today, and then `GatedTable` (K3). `Table` never holds
  a gated name. A name in the gated table is gated, also when the last `Table` that the proxy keeps holds it.
- **Fail closed.** A failed read of `Table` keeps the last table, as today. A failed read of `GatedTable`, also from a
  hub of an older image, makes the proxy serve no gated name until a read succeeds. A proxy of an older image never
  asks for the gated table, so it serves no gated name and still gets each change of the other names (R-815, item 2).
- **The refresh.** The proxy reads both tables each 15 seconds while its last gated table holds a name, and each 60
  seconds otherwise. When it reads a new `sessions` number, it empties its cache and checks each open connection of
  Section 10 again.
- **The check.** For a route cookie, the proxy sends `Check` with the name and `H(S)` (K3). The hub answers `ok` with
  `until`, or `refused`.
- **The cache.** Its key is the name and `H(S)`, so a cookie of one route never passes on a different route. The
  proxy keeps an `ok` for at most 15 seconds and never after `until`. It keeps a `refused` for 1 second. The cache
  holds at most 4,096 entries; the oldest goes out first. An `End` that the proxy sends removes its entry at once.
- **A limit on refused values.** The proxy counts values, not checks:
  - For each client address it keeps the set of the `H(S)` that the hub answered with `refused` in the current
    minute: at most 31 values for each address and 4,096 addresses; the oldest goes out first. A value in that set is
    not valid until the minute ends, and the proxy sends no `Check` for it. Thus a tab that sends one ended cookie
    costs one check in each minute.
  - Above 30 values in the set of an address, each new value of that address is not valid until the minute ends,
    with no `Check` (Section 3, rules 8 and 9).
  - The second rule never applies to a value that this proxy saw with `ok`. The proxy keeps the `H(S)` of each `ok`,
    also of each redeem: at most 4,096; the oldest goes out first. It checks such a value as usual, also above the
    limit. Only a browser of the operator can hold such a value, and an `ok` has no limit.
  - The cost: above the limit, only a value that this proxy never saw with `ok` (for example a cookie from before a
    restart of the proxy) is not valid. Its browser signs in again with no click at its next navigation (Section 5,
    step 3). A person with a session, a new sign-in and the checks of Section 10 still pass.
  - The last cost of a shared address: the redeem limit of Section 5, step 7 counts each well-formed redeem. Anyone on
    the same IPv4 address can send 11 grants that it made up in each minute, and each new sign-in of that address and
    route then gets `429`. People who already have a session still pass.
  - The residual: a client with many `/64` (a `/48` holds 65,536) makes 30 checks in each minute from each. The limit
    bounds one address, not the hub.
  - The redeem has the limit of Section 5, step 7.
- When the hub does not answer, the proxy passes nothing (`503`).

## 10. Long connections

The proxy checks the request of an upgrade as each other request. After `101` the bytes go both ways as today. The
proxy checks the route session of each open upgraded connection, and of each answer that is open for more than 60
seconds (server-sent events, a large download), again each 60 seconds and at each new `sessions` number. It closes the
connection when the hub answers `refused`, with the mechanism that closes the connections of a name that leaves the
table (`withdrawal.rs`). Thus an end reaches each new request within 15 seconds, and each open connection within 60
seconds or at the next read of the tables. These checks are of values that this proxy saw with `ok`, so the limit of
refused values never closes a connection of a session that lives.

When a check of an open connection, or a read of the tables, gets no answer, the connection stays open until the
first of the `until` of its last `ok` and 10 minutes after the last answer of the hub, and then the proxy closes it
(`withdrawal.rs`). The checks go on each 60 seconds in that time, and the first answer applies: a `refused` closes
the connection at once. Thus a door that stops while the hub still records ends keeps an ended session open for at
most 10 minutes. The cost: a WebSocket of a gated route closes after 10 minutes with no answer, and it cannot open
again in that time (`503`). A restart of the hub that takes less than 10 minutes closes no connection. A gated name that a read of the gated table
that succeeds no longer holds closes its connections at once, as a name that leaves the table does today.

## 11. Service workers (OD-HOST-138 A)

A service worker of the application sits between the browser and each path of its scope, `/.anima/` included. It can
read a grant in the post of Section 5, step 7, and it can answer navigations from its cache so that the gate never
shows. Three parts stop it:

1. **A name with no worker.** A gated route has a name that no `web` route of this hub had with `signIn` false (K1,
   K3, K2 `open_name`): each path that leaves a route with no gate writes its name. A new origin has no worker. A name
   that a different program served before can still have one: the form of the route says "A browser that opened this
   name before Anima served it may keep code of the application in front of the sign-in."
2. **A worker that removes itself.** For a request of Section 3, rule 1, with or without a route cookie, the proxy
   answers `200` with `Content-Type: text/javascript; charset=utf-8`, `Cache-Control: no-store` and this fixed
   script, which is valid as a classic script and as a module:

   ```js
   self.addEventListener('install', () => { self.skipWaiting(); });
   self.addEventListener('activate', (event) => {
     event.waitUntil(self.registration.unregister()
       .then(() => self.clients.matchAll({ type: 'window' }))
       .then((pages) => Promise.all(pages.map((page) => page.navigate(page.url)))));
   });
   ```

   It takes the place of each worker of its scope, removes its own registration and loads each open page again
   through the gate. A new registration of the application thus ends at once. A worker that exists ends at its next
   update check.
3. **The test.** The browser test of the design (Section 14, item 11) proves what each engine does with part 2, and
   tries `Clear-Site-Data: "storage"`. The proxy does not send `Clear-Site-Data`: it also deletes the sign-in and the
   offline data that the application keeps in the browser. The human check of H330 g includes a worker that exists.

The cost: the offline part of an application does not work behind the gate, and a route that gets the gate later
gets a new name.

## 12. Who passes, and what never passes

- Only a browser with Fetch Metadata that holds a valid route cookie. The hub gives a route session only through a
  ticket of a browser session of a person (K3). No bearer token of Anima passes the gate.
- **No path past the gate (OD-HOST-135 A).** A header that a client of the application sends with its own token
  (an API key of Sonarr, a password of Nextcloud) goes to the application unchanged, but it is not a pass of the
  gate: with no valid route cookie the request gets `401`, and with no `Sec-Fetch-Site` it gets `403`. Such a client
  uses a private route of the same application with `signIn` false, on the network of Anima.
- **The sign-in only on the hub origin (OD-HOST-134 A).** On a hub that a person hosts, the hub origin is on the
  network of Anima or the local network (SEC-008). A browser that cannot reach it cannot sign in, so a public gated
  route on such a hub gives no public path. The `303` of Section 5, step 3 names the hub origin to each visitor; the
  proxy cannot know which browser reaches the hub, so it does not hide it. The form of such a route says: "Visitors
  see the address of your hub. Only your devices can open it."

## 13. R-802 behind the gate

Item 4 of R-NEW-runtipidesigns changes item 4 of R-802 (K3 has the rule of the hub). A public gated route to an
entry that trusts local addresses needs no machine test of R-802 only while:

- Section 12 gives no path past the gate (OD-HOST-135 A);
- the name has no worker: each path that leaves a route with no gate writes its name to `open_name` (K3, K2 1065);
  and
- the proxy applies Section 3 (rule 2 included) and Sections 6 and 11.

Behind the gate, each request that reaches the application then comes from a browser with Fetch Metadata of a person
who signed in to the hub, and from no page of a sibling or a different site. The two residuals of Section 6 stay: a
link that a different program opens reaches its deep path, and each site can start the flow and land the browser on
`/`. A route with no gate keeps R-802.

## 14. The short words

| Where | Text |
| --- | --- |
| `403` of Section 3, rule 2 | "This browser is too old to open this site." |
| `401` of Section 3, rule 9 | "Sign in to Anima to open this." |
| `410` of `GET /routes/sign-in/go` (K7) | "This link expired. Open the application again." |
| `200` of `/.anima/sign-out` | "Signed out of this site." |
