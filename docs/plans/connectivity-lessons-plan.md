---
kind: Plan
state: In progress (R-911, operator, 2026-12-18)
evidence: R-911 (operator, 2026-12-18, first-hand) approves TRL-001 to TRL-011 and the tasks TRL-T1 to TRL-T8, and names the approved requirements of the design specification and of the one-click plan that the tasks build. The comparison of TailRemote with the link and the remote display of Anima came first, in the same session.
---

# Plan: connection lessons from TailRemote

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: a coding session of 2026-12-18. The operator asked what Anima can learn from TailRemote
(`github.com/LewisOrton/tailremote`, AGPL-3.0) to make its connections better, and then asked to build
all of the improvements (R-911).
Version: 1. Date: 2026-12-18.
Status: the header of this document holds the state (PLN-020).
Map: [work-plan.md](../work-plan.md). It serves Section 4, row 4.1 (finish the device manager: the
remote-access functions), and row 4.16 (one-click install: the link). This plan owns TRL-001 to TRL-024.
It builds requirements that other documents own and does not copy them: RA-054, RA-060, RA-067, RA-069,
RA-070 (the notice "connection unstable" only), RA-075 and RA-076 of
[design-spec.md](../spec/design-spec.md) Section 6.3; LNK-017 and LNK-019 of
[one-click-plan.md](one-click/one-click-plan.md); CMD-043 and MCP-057 of [cli-mcp-plan.md](cli-mcp-plan.md).
Identifiers: TRL-001 to TRL-024, approved (R-911; TRL-012 to TRL-024 from the review that R-911 orders). Tasks TRL-T1 to TRL-T8.

**Ideas only, no code.** TailRemote is AGPL-3.0. Anima takes its designs and its measured numbers, and
copies no code from it. [CREDITS.md](../../CREDITS.md) thanks it.

## 1. What TailRemote does better

TailRemote is a small remote desktop host for macOS, Windows and Arch Linux. A browser opens the host
directly over Tailscale or a local network and receives hardware video through WebRTC. The comparison of
2026-12-18 found these differences:

| Part | TailRemote | Anima on 2026-12-18 |
| --- | --- | --- |
| Picture | HEVC or H.264 video from the hardware encoder, up to 120 frames each second | PNG and JPEG pictures in the Guacamole protocol; the gateway in the hub decodes and encodes again |
| Path | The browser to the host, UDP inside WireGuard | The operator to the hub to the device: a TCP WebSocket and two legs of the link, each direct or relayed |
| Relayed path | DERP too. It does not make the relay faster: it shows the relay and tells the person what to check | DERP over TCP: about 4 to 9 Mbit/s when the relay adds 40 ms ([spike-link.md](one-click/spike-link.md)) |
| A bad network | Control of the rate from the delay; loss below 10% is noise | One limit of frames each second; the presets of RA-069 are approved and not built |
| A drop | Connects again by itself: 250 ms to 5 s, stops after 120 s, waits while the tab is hidden | The person clicks Reconnect (RA-054 and RA-060 are approved and not built) |
| What the person sees | The path, the relay, the round trip, the loss and a line that says what to check | The path of the link on the device page; no number in a session (RA-067 is not built) |
| Wake | Each host publishes its interfaces; a peer on the same network sends the packet | A site wake relay over SSH with a MAC address that the operator types (RA-075 is not built; O-5 is Deferred) |
| A sleeping display | The host wakes the display at each connection and holds it awake during a session | Stay awake for the whole application only (AWK); MRDP-006 is not built |

The large difference is the first two rows: a direct path with a video codec. That is a project of its
own and is not in this plan. This plan builds the parts that work with the protocol of today.

## 2. Requirements

- **TRL-001.** An output schema of an MCP tool must allow null for each field that the tool can return as
  null. A test of the catalogue of tools must fail when the meaning of a field says "null" and its type
  does not allow null. Today `anima_link_relay` fails when no move is announced, and `anima_vpn_status`
  fails when the hub cannot read the VPN, because their schemas do not allow null.
- **TRL-002.** The list of the devices of the link (`linkDevices`, the device page and `anima link`) must
  give the name of the relay of a relayed device, from the relay map that the hub uses, and not only the
  code of its region. When the hub does not know the name, it gives the code.
- **TRL-003.** When the device link opens a local stream to a display port (5900, 3389 or the bundled RDP
  host), it must wake the display of its computer and keep the computer and the display awake until the
  last such stream closes. It uses fixed commands: on macOS it declares user activity and holds an
  assertion against idle sleep of the display and of the system; on Linux it holds a `systemd-inhibit`
  lock of idle and sleep, and on Hyprland it turns the monitors on. A failed wake goes to the log of the
  link and does not stop the stream. The owner can turn this off when the device link starts.
