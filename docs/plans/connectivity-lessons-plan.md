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
Version: 2. Date: 2026-12-20 (TRL-T11 adds TRL-025 to TRL-042).
Status: the header of this document holds the state (PLN-020).
Map: [work-plan.md](../work-plan.md). It serves Section 4, row 4.1 (finish the device manager: the
remote-access functions), and row 4.16 (one-click install: the link). This plan owns TRL-001 to TRL-042 and the tasks TRL-T1 to TRL-T11.
It builds requirements that other documents own and does not copy them: RA-054, RA-060, RA-067, RA-069,
RA-070 (the notice "connection unstable" only), RA-075 and RA-076 of
[design-spec.md](../spec/design-spec.md) Section 6.3; LNK-017 and LNK-019 of
[one-click-plan.md](one-click/one-click-plan.md); CMD-043 and MCP-057 of [cli-mcp-plan.md](cli-mcp-plan.md).
Identifiers: TRL-001 to TRL-042, approved (R-911; TRL-012 to TRL-024 from the review that R-911 orders; TRL-025 to
TRL-042 from the third read, TRL-T11, with the details that R-919 lets the session choose). Tasks TRL-T1 to TRL-T8 (R-911), TRL-T9 and TRL-T10 (R-919), TRL-T11 (R-911).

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
own and is not in this plan: [direct-sessions-plan.md](direct-sessions-plan.md) builds it. This plan builds the parts that work with the protocol of today.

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
  program that takes the addresses of the network that carries the path (the link: `fd41:4e49:4d41::/48`;
  the VPN: 100.64.0.0/10 and `fd7a:115c:a1e0::/48`; all three when the network is not known) or the UDP
  traffic of the link, a firewall that blocks UDP, a network with no IPv6, and two computers behind strict
  NAT. The person can close the notice for that session. The notice is a toast at the bottom right (operator, in
  chat, 2026-12-30), so it never covers the bar of the session.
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

The review of TRL-T8 read TailRemote a second time (each folder at `ad11d54` and the 95 commits of a
shallow clone; TRL-T11 read the 371 other commits), and read the work of TRL-T1 to TRL-T7. R-911 orders these items: the operator asked to find what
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
- **TRL-020.** The notice "connection unstable" of RA-070 must show at most once in a session. It is a toast, as the notice of TRL-005. When the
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

### 2.2 From the third read (TRL-T11)

TRL-T11 read the 371 commits of TailRemote that the review of TRL-T8 did not read (Section 4.1). R-911 orders these
items, and R-919 lets the session choose their details. Each item names the commits of TailRemote that it comes from.

- **TRL-025.** The hub must turn off the delay of small segments (`TCP_NODELAY`) on each TCP connection that it
  accepts, before TLS, and on each connection that the loopback port of a session to a device of the link carries,
  as it does on its connection to guacd. Then the small end of a frame of the display tunnel does not wait one round
  trip for the acknowledgement of the frame. TailRemote: `db7af78`.
- **TRL-026.** When a step of `anima-link unit install` or `unit remove` fails, the error must name the program and
  its exit status (for example "launchctl bootstrap failed with exit status 5"). It does not keep the output of the
  program (LOG-007). TailRemote: `a8e96be`.
- **TRL-027.** The desktop application must also find the Tailscale program at
  `/Applications/Tailscale.localized/Tailscale.app/Contents/MacOS/Tailscale`. TailRemote: `335386f`, `6c41c38`.
- **TRL-028.** When the device of a file session runs Windows, the hub must refuse an upload whose name Windows
  changes or refuses: CON, PRN, AUX, NUL, COM1 to COM9, LPT1 to LPT9 and COM and LPT with ¹, ² or ³ (in any case, also
  with an extension), a name that ends in a dot or a space, and a name with a colon, `< > " | ? *` or a control
  character. It refuses with the reason `NAME_NOT_ALLOWED` of K4 Section 9, and the client says "Windows does not
  allow this name." Today Windows makes `nul.txt` a device and removes a dot at the end, so the file is not where the
  operator put it. The files tunnel has no new folder and no rename. TailRemote: `5f0d5f0`.
