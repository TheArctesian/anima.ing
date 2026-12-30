# H172: review of the authenticated channel of an application on the link

| Item | Value |
| --- | --- |
| Task | H172 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md), handoff "Routes and wildcard automation" (bullets "H172" and "Test Link and handler together") |
| Version | 1.0 |
| Date | 2026-12-18 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Record. A review by a coding agent, not by a person. It adds no requirement, approves nothing and writes no ruling. The design of Section 4 is a proposal for review only. R-801 decides a different path, so this record recommends that no build of the design starts before OD-HOST-87 has an answer (Section 8). |
| Code read | `origin/dev` at `ba08c95e1`, on pop-os |
| Sources | R-801, R-802, R-828, R-835, R-865, R-906, R-907; Section 11 of [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md) (the H35 design); HMD-048 of [hosted-mode.md](../../proposals/hosted-mode.md); [K10](../../../contracts/work-route.md) Sections 6.4.1, 6.4.2 and 6.4.14; [K1](../../../contracts/schema.graphql) `ApplicationRouteWait`; [K3](../../../contracts/hub-domains.md) `routes`; the [web-route request contract](../../../contracts/hosting-route-requests.md) (H109); SF-453 to SF-459, SF-463; HT-382 |

The session that made this record changed no product code, no contract and no ruling. It used no
live hub, no `anima` command or MCP tool on a live hub, no real key, no real network and no secret.
The tests of Section 10 use only synthetic values on loopback, on Unix sockets in a temporary
folder and in a throwaway PostgreSQL.

## 1. Verdict

1. **Today no application route can serve, and two independent fences keep it so.** The device link
   refuses every application port. On Linux, macOS and Windows, the fixed rule of
   `link/ports/ports.go` permits only 22, 5900 and 3389. On Android, `link/androidnode/phone.go:25-39`
   (turned on by `link/cmd/phonelink/phone.go:110`) replaces the permit with its own fixed set 47101
   to 47103 and sets `Local.Service`: health in the process, a Unix socket of the workload and the
   control socket, with no loopback TCP. The hub never sets `application_recorded` outside its
   tests, so each route waits for `APPLICATION_RECORD`. The tests of Section 10 show the fixed rule
   and the hub fence on the existing request path; no test of this task runs the Android node.
2. **The separate mode of the handoff can satisfy R-835, but only with an amendment of R-801.**
   R-801 decides that the link dials `127.0.0.1:<port>` after a check of the listener, and that the
   path needs no change of K10. The mode of Section 4 does not dial a TCP port of the host, and it
   needs new text in K10, in the link request text (HMD-048, task HM-T12) and in K1. The handoff
   does not say which component binds the socket, holds the key and answers the proof; Section 4.3
   names one and gives the other as an open part of the question. A check of the exact connection
   after the connect (Section 4.8) is the one variant that keeps the TCP path of R-801, but it
   needs rights for the link or a new request on the socket of the applications program, which
   R-801 point 3 removed. Section 8 gives the
   question for the operator (OD-HOST-87).
3. **A port check or a copied TLS key cannot prove the listener.** The R-801 check (B) reads the
   owner of a listener and then dials. A different program can take the port between the check and
   the dial (R-801 "does not decide" names this race). A key that the container can read can be
   copied. Only a proof of the launch on the same stream, before the first byte of the
   application, binds the stream to the deployment (R-835).
4. **Five gaps of the existing code block a build of the mode** (Section 6): no listener-identity
   wait in K1; no context for `Local.Service`; live streams that outlive the loss of the hub; a door
   that ends a stream only after 300 seconds idle; and no code for the R-802 mark.
5. **The record recommends that the incompatible workloads stay pending.** A root service, a service that holds the socket of
   the engine, an image with no digest, an engine of a user (a rootless Docker, or Docker Desktop in
   a virtual machine), a service on the network of the host (`network_mode: host`), a service that
   shares its network namespace with another container (`network_mode: service:` or `container:`)
   and an adopted project with no application identifier stay pending, with a structured reason
   (Section 5).

## 2. What exists on `dev`

**The request path of the link (Go, `link/dial`).** The hub dial socket takes the line
`dial <link address> <port>`. The hub link writes `open <port> <id>` on the reverse stream. The device
reads it (`dial.ParseRequest`), takes the permit of the port (`ports.Selection.Permit`), dials
`127.0.0.1:<port>` (or calls `Local.Service`, with no fallback to loopback), and answers
`<id> ok`, `<id> refused` or `<id> closed` on a new stream to port 447. `Local.Give` checks the
permit before the dial, after the dial and after the stream to the hub opens. `Desk.Deliver` takes
an answer only from the asked device; an answer that comes after the hub stopped waiting is closed.
Turning a port off cancels its permit and closes each live stream of that port; turning it on again
does not bring back the old permit.

