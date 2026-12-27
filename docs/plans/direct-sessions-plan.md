---
kind: Plan
state: In progress (R-972, operator, 2026-12-26)
evidence: R-972 (operator, 2026-12-26, first-hand) approves DRS-001 to DRS-012 and the tasks DRS-T1 to DRS-T7. DRS-T2 is built. DRS-T3 waits for a separate yes of the operator.
---

# Plan: direct sessions (no shared relay, a video picture, device to device)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: a coding session of 2026-12-26. The operator reported remote display sessions with a round trip of 400
to 1,000 ms, asked for sessions that go from node to node, and said that their computer must not be on the
shared relay.
Version: 3. Date: 2026-12-26 (version 1 was the proposal; version 3 adds what DRS-T5 measured).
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

- **DRS-004.** A VNC or RDP session must be able to send its picture as video, VP8 first, when the client can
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
| OD-DRS3 | A direct session does not pass the hub, so the hub cannot stop input, copying or an open session by itself (RA-033, RA-061). A: the device that is shown enforces those rules from the ticket. B: a session with a restriction always uses the hub. | Decided by the session (R-919): A, with the same relay code as the hub, because node to node is the default. B holds until the security review of DRS-T6 passes. |
| OD-DRS4 | Do you approve the requirements and the tasks? | Decided (R-972): yes, all three parts. The port on the pool host (DRS-T3) keeps its separate yes (VPS-005). |
| OD-DRS5 | Which codec and which encoder? A: H.264 with OpenH264, built from its source. B: VP9 with libvpx. C: the encoder of the system (VideoToolbox, VA-API, Media Foundation). D: VP8 with libvpx. | Decided: D (R-NEW-vp8). The operator asked for a format with no licence to buy. The session first chose A (R-973), and no nightly and no release had it. B is slower than D here, and one company asks money for it. C gives H.264, which has the question of OD-DRS6. |
| OD-DRS6 | The patents of H.264: the pool asks money above 100,000 units in a year, and the licence that Cisco pays covers only the file that Cisco itself gives out. | Closed (R-NEW-vp8): the gateway carries no encoder of H.264 now. What is known of the patents of VP8 is in the ruling. |

## 4. Tasks

The order in each task is hub API, `anima` command, MCP tool, client (CMD-030).

| Task | What | Requirements | Waits for | State |
| --- | --- | --- | --- | --- |
| DRS-T1 | Measure on two real computers: the NAT type, the path, the round trip and the rate, with the VPN as it is, with its easy NAT, and with no VPN; then device to device with `link/cmd/peer-probe` (the steps of HT-211) | None | The two computers of the operator | Not started |
| DRS-T2 | The fixed UDP port in the hub link and in `anima-local-hub`; a test with a hard NAT in the test bed | DRS-001, DRS-002 | None | Built, not Done (2026-12-26, branch `claude/direct-sessions`): `anima-link hub -udp-port`, `anima-local-hub run --link-udp-port`, the patch of Tailcat in `link/third_party/`, and `TestDRS001…` with real NATs in network namespaces. It has no command of `anima` and no MCP tool, because it is an option of the program that starts the hub, as `-relay` is. |
| DRS-T3 | The port of each hosted hub on the pool host, in the private pool service; first the operator's hub | DRS-001 | DRS-T2; a yes to the change of the server | Not started |
| DRS-T4 | The reason of a relayed path on the device page and in the session: build LNK-018 | DRS-003 | None | Not started |
| DRS-T5 | The video picture, with the control of the rate. First a measurement: which codec each web view decodes, and the cost of the encoder. Then the contract ruling for K4 (CON-001), the encoder in `anima-gateway`, and the decoder in the client | DRS-004 to DRS-007 | None | Built, not Done (2026-12-26, branch `claude/direct-sessions-video`, and `claude/session-video-codec` for VP8): Section 5. It waits for HT-532. It has no command of `anima` and no MCP tool, because the program that shows the screen asks for the video, and those two show no screen. `anima sessions` gives the round trip of a session with video as before. |
| DRS-T6 | The session from device to device, as the default: the contract, the security review, then the build. `link/exit/pair.go` has the pattern: the hub asks a device to admit one key for one lease | DRS-008 to DRS-011 | The contract ruling (CON-001) | Not started |
| DRS-T7 | Terminal sessions from device to device | DRS-012 | DRS-T6 | Not started |
| DRS-T8 | What the video still lacks: the decoder in the AppImage, which carries no plugins of GStreamer (`vp8dec` is in the set "good"); `nasm` in the builds for Windows and for Intel Macs; less time to make a frame in a view that is smaller than the screen | DRS-004 | DRS-T5 | Not started |

