---
kind: Proposal
state: Draft
evidence: Version 2 (2026-12-20) is the design of task H329 of hosted-applications-plan.md for HOST-075 and OD-HOST-49 B (R-NEW-runtipi approves HOST-075 for a design first). A reviewer separate from its writer read version 1 (docs/research/hosting/h329-design-review.md); version 2 answers each finding (Section 17). The K1, K2, K3 and proxy changes of Section 12 are proposed, not contract (CON-001). Nothing is built. Its open decisions are OD-HOST-134 to OD-HOST-138 of the plan; they wait for the operator.
---

# Proposal: a sign-in of Anima in front of a route (HOST-075, task H329)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 2. Date: 2026-12-20. Version 1 (2026-12-20) was the first form; version 2 has the changes of the review
([h329-design-review.md](../research/hosting/h329-design-review.md), Section 17).
From: task H329 of [hosted-applications-plan.md](../plans/hosted-applications-plan.md). OD-HOST-49 was decided "A, then
B (a sign-in of Anima in front of a route) after its design" (R-803). R-NEW-runtipi approves HOST-075 for a design
first.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it until the
decisions of Section 15 and the ruling of step H330 a (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use, row 4.9 of the [priority order](../plan/priorities.md) (hosted
applications). The plan that this proposal changes is [hosted-applications-plan.md](../plans/hosted-applications-plan.md)
(task H330).
Identifiers: no new requirement. HOST-075 is in the plan. OD-HOST-134 to OD-HOST-138 are rows of its open decisions.
Language: STE (design specification Section 0).
Source of the idea: Runtipi (runtipi/runtipi@939168f, GPL-3.0), whose dashboard makes a grant of one use for the host
of an application, after which that host sets a cookie of its own. This text takes the idea only and copies no code.

## 1. What this design is for

A route of the hub serves an application to the internet (public) or to the network of Anima (private). Many
applications have a weak sign-in, or none from a local address: R-802 refuses a public route to such an entry unless
its recipe turns its own sign-in on. A sign-in of Anima in front of a route lets the proxy of the hub pass a request
only for a person who signed in to this hub.

The design must keep AC-D45 and Section 12.3 of [hosted-applications-stage-2.md](hosted-applications-stage-2.md): each
application has its own origin, and no cookie of the hub ever reaches an application. Thus the hub cannot simply read
its own cookie on the host of the application. The design uses two steps: a grant of one use, which the hub gives for
one host, and then a cookie that only that host holds.

This design does not cover: a sign-in by a different provider (OIDC), guests with no account of the hub, a sign-in
in front of a stream (a stream has no HTTP), and a sign-in in front of a redirect.

## 2. What exists

| Part | Today | Where |
| --- | --- | --- |
| The access of a route | `PUBLIC` or `PRIVATE`; a new route is private | `ApplicationRouteAccess` in [schema.graphql](../../contracts/schema.graphql); `routes.route.access` (migration 1061) |
| The proxy | The process `anima-route-proxy`, with a user of its own. It reaches the hub only through a Unix socket (`ANIMA_ROUTES_SOCKET`, mode `0660`, one peer user), with JSON lines: `Table`, `Connect`, `Count` | `crates/route-proxy/src/wire.rs`; `crates/hub/src/work/routes/door.rs`; K3, the domain `routes` |
| Headers to the application | The proxy drops `Forwarded`, `X-Real-IP`, `X-Forwarded-*` and `X-Anima-*`, removes each cookie whose name starts with `__host-anima` or `anima_`, sets `X-Forwarded-For` and `X-Forwarded-Proto` again, and answers 421 when `Host` is not the SNI name. One request goes on each connection to the application | `crates/route-proxy/src/head.rs` |
| Answers of the application | The proxy reads the status line only, then copies the bytes | `crates/route-proxy/src/relay.rs` |
| The cookie of the hub | `__Host-anima`: `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain`. Read only for a request with no `Authorization` header and with one `Origin` equal to `ANIMA_PUBLIC_ORIGIN`. 7 days on a hub that a person hosts; 12 hours and 30 minutes idle on a hosted hub (HMD-062) | [conventions.md](../../contracts/conventions.md); `crates/hub/src/fleet/access/browser.rs`, `tokens.rs` |
| The sign-in of the hub | `/sign-in`: a password, then a TOTP code. A hosted hub signs a person in through the account site and a browser ticket (HMD-061). No sign-in takes a return address | `apps/client/src/routes/sign-in/`; `crates/hub/src/fleet/access/login/browser_ticket.rs` |
| The names of routes | Never at or below the name of the hub, never at or below a domain of `ANIMA_ROUTES_COOKIE_DOMAINS`. The hub warns when a name and the hub share a domain (`sameSiteAsHub`) | `crates/hub/src/work/routes/names.rs` |
| A handoff of a session to a different host | The preview of Code: a grant of one use and 60 seconds, a `POST /.anima/handoff`, a host cookie `__Host-anima-preview`, and a same-origin script that loads `/` | `crates/hub/src/fleet/code_previews.rs` |

The binding of a route to the application, the consent of the machine and the serving are task H112 (Not started).
This design needs H112: it gates a route that serves.

## 3. The design in short

- A web route gets a new member, `signIn`: a truth value, false by default. It is set with the same review as the
  access of the route (H109, H114).
- The proxy passes a request of such a route only with a valid route cookie, `__Host-anima-route`, on the host of the
  route. The cookie holds a random value that the proxy made. The hub keeps only its SHA-256.
- A browser with no route cookie goes to the hub origin. The person signs in there, as always. The hub then gives a
  grant: one use, 60 seconds, bound to one route name and one browser session of the hub.
- A page of the hub posts the grant to `https://<route>/.anima/sign-in`. The proxy gives it to the hub, which spends
  it. The proxy then sets the route cookie for that host only.
- The cookie of the hub never leaves the hub origin. The route cookie never leaves the route host, and the proxy
  removes it from each request before the request goes to the application.
- A route session ends with the browser session of the hub that made it, at its own end, and when the route changes.
- A page of a sibling host or a different site can only navigate to the route, and lands on `/`. Each other request
  of such a page gets `403`, and a WebSocket needs the `Origin` of the route host. A gated route has no service worker.

## 4. The flow

```text
Browser                     Proxy (route host)              Hub (hub origin)
   │ GET /albums/2             │                                 │
   ├──────────────────────────►│ no route cookie                 │
   │ 303 to hub /routes/sign-in?route=<id>                       │
   │◄──────────────────────────┤ (keeps the path in a cookie     │
   │                           │  of the route host, Section 6)  │
   │ GET /routes/sign-in?route=<id>                              │
   ├────────────────────────────────────────────────────────────►│ web client page
   │   (sign in with the password and TOTP if there is no session)│
   │ mutation startRouteSignIn(route) → ticket                   │
   ├────────────────────────────────────────────────────────────►│ same origin, cookie
   │ GET /routes/sign-in/go?ticket=…                             │
   ├────────────────────────────────────────────────────────────►│ spends the ticket, makes the grant
   │ 200: a form that posts the grant to the route host          │
   │◄────────────────────────────────────────────────────────────┤
   │ POST /.anima/sign-in  grant=…                               │
   ├──────────────────────────►│ makes a session value S         │
   │                           │ Redeem(name, grant, SHA-256(S)) │
   │                           ├────────────────────────────────►│ spends the grant, keeps the hash
   │                           │◄────────────────────────────────┤ ok, until
   │ 200: Set-Cookie __Host-anima-route=S; script loads /.anima/continue
   │◄──────────────────────────┤                                 │
   │ GET /.anima/continue      │                                 │
   ├──────────────────────────►│ 303 to /albums/2                │
   │ GET /albums/2 (cookie S)  │ Check(name, SHA-256(S)) ───────►│
   ├──────────────────────────►│ passes, without the cookie, to the application
```

The steps, with their rules:

1. **No route cookie.** The proxy finds no valid route cookie on a request of a route with `signIn` true. A request
   that is not a navigation gets `401`, with `Cache-Control: no-store` and the short text "Sign in to Anima to open
   this." A navigation is a request with `Sec-Fetch-Mode: navigate`, or, with no such header, a `GET` or `HEAD` whose
   `Accept` holds `text/html`.
2. **A navigation from a different site.** A browser does not send a `Strict` cookie on a navigation that a
   different site starts, also when it holds one. A sibling host below the same registered domain is the same site,
   so the browser does send the cookie on a navigation that a sibling starts. Thus, for each top-level navigation
   (`Sec-Fetch-Dest: document`) whose `Sec-Fetch-Site` is `cross-site` or `same-site`, with or without a route cookie,
   the proxy answers `200` with a small page whose one script runs `location.replace('/.anima/continue')`. That
   navigation starts on the route host, so the browser sends the cookie with it. The proxy keeps no path of such a
   request: a link from a different site or from a sibling always lands on `/` (Section 10.2). A navigation with no
   `Sec-Fetch-Site` (an old browser) gets the same page when it has no route cookie, and passes when it has one
   (Section 13 gives this residual).
3. **A navigation from the route host, a bookmark or a typed address.** For a `GET` or `HEAD` navigation whose
   `Sec-Fetch-Site` is `none` or `same-origin`, the proxy sets the cookie `__Host-anima-route-return` with the path
   and the query of the request (Section 6.3). It then answers `303` to `<hub origin>/routes/sign-in?route=<route
   id>`. It takes the hub origin from the table that the hub gives (Section 12.4), never from the request.
   `/.anima/continue` with no valid route cookie gives the same `303`.
4. **The page of the hub.** `/routes/sign-in` is a page of the web client of the hub. The route ID in its address is
   not a secret. With no browser session, the page shows the sign-in of the hub (on a hosted hub: the sign-in of the
   account site, Section 11.3), which then comes back to this page. Today the sign-in of the hub always goes to
   `/devices`; it gets this one return, to this one page of the hub.
5. **The ticket.** With a session, the page calls the mutation `startRouteSignIn(route)`, a same-origin request with
   the cookie of the hub. The hub checks the route (Section 8). It gives a ticket: 32 random bytes, one use, 30
   seconds, bound to the browser session and the route; the hub keeps its SHA-256. The page goes to
   `/routes/sign-in/go?ticket=<ticket>` with `location.replace`. The web client has `form-action 'none'`, so it
   cannot post a form to a different host itself; this second page can.
6. **The grant.** `GET /routes/sign-in/go` spends the ticket in one statement, checks the browser session again,
   and makes the grant: 32 random bytes, one use, 60 seconds, bound to the route ID, the route name and the browser
   session. The hub keeps its SHA-256. The answer is a page with one hidden form, `POST
   https://<route name>/.anima/sign-in`, field `grant`, and a script that submits it. Its headers:
   `Cache-Control: no-store`, `Referrer-Policy: strict-origin` (the browser then sends the origin of the hub as
   `Origin` and as `Referer`, with no path and no ticket; `no-referrer` would make the `Origin` of the post `null`),
   and the policy
   `default-src 'none'; script-src 'sha256-<hash of the script>'; form-action https://<route name>; base-uri 'none';
   frame-ancestors 'none'`. A spent or old ticket gets a short page "This link expired. Open the application again."
7. **The redeem.** The proxy answers `POST /.anima/sign-in` itself. It refuses (`400`, with no detail) a body that is
   not `application/x-www-form-urlencoded`, above 512 bytes, or with an `Origin` that is not the hub origin. It makes
   a session value S of 32 random bytes and sends `Redeem` with the route name, the grant and SHA-256(S). The hub, in
   one transaction: finds the grant by its hash, refuses it when it is spent, expired, of a different route name, of a
   browser session that ended, or of a route that does not serve or has `signIn` false; marks it spent; writes the
   route session with the hash of S. It answers `ok` with the end time, or `refused`.
8. **The cookie.** On `ok`, the proxy answers `200` with
   `Set-Cookie: __Host-anima-route=<S>; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=<seconds to the end>` and
   a page whose one script runs `location.replace('/.anima/continue')`, with the same kind of policy as step 6 and
   `form-action 'none'`. A redirect would not work here: after a post from a different site, the next request of a
   redirect is still "cross-site", so a `Strict` cookie would not go with it. The script makes a navigation of the
   route host itself. On `refused` the proxy answers `303` to the page of step 4 again, at most two times in one
   minute for one client address, then `403`.
9. **The continue.** `GET /.anima/continue` with a valid route cookie: the proxy reads and clears
   `__Host-anima-route-return`, checks the path (Section 6.3) and answers `303` to it, or to `/`.
10. **Each later request.** The proxy reads the route cookie, checks it with the hub (Section 10.3), removes it, and
   passes the request.

## 5. The grant and the ticket

| | Ticket | Grant |
| --- | --- | --- |
| Made by | `startRouteSignIn`, for a browser session | `GET /routes/sign-in/go`, for a spent ticket |
| Size | 32 random bytes, base64url | 32 random bytes, base64url |
| Life | 30 seconds, one use | 60 seconds, one use |
| Bound to | The browser session and the route ID | The browser session, the route ID and the route name |
| Where it goes | The address of a page of the hub origin | The body of a post to the route host. Never an address, so never a `Referer`, a history entry or a log line |
| What the hub keeps | SHA-256, in memory; in the database when the hub runs more than one process | SHA-256, in the database, deleted one day after its end |
| Spent by | The hub, in one statement | The hub, in one transaction with the new route session |

The hub logs each route by its template only (conventions.md, HTTP surface), so the ticket in the address of
`/routes/sign-in/go` is in no log of the hub. A reverse proxy in front of a hub that a person hosts can log the whole
address, and the browser keeps it in its history. The hub spends the ticket before any other step of `/go`, so such a
copy is of no use after the first load. The proxy logs no path, no query, no header and no body (Section 12.3 of the
stage-2 proposal).

## 6. The cookies and their scope

### 6.1 The three cookies

| Cookie | Host | Attributes | Life | What it holds |
| --- | --- | --- | --- | --- |
| `__Host-anima` (exists) | The hub origin only | `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain` | 7 days, or 12 hours on a hosted hub | The browser token of the hub |
| `__Host-anima-route` (new) | The host of one route only | `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain` | To the end of the route session (OD-HOST-137) | The value S that the proxy made |
| `__Host-anima-route-return` (new) | The host of one route only | `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain` | 300 seconds; cleared by `/.anima/continue` | One path and query of that host |

The prefix `__Host-` makes a browser refuse each of them with a `Domain` attribute, from a page that is not
`https`, or with a `Path` that is not `/`. Thus no host below the same domain can set one for a different host.

`SameSite=Strict` has one cost: a link from a different site, also from the pages of the hub, arrives with no route
cookie. Step 2 of Section 4 sends such a browser to `/.anima/continue` on the route host, where the cookie goes with
the request. The link then lands on `/`, not on its deep path.

### 6.2 What the proxy does with them

- The proxy removes each cookie whose name starts with `__host-anima` or `anima_` from each request before it goes to
  the application (this exists). Thus the application never gets the route cookie or the return cookie.
- New: on a route with `signIn` true, the proxy reads the head of each answer of the application, with the limits of
  the head of a request (16 KiB, 100 headers), and removes each `Set-Cookie` whose name starts with `__host-anima` or
  `anima_`. Thus the application cannot set, replace or fix a gate cookie. A script of the application cannot write
  an `HttpOnly` cookie that exists. It can write one that does not exist, but the hub never made its value, so the
  check refuses it.
- The proxy reads the route cookie and the return cookie by their exact names (`__Host-anima-route`,
  `__Host-anima-route-return`), because cookie names are case-sensitive. It takes a route cookie only when the request
  has exactly one cookie of that exact name, as the hub does for its own cookie. A cookie `__host-anima-route` that a
  script of the application makes does not count, and the removal of the first item, which compares names with no
  case, still removes it.
- The proxy makes S itself and never takes it from a request: a session value that a different person chose cannot
  become a session.

### 6.3 The return path

The proxy keeps a return path only when it starts with `/`, does not start with `//` or `/\`, has no character below
U+0020 and no U+007F, is at most 2,048 bytes, and does not start with `/.anima/`. Each other path is `/`. The host
is always the route host, so the return is never an address of a different host.

## 7. Sign-out and the end of a route session

A route session ends at the first of these:

- the end of its life (OD-HOST-137): at most 12 hours, and never after the end of its browser session of the hub;
- on a hosted hub, 30 minutes with no request (as HMD-062);
- the end of its browser session of the hub: `logout`, the end of its life, its removal from the list of sessions;
- a `POST /.anima/sign-out` on the route host, with `Sec-Fetch-Site: same-origin` or an `Origin` equal to the route
  host. The proxy sends `End`, clears the route cookie and answers `303` to `/`;
- the removal of the route, a change of its name, its target or its access, `signIn` set to false, or the loss of
  the consent of the machine (H112): the hub deletes each route session of the route;
- the removal of the session in the list of the hub (Section 12.1, `endRouteSession`).

A browser session has at most 16 route sessions of one route; a new one ends the oldest. The record of a route session refers to its browser session with a foreign key that deletes it with that session.
The hub raises a number of the table, `sessions`, each time a route session ends early. The proxy reads the table
each 15 seconds while a route of the table has `signIn` true, and each 60 seconds otherwise (`REFRESH` today). When it
reads a new `sessions` number, it empties its cache of checks and checks each open upgraded connection and each long
answer again (Section 10.4). An `End` that the proxy sends removes that entry from its own cache at once. Thus an end
reaches each new request within 15 seconds (the cache, Section 10.3), and each open connection within 15 seconds of
the next read of the table.

A route session does not count as a use of its browser session of the hub. HMD-062 (approved, R-266) ends a browser
session of a hosted hub after 30 minutes with no use, and a page of the application, which is code of a different
publisher, must not keep the session of the hub alive. On a hosted hub the 30 minutes with no request are counted on
the route session and on the browser session apart. A change of that rule would be a new open decision that names
HMD-062.

## 8. Which persons may pass

- The hub gives a ticket only to a request that the hub signs in by its browser cookie (`TokenKind::Browser`), with
  the actor `USER`. A login token, a linked command line, an API key and an MCP tool get no ticket and no grant. No
  bearer token of Anima ever passes the gate.
- The person must be the operator of this hub. On a hub that a person hosts that is the one operator (OD-2). On a
  hosted hub it is the account of the hub.
- The route must serve (H112), be of the kind `WEB`, and have `signIn` true.
- Guests (a person with no account of this hub) do not pass in this version. An application that a family shares
  keeps its own sign-in for them, on a route without `signIn`, or the family uses the network of Anima.
- When a hub has more than one person, a route needs a list of the persons who may pass. That is a later decision,
  with the accounts of more persons.

## 9. Clients of the application that cannot sign in

A mobile application, a sync program and a script cannot follow the flow of Section 4. They send their own token of
the application (an API key of Sonarr, a password of Nextcloud) in a header. The proxy passes that header to the
application unchanged, but the header is not a pass of the gate: with no route cookie, the request gets `401`.

In this version such a client uses a private route of the same application, with no `signIn`, on the network of
Anima (OD-HOST-135, option A). A later version can let a recipe name the paths that have their own sign-in, each with
a test of the machine as R-802 asks (option B).

## 10. What the proxy does on a route with `signIn`

### 10.1 The paths of the gate

The proxy answers each path that starts with `/.anima/` itself, and never passes it to the application:

| Path | Method | Answer |
| --- | --- | --- |
| `/.anima/sign-in` | `POST` | Section 4, steps 7 and 8 |
| `/.anima/continue` | `GET` | Section 4, steps 3 and 9 |
| `/.anima/sign-out` | `POST` | Section 7 |
| Each other path below `/.anima/` | Each | `404` |

A route with `signIn` false passes each path, as today.

### 10.2 Requests that a different site starts

A route cookie is `SameSite=Strict`, so a browser sends it on no request that a different site starts. A host below
the same registered domain is the same site: `photos.example.com` and `sonarr.example.com` are one site, and a page
of a sibling application (a different publisher) gets the cookie sent with its requests. A name that Anima gives is
below a domain on the Public Suffix List, so it is its own site; a name below a domain of the person is not. Thus, on
a route with `signIn` true, for each request that would go to the application:

| `Sec-Fetch-Site` | `Sec-Fetch-Dest` | What the proxy does |
| --- | --- | --- |
| `same-origin` or `none` | Each | The check of Section 10.3, then the application |
| `same-site` or `cross-site` | `document` (a top-level navigation) | The page of step 2 of Section 4: the browser lands on `/` with its cookie, as with no cookie |
| `same-site` or `cross-site` | Each other value (`iframe`, `frame`, `embed`, `object`, `image`, `script`, `empty`, and the others) | `403`, before the check. Thus no sibling can frame the application, load a deep path in a frame, or read it with a request of its own |
| Absent (a browser with no Fetch Metadata) | — | A `GET` or `HEAD` passes with a route cookie, or gets the page of step 2 with none. Each other method passes only with an `Origin` equal to the route host |

- **A WebSocket.** The proxy accepts an upgrade only when `Origin` is equal to the route host. A browser always sends
  `Origin` on the handshake (RFC 6455), also a browser with no Fetch Metadata. A WebSocket has no rule that stops a
  different origin from reading its messages, so this check is the one stop.
- **Frames.** On each answer of the application that has no `X-Frame-Options` and no `frame-ancestors` in a
  `Content-Security-Policy`, the proxy adds `X-Frame-Options: SAMEORIGIN`. This also stops a frame of a sibling on a
  browser with no Fetch Metadata. It uses the reader of the head of an answer of Section 6.2.
- **The cost.** One application behind the gate cannot load a resource of a different route from the page of the
  browser, and cannot be in a frame of a different route. This is rare for the entries of the catalogue.

### 10.3 The check

- The proxy sends `Check` with the route name and SHA-256 of the cookie value. The hub answers `ok` with the end time,
  or `refused`. The hub compares the route name of the session with the name of the request.
- The proxy keeps an `ok` for at most 15 seconds and never after the end time; it keeps a `refused` for 1 second. Its
  cache holds at most 4,096 entries, the oldest out first. An `End` that the proxy sends removes the entry from its
  cache.
- The check has no limit of its own beyond the cache. (Runtipi's endpoint of the same kind had a limit, and its users
  saw applications break, runtipi/runtipi#2581.) The redeem has a limit: 10 in each minute for one client address and
  one route.
- When the hub does not answer, the proxy passes nothing (`503`): fail closed.

### 10.4 Upgraded connections

The proxy checks the request of a WebSocket upgrade as each request, and its `Origin` (Section 10.2). After `101`
the bytes go both ways as today. A long answer that is not an upgrade (server-sent events, a large download) is a long
connection too. The proxy checks the session of each open upgraded connection and each answer that is open for more
than 60 seconds again each 60 seconds and at each new `sessions` number of the table, and closes the connection when
the session has ended. It uses the existing mechanism that closes the connections of a route that leaves the table
(`withdrawal.rs`).

### 10.5 Service workers

A service worker of the application sits between the browser and each path of its scope on the route host,
`/.anima/` included. It can read a grant in the post of step 7, and a program outside a browser can then redeem it
from a different computer, because such a program can send any `Origin`. It can also answer each navigation from its
cache, so that the gate never shows. When an update check of a worker fails, the browser keeps the worker that it has.
Thus a refusal of new workers is not enough. The design has three parts (OD-HOST-138):

1. **A name with no worker.** The hub keeps each name that a route of this hub served with no gate, also the name of
   a route that was removed. When a person turns `signIn` on for a route whose name is in that list, the hub asks for a
   new route name: a new origin has no worker. A name outside that list (a domain that the person used with a different
   program before) can have a worker. The form of the route says: "A browser that opened this name before Anima served
   it may keep code of the application in front of the sign-in."
2. **A worker that removes itself.** On a route with `signIn`, the proxy answers each request with the header
   `Service-Worker: script` itself, with a fixed script that takes the place of each worker of its scope and then
   removes its own registration. A new registration of the application thus ends at once. A worker that exists ends at
   its next update check, which a browser makes at least once in each 24 hours of use.
3. **The test.** The browser test of Section 14, item 11, proves what each engine does with the script of part 2. It
   also tries `Clear-Site-Data: "storage"`, which the reviewer proposes as a further barrier. The proxy does not send
   it by default: it also deletes what the application keeps in the browser (its own sign-in, its offline data), and a
   route with a name of part 1 has no worker to remove. The human check of H330 g includes a worker that exists.

## 11. Against the rules that exist

### 11.1 AC-D45 and Section 12.3 of the stage-2 proposal

- Each application keeps its own origin. The gate adds nothing below the hub origin, and no page of an application
  under it.
- The cookie of the hub stays host-only on the hub origin. The names of routes stay outside the hub and outside the
  cookie domains of the hub (`names.rs`). The proxy still removes each cookie of the hub.
- The sign-in form of the hub is only on the hub origin. The proxy never serves a form that asks for a password: a
  script of the application on the route host could read such a form.
- What passes between the two hosts is a grant of one use for one host, in the body of a post, never a cookie of
  the hub and never a token of the hub.

### 11.2 R-802 (entries that trust local addresses)

R-802 refuses a public route to a marked entry with no test of the machine, because each request through the proxy
comes from a local address. Behind the gate, each request that reaches the application comes from the browser of
the operator, and from no page of a sibling or of a different site: that holds only with the rules of Sections 10.2
and 10.5. OD-HOST-136 asks whether a public route with `signIn` true to a marked entry may serve without that test,
while it has no bypass of Section 9. That changes item 4 of R-802, which R-803 confirmed, so it needs a ruling. With
OD-HOST-134 A it helps only a hosted hub.

### 11.3 SEC-008 and a hub that a person hosts

SEC-008 keeps the hub, and its sign-in, off the public internet. A hosted hub has a public origin
(`https://<hub id>.hub.anima.ing`, HMD-069), so a visitor on the internet can sign in there. A hub that a person
hosts has its origin on the network of Anima or on the local network. A browser that cannot reach that origin cannot
sign in, so a public route with `signIn` true on such a hub serves only the devices of the person that reach the hub.
OD-HOST-134 asks what to do. The recommendation keeps SEC-008: on a hub that a person hosts, the gate gives no public
path, and its main use is a second lock on a private route, against the other nodes and containers of the network of
Anima (Section 16.7 of the stage-2 proposal says that "private" means each of them). That lock is gone for each
application whose mobile client or sync program needs a second private route with no gate (OD-HOST-135).

On such a hub the redirect of step 3 names the origin of the hub to each visitor of a public route, also a visitor on
the internet who cannot reach it. The name of the hub on its private network is then known. The form of a public route
with `signIn` on a hub that a person hosts says: "Visitors see the address of your hub. Only your devices can open
it." The proxy cannot know which browser reaches the hub, so it does not hide the address.

On a hosted hub, the account site signs a person in (HMD-061). It must send the browser back to
`/routes/sign-in?route=<id>` of the hub. HMD-060 lets a request name a page of the account to come back to; this needs
the same for a page of the hub. The account site must take the ID of the hub and the ID of the route, never an
address, and make the address itself from the public origin of that hub (HMD-069); an address in the request would be
an open redirect. That is a request to the private plan of the cloud service, not a change of it.

### 11.4 R-801, R-815 and H112

The gate is a check of the proxy before `Connect`. It changes nothing of the path to the port (R-801), of the record
that binds a route (R-815, OD-HOST-71), or of the consent of the machine. A route serves only when H112 says that it
serves; the gate is one more condition.

### 11.5 Who may set `signIn`

The same persons and steps as for `access` (Section 12.3 of the stage-2 proposal; H109; H114): a login or a browser
session, a second factor, the review of the request in a separate signed-in browser with a fresh TOTP code on a hub
that a person hosts. A command line or an MCP tool may prepare the request and read its receipt. To set `signIn` to
false on a public route is a widening, so it needs the same review as to make the route public, and the check of
R-802 again.

## 12. The changes of contracts and code

### 12.1 K1 ([schema.graphql](../../contracts/schema.graphql))

```graphql
type ApplicationRoute {
  # … the fields that exist …
  "The proxy passes a request only for a person who signed in to this hub (HOST-075). Only for WEB."
  signIn: Boolean!
}

input ApplicationRouteInput {
  # … the fields that exist …
  signIn: Boolean! = false
}

input HostingRouteProposalInput {
  # … the fields that exist …
  signIn: Boolean = false
}

"What the page of the sign-in shows before the person goes on."
type RouteSignInTarget {
  routeId: ID!
  name: String!
  applicationName: String!
}

"One route session. It holds no value of the cookie."
type RouteSession {
  id: ID!
  routeId: ID!
  name: String!
  createdAt: DateTime!
  endsAt: DateTime!
  lastUsedAt: DateTime!
  "The browser session of the hub that made it."
  browserSessionId: ID!
}

type RouteSignInTicket {
  "One use, 30 seconds. Only for the address /routes/sign-in/go of this hub."
  ticket: String!
}

extend type Query {
  "Null when the route does not serve, is not WEB, or has signIn false."
  routeSignInTarget(route: ID!): RouteSignInTarget
  routeSessions: [RouteSession!]!
}

extend type Mutation {
  "Only a browser session of a person (FORBIDDEN for each other token)."
  startRouteSignIn(route: ID!): RouteSignInTicket!
  endRouteSession(id: ID!): Boolean!
}
```

- `startRouteSignIn` has no `anima` command and no MCP tool: it gives a secret value and opens a session (CMD-030,
  Section 7 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md)). The coverage test of CMD-031 lists it as excluded, with
  that reason.