- **TRL-004.** The hub must be able to ask a device of the link to send a Wake-on-LAN packet for a
  different device on the same local network. The hub writes the request through its dial socket; the
  hub link sends it on the reverse stream of the chosen device (HMD-048); the device link sends the packet
  to the broadcast address of each physical IPv4 interface of its computer and answers. It never sends
  through a tunnel, a VPN, a bridge, a Docker or a link-local interface, or to 100.64.0.0/10 or
  198.18.0.0/15. An older device link ignores the request; the hub then waits for its limit and tells the
  operator that no device sent the packet. To choose the device, the hub takes an online device of the
  link, not the target, whose interfaces (RA-075) share an IPv4 network with the last interfaces that the
  target reported. If no device qualifies, the hub uses the site wake relay of RA-031 as today.
- **TRL-005.** Before and during a remote display session whose path is relayed (the link of the device,
  the link of the client, or the VPN), the tab must show one notice with fixed text: the session goes
  through a relay and can be slow, the name of the relay, and what to check: a different VPN or proxy
  program that takes 100.64.0.0/10 or the UDP traffic of the link, a firewall that blocks UDP, a network
  with no IPv6, and two computers behind strict NAT. The person can close the notice for that session.
- **TRL-006.** While a remote session opens, the tab must say, after 4 s, which stage it waits for:
  connecting to the hub, waking the computer, reaching the computer, or waiting for the first picture.
  When no picture comes in 15 s after the gateway is ready, the tab must offer Reconnect and, on Anima's
  gateway, the Low preset of RA-069.
- **TRL-007.** The client must send a mouse move only when its tunnel has no bytes that wait to go out.
  Otherwise it keeps only the newest position and sends it when the queue is empty. A change of a button
  or of the wheel, and each key, always go, in order, after the newest position.
- **TRL-008.** When the desktop application opens a display session to the device that it runs on, the
  tab must say that the session shows its own screen, in a mirror with no end, and ask before it connects.
- **TRL-009.** A session with a problem (its end panel, or the line of RA-067 that names a slow part) must
  have "Copy details". It copies a fixed text: the version of the client, the protocol, the kind of
  gateway, the path and the name of the relay, the numbers of RA-067, the reason of the end and the time.
  It never copies an address, a key, a token or content of the session (LOG-007).
- **TRL-010.** A relay of Anima.ing (`derper`) must start with a send queue of 1024 packets for each
  client (`TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH=1024`). The spike measured 1.6 to 2 times the speed
  of the default of 32 ([spike-link.md](one-click/spike-link.md)). The queue of the library on each
  device stays 32: no setting changes it. The setup of an own relay
  ([setup/link.md](../procedures/setup/link.md) Section 9) must say the same.
- **TRL-011.** The setup of the VPN ([setup/vpn.md](../procedures/setup/vpn.md)) must tell the operator to
  keep Tailscale connected before a person signs in on Windows (unattended mode), because a computer that
  is not on the VPN at its sign-in window cannot be reached.

### 2.1 From the review of TRL-T8

The review of TRL-T8 read TailRemote a second time (each folder, and each of the 95 commits of its
history), and read the work of TRL-T1 to TRL-T7. R-911 orders these items: the operator asked to find what
is missing and to build it before the merge into `dev`.

- **TRL-012.** When Anima's gateway shows a smaller picture of the device, a pointer on an edge pixel of
  the picture must be on the edge pixel of the device. Today the gateway takes the device pixel under the
  middle of the client pixel, so on a picture of half the size or less the top-left pixel of the device
  cannot be reached: no hot corner and no top edge.
- **TRL-013.** The bundled RDP host of macOS must keep the flags that macOS gives a key of its own (numeric
  pad, Help and Fn: the arrows, Home, End, Page Up, Page Down, Forward Delete, the function keys and the
  keypad) and add the modifiers to them. Today it replaces them, and Control+Arrow does not move between
  Spaces. A move of the pointer at the left, the right or the bottom edge of the display must push 4 points
  outward, as a mouse does, so that an auto-hidden Dock appears.
- **TRL-014.** The device link must keep, for each port, the reason of the last local connection that
  failed (a fixed code such as refused, timeout or not permitted) and its time, and show them in
  `anima-link status`. It never keeps an address or content (LOG-007). Today a refused port and a port
  that does not answer look the same.
- **TRL-015.** The pane of a session must stop the default action of the browser for the side buttons of
  the mouse (back and forward; the buttons 3 and 4 of the browser), so that the web view does not leave the session. RA-071 sends them to the
  device later.
- **TRL-016.** When an input method of the operator (for example Japanese, Chinese or Korean) is on, a key
  must still reach the device. guacamole-common-js ignores each key-down with the key code 229; the client
  sends the key of the physical position (`code`) in its place.
- **TRL-017.** When the last copied text came from the device and the clipboard of the operator still
  holds that text, a paste must send only the keys of the paste, and must not write the text to the
  device first. Then text with formatting that was copied on the device keeps its formatting there.