- **TRL-029.** A dead key (the accent key of a German or a US-International layout, Option+E on a Mac) must reach
  the device as the character that it composes. A key-down with the key code 229 and the key "Dead" sends nothing.
  The next key-down that is not a modifier, if it has the key code 229 and one printable character as its key, sends
  that character. Each other key-down with 229 keeps TRL-016, because WebKit also gives a character of an input method
  (Korean) with 229, and the input method of the device needs the physical key. Today the
  client sends the US sign of the physical key: "=" for the German accent key, "e" for Option+E. TailRemote:
  `24f7e0c`, `05239f0`.
- **TRL-030.** When the browser says that a mouse button is up (the `buttons` of a pointer event) and the client sent
  it as down, the client must send its release. When the pane loses the focus while a button is down, the client
  sends a release of each button that is down. Today a release outside the window leaves the button down on the device, and
  the next move drags. TailRemote: `1d81371`, `4e04932`.
- **TRL-031.** After the operator sends the copy or the cut shortcut to the device, the client must take the device
  as the owner of the clipboard until the pane loses the focus or the tab goes to the back. While the device owns
  it, a paste sends only the keys of the paste, as TRL-017 does. Then a copy of a picture or of files on the device
  is not lost at the next paste: the gateway sends no clipboard instruction for a copy that is not text. The copy
  shortcuts are Ctrl+C, Ctrl+X, Ctrl+Insert and Shift+Delete with no other modifier (Ctrl+Shift+C of a terminal does
  not count). Command+C to a Mac over VNC counts only after RA-065, because today Command stays on this computer.
  TailRemote:
  `244db38`, `ab7884d`, `161cce7`.
- **TRL-032.** A VNC picture that is not made smaller must cover a whole number of device pixels for each pixel of
  the device: its scale is the ratio of device pixels rounded to a whole number (at least 1), divided by that ratio,
  and it starts on a whole device pixel. When that picture does not fit in the pane, the client fits it as before.
  At a ratio of 1.25 the picture is 20 % smaller than before, and at 1.5 it is 33 % larger when it fits. Today at a
  ratio of 1.25 or 1.5 the browser resamples the picture, and text is soft. TailRemote: `2fc9857`,
  `39ec632`.
- **TRL-033.** In the desktop application on macOS and Linux, the check of TRL-008 must also find this computer by an
  address of one of its network interfaces that is up and, on a local hub, by a loopback address or `localhost`. It compares an IPv4-mapped IPv6 address as IPv4.
  Today a device that was added by the LAN address of this computer opens the mirror with no question. TailRemote:
  `8dac2b7`, `cbdcbff`.
- **TRL-034.** The bundled RDP host of macOS must count clicks: a press of the same button within 0.5 s and within 5
  points of the last press is the next click, up to 3, and the host writes that count in the press and in its
  release. macOS does not count the clicks of an event that a program posts, so today a double click does not open a
  file. TailRemote: `af5c1d8`.
- **TRL-035.** The bundled RDP host of macOS must send the buttons X1 and X2 of RDP as the other mouse buttons 3 and 4
  of macOS (press, release and drag), and release them at the end of the session. The gateway sends them after
  RA-071. TailRemote: `5498d58`.
- **TRL-036.** On Windows, the device link must take the kind of an interface from Windows (the hardware flag and
  the type of the interface row). A virtual adapter is usable only when it carries the IPv4 default route. The names
  stay as the fallback when Windows does not answer. Today a host-only network of VirtualBox or VMware, ZeroTier and
  a TAP adapter get Wake-on-LAN packets, and the external switch of Hyper-V, which carries the LAN, gets none.
  TailRemote: `c787aa9`.
- **TRL-037.** On Linux and Windows, the device link must close a connection to its local port (`-listen`) that comes
  from a process of a different user of the computer, before it opens a stream to the hub, and count these refusals in
  `anima-link status` with no address (LOG-007). Today a different user of the computer can take the 64 places of
  the device on the hub, or lock the sign-in from that computer for 15 minutes. TailRemote: `59b7f49`, `0050ff6`,
  `36641f5`.