**The other request kinds.** `os-update`, `exit`, `provider` and `preview` do not name a port. The
workspace preview (`link/workspacepreview`, `link/ownerpipe`) is a precedent: a root-owned socket,
a check of `SO_PEERCRED`, and a handshake line before the first byte.

**The hub (Rust).** For a link address, `fleet/targets/reached.rs` writes `dial <device> <port>`
(SF-459: the request names a port). The route door (`work/routes/door.rs`) answers only the user of
the route proxy (mode 0660 and a peer check). It takes a request by application identifier and
name only, rechecks `Route::waits` at each connection, keeps a limit of streams for each device and
ends a stream after 300 seconds idle. `Route::waits` checks, in order, `PROOF`, `MACHINE_CONSENT`
(public only, R-828), `APPLICATION_RECORD` and `CERTIFICATE`. There is no wait for the identity of
the listener. Withdrawal of a route reaches the proxy only when the proxy reads the table again
(`crates/route-proxy/src/withdrawal.rs`).

**The H109 pending path.** The [web-route request contract](../../../contracts/hosting-route-requests.md)
(R-865) prepares one private pending route for an explicit application, device and published host TCP
port. This review keeps its port rules. A pending route ID is not a grant to serve.

## 3. The order hub API, command, MCP tool, client (CMD-030)

| Layer | Today | What the mode adds (proposal) |
| --- | --- | --- |
| Hub API (K1) | `applicationRoutes`, `applicationRoute` (Authenticated); `addApplicationRoute`, `checkApplicationRoute`, `removeApplicationRoute` (login or browser token, second factor; `API_KEY_REFUSED_ROOTS`) | One new value of `ApplicationRouteWait` for the identity of the listener. No new mutation: the serving record is H112 |
| Command | `anima route list`, `show`, `add`, `request-status`, `check`, `check-status`, `remove` | No new command for H172. H112 owns `route reconcile`, `route consent` and `route status` |
| MCP | `anima_route_list`, `anima_route_get`, `anima_route_add`, `anima_route_request_status`, `anima_route_check`, `anima_route_check_status`, `anima_route_remove`, `anima_route_remove_status` | No new tool. A tool never makes the trust decision of the listener (Section 7 of [cli-mcp-plan.md](../../plans/cli-mcp-plan.md)) |
| Client | The Routes screens show `waitsFor` | The new wait is shown with its sentence. No layout change, so no mockup change |
| Device | `anima-link ports` (open ports, fixed rule); `anima-hosting-settings --public` and `--not-public` (K10 Section 6.4.2) | The owner record of each launch (Section 4.2), written only by the applications program as the administrator permits |

## 4. The proposed mode (for review only)

### 4.1 The request names only the application

The hub asks for the application, not for a port. Proposed hub dial socket line:
`application <link address> <application>`. Proposed reverse line: `application <application> <id>`.
`<application>` is the identifier that the hub gave at the install (K10 Section 6.4.6). The device
finds the launch from its owner record. It never takes a port, a path or an address from the hub.
An older link answers `bad_request` to the new line (test in Section 10). The hub then keeps the
route pending; it never falls back to a request by port.

### 4.2 The owner record

The applications program, as the machine owner, verifies and records for each launch: the
installation, the deployment, the container, the launch, the published port, the hub fingerprint
(`link:sha256:`, from the local link owner, K10 Section 6.4.2) and a fresh key of that launch. The
link reads the record from a root-owned file with no write right for a group or for others. A launch
that the owner did not verify has no record, so it has no stream. The published port stays in the
record so that H109 and R-828 keep their port rules; the link never dials it.

### 4.3 Who binds the socket, holds the key and answers

A process in the container cannot bind a socket in a folder that it gets read-only with mode 0111.
If a process of the host binds the socket and gives it to the container, `SO_PEERCRED` names the
process that called `listen`, not the container. An unchanged image of the catalogue has no process
that can answer a proof. So the design must name the component. This record proposes a forwarder
(variant (i)) and gives the form of the handoff as variant (ii). Part b of OD-HOST-87 asks which.

**Variant (i), proposed: a forwarder of the applications program.**

- The applications program starts one forwarder for each launch that it verified. The forwarder runs
  as a pinned user of the applications program: not root, not the user of the container.
- The forwarder joins only the network namespace of the exact container. The applications program
  reads the process number of the container from the engine and opens a process handle (pidfd)
  for it. The number can be used again before `pidfd_open`, so after it opens the handle, the
  program checks again that the process belongs to the container (its control group, or a second
  inspect of the container). Only after that check can a reused process number not move the
  forwarder to a different container. Joining a namespace needs root, so the applications program
  joins it for the forwarder and then changes to the pinned user before the forwarder reads a
  byte. On an engine of a user, the applications program runs as that user and never as the
  administrator (K10 Section 6.4.1, R-246), so this step cannot run there (M21).
