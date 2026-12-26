# K4 — Remote access tunnel

Status: **frozen for Phase 3** (change only through a programme ruling, CON-001). R-062 split SSH onto the terminal tunnel and added Section 8. Phase 2 additions are marked (Phase 2); Section 9 is new. Phase 3 additions are marked (Phase 3); Sections 10 to 12 are new. R-432 approves a change of behaviour in Section 8.6 for holder-backed SSH sessions on enrolled machines; the exact sentences come with tasks TH128 and TH126. R-822 (operator, 2026-12-10, CON-001; R-795) adds Section 14, the container terminal tunnel (HOST-024, task H12); the text is Section 20 of [hosted-applications-stage-2.md](../docs/proposals/hosted-applications-stage-2.md), with the corrections of the separate read of 2026-12-10 ("Read of the contract text (2026-12-10)" in [security-findings.md](../docs/security-findings.md); the addendum to R-822 and R-821) and of the re-read of those corrections ("Re-read of the corrections (2026-12-10)"; the second addendum to R-822: the approval is checked last, and on a hosted hub no automatic reconnect). Nothing of it is built yet. R-911 (operator, 2026-12-18, CON-001) changes the sentence of Section 1 about the wake: the packet goes through a device of the link first (TRL-004, task TRL-T3 of [connectivity-lessons-plan.md](../docs/plans/connectivity-lessons-plan.md)).
 R-936 (operator, 2026-12-24, CON-001) adds Section 8.8, a session that runs one command. R-NEW-sessionvideo adds the picture as video to Sections 2 to 4 (DRS-004). R-NEW-directtunnel adds Section 15, the direct session from device to device (DRS-008).

The remote access stream does not use GraphQL (API-009). The client gets a ticket from the `startSession` mutation (K1), then opens one WebSocket to the hub. Owners: hub side WP-10 (`sessions`), protocol codec WP-08 (`guac-protocol`), client side WP-14; the terminal tunnel WP-18.

There are two tunnels (R-062):

- **SSH** uses the terminal tunnel (Section 8): the hub runs the SSH connection itself and relays terminal bytes; the client draws the terminal with xterm.js (RA-011). No SSH session goes to `guacd`.
- **RDP and VNC** (Phase 2) use the Guacamole tunnel: the hub relays Guacamole protocol instructions between the socket and `guacd` (GW-011). Sections 2 to 4 describe it. From Phase 2 the hub serves `/tunnel` for RDP and VNC, and refuses SSH tickets there (R-062).

Sections 1, 5 and 6 apply to both tunnels. A direct session (Section 15) is the Guacamole tunnel at the shown device in place of the hub.

## 1. Ticket

| Property | Value |
| --- | --- |
| Token | 32 bytes from the OS random source, base64url without padding (43 characters) |
| Storage | The hub keeps only the SHA-256 of the token, in memory, never in the database or a log (LOG-007) |
| Lifetime | 30 seconds from issue (`expiresAt` in the ticket) |
| Use | Single use. The hub removes the token when a tunnel request presents it, valid or not |
| Binding | Operator ID, session ID, client address. A request from another client address is refused. A ticket is valid only on the path its `tunnelPath` names |
| `tunnelPath` | `/terminal` for SSH (Section 8). `/tunnel` for RDP and VNC (Phase 2). `/files` for a files ticket (Phase 2, Section 9). `/container-terminal` for a terminal in a container (Section 14) |

`startContainerTerminal` (Section 14) does its own checks; it gives a ticket with the same token, storage, lifetime and single use.

`startSession` does these steps before it returns the ticket: checks that the device exists and SSH is enabled; checks that a host key is accepted (Section 6); inserts a `sessions.sessions` row with `started_at`; writes an audit entry `session.start`.

(Phase 2) `startSession` checks, per protocol, that the protocol is on. RDP also needs an accepted server certificate unless `security` is `RDP` or `ignoreCertificate` is on (CONFLICT, as for SSH host keys). When the device is Down and has a MAC address, `startSession` sends the packet first and sets `wakeSent`: through a device of the link on the network of the device, else through the wake relay of its site (TRL-004, R-911). Its `wake` says through which device and which way; its `wakeNotSent` says why no packet left. The opening limit is then 120 seconds instead of 8.

(Phase 3) `startSession` adds: when `devices.session_limit` is set and the device has that many live sessions,
it refuses with CONFLICT ("This device has reached its session limit.") and `extensions.reason` `SESSION_LIMIT`.
It counts under a transaction advisory lock on the device, so two starts cannot both pass. File tunnels do not count
(RA-036). The automatic reconnect of the client tries a refused start again only for this reason, because the session
that dropped can still be live; each other CONFLICT of `startSession` has no reason and stops the tries (RA-054,
R-917).

`startSession` accepts `viewOnly: true` for RDP and VNC. The hub binds it to the
ticket and records it in the start audit. SSH refuses this mode. Changing modes
requires a new authorized start and ticket.

`startSession` accepts `command` for SSH (R-936): the hub binds it to the ticket and writes it, redacted, in the
start audit (Section 8.8). It refuses with VALIDATION a command for another protocol, a blank command, one with a NUL
character, and one of more than 4096 bytes.

## 2. Tunnel request (Guacamole, RDP and VNC)

```text
GET /tunnel?token=<token>  HTTP/1.1
Upgrade: websocket
Sec-WebSocket-Protocol: guacamole
```

- The client uses `guacamole-common-js` `Guacamole.WebSocketTunnel(wssBase + "/tunnel")` and calls `client.connect("token=" + token)`. The library appends the connect data as the query string.
- (R-NEW-sessionvideo) A client that decodes video adds `&video=h264` to the connect data (Section 4, "The picture as video"). The hub ignores another value, and the pair in a request with the subprotocol `anima-vnc`. A hub older than R-NEW-sessionvideo ignores the pair.
- The route sits behind `access::permitted_networks_layer` (NET-002). It does not use the bearer token: the ticket is the authentication (SEC-002).
- Refusals happen **before** the upgrade, with HTTP status and no body detail:

  | Case | Status |
  | --- | --- |
  | No token, unknown, used or expired token | 403 |
  | Ticket whose `tunnelPath` is not this path | 403 |
  | Client address differs from the ticket | 403 |
  | Neither the subprotocol `guacamole` nor `anima-vnc` (Section 4, "The passed picture of a Mac") | 400 |
  | Gateway unreachable | 503 (and the session ends with `GATEWAY_ERROR`) |
  | (Phase 2) Protocol off, no accepted certificate, or target refused by the rule or the deny list (P2-004) | 503 (and the session ends with `GATEWAY_ERROR`) |

## 3. Handshake (hub ↔ guacd, GW-010; RDP and VNC)

The SSH table below is historical: it is what the hub sent guacd before R-062, and no SSH session uses it now. Phase 2 replaces it with the RDP and VNC values (spec Section 6.3.2).

The hub, not the client, does the handshake with the `guac-protocol` `Handshake` state machine:

1. `select` with `ssh`.
2. Read `args`. The first arg is the protocol version (`VERSION_1_5_0` or later). The hub answers with `VERSION_1_5_0`, the newest version it implements, not the version guacd sends (R-018).
3. Send `size` (width, height, DPI from `DisplayInput`), `audio` (empty), `video` (empty; `video/h264` when the client asked for video, R-NEW-sessionvideo), `image` (`image/png`, `image/jpeg`, `image/webp`), `timezone` (from `DisplayInput` when it is an IANA zone name, else UTC; sites have no zone in Phase 1, R-032), `name` (operator username).
4. Send `connect` with one value per name in `args`, in the same order. Values come only from the database and the credential store (GW-012). Unknown names get an empty value. The client never supplies `hostname`, `port`, credentials or any path (GW-013).
5. Read `ready`. Its argument is the gateway connection ID. The hub keeps it with the session and never sends it to the client (GW-014).