- `routeSessions`: `anima route sessions` and the MCP tool `anima_route_sessions` (read). `endRouteSession`:
  `anima route end-session <id>`; no MCP tool, as no MCP tool ends a session of a person.
- `signIn` is in `anima route list`, `anima route show`, `anima_route_list` and `anima_route_get`, and in the request
  of `anima route add --sign-in`.

### 12.2 K2

- `routes.route` gets `sign_in boolean NOT NULL DEFAULT false`, with a check that only the kind `web` has true.
- `routes.sign_in_grant`: `hash bytea PRIMARY KEY`, `route_id` (a foreign key, deleted with the route), `route_name`,
  `browser_token` (a foreign key to the browser token of the hub, deleted with it), `created_at`, `expires_at`,
  `spent_at`.
- `routes.route_session`: `hash bytea PRIMARY KEY`, `route_id`, `route_name`, `browser_token` (each a foreign key that
  deletes the row), `operator_id`, `created_at`, `last_used_at`, `ends_at`.
- A sweep deletes the grants one day after their end and the route sessions at their end.
- The database holds no value of a ticket, a grant or a cookie: only SHA-256.

### 12.3 conventions.md, the HTTP surface

| Route | Authentication | Owner |
| --- | --- | --- |
| `GET /routes/sign-in/go` | The ticket of `startRouteSignIn` (one use, 30 seconds), and the browser session that it names, which must still be current. Logged by its template only | `routes`, with `access` |

