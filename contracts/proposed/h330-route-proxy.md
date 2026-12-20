# Proposed: the proxy in front of a route with the sign-in of Anima (H330 a)

| Item | Value |
| --- | --- |
| Document | The proxy part of step H330 a of [hosting-route-sign-in.md](../../docs/proposals/hosting-route-sign-in.md) (version 2, HOST-075): what `anima-route-proxy` does on a route with `signIn`, its cookies, its pages and the flow with the hub. |
| Version | 1 (draft) |
| Date | 2026-12-20 |
| Status | Proposed by R-NEW-runtipidesigns (H330 a). Not contract: a reviewer separate from its writer reads it, and then the operator rules on it (CON-001). No contract of the proxy exists, so the text is in `contracts/proposed/`. After the ruling, task H330 c moves it to a contract file of its own. |
| The other parts | K1: [h330-k1.graphql](h330-k1.graphql). K2: migration 1065 of `routes` in [database.md](../database.md). K3: the section "routes: the sign-in in front of a route" and the wire in [hub-domains.md](../hub-domains.md). K7: the route cookies and `GET /routes/sign-in/go` in [conventions.md](../conventions.md). |
| Decisions | R-NEW-runtipidesigns: OD-HOST-134 A, OD-HOST-135 A, OD-HOST-136 A, OD-HOST-137 A, OD-HOST-138 A of [hosted-applications-plan.md](../../docs/plans/hosted-applications-plan.md). |

## 1. Terms

| Term | Meaning |
| --- | --- |
| Gated route | A `web` route whose `Named` entry of the table has `"sign_in": true`. |
| Route origin | `https://<name>`, as a browser writes it. |
| Hub origin | `hub_origin` of the table: the value of `ANIMA_PUBLIC_ORIGIN`. The proxy never takes it from a request. |
| Navigation | A request with `Sec-Fetch-Mode: navigate`; with no `Sec-Fetch-Mode`, a `GET` or `HEAD` whose `Accept` holds `text/html`. |
| Top-level navigation | A navigation with `Sec-Fetch-Dest: document`. |
| Route cookie | The one cookie with the exact name `__Host-anima-route` (names are case-sensitive). |
| Valid route cookie | Exactly one route cookie in the request, with a value of 43 base64url characters, for which `Check` gives `ok` (Section 9). |
| `S` | The value of a route cookie: 32 random bytes that the proxy made, as 43 base64url characters with no padding. |
| `H(S)` | The SHA-256 of the 32 bytes of `S`, as 64 lower-case hexadecimal digits. |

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

1. `POST /.anima/sign-in`: the redeem (Section 5, steps 7 and 8).
2. A request with `Service-Worker: script` or `Sec-Fetch-Dest: serviceworker`: the script of Section 11.
3. A request with no `Sec-Fetch-Site`, or with a value that is not `same-origin` and not `none`: the table of
   Section 6. This rule applies to each path, `/.anima/` included.
4. Each other path below `/.anima/`: the table of Section 4. It never goes to the application.
5. A WebSocket upgrade whose `Origin` is not exactly the route origin: `403` (Section 6).
6. A request with a valid route cookie: the proxy passes it to the application. A request for which the hub does
   not answer `Check`: `503` (fail closed).
7. A navigation with no valid route cookie: Section 5, step 3.
8. Each other request with no valid route cookie: `401` with `Cache-Control: no-store`,
   `Content-Type: text/plain; charset=utf-8` and the text "Sign in to Anima to open this."

## 4. The paths of the gate

| Path | Method | Answer |
| --- | --- | --- |
| `/.anima/sign-in` | `POST` | Section 5, steps 7 and 8 |
| `/.anima/continue` | `GET`, `HEAD` | Section 5, step 9; with no valid route cookie, the `303` of step 3 with no return cookie |
| `/.anima/sign-out` | `POST` | Section 5, step 10 |
| Each other path or method below `/.anima/` | Each | `404` |

## 5. The flow

1. **No route cookie, not a navigation.** Section 3, rule 8.
2. **A top-level navigation that a sibling or a different site starts.** Section 6.
3. **A navigation from the route host, a bookmark or a typed address.** For a `GET` or `HEAD` navigation whose
   `Sec-Fetch-Site` is `none` or `same-origin`, the proxy sets the return cookie with the path and the query of the
   request (Section 7.2). It then answers `303` with `Location: <hub origin>/routes/sign-in?route=<route id>`,
   `Cache-Control: no-store` and `Referrer-Policy: no-referrer`, so that the path of the route host never reaches the
   hub in a `Referer`. The route ID comes from the table. A navigation with no `Sec-Fetch-Site` (a browser with no
   Fetch Metadata) gets the continue page of Section 6 and no return cookie; its next request, to
   `/.anima/continue`, then gets the `303`. A navigation with a different method gets the `401` of Section 3, rule 8.