(Phase 2) RDP and VNC: `select` with `rdp` or `vnc`. `audio` lists `audio/L8` and `audio/L16` when `audioOut` is on, else empty. Values (all others empty, `wol-*` always empty, GW-013):

| Argument | RDP | VNC |
| --- | --- | --- |
| `hostname`, `port` | checked target address, settings port | same |
| `username`, `domain` | settings | `username` when set |
| `password` | `load_password(Rdp)` | `load_password(Vnc)` |
| `security`, `ignore-cert` | `security`: settings; ANY is sent as the TLS mode the hub's certificate read negotiated (`tls`, `nla` or `nla-ext`), so guacd never falls back to standard RDP security when a pin is required (CR-2); `ignore-cert`: settings | — |
| `cert-fingerprints` | the accepted `sha256` fingerprint (D-5) | native gateway: the independently accepted VNC leaf fingerprint, when configured (P3b extension below) |
| `resize-method` | `display-update` or `reconnect` | — |
| `disable-audio`, `enable-audio-input` | not `audioOut`, `microphone` | — |
| `enable-drive`, `drive-path`, `create-drive-path` | `sharedDrive`, `<ANIMA_GUACD_DRIVE_ROOT>/<device_id>`, `true` (RA-021) | — |
| `disable-download`, `disable-upload` | not `download`, not `upload` | — |
| `disable-copy`, `disable-paste` | not `copy`, not `paste` (RA-033) | same |
| `quality-preset` | (R-911, RA-069) the device's preset in lower case: `low`, `balanced`, `sharp` or `lossless`. Only Anima's gateway lists it; it reads empty as `balanced` | same |
| `force-lossless` | (R-911, RA-069) `true` for LOSSLESS | same |
| `enable-wallpaper`, `enable-theming`, `enable-font-smoothing`, `enable-full-window-drag`, `enable-desktop-composition`, `enable-menu-animations` | (R-911, RA-069) SHARP: `enable-font-smoothing`, `enable-theming` and `enable-desktop-composition`; LOSSLESS: each; LOW and BALANCED: none. Anima's gateway takes the same effects from `quality-preset` | — |
| `color-depth`, `dpi` | (R-911, RA-069) LOW: `16` and `96`, the HiDPI switch off: the device draws at 100 % and not at the DPI of `size`; else empty | — |

Before the handshake, for RDP with TLS or NLA, the hub reads the server certificate itself (X.224 request, then TLS) and compares its SHA-256 with the accepted one. A difference ends the session with `error` `"Certificate changed"` `0x0303`, close 4003, `SERVER_CERTIFICATE_MISMATCH`, an Error event, and the warning modal. `testConnection` with `protocol: RDP` reads it the same way; only `acceptServerCertificate` records it.

Phase 1 SSH argument values:

| Argument | Value |
| --- | --- |
| `hostname`, `port`, `username` | From `devices.devices` and `devices.ssh_settings` |
| `password` or `private-key` + `passphrase` | From `credentials::load_ssh` |
| `host-key` | From `trust.host_keys` (`sessions.host_keys` before Phase 3; SEC-006, CR-11). Empty only before the first accepted connection |
| `color-scheme` | Name forwarded to guacd when the client sends it; the hub builds no value, and the SSH terminal takes its Nord theme from the CSS tokens (RA-010) |
| `font-name`, `font-size` | `OpenDyslexicM Nerd Font Mono`, `12` (RA-011) |
| `scrollback` | `5000` |
| `terminal-type` | `xterm-256color` |
| `server-alive-interval` | `30` |
| `enable-sftp`, `recording-path`, `typescript-path` | Empty (Phase 1) |

(Phase 3) guacd's own recording stays off: `recording-path`, `recording-name`, `create-recording-path`,
`typescript-path` and `recording-include-keys` are always empty (GW-013, RA-008).

### Native VNC certificate transport (AnimaOS P3b)

The native gateway advertises `cert-fingerprints` for VNC in the same `sha256:AA:BB:…` encoding as RDP. A nonempty value requires VeNCrypt 0.2 X509Plain (subtype 262). It never falls back to VNC password, anonymous TLS or unencrypted Plain. The gateway completes TLS, verifies the leaf fingerprint and only then prompts for or sends Plain credentials. The encrypted connection carries subsequent framebuffer and input traffic. An empty value retains existing legacy VNC selection and does not enable VeNCrypt; malformed fingerprints are refused.

The pin must come from independently accepted VNC trust for this device and endpoint; an RDP certificate is not a VNC pin. The browser cannot supply it. The hub now discovers VNC X509Plain certificates without account bytes, keeps VNC observations separate even at the same endpoint, and stores explicit `acceptVncServerCertificate` approvals independently of RDP. `VncSettings.serverCertificate` returns that approval. `anima device trust accept-certificate --protocol vnc` selects this mutation; the default remains RDP. Session preflight, argument projection and graphical-client integration remain pending. Do not advertise enrolled AnimaOS VNC readiness from this gateway change alone.

## 4. Relay (Guacamole, RDP and VNC)

After `ready`, the hub sends to the client, in this order:

1. The internal instruction `0.,36.<tunnel-uuid>;` (empty opcode, one arg: a new UUID). `guacamole-common-js` needs it to mark the tunnel open. The UUID is not the gateway connection ID.
2. Every gateway instruction, unchanged except that characters outside the Basic Multilingual Plane become U+FFFD (lengths then agree in code points and UTF-16 units, R-046), as one WebSocket text message per complete instruction (the `Decoder` gives complete instructions only), except `error`: the hub relays its status code with the fixed text `"Aborted. See logs."`, so no gateway error detail reaches the client (GW-014, LOG-007, R-035).

From the client, the hub:

- answers the internal instruction `0.,4.ping,<n>.<ts>;` with the same instruction, and does not forward it;
- forwards only allow-listed instructions (R-035), each with at least the argument count guacd's handler reads: `key` (2), `mouse` (3), `touch` (7), `size` (2–3), `clipboard` (2), `blob` (2), `end` (1), `ack` (3), `sync` (1), `nop`, `disconnect`, `argv` (3);
  - records, from each `key` and `mouse` that it forwards, the keys that are down (at most 64) and the buttons that are down with the last place of the pointer (RA-061, R-919). It drops a `key` or a `mouse` that the record cannot hold, and the session stays: a value that is not a plain decimal number, a key state that is not 0 or 1, and a press of one more key while 64 are down. A place left of the screen or above it (a negative number) goes on as 0, so a drag that ends there still releases its button;
  - `size` is rebuilt from plain decimal numbers and forwarded only when width and height are 1..8192 and DPI, when present, is 48..480 (R-018);
  - `blob` and `end` only on streams the client opened;
  - `argv` only for `color-scheme`, or once per gateway `required` for `username`, `password`, `passphrase` or `domain` (GW-013 before GW-015); (Phase 2) for RDP `username`, `password`, `domain`; for VNC `username`, `password` (GW-015);
  - (Phase 2) the allow-list also takes these, each only when the device's policy permits it:
    - `clipboard` from the client only when `paste` is on; the hub drops the gateway's `clipboard` streams when `copy` is off (with guacd's own flags as a second guard);
    - `audio` (2) from the client only when `microphone` is on, with its `blob` and `end`;
    - `file` (3), `get` (2) and `put` (4) only when `sharedDrive` is on: `file` and `put` need `upload`, `get` of a file needs `download`;
- closes the tunnel with close code 1002 (`PROTOCOL_ERROR`) if an instruction does not decode (GW-011) or is not allow-listed.

A view-only session retains the display, frame acknowledgements and authentication
prompts. The relay drops keyboard, pointer, touch, display-resize and clipboard
writes. Clipboard reads, microphone input and the shared drive are disabled
for that session. The hub requests view-only mode in the gateway handshake
where supported. The relay enforces the same limits for either gateway.