- The forwarder binds the transient socket in one reserved folder of the host that the applications
  program owns and that no mount, volume or bind uses. The folder never enters the container. After
  the bind, the folder permits traversal only, and the socket permits connection only to the group
  of the link (0660).
- The forwarder holds the key of the launch in memory; the applications program gives it on a pipe.
  The key is not in the image, the files or the environment of the container.
- After the proof, the forwarder connects to the port of the application in the container (the
  target of the publish rule, not the published port of the host) on the loopback address of the
  network namespace of the container. When the container has a network namespace of its own on a
  system engine, only a process in that namespace can listen there, and a program of the host can
  join it only as root, so a program of the host cannot take the port. This is not true in three
  cases, which stay pending:
  - `network_mode: host`: the namespace is that of the host, so each program of the host can take
    the port (SF-454 again; M26).
  - `network_mode: service:` or `container:`: a different container shares the namespace and can
    listen on its loopback address (M27).
  - An engine of a user (a rootless Docker): the step as root cannot run, and each program of that
    user can enter the namespace (M21).
- The link checks the mode of the folder and `SO_PEERCRED` before it reads a byte. `SO_PEERCRED`
  gives only the pinned user of the forwarders, which each forwarder has. The proof of the launch
  binds the forwarder that holds the key of that launch. It does not bind the process that listens
  in the namespace. The listener rests only on the choice of the namespace when the forwarder
  starts. Example: the process of the application ends, a different process in the same container
  takes the port, and the proof still passes. So variant (i) binds the stream to the container,
  which R-835 names, and not to one process in it.
- The socket exists only while the launch runs. A stop, a removal or a new launch removes it.
- Only a pinned, non-root service that holds no socket of the engine gets a forwarder.

**Variant (ii): the form of the handoff.** The link or the applications program binds the socket
in the reserved folder. The container gets the folder as a read-only mount, with traversal and
socket access only. A process in the container connects out. `SO_PEERCRED` then gives the process
number of that process on the host, and its control group names the container, so the kernel
proves the container. But the image needs a process that speaks the protocol, and the key of the
launch must be in the container. An unchanged image of the catalogue cannot use it.

### 4.4 The proof of the launch on the same stream

1. The link connects to the socket and writes `challenge <nonce>`, with 32 fresh random bytes.
2. The forwarder answers `proof <launch> <mac>`. `<mac>` is HMAC-SHA256 with the key of the launch
   over the nonce, the installation, the deployment, the container, the launch, the port and the
   hub fingerprint. The link computes the expected value with the fingerprint of its own hub, not
   with the fingerprint of the record.
3. The link reads the line one byte at a time, so that no byte of the application is read first.
   A wrong proof, a late proof (limit shorter than `AnswerLimit`) or an end of the stream refuses.
4. Only after the proof does the link answer `<id> ok` and copy the bytes that follow.

The nonce is new for each stream, so a recorded proof cannot be replayed. The record changes for
each launch, so a restored record of an earlier launch cannot admit the new one. A copy of the TLS
key of the application proves nothing, because the key of the launch is only in the record of the
owner and in the memory of the forwarder.

### 4.5 Withdrawal and lost contact

- Withdraw before Stop, Apply, Back, a restore, and each change of the settings of Section 6.4.2:
  the permit of the launch is cancelled first, each live stream closes on both sides within five
  seconds, and the step starts only after that.
- A new launch needs a fresh admission (a new record and a new proof). Nothing carries over.
- A queued answer after a withdrawal is discarded, and its stream to the protected end closes.
- Each stream ends within five seconds when the link loses contact with the hub, and when the
  supervisor of the launch ends.

### 4.6 Consent and private access

Private access still needs the proof of Section 4.4. Public access also needs the revocable
consent of the machine for the application and the port (R-828, `publicPorts`). `--not-public`
withdraws as Section 4.5 says.

### 4.7 Kept protections

- R-802: keep the local-trust mark. A machine test shows that a request from the gateway address
  gets the sign-in. The hub refuses a public route to a marked entry with no such test.
- Under variant (i), each request of the hub reaches the application from `127.0.0.1` in its own
  namespace, not from the gateway address. An application that trusts local addresses trusts the
  loopback address most. So variant (i) also needs the R-802 sign-in test from the loopback
  address. This is a cost of variant (i) (OD-HOST-87 part b).
- The link gives the application no caller address. The design assumes that the application does
  not trust the address that the link connects from; R-802 tests that assumption.
- The reserved folder is not in the reach of the container terminal (K10 Section 6.4.14) or of the
  log follow (`container_follow`). The link logs no nonce, no proof, no key and no stream ID.
- HT-382 and SF-463 stay open for H22. This review changes nothing of the certificates.

### 4.8 The other variant: check the exact connection after the connect (option D)

The link keeps the TCP path of R-801, but it checks the exact connection after the connect and
before the first byte, not the port before the dial:

- It finds the connection by its four values (addresses and ports) with the socket diagnostics of
  the kernel.