- **TRL-038.** On Linux, the loopback port that the hub opens for a session to a device of the link must carry only
  a connection from a process of the user of the hub. Today a different user of the hub computer can reach the sign-in
  of the device during a session (SF-457 covers only the hosted pool). TailRemote: `36641f5`, `0867034`, `f41ebc5`.
- **TRL-039.** When the client cannot write the text that the device copied to the clipboard of the operator (WebKit
  can refuse a write that does not come from a click or a key), it must keep the text and offer Copy, which writes
  it in the click. TailRemote: `79c794a`.
- **TRL-040.** On Windows, while a display stream is open, the device link must keep the computer and the display
  awake (`SetThreadExecutionState`), as TRL-003 does on macOS and Linux. The link runs in the session of the person
  (HMD-058), not in session 0, so it needs no helper. TailRemote: `5d78f72`, `c5b8281`.
- **TRL-041.** The files panel of a session must show a name with its Unicode direction controls removed and keep the
  name apart from the text around it, so that "a", U+202E, "txt.exe" does not show as a text file. Each action still
  uses the real name. A download already removes them (`saveName`). TailRemote: `f36c3ac`.
- **TRL-042.** The repository must have `SECURITY.md`: the private way to report a vulnerability, what each part of
  Anima trusts, and what is safe to put in a public report. TailRemote: `c5b8281`, `d138a14`, `6c41c38`.

RA-054 and RA-060 change too (R-919): the automatic reconnect tries for 120 s after the drop, not 10 times, because
a restart of Windows or macOS takes longer than the 35 s of 10 fast failures. The time while a try waits for the
network, for the tab or for the link of a phone does not count. TailRemote: `54aad1b`.

## 3. Tasks

| Task | Work | Done when | State |
| --- | --- | --- | --- |
| TRL-T1 | TRL-001 in `crates/anima-cli` and the thanks in [CREDITS.md](../../CREDITS.md) | The test of the catalogue fails on the two tools before the change and passes after it | Done: `14d68d583`, `702b25dc6` and `19d6c4406` (TRL-001, TRL-022); the thanks in `e1bcaa08d` |
| TRL-T2 | The link: LNK-017, LNK-019 (the link, the hub, `/metrics`, the device row, the command and the MCP tool), TRL-002, TRL-003 and the link part of TRL-004 | Go tests of `link/` and hub tests; an HT entry for a real sleep and a real wake | Built in `7a1f546c8` to `196168d3b` (merge `290cf0ffc`) and `08e78a4ee`. Waits for HT-500, HT-483, HT-502 and HT-486 |
| TRL-T3 | Wake: RA-075 (the push of the daemon, the hub, the device page) and the hub part of TRL-004 | Daemon and hub tests; an HT entry for a real wake through a link device | Built in `d07a77013` to `d33574429` (merge `c92c4044d`). Waits for HT-487, HT-496 and HT-495 |
| TRL-T4 | Session quality: RA-067 with CMD-043 and MCP-057, RA-069, the notice "connection unstable" of RA-070, and TRL-005 | Gateway, hub, command and client tests; an HT entry for a session on a relayed path | Built in `dcde55e93` to `fc1509a0b` (merge `26a769b71`). Waits for HT-497, HT-501 and HT-493 |
| TRL-T5 | The client of a session: RA-054, RA-060, TRL-006, TRL-007, TRL-008 and TRL-009 | Client tests of the back-off, of the triggers, of the stages and of the queue of mouse moves | Built in `be9b8dcdf` to `459aa141a` (merge `db2f948c5`). Waits for HT-489, HT-498, HT-491, HT-492, HT-481, HT-499, HT-485, HT-482, HT-494 and HT-490 |
| TRL-T6 | RA-076: the CI job against real servers and the test on a slow link | The workflow runs the gateway against the servers of RA-076 and the slow link | Built in `fee20d7a3` to `407335022` (merge `605e2f2dc`). The lab ran on a computer of the operator: each test passes after `0d93b01d4` and `562527be2` ([gateway-lab.md](../research/gateway-lab.md)). Waits for HT-484, the run on GitHub |
| TRL-T7 | TRL-010 and TRL-011 in the setup procedures | The documents gate | Done: `4b76c144c` |
| TRL-T8 | A review of the whole work against TailRemote: what is missing, and its build before the merge into `dev` | The review is written in this plan, Section 4, and each item that it finds is built or has a row | Built: Section 4, in `9dbd42f7d`, `10db20c03`, `0d93b01d4`, `53890b2d2`, `562527be2` and the commit of this text. Waits for HT-488 |
| TRL-T9 | RA-061: the relay of the hub records the keys and the buttons that are down and releases them before each close of the gateway connection; the client sends the state of the modifiers again after a reconnect and after the tab goes to the back (R-919) | Hub tests of the record and of the releases on the wire, before the client's `disconnect` and after a drop; a client test of the modifiers after a reconnect | Built in the commit of this text. Waits for HT-503 |
| TRL-T10 | OD-TRL2: the queue of the relay of the VPN for each client, `TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH=1024` in `deploy/headscale/compose.yaml` (R-919) | The tests of `deploy/headscale` permit only this one variable | Built in `3117fefc0`. On the VPS since 2026-12-19: the operator said yes in chat (VPS-005) and ran the install; Headscale is healthy with the variable (HT-504 steps 1 and 2). Waits for step 3 of HT-504 |
| TRL-T11 | A third read of TailRemote: the 371 commits that the review of TRL-T8 did not read, because its clone held only 95 of the 466 commits (the history has two merges of a line of releases). Each lesson is built, or gets a row or a line of [deferred.md](../deferred.md) (R-911; the operator said yes in chat, 2026-12-20) | Section 4 lists each range that was read, each finding and what was done with it | Built: Section 4.1 and the commit of this text. Waits for HT-510, HT-508, HT-511, HT-512, HT-509, HT-513, HT-488 and HT-498 |