- **TRL-018.** The client must ask for a display of at least 640 × 600 pixels, with the shape of the pane,
  when the pane is smaller. A very small window then does not make a desktop that cannot be used.
- **TRL-019.** When a second tab or window opens the same display session, the first one must stop,
  show "Open in a different window", and not connect again by itself (RA-060).
- **TRL-020.** The notice "connection unstable" of RA-070 must show at most once in a session. When the
  session already uses the Low preset of RA-069, the notice must not offer Low again: it tells the
  operator to check the path (and on a relayed path it points at the notice of TRL-005).
- **TRL-021.** The test of RA-076 on a slow link must have these profiles, seeded so that each run is the
  same: a round trip of 240 ms; a band of 20, then 2, then 10 Mbit/s, with the count of the frozen
  intervals in each part; and short stalls of 60 to 120 ms every 0.55 to 2.8 s with one blackout of 3 s,
  after which the picture must come back.
- **TRL-022.** Each test that calls an MCP tool must check the structured content against the output
  schema that the tool lists, as a client does. A page cursor (`nextCursor`) always allows null, because
  the last page has none.
- **TRL-023.** When a VNC server offers continuous updates (rfbproto, the pseudo-encodings
  ContinuousUpdates and Fence), Anima's gateway must turn them on for the whole screen once, answer each
  fence that asks for an answer, and ask for the whole screen and the new area after each new size. If
  the server stops them, the gateway must ask after each update again, as before, and not turn them on
  again. It does not ask Apple's server for them. Today the gateway asks for the next update only when
  the last one has come, so it gets at most one update in each round trip: the lab of RA-076 measured
  TigerVNC at 15.4 frames each second on a round trip of 80 ms and 7.1 at 240 ms
  ([gateway-lab.md](../research/gateway-lab.md) Section 6.5).
- **TRL-024.** When a VNC server sends the same new screen size twice in one update, as TigerVNC 1.12
  and 1.15 do after a change of size inside the desktop, Anima's gateway must take it as one change.
  Today it ends the session (515). A second size that is different still ends the session.

## 3. Tasks

| Task | Work | Done when | State |
| --- | --- | --- | --- |
| TRL-T1 | TRL-001 in `crates/anima-cli` and the thanks in [CREDITS.md](../../CREDITS.md) | The test of the catalogue fails on the two tools before the change and passes after it | Not started |
| TRL-T2 | The link: LNK-017, LNK-019 (the link, the hub, `/metrics`, the device row, the command and the MCP tool), TRL-002, TRL-003 and the link part of TRL-004 | Go tests of `link/` and hub tests; an HT entry for a real sleep and a real wake | Not started |
| TRL-T3 | Wake: RA-075 (the push of the daemon, the hub, the device page) and the hub part of TRL-004 | Daemon and hub tests; an HT entry for a real wake through a link device | Not started |
| TRL-T4 | Session quality: RA-067 with CMD-043 and MCP-057, RA-069, the notice "connection unstable" of RA-070, and TRL-005 | Gateway, hub, command and client tests; an HT entry for a session on a relayed path | Not started |
| TRL-T5 | The client of a session: RA-054, RA-060, TRL-006, TRL-007, TRL-008 and TRL-009 | Client tests of the back-off, of the triggers, of the stages and of the queue of mouse moves | Not started |
| TRL-T6 | RA-076: the CI job against real servers and the test on a slow link | The workflow runs the gateway against the servers of RA-076 and the slow link | Not started |
| TRL-T7 | TRL-010 and TRL-011 in the setup procedures | The documents gate | Not started |
| TRL-T8 | A review of the whole work against TailRemote: what is missing, and its build before the merge into `dev` | The review is written in this plan, Section 4, and each item that it finds is built or has a row | Not started |

RA-076 is built before RA-075 (design specification). TRL-T6 and TRL-T3 merge together, or TRL-T6 first.

## 4. Review

Written by TRL-T8.

## 5. Open decisions

| ID | Question | State |
| --- | --- | --- |
| OD-TRL1 | The changes of the contracts K1, K2, K4 and K8 and of the requests of the link that the tasks need: R-911 permits them (CON-001). Each detail that a task chooses itself goes to the operator as a question before its merge into `dev`. | Open until the review of TRL-T8 |
| OD-TRL2 | The relay of the VPN is the relay that Headscale 0.29.7 holds (`deploy/headscale/config/config.yaml`, `derp.server`). It uses the same code of Tailscale (v1.104.4, `derp/derpserver`), which reads `TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH`, so its queue for each client is also 32 packets. `deploy/headscale/compose.yaml` has no `environment:` on purpose: the reviewed `config.yaml` is the only source of settings, and a test holds that. Add one variable, `TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH=1024`, with a test that permits only it? A change of the VPS also needs a yes of the operator (VPS-005). | Open |