- With the proxy program of the engine, the server end of the connection belongs to that proxy, and
  the arguments of the proxy name the address and port of the container. Without the proxy, the NAT
  entry of the connection names them.
- After the connect, the link asks the engine for the address of the exact container and compares.

Because the link checks the connection that it holds, a program that takes the port before the
dial is found. But:

- It trusts the proxy and the NAT entries of the engine, which run as root.
- A container address can be used again after a restart, so the engine must be asked after the
  connect.
- The check needs rights that the link does not have. To find which process holds the server end
  of the connection, the link reads `/proc/<pid>/fd` of the proxy of the engine, a process of root.
  To read the NAT entry (conntrack), it needs `CAP_NET_ADMIN`. Without these rights, the link must
  ask the applications program, which is a new request on the socket of that program. R-801 point
  3 removed that request ("this path needs no change of contract K10"), so D also needs a change of
  K10 or rights for the link.
- A container on the network of the host has no proxy and no NAT entry; an engine in a virtual
  machine (Docker Desktop) shows neither; and a rootless engine forwards the port with the port
  driver of rootlesskit (R-246), whose records the link cannot read. Those stay pending.
- R-801 says that the link dials "only after a check". This order is the other way, so it needs at
  least an answer of the operator. R-835 also needs a security review that accepts the records of
  the engine as an identity guarantee.

No test of this task models option D.

## 5. Compatibility and refusal matrix

"Today" is `dev` at `ba08c95e1`. "Proposed" is the mode of Section 4. A reason in `code` is the word
on the wire or the K1 value. "No retry" means that nothing tries again by itself: a person or a new
visitor connection asks again.