(R-911) Quality numbers (RA-067). The numbers hold no session content (RA-008), and no log line
gets them (LOG-007):

- Anima's gateway sends `lag` (2) to the client: the round trip and the processing lag of the
  client, each in whole milliseconds, from the client's answers to `sync` (the arithmetic of
  guacd's `__guac_handle_sync`). It sends `lag` at most once each second, and only after a new
  answer. guacd sends no `lag`, and guacamole-common-js ignores the instruction. The hub relays
  `lag` unchanged and keeps the two numbers of a `lag` whose arguments are plain decimal numbers
  of 1 to 9 digits.
- The client sends the internal instruction `0.,7.quality,<round trip>,<frames>,<dropped>,<bytes>;`
  once each second: the mean round trip of the `ping` answers of that second, in whole
  milliseconds (empty when no answer came), the frames that it drew, the frames that it did not
  show because a newer frame came first, and the bytes of the messages from the hub (counted as
  their characters), each a plain decimal number of 1 to 9 digits.
  The hub keeps the numbers and does not forward the instruction. A `quality` of another form, and
  each other internal instruction, is dropped; it does not close the tunnel. A hub older than
  R-911 drops the instruction.
- `Session.quality` (K1) gives the newest numbers of a live session, and the mean of each number
  over an ended session (CMD-043). The hub writes the mean in the transaction that ends the session
  row.

(R-911) The quality preset (RA-069). The client sends `preset` (1) with `low`, `balanced`, `sharp`
or `lossless` to change the preset of the open session; the device's own preset
(`Device.qualityPreset`, K1) does not change. The hub forwards a `preset` with one of the four
names, and drops one of another form without closing the tunnel. A hub older than R-911 closes the
tunnel with 1002, as for each opcode it does not know, so the client sends `preset` only to a hub
that gives `Session.quality`. Anima's gateway takes the new JPEG quality and frame limit from the
next frame; the effects of RDP stay as the device signed in with them. guacd ignores the opcode
(`__guac_user_call_opcode_handler`), so on guacd a preset takes effect only at the next session.

The hub sends a `nop` to the client when the gateway has sent nothing for 5 seconds. If the client sends nothing for 15 seconds (no ping, no input), the hub ends the session with `TIMEOUT`.

### The picture as video (R-NEW-sessionvideo, DRS-004 to DRS-007)

The gateway of Anima can send large changes of the screen as H.264. Small changes and still parts stay pictures (`img`),
and the client keeps one screen for both. guacd ignores the `video` of the handshake and sends pictures only.

A client asks (Section 2) only after its decoder gave a known picture in the right colours. Else it does not ask, and gets
the session of the sections above. The gateway sends no video when the client did not ask, when the preset is
`lossless`, and when the screen has a size that the encoder refuses (a side of less than 16 pixels, or more than 3840 by 2160).

The gateway sends:

- `video` (3): the stream `2`, the layer `0` and the type `video/h264`. It opens a stream, and the client starts a new
  decoder. The next access unit is a key frame. A second `video` replaces the stream before it.
- For each frame, in this order: each `copy` of a part that moved; `blob` (2) on stream `2`, one or more, which together
  hold one access unit in base64, at most 6,048 bytes each before the encoding; `areas`; each `img` of the frame; `sync`.
- `areas` (1 + 4 for each area): `1` for a key frame, else `0`, then x, y, width and height of each area that is new, in
  pixels of layer 0. There are at most 30 areas. It ends the access unit.

The stream is Constrained Baseline in the Annex B form, with the matrix of BT.709 in limited range. No frame waits for a later
one. Its picture has the size of layer 0.

The client:

- decodes each access unit, and draws only the areas of `areas`. The rest of the decoded picture can be older than the
  screen.
- draws in the order of the instructions. An instruction after a frame waits until the picture of that frame is drawn. So
  the answer to `sync` tells the gateway that the frame is on the screen (DRS-005). `error` and `disconnect` do not wait.
- sends `video` (1) with `off` when it cannot decode: when its decoder fails, when a picture does not come, or when the
  type is not the one that it asked for. It then ignores each `areas` and each `blob` of stream `2`.

The hub forwards `video` with `off`, and drops a `video` of another form without closing the tunnel. It does so in a view-only
session too. The gateway then sends the whole screen as pictures, and no more video in that session.

From the answers to `sync` the gateway sets the rate of the video. When the answers come later than the path needs, it
lowers the rate and leaves out screens between; it does not queue them (DRS-005). It sends a part that did not
change for 300 ms again as a picture (DRS-006).

The rules of the session do not change (DRS-007). Video goes only from the gateway to the client, so view only, the clipboard rules,
the end of the session and the audit log are as above. The hub and the gateway keep no video and write none in a log
(RA-008, LOG-007).

### The passed picture of a Mac (R-927, RA-084)

A client that decodes the picture of a Mac itself asks for the tunnel with the subprotocol `anima-vnc` in place of
`guacamole`. A client that does not ask gets the session of the sections above.

- The hub sends the gateway the connect value `pass-through` (`true`), and only to a gateway that lists it in `args`.
  Else it answers 503 before it sends the user name or the password. guacd does not list it. It also answers 503 for a
  device that is not VNC, for a view-only session and for a session that may not copy from the device (RA-033).
- The gateway signs in (GW-015, SEC-005). If the device is not a Mac, or the session may not copy, it sends `error` with status 0x0203, and the session ends with `GATEWAY_ERROR`. The client then starts a
  new session with `guacamole`.
- After the sign-in, the gateway and the hub carry the VNC stream in both directions in the instruction `vnc` (1): the
  bytes in base64, at most 6,000 bytes before the encoding. The hub and the client carry the same bytes in binary
  messages. A `vnc` from the gateway that does not decode ends the session with `GATEWAY_ERROR`. A binary message in a
  `guacamole` session closes the tunnel with 1002.
- Text messages stay Guacamole instructions, with the rules of this section: `ping`, `required`, `argv`, `error`,
  `nop` and `disconnect`.
- The stream starts with a greeting that the gateway makes: the version `RFB 003.889`, one sign-in method that asks for
  nothing (1), and its success. The client answers with the version, the method and one byte (0x01 or 0x81). The bytes
  after these are the device's own, from its init message on.
- The gateway checks each message of the client. It drops input in a view-only session, and clipboard text when `paste`
  is off. A message that it does not know, or that is longer than its limit, ends the session with `error` 0x0300. At
  the end, it releases each key and button that is down (RA-061).
- Neither the hub nor the gateway logs or keeps bytes of the stream (LOG-007, RA-008).

## 5. End of session

The Guacamole tunnel's causes; Section 8.6 gives the terminal tunnel's causes for the same reasons and codes.

Once `deleteDevice` commits, the hub withdraws unused session tickets for that device and
signals its SSH, RDP and VNC tunnels to close as `OPERATOR`. The session end audit names the
operator who removed the device. Historical sessions keep their device names and identifiers.

| Cause | WebSocket close code sent to client | `endReason` |
| --- | --- | --- |
| Client closes, or `endSession` or `deleteDevice` mutation | 1000 | `OPERATOR` |
| Gateway sends `disconnect`, or the remote host closes | 1000 after relaying `disconnect` | `REMOTE_CLOSED` |
| Gateway sends `error` with status 0x0300–0x03FF (upstream) | 1011 after relaying `error` | `GATEWAY_ERROR` |
| Gateway `error` with status 0x0301 / 0x0303 (unauthorized / forbidden), but not 0x0303 on a VNC session | 1011 after relaying `error` | `AUTH_FAILED` |
| Gateway `error` with status 0x0303 on a VNC session: the server offers only a password and the operator gave a user name (LVS-008) | 1011 after relaying `error` | `VNC_USER_NAME_NOT_USED` |
| Host key mismatch | 4001 after the hub sends `error` `"Host key changed"` `0x0303` | `HOST_KEY_MISMATCH` |
| (Phase 2) RDP server certificate differs from the accepted one | 4003 after the hub sends `error` `"Certificate changed"` `0x0303` | `SERVER_CERTIFICATE_MISMATCH` |
| Client sends an instruction that does not decode (GW-011) | 1002 | `PROTOCOL_ERROR` |
| Idle timeout | 4002 | `TIMEOUT` |
| Hub shutdown | 1001 | `HUB_SHUTDOWN` |