The page `/routes/sign-in` is a page of the web client (the row "Any other `GET`").

### 12.4 K3 and the interface of the proxy

The domain `routes` uses `access` for the browser session and its end (a new function of `access` in K3: the
current state of one browser token). The wire of `anima-route-proxy` gets:

- in each `Named` of the table: `sign_in` (a truth value);
- in the answer `Table`: `hub_origin` (the origin of the hub, the one source of the address of step 3) and
  `sessions` (a whole number that grows when route sessions end early); the proxy reads the table each 15 seconds
  while a route has `sign_in` true (Section 7);
- the request `Redeem { name, grant, session }` (`session` is the SHA-256 of S in lower-case hexadecimal), with the
  answer `{"ok":{"until":"<RFC 3339>"}}` or `{"refused":null}`;
- the request `Check { name, session }`, with the same answers;
- the request `End { name, session }`, with the answer `{"ok":null}`.

The socket keeps its rules: mode `0660`, one peer user, JSON lines, no other request.

### 12.5 The proxy

- The paths of Section 10.1, the pages and the redirect of steps 2 and 3, the return cookie, the pages of steps 8
  and 9.
- A reader of the head of an answer, only on a route with `signIn`: the removal of `Set-Cookie` of Section 6.2 and
  the header `X-Frame-Options` of Section 10.2.