| # | Case | Today | Proposed | Structured reason | Retry rule | Supporting test |
| --- | --- | --- | --- | --- | --- | --- |
| M1 | The hub asks by port for the port of an application | The hub asks `dial <link address> <port>`. The device refuses: the fixed rule, which `anima-link ports` cannot change (`ErrNotAllowed`); on Android, the fixed set 47101 to 47103 | Unchanged; H109 port rules unchanged | `refused` from the link; door `unavailable` | No retry; the route stays pending | `TestH172TheDeviceRefusesThePortOfAnApplicationThatNoOwnerCanOpen`; `h172_a_link_route_serves_no_byte_that_the_device_or_the_record_refuses` (asserts the line `dial fd41:4e49:4d41::7 3000`) |
| M2 | A request names only the application, to an older link | `bad_request`; the device parse refuses the line | The hub keeps the route pending; no fallback to a port | `bad_request`; proposed K1 `LISTENER_IDENTITY` | Again after the link is updated | `TestTheDialSocketRefusesALineThatIsNotARequest` (`link/dial/socket_test.go`) and `TestOnlyAWholeOpenLineIsARequest` (`link/dial/dial_test.go`): no code knows the word `application`, so the line is refused as any other line that is not a request |
| M3 | A route with no trusted application record | The door refuses; the link is not asked | Unchanged | door `refused`; K1 `APPLICATION_RECORD` | No retry until H112 writes the record | `h172_a_link_route_serves_no_byte_that_the_device_or_the_record_refuses` (asserts that the link gets no second line) |
| M4 | A launch that proves itself | Not possible | The hub gets only the bytes after the proof, on the same stream | `ok` | Not needed | `TestH172TheHubGetsOnlyTheBytesThatFollowTheProofOfTheRecordedLaunch` |
| M5 | A wrong key | Not possible | Refused before any application byte | `closed` today; proposed device word `unproven` | No retry; the owner verifies a new launch | `TestH172EachFalseProofIsRefusedBeforeAnyApplicationByte` (a wrong key) |
| M6 | A replayed proof | Not possible | Refused: the nonce is new for each stream | as M5 | as M5 | same test (a replayed proof) |
| M7 | A restored record of an earlier launch | Not possible | Refused: the record names a different launch | as M5 | Fresh admission after the restore | same test (a restored record) |
| M8 | A launch that the owner recorded for a different hub | Not possible | Refused: the link expects the proof for the fingerprint of its own hub | as M5; K10 `applications_off` for the pair | After the administrator pairs again | same test (a launch that the owner recorded for a different hub) |
| M9 | A reserved folder that others can list or write | Not possible | Refused before the connection | as M5 | After the owner repairs the folder | same test (a reserved folder that others can list, mode 0115) |
| M10 | A stopped launch | Not possible | Refused; no TCP fallback | `closed` | After a new launch and admission | same test (a stopped launch) |
| M11 | A different program takes the TCP port (port reuse) | Not reached: M1 | Never reached: the mode dials no TCP port of the host | none | Not needed | each test of `application_matrix_linux_test.go` counts zero connections to the port |
| M12 | An uncertain start: the end takes the stream and never proves | Not possible | Refused at the proof limit, before the hub stops waiting | `closed`; proposed `unproven` | No retry by itself | `TestH172AnUncertainStartupIsRefusedBeforeTheHubStopsWaiting` |
| M13 | Stop, Apply, Back, restore or a settings change | A port turned off closes its streams (`port_revocation_test.go`) | Withdraw first; both sides close within 5 s; refused while withdrawn; the earlier record does not admit the new launch | `refused` while withdrawn | Fresh admission after the step | `TestH172AWithdrawalBeforeEachChangeEndsTheStreamAndNeedsAFreshAdmission`: one withdrawal path (a cancelled permit), run for five triggers by name. The model runs none of the five steps, and the cases restore and settings change are the same |
| M14 | The grant is withdrawn while the link reaches the hub | Refused (`Give` checks again, `link/dial/local.go:45-48`) | Unchanged; the proven stream closes | `refused` | No retry | `TestAPermitWithdrawnWhileTheDeviceReachesTheHubRefusesTheOpenedStream` (kept, each system); `TestH172AGrantWithdrawnWhileTheLinkReachesTheHubRefusesTheProvenStream` (model) |
| M15 | An answer after the hub stopped waiting | Discarded by the desk | Unchanged; the protected end closes within 5 s | `timeout` at the hub | The visitor connects again | `TestH172AProvenStreamThatComesAfterTheHubGaveUpIsDiscarded` |
| M16 | The supervisor of the launch ends | Not possible | The live stream ends within 5 s; the next request is refused | `closed` | After a new launch and admission | `TestH172TheLossOfTheSupervisorEndsTheStreamWithNoFallback` |
| M17 | The link loses contact with the hub with no error | Live streams continue (finding F3) | Each stream ends within 5 s | none on the wire | The hub asks again after contact | None: a gap (Section 6) |
| M18 | The hub starts again | Door streams end with the process; the device presents again | Fresh admission for each stream | `not_connected` until the device presents | The proxy asks again | None for the hub restart; M13 covers a new launch |
| M19 | A root service, or one that holds the socket of the engine | Pending: no trusted record (SF-331); `publicPorts` refuses the socket | The owner refuses to record it | K1 `APPLICATION_RECORD` | After the owner changes the service | None in this task |
| M20 | An image with no digest (not pinned) | Pending: no record | The owner refuses to record it | K1 `APPLICATION_RECORD` | After an apply with a digest | None in this task |
| M21 | An engine of a user: a rootless Docker, or Docker Desktop in a virtual machine | Pending | Pending: the applications program runs as that user, never as the administrator (R-246), so it cannot join the namespace as root, and each program of that user can enter the namespace; in a virtual machine the host also cannot check the peer | K1 `LISTENER_IDENTITY` (proposed) | No retry on that engine | None in this task |
| M22 | An adopted project with no application identifier | Pending (K10 Section 6.4.2) | Unchanged | K1 `APPLICATION_RECORD` | After the hub records it | None in this task |
| M23 | A public route with no consent of the machine, or with consent removed | Pending, `MACHINE_CONSENT` | Unchanged; a removal also withdraws live streams (M13) | K1 `MACHINE_CONSENT` | After `--public` again | M13 models the settings change |
| M24 | A marked entry (R-802) with no gateway sign-in test | Not built | The hub refuses the public route | proposed K1 value or a refusal of the consent screen | After the test passes | None: a gap (F5) |
| M25 | UDP to a link address | Refused when the route is added (OD-HOST-48); the door also refuses | Unchanged | `UdpThroughLink`; door `refused` | No retry | existing `udp_never_goes_through_the_link` (H40) |
| M26 | A service on the network of the host (`network_mode: host`) | Pending: no trusted record | Pending: the namespace is that of the host, so each program of the host can take the port (SF-454) | K1 `LISTENER_IDENTITY` (proposed) | After the service gets a network namespace of its own | None in this task |
| M27 | A service that shares its network namespace with a different container (`network_mode: service:` or `container:`) | Pending: no trusted record | Pending: the other container can listen on the same loopback address | K1 `LISTENER_IDENTITY` (proposed) | After the service gets a network namespace of its own | None in this task |

## 6. Findings