Before the hub closes its connection to the gateway, for any cause, it sends a release of each button that is down (`mouse` at the last place of the pointer with the mask 0) and then of each key that is down (`key` with 0), and then `disconnect`. When the client sends `disconnect`, the releases go before it. A view-only session forwards no input, so it sends no release (RA-061, R-919). Anima's gateway also releases its keys after a resize, as before.

On every end the hub: closes both sockets; sets `ended_at` and `end_reason` on the session row; publishes an `events::Signal::Event` (`Source::Session`, severity Info; Error for `HOST_KEY_MISMATCH` and `SERVER_CERTIFICATE_MISMATCH`; Warning for `AUTH_FAILED`, `VNC_USER_NAME_NOT_USED`, `GATEWAY_ERROR` and `PROTOCOL_ERROR`; R-032, R-034); writes the audit entry `session.end`. The hub never records session content (RA-008).

## 6. Host keys (SEC-006, SEC-007)

- The connection test (`testConnection`) reads the host key before any session. If none is recorded, the result has `hostKey` set and `hostKeyChanged: false`; the client shows the fingerprint and calls `acceptHostKey`.
- `startSession` refuses with `CONFLICT` when no host key is accepted yet.
- The terminal tunnel (Section 8) pins the key in its own SSH connection: the hub compares the key the device presents in the key exchange with the accepted key and sends no credential unless they are equal (Section 8.3).
- Before the gateway handshake (Guacamole tunnel), the hub reads the RDP server certificate itself, with the same TLS read that `testConnection` uses, because guacd reports a mismatch only as a generic `error` 0x0200. When the certificate differs from the accepted one, the hub sends `error` `"Certificate changed"` `0x0303` and closes with 4003. The session ends with `SERVER_CERTIFICATE_MISMATCH`, an Error event is written, and the client shows the warning modal. guacd still pins `cert-fingerprints`, so a certificate that changes between the hub's read and guacd's connect fails closed as `GATEWAY_ERROR`. Only a new `testConnection` + `acceptServerCertificate` replaces the pin, and that writes an audit entry. No SSH session reaches guacd (R-062).

## 7. Tests the owners must have

- Ticket: expired, reused, wrong client address → 403 (property-based on the clock with `FixedClock`).
- Handshake: a recorded `args` list from guacd 1.5 and 1.6 gives the expected `connect` values; a forbidden name sent by a fake client never reaches `connect`.
- Relay: a fake guacd (in-process TCP listener) and a fake client run one full session, including `ping`, an invalid instruction (close 1002) and each end cause in Section 5.
- Terminal (Section 8): a fake SSH server (a `russh` server in the test) and a fake client run one full session: bytes both ways, `resize` reaching the server as a window change, `ping` both ways, and each end cause in Section 8.6. A changed host key ends `HOST_KEY_MISMATCH` and the fake server sees no authentication request; a refused credential ends `AUTH_FAILED`; a ticket that is expired, reused or from another address gets 403 and one without the subprotocol gets 400. Also: a first message that is not `resize`, or binary before it; no first `resize` within the wait; a message over 64 KiB (also across fragments) and a text message over 256 bytes; keyboard-interactive and its round and prompt limits; a key that does not decode; a WebSocket ping keeps the session alive; client silence, a stalled send, a stalled device write (`GATEWAY_ERROR`, with hub pings continuing meanwhile) and lost keep-alives or a dropped connection, all with the waits shortened through the sessions module's internal router constructor (the K3 `terminal_router` always uses the Section 8.5 values); `endSession` and the client leaving during the opening; channels the device opens are refused; a ticket on the wrong path is refused; a client that does not read leaves the output waiting in the device, not the hub; the fake server sees only `pty-req`, `shell` and `window-change` on one channel; no secret in any frame to the client and no token or secret in the log. The control-message parser is property-tested: no input panics, and only the messages in Section 8.4 are accepted. The Guacamole relay tests issue SSH tickets with `sessions::start` as their fixture and call the `/tunnel` router directly; `/tunnel` refuses SSH tickets (R-062).

(Phase 2) Add: recorded guacd 1.6.0 `args` for `rdp` and `vnc` give the Section 3 values; a fake guacd sees no `clipboard` when paste is off; a changed certificate ends 4003 before any `connect`. Files (Section 9): a fake SSH server sees only the `sftp` subsystem, each `refused` reason, an upload over `size`, and a ticket for an ended session.

(Phase 3) Add:

- `startSession` beyond the limit gives CONFLICT, and two parallel starts at the limit give one ticket.
- (R-NEW-sessionvideo) The handshake lists `video/h264` only for a client that asked; `video` with `off` reaches the gateway and `video`
  with another value does not; the gateway sends pictures after `off`; the client answers `sync` only after the picture before it is drawn.
- (RA-061, R-919) A fake guacd hears the release of a key and of a button that are down before `disconnect`, both when the client sends `disconnect` and when the client drops.

## 8. Terminal tunnel (SSH, R-062)

The hub opens the SSH connection with `russh`, as the connection test does (Section 6, R-034). The client gets bytes, not pictures, and draws them with xterm.js (RA-011).

### 8.1 Request

```text
GET /terminal?token=<token>  HTTP/1.1
Upgrade: websocket
Sec-WebSocket-Protocol: anima-terminal
```

- The client opens `new WebSocket(<hub address, https→wss, http→ws> + tunnelPath + "?token=" + token, "anima-terminal")`. The token appears only in that query.
- The route sits behind `access::permitted_networks_layer` (NET-002); the ticket is the authentication (SEC-002). Neither the URI nor the token reaches a log, a span or an error (LOG-007).
- Refusals before the upgrade, with HTTP status and no body detail. The token is spent before the subprotocol is checked (Section 1):

  | Case | Status |
  | --- | --- |
  | No token, unknown, used or expired token | 403 |
  | Ticket whose `tunnelPath` is not this path | 403 |
  | Client address differs from the ticket | 403 |
  | Subprotocol `anima-terminal` missing | 400 (the session ends `PROTOCOL_ERROR`) |
  | Device gone, SSH off, no accepted key, host does not resolve or fails the target rule (R-032), device unreachable, or no SSH key exchange | 503 (the session ends `GATEWAY_ERROR`) |

### 8.2 Opening (before the upgrade)

1. Load the device; SSH must be on and a host key accepted.
2. Resolve the host; every address must pass the target rule (R-032). Connect to a checked address, never to the name again.
3. Key exchange with the host key order the connection test uses, so the device presents the same key it presented to `testConnection`. Pin the key (Section 8.3).
4. Authenticate as `devices.ssh_settings.username` with the stored credential from `credentials::load_ssh`, one attempt per method:
   - a password: `password`; when the device offers `keyboard-interactive` and not `password`, each prompt of a round is answered with the password, for at most 4 rounds of at most 4 prompts each (more is `AUTH_FAILED`);
   - a private key: `publickey` with the key and passphrase (RSA with the SHA-2 hash the device advertises in `server-sig-algs`; `ssh-rsa` (SHA-1) when it advertises none, as the connection test does).

   The secret is decrypted in the hub, used only for this, and dropped (zeroed) after it; it never reaches the client (OD-9, SEC-005). No stored credential, a key or passphrase that does not decode, or a refusal: the opening goes on to the upgrade and the session ends `AUTH_FAILED` (Section 8.6). SSH certificates are not used in Phase 1.

   GW-015 (the gateway asks for a missing credential) does not apply to SSH: the terminal tunnel has no prompt for a missing credential (WP-18 E-1).
