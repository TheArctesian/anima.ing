# Record: the contract text of task H205 (the application channel)

| Item | Value |
| --- | --- |
| Document | Where the contract text of task H205 is, where it differs from the [H172 record](h172-link-channel.md), what it costs, and the order of the build. It adds no requirement (PLN-010). |
| Version | 4: the approval of the operator (R-NEW-channeltext) and one switch for each machine. Version 3 had the corrections of the first two reads of the review [h205-contract-review.md](h205-contract-review.md) |
| Date | 2027-01-02 |
| Status | The operator accepted the text (R-NEW-channeltext, CON-001). No code is built from it yet. |
| Decisions | R-NEW-appidentity decides OD-HOST-87 (A, with the forwarder). R-NEW-channeltext decides OD-HOST-88 (A, A), OD-HOST-148 (A) and OD-HOST-149 (B). |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Where the text is

| Contract | Where |
| --- | --- |
| K10 | [work-route.md](../../../contracts/work-route.md): Section 6.4.16, and the marks "application channel" in Sections 2, 4, 6.4.1, 6.4.2, 6.4.5, 6.4.6, 6.4.8, 6.4.9, 6.4.11 and 6.4.15 |
| The link requests | HMD-048 in [hosted-mode.md](../../proposals/hosted-mode.md), and K10 Section 6.4.16, "The requests of the link" |
| K3 | [hub-domains.md](../../../contracts/hub-domains.md), "routes: the identity of the application" |
| K1 | [contracts/proposed/h205-k1.graphql](../../../contracts/proposed/h205-k1.graphql). A test compares `schema.graphql` with the schema of the hub, so task H207 moves it with the code |
| K2 | No change: the hub keeps the state in memory, as it does for `graphicsProcessors` (K10 Section 4) |

## 2. What changed on `dev` after the H172 record

- The route proxy reads the table each second, not each 60 seconds. Thus F4 of the record is smaller, but the door still does not
  end a stream that is open when a route stops.
- K10 has storage places, graphics processors and the list of the rights of a container (Section 6.4.14). The text uses that
  list, so there is no second list.
- K10 Section 6.4.4 does not let a file from the hub use the network of the host, the network of a different container,
  `privileged`, an added capability or the socket of the engine. So M19 (the socket), M20, M26 and M27 of the record can occur only
  after a person changed the container by hand.
- The daemon also takes container work on a Mac and on ordinary Linux (task H62). A Mac has an engine of a user, so it has no
  channel.

## 3. Where the text differs from the record

| No. | Record | This text | Why |
| --- | --- | --- | --- |
| D1 | The proof is an HMAC. The link reads the secret key from the record | The proof is an Ed25519 signature. The forwarder makes the key in its memory after it removed its rights, and the record has only the public key | The link runs as the user of the daemon. With an HMAC each program of that user can read the key. With a signature there is no secret in a file. The main protection is still the folder, which only the identifier 0 can write |
| D2 | The request names only the application, and the answer is `ok` | The answer is `ok <port>`, and the hub compares it with the port of the route | An application can publish more than one port. Without the port, a name for one port could serve a different one |
| D3 | Only a service that is not root | Also a service that starts as root (OD-HOST-148 A) | 18 of the 44 entries that publish a port start as root (the exception `init-capabilities` of `crates/catalogue/src/entry.rs`), and only 3 name a different user in their Compose file. The proof rests on the network namespace, not on the user |
| D4 | The page shows only `LISTENER_IDENTITY` | The claim gives a reason, and K1 has `listenerReason` | The operator was told that the page says why |
| D5 | The forwarder makes the socket | The program makes it in the network namespace of the host and gives it to the forwarder | The container cannot then see the name of the socket, and the forwarder needs no right to write in the folder |
| D6 | The socket has mode `0660` for a group | The socket belongs to the accepted user, mode `0600` | The link and the daemon run as the same user (R-796). A new group takes effect only after a new sign-in on ordinary Linux |
| D7 | The record does not say what occurs when the engine starts the container again | The program checks and starts again with a new key and no person | Else each restart of an application would stop its name until a person acts |
| D8 | The forwarder connects after the proof | The link says `go` after the proof, and then the forwarder connects | No connection to the application is made for a link that did not accept the proof. The link can also say `closed` and not `unproven` |
| D9 | The application sees `127.0.0.1` | The forwarder connects to `127.0.0.1` from the own address of the container, so the application sees a private address | Some applications ask for no sign-in from `127.0.0.1` (review F1). Section 4 has the test |
| D10 | Each stream ends within 5 seconds when the link loses contact with the hub | Within 5 seconds after the link finds the loss, and at most 65 seconds after a loss that gives no error | The link cannot know of a silent loss in 5 seconds without an end of good streams on each short loss of a mobile network (review F12). No byte can pass in this time. A withdrawal at the machine or at the hub still ends the streams in seconds |
| D11 | The administrator opens each application | One switch for each machine, for the applications that the hub installed there; a port only for an application with more than one (OD-HOST-149 B) | The operator chose it: fewer steps at the machine. The switch has a file of its own, so an older program continues with its settings |

