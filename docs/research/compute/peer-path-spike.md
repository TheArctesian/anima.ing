# The spike L1-12: a model request from one device to a different device through the link

Version 0.1, 2026-11-28. Task L1-12 of [compute-plan.md](../../plans/compute-plan.md); R-131 names this spike as
the condition of the path of OD-C5. This record adds no requirement (PLN-016): the owner of the link,
[one-click-plan.md](../../plans/one-click/one-click-plan.md), takes the requirements of Section 5 after the
operator reads this record, and task L1-13 builds the path.

**Result: go on one machine.** The path works, direct and through the relay, and its failure cases are known.
The go for the plan waits for the run with two machines, [HT-NEW-peerpath](../../need-human-testing.md#ht-new-peerpath--a-model-request-from-the-mac-to-pop-os-through-the-link-l1-12).
The operator chose (2026-11-28) to run the spike on `pop-os` first, because no second device was on the hub.

## 1. The path that was tried

The link of today carries streams from a device to its hub only: the hub is a Tailcat server, and each device
is a Tailcat client of it. Tailcat has no stream from one client to a different client. The spike makes the
node a Tailcat server of its own, beside its link to the hub:

- The node starts a second server with a key and a pre-shared key of its own, on a relay. It joins each stream
  on its model port to the model server on loopback (SEC-C-001). It admits only the device keys of its own list
  (`Admit`), so the node holds the list and the hub cannot change it (SEC-C-002, the pattern of HMD-048).
- The caller opens a Tailcat client to the address of the node, with its one device key, and sends HTTP over
  the stream. The hub carries no byte of the request or of the answer (CMP-013).
- The package `tunnel` needed no change: `StartHub` is the node's server and `NewDevice` is the caller.

The tool is `link/cmd/peer-probe`. `peer-probe local` runs the node and the caller in one process; `peer-probe
node` and `peer-probe caller` run them on two machines. The model on loopback is a stand-in: it streams 64
tokens as server-sent events, or sends a block of bytes. The relay was the nearest shared relay of Tailscale's
map, as a hub with no relay of its own uses (LNK-007); its ping from `pop-os` was 10 to 13 ms.

## 2. What the gates prove

`link/tunnel/peer_test.go`, on the relay of the test bed (loopback), for the direct path and with each packet
sent through the relay:

- A node is the server of its own port and, in the same process, a device of its hub; both links carry streams.
- A caller uses its one device key for its link to the hub and for its link to the node, at the same time.
- A caller that the node did not admit opens no stream.

## 3. The measurements on pop-os (2026-11-28)

Both ends were on `pop-os`, so the direct path is the loopback of one machine; only the relayed path crosses
the internet. Times are from `peer-probe local`, 20 requests in each series. "First byte" is the time from the
request to the first byte of the answer; "64 tokens" is the time to the end of the answer.

| | Direct (one machine) | Relayed (each packet through the relay) |
| --- | --- | --- |
| The start of the node's server | 1.5 s | 4.5 s |
| The first request (the tunnel starts) | 50 ms first byte, 52 ms all | 74 ms first byte, 83 ms all |
| Ping, median | 0.2 ms | 10 to 13 ms |
| Kept stream: first byte, median / p90 | 0.7 / 1.0 ms | 10.4 / 12.8 ms |
| Kept stream: 64 tokens, median / p90 | 1.9 / 2.7 ms | 19.8 / 22.6 ms |
| A new stream for each request: first byte, median / p90 | 1.6 / 1.8 ms | 21.2 / 25.0 ms |
| 16 MiB | 123 MB/s | 2.8 MB/s |

A new stream for each request costs one more round trip (21 ms against 10 ms through the relay). The relayed
rate of 2.8 MB/s is enough for streamed tokens; an image of 1 MB for task L1-14 takes about 0.4 s more.

## 4. The failure cases

| Case | What the caller saw | Direct | Relayed |
| --- | --- | --- | --- |
| A caller that the node did not admit | No answer; the request ended at the limit of the caller (10 s) | 10 s | 10 s |
| A port that the node does not open | "connection was refused" | 78 ms | 58 ms |
| The node stops in a stream | No error and no more bytes; the request ended at the limit of the caller (60 s) | 60 s | 60 s |

Two of these are silent. A refused caller cannot tell a refusal from a node that is off, and a caller whose node
stops sees nothing until its own limit. Tailcat gives no error in both cases (the library behaves the same
at the hub; `link/UPSTREAM.md`).

## 5. What the link program and the model address must change (for the owners)

These are findings, not requirements. The one-click plan owns the link; the model gateway owns the model
address (R-465); task L1-13 writes the contract of the proof.

1. **A second server in the device link.** A node runs a Tailcat server of its own beside its client of the hub,
   with its own key and pre-shared key, on the relay of its hub. Its address goes to the hub, which gives it only
   to callers that it permits. The address is a secret (LNK-008), but the list of the node is the control.
2. **The node's own list.** `Admit` of the node's server reads a list that only the node changes, from the proof
   of task L1-13. Tailcat asks `Admit` again only after a disconnect (LNK-002), so a removal from the list must
   also disconnect that caller, as LNK-004 does at the hub.
3. **One client for each node, with the device key.** The caller needs no second key.
4. **An idle limit on each stream.** The model address must end a request when no byte comes for a limit
   (seconds, not the whole time limit of the request), or the node must send a keepalive in the stream. Without
   it, a node that stops holds the caller until its time limit.
5. **Ask the hub before the connection.** A refused caller gets no answer, so the model address must first ask the
   hub which node is permitted and online, then open the stream with a short limit (a few seconds), and report
   "the node does not answer" when the limit ends.
6. **Keep the stream to a node.** One kept stream halves the time to the first byte through the relay.
7. **Start the node's server with the daemon, not at the first request.** The start takes 1.5 to 4.5 s.

## 6. What this spike did not prove

- A direct path between two machines: NAT traversal, how often the path is direct, and its delay. HT-NEW-peerpath
  runs this from the Mac to `pop-os`, on one LAN and from a different network.
- The relay of the operator's own hub (LNK-007): only the shared relays were used.
- A real model server: the stand-in has no queue and no load time.
- A phone as a caller, and a caller of a different hub (the acceptance of C1, task L1-13).