RA-076 is built before RA-075 (design specification). TRL-T6 and TRL-T3 merge together, or TRL-T6 first.

## 4. Review

Written by TRL-T8, 2026-12-18.

The review did three things:

1. It read TailRemote a second time: each folder at `ad11d54`, and the 95 commits of a shallow clone. It found 18
   ideas. Ten became TRL-012 to TRL-021 (Section 2.1) and are built. Five wait as lines of
   [deferred.md](../deferred.md), area 6, "Connection lessons from TailRemote". The broadcast to
   255.255.255.255 is in TRL-004, and the IPv6 range of the VPN is in TRL-005. One idea is not taken: a
   watch for a frozen picture. A screen that does not change sends no frames, so no frame is not a fault,
   and the receive limit of the tunnel (15 s) already ends a dead tunnel.
2. It read the work of TRL-T1 to TRL-T7 against the requirements that they build.
3. It ran the lab of RA-076 on a computer of the operator, against real xrdp, TigerVNC 1.12 and 1.15,
   x11vnc and wayvnc ([gateway-lab.md](../research/gateway-lab.md)).

| Finding | What was done |
| --- | --- |
| No test checked the answer of an MCP tool against its output schema. With the check, 13 tools gave a null page cursor that their schema did not allow, and 5 fields of 2 tools had the same fault | TRL-022, `702b25dc6` |
| A pointer on the edge of a smaller picture did not reach the edge of the device | TRL-012, `9dbd42f7d` |
| The bundled RDP host of macOS dropped the flags of the keys of their own, and did not push the pointer at an edge | TRL-013, `9dbd42f7d`, HT-488 |
| TigerVNC 1.12 and 1.15 send the same new size twice after a change inside the desktop, and the gateway ended the session (515) | TRL-024, `0d93b01d4`. The two lab tests that failed now pass |
| The gateway got at most one VNC update in each round trip: TigerVNC gave 7.1 frames each second at 240 ms | TRL-023, `562527be2`: 22.1 frames each second at 240 ms and 18.9 at 320 ms, and the same time from a key to its frame ([gateway-lab.md](../research/gateway-lab.md) Section 6.5) |
| The RDP test device sent its clipboard reply on the channel after the I/O channel. The client orders its channels by type ID, which changes from build to build, so one gateway test failed on some computers | `53890b2d2` |
| After a close, xrdp and x11vnc keep a key down; x11vnc shows the screen of the person at the computer. A second session releases it on each server, so the reconnect of RA-060 clears it, but a session that ends for good does not | RA-061 owns the release (R-635). Built as TRL-T9 after OD-TRL3 (R-919); K4 Sections 4 and 5 |
| With VNC, "€" becomes "?", and wayvnc and x11vnc put the Latin-1 byte of "ü" on the clipboard as it is | RA-062 owns it (R-562); this plan does not build it |
| The tasks did not build: the round trip to a device of the link, the display wake of Windows, the wake route in the opening stages, a Quality button on the phone, a client setting for the preset, a change of the RDP effects during a session, the new flags in `anima-link unit install`, and a lab with no network, with NLA and with a slow link between the hub and the gateway | Nine lines in [deferred.md](../deferred.md), area 6 |
| The reconnect of RA-054 tried each CONFLICT of `startSession` again, and a CONFLICT also says that no certificate or host key is accepted, so the question of trust came about 34 seconds late | R-917: the hub gives the session limit `extensions.reason` `SESSION_LIMIT` (K4 Section 1), and the client tries again only for it |
| The keyboard of Guacamole 1.5.5 keeps its record of the modifiers after `reset`, so after a reconnect or a tab that went to the back, Shift and a key that are down sent the key without Shift | TRL-T9: the pane gives the keyboard a new record of the modifiers when it unbinds (R-919) |
| The tasks chose details of the contracts and of the behaviour themselves | The operator approved them as built (R-917, OD-TRL1) |

