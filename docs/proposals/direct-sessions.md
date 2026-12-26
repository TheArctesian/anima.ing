---
kind: Proposal
state: Draft
evidence: The operator asked for this plan in chat on 2026-12-26 (UTC). DRS-001 to DRS-011 are not approved. OD-DRS1 to OD-DRS4 are open. Nothing is built.
---

# Proposal: direct sessions (no shared relay, a video picture, device to device)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: a coding session of 2026-12-26. The operator reported remote display sessions with a round trip of 400
to 1,000 ms, asked for sessions that go from node to node, and said that their computer must not be on the
shared relay.
Version: 1. Date: 2026-12-26.
Status: the header of this document holds the state (PLN-020).
Map: [work-plan.md](../work-plan.md). It serves Section 4, row 4.1 (finish the device manager: the
remote-access functions), and row 4.16 (one-click install: the link).
Identifiers: DRS-001 to DRS-011 and the tasks DRS-T1 to DRS-T6, proposed.

[connectivity-lessons-plan.md](../plans/connectivity-lessons-plan.md) Section 1 names a direct path with a video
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
| A relay with a delay of 160 ms carried 0.85 Mbit/s. A large Mac screen used 38 Mbit/s | [spike-link.md](../plans/one-click/spike-link.md) Section 6 |

**The likely cause.** The VPN is a hard NAT, and the hub is behind a NAT too, so the path stays on the relay. The
relay is slow over a long distance, the pictures wait in a queue, and the round trip grows. The NAT type of that
computer was not measured. DRS-T1 measures it.

**What a direct path from device to device does not solve.** The same hard NAT stops it. When one computer is
far away and the hub is near the other computer, it also saves only the short leg. So the order of this plan
is: a hub that is always reachable, then a smaller picture, then device to device.

## 2. Requirements (proposed)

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

- **DRS-008.** A session between two devices of one hub must be able to go directly between them. The hub decides
  if the session is permitted, gives a ticket for one session, and records its start and its end.
- **DRS-009.** The device that is shown must admit only the device keys that its own list or a ticket of the hub
  names, for one port and one session. A removed device must lose its open session, as LNK-004 does at the hub.
- **DRS-010.** The account of the device must not go to the computer that shows the session (SEC-005).
- **DRS-011.** When the direct path does not start in 5 seconds, the session must use the hub, and must show
  which path it uses.

## 3. Open decisions

| ID | Question | State |
| --- | --- | --- |
| OD-DRS1 | Tailcat has no setting for the UDP port. A: ask upstream for one (`ListenPort` and a static endpoint), and keep a patch of a few lines at the pin until it is there. B: ask and wait, as R-585 and R-629 decided for LNK-027 and LNK-029 ("no fork"). C: give each hosted hub a public address of its own, with no change of the link. Recommendation: A, because B has no date and C costs an address for each hub. | Open |
| OD-DRS2 | Where is the video made? A: on the device that is shown, with its hardware encoder, by the programs of Anima on it; the hub only passes it. B: in the gateway of the hub, which decodes the display protocol and encodes video. Recommendation: A for a computer with Anima's daemon, because an encoder for each session loads the shared pool; a device without the daemon keeps the pictures of today. | Open |
| OD-DRS3 | A direct session does not pass the hub, so the hub cannot stop input, copying or an open session by itself (RA-033, RA-061). A: the device that is shown enforces those rules from the ticket. B: a session with a restriction always uses the hub. Recommendation: B first, then A after a security review. | Open |
| OD-DRS4 | Do you approve DRS-001 to DRS-011 and the tasks below? DRS-001 opens a port on the pool host, and that change needs a separate yes (VPS-005). Recommendation: approve DRS-001 to DRS-007 and DRS-T1 to DRS-T4 now; decide on DRS-008 to DRS-011 after DRS-T1 gives its numbers. | Open |

## 4. Tasks

The order in each task is hub API, `anima` command, MCP tool, client (CMD-030). No task starts before OD-DRS4.

| Task | What | Requirements | Waits for | State |
| --- | --- | --- | --- | --- |
| DRS-T1 | Measure on two real computers: the NAT type, the path, the round trip and the rate, with the VPN as it is, with its easy NAT, and with no VPN; then device to device with `link/cmd/peer-probe` (the steps of HT-211) | None | OD-DRS4 | Not started |
| DRS-T2 | The fixed UDP port in the hub link and in `anima-local-hub`; a test with a hard NAT in the test bed | DRS-001, DRS-002 | OD-DRS1 | Not started |
| DRS-T3 | The port of each hosted hub on the pool host, in the private pool service; first the operator's hub | DRS-001 | DRS-T2; a yes to the change of the server | Not started |
| DRS-T4 | The reason of a relayed path on the device page and in the session: build LNK-018 | DRS-003 | OD-DRS4 | Not started |
| DRS-T5 | The video picture through the hub, with the control of the rate | DRS-004 to DRS-007 | OD-DRS2; a contract ruling for K4 (CON-001) | Not started |
| DRS-T6 | The session from device to device: the contract, the security review, then the build | DRS-008 to DRS-011 | OD-DRS3, DRS-T1, DRS-T5 | Not started |

## 5. How we know that it works

- DRS-T2: in the test bed, a device behind a hard NAT gets a direct path to a hub with the fixed port, and a
  relayed path to a hub without it.
- DRS-T3: the operator's far computer shows "Direct" with its VPN on.
- DRS-T5: on a path with a round trip of 160 ms and 2 Mbit/s, the round trip in a session stays below 250 ms while
  a window moves.
- DRS-T6: a direct session shows its path, ends when the device is removed, and is in the audit log.

## 6. Not verified

- That "Moderate NAT" gives the operator's computer a direct path.
- That the pool host and its provider pass the UDP port to a hub with no loss of the address of the sender.
- That a hosted hub on the pool can carry video for more than one session.