- The cache of checks, the table of Section 10.2, the check of `Origin` on an upgrade, the checks of upgraded
  connections and long answers, the script of a service worker of Section 10.5.
- Short words: "Sign in to Anima to open this." "This link expired. Open the application again."

### 12.6 Hosting

The form of a route gets "Ask for the Anima sign-in", under the access, with the words of Sections 10.5 and 11.3
where they apply, and the request for a new name of Section 10.5. The list of routes marks such a route. The
page of the browser sessions lists the route sessions under the session that made them, each with "End".

## 13. The threat model

| Threat | What stops it, or what is left |
| --- | --- |
| An application reads the cookie of the hub | The browser never sends it to a different host (`__Host-`, no `Domain`). The names of routes are never below the hub or its cookie domains. The proxy removes it anyway |
| An application reads the route cookie | It is `HttpOnly`, and the proxy removes it from each request. A script of the application can make the browser send requests to its own host, which is the access it has already |
| A route cookie of route A is used on route B | The hub binds the session to the route name and compares it with the name of the request |
| A sibling host sets a gate cookie for a different host | A browser refuses a `__Host-` cookie with `Domain`. The proxy reads only the exact `__Host-` names (Section 6.2) |
| The application sets or fixes a gate cookie | The proxy removes such a `Set-Cookie`. A script cannot replace an `HttpOnly` cookie. A value that the hub did not make is refused. The proxy makes S and never takes it from a request |
| A grant is stolen or replayed | One use, 60 seconds, bound to one route name and one browser session, in the body of a post, never in an address. The hub keeps only its hash. A service worker of the application could read it: Section 10.5 gives a gated route a name with no worker and removes each worker. Residual: a name that a different program served before, until the next update check of its worker |
| A service worker answers navigations from its cache, so the gate never shows | The same three parts of Section 10.5 |
| A ticket is stolen | One use, 30 seconds, on the hub origin only; spent at the first load of `/go`. The hub logs the template only |
| Open redirect from the hub | The hub takes a route ID, never an address. The host comes from the record of the route. The proxy takes the hub origin from the table, never from the request |
| Open redirect from the route host | The return path is a path of the same host (Section 6.3) |
| Cross-site request forgery against the application | A `Strict` route cookie goes with no request of a different site. A sibling below the same registered domain is the same site, so the proxy uses Fetch Metadata (Section 10.2): a request of a sibling or a different site that is not a top-level navigation gets `403`, and a top-level navigation lands on `/`, not on a deep path, with or without the cookie. For an application that trusts local addresses this is a protection that it does not have today. Residual: on a browser with no Fetch Metadata (Safari before 16.4), a sibling can still navigate to a deep path with the cookie; such a browser also gets no protection from wrong values of Safari for some frames, apart from `X-Frame-Options` |
| A sibling frames the application and tricks the operator into clicks | A frame of a sibling or a different site gets `403` (Section 10.2). The proxy adds `X-Frame-Options: SAMEORIGIN` to each answer with no rule of its own for frames |
| A sibling opens a WebSocket to the application and reads its messages | The proxy accepts an upgrade only with an `Origin` equal to the route host (Section 10.2) |
| Cross-site request forgery against the gate | `/routes/sign-in/go` needs a ticket that only a same-origin request can get. `/.anima/sign-in` needs the `Origin` of the hub and a grant. `/.anima/sign-out` needs the same origin |
| A page on the internet asks for the password of Anima | The proxy never serves a sign-in form. The person signs in only on the hub origin |
| The page of the hub is framed | `frame-ancestors 'none'` on each page of the flow |
| The proxy is taken over | It sees each request and holds each key already (Section 12.3 of the stage-2 proposal). It cannot make a grant. It can pass requests with no check: the gate is only as strong as the proxy |
| The database is read | Hashes only |
| A guess of a value | 256 bits each |
| A denial of service | An application can fill the cookie store of its host and so remove the route cookie: the person signs in again. A sibling can set cookies with `Domain=example.com` until the head of each request is larger than 16 KiB, and each request of the route then fails; the person must remove those cookies in the browser. A script of the application can make a `__host-anima-route` beside the real cookie; the exact name of Section 6.2 keeps the person signed in. A flood of redeems is limited (Section 10.3) |