### 4.1 The third read (TRL-T11)

Written by TRL-T11, 2026-12-20. The history of TailRemote on `main` has 466 commits, from v1.0.0 (`17841fc`,
2026-12-06) to v2.3.2 (`38c2dde`, 2026-12-19). The clone of TRL-T8 was shallow: it held the 95 commits of a line of
releases up to `ad11d54`, which two merges (`eaa6c5c` and `8366622`) join to `main`. TRL-T11 read the other 371
commits, each once, in five parts in the order of the history:

| Part | Commits | New | Covered | Not applicable |
| --- | --- | --- | --- | --- |
| 1 | 75, `17841fc` to `d915cbd` | 3 | 7 | 3 |
| 2 | 74, `8f34454` to `38b6ceb` | 2 | 8 | 2 |
| 3 | 74, `442ff4d` to `62e97f8` | 6 | 4 | 3 |
| 4 | 74, `17afc2c` to `73a1ba4` | 5 | 5 | 3 |
| 5 | 74, `be26fb4` to `38c2dde` | 4 | 9 | 4 |

The other commits change only documents, the brand, the WebRTC stack and the encoders of TailRemote, its packages,
its tests, or code with no change of behaviour.

| Finding | What was done |
| --- | --- |
| A copy of a picture or of files on the device was lost at the next paste | TRL-031; a line of [deferred.md](../deferred.md) for a copy from a menu |
| The reconnect stopped after 10 fast failures, about 35 s, before a restart of Windows or macOS ends | RA-054 and RA-060 changed: 120 s of tries (R-919) |
| An upload to Windows could get a name that Windows changes (`nul.txt`, a dot at the end) | TRL-028, with the reason `NAME_NOT_ALLOWED` in K4 Section 9 (R-919) |
| The bundled RDP host of macOS gave no click count, so a double click did nothing | TRL-034, HT-488 |
| A dead key went to the device as the US sign of its physical key | TRL-029 |
| On Windows the link took the kind of an interface from its name only | TRL-036; a line of [deferred.md](../deferred.md) for the interfaces of the daemon of Windows |
| The write of a copy of the device to the clipboard does not come from a gesture, and WebKit can refuse it | TRL-039 |
| The own-screen check did not find this computer by its LAN address or by loopback | TRL-033 |
| The bundled RDP host of macOS dropped the side buttons | TRL-035 |
| A VNC picture at a ratio of 1.25 or 1.5 was resampled | TRL-032 |
| The bundled RDP host of macOS captures at most 10 frames each second | A line of [deferred.md](../deferred.md): measure first |
| A different user of the computer could use the local port of the link | TRL-037 on Linux and Windows; a line of [deferred.md](../deferred.md) for macOS |
| The hub left Nagle on for its clients | TRL-025 |
| A release of a mouse button outside the window left the button down | TRL-030 |
| The timer of Windows can make the pace of the frames of the gateway coarse | A line of [deferred.md](../deferred.md): measure first |
| A failed step of `anima-link unit install` gave no exit status | TRL-026 |
| A different user of the hub computer could use the loopback port of a session | TRL-038 on Linux (SF-457 covers the hosted pool); a line of [deferred.md](../deferred.md) for Windows and macOS |
| Anima had no `SECURITY.md` and no private way to report a vulnerability | TRL-042; OD-TRL4 |
| The line of [deferred.md](../deferred.md) about the display wake of Windows named a wrong cause: the link runs in the session of the person, not in session 0 | TRL-040; the line is closed; [setup/link.md](../procedures/setup/link.md) Section 8 says that the link runs only while the person is signed in |
| The desktop application did not find Tailscale at `/Applications/Tailscale.localized/` | TRL-027 |
| The files panel showed a name with direction controls as it is (covered for a download by `saveName`) | TRL-041 |
| Text that is sharp again after motion (RA-068, not built): TailRemote is sharp within about 630 ms | Covered by RA-068; its task can measure a wait of 1 s in place of 5 s |
| A capture of macOS that survives a wake and a change of the displays | Covered by MRDP-006; the details are in the row of MRDP-T3 |
| The scancodes of the US keyboard on a device with a different layout | Covered by RA-064; the comment at the top of `crates/anima-gateway/src/rdp/keys.rs` said that text is right for each layout, and now says what goes wrong |
| The list for a privileged helper and the markers of a password manager on the clipboard | Not applicable today; two lines of [deferred.md](../deferred.md) |