4. **The page of the hub.** `/routes/sign-in` is a page of the web client of the hub. The route ID is not a secret.
   With no browser session the page shows the sign-in of the hub, which then returns to this one page with its route
   ID, and to no other address. The sign-in form of Anima is only on the hub origin (OD-HOST-134 A): the proxy never
   serves a form that asks for a password. On a hosted hub, the return through the account site is task H330 f.
5. **The ticket.** With a browser session the page calls `startRouteSignIn(route)` (K1), a same-origin request with
   the cookie of the hub. It then loads `/routes/sign-in/go?ticket=<ticket>` with `location.replace`.
6. **The grant.** `GET /routes/sign-in/go` (K7) spends the ticket, checks the browser session, makes the grant
   (K3) and answers with a page that posts the grant to `https://<name>/.anima/sign-in`.
7. **The redeem.** The proxy refuses with `400` and no detail a post whose `Content-Type` is not
   `application/x-www-form-urlencoded`, a body above 512 bytes, an `Origin` that is not exactly the hub origin, or a
   body that is not exactly one field `grant` of 43 base64url characters. Above 10 redeems in one minute for one client
   address and one route, it answers `429`. It then makes `S` and sends `Redeem` with the name, the grant and `H(S)`
   (K3). When the hub does not answer: `503`.
8. **The cookie.** On `ok`, the proxy answers `200` with
   `Set-Cookie: __Host-anima-route=<S>; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=<seconds to until>` and the
   continue page of Section 6. A redirect does not work here: after a post from a different site, the next request of
   a redirect is still cross-site, so the browser would not send a `Strict` cookie. On `refused`, or when the seconds
   to `until` are not above 0, the proxy answers the `303` of step 3 with no return cookie, at most two times in one
   minute for one client address, and then `403`.
9. **The continue.** `GET /.anima/continue` with a valid route cookie: the proxy reads the return cookie, clears it
   (`Max-Age=0`), checks its path (Section 7.2) and answers `303` to that path, or to `/`.
10. **The sign-out.** `POST /.anima/sign-out` with `Sec-Fetch-Site: same-origin`, or with no `Sec-Fetch-Site` and an
    `Origin` that is exactly the route origin: the proxy sends `End`, clears the route cookie and answers `200` with
    `Cache-Control: no-store` and the text "Signed out of this site." Each other such post: `403`.

## 6. Requests that a sibling or a different site starts

A route cookie is `SameSite=Strict`, so a browser sends it with no request that a different site starts. A host
below the same registered domain is the same site: a page of `sonarr.example.com` gets the cookie of
`photos.example.com` sent with its requests. A name that Anima gives is below a domain on the Public Suffix List, so it
is its own site; a name below a domain of the person is not. Thus the proxy uses Fetch Metadata:

| `Sec-Fetch-Site` | `Sec-Fetch-Dest` | What the proxy does |
| --- | --- | --- |
| `same-origin` or `none` | Each | The next rule of Section 3 |
| `same-site` or `cross-site` | `document` | The continue page, with or without a route cookie. The browser lands on `/`: the proxy keeps no path and no body of such a request |
| `same-site` or `cross-site` | Each other value (`iframe`, `frame`, `embed`, `object`, `image`, `script`, `empty`, `websocket`, and the others) | `403`, before the check. No sibling can frame the application, load a deep path in a frame or read it with a request of its own |
| Absent | — | A `GET` or `HEAD` goes on to the next rule. Each other method goes on only with an `Origin` that is exactly the route origin; else `403` |
| Each other value | — | `403` |

- **The continue page.** `200`, `Cache-Control: no-store`, `Content-Type: text/html; charset=utf-8`,
  `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer` and the policy
  `default-src 'none'; script-src 'sha256-<hash of the script>'; base-uri 'none'; form-action 'none';
  frame-ancestors 'none'`. Its one script is `location.replace('/.anima/continue')`. That navigation starts on the
  route host, so the browser sends the `Strict` cookie with it.
- **A WebSocket.** The proxy accepts an upgrade only when its one `Origin` is exactly the route origin (Section 3,
  rule 5). A browser always sends `Origin` on the handshake (RFC 6455), also a browser with no Fetch Metadata, and a
  WebSocket has no rule that stops a different origin from reading its messages.
- **Frames.** On each answer of the application with no `X-Frame-Options` and no `frame-ancestors` in a
  `Content-Security-Policy` header (a `Content-Security-Policy-Report-Only` header does not count), the proxy adds
  `X-Frame-Options: SAMEORIGIN` (Section 8).
- **The cost.** An application behind the gate cannot be in a frame of a different route, and a page of a different
  route cannot load a resource of it in the browser.
- **The residual.** A browser with no Fetch Metadata (Safari before 16.4) still lets a sibling navigate to a deep
  path with the cookie. It still gets the check of `Origin` on an upgrade and on each method but `GET` and `HEAD`, and
  `X-Frame-Options`.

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