5. SSH keep-alive every 30 seconds (spec Section 6.3.1); three unanswered keep-alives lose the connection (`GATEWAY_ERROR`).
6. The device's pre-authentication banner is not read or sent to the client.

The whole opening has the connection test's limit (8 seconds). `endSession`, hub shutdown or the client leaving during the opening ends the session (`OPERATOR`, or `HUB_SHUTDOWN`) and closes the SSH connection, before any credential is sent when it comes first. The PTY and the shell wait for the client's first `resize` (Section 8.4).

### 8.3 Host key

The hub compares the key the device presents in the key exchange with the accepted key in `trust.host_keys` (`sessions.host_keys` before Phase 3; byte equality of the key blob). It sends no authentication request unless the two are equal and the exchange signature verified with that key. When they differ, the hub sends no authentication request: it upgrades, sends `end` `HOST_KEY_MISMATCH` and closes 4001 (Section 8.6). A certificate, or a key `russh` decodes but the hub cannot store, counts as a different key. A key that does not decode at all fails the key exchange: 503 and `GATEWAY_ERROR` (Section 8.1), also with no authentication request. Only a new `testConnection` + `acceptHostKey` replaces the key (Section 6).

### 8.4 Messages

One WebSocket per session. Frames are of two kinds:

- **Binary:** terminal bytes, both ways, unchanged. Client → hub: what the operator types or pastes, written to the shell's standard input. Hub → client: the shell's output (its standard output and standard error, in the order they come), as the channel delivers it. The hub does not read or change these bytes and keeps none of them (RA-008).
- **Text:** one JSON object per message, from a closed set: exactly the keys listed, each once; `cols` and `rows` are integer literals with no fraction, exponent or sign; whitespace outside strings is allowed. Any other `type`, a missing, extra or repeated key, another JSON value (an array, a string), or a value out of range is a protocol error.

| Direction | Message | Meaning |
| --- | --- | --- |
| Client → hub | `{"type":"resize","cols":C,"rows":R}` | The terminal size in cells, `1 ≤ C ≤ 1000`, `1 ≤ R ≤ 1000`. The first one opens the PTY (`TERM=xterm-256color`) at that size and starts the login shell; later ones change the PTY size (SSH `window-change`, pixel sizes 0) |
| Client → hub | `{"type":"ping"}` | The client is alive. The hub does not answer it |
| Hub → client | `{"type":"ping"}` | The hub is alive. The client does not answer it |
| Hub → client | `{"type":"end","reason":"<SessionEndReason>"}` | The session ends with this K1 `SessionEndReason`; the close follows |

- The client's **first message must be `resize`**. Any other first message is a protocol error.
- The client sets no other PTY value: the terminal type, the command (the login shell) and the environment are the hub's (GW-013). On the one session channel the hub sends `pty-req` (`xterm-256color`, the size, pixel sizes 0, no terminal modes) and then `shell`; it sends no `exec` (except in Section 8.8), `env`, `subsystem`, agent, X11 or port-forwarding request, opens no other channel, and refuses every channel the device opens. `DisplayInput` carries no terminal value for SSH.
- The client sends `ping` when it has sent nothing for 5 seconds. The hub sends `ping` when it has sent nothing for 5 seconds.
- "Message" means a whole WebSocket message after reassembly. Any message from the client, WebSocket ping and pong included, counts as the client being alive; only text and binary messages are Section 8.4 messages (a ping or pong is not a first `resize`).
- The hub sends its `ping` and watches client silence independently of any write in flight to the device or the client; a stalled write never stops them. (Handing a PTY, shell or window-change request to the SSH connection is not such a write: it waits only if the connection has stopped, and the 15-second limit in Section 8.5 ends it. While a client write waits on the device, the client-silence clock pauses.)
- When the client has received nothing for 15 seconds, it closes the socket and shows the session as lost (RA-007).
- The reason the client shows: the recorded `Session.endReason` (from `endSession`, which returns an ended session unchanged) is authoritative. Until it arrives, the client uses `end` when it came, else the close code: 1000 shows as closed, 1011 as a failed connection, the other codes as their single reason in Section 8.6.

### 8.5 Limits

| Limit | Value |
| --- | --- |
| Largest client message (binary or text) | 64 KiB; larger is a protocol error |
| Largest text message | 256 bytes; larger is a protocol error |
| Wait for the first `resize` after the upgrade | 10 seconds; then `TIMEOUT` |
| Client silence (no message of any kind) | 15 seconds; then `TIMEOUT`. The time the hub waits for the device to take client input does not count |
| One send to the client | 15 seconds; then `TIMEOUT` |
| One write of client input to the device, or a PTY, shell or window-change request | 15 seconds; then `GATEWAY_ERROR` |
| SSH channel buffer in the hub | 4 channel messages (each an SSH data packet of at most 32 KiB) |
| Text that is not UTF-8 | Protocol error |

Backpressure: the hub reads the next output from the SSH channel only after the previous binary frame was sent, and the channel buffer is bounded (above). A slow client therefore stops the hub reading the device's connection, so the device stops sending, instead of a buffer growing in the hub. The hub reads the next client message only after the previous one was written to the channel, under the channel's window.

### 8.6 End of session

The reasons, events and audit are those of Section 5. The first cause wins. When the hub ends the session, it first sends `end` with the reason (best effort), then closes; it waits at most 2 seconds for each peer while it closes.

| Cause | Close code | `endReason` |
| --- | --- | --- |
| Client closes, or `endSession` or `deleteDevice` mutation | 1000 | `OPERATOR` |
| The shell exits, or the device closes the channel or sends an SSH disconnect | 1000 | `REMOTE_CLOSED` |
| The hub's SSH connection fails after the opening (a TCP drop with no SSH disconnect, a transport or protocol error, lost keep-alives), the PTY or shell request is refused, or a write to the device stalls (Section 8.5) | 1011 | `GATEWAY_ERROR` |
| The device refuses the credential, none is stored, or the stored key does not decode | 1011 | `AUTH_FAILED` |
| Host key differs from the accepted key | 4001 | `HOST_KEY_MISMATCH` |
| Client message that is not in Section 8.4, over a limit in Section 8.5, or not UTF-8 | 1002 | `PROTOCOL_ERROR` |
| Client silence, no first `resize`, or a send that stalls (Section 8.5) | 4002 | `TIMEOUT` |
| Hub shutdown | 1001 | `HUB_SHUTDOWN` |

On every end the hub closes the SSH channel and connection and the WebSocket, and writes the row, event and audit entry as in Section 5. Event messages are fixed sentences; none holds device text, an address, a value or session content (LOG-007, RA-008).

R-432 (operator, 2026-11-22, first-hand) approves this change of behaviour; the exact sentences come with tasks TH128 and TH126 of [agent-threads.md](../docs/proposals/agent-threads.md) Section 6.10, and may be looked at before the merge. For a holder-backed SSH session on an enrolled machine that runs the holder: the client closing, a drop of the WebSocket, or a Detach does not end the session and does not close the held program. The end reason `OPERATOR` and the close of the held program occur when the operator stops the session (`endSession`, the Stop control, or `anima attach stop`), or when the holder itself ends. A plain SSH device with no daemon keeps the table above: the client leaving ends the shell, close code 1000, `OPERATOR`, and the hub closes the SSH channel and connection. This ruling does not change Section 9.

### 8.7 What the client terminal may do

The remote host controls the bytes the client draws, so the client sets each of these on purpose:

- OSC 52 (write to the clipboard): off. A remote host must not fill the operator's clipboard.
- OSC 8 hyperlinks and detected links: open only after a confirmation that shows the full URL; only `http` and `https`.
- Window title (OSC 0 and 2): shown in the tab after removing control, format and line or paragraph separator characters (Unicode Cc, Cf, Zl, Zp; this removes bidi overrides), at most 80 characters.
- No sixel or other image protocols.
- (Phase 2) With `copy` off the client copies nothing from the terminal; with `paste` off it sends no paste. The hub cannot enforce these for bytes (D-6).
- Copy and paste go through the operator's own actions only (RA-003): selection and the copy shortcut, the paste event or the Keys menu. Paste uses bracketed paste when the shell asks for it.

### 8.8 One command (R-936, RA-091)

A ticket whose `startSession` had a `command` runs that command in place of the login shell. Sections 8.1 to 8.3, 8.5 and 8.6 apply. Section 8.4 applies with these changes:

- The hub waits for no `resize`. After the upgrade it sends `exec` with the text of the command, and no `pty-req` and no `shell`. A device that refuses it ends the session `GATEWAY_ERROR`.
- Each binary message from the hub starts with one byte that names the stream: 1 is standard output, 2 is standard error. The bytes of the device follow, unchanged. A client ignores a stream that it does not know. A binary message from the client is standard input and has no such byte.
- Two more text messages:

  | Direction | Message | Meaning |
  | --- | --- | --- |
  | Client → hub | `{"type":"eof"}` | The end of standard input. The hub sends SSH `eof` |
  | Hub → client | `{"type":"exit","status":N}` | The exit status of the command, an unsigned 32-bit integer. The hub sends it when the device gives it; `end` follows when the device closes the channel. A command that a signal ended has no `exit` |

- `resize` in a session with a command, and `eof` in a session with a shell, are protocol errors.
- The client that leaves closes the channel. As with `ssh` and no terminal, a command that does not read or write can go on at the device.

## 9. Files tunnel (Phase 2, SFTP, RA-032)

