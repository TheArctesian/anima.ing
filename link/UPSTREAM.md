# The Tailcat library

`anima-link` uses `github.com/tailscale/tailcat`. Only the `tunnel` package imports it.

## The pin

| Item | Value |
| --- | --- |
| Version | `v0.7.1-0.20261105151022-e00cdde6ff78` (branch `main`, 2026-11-05) |
| Why not a release | The last release, `v0.7.0`, does not have `Server.AllowClient`, `Server.PeerKey`, `Server.DisconnectClient` or `KeySet`. |
| Move to a release | When a release has these functions (expected `v0.8.0`). Change `go.mod`, run the gates, read the changelog. |

Tailcat is before version 1.0. Its interface changed between `v0.7.0` and this commit.

## The patch

`go.mod` replaces the module with `third_party/tailcat`: the library package at the pin, with `third_party/tailcat.patch`.
The patch adds `Server.ListenPort` and `Server.LocalPort`, and changes nothing else (DRS-001, OD-DRS1 of
[direct-sessions-plan.md](../docs/plans/direct-sessions-plan.md)). Tailcat sets a random UDP port and has no
option for it, also in v0.8.0. Do not edit the folder by hand. After a change of the pin or of the patch, run
`third_party/tailcat.sh`; with `--check` it only compares. When Tailcat has the option, remove the folder, the patch, the script and the
`replace` line.

## Behaviour that the link relies on

Each line has a test in `tunnel/pinning_test.go`, `tunnel/tunnel_test.go` or `tunnel/nat/nat_linux_test.go`. An update that
changes one must fail there.

| Behaviour | Why the link needs it |
| --- | --- |
| A device that `AllowClient` refuses gets no answer. A device that is admitted later connects with no hub restart. | LNK-002 |
| `PeerKey` gives the key that the tunnel authenticated for an accepted stream. | The hub closes the streams of one device at revocation (LNK-004). |
| `DisconnectClient` stops the traffic of a device and does not close its streams. | The link closes the streams itself, before the call (LNK-004). |
| With a fixed port, a server behind a NAT advertises its public address with that port. A client behind a hard NAT then gets a direct path. | DRS-001 |
| The same key, pre-shared key and relay region give the same address. | LNK-001 |
| `Status` shows a direct or a relayed path for each device, with the relay's name. `DiscoPing` shows it on the device. | LNK-006 |
| A server that is given a relay region fetches no relay map. | HMD-075 |
| A hub and a device try the nodes of a relay region in order and take the next one when the connection to a node fails. | HMD-077 |
| A stream that the device closes ends on the hub with an end of stream, not with an error. | The hub records that a device read the notice of a move (HMD-080). |

## Known faults of the library (spike K-A, 2026-11-14)

| Fault | Answer in the link | Test |
| --- | --- | --- |
| A client registers with the server only at its first use. After a server restart, a running client is unknown and gets no answer. | The device link's keepalive registers again. | `devicelink`: `TestHMD047ARunningDeviceLinkIsSeenByItsHubAndAgainAfterAHubRestart` |
| A link that is idle for 150 s or more stalls for 1 to 5 s at the next request. | The 15 s keepalive. | `devicelink`: `TestLNK009AnIdleLinkDoesNotStall` (5 minutes; runs only with `ANIMA_LINK_SLOW_TESTS=1`) |
| A server that starts on a relay that refuses its key gives no error. | The hub sends a message to itself through the relay at start. | `tunnel`: `TestLNK007ARelayThatRefusesTheHubIsAnErrorAtStart` |
| `DisconnectClient` leaves the client's streams open with no traffic. | The hub link closes the streams first. | `hublink`: `TestLNK004RevocationEndsTheOpenSessionOfThatDeviceOnly` |
| The server answers a client's announce before the client has proved that it holds its private key. | Nothing in the link changes on an announce: the lists change only on a stream. | `devicelink`: the LNK-005 tests |
| The first connection of a new process sometimes takes 5 to 10 s. The cause is not known. | Not answered. The check with a second machine decides. | — |

No upstream issue is open for these. Draft texts are in `docs/plans/one-click/tailcat-upstream-issues.md`; filing one is the operator's decision.

## How to follow upstream

Before each release of Anima, and when Tailcat makes a release: read its `CHANGELOG.md` from the
pinned commit to the new one, change the pin on a branch, and run `bun run gates`.