| # | Finding | Where | Effect | Proposed correction |
| --- | --- | --- | --- | --- |
| F1 | `Route::waits` and K1 `ApplicationRouteWait` have no wait for the identity of the listener | `crates/hub/src/work/routes/model.rs:105-127`; `contracts/schema.graphql:5882-5891` | When H112 sets `application_recorded`, the hub can say that a route serves while the link refuses it, or serve by port | Add `LISTENER_IDENTITY` after `APPLICATION_RECORD` (Section 7) |
| F2 | `Local.Service` takes no context | `link/dial/local.go:22`, `110-112` | `localLimit` and the cancellation of the permit do not reach a proof that hangs | A dial function with a context and a proof limit shorter than `AnswerLimit`. The change of the signature keeps the path of the Android node and its 1-second `DialTimeout` (F7) |
| F3 | Live streams are not bound to the reverse stream | `link/devicelink/presence.go:57`, `81-96` (`readRequests` passes the context of the link) | A silent loss of the hub leaves live streams open | Give each stream the lifetime of its reverse stream; close within 5 s |
| F4 | The door ends a stream only after 300 seconds idle; withdrawal waits for the proxy to read the table (each 60 seconds) | `crates/hub/src/work/routes/door.rs:63`, `321-323`; `crates/route-proxy/src/main.rs:17`; `crates/route-proxy/src/withdrawal.rs:1-3` | A withdrawn route can carry bytes for longer than 5 s | End the live streams of a route at its withdrawal |
| F5 | No code holds the R-802 mark | No code: the catalogue and the routes have none | A public route to an application that trusts local addresses is not refused | The record recommends that R-802 is built with H36 and H21 before public serving |
| F6 | HMD-048 says that the computer connects only on its loopback address | [hosted-mode.md](../../proposals/hosted-mode.md), line 176 | The mode contradicts it | Change HMD-048 together with R-801 |
| F7 | Only the Android node sets `Local.Service` in production: for its fixed ports 47101 to 47103, health in the process, the Unix socket of the workload and the control socket, each with a 1-second `DialTimeout`. The device link of Linux, macOS and Windows sets none, and no production `Service` checks a proof | `link/androidnode/phone.go:25-39`, `link/androidnode/workload.go:35-36`, turned on by `link/cmd/phonelink/phone.go:110` | A change of `Local.Service` (F2) also changes the Android node | T2 keeps the Android path and its 1-second limit, and adds the proof only for the mode |

## 7. Proposed contract diff (CON-001: not applied)

**Link request text (HMD-048, HM-T12 link contract).** Add one request kind:
- Hub dial socket: `application <link address> <application>`; answers as today: `ok` and the bytes,
  or one word.
- Reverse stream: `application <application> <id>`; the device answers `<id> ok`, `<id> refused`
  (no record, or withdrawn) or `<id> unproven` (the proof failed or came late).
- The device never dials a TCP port for this kind and never reads a path or a port from the hub.

**K10 Section 6.4.2 (settings at the machine).** Add a setting "Application channel" (Off after the
install), per application, that the administrator sets with the settings writer. Add: the owner
record of Section 4.2; the forwarder, the reserved folder and the socket of Section 4.3 (or the
form that OD-HOST-87 part b chooses); the rule that the
applications program withdraws before Stop, Apply, Back, a restore and each settings change and
waits until each stream is closed (limit 5 seconds); the incompatible workloads of M19 to M22, M26 and M27.

**K10 Section 6.4.14 and `container_follow`.** One sentence each: the reserved folder is not in their
reach, and no proof, nonce or key is in a log line.

**K1 `schema.graphql`.**

```graphql
enum ApplicationRouteWait {
  PROOF
  MACHINE_CONSENT
  APPLICATION_RECORD
  "The link has no proof that the stream reaches the recorded launch (R-835)."
  LISTENER_IDENTITY
  CERTIFICATE
}
```

**K2 `database.md`.** Only if the hub must store the state of the proof: one column of
`routes.route`, in a migration with the next free number at implementation. The first build can
read the state from the link and store nothing.

**K3 `hub-domains.md`.** The `routes` row adds the wait in `Route::waits` and the end of the live
streams of a route at its withdrawal (F4). No new domain dependency.

## 8. Questions for the operator