- Request `GET /files?token=<token>`, subprotocol `anima-files`, refusals as Section 8.1. The ticket comes from `openFiles(sessionId)`: the session must be a live SSH session of the same operator and client address. The files tunnel ends when that session ends.
- The hub opens its own SSH connection through the link (pinned key, stored credential) and requests only the `sftp` subsystem. The terminal connection (Section 8) is unchanged.
- Client text messages (JSON, closed set, at most 4 KiB): `list {path}`, `download {path}`, `upload {path, size}`, `cancel`, `ping`. Paths: UTF-8, at most 4096 bytes, no NUL. Binary frames from the client carry upload data only after `upload`, at most 64 KiB each, `size` bytes in all.
- Hub text messages: `entries {path, entries: [{name, kind: file|dir|link, size, modifiedAt}]}` (at most 10 000), `download {size}` then binary frames, `done`, `refused {reason: DOWNLOAD_OFF | UPLOAD_OFF | NOT_FOUND | DENIED | EXISTS | NAME_NOT_ALLOWED}`, `ping`.
- One transfer at a time. Upload never overwrites (`EXISTS`). The flags are read at each request.
- When the device runs Windows, the hub refuses an upload whose name Windows changes or refuses with `NAME_NOT_ALLOWED` (TRL-028), and audits it like the other refusals. The name is the part of the path after the last `/` or `\`.
- Backpressure and silence limits as Sections 8.4 and 8.5. Each finished or refused transfer writes the audit entry `file.upload` or `file.download` with the path and size and no content, and an Info event (LOG-005, LOG-007).

## 10. Watch tunnel (withdrawn, R-111)

Session sharing is deferred (RA-035, R-111): no share links, no `joinShare`, no `/watch` route and no viewers.
The section number is kept so that Sections 11 and 12 keep theirs.

## 11. Recording (deferred, R-113)

Session recording is deferred (RA-040, R-113): the hub records no session content (RA-008), and no tunnel
writes a recording.

## 12. Playback tunnel (deferred, R-113)

Playback is deferred with recording (RA-041, R-113): no `openRecording`, no `/recording` route and no playback
ticket.

## 13. Device lease screen (TH133)

R-749 accepts the [K4 device screen and input amendment](../docs/research/agent-threads/th133-device-contract-candidate.md#k4-screen-and-input).
The `/device-screen` path uses the existing hub access listener and Section 1’s 30-second,
single-use ticket. The ticket also binds the account, token identity, lease generation, enrolled
node, and scope. The hub and node check the lease and observation before accepting input.

## 14. Container terminal tunnel (HOST-024, R-822)

The hub does not connect to the machine. The daemon of the machine opens the leg to the hub (K10 Section 6.4.14),
and the applications program of the machine starts the shell (K10 Section 6.4.14). No SSH connection and no `guacd`
is used. The hub never runs `docker` and never sends a command to a device for this tunnel.

Scope (read of 2026-12-10, SF-485): Sections 1 and 5 apply to this tunnel as this section changes them. Section
6 (host keys) does not apply. Of Section 8, only the parts that this section names apply.

### 14.0 Start (SF-476)

`startContainerTerminal` (K1) does these checks in this order. The first that fails gives its error, and the hub makes
no session row, no ticket and no opening.

1. The token is a login token or a browser token. Each other kind (the token of the command line, an API key, a
   builder token, a daemon token) and each request whose actor is Agent (a key made for an agent, or a declared
   agent) get `FORBIDDEN` (R-795, D4; D-23). The guard refuses it before the resolver, as for the roots of
   `API_KEY_REFUSED_ROOTS`, and it also refuses the token of the command line for this root.
2. The device exists, has an enrolled daemon, and has a `confirmed` key (K10 Section 15.8). Else `CONFLICT` with
   `reason` `NEEDS_DEVICE_KEY`.
3. The daemon of the device is up for terminals: it holds the long request of K10 Section 6.4.14, or held one in the
   last 35 seconds. Else `UNAVAILABLE` with `reason` `TERMINAL_OFF_AT_MACHINE`.
4. `containerId` is 64 lower-case hexadecimal characters, else `VALIDATION` on `containerId`. The container is in the
   last list of containers of the device and its state is running, else `CONFLICT` with `reason` `NOT_RUNNING`. This
   check is for the screen; the check of the machine is the control.
5. The limits: the session limit of the device (RA-036); 2 live container terminals for each container and 4 for each
   machine (`CONFLICT` with `reason` `TERMINAL_LIMIT`); 6 starts in each minute for each operator and for each machine
   (`CONFLICT` with `reason` `TOO_MANY_STARTS`). The hub counts under the transaction advisory lock of the device, as
   Section 1 says, with a clock that it takes as a parameter.
6. On a hosted hub, last (SF-473): the request carries `approval`, the identifier of an approved device approval of the kind
   `container_terminal.open` (K-E5 Section 3a), for this device and this container. With no `approval`, and only when steps 1 to 5 pass, the hub makes
   the request and answers `FORBIDDEN` with `reason` `APPROVAL_REQUIRED` (R-795, D5). The approval is used one time,
   only by the token that asked (R-821), so each open needs a new one. Until K-E5 Section 3a is built,
   `startContainerTerminal` answers `UNAVAILABLE` on a hosted hub. A hub that a person hosts asks for no approval in
   this version. Residual (R-821): a stolen session of an account with no approval key can enrol the first
   key of the account and approve its own request (K-E5 Section 3a, APR-NEW-enrol); the enrolment shows on each other
   device and in the audit log.
   When the request carries `approval`, the hub does steps 1 to 5 again, and then uses the approval in the same
   transaction that writes the session row. A refusal of steps 1 to 5 does not use the approval. A refusal of the
   machine after the session row (`REFUSED_BY_MACHINE`, Section 14.5) has used it, and the person asks again.

Then the hub writes the session row (protocol `CONTAINER`) and the audit entry `session.start` with: the device and its
name, the container identifier and name, its Compose project when it has one, the token kind, the actor kind, the
operator, the client address, and on a hosted hub the device that approved. When the machine answers `ready`, the hub
writes the user in the container to the row and the audit entry `session.opened`. No entry holds content (RA-008,
SF-414). The SSH settings, the host key and the stored credential of the device are not used. The copy and paste flags
of the device (RA-033) apply. The K1 description of `startContainerTerminal` names these refusals; K1 takes its text with
the hub code (CON-002).

### 14.1 Request

`GET /container-terminal?token=<token>`, subprotocol `anima-terminal`. The rules of Section 8.1
apply, with these changes to the refusals before the upgrade:

| Case | Status |
| --- | --- |
| No token, unknown, used or expired token; a ticket whose `tunnelPath` is not this path | 403 |
| A ticket of a login token: the client address differs from the ticket | 403 |
| A ticket of a browser token: the request has no `__Host-anima` cookie of the same browser session, or the address differs | 403 |
| Subprotocol `anima-terminal` missing | 400 (the session ends `PROTOCOL_ERROR`) |

The row 503 of Section 8.1 does not apply: no SSH setting, host key or credential is read. The hub compares the browser session by the identity of its token, never by a value in a log (SF-404).

### 14.2 Messages

The messages from the client and from the hub are those of Section 8.4, with the same first
`resize`, the same `ping` and `end`, and the same rules. The hub adds two messages:

| Direction | Message | Meaning |
| --- | --- | --- |
| Hub → client | `{"type":"ready","user":"<text>"}` | The shell runs. `user` is the user in the container, as the machine reports it: 1 to 64 characters of `A-Za-z0-9._-` and `:`; the hub refuses another value from the machine and ends the session `GATEWAY_ERROR` |
| Hub → client | `{"type":"idle","seconds":60}` | The idle limit ends the session in 60 seconds (Section 14.6) |

The client sends no byte before `ready`; the hub drops binary messages from the client before `ready`. The first
`resize` gives the size of the opening (K10 Section 6.4.14). A later `resize` goes to the machine as a `resize` of
the daemon leg.

### 14.3 Opening

After the first `resize`, the hub makes the opening. It waits at most 10 seconds, counted from its answer to the
long request that carries the opening, for the daemon leg (the 101 of K10 Section 6.4.14), and at most 10 seconds more
for `ready` or `refused`. A longer wait ends the session `GATEWAY_ERROR`. `endSession`, a hub shutdown or the client
leaving during the opening ends the session and withdraws the opening.

### 14.4 Limits

Those of Section 8.5 for the client leg, with these changes: the row "SSH channel buffer" is
"Queue to the daemon leg: 4 messages; queue to the client: 4 messages". The hub reads the next message of one leg
only after the previous one went to the other leg. A slow client stops the hub reading the daemon leg, so the
applications program stops reading the exec, and the exec waits; no buffer grows in a program.

### 14.5 End of session

The reasons, events and audit are those of Section 5, and the rules of Section 8.6 apply (the first cause wins; the hub
sends `end` before the close; it waits at most 2 seconds for each peer), with these rows:

| Cause | Close code | `endReason` |
| --- | --- | --- |
| Client closes, or `endSession` or `deleteDevice` mutation | 1000 | `OPERATOR` |
| The shell exits, the container stops, or the machine ends it at its longest time (K10 Section 6.4.14: `exited`, `container_stopped`, `limit_seconds`) | 1000 | `REMOTE_CLOSED` |
| The machine refuses the opening, or ends the session because the setting no longer permits it (`terminal_off`) | 4006 | `REFUSED_BY_MACHINE` |
| The daemon leg fails, is silent for 15 seconds, sends a message that is not in K10 Section 6.4.14, ends with `protocol_error` or `socket_closed`, or the opening waits too long | 1011 | `GATEWAY_ERROR` |
| No input from the operator for the idle limit (RA-037; Section 14.6) | 4004 | `IDLE` |
| The token that opened the session ends (sign-out, expiry, removal, the end of the browser session). The hub checks the token at each message from the client and at least each 15 seconds, so the session ends at most 15 seconds after the token ends | 4005 | `SIGNED_OUT` |
| Client message not in Section 14.2, over a limit, or not UTF-8 | 1002 | `PROTOCOL_ERROR` |
| Client silence, no first `resize`, a send that stalls | 4002 | `TIMEOUT` |
| Hub shutdown | 1001 | `HUB_SHUTDOWN` |

The client never connects again by itself after `IDLE`, `SIGNED_OUT` or `REFUSED_BY_MACHINE` (RA-054); with no `end`
message it reads 4004, 4005 and 4006 as these reasons. On a hosted hub the client never connects a container terminal
again by itself, after any end: each open needs a new device approval (Section 14.0 step 6), so it shows the Reconnect
button of RA-007 and starts again only when the person presses it (SF-481). On each end the hub sends `end` on the daemon leg, closes both sockets, and writes the row, the event and the audit
entry (Section 5). The event messages are fixed sentences, with no text of the machine.

### 14.6 Idle limit

RA-037 applies with no exception of R-432: a container terminal is never held. When the operator set the idle limit
of the device off, a container terminal uses 60 minutes (SF-413). Only binary
messages from the client count as input; `resize` and `ping` do not. One minute before the end the hub sends
`{"type":"idle","seconds":60}`, and the client shows the notice with "Stay connected", which sends a binary message
of zero bytes. The hub writes nothing to the machine for a message of zero bytes.

### 14.7 What the client terminal may do

Section 8.7 applies, with one change: the window title (OSC 0 and 2) is
not shown. The tab names the container as the hub holds it, with the name of the machine. The client uses the same
screen and the same guards as the SSH terminal, and adds no addon that reads a different escape sequence. Before
the first open of each container terminal, the screen says that the terminal shows the secrets of the application,
such as its environment file (SF-411).

### 14.8 Tests the owners must have

A fake daemon leg and a fake client run one full session: bytes both ways,
`resize` reaching the daemon leg, `ping` both ways, `ready`, and each end cause of Section 14.5. A ticket of a
browser token with a different browser session gets 403. A binary message before `ready` reaches no leg. An idle
session ends with a fixed clock (the hub takes the time as a parameter). A token that ends ends the session. The
parser of the client messages and of the daemon messages is property-tested: no input panics, and only the
messages of this section and of K10 Section 6.4.14 are accepted. No token and no byte of the stream is in a log.

## 15. Direct session: from device to device (R-NEW-directtunnel, DRS-008 to DRS-011)

An RDP or VNC session between two devices of one hub goes directly between them. The device that is shown runs the relay of Section 4 and the gateway
of Section 3 itself, in one process for one session. The hub decides if the session is permitted, gives the ticket, opens the credential, and records the
start and the end. The hub does not carry the picture or the input. When there is no direct path, the client uses `/tunnel` of the hub with the same ticket.

```text
client ─ws─ link of the viewer ══ direct path ══ link of the shown device ─ relay and gateway ─ display server
                                                          ║
                              hub ═════ control stream ═══╝   (the usual link of the device)