## 5. Open decisions

| ID | Question | State |
| --- | --- | --- |
| OD-TRL1 | The changes of the contracts K1, K2, K4 and K8 and of the requests of the link that the tasks need: R-911 permits them (CON-001). Each detail that a task chooses itself goes to the operator as a question before its merge into `dev`. | Decided (R-917, 2026-12-19): A. The operator answered "a": the details as built, and the session limit gets the reason `SESSION_LIMIT` |
| OD-TRL2 | The relay of the VPN is the relay that Headscale 0.29.7 holds (`deploy/headscale/config/config.yaml`, `derp.server`). It uses the same code of Tailscale (v1.104.4, `derp/derpserver`), which reads `TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH`, so its queue for each client is also 32 packets. `deploy/headscale/compose.yaml` has no `environment:` on purpose: the reviewed `config.yaml` is the only source of settings, and a test holds that. Add one variable, `TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH=1024`, with a test that permits only it? A change of the VPS also needs a yes of the operator (VPS-005). | Decided (R-919, 2026-12-19): yes, as TRL-T10. The operator answered "just build it all out", and said yes in chat to the change of the VPS (VPS-005) |
| OD-TRL3 | RA-061 (approved, R-635) says that the hub records each key and button that is down and releases them before it closes its connection to the gateway. The lab of RA-076 shows that xrdp and x11vnc keep a key down after a close. Build it now? It changes K4 Sections 4 and 5 and needs its ruling (CON-001). | Decided (R-919, 2026-12-19): A, as TRL-T9. The operator answered "A" |
| OD-TRL4 | `SECURITY.md` (TRL-042) tells a reporter to use the private vulnerability reporting of GitHub. It is off for `TheArctesian/anima.ing` (read 2026-12-20), so the link gives an error. Turning it on changes the settings of the account on GitHub, which needs the yes of the operator (VPS-005). A: the session turns it on with `gh api -X PUT repos/TheArctesian/anima.ing/private-vulnerability-reporting` after a yes in chat. B: the operator turns it on (Settings, "Code security", "Private vulnerability reporting"). C: keep it off and name a different route in `SECURITY.md`. Recommendation: A. | Decided (R-970, 2026-12-26): A. The operator answered "Yes". It is on since 2026-12-26; GitHub answers `{"enabled":true}` |
