# Record: design review of the sign-in in front of a route (task H329)

| Item | Value |
| --- | --- |
| Document | The read of [hosting-route-sign-in.md](../../proposals/hosting-route-sign-in.md) (task H329, HOST-075, OD-HOST-49 B) by a reviewer separate from its writer, as step H330 a of that design and CON-001 ask. It adds no requirement (PLN-010). |
| Version | 1 |
| Date | 2026-12-20 |
| Status | Review done. Verdict: accept after the listed changes (Section 5). No blocker. The design file is not changed. The open decisions stay rows OD-HOST-134 to OD-HOST-138 of the plan; Section 4 gives the view of the reviewer on each. |
| Reviewed at | Branch `hosted/runtipi-designs` at `59ed1ca89` |
| Scope | The design text and the contract changes of its Section 12. The proxy code that it changes was read (`crates/route-proxy/src/main.rs`, `head.rs`). No code, no browser test, no contract change. Browser facts come from the standards, with the URL of each. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Result in short

- **The main flow is correct.** The hub keeps its cookie host-only on its own origin (AC-D45). Only a grant of one use
  for one host crosses to the route host, in the body of a post. The proxy makes the session value itself. The
  `SameSite=Strict` cookie can be set on the answer to the post of the hub, because the post is a top-level
  navigation (rfc6265bis, the storage model). The page that runs `location.replace('/.anima/continue')` is the known
  way to get a navigation that the route host starts, so that the browser sends the `Strict` cookie. The flow copies
  the handoff of the preview of Code (`code_previews.rs`), which exists.
- **Requests from a sibling host get more than the design says.** On a route below a domain of the person, a sibling
  application is the same site. The browser then sends the route cookie on its navigations and on its frames, with a
  deep path. Section 10.2 refuses only requests that are not navigations (F1, F2).
- **A service worker that exists before the gate defeats the gate.** OD-HOST-138 A stops only a new registration (F3).
- **The design changes an approved requirement with no ruling.** A route session keeps the hub session alive on a
  hosted hub, against the idle limit of HMD-062 (F4).
- **A self-hosted hub gets little from the gate.** With OD-HOST-134 A and OD-HOST-135 A, the gate works only for a
  browser that reaches the hub, and each application with a mobile client needs a second private route with no gate
  (Section 4).

## 2. What was read

- The design, all sections.
- [conventions.md](../../../contracts/conventions.md): the browser cookie, the HTTP surface, the static file headers.
- [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md), Section 12.3 (each application has
  its own origin; a name that Anima gives is below a domain on the Public Suffix List; the proxy log; `sameSiteAsHub`).
- [hosted-mode.md](../../proposals/hosted-mode.md), HMD-062 (30 minutes idle and 12 hours, approved by R-266).
- [rulings.md](../../rulings.md): R-802, R-803. [design-spec.md](../../spec/design-spec.md): SEC-008.
- `crates/route-proxy/src/main.rs` (`REFRESH = Duration::from_secs(60)`: the proxy reads the table each 60 seconds)
  and `head.rs` (`HUB_COOKIES`, a prefix compare on the lower-case name).

## 3. Findings

### F1 (important): a sibling application can navigate and frame the gated application with the cookie

- **Finding.** A name that Anima gives is its own site (the Public Suffix List, Section 12.3 of the stage-2 proposal).
  A route below a domain of the person is not: `photos.example.com` and `sonarr.example.com` are the same site, and a
  browser sends a `Strict` cookie on each request that a same-site page starts. Step 2 of Section 4 applies only with
  no route cookie. Section 10.2 passes each `GET` or `HEAD` navigation from a sibling. Thus a page of a sibling
  application (a different publisher, maybe hostile) can:
  - navigate to a deep path with the cookie (`/api/command?…` of an application that changes state on `GET`). The
    threat row "A link from a different site lands on `/`" is false for a sibling with the cookie;
  - load the gated application in a frame. A frame load is a navigation (`Sec-Fetch-Mode: navigate`,
    `Sec-Fetch-Dest: iframe`). Many entries send no `frame-ancestors` and no `X-Frame-Options`, so the sibling can
    trick the operator into clicks (clickjacking).