```

### 15.1 Start

1. The client calls `startSession` as before. Nothing in Section 1 changes.
2. The link of the client's computer makes a new key for this session. The client calls `openDirectSession(sessionId, viewerKey)`.
3. The hub answers with the address of the shown device for this session, or with the reason why the session must use the hub.
4. The link of the client's computer connects to the address, also through a relay at first: the relay of its own hub, not the one that the address names. When the path is direct, it opens one port on `127.0.0.1`, and the
   client opens the request of Section 2 there, with the same query and the same subprotocols.
5. When that did not happen 5 seconds after step 2, the client opens `/tunnel` of the hub with the same ticket (DRS-011). It then goes through the hub to that device
   for 5 minutes, so that not each start waits for a path that is not there.

`openDirectSession` needs the ticket of step 1: not yet used, not expired, of the same operator and of the same client address. For another ticket the answer
is NOT_FOUND. While the shown device holds an offer for the ticket, a second call is also NOT_FOUND. The answer has `address`, or `hubReason` with the reason why
the session goes through the hub; the ticket then stays good. The hub offers a direct session only when each of these is true:

| Condition | Reason in the answer |
| --- | --- |
| The request came over the link, from a device that the hub permits | `CLIENT_NOT_ON_LINK` |
| The host of the shown device is an address of the link | `DEVICE_NOT_ON_LINK` |
| The two devices are different | `SAME_DEVICE` |
| The session needs no function that the gateway of the shown device lacks: for RDP, sound, the microphone and the shared drive are off, and the security is not `rdp` or `vmconnect` | `SETTINGS` |
| No packet to wake the device was sent for this ticket | `SETTINGS` |
| It is an RDP or VNC session (terminal sessions are DRS-T7), and the link of the hub, and the link and the gateway of the shown device, can carry a direct session | `NOT_SUPPORTED` |
| The shown device gave its address in 4 seconds | `NOT_ANSWERED` |

A hub whose relay admits only the keys that the hub reported ([hosted-relay-keys.md](hosted-relay-keys.md)) carries no direct session: that relay would refuse the
keys that the two links make for one session. Its link answers `refused` at once.

A device of before this section does not answer the line of Section 15.2. The hub keeps that for 10 minutes, so that not each start waits for it. A device
that answered the line but gave no address, or that is not connected, is asked again at the next start.

The hub reads the record of the device again when the client made its request. If the session could then not go direct, or the host of the device is another one,
the device gets `refuse` 503 and no credential.

The address is a secret (LNK-008): it holds the preshared key of the session. It goes only to the client that asked, and never to a log.

### 15.2 The control stream

The hub writes `session <link address of the shown device> <link address of the client> <viewer key>` on the dial socket of its link. The hub link refuses a client
that it does not permit now. It writes `session <id> <viewer key>` on the reverse port of the shown device, which answers on the open port with `<id> ok`, or `<id> refused` when it has no gateway (the pattern of HMD-048). Then the stream carries one JSON object
in each line, with at most 65,536 bytes, in both directions. The hub link carries the bytes and does not read them.

| `type` | From | Fields | When |
| --- | --- | --- | --- |
| `offer` | Device | `address` | First, once |
| `redeem` | Device | `ticket` (the SHA-256 of the 32 bytes of the token, in base64url with no padding), `picture` (`images`, `video` or `device_stream`, from the request of Section 2) | The client made its request; once |
| `open` | Hub | `port`, `policy`, `display` (`width`, `height`, `dpi`), `timezone`, `name`, `values` | The ticket is good and each check of Section 2 passed; once |
| `refuse` | Hub | `status` (403 or 503) | In place of `open` |
| `opened` | Device | None | The gateway said `ready` |
| `client` | Device | The four numbers of the quality report (Section 4), by the names of the code | Each report |
| `lag` | Device | The two numbers of `lag` (Section 4) | Each `lag` |
| `end` | Hub | `cause` | `endSession`, the shutdown of the hub, or a removed device |
| `ended` | Device | `cause`, `detail` | The last line of the device |

- `policy` has `desktop` (`rdp` or `vnc`), `view_only`, `picture` (`drawn` or `passed`), `transfer` (`upload`, `download`, `copy`, `paste`), `microphone` and
  `shared_drive`. `values` has the values of `connect` (Section 3) by name. There is no `audio`, because sound does not go direct, and no `video`, because the device
  knows what the client asked for.
- A side that said nothing for 15 seconds writes an empty line. After 45 seconds with no byte, the other side is gone and the stream counts as closed. So a shown
  device whose hub is gone, and which can then not hear that a device was removed, ends the session itself.
- An unknown field in `open` ends the session: a device must not run a session with a rule that it does not know.
- The hub closes the stream with no line when the ticket was used at `/tunnel`, ended or expired before `redeem`.
- `cause` and `detail` are names from a fixed list. The device sends no text of its own, so no text of a device or of a display server reaches the hub this way (D-11).
- A line that does not read, an unknown `type`, or a line out of its order ends the session with `GATEWAY_ERROR`.
- When the device does not say `opened` or `ended` in 15 seconds after `open`, the hub ends the session with `GATEWAY_ERROR`.
- The hub records only a cause that the relay of the device can know. `ended` with `host_key_mismatch` or `hub_shutdown`, with `server_certificate_mismatch` for
  VNC, with `vnc_user_name_not_used` for RDP, or with the detail `signalled` when the hub sent no `end`, is recorded as `GATEWAY_ERROR`. So a device
  cannot put the alarm of a changed host key in the record of the hub.
- `open` holds the credential of the device. It leaves the hub only after the ticket was redeemed (SEC-002), goes only to the device that it belongs to
  (SEC-011), and never to the client (DRS-010, SEC-005). Neither link logs a line.
- When the control stream closes, the session ends at both ends: at the device at once, with the releases of RA-061, and at the hub with `GATEWAY_ERROR`.
  So `endSession`, a restart of the hub and the removal of the shown device each end the session. The hub link closes the control stream also when the device of the client is removed (LNK-004), as it closes each stream of that device.

### 15.3 What the shown device permits

- It makes a new key and a new preshared key for each session, and admits only the viewer key of the control stream, on one port, for one stream. Each other
  key gets no answer (LNK-002). When no request comes in 30 seconds, it closes all of it.
- The relay and the gateway run in a process of their own, `anima-gateway direct`. It opens no port. Its link gives it the stream of the client and the connection
  to the display server.
- The display server is always the local one. The process ignores a host in `values`, and the link connects only to a port in the list of open ports of that computer
  (HMD-049). So a hub cannot use this way to reach another computer or another port.
- The rules of the session (Section 4: view only, copy, paste, upload, download, the limits of size and silence, the held keys) come with `open`. The same code as at the hub applies them. So a session with a rule
  goes direct as each other session does (DRS-009, OD-DRS3).
- The port of 15.1 step 4 at the client's computer stays taken until the session ends, so no other program of that computer can take it and answer in place of the device. It gives
  one stream; a later connection is closed.
- The credential is in the memory of that process and of the gateway only. It is not in an argument, in the environment or in a file.

### 15.4 What the client and the hub show

- `SessionQuality.direct` is `true` for a direct session and `false` for one through the hub. `hubRoundTripMs` is then the round trip to the shown device, as the tunnel's `ping` measures it.
- The client shows "Direct" or "Through the hub", with the reason of Section 15.1. It has two reasons of its own: the application has no link (a browser, a phone, an
  older application), and there was no direct path. An error in the answer to `openDirectSession` shows as `NOT_SUPPORTED`, because an older hub does not know the mutation.
- The path, the network and the relay that the hub reports are those of the hub to the device. The client does not show them for a direct session, and gives no notice of a relay.

### 15.5 Tests the owners must have

- A direct session shows the picture, passes the input, and is in the audit log with its start and its end.
- With no direct path, the same ticket opens `/tunnel` in 5 seconds and a bit. With an older link or an older hub, the session opens through the hub.
- Another key gets no answer. A second stream of the right key is refused. A token that is wrong gives 403.
- `endSession`, the removal of each of the two devices, and the end of the control stream each end the session in 1 second, and each held key is released.
- A `values` with another host, and a port that is not open on the computer, do not connect.
- With view only, no input reaches the display server. With paste off, no text of the client reaches it. With copy off, no text of the device's clipboard leaves it.
- A device that does not say `opened`, and one that names a cause that it cannot know, each get `GATEWAY_ERROR`.
- A device that names a different relay in its address does not make the client's computer connect there.
- No line of a log holds the address, the token or the credential.