## 4. The address that the application sees

A test in a throwaway container (2027-01-01, `debian:trixie-slim`, Linux 7.0.14 of Docker Desktop, the user 65534, no capability,
`no-new-privileges`) opened connections to `127.0.0.1` in the container:

| The source that the client binds | The application listens on | What the application sees |
| --- | --- | --- |
| The own address of the container | Each address, or `127.0.0.1` | The own address of the container |
| `127.0.0.1` | Each address, or `127.0.0.1` | `127.0.0.1` |
| An address that is not in the container | Each address, or `127.0.0.1` | No connection: the bind fails |
| Any of its addresses | Only the address of the container | No connection |

Thus the destination stays the loopback address, which only this namespace has, and the application does not see a loopback source.
The test used one kernel. Task H208 does it again on AnimaOS and on ordinary Linux. If it fails there, the forwarder refuses the
stream, and the text goes back to the operator.

## 5. The order of the build

The order H205, H206 to H209, H112, "Add a name" is right, with three changes:

1. H206, H207 and H208 can be built at the same time, because the text fixes each side. The link test needs the forwarder, so the
   test of all parts together comes after H208.
2. H209 is not before the first private name. R-802 is a rule for a public route.
   The clients get the new value of K1 before a hub sends it, and the hub gets the larger limit of a claim before a daemon sends the
   member.
3. H112 has two halves. The private half (the record of the application, and the proof of a private name) comes first. The public half
   (the consent of the machine) comes after H209.

**The first useful slice:** one private name to one catalogue application, for example Uptime Kuma on an AnimaOS node, on a hub that a
person hosts. A person opens `https://status.example.com` from a device on the network of Anima and sees the application. It needs:

| Part | State |
| --- | --- |
| H206, H207, H208 | Not started |
| The private half of H112: nothing sets `application_recorded` today | Not started |
| The proof of a private name. A hub with `ANIMA_ROUTES_PUBLIC_ADDRESS` accepts only a name that resolves to that public address, but a private name must resolve to the private address of the route proxy. Such a name must use the TXT proof | A gap, found in this task. It goes to the private half of H112 |
| A certificate through DNS-01 (H22, or the connected Cloudflare account of H357) | Built, not tested with a real account (HT-382). The part with the connected account is not built |
| The route proxy with a private address (`ANIMA_ROUTE_PROXY_PRIVATE_ADDRESS`) | Built, off. The compose profile `routes` starts it on a hub that a person hosts. No deploy file of this repository starts it on a hosted hub |
| The form "Add a name" (H355) | Not built |

## 6. What it costs

These are estimates from the size of similar parts of the repository, not measurements.

| Task | Size | What it has |
| --- | --- | --- |
| H208 | Large | The forwarder (the one new program part with the rights of the administrator at its start), the record, the withdrawal before each step, the setting and its command, the user `anima-channel` on AnimaOS and on ordinary Linux |
| H206 | Medium | One request kind, the check of the proof, the end of the streams on lost contact |
| H207 | Medium | The claim member, the wait and its reasons, the end of the streams at the door, `anima route` and the MCP reads |
| H112, private half | Medium | The record of the application, the TXT proof of a private name |
| H209 | Small for the code | A real machine test for each marked entry |

Also: a security review of H208 before it merges, and a human check on one AnimaOS machine and one ordinary Linux machine. Each machine
needs a new applications program, which a hub update does not replace (K10 Section 6.4.1).

At run time: one small process for each application with a channel, and one more local copy of each byte.

## 7. What stays unavailable

- An application on a Mac with Docker Desktop, or on a rootless Docker.
- An application on the network of the host, one that shares the network of a different container, and one with more rights than K10
  permits. These are applications that a person started by hand.
- A project that Anima adopted and did not install.
- An application on a machine that the hub reaches by an address and not through the link.
- Each UDP stream, also to a machine that the hub reaches by its address (today HOST-050 and OD-HOST-48 permit it): nothing can prove
  its end (R-835).
- A public name, until H209 and the public half of H112.
- The second TCP port of an application: an application has one port for the hub, and the administrator names it when there are more. The entries artex, gitea, heimdall,
  open-notebook, pihole, qbittorrent and weaviate publish more than one port.
- An application on a machine whose Hosting is paired with the hub by an HTTPS address and not through the link.
- An application that listens only on the address of its container and not on loopback. The entries of the catalogue were not tested
  for this (task H37).
- Each application of a machine whose switch "The hub may open applications" is off. A new AnimaOS node never asks the question,
  because its first setup has no person (R-876): the administrator gives one command there.