- **Evidence.** Design Sections 4 (step 2), 10.2 and 13 (rows on cross-site request forgery and framing).
  [Fetch Metadata](https://w3c.github.io/webappsec-fetch-metadata/);
  [rfc6265bis, "Same-site" and "SameSite" cookies](https://www.ietf.org/archive/id/draft-ietf-httpbis-rfc6265bis-15.html).
- **Change.** On a route with `signIn`, for each request whose `Sec-Fetch-Site` is not `same-origin` and not `none`:
  refuse `Sec-Fetch-Dest` other than `document`, and send each top-level navigation to the page of step 2, so that
  it lands on `/` with the cookie as with no cookie. Add `X-Frame-Options: SAMEORIGIN` to an answer of the application
  that has neither that header nor `frame-ancestors`. Add both to tests 8 and 11.
- **Serves.** Predictable (the threat table must say what holds).

### F2 (important): a sibling can open a WebSocket on a browser with no Fetch Metadata

- **Finding.** Section 10.2 refuses a request with no `Sec-Fetch-Site` only when its method is not `GET` or `HEAD`. A
  WebSocket handshake is a `GET`. On a browser that sends no Fetch Metadata (Safari before 16.4, and other old
  browsers), a sibling page can open a WebSocket to the gated application with the cookie, and read each message: a
  WebSocket has no same-origin read rule. Safari also gives wrong `Sec-Fetch-Site` values on some frames (WebKit bugs
  256472 and 260284).
- **Evidence.** Design Sections 10.2 and 10.4.
  [RFC 6455, Section 10.2](https://www.rfc-editor.org/rfc/rfc6455#section-10.2) (a browser always sends `Origin` on
  the handshake); [WebKit bug 256472](https://bugs.webkit.org/show_bug.cgi?id=256472);
  [WebKit bug 260284](https://bugs.webkit.org/show_bug.cgi?id=260284).
- **Change.** The proxy accepts an upgrade on a route with `signIn` only when `Origin` is equal to the route host.
  Add it to test 8.

### F3 (important): a service worker that exists before the gate stays in front of it

- **Finding.** OD-HOST-138 A refuses `Service-Worker: script`, which stops a new registration. A worker that the
  application registered while the route had no gate stays: when its update check fails, the browser keeps the
  worker that it has. That worker sits in front of each path of its scope, `/.anima/sign-in` included. It reads the
  grant in the post of step 7, and a different computer can then redeem it, because a program outside a browser can
  send any `Origin`. It can also answer navigations from its cache, so the gate never shows. The design says only that
  the form of the route warns.
- **Evidence.** Design Sections 4 (step 7), 10.5 and OD-HOST-138.
  [Service Workers, the Update algorithm and Handle Fetch](https://w3c.github.io/ServiceWorker/).
- **Change.** When a person turns `signIn` on for a route that served before, the hub asks for a new route name (a new
  origin has no worker). As a second barrier, the proxy sends `Clear-Site-Data: "storage"` on its first answer to a
  browser with no route cookie; a browser test (test 11) must prove what each engine does with it. The human check of
  H330 g includes a worker that exists.

### F4 (important): a route session extends the hub session against HMD-062

- **Finding.** Section 7 counts a route session as a use of its browser session on a hosted hub, at most one time in
  each minute. HMD-062 is approved (R-266) and ends a hosted browser session after 30 minutes with no use. The change
  also lets the code of the application, which is a different publisher, keep the browser session of the hub alive
  for 12 hours: a page of the application that sends a request each minute is enough.
- **Evidence.** Design Section 7. [hosted-mode.md](../../proposals/hosted-mode.md), HMD-062.
- **Change.** Remove the sentence. A route session ends with its browser session (Section 7 already says so). If the
  operator wants the change, it is a new open decision that names HMD-062.

### F5 (minor): an end of a session reaches an upgraded connection in 60 seconds, not 15

- **Finding.** Section 7 says that an end reaches each connection "within 15 seconds in the worst case". The proxy reads
  the table each 60 seconds (`REFRESH` in `main.rs`), and Section 10.4 checks an upgraded connection each 60 seconds
  and at a new `sessions` number. The 15 seconds hold only for requests, through the cache. A long answer that is not
  an upgrade (server-sent events, a large download) is not checked again. `End` from the proxy does not empty the
  cache of that proxy.
- **Change.** State 60 seconds, or read the table each 15 seconds on a hub with a route with `signIn`. Check long
  answers as upgraded connections. `End` removes the entry from the cache.

### F6 (minor): read the route cookie by its exact name

- **Finding.** `head.rs` removes cookies by a prefix compare of the lower-case name. Cookie names are case-sensitive,
  and a script of the application can make `__host-anima-route` beside `__Host-anima-route`. If the proxy also reads
  the route cookie case-insensitively, the rule "exactly one cookie of that name" refuses the person. A sibling can set
  cookies with `Domain=example.com` until the head is larger than 16 KiB, and then each request of the route fails.
- **Evidence.** [rfc6265bis](https://www.ietf.org/archive/id/draft-ietf-httpbis-rfc6265bis-15.html) (names; the
  prefixes are now matched case-insensitively); [Mozilla bug 1891349](https://bugzilla.mozilla.org/show_bug.cgi?id=1891349).
- **Change.** Read the route cookie and the return cookie by their exact names. Keep the removal case-insensitive. Add
  the large head of a sibling to the denial-of-service row.

### F7 (minor): the redirect gives the private hub origin to each visitor

- **Finding.** On a hub that a person hosts, step 3 sends each visitor on the internet to the origin of the hub, which
  SEC-008 keeps off the internet. The name of the hub on the private network is then known to anyone who opens the
  route.
- **Change.** On such a hub, when the browser cannot reach the hub, the proxy shows a short page with no hub origin;
  or the form of the route says that the name of the hub is shown. OD-HOST-134 must say which.

### F8 (minor): the ticket in an address, and a ticket store in memory

- **Finding.** The hub logs the template only, but a reverse proxy in front of a hub that a person hosts can log the
  whole address of `/routes/sign-in/go?ticket=…`, and the browser keeps it in its history. The ticket is of one use
  and 30 seconds, so the risk is small. A ticket store in memory fails when the hub runs more than one process.
- **Change.** Spend the ticket before any other step (the design does), and say that the store is in the database
  when the hub runs more than one process.

### F9 (minor): the return through the account site

- **Finding.** On a hosted hub the account site must send the browser back to `/routes/sign-in?route=<id>` (Section
  11.3, step H330 f). That return is an open redirect if the account site takes an address. It must take the hub ID and
  the route ID, and make the address itself.

## 4. The open decisions of the design

| Decision | Recommendation of the design | View of the reviewer |
| --- | --- | --- |
| OD-HOST-134 | A: the sign-in only on the hub origin | Agree: it keeps SEC-008. Add F7. Say in the plan that on a hub that a person hosts a public route with `signIn` serves only a browser that reaches the hub, so the gate gives no public path there. |
| OD-HOST-135 | A: no way past the gate; such a client uses a private route of the same application with no `signIn` | Agree for this version. The plan must say the cost: on a hub that a person hosts, the "second lock on a private route" (Section 11.3) is then gone for each application with a mobile client or a sync program, because a second private route with no gate reaches the same application. |
| OD-HOST-136 | A: a marked entry may serve on a public route behind the gate, without the R-802 test | Agree only after F1, F2 and F3 are in the design, because the claim "each request comes from the browser of the operator" is false without them. With OD-HOST-134 A it helps only a hosted hub. It changes item 4 of R-802, which R-803 confirmed, so it needs a ruling. |
| OD-HOST-137 | A: 12 hours, the end of the hub session, 30 minutes idle on a hosted hub | Agree. With F4, the 30 minutes are counted on the route session and on the hub session apart. |
| OD-HOST-138 | A: refuse `Service-Worker: script` | Agree, and it is not enough for a worker that exists (F3). |

## 5. Verdict

Accept after the listed changes. F1 to F4 change the text of Sections 7, 10.2, 10.4 and 13 and must be in the design
before the ruling of step H330 a. F5 to F9 can change in steps H330 b to H330 f.

No finding goes to [security-findings.md](../../security-findings.md) before a ruling gives it a number. The reviewer
approved nothing and changed no contract.