## 5. The video: what was measured

On one computer (Intel i9-9940X), 2026-12-26. The tests are in `crates/anima-gateway/tests/it/lab/dragging.rs`: a device of 1920 by 1080, a
window that follows the pointer, and a path with a limit.

| Path | View | Round trip in the session, most | From input to picture, half and 95 % | Pictures in each second |
| --- | --- | --- | --- | --- |
| 160 ms, 2 Mbit/s | 1920 by 1080 | 225 ms | 253 and 290 ms | 24 |
| 160 ms, 2 Mbit/s | 1360 by 765 | 248 ms | 281 and 324 ms | 18 |
| 160 ms, 8 Mbit/s | 1920 by 1080 | 217 ms | 233 and 277 ms | 24 |
| 40 ms, 4 Mbit/s | 1920 by 1080 | 87 ms | 139 and 150 ms | 23 |

- The picture is VP8. The times are the higher of two runs, and the pictures are the lower. Before the parts that move were copied, the
  first row was 897 ms.
- The time from input to picture includes the round trip of the path, which is 160 ms in the first three rows.
- The second row is close to the target of 250 ms. In fourteen runs its round trip was between 219 and 251 ms, and one run missed the target,
  by 1 ms. Before the two changes below it was between 225 and 273 ms, and four of ten runs missed.
- In that view the gateway needs about 14 ms to make a frame ready for the encoder (half of them). It needed 21 ms before. The answers and the keys
  of the client wait during this time, so less of it is still better (DRS-T8).

**What the measurements changed.**

- The first encoder (OpenH264) looked for motion only 64 pixels away in its fast mode. A window that moved more in one frame cost 40 KB. So the
  gateway finds what moved, and tells the client to copy it. In a view that is smaller than the screen, it copies to the nearest pixel and sends
  the exact picture when the part is still.
- The rate went up to 7.6 Mbit/s on a path of 2 Mbit/s when the stream had few frames, because it counted the bytes of each frame and not those of
  each second. One large frame then filled the path. Now it goes up only when the stream uses half of it.
- To make the picture smaller, the gateway adds whole rows before it looks at single pixels. The search for moved parts looks up a place only
  when it is probably one of those that it seeks. The pictures are the same as before.
- A picture (PNG or JPEG) is smaller than video for a small change, so each frame has the two together.
- WebKit (2.52, GTK) draws a whole `VideoFrame` in the place of a part of it. The client draws through a clip, and does not ask for video when
  a known picture has wrong colours.
- The client, in WebKitGTK with the recorded stream of the gateway: a frame with video takes 28 ms (half of them), and one of pictures 10 to 16 ms. The
  last picture is the same as that of the device in each pixel. During the move, no pixel is more than 5 levels of 255 beside that of
  the decoder of the tests.
- With no `nasm` at the build, the encoder on x86-64 is three to four times slower, and cargo only warns. The Linux release builds install it, and
  `trial-bundle.sh` stops a release without it. On ARM the encoder needs no assembler.

## 6. How we know that it works

- DRS-T2: in the test bed, a device behind a hard NAT gets a direct path to a hub with the fixed port, and a
  relayed path to a hub without it.
- DRS-T3: the operator's far computer shows "Direct" with its VPN on.
- DRS-T5: on a path with a round trip of 160 ms and 2 Mbit/s, the round trip in a session stays below 250 ms while
  a window moves.
- DRS-T6: a session between two devices shows "Direct" with no setting changed, ends when the device is removed, and is
  in the audit log. With the direct path blocked, the same session opens through the hub.

## 7. Not verified

- That "Moderate NAT" gives the operator's computer a direct path.
- That the pool host and its provider pass the UDP port to a hub with no loss of the address of the sender.
- That a hosted hub on the pool can carry video for more than one session.
- That WebKit on macOS and WebView2 on Windows show the video. Their sources and documents say that they decode VP8 and take its
  colours from the page. The client asks for video only when its own check passes, so a window that fails gets pictures.
- The time to the first picture on a slow path: the key frame of the desktop of the tests, in 1920 by 1080, has 76 KB, so about
  0.4 seconds at 2 Mbit/s. A screen with more in it has a larger one.