What this design does not protect: an application that is hostile in itself (the gate lets the operator in, and the
application then does what it wants with its own data); a browser of the operator that is taken over; the account of
a hosted hub, whose sign-in has no second factor at first (HMD-062).

## 14. Tests

1. Hub: `startRouteSignIn` refuses a login token, an API key, an agent request, a route that does not serve, a
   `REDIRECT` and a route with `signIn` false. A ticket works one time and not after 30 seconds. A grant is spent one
   time, not after 60 seconds, not for a different route name, not after `logout`.
2. Hub: the end of a browser session deletes its route sessions; a change of the route deletes the sessions of the
   route; `sessions` of the table grows.
3. Hub: the page of `/go` has the policy with `form-action` of exactly the route host, `no-store` and
   `strict-origin`, and the grant only in the form. A browser test shows that the post carries the `Origin` of the hub.
4. Proxy: a navigation with no cookie from `none` or `same-origin` gets `303` to the hub origin of the table, never to
   a host of the request; a request that is not a navigation gets `401`.
5. Proxy: the return cookie is set for `Sec-Fetch-Site: none` and `same-origin` only, and each bad path of Section
   6.3 becomes `/`.
6. Proxy: a redeem with a wrong `Origin`, a large body or a different type is `400`; on `ok`, the cookie has exactly
   the attributes of Section 6.1; S is never a value of the request.
