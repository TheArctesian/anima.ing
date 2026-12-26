---
kind: Plan
state: In progress (R-972, operator, 2026-12-26)
evidence: R-972 (operator, 2026-12-26, first-hand) approves DRS-001 to DRS-012 and the tasks DRS-T1 to DRS-T7. DRS-T2, DRS-T5 and DRS-T6 are built; DRS-T5 and DRS-T6 wait for the check of a person. DRS-T3 waits for a separate yes of the operator.
---

# Plan: direct sessions (no shared relay, a video picture, device to device)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: a coding session of 2026-12-26. The operator reported remote display sessions with a round trip of 400
to 1,000 ms, asked for sessions that go from node to node, and said that their computer must not be on the
shared relay.
Version: 4. Date: 2026-12-26 (version 1 was the proposal; version 3 adds what DRS-T5 measured; version 4 adds the review of DRS-T6).
Status: the header of this document holds the state (PLN-020).
Map: [work-plan.md](../work-plan.md). It serves Section 4, row 4.1 (finish the device manager: the
remote-access functions), and row 4.16 (one-click install: the link).
Identifiers: DRS-001 to DRS-012, approved (R-972). Tasks DRS-T1 to DRS-T7.

[connectivity-lessons-plan.md](connectivity-lessons-plan.md) Section 1 names a direct path with a video
codec as "a project of its own". This is that project. It copies no code from TailRemote (AGPL-3.0).

## 1. What was found

Read on 2026-12-26 on the operator's hosted hub, with no change to it:

| Fact | Source |
| --- | --- |
| The computer that shows the session reaches the hub through a shared public relay. The computer that is shown is direct | `anima link devices`, five reads, the same each time |
| The first computer is far from the hub and uses a commercial VPN, whose exit is near the hub | The operator, in chat |
| That VPN gives each connection a random port by default ("Strict NAT"). Its setting "Moderate NAT" stops that | [Proton VPN, Moderate NAT](https://protonvpn.com/support/moderate-nat) |
| A device behind a hard NAT and a device behind an easy NAT get a relayed path. A hard NAT and a device with no NAT get a direct path | [Tailscale, device connectivity](https://tailscale.com/docs/reference/device-connectivity) |
| A hosted hub has no UDP port that is open to the internet, and the link listens on a random port, because Tailcat sets `ListenPort: 0` | The pool service, private; `createEngine` in `tailcat.go` at the pin of [UPSTREAM.md](../../link/UPSTREAM.md) |
| A relay with a delay of 160 ms carried 0.85 Mbit/s. A large Mac screen used 38 Mbit/s | [spike-link.md](one-click/spike-link.md) Section 6 |

**The likely cause.** The VPN is a hard NAT, and the hub is behind a NAT too, so the path stays on the relay. The
relay is slow over a long distance, the pictures wait in a queue, and the round trip grows. The NAT type of that
computer was not measured. DRS-T1 measures it.

**The same case in a test.** `link/tunnel/nat/nat_linux_test.go` builds the network: a device behind a hard NAT, a hub behind
a NAT, and a relay between them. With a random port of the hub, the path stays relayed. With one open port, it is
direct in less than one second. With an easy NAT at the device, it is direct with no open port.

**What a direct path from device to device does not solve.** The same hard NAT stops it. When one computer is
far away and the hub is near the other computer, it also saves only the short leg. So the order of this plan
is: a hub that is always reachable, then a smaller picture, then device to device.

## 2. Requirements

### A hub that each device can reach directly

- **DRS-001.** A hosted hub must have one UDP port that the internet can reach, and its link must listen on
  that port and advertise it. A device behind a hard NAT then gets a direct path. The port admits only packets
  of the link; a key that the hub does not know gets no answer (LNK-002).
- **DRS-002.** A self-hosted hub must be able to use a fixed UDP port, with a setting of the hub link. The
  procedure [link.md](../procedures/setup/link.md) must say which port to open. With no setting, nothing changes.
- **DRS-003.** When UDP is blocked, the path stays relayed, and the session must say so and give the reason of
  LNK-018. The relay of Anima.ing (HMD-075) then takes the place of the shared relay.

### A smaller picture

- **DRS-004.** A VNC or RDP session must be able to send its picture as video, H.264 first, when the client can
  decode it. The PNG and JPEG pictures of today stay as the way back.
- **DRS-005.** The picture must keep the delay low before it keeps the quality. When the round trip grows above
  its lowest value, the sender must lower the rate and drop old pictures, and must not queue them.
- **DRS-006.** Text must become sharp when the picture stops changing.
- **DRS-007.** The rules of the session (view only, copying off, the audit log, the time limit) must be the same
  with video.

### Device to device

- **DRS-008.** A session between two devices of one hub must go directly between them. This is the default for each
  device on the network (R-972). The hub is the way back, not the usual way. The hub decides if the session is
  permitted, gives a ticket for one session, and records its start and its end.
- **DRS-009.** The device that is shown must admit only the device keys that its own list or a ticket of the hub
  names, for one port and one session. A removed device must lose its open session, as LNK-004 does at the hub.
- **DRS-010.** The account of the device must not go to the computer that shows the session (SEC-005).
- **DRS-011.** When the direct path does not start in 5 seconds, the session must use the hub, and must show
  which path it uses. A device that has no link of its own, such as a NAS or a switch, and a client that has none,
  such as a browser, always use the hub.
- **DRS-012.** Terminal sessions must follow DRS-008 to DRS-011 too. The remote display comes first.

## 3. Decisions

| ID | Question | State |
| --- | --- | --- |
| OD-DRS1 | Tailcat has no setting for the UDP port. A: ask upstream for one, and keep a patch of a few lines at the pin until it is there. B: ask and wait, as R-585 and R-629 decided for LNK-027 and LNK-029 ("no fork"). C: give each hosted hub a public address of its own, with no change of the link. | Decided (R-972): A. A setting for a static endpoint is not needed: with a fixed port, the link of Tailscale advertises its public address with that port by itself. |
| OD-DRS2 | Where is the video made? A: on the device that is shown, by the programs of Anima on it; the hub only passes it. B: in the gateway of the hub, which decodes the display protocol and encodes video. | Decided by the session (R-919): in `anima-gateway`, at the place where it runs. A direct session runs it on the device that is shown (A), and a session through the hub runs it at the hub (B). So one encoder and one contract serve both, and each device gets the smaller picture. The codec is OD-DRS5. |
| OD-DRS3 | A direct session does not pass the hub, so the hub cannot stop input, copying or an open session by itself (RA-033, RA-061). A: the device that is shown enforces those rules from the ticket. B: a session with a restriction always uses the hub. | Decided by the session (R-919): A, with the same relay code as the hub, because node to node is the default. B held until the security review of DRS-T6. An agent that did not build it made that review on 2026-12-26, by reading only: nothing critical or high, and six smaller findings, which are corrected. No person made a review. |
| OD-DRS4 | Do you approve the requirements and the tasks? | Decided (R-972): yes, all three parts. The port on the pool host (DRS-T3) keeps its separate yes (VPS-005). |
| OD-DRS5 | Which codec and which encoder? A: H.264 with OpenH264, built from its source. B: VP9 with libvpx. C: the encoder of the system (VideoToolbox, VA-API, Media Foundation). | Decided by the session (R-NEW-sessionvideo): A. WebKitGTK decoded no VP9 here, and it decoded each frame of H.264. H.264 is also what the encoder of a Mac gives, so C can come later with no change of the contract. |
| OD-DRS6 | The patents of H.264. The gateway has an encoder that Anima.ing builds. The licence that Cisco pays covers only the file that Cisco itself gives out. The patent pool publishes its price: nothing for the first 100,000 units in a year, then 0.20 dollar for each, and 0.10 dollar above 5 million ([Via LA, AVC](https://via-la.com/licensing-programs/avc-h-264/), read on 2026-12-26). A: sign the licence of the pool before a stable release has the encoder. B: release now, and sign before 100,000 copies in a year. C: give out the file of Cisco in place of our own build. | Open. The session proposes a question to a lawyer first, as this row is no legal advice. |

## 4. Tasks

The order in each task is hub API, `anima` command, MCP tool, client (CMD-030).

| Task | What | Requirements | Waits for | State |
| --- | --- | --- | --- | --- |
| DRS-T1 | Measure on two real computers: the NAT type, the path, the round trip and the rate, with the VPN as it is, with its easy NAT, and with no VPN; then device to device with `link/cmd/peer-probe` (the steps of HT-211) | None | The two computers of the operator | Not started |
| DRS-T2 | The fixed UDP port in the hub link and in `anima-local-hub`; a test with a hard NAT in the test bed | DRS-001, DRS-002 | None | Built, not Done (2026-12-26, branch `claude/direct-sessions`): `anima-link hub -udp-port`, `anima-local-hub run --link-udp-port`, the patch of Tailcat in `link/third_party/`, and `TestDRS001…` with real NATs in network namespaces. It has no command of `anima` and no MCP tool, because it is an option of the program that starts the hub, as `-relay` is. |
| DRS-T3 | The port of each hosted hub on the pool host, in the private pool service; first the operator's hub | DRS-001 | DRS-T2; a yes to the change of the server | Not started |
| DRS-T4 | The reason of a relayed path on the device page and in the session: build LNK-018 | DRS-003 | None | Not started |
| DRS-T5 | The video picture, with the control of the rate. First a measurement: which codec each web view decodes, and the cost of the encoder. Then the contract ruling for K4 (CON-001), the encoder in `anima-gateway`, and the decoder in the client | DRS-004 to DRS-007 | None | Built, not Done (2026-12-26, branch `claude/direct-sessions-video`): Section 5. It waits for HT-NEW-sessionvideo. It has no command of `anima` and no MCP tool, because the program that shows the screen asks for the video, and those two show no screen. `anima sessions` gives the round trip of a session with video as before. |
| DRS-T6 | The session from device to device, as the default: the contract, the security review, then the build. `link/exit/pair.go` has the pattern: the hub asks a device to admit one key for one lease | DRS-008 to DRS-011 | None | Built, not Done (2026-12-26, branch `claude/direct-sessions-device`). It waits for HT-NEW-directtunnel. Written: K4 Section 15 (R-NEW-directtunnel). Built: the relay of a session in `crates/session-relay`, which the hub uses and the shown device uses; `anima-gateway direct`; the two links (`link/directsession`, `anima-link session`); the hub (`openDirectSession`, the control stream); the desktop application, which starts the link of the viewer and puts `anima-gateway` beside its copy of the link; the client, which tries the direct way first and shows the way in "Quality". `TestDRS008TheRealGateway…` in `link/directsession/` joins the two real programs; it runs only when `ANIMA_TEST_GATEWAY` names a built `anima-gateway`, and passed on 2026-12-26 on Linux: the picture came 100 ms after the start, and the held key was released when the hub was gone. The security review by an agent is done (OD-DRS3), and a session with view only, or with copy or paste off, goes direct too. Not done: a build on Windows, and the check by a person (HT-NEW-directtunnel). `openDirectSession` has no command of `anima` and no MCP tool: those two show no screen, and a tool must not open a session. |
| DRS-T7 | Terminal sessions from device to device | DRS-012 | DRS-T6 | Not started |
| DRS-T8 | What the video still lacks: the decoder in the AppImage, which carries no plugins of GStreamer; the assembly of the encoder in the Windows program and in the Intel part of the macOS program | DRS-004 | DRS-T5 | Not started |

## 5. The video: what was measured

On one computer (Intel i9-9940X), 2026-12-26. The tests are in `crates/anima-gateway/tests/it/lab/dragging.rs`: a device of 1920 by 1080, a
window that follows the pointer, and a path with a limit.

| Path | View | Round trip in the session, most | From input to picture, half and 95 % | Pictures in each second |
| --- | --- | --- | --- | --- |
| 160 ms, 2 Mbit/s | 1920 by 1080 | 218 ms | 258 and 291 ms | 23 |
| 160 ms, 2 Mbit/s | 1360 by 765 | 243 ms | 284 and 337 ms | 21 |
| 160 ms, 8 Mbit/s | 1920 by 1080 | 210 ms | 232 and 273 ms | 24 |
| 40 ms, 4 Mbit/s | 1920 by 1080 | 86 ms | 135 and 156 ms | 26 |

- The numbers are the higher of two runs. Before the parts that move were copied, the first row was 897 ms.
- The time from input to picture includes the round trip of the path, which is 160 ms in the first three rows.
- The second row is near the target of 250 ms. A slower computer can miss it.

**What the measurements changed.**

- The fast mode of the encoder looks for motion only 64 pixels away, and its mode for screens takes three to four times as long. A window that
  moves more in one frame cost 40 KB. So the gateway finds what moved, and tells the client to copy it. In a view
  that is smaller than the screen, it copies to the nearest pixel and sends the exact picture when the part is still.
- A picture (PNG or JPEG) is smaller than video for a small change, so each frame has the two together.
- WebKit (2.52, GTK) draws a whole `VideoFrame` in the place of a part of it. The client draws through a clip, and does not ask for video when
  a known picture has wrong colours.
- The client, in WebKitGTK with the recorded stream of the gateway: a frame with video takes 25 ms (half of them), and one of pictures 12 to 15 ms. The
  last picture is the same as that of the device in each pixel. During the move, no pixel is more than 5 levels of 255 beside that of
  the decoder of the tests.
- With no `nasm` at the build, the encoder is up to three times slower and the build says nothing. The Linux release builds install it, and `trial-bundle.sh` stops
  a release without it.
- The gateway now needs `libstdc++` on Linux. Each desktop and each Debian has it.

## 6. How we know that it works

- DRS-T2: in the test bed, a device behind a hard NAT gets a direct path to a hub with the fixed port, and a
  relayed path to a hub without it.
- DRS-T3: the operator's far computer shows "Direct" with its VPN on.
- DRS-T5: on a path with a round trip of 160 ms and 2 Mbit/s, the round trip in a session stays below 250 ms while
  a window moves.
- DRS-T6: a session between two devices shows "Direct" with no setting changed, ends when the device is removed, and is
  in the audit log. With the direct path blocked, the same session opens through the hub.

## 7. What still goes through the hub

DRS-008 says "each device on the network". These cases use the hub after DRS-T6, and each one needs a task of its own before it goes direct:

- A phone or a tablet as the viewer: its link is a library with no command `anima-link session`.
- A computer with only the daemon: it has no `anima-gateway`, so nobody there can draw the session.
- RDP with sound, the microphone or the shared drive: the gateway on the device has none of them.
- RDP with the security `rdp` or `vmconnect`: Anima's gateway does not serve them, and `guacd` runs only at the hub.
- A hub whose relay admits only the keys that the hub reported (`contracts/hosted-relay-keys.md`): that relay must first take the keys of one session.

## 8. Not verified

- That "Moderate NAT" gives the operator's computer a direct path.
- That the pool host and its provider pass the UDP port to a hub with no loss of the address of the sender.
- That a hosted hub on the pool can carry video for more than one session.
- That WebKit on macOS and WebView2 on Windows show the video. Their sources and documents say that they decode H.264. The client asks for video only when
  its own check passes, so a window that fails gets pictures.
- The time to the first picture on a slow path: a key frame of a full screen of 1920 by 1080 has 115 to 334 KB, so about 1.5 seconds at 2 Mbit/s.