The questions are the rows OD-HOST-87 and OD-HOST-88 of the open decisions of the
[plan](../../plans/hosted-applications-plan.md#open-decisions), so that the
[operator queue](../../operator-queue.md) lists them.

- **OD-HOST-87.** a: which path?
  - A: amend R-801 for a separate mode: for a pinned, non-root service that holds no socket of the
    engine, the hub asks for the application only, and the link reaches it only on a transient
    socket in a reserved folder, after a proof of the launch on the same stream (Sections 4 and 7).
    Each other workload stays pending.
  - B: keep R-801. No route serves until a port check gets an identity guarantee.
  - C: amend R-801 for the mode of A and also keep the port check for private routes. This also
    needs an amendment of R-835, because R-835 keeps private serving behind trusted listener proof,
    and a port check cannot give that (verdict 3).
  - D: keep the TCP path of R-801 and check the exact connection after the connect and before the
    first byte (Section 4.8). No new socket, but R-801 says "only after a check", and R-835 needs a
    security review that accepts the records of the engine as an identity guarantee.

  b (only for A or C): which component binds the socket, holds the key of the launch and answers
  the proof? (i) a forwarder of the applications program in the network namespace of the exact
  container; (ii) a process in the container that connects out through a read-only mount of the
  folder, the form of the handoff (Section 4.3).

  The recommendation is A and (i): it works with an unchanged image of the catalogue and keeps the
  key out of the container. Its costs: the R-802 sign-in test must also run from the loopback
  address (Section 4.7); it binds the container, not one process in it; and services on the
  network of the host, services that share a network namespace and engines of a user stay pending
  (M21, M26, M27). D is the other candidate. Services on the network of the host stay pending under
  A and under D. D also leaves rootless engines and engines in a virtual machine pending, trusts the
  records of the engine, and needs root rights or `CAP_NET_ADMIN` for the link, or a new request on
  the socket of the applications program, which R-801 point 3 removed. H112 names this row in its
  column "Needs", so that H112 waits for the answer.
- **OD-HOST-88.** Two contract details (a detail that this review chose goes to the operator
  first). a: a new K1 value `LISTENER_IDENTITY` of `ApplicationRouteWait` (A), or the hub reports
  the wait as `APPLICATION_RECORD` with no change of K1 (B). b: a new device word `unproven` for a
  failed or late proof (A), or the word `closed` (B). The recommendation is A for both. Part a
  applies to each answer of OD-HOST-87 (F1); part b only to A or C.

This record recommends that no build of the mode starts before OD-HOST-87 has an answer.
This is a recommendation for the plan, not a rule (PLN-010, CON-001).

## 9. Proposed follow-up tasks (no row added; the coordinator gives the numbers)

- **T1.** After the answer of OD-HOST-87: the K10, link request text, HMD-048 and K1 changes
  of Section 7, with an independent review (CON-001).
- **T2.** Link: a dial function with a context and a proof limit (F2), which keeps the path of the
  Android node and its 1-second `DialTimeout` (F7); streams bound to the reverse stream, closed
  within 5 seconds on lost contact (F3), with a test that blocks the reverse stream with no error.
  Its tests replace the model tests of Section 10.
- **T3.** Hub: `LISTENER_IDENTITY` in `Route::waits` (F1), if OD-HOST-88 part a is A; the door
  ends the live streams of a withdrawn route (F4); a test of a hub restart that requires a fresh
  admission (M18).
- **T4.** Applications program: the owner record, the component that OD-HOST-87 part b chooses
  (the forwarder of variant (i) is proposed), the reserved folder and socket, the withdrawal before
  each step, and the refusals M19 to M22, M26 and M27. Its tests also replace the model tests.
- **T5.** R-802: the mark (H36), the refusal of a public route (H21) and the gateway sign-in test of
  the machine (F5); with variant (i), the same test from the loopback address of the container. That test needs a real application on a real machine, so its build adds a human
  check.

## 10. Tests and commands

The tests are disposable. Two kinds are here:

- **Production code.** `application_request_test.go` and the hub test in `door.rs` run only
  production code (`ParseRequest`, `Desk`, `ports.Selection`, the route door, the `Network`
  connector) with the existing fixtures (the bench of `dial_test.go`; the H21 `serving` fixture with
  the H22 fake issuer; the fake dial socket of HM-T12).
- **A model.** The two Linux files run production code (`Desk`, `ParseRequest`, `Local.Give`,
  `Deliver`) with a model of the proposed protected end and of the check that would be in
  `Local.Service`. They show what the existing request path does with such an end. They do not
  prove the mode. Delete them when the tests of T2 and T4 land.
- **Kept.** `TestAPermitWithdrawnWhileTheDeviceReachesTheHubRefusesTheOpenedStream` in
  `port_revocation_test.go` runs on each system with a loopback listener. It is the test of the
  production check of `link/dial/local.go:45-48` that stays when the model files go.

The assumptions of the model:

1. The test user is the pinned user, so `SO_PEERCRED` compares with the user of the test. No root,
   no other user and no user namespace is tested.
2. The reserved folder is a folder of the host. No container, no read-only mount and no
   other mount of the same folder is tested.
3. The owner record and the key of the launch are in memory. There is no file, no root owner and no
   live writer of the record during a stream.
4. A cancelled permit stands in the withdrawal by the applications program. No Stop, Apply, Back,
   restore or settings change runs.
5. The end of the listener and of its streams stands in the loss of the supervisor.
6. One hub and one device on loopback. The reverse stream is never lost, so F3 is not tested.
7. The proof limit is 2 seconds, a value of the model, not a contract value.

How the model differs from Section 4.3: one process of the test binds the socket as the test user
in a host folder and then sets the folder to traversal only (`application_channel_linux_test.go`,
`startEnd`). That is the place of the forwarder of variant (i), with no network namespace: the
protected end plays the forwarder and the application together, and echoes the bytes. The model
does not show that a process in the container cannot bind in a read-only folder, and it does not
model variant (ii) or option D.

| File | What it shows |
| --- | --- |
| `link/dial/application_request_test.go` | M1 on the existing path, on each system |
| `link/dial/socket_test.go`, `link/dial/dial_test.go` | M2 on the existing path, on each system: the general tests of lines that are not requests |
| `link/dial/application_channel_linux_test.go` | The synthetic protected end, the owner record and the check that stands in `Local.Service` (Linux: `SO_PEERCRED`) |
| `link/dial/application_matrix_linux_test.go` | M4 to M16 through `Desk`, `ParseRequest`, `Local.Give` and `Deliver` |
| `link/dial/dial_test.go` | The bench gets two seams: the `Service` of `Local` and a step before the stream to the hub |
| `link/dial/port_revocation_test.go` | M14 on each system, kept after the model files go |
| `crates/hub/src/work/routes/tests/door.rs` | M1 and M3 on the hub: the H21 `serving` fixture (with the H22 fake issuer), the route door and the real `Network` connector, with a fake dial socket of the link (HM-T12 form) that keeps each line that it is asked |

Results on pop-os, 2026-12-18:

| Command | Result |
| --- | --- |
| `cd link && go test -race -count=1 ./dial/` | Pass |
| `cd link && go test -race -count=5 -run 'H172\|Revocation\|Port' ./dial/` | Pass (five runs) |
| `gofmt -l ./dial/`, `go vet ./dial/`, `go tool staticcheck ./dial/`, `go tool revive -config revive.toml ./dial/...` | Pass |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub h172` | Pass (1 test) |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub work::routes::tests::door fleet::targets::tests::link_path` | Pass (18 tests) |
| `cargo fmt --check -p anima-hub` | Pass |
| Mutation: `Local.connect` falls back to loopback when `Service` fails | Four H172 tests fail, as they must |
| Mutation: `Local.Give` does not check the permit after the stream to the hub opens | `TestH172AGrantWithdrawnWhileTheLinkReachesTheHubRefusesTheProvenStream` fails, as it must |
| `bun run gates:changed`, run 1 | documents, fmt and Clippy (anima-hub, anima-daemon, anima-cli, anima-app) pass. The Rust tests did not start: the linker stopped with signal 7 (Bus error) while the disk of the shared machine was full |
| `bun run gates:changed`, run 2 | documents, fmt and Clippy pass. Rust tests of anima-hub: 3905 passed, 25 failed, and nextest stopped at 3930 of 5307. Each of the 25 failures is "No space left on device" when the throwaway PostgreSQL applies the migrations (credentials and device-key tests, which this branch does not change) |
| `bun quality/bin/gates.ts --changed --group go,quality --keep-going` | go-fmt, go-vet, staticcheck, revive, go-build, docker-patches, limits, names, imports and baseline pass. go-test fails only in `link/devicelink` (LNK-003 to LNK-005: "the hub did not answer" after 30 seconds); a run of these tests alone fails the same. This branch changes only test files of the package `dial`, which the test binary of `devicelink` does not compile; `link/dial` passes. An independent run on `origin/dev` at `ba08c95e1` on the same loaded machine fails LNK-003 to LNK-005 and LNK-007 too (15 failures there, 5 on the branch), so these failures are older than this branch and come from the machine |
| `bun run quality:documents` | Pass |

Results of the corrections after the independent review (pop-os, 2026-12-18; no `gates:changed`):

| Command | Result |
| --- | --- |
| `cd link && go test -race -count=1 ./dial/` | Pass |
| `cd link && go test -race -count=3 -run 'H172\|Revocation\|Permit\|Port' ./dial/` | Pass (three runs) |
| `gofmt -l ./dial/`, `go vet ./dial/` (also with `GOOS=darwin` and `GOOS=windows`), `go tool staticcheck ./dial/`, `go tool revive -config revive.toml -set_exit_status ./dial/...` | Pass |
| Mutation: `Local.Give` does not check the permit after the stream to the hub opens (`link/dial/local.go:45-48`) | The kept `TestAPermitWithdrawnWhileTheDeviceReachesTheHubRefusesTheOpenedStream` and the model `TestH172AGrantWithdrawnWhileTheLinkReachesTheHubRefusesTheProvenStream` fail, as they must |
| Mutation of the model: the proof leaves out the fingerprint of the hub | "a launch that the owner recorded for a different hub" fails, as it must |
| Mutation of the model: the check of the folder accepts each mode | "a reserved folder that others can list" fails, as it must |
| Mutation: `Network::connect` of the door never asks the link | `h172_a_link_route_serves_no_byte_that_the_device_or_the_record_refuses` fails at "the hub asks the link by port" (the fake was asked nothing), as it must |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub -E 'test(/h172\|work::routes::tests::door/)'` | Pass (9 tests) |
| `cargo fmt --check -p anima-hub` | Pass |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --all-targets -- -D warnings` | Pass, after one correction of the new assertion (`cloned_ref_to_slice_refs`); the mutation run above used the earlier form of the same comparison |
| `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:register`, `quality:documents` | Pass |

The local gates are not the gate. The run of the workflow `gates` on GitHub is (R-254).