7. Proxy: the route cookie and the return cookie never reach the application (a fake application records each
   header); a `Set-Cookie` of `__Host-anima-route` from the application never reaches the browser.
8. Proxy: each row of the table of Section 10.2: a `same-site` or `cross-site` request with a `Sec-Fetch-Dest` that is
   not `document` gets `403` (frames included); a top-level navigation of a sibling with the cookie gets the page of
   step 2 and lands on `/`; a `POST` with no `Sec-Fetch-Site` passes only with the `Origin` of the route host; an
   upgrade passes only with the `Origin` of the route host; an answer with no rule for frames gets
   `X-Frame-Options: SAMEORIGIN`, and an answer with one keeps it.
9. Proxy: a check result is not kept after 15 seconds or after the end time; an `End` removes its entry; the table is
   read each 15 seconds with a gated route; a new `sessions` number empties the cache and closes an upgraded connection
   and a long answer whose session ended; the hub does not answer, so the proxy answers `503`.
10. Proxy: a route with `signIn` false passes `/.anima/` to the application, as today.
11. A browser test (WebKit and Chromium) of the whole flow against a test hub, a fake application and a fake sibling,
    on three hosts of which two share a registered domain: the cookie of the hub is not in each request to the
    application host; the deep path of a bookmark survives; a link and a frame of the sibling get what Section 10.2
    says; the script of a service worker of Section 10.5 removes a worker that the application registered before the
    gate; and what each engine does with `Clear-Site-Data: "storage"`.