The proxy keeps a return path only when it starts with `/`, does not start with `//` or `/\`, has no character below
U+0020 and no U+007F, is at most 2,048 bytes, and does not start with `/.anima/`. Each other path is `/`. It checks
the path when it sets the cookie and again when it reads it, because a script of the application can write a cookie of
that name. The host is always the route host, so the return never goes to a different host.

## 8. Answers of the application

On a gated route only, the proxy reads the head of each answer of the application, interim heads (`1xx`) and the
`101` of an upgrade included, with the limits of the head of a request: 16 KiB and 100 headers. A head above a limit
gets `502` and the proxy closes the connection. In the head it:

- removes each `Set-Cookie` whose cookie name, with no case, starts with `__host-anima` or `anima_`. Thus the
  application cannot set, replace or fix a gate cookie. A script of the application cannot write an `HttpOnly` cookie
  that exists; it can write one that does not exist, but the hub never made its value, so `Check` refuses it;
- adds `X-Frame-Options: SAMEORIGIN` as Section 6 says.

After the head, the proxy copies the bytes as today.

## 9. The check and its cache

- For a route cookie, the proxy sends `Check` with the name and `H(S)` (K3). The hub answers `ok` with `until`, or
  `refused`.
- The proxy keeps an `ok` for at most 15 seconds and never after `until`. It keeps a `refused` for 1 second. The cache
  holds at most 4,096 entries; the oldest goes out first. An `End` that the proxy sends removes its entry at once.
- The check has no limit of its own beyond the cache. The redeem has the limit of Section 5, step 7.
- When the hub does not answer, the proxy passes nothing (`503`).
- The proxy reads the table each 15 seconds while a name of the table has `sign_in` true, and each 60 seconds
  otherwise. When it reads a new `sessions` number, it empties its cache and checks each open connection of
  Section 10 again.
- A table in which a name has `sign_in` true and that has no `hub_origin` or no `route` for that name: the proxy
  serves no gated name of it.

## 10. Long connections

The proxy checks the request of an upgrade as each other request. After `101` the bytes go both ways as today. The
proxy checks the route session of each open upgraded connection, and of each answer that is open for more than 60
seconds (server-sent events, a large download), again each 60 seconds and at each new `sessions` number. It closes the
connection when the hub answers `refused`, with the mechanism that closes the connections of a name that leaves the
table (`withdrawal.rs`). Thus an end reaches each new request within 15 seconds, and each open connection within 60
seconds or at the next read of the table.

## 11. Service workers (OD-HOST-138 A)

A service worker of the application sits between the browser and each path of its scope, `/.anima/` included. It can
read a grant in the post of Section 5, step 7, and it can answer navigations from its cache so that the gate never
shows. Three parts stop it:

1. **A name with no worker.** A gated route has a name that no `web` route of this hub had with `signIn` false (K1,
   K3, K2 `open_name`). A new origin has no worker. A name that a different program served before can still have
   one: the form of the route says "A browser that opened this name before Anima served it may keep code of the
   application in front of the sign-in."
2. **A worker that removes itself.** For a request of Section 3, rule 2, with or without a route cookie, the proxy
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

- Only a browser that holds a valid route cookie. The hub gives a route session only through a ticket of a browser
  session of a person (K3). No bearer token of Anima passes the gate.
- **No path past the gate (OD-HOST-135 A).** A header that a client of the application sends with its own token
  (an API key of Sonarr, a password of Nextcloud) goes to the application unchanged, but it is not a pass of the
  gate: with no valid route cookie the request gets `401`. Such a client uses a private route of the same application
  with `signIn` false, on the network of Anima.
- **The sign-in only on the hub origin (OD-HOST-134 A).** On a hub that a person hosts, the hub origin is on the
  network of Anima or the local network (SEC-008). A browser that cannot reach it cannot sign in, so a public gated
  route on such a hub gives no public path. The `303` of Section 5, step 3 names the hub origin to each visitor; the
  proxy cannot know which browser reaches the hub, so it does not hide it. The form of such a route says: "Visitors
  see the address of your hub. Only your devices can open it."

## 13. R-802 behind the gate

Item 4 of R-NEW-runtipidesigns changes item 4 of R-802 (K3 has the rule of the hub). A public gated route to an
entry that trusts local addresses needs no machine test of R-802 only while:

- Section 12 gives no path past the gate (OD-HOST-135 A); and
- the proxy applies Sections 6 and 11.

Behind the gate, each request that reaches the application then comes from the browser of a person who signed in to
the hub, and from no page of a sibling or a different site. A route with no gate keeps R-802.

## 14. The short words

| Where | Text |
| --- | --- |
| `401` of Section 3, rule 8 | "Sign in to Anima to open this." |
| `410` of `GET /routes/sign-in/go` (K7) | "This link expired. Open the application again." |
| `200` of `/.anima/sign-out` | "Signed out of this site." |