12. Proxy: a cookie `__host-anima-route` (other case) beside the real one does not refuse the person; the removal
    still takes it out of the request.
13. Hub: the list of names that served with no gate; `signIn` on such a name asks for a new name.
14. The command and the MCP tool: `anima route sessions` and `anima_route_sessions` show no value of a cookie.

A human check on a hosted hub and on a hub that a person hosts goes in
[need-human-testing.md](../need-human-testing.md) with task H330 (PLN-014).

## 15. Open decisions

Each is a row of the open decisions of [hosted-applications-plan.md](../plans/hosted-applications-plan.md). Section 4
of the review gives the view of the reviewer on each. It agrees with each recommendation, with conditions that this
version adds to the text.

### OD-HOST-134: where a visitor signs in on a hub that a person hosts

- **A.** Only on the origin of the hub, which SEC-008 keeps off the internet. On such a hub, a route with `signIn`
  serves only a browser that reaches the hub (the network of Anima or the local network), so the gate gives no public
  path there. The redirect names the address of the hub to each visitor, and the form of the route says so (Section
  11.3).
- **B.** A sign-in name of its own on the public listener of the proxy, which serves only the sign-in of routes.
  This changes SEC-008 and NET-003, and puts the guessing of the password and the TOTP code on the internet.
- **C.** No `signIn` on a hub that a person hosts.

Recommendation: A. It keeps SEC-008. The devices of the person are on the network of Anima, and the gate in front of
a private route still stops the other nodes of that network. A hosted hub, which has a public origin, gets the full
use. The reviewer agrees, and asks that the plan says that the gate gives no public path on a hub that a person hosts.

### OD-HOST-135: clients of the application that cannot do the sign-in

- **A.** No way past the gate. Such a client uses a private route of the same application, with no `signIn`.
- **B.** The recipe names paths that have their own sign-in (for example `/api/`); those pass with no route cookie,
  each with a test of the machine that the path asks for its sign-in, as R-802 asks.
- **C.** The person adds paths that pass, on each route.

Recommendation: A in this version, B later for each entry with its test. C lets a person open an application that
trusts local addresses to the internet by a mistake of one path. The cost of A, which the reviewer asks the plan to
say: on a hub that a person hosts, an application with a mobile client or a sync program then needs a second private
route with no gate, which reaches the same application, so the second lock on a private route (Section 11.3) is gone
for that application. The reviewer agrees with A for this version.

### OD-HOST-136: R-802 behind the gate

- **A.** A public route with `signIn` true to an entry marked as trusting local addresses may serve without the test
  of R-802, while it has no path past the gate (OD-HOST-135 A). Without the gate, R-802 stays as it is.
- **B.** R-802 stays: the test is needed also behind the gate.

Recommendation: A. Behind the gate, each request that reaches the application comes from the browser of the operator,
and from no page of a sibling or a different site (Sections 10.2 and 10.5), so the trust of local addresses no longer
opens it to the internet. This gives the family of Sonarr and Radarr a safe public path on a hosted hub. The reviewer
agrees only with the rules of Sections 10.2 and 10.5 in the design, which version 2 adds; without them its view is B,
because the statement "each request comes from the browser of the operator" is then false. With OD-HOST-134 A it helps
only a hosted hub. It changes item 4 of R-802, which R-803 confirmed, so it needs a ruling.

### OD-HOST-137: the life of a route session

- **A.** At most 12 hours, never after the end of its browser session of the hub, and 30 minutes with no request on a
  hosted hub, counted on the route session and on the browser session apart (Section 7).
- **B.** The life of the browser session of the hub: 7 days on a hub that a person hosts.

Recommendation: A. A route cookie is a pass to an application on the internet; a shorter life limits a stolen cookie.
The cost is a sign-in to the hub, or only a short trip through it, once each day. With a session of the hub, the trip
needs no typing. A route session never keeps the browser session alive (HMD-062). The reviewer agrees.

### OD-HOST-138: service workers of an application behind the gate

- **A.** The three parts of Section 10.5: a gated route gets a name that served with no gate never before; the proxy
  answers each script of a service worker with a script that removes the worker; a browser test proves both.
- **B.** The proxy passes the script of a service worker. A worker of the application can then read the grant of each
  later sign-in, and a fault of the application (a cross-site script) can send a route session to a different
  computer.

Recommendation: A. The gate exists for applications whose own security is weak. The cost: the offline part of an
application (for example the web application of Immich or Jellyfin) does not work behind the gate, and a route that
gets the gate later gets a new name. It works on a route without `signIn`. The reviewer agrees that a refusal of new
workers is needed, and showed that it is not enough for a worker that exists (F3); version 2 adds parts 1 and 3, and
part 2 removes such a worker at its next update check.

## 16. Tasks

This design splits task H330 of the plan into these steps, in the order of CMD-030:

| Step | Content | Needs |
| --- | --- | --- |
| H330 a | The ruling for the K1, K2, K3 and conventions changes of Section 12 (CON-001), after the read of version 1 by a separate reviewer ([h329-design-review.md](../research/hosting/h329-design-review.md)) and a read of the changes of version 2 | This version; OD-HOST-134 to OD-HOST-138 |
| H330 b | K2 and the hub: `sign_in` on a route, the tickets, the grants and the route sessions, `startRouteSignIn`, `GET /routes/sign-in/go`, the ends of Section 7, the wire requests `Redeem`, `Check`, `End` and the table members | H330 a, H112 |
| H330 c | The proxy: the paths of the gate, the redirect, the cookies by their exact names, the reader of the head of an answer, the cache, the table of Section 10.2, the `Origin` of an upgrade, `X-Frame-Options`, upgraded connections and long answers, and the script of a service worker of Section 10.5 | H330 b |
| H330 d | `anima route add --sign-in`, `anima route sessions`, `anima route end-session`, the MCP reads, and the setting in the route request of H109 and H114 | H330 b |
| H330 e | The web client: the page `/routes/sign-in`, the switch in the form of a route, the route sessions in the list of sessions; the mockup (PLN-019); the browser test of Section 14, item 11 | H330 c, H330 d |
| H330 f | The return to the hub after the sign-in at the account site, for a hosted hub: the account site takes the ID of the hub and of the route, never an address | The cloud plan (Section 11.3) |
| H330 g | The human check on both kinds of hub, with a sibling application below the same domain and a service worker that exists | H330 e |

## 17. Review and changes

The record of the review is [h329-design-review.md](../research/hosting/h329-design-review.md) (version 1 of this
design, at `59ed1ca89`). Its verdict: accept after the listed changes, with no blocker. Version 2 answers each finding.

| Finding | Severity | What changed |
| --- | --- | --- |
| F1 | Important | A sibling below the same registered domain is the same site. Step 2 of Section 4 now sends each top-level navigation of a sibling or a different site to `/`, with or without the cookie; Section 10.2 refuses each other request of such a page (frames included) with `403`, and adds `X-Frame-Options: SAMEORIGIN` to an answer with no rule for frames. The threat rows on cross-site request forgery and frames are corrected. Tests 8 and 11 |
| F2 | Important | The proxy accepts an upgrade only with an `Origin` equal to the route host (Section 10.2). Test 8 |
| F3 | Important | Section 10.5 has three parts: a gated route gets a name with no worker (the hub keeps the names that served with no gate); the proxy answers each script of a worker with a script that removes the worker, so a worker that exists ends at its next update check; the browser test proves both, and the human check includes a worker that exists. Not taken as a default: `Clear-Site-Data: "storage"` at each new route session, because it also deletes the sign-in and the offline data that the application keeps in the browser; test 11 tries it |
| F4 | Important | The sentence that made a route session a use of the browser session is removed. The 30 minutes are counted on each session apart; a change is a new open decision that names HMD-062 (Section 7, OD-HOST-137) |
| F5 | Minor | Taken: the proxy reads the table each 15 seconds while a route has `signIn`; long answers are checked as upgraded connections; `End` removes the entry from the cache (Sections 7, 10.3, 10.4, 12.4) |
| F6 | Minor | Taken: the proxy reads the two cookies by their exact names and keeps the removal with no case; the large head of a sibling is in the row on denial of service (Sections 6.2, 13). Test 12 |
| F7 | Minor | Taken: the form of a public route with `signIn` on a hub that a person hosts says that visitors see the address of the hub; OD-HOST-134 A says it. The proxy cannot know which browser reaches the hub, so it does not hide the address (Section 11.3) |
| F8 | Minor | Taken: the ticket is spent before any other step, and its store is in the database when the hub runs more than one process (Section 5) |
| F9 | Minor | Taken: the account site takes the ID of the hub and of the route, never an address (Section 11.3, step H330 f) |
| Section 4 | — | OD-HOST-134, 135 and 136 now give the conditions and the costs that the reviewer asks for; their recommendations stay, with which the reviewer agrees on those conditions |
