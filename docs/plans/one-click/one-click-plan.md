---
kind: Plan
state: In progress
evidence: Its status: the operator accepted the direction and the spikes on 2026-11-14 (its Section 9). It serves Section 4, row 4.16. It is the parent plan of the task breakdowns and the spec delta proposals in this folder.
---

# Anima One-Click Install Plan

| Item | Value |
| --- | --- |
| Document | One-click install plan: Tailcat link, hub in the application, native remote display, stay awake, many hubs, shares and teams |
| Version | 0.9 (2026-12-10: the spike reports are done, OI-1 and OI-4 are closed, and the AWK requirements are in the design specification; before: 0.8, the change of LNK-007 for R-670 is approved, R-672; before: 0.7, a proposed change of LNK-007 and of Section 1.3 for R-670, and the name of the default relay map; before: 0.6, with the new text of LNK-007 for the relay of a hosted hub, approved by R-667; before: 0.5, with the operator rulings of 2026-11-14 folded in, Section 9; proposed requirements of the sweeps of 2026-11-28, Sections 4.1.1 and 4.1.2; OD-LNK2 to OD-LNK8 decided on 2026-12-02) |
| Date | 2026-12-10 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | The header of this document holds the state (PLN-020). History: Direction and spikes accepted by the operator, 2026-11-14 (Section 9). The spike reports are done ([spike-link.md](spike-link.md), [spike-display.md](spike-display.md), [spike-database.md](spike-database.md)), and the task breakdowns of this folder hold the work. Version 0.4 (2026-11-28) adds LNK-010 to LNK-028 and the open decisions OD-LNK1 to OD-LNK7 (Section 4.1.1), from the mesh VPN sweep of 2026-11-28 (the note "Ideas from Mesh VPN" of the business vault). They are not approved. Version 0.4 also adds LNK-029 and OD-LNK8 (Section 4.1.2) from the remote access sweep of 2026-11-28 (the note "Ideas from Remote Access" of the business vault); they are not approved. Version 0.5 (2026-12-02) records the decisions of OD-LNK2 (R-587), OD-LNK3 (R-648), OD-LNK4 (R-584), OD-LNK5 (R-586), OD-LNK6 (R-588), OD-LNK7 (R-585) and OD-LNK8 (R-629): LNK-010 to LNK-029 are approved as changed, and they are not built. |
| Base | Branch `main` at `baa7eeeb`. All paths and requirement IDs in this plan are on that branch. |
| Related | [design-spec.md](../../spec/design-spec.md) Sections 3, 4.1, 4.2, 7, 13; [vpn-plan.md](../vpn-plan.md); `docs/procedures/setup/vpn.md`; <https://github.com/tailscale/tailcat>; <https://github.com/No-Instructions/Relay> |

This document obeys the writing rules in Section 0 of the design specification.

## 1. Purpose and scope

### 1.1 Purpose

Today an operator must set up a VPS, Headscale, a domain and the Tailscale client before Anima
works. This plan gives a second way to run Anima: the operator installs one application and
creates a hub on that computer. The operator installs nothing else.

The plan does not remove the current way. Headscale and the VPS stay as an install mode, beside
the link (ruling OR-1).

### 1.2 Target flow

1. The operator installs the Anima application (DMG or Linux package).
2. On the first start, the operator selects "Create a hub on this computer".
3. The operator makes the operator account: password and TOTP.
4. The hub shows an invite: a QR code and a text.
5. On each other computer, the operator installs Anima, selects "Join a hub" and gives the invite.

### 1.3 The three install modes

The three modes use the same hub and the same link. Only the location of the hub changes.

| Mode | Hub location | Relay | Operator pays |
| --- | --- | --- | --- |
| Free | In the application, on the operator's computer | The public relays of Tailcat's default map (rate limit) | Nothing |
| Self-host | Docker Compose on the operator's server or home lab | Public relays, or the operator's relay. Approved, not built (R-672; HUB-006 to HUB-009): by default a relay on the server; a server that cannot be one gives the person a choice | Their own server |
| Hosted | One isolated hub for each account, on the shared pool of Anima (HM-R4, 2026-11-16; before that: one VPS for each customer) | Anima relay: no speed limit up to 500 GB of relayed traffic a month; above that, the relay is slower and there is no extra charge | Nothing below a usage line, then a subscription (HM-R3) |

The hosted mode is the default of the first run (HM-R1). Its plan is
[hosted-mode.md](../../proposals/hosted-mode.md). The prices and the costs are in the business
vault.

### 1.4 What "one click" cannot remove

- The operator must make an account (password and TOTP).
- macOS shows the Local Network permission prompt when the hub first connects to a LAN device.
- The hub computer must stay on. Section 4.8 (stay awake) helps with this.

### 1.5 Ideas that this plan does not take

| Idea | Reason |
| --- | --- |
| Tailscale (`tsnet`) or Headscale in each application | A control server needs a public HTTPS address. A hub behind NAT has none without port forwarding. |
| A Tailcat client in the browser | All traffic goes through the relay until Tailcat has WebRTC. vpn-plan.md Section 1.3 gives the same reason. |
| RDP and VNC as a function of the paid mode only | A Linux hub has them through `guacd`. The source is open. The gap is a platform limit, not a tier. |
| `guacd` in a Linux virtual machine in the application | Large and fragile. |

## 2. Rulings and constraints

| ID | Source | Effect on this plan |
| --- | --- | --- |
| Spec 4.1 | design-spec.md | "Anima does not supply remote access from the public internet." The link keeps this: the hub opens no inbound port. The text of 4.1 needs a delta. |
| NET-001, NET-002 | spec 4.1 | The hub permits clients by network address. With the link, the hub must permit clients by device key. Needs a spec delta. |
| NET-003 | spec 4.1 | The hub must not bind to a public interface. In the new mode the hub binds to loopback and the link only. |
| DNS-001, DNS-002 | spec 4.2.1 | `hub.anima.ing` and its certificate are not used in the new mode. The link authenticates the hub by its key. |
| VPN-003 to VPN-014, CHK-009 | spec 4.2 | They need Headscale and the LocalAPI proxy. They do not apply in the new mode. |
| VPN-006 | spec 4.2 | A site daemon is already planned for Wake-on-LAN. Item S7 extends it. |
| VPS-005 | spec 4.2 | A relay on the VPS is a VPS change. It needs operator confirmation in chat. |
| BLD-024 | spec 3 | A builder is bound to its VPN address. In the new mode it must be bound to its device key. |
| Spec 1.4 | design-spec.md | Anima has one operator. Shares (S14) and team hubs (S15) need members and a permission check on each operation. Needs a spec delta. |
| LOG-005, INT-003 | spec 3, 6 | The audit log and API keys assume one operator. With members, each record and each key must name its member. |
| R-062 | `docs/rulings.md` | The hub already runs SSH itself. Item S2 does the same for RDP and VNC. |
| R-076 | `docs/rulings.md` | No Windows work. RDP checks run against a second Mac. |
| MET-012, MET-013, MET-019 | spec 6 | The pattern for invites (single use, short life) and for a background service (LaunchAgent, systemd unit). |
| CON-001, K1, K2, K4 | `contracts/` | The schema, the database and the tunnel are frozen contracts. Each change needs a programme ruling. |
| Limits | AGENTS.md | 300 code lines for each file, 12 files for each folder. New domains are `link`, not `tailcat`, so that names are operator nouns. |

## 3. Facts

Items 1 to 6 are from the Tailcat README and source at version `v0.7.0`. Items 7 to 10 are from
`main`. Items marked "not checked" must be checked in the spikes.

1. Tailcat is the Tailscale data plane without a control server: WireGuard, NAT traversal, DERP
   and a userspace TCP stack. It needs no account, no administrator rights and no route change.
2. Tailcat is a Go library and a CLI. The licence is BSD-3-Clause. It is before version 1.0.
3. A server has an address that holds its public key, its relay and a pre-shared key. A saved key
   gives a stable address. An address can be in a DNS TXT record.
4. The library has `Server.AllowClient`, `Server.PeerKey` and `Server.DisconnectClient`. Thus an
   application can keep its own list of permitted keys and revoke a key.
5. Tailcat carries TCP and UDP. It does not carry ICMP.
6. The public relays of Tailcat's default map have a rate limit and keep metadata logs. A relay cannot read
   the traffic. The operator can use a relay of their own (`derper`). The rate is not checked.
7. The hub uses PostgreSQL through `sqlx`. About 148 hub source files contain SQL calls. The amount
   of PostgreSQL-only SQL is not checked.
8. `guacd` runs RDP and VNC. It has no official macOS build. The client draws remote displays from
   the Guacamole protocol (GW-011, K4).
9. The hub is Rust. Tailcat is Go. The hub already uses a sidecar pattern (the LocalAPI proxy).
10. It is not checked whether the Headscale DERP on `hs.anima.ing` accepts a key that is not in
    the tailnet.

### 3.1 Lessons from Relay

Relay is a plugin for Obsidian (MIT licence). Each person keeps a private vault. A "relay" is a
named space that holds shared folders. A person can be in many relays. These facts are from its
README and its self-host guide.

| Relay fact | Lesson for Anima |
| --- | --- |
| The unit of sharing is a named space, not the vault. The owner adds folders to it. A member selects which shared folders to add. | A share is a named set of devices, not the hub. The owner adds devices. The member accepts the share. |
| One share key lets each holder join. The README says a removed user can join again with the key. | Do not use a key that many people hold. Each invite is for one person and one use (LNK-003). Each device has its own key, so removal is final (LNK-004). |
| The owner can destroy a relay. A member can leave and remove the local copy. | The owner revokes a share. A member can leave a share. Both remove the devices from the member's list. |
| Relay's control plane does login and permissions. A self-hosted server trusts tokens that the control plane signs. The guide says the control plane can thus make a token and reach a server on the public internet. | For the free mode and the self-host mode, the Anima account directory must only find hubs. It must never be able to give access. The hub alone decides who is permitted. For a hosted hub this changed on 2026-11-16 (HM-R2 of [hosted-mode.md](../../proposals/hosted-mode.md), OR-5): a sign-in to the account is sufficient for a device to join, so the directory gives access to a hosted hub. A second factor on each account is proposed (HM-D4), not ruled. |
| The guide tells self-hosters to keep the server on a private network (it recommends Tailscale). | The link gives this by default: the hub has no public port. |
| "We don't charge for privacy": self-hosting is in each tier. The paid tiers add users, devices for each user, storage, roles and single sign-on. The team tier has a price for each user. | The hosted mode sells capacity and team functions, not privacy. A team plan can have a price for each member. |
| Relay is local-first. It works offline and merges later. | A client with many hubs must show each hub's last data and its age when that hub is not available (NET-004). |
| The plugin and the server are open source. The login, permissions and billing server is not. | A possible split for Anima: the application and the hub are open; the account directory and billing are not. This is a business decision. |

## 4. Work items

### 4.1 S1. The link (Tailcat transport)

A small Go program, `anima-link`, is in the application bundle, the hub image and the CLI. On the
hub it listens and sends each stream to the hub on loopback. On a client it gives a local port
that goes to the hub.

Proposed requirements (prefix `LNK`). Section 5 of [s1-link-tasks.md](s1-link-tasks.md) holds the text that S1 builds to, with the changes of the spike. LNK-001 to LNK-009 stay proposals until the spec delta (OI-2):

- **LNK-001.** The hub must have one saved link key. The hub address must stay the same after a restart.
- **LNK-002.** The hub must accept a link only from a device key in its list of permitted keys.
- **LNK-003.** An invite must hold the hub address and a code. The code must be 128 random bits,
  expire after 15 minutes and work only once (as MET-012).
- **LNK-004.** The operator must be able to see each permitted device and revoke it. Revocation
  must close the open link of that device.
- **LNK-005.** A client key must expire after 180 days (as VPN-003). The client must renew it
  while the key is valid.
- **LNK-006.** The hub and the client must show if the link is direct or relayed (as VPN-005).
- **LNK-007.** The operator must be able to set a relay of their own, and a domain name that holds
  the hub address. A name only finds the hub; LNK-002 still applies. A relay can have one node or
  more; two relays are the same relay only when they have the same nodes in the same order
  (HMD-077). When the link is given a relay that is not the one that it saved, it must not stop
  with an error. It must start on its saved relay and tell its devices the next address. It must
  switch when each device that connected in the last 30 days has read it, or after 7 days. When
  the link then does not start on the new relay 3 times in 10 minutes, and no device has connected
  there, it must go back to the relay of before (HMD-079 to HMD-081). The operator can still
  replace a relay by force; the devices then cannot follow. A paid hosted hub uses a relay that
  Anima.ing runs ([hosted-mode.md](../../proposals/hosted-mode.md) Section 6.13, HMD-075).
  This text is approved (R-667).
  *Approved (R-670; HM-D34 of [hosted-mode.md](../../proposals/hosted-mode.md), R-672):* in place of the
  sentence about a paid hosted hub: a hosted hub, paid or free, uses by default a relay that Anima.ing runs; a
  self-hosted hub uses by default a relay that its own server runs; a hub uses a public relay only when its owner
  chooses it.
- **LNK-008.** The invite, the keys and the pre-shared key must not be in logs or command lines (LOG-007).

### 4.1.1 Proposed from the mesh VPN sweep (2026-11-28; LNK-010 to LNK-028 approved as changed)

The mesh VPN sweep of 2026-11-28 read 18 mesh VPN and network tools in their source (the note "Ideas from Mesh VPN" of the business vault).
Each status was checked against `origin/dev` at `9491da4dd`. Each requirement in this section is Not approved, except
LNK-010 to LNK-028, which the rulings of OD-LNK2 to OD-LNK7 (2026-12-02, each named in its row of the table
below) approve as changed. A requirement that
changes the link wire or the device record also changes the contract of the link, and that needs
a ruling (CON-001). "Copy" means that the code can come in with its licence notice. "Port" means
the same logic, written again in Go, Rust or Svelte. "Idea" means the design only. Nothing here is
legal advice.

Device lifecycle (OD-LNK2; approved as changed by R-587 on 2026-12-02). LNK-011 is built first. A ruling on the change of the contracts comes first (CON-001): the wire and the device record of the link, and the new fields and actions of K1 (pause, resume, last seen, versions, renewal after expiry):

- **LNK-010.** Approved as changed (R-587, OD-LNK2). The operator must be able to pause a permitted device and resume it. A pause must close the open streams of the device in the same write (LNK-004). The hub must keep the key, the address, the name and the history of a paused device. A resume must need no new invite. The operator can give a date when the pause ends. The hub must count the connection attempts of a paused device. Source: tonarino/innernet@fac1a65 `server/src/lib.rs:625-650` (MIT, port); openziti/ziti@10d219f `controller/model/identity_manager.go:650-698` (`DisabledUntil`; Apache-2.0, port). Today: the device record in `link/devices/list.go` has the key, the name, the address, the permitted time, the expiry and the next key only.
- **LNK-011.** Approved as changed (R-587, OD-LNK2). It is built first of LNK-010 to LNK-014. Each link device row must show the last time that the device was seen, an Online or Offline mark and the time since it connected. The hub must compute the three from one online rule and one clock, the rule of HMD-047. The device list must have the filter All, Online and Offline. A paused device (LNK-010) shows Paused. Source: wg-easy/wg-easy@19abcf0 `src/shared/utils/time.ts:1-13` (one rule for the card, the filter and the metrics; AGPL-3.0-only, idea); GoodiesHQ/headscale-admin@8121555 `src/lib/cards/node/NodeLastSeen.svelte:12-30` (GPL-3.0, idea). Today: `ListedDevice` in `crates/hub/src/fleet/link/model.rs` has `seen`, but the GraphQL type `LinkDevice` does not give it.
- **LNK-012.** Approved as changed (R-587, OD-LNK2). A link device must send the version of `anima-link`, the version of the link protocol, its OS and its architecture when it connects. The hub must keep them on the device row, with the first and the last connection. The hub must keep a lowest version of `anima-link`, by the rule of ROL-061 of [daemon-and-hub-update-plan.md](../daemon-and-hub-update-plan.md) for the desktop application and `anima` (R-561): a constant of the program of the hub, which only a release that breaks an older link raises. It can have a value for each OS. Below it, the hub must refuse each function that needs the newer version and say why (it fails closed). The hub must list the devices that are older than the minimum. Source: DefGuard/defguard@ba842b4 `crates/defguard_version/src/client.rs:1-48`, `crates/defguard_core/src/version.rs:12-110` (AGPL-3.0 outside `enterprise/`: idea only); zerotier/ZeroTierOne@899352e `nonfree/controller/protobuf/member_status.proto:11-25` (source-available, non-commercial: idea only). Today: the hub device has the OS, the distribution and the daemon version; the link record has none of them.
- **LNK-013.** Approved as changed (R-587, OD-LNK2). The hub must send an event for a link device key that expires in 30, 14, 7 and 1 days, only while the device did not renew it (LNK-005). The device row must show the expiry and the last renewal. Use the code of VPN-010 (`crates/hub/src/fleet/vpn/warnings.rs`), which already warns at 1, 7, 14 and 30 days. Source: tailscale/tailscale@1477913 `util/syspolicy/pkey/pkey.go:130` (one warning 24 hours before; BSD-3-Clause, idea).
- **LNK-014.** Approved as changed (R-587, OD-LNK2). The operator must be able to renew a link device whose key expired less than 30 days ago (as VP-12 for the VPN). A device must be able to roll its key at any time while the key is valid, for example after a key may have leaked. This changes the rule of the link today, which refuses a renewal before the last 30 days (`link/devices/renewal.go`, `renewal_not_due`); the renewal of LNK-005 in the last 30 days stays. A computer that is set up again must be able to join again with the same record when the operator permits it. Source: openziti/ziti@10d219f `controller/model/authenticator_manager.go:658-700` (`ReEnroll`; Apache-2.0, port). Today: the renewal while the key is valid (LNK-005) and the re-enrolment of the daemon record by an install code (R-360) are built.

Machines for a short time (OD-LNK3; approved as changed by R-648 on 2026-12-02). A ruling on the change of the contracts comes first (CON-001): the arguments of `createLinkInvite` and `createComputerInstall` and the fields of `LinkDevice` in K1, the control wire of the link, and the one-time claim of R-360, which carries the lifetime and the tags:

- **LNK-015.** Approved as changed (R-648, OD-LNK3). An invite (LNK-003) and an install code (R-360) can give the machine a lifetime: a number of hours, or its removal a number of minutes after its presence stream ends. The lifetime of the machine is not the expiry of the code: each limit is set apart. The hub keeps the deadline on the device record, a rejoin of LNK-014 sets it again, and the sweep of the link (`link/hublink/revoke.go`) checks it, so that a restart of the hub or a rejoin cannot remove the wrong record. At the end, the hub must remove the key from the permitted list, remove the Device row of the hub with its daemon token and its checks, and write an event. R-363, which keeps the Device row of the hub when the removal script runs on the computer, does not apply to the end of a lifetime. The task sets a limit on the list of retired keys and addresses (`link/devices/retired.go`), so that many short machines do not make it grow without end. Source: juanfont/headscale@00822e6 `hscontrol/db/node.go:334-480` (BSD-3-Clause, port; there the timers are in memory and carry a generation). This is the half of the link. The half of the VPN is VPN-024 of [vpn-plan.md](../vpn-plan.md) (R-504).
- **LNK-016.** Approved as changed (R-648, OD-LNK3). The operator can make a pack of a number of invites or install codes, each for one machine and one use, with names from a template (for example `ci-1`, `ci-2`) and tags that the operator selects, for example `role:ci`. One invite never admits more than one machine: the code gives the temporary key of the device (`link/invites/invite.go`), and the hub ends the invite at its first use (`link/hublink/enrol.go`). The device row must show which invite or install code admitted the device, by its fingerprint. An API key cannot make an invite or an install code (D-23). Source: tailscale/tailscale@1477913 `feature/oauthkey/oauthkey.go:70-78` (a credential makes one tagged key for each machine, never reusable; BSD-3-Clause, idea); gravitl/netmaker@26c04fa `models/enrollment_key.go:47-63` (uses and tags; Apache-2.0 outside `pro/`, idea; there the uses or the time is enough, not both); openziti/ziti@10d219f `controller/model/enrollment_mod_ca.go:272-299` (a template for the names; Apache-2.0, port). Today: an invite works one time in 15 minutes (LNK-003), and the install code takes a name only.

Diagnostics (OD-LNK4; approved as changed by R-584 on 2026-12-02). LNK-019 is built first, because the link already reads its data. A ruling on the change of the contracts comes first (CON-001): the fields of `LinkDevice` in K1, and on the link wire the report of the device to the hub and the lines of remote diagnostics:

- **LNK-017.** Approved as changed (R-584, OD-LNK4). When the wall clock jumps (the computer slept), the device link must probe the hub at once, and connect again only if the hub does not answer. The link sends no new line on the presence stream for this: the hub ends the stream at each line that is not "here" (`link/presence/presence.go`), so a new line would close the stream of an older hub. Source: octelium/octelium@63e788c `client/octelium/commands/connect/suspend.go:28-84` (Apache-2.0, port); netbirdio/netbird@f9f6bc5 `shared/signal/client/grpc.go` (BSD-3-Clause, idea). Today: the device probes the hub each 15 s and waits 5 s for an answer, and after a failure it registers again and opens its presence stream again (`link/devicelink/devicelink.go`, `link/devicelink/presence.go`); the hub stops showing Connected 45 s after the last "here" line (HM-T11). The device does not see a jump of the clock.
- **LNK-018.** Approved as changed (R-584, OD-LNK4). `anima-link` on the device must check the network and say why its path is relayed: UDP is blocked, IPv4 or IPv6 is missing, a hard NAT (the mapping changes with the address), and the latency to each relay. It sends the result to the hub, and the device page shows it in one line. The check calls the netcheck of `tailscale.com` with no port mapper. The build refuses the port mapper (`link/build.sh`, D-11), so the check does not report UPnP, NAT-PMP or PCP; the build tags of Tailcat leave out the check of a captive portal. The public address of the device does not go to a team hub. The hub API comes first, then a command of `anima`, then an MCP tool (CMD-030). Source: tailscale/tailscale@1477913 `net/netcheck/netcheck.go:91-131` (BSD-3-Clause, called as a dependency) and `cmd/tailscale/cli/netcheck.go:183-217` (BSD-3-Clause, idea for the output). Today: the client shows direct or relayed (LNK-006), not the reason.
- **LNK-019.** Approved as changed (R-584, OD-LNK4). It is built first of LNK-017 to LNK-020. The hub must read the bytes sent and received and the last handshake of each device from the Tailcat status that the link reads now (`Status()` of Tailcat gives the status of the peers of `tailscale.com`). The counters can start again at zero when a device connects again, so the hub keeps the differences and gives totals. The device row must show the bytes of each device. `/metrics` must give the path, the latency and the bytes of each device, with labels that do not change often (INT-002), for example the link address, which stays across a renewal. The latency of a device comes only from a report of the device, because only the device measures it (`link/tunnel/path.go`). Source: tailscale/tailscale@1477913 `ipn/ipnstate/ipnstate.go:268-280` (BSD-3-Clause; the type of a dependency, read). Today: the hub link gives the path and the relay of each device, and no code counts relayed traffic ([hosted-mode.md](../../proposals/hosted-mode.md)).
- **LNK-020.** Approved as changed (R-584, OD-LNK4). The device page can have remote diagnostics: a debug trace for one device that stops by itself after 10 minutes, a switch that forces the relayed path and stops by itself, and an export of the logs of the link as one file. The owner of the device must first turn on remote diagnostics on the device; until then the device refuses each request. The link must first keep its log: today `anima-link` does not set the log of the library (`DebugLogf`), and on macOS its service has no log file. The export masks the IP addresses and holds no secret (LOG-007, LNK-008). Source: netbirdio/netbird@f9f6bc5 `client/internal/engine.go:1455-1510` (a remote job only when the device permits it), `client/anonymize/anonymize.go` (the mask of addresses) and `client/cmd/debug.go:75-82` (a trace for a time) (BSD-3-Clause, port); firezone/firezone@eb27367 `rust/gui-client/src-tauri/src/logging.rs:288-330` (the export as one file; Apache-2.0, port); openziti/ziti@10d219f `ziti/cmd/edge/trace_identity.go:55-113` (Apache-2.0, idea).

History and lists (OD-LNK5; approved as changed by R-586 on 2026-12-02). LNK-022 is built first. The link must send to the hub the joins, the renewals, the connections and the refused keys, which today go only to the log of the link (`link/hublink/enrol.go`). A ruling on the change of the contracts comes first (CON-001): that feed on the link wire, and the new fields, arguments, kinds of notification and subject of retention of K1:

- **LNK-021.** Approved as changed (R-586, OD-LNK5). The hub can keep a history of the link connections of each device: the start, the end, the reason of the end, the endpoint, the bytes and each change of path. Their name is "link connections", not sessions: a Session is a remote access connection (design specification Section 2). On a hub with one operator the history is on by default. The rule for a team hub waits for the roles of its members (S15). The endpoint is the public address and port of the device, which is data about its place, so the history is a subject of retention (D-25), with a default of 30 days, not a fixed time. Source: openziti/ziti@10d219f `controller/event/sdk.go:24-80` (online and offline events of each identity; Apache-2.0, port); DefGuard/defguard@ba842b4 `migrations/20251218140442_[2.0.0]_initial.up.sql:225-281` (a row for each connection, with its endpoint and bytes; AGPL-3.0, idea); tailscale/tailscale@1477913 `types/netlogtype/netlogtype.go:17-31` (BSD-3-Clause, port; for the bytes of a time window only). The relay log of a paid hosted hub stays with HMD-084.
- **LNK-022.** Approved as changed (R-586, OD-LNK5). It is built first of LNK-021 to LNK-023. The hub must write an event, with its actor, for each change of membership: a device is admitted, is paused, is removed, renews its key, connects for the first time. An invite admits a device by itself (LNK-003), so no device waits, and the invite already writes an event when the operator makes it. For an event that a device causes, the actor kind is Hub (LOG-012, LOG-013), and the event names the device. The operator must be able to send these events to a notification channel, as new kinds of notification on the rule of NOT-021 of the [design specification](../../spec/design-spec.md): the notification names the change and the actor, never a value. The hub must keep a bounded list of the keys that the link refused recently, with the number of attempts and the last time, in one counter for each key and cause (unknown, retired, paused, expired); that counter is also the count of attempts of LNK-010. The list marks each key "announced": the link refuses a key before the client proves that it holds it (`link/UPSTREAM.md`), so a person with the address of the hub can make any key show. Source: tailscale/tailscale@1477913 `net/connreject/connreject.go:90-127,155-260` (BSD-3-Clause, port; it counts refused packets, so a count of refused keys is new); openziti/ziti@10d219f `controller/event/authentication.go:25-101` (failed sign-in events with a reason; Apache-2.0, port); zerotier/ztchooks@530ea93 `types.go:13-27` (the event kinds; MPL-2.0, idea; only a saved copy was read, so the commit is not verified).
- **LNK-023.** Approved as changed (R-586, OD-LNK5). The link device list must have a search, filters for the state (Online, Offline and Paused, of LNK-010 and LNK-011) and for the expiry, a sort by the name, the last time seen and the expiry, and pages that the server makes, in the client, in `anima link devices`, in the MCP tool `anima_link_devices` and in GraphQL. The pages are as in the other lists of K1: `first` and `after`, with at most 200 rows (`crates/hub/src/fleet/devices/page.rs`). A revoke of more than one device must be one change: if one key is not found, nothing changes. The link does it with a new verb that takes many keys and writes its lists one time, and the hub writes one audit entry for each device (LOG-005) in one transaction. The revoke of many devices needs a login token (D-23) and is not an MCP tool (MCP-005); `anima link revoke` takes many keys and asks for confirmation (CMD-024). The mockups of the settings change with it (PLN-019). Source: wg-easy/wg-easy@19abcf0 `src/shared/contracts/client.ts:97-105`, `src/server/features/vpn/clients.ts:264-303` (the revoke of many in one transaction) and `src/app/components/Clients/BulkActions.vue` (AGPL-3.0-only, idea).

The client (OD-LNK6; approved as changed by R-588 on 2026-12-02):

- **LNK-024.** Approved as changed (R-588, OD-LNK6). The tray of the desktop application must show the state of the link: connecting, connected, relayed, sign in again, down. It is the one tray of the application, with the lines of stay-awake (AWK-004) and of CLI-006, and its design must fit all of them. "Sign in again" comes from the device itself: its own link key expired, or the hub refused its token. The link cannot give it, because a refused device gets no answer (`link/UPSTREAM.md`). The operator can copy the link address of this device and its fingerprint, never the address of the hub, which is a secret (LNK-008). The tray gives a menu of the devices with their state. The web view of the application gives that list to the shell, because the shell does only the work of the OS; when the window is closed, the menu says when the list was read. Source: firezone/firezone@eb27367 `rust/gui-client/src-tauri/src/gui/system_tray.rs:94-165,220-221,329-349` (the states, the lines to copy and the menu of devices; Apache-2.0, copy; on Linux it uses `ksni`, not the tray of Tauri); tailscale/tailscale@1477913 `client/systray/systray.go:259-283,318-324,576-590` (the states, "This Device" and a copy of the address; BSD-3-Clause, port). Do not copy the icons of other products. Today: the only tray is the stay-awake tray (AWK-004, `apps/desktop/src-tauri/src/stay_awake/tray.rs`).
- **LNK-025.** Approved as changed (R-588, OD-LNK6). Two pages end on proof. (a) On the page of the operator who made the invite, the invite waits for the new device and ends on "<name> is online, direct or relayed", from the last time seen and the path of LNK-011. (b) The join page on the new device keeps its four steps (`apps/client/src/routes/welcome/join/steps.ts`), shows the version of `anima-link` (LNK-012), and ends when the hub answers. A step that fails must show its own message, a Copy action and a Retry action for that step. Copy and Retry are the design of Anima. The mockups of the join page (the mobile mockup and `first-run`) change with it (PLN-019). Source: firezone/firezone@eb27367 `elixir/lib/portal_web/live/getting_started.ex:336-400` (the wait on the page that invited; Elastic License 2.0: idea only). Today: the invite page shows the code, Copy and the time left, and does not wait for the device (`apps/client/src/lib/link/InviteCode.svelte`); on the join page only the step of the hub fails with one fixed message after 60 tries, a Retry of the steps after the join exists, and no step has Copy.

Guards (OD-LNK7; approved as changed by R-585 on 2026-12-02). LNK-027 waits for a hook in Tailcat:

- **LNK-026.** Approved as changed (R-585, OD-LNK7). Where the OS offers it, the link must seal the device key to the machine: with the TPM on Linux, and with the Keychain on macOS. A copy of the state folder on a different machine, for example a cloned virtual machine, then cannot start as that device. An identity of the OS, such as `/etc/machine-id`, is only a hint, because a full clone of a virtual machine copies it too. The hub must show "one key from two places" when two connections with the same key replace each other (`link/presence/presence.go`). A report of the device about a copy is a change of the link wire (CON-001). Not verified: how a TPM or the Keychain acts in a cloned virtual machine. Source: tailscale/tailscale@1477913 `feature/tpm/tpm.go:167-219` (the state sealed with a key of the TPM; BSD-3-Clause, port); firezone/firezone@eb27367 `rust/gateway/debian/postinst:9-15` (an identifier for one application, made from `/etc/machine-id`; Apache-2.0, idea); yggdrasil-network/yggdrasil-go@2c7f050 `contrib/systemd/yggdrasil-default-config.service:1-14` (a key made at the first start only, with no check for a clone; LGPL-3.0, idea). An invite works one time (LNK-003), so an image that was made before the join holds no key.
- **LNK-027.** Approved as changed (R-585, OD-LNK7). The link must not advertise the addresses of Docker bridges, of virtual Ethernet pairs and of other tunnels. It finds them by the type of the interface on the host (a bridge, a veth, a tun or utun, a WireGuard interface), not by its name, because inside a container the interface is `eth0`. A filter by a range of addresses is only an option that the operator turns on, because 172.16.0.0/12 is also a range of real local networks. Tailcat has no hook for this: it advertises each local address to its peers (`tailcat.go`, `onEngineStatus`), and its only setting omits all local addresses. LNK-027 waits for such a hook, asked from upstream or found by the check of v0.8.0 (task T15 of [s1-link-tasks.md](s1-link-tasks.md)); Anima does not fork Tailcat (`link/UPSTREAM.md`). The harm today is probes that are lost and perhaps a slower choice of path: the probes are sealed with keys, so the address 172.17.0.1 of a different host cannot become a wrong path. Source: slackhq/nebula@12d7350 `allow_list.go:37-58` (MIT, port; Nebula leaves out Docker only in the example `examples/config.yml:91-104`, not by default); EasyTier/EasyTier@ea2d6be `easytier/src/common/network.rs:130-242` (the type of an interface on Linux and macOS; LGPL-3.0, idea); zerotier/ZeroTierOne@899352e `service/OneService.cpp:4594-4650` (it skips interfaces by their name, and leaves out Docker only by a list that the operator sets; MPL-2.0, idea).
- **LNK-028.** Approved as changed (R-585, OD-LNK7). The unit of the link must say that it is ready (systemd `Type=notify`) when its local port and its control socket listen, not when the hub answers, and must give the status "waiting for the hub" until the hub answers. The signal "the hub answers" comes from the verb `status` of the control socket (`link/cmd/anima-link/device.go`). The command `anima link wait` (CMD-040 of [cli-mcp-plan.md](../cli-mcp-plan.md)) reads it, and an optional one-shot user unit `anima-link-online` runs that command, as `tailscale-wait-online.service` does. The user unit does not name `network-online.target`. On macOS the LaunchAgent has no protocol for readiness, and `anima link wait` is the signal there. Source: tailscale/tailscale@1477913 `cmd/tailscaled/tailscaled.service:20` and `ipn/ipnserver/server.go:529-531` (ready when the local API listens), `cmd/tailscaled/tailscale-wait-online.service:1-12` and `cmd/tailscale/cli/wait.go:75-131` (BSD-3-Clause, copy). Today: `link/unit/unit.go` writes `Type=simple` with `Restart=always` and `RestartSec=10`, so a readiness that waited for the hub would make a device that starts with no network fail its start and start again each 10 s.

| ID | Question | Recommendation |
| --- | --- | --- |
| OD-LNK1 | Does task T15 of [s1-link-tasks.md](s1-link-tasks.md) move the Tailcat pin from the pre-release of 2026-11-05 to the release v0.8.0 of 2026-11-22, with the `tailscale.com` line of `link/go.mod`? It changes the result of D-2 there. | Decided (R-532): A2. T15 moves the pin to v0.8.0 and the `tailscale.com` line that it requires, as D-2 already orders. Before the merge T15 checks the build tags of v0.8.0 (proxy support stays out, or is recorded), adds a pinning test that `Close` returns after many short connections, and passes the pinning tests. `Hybrid` stays off. |
| OD-LNK2 | Do you approve the device lifecycle of the link, LNK-010 to LNK-014 (pause, last seen, client version, expiry events, renewal after expiry), with the change to the link contract (CON-001)? | Decided (R-587, operator, 2026-12-02: "d"): yes, as changed. The lowest version of LNK-012 follows ROL-061 (a constant of the program of the hub, raised only by a release that breaks an older link), and DefGuard is an idea only. LNK-014 lets a device roll its key at any time while it is valid, and says that this changes the renewal window of the link today. LNK-013 reuses the warnings of VPN-010. LNK-011 is built first. The ruling on the contracts covers K1 as well as the link. The row said, 2026-11-28: Yes. Seven of the 18 tools can pause a device, and most show the last time seen. Today a lost laptop needs a revoke and a new join. Build LNK-011 first: the hub has `seen` already. |
| OD-LNK3 | Do you approve LNK-015 and LNK-016 (a lifetime, uses and tags for invites and install codes) for the link only, with no change to R-055? | Decided (R-648, operator, 2026-12-02: "D"): yes, as changed. The VPN half is VPN-024 (R-504), not R-055. Uses come from a pack of single-use invites or install codes with names from a template, because one invite gives one temporary key. The expiry of the code and the lifetime of the machine are apart, and "one job" is dropped. The deadline is kept on the device record and checked by the sweep of the link. The record names the invite or install code that admitted the device, and no API key (D-23 stays). The end removes the Device row of the hub, its daemon token and its checks, and the list of retired keys has a limit. A ruling on K1, the link wire and the claim of R-360 comes first (CON-001). The row said, 2026-11-28: Yes. 14 of the 18 tools have machines for a short time. On the link, an agent or CI machine keeps a key for 180 days and leaves a dead row. |
| OD-LNK4 | Do you approve the diagnostics LNK-017 to LNK-020 (stall check, netcheck, bytes for each device, remote diagnostics)? | Decided (R-584, operator, 2026-12-02: "D"): yes, as changed, with LNK-019 first. LNK-017 adds only the probe after a jump of the clock, with no new line on the presence stream. LNK-018 runs in `anima-link` on the device, without the port mapper (D-11 stays), and keeps the public address of the device off a team hub. LNK-019 reads the bytes and the handshake that the link has, keeps differences, and takes the latency from the device. LNK-020 needs the consent of the device, a kept log, masked addresses and a relay switch that stops by itself. Paid relay bandwidth is a cost of hosted hubs only. A ruling on K1 and the link wire comes first (CON-001). The row said, 2026-11-28: Yes, in this order. A relayed path is the main complaint about reliability, and it uses paid relay bandwidth. |
| OD-LNK5 | Do you approve LNK-021 (session history, turned on by the owner of a team hub), LNK-022 (membership events and refused keys) and LNK-023 (search, pages and one revoke for many devices)? | Decided (R-586, operator, 2026-12-02: "D"): yes, as changed, LNK-022 first. The link sends a feed to the hub. LNK-021 is "link connections", on by default on a hub with one operator, a subject of retention (D-25), with the endpoint named as data about the place; the rule for a team hub waits for S15. LNK-022 has no state "waits", gives the actor kind Hub to the events of a device, builds on NOT-021, and marks refused keys "announced", in one counter with LNK-010. LNK-023 has the pages of K1, the MCP tool, and a revoke of many with a login token only, not in MCP, through a new verb of the link. A ruling on the link wire and K1 comes first (CON-001). The row said, 2026-11-28: Yes. LNK-022 first: the notification channels exist. |
| OD-LNK6 | Do you approve LNK-024 (the link in the tray) and LNK-025 (a join that ends on proof)? | Decided (R-588, operator, 2026-12-02: "D"): yes, as changed. LNK-024: one tray with stay-awake and CLI-006; the copy gives the link address of this device and its fingerprint, never the address of the hub (LNK-008); "Sign in again" comes from the expiry of the key of the device or a refused token; the web view gives the menu of devices, which says when it was read. LNK-025 is two pages: the invite waits for the new device and ends on "<name> is online, direct or relayed" (LNK-011), and the join page keeps its four steps and adds the message, Copy and Retry of each failed step; the mockups change with it. The row said, 2026-11-28: Yes. |
| OD-LNK7 | Do you approve LNK-026 (clone guard), LNK-027 (no Docker addresses) and LNK-028 (ready only when the hub answers)? | Decided (R-585, operator, 2026-12-02: "D"): yes, as changed. LNK-026 seals the device key to the machine where the OS offers it (a TPM, the Keychain), with the identity of the OS only a hint, and the hub shows "one key from two places"; a report of the device needs a ruling (CON-001). LNK-027 filters by the type of the interface, with ranges only as an option, and waits for a hook in Tailcat, with no fork. LNK-028 is ready when the local port and the control socket listen; "the hub answers" comes from `status`, which `anima link wait` and an optional unit `anima-link-online` read. The row said, 2026-11-28: Yes. |

### 4.1.2 Proposed from the remote access sweep (2026-11-28; LNK-029 approved as changed)

From the remote access sweep of 2026-11-28 (the note "Ideas from Remote Access" of the business vault). LNK-029 is approved as changed
(R-629, OD-LNK8, 2026-12-02). It waits for a hook in Tailcat.

- **LNK-029.** Approved as changed (R-629, OD-LNK8). The link must bind its UDP socket to the physical network interface, so that a TUN proxy or a VPN on the computer that takes all traffic does not capture the direct path. It finds the physical interface by leaving out the `utun`, `tun`, `tap` and WireGuard interfaces, not by the default route: with such a proxy on, the default route is the interface of the proxy. It binds again at each change of the network, so that the socket does not stay on an old interface. On Linux a binding to a device needs a privilege (`CAP_NET_RAW`) that the user unit of the link does not have; whether a newer kernel permits it without the privilege is not verified. When the link cannot bind, it uses the socket as today and says so, and the device page says why the path is relayed, from the report of LNK-018 (CON-001). Tailcat turns off this binding for the whole process (`netns.SetEnabled(false)`, because a binding to the default interface loses loopback UDP) and has no hook for sockets. So LNK-029 waits for such a hook, asked from upstream together with the hook of LNK-027, or found by the check of v0.8.0 (task T15 of [s1-link-tasks.md](s1-link-tasks.md)); Anima does not fork Tailcat. The task adds a check to [need-human-testing.md](../../need-human-testing.md) (PLN-014): on a Mac with one TUN proxy (Clash or sing-box), the path before and after the binding, and a change of network while the link is bound. Source: tailscale/tailscale@1477913 `net/netns/netns_darwin.go:39-110,295-310` and `net/netns/netns_linux.go:91-160` (the binding of a socket to an interface; BSD-3-Clause, port); slackhq/nebula@12d7350 `udp/udp_darwin.go:210-222` (a binding cleared after a change of the network; MIT, port); EasyTier/EasyTier@ea2d6be `easytier/src/common/network.rs:130-242` (a filter for physical interfaces; LGPL-3.0, idea); the documents of RockDesk (proprietary; idea only; vault idea rockdesk-22).

| ID | Question | Recommendation |
| --- | --- | --- |
| OD-LNK8 | Do you approve LNK-029 (the UDP socket of the link on the physical interface)? From the remote access sweep of 2026-11-28. | Decided (R-629, operator, 2026-12-02: "d"): yes, as changed. LNK-029 waits for a hook in Tailcat, asked with the hook of LNK-027 or found by T15, with no fork. It finds the physical interface by leaving out tunnels, not by the default route, binds again at each change of the network, and on Linux without the privilege uses the socket as today and says so. The reason of a relayed path comes from the report of LNK-018. The check with one TUN proxy on a Mac becomes an entry of need-human-testing.md (PLN-014). Tailscale and Nebula are sources beside RockDesk. The row said, 2026-11-28: Yes, after a check with one TUN proxy on a Mac: a captured direct path is relayed with no reason that a person can see. |

### 4.2 S2. Remote display without `guacd`

The hub connects to RDP and VNC devices itself, as it does for SSH. The hub keeps the Guacamole
protocol to the client, so that K4 and the client do not change. `guacd` stays behind the same
interface as a fallback, for each protocol and platform, until the native path is proved.

The hub on a Mac must ship with remote display (OR-7). It can ship with one protocol first, RDP
or VNC, the one that spike K-B shows to work best. The second protocol follows.

Risks: RDP coverage of the library (IronRDP); Apple Screen Sharing uses its own login and
encodings; the hub must encode screen updates well; a parser fault must not be in the process
that holds credentials, so sessions run in a worker process.

### 4.3 S3. Database without a separate server

The hub in the application cannot ask the operator to install PostgreSQL. The application starts
a bundled PostgreSQL itself (OR-6). The hub SQL does not change. SQLite is not used.

The work is: the bundle and its size, the data folder and its location, start and stop with the
hub service (S4), an upgrade of the data folder between PostgreSQL versions, and the backup (S9).

### 4.4 S4. The hub as a background service

The hub must run when the application window is closed and must start at login. Use the
LaunchAgent and systemd user unit pattern of the metrics daemon (MET-019). The Tauri shell
installs and removes the service.

### 4.5 S5. Access rules by device key

Replace address rules with key rules in the new mode: NET-001, NET-002, BLD-024 and the daemon
token path. The hub listens on loopback and the link only. This item has a security tag.

### 4.6 S6. First run

The first start shows three choices: "Sign in" (hosted), "Join a hub" and "Create a hub on this
computer". It then makes the operator account and shows the invite. It must also give recovery
for a lost hub key and a lost TOTP device. One DMG holds all three choices.

### 4.7 S7. Site daemon

A hub at one site cannot reach the LAN of a different site without a subnet router. The Anima CLI
in site mode is a link server that permits only its site subnet. It runs ping checks and
Wake-on-LAN inside the site and reports to the hub (fact 5, VPN-006). A device then has a site and
a LAN address, not a VPN name.

### 4.8 S8. Stay awake

The hub does no checks while its computer sleeps. The application gets a "Stay awake" control
with two levels.

Requirements (prefix `AWK`). The design specification Section 3.13 holds AWK-001 to AWK-008 as approved and built; it wins over the text below:

- **AWK-001:** The control must have three states: off, "Keep awake" and "Keep awake with the lid closed".
- **AWK-002:** "Keep awake" must stop idle sleep of the computer. The display can sleep.
- **AWK-003:** "Keep awake with the lid closed" must keep the computer on when the operator
  closes the lid.
- **AWK-004:** The control must be in Settings and in the menu bar or tray item of the hub.
- **AWK-005:** When the computer is the hub and the control is off, the application must tell the
  operator that checks stop during sleep.
- **AWK-006:** On battery power, the application must be able to turn the control off below a
  battery level that the operator sets.
- **AWK-007:** When the application or the hub service stops, the computer must return to its
  normal sleep behaviour.

Platform notes (not checked; check in the S8 task):

| Platform | Keep awake | Lid closed |
| --- | --- | --- |
| macOS | A power assertion (as `caffeinate`). No administrator rights. | Needs a system power setting (`pmset disablesleep`) and thus administrator rights once. A closed laptop also gets hot. |
| Linux | A `systemd-logind` sleep inhibitor. | A `handle-lid-switch` inhibitor. The desktop policy can refuse it. |

Both levels are in the first version (OR-8). AWK-003 is the only item in this plan that can need
administrator rights. It must be one short set-up step that the operator starts; it is never a default.

### 4.9 S9 to S12. Operation

- **S9. Hub update and backup.** The hub in the application updates with the application. The
  operator selects a backup location (a folder or R2).
- **S10. Export and import.** A hub can move between the three modes with its devices, checks,
  history and keys.
- **S11. Relay and domain settings.** The Settings rows for LNK-007.
- **S12. Packaging.** Sign and notarize `anima-link` and the hub in the macOS bundle (UPD-011).
  Make the Linux package.

### 4.10 S13 to S15. Many hubs, shares and team hubs

Each person keeps their own hub. Hubs never connect to each other. The application joins them
for the person who uses it. This plan does not take hub-to-hub federation.

**S13. One application, many hubs.** The client holds a link to each hub that the person can use.
The CLI already has contexts for this.

Proposed requirements (prefix `MHB`, free on `main`):

- **MHB-001.** The client must be able to hold more than one hub. Each hub has its own link key, account and session.
- **MHB-002.** The device list must show the devices of all hubs, with a group and a filter for each hub.
- **MHB-003.** The client must show the state of each hub: connected, relayed, or not available with the age of its data.
- **MHB-004.** A search, a notification and a session must name the hub that it comes from.
- **MHB-005.** The client must never send data or credentials of one hub to a different hub.

**S14. Shares.** A hub owner gives a named set of devices to a person who is not a member of the hub.

Proposed requirements (prefix `SHR`, free on `main`):

- **SHR-001.** A share must have a name, a list of devices and one level: view, use sessions, or manage.
- **SHR-002.** The owner must invite one person to a share with an invite as LNK-003. The invite must work once.
- **SHR-003.** A person with a share must see only the devices of that share, and only the data of those devices.
- **SHR-004.** A person with a share must never get a device credential. The hub opens each session (R-062).
- **SHR-005.** The owner must be able to change a share, remove a person and revoke a share. Open sessions of that person must close.
- **SHR-006.** A person must be able to leave a share. The devices must go from their list.
- **SHR-007.** The audit log must name the person for each action through a share (LOG-005).
- **SHR-008.** A share can have an end date. After that date the hub must refuse the person.

**S15. Team hub.** More than one person is a member of one hub. Each member can also have a
personal hub in the same application (S13).

Proposed requirements (prefix `MBR`, free on `main`):

- **MBR-001.** A hub must have members. Each member has a role: owner, admin or member.
- **MBR-002.** Each member must have their own password, TOTP and device keys.
- **MBR-003.** The hub must check the role of the member for each operation.
- **MBR-004.** Only an owner can add or remove an admin, export the hub, or delete the hub.
- **MBR-005.** A hub must always have one owner or more.
- **MBR-006.** Each API key and each audit record must name its member (INT-003, LOG-005).

**Hosted mode and shares (OR-9).** The business position is that a hosted hub does not store the
credentials for interactive sessions; the client supplies them for each session ("split
custody"). SHR-004 needs the hub to hold the credential. For now, the plan is that a device on a
hosted hub cannot be in a share. The operator will look at this again when the result of the
accelerator applications is known. Shares on a free or self-host hub are not affected.

S14 and S15 use one permission model: a person, a scope and a level. A share is a scope of some
devices. A role is a scope of the hub. Build the model once, in S14.

## 5. Spikes first

Three spikes decide if the plan is possible. Each spike is a throwaway branch and a short report.

| Spike | Question | Stop condition |
| --- | --- | --- |
| K-A. Link | How often is the link direct? How does a relayed RDP session feel? Does the Headscale DERP accept link keys (fact 10)? | Relayed sessions cannot be used, and a relay of our own does not correct this. |
| K-B. Remote display | Can the hub show Apple Screen Sharing and one RDP host through the native path, with clipboard and resize? Which protocol works best first (OR-7)? | Neither protocol is acceptable. Then bundle `guacd` for macOS instead. |
| K-C. Database | Does a bundled PostgreSQL start, stop and upgrade cleanly on macOS and Linux, with no administrator rights? What is its size in the bundle? | A bundled PostgreSQL is not practical. Then the operator must rule again on SQLite. |

## 6. Order and dependencies

```text
K-A, K-B, K-C (parallel)
   └─> S1 link ─┬─> S5 access rules ─> S6 first run ─┐
       S3 db  ──┴─> S4 hub service ──────────────────┼─> Free mode, one site
       S2 remote display (Linux hub can ship with guacd first)
       S8 stay awake (no dependency; can ship at any time)
   Free mode, one site ─> S7 site daemon ─> S9 to S12 ─> Self-host package ─> Hosted mode
   S1 link ─> S13 many hubs ─> S14 shares (permission model) ─> S15 team hub ─> Hosted team plan
```

S13 needs only the link. It changes the client and no hub rule. S14 is the first item that ends
the one-operator rule of spec 1.4.

S8 has no dependency on the link. It is useful today for a computer that runs the metrics daemon
or a builder.

### Optional internet exits (operator, 2026-12-14)

| Task | Work | State |
| --- | --- | --- |
| LINK-EXIT | Choose an online Link device for system routing. The hub authorizes the caller key and the desktop manages the routing adapter. Support existing nodes and Linux nodes on the operator's Vultr account. Test loss of a peer, name resolution, IPv4 and IPv6. Check OS routing separately from proxy traffic. | Done (736430f1e). Live route and Vultr verification remain open under Internet exits in [human testing](../../need-human-testing.md). |
| LINK-EXIT-CLOUD | Default Extensions to a grid. Let a desktop switch show System VPN in navigation and keep its globe with the floating panel. The switch does not change routing or billing. Show Anima Cloud as the managed VPN service. Infrastructure suppliers have no extension tile or switch. Keep existing direct orders separate. Keep Quick Connect free of purchases and preserve existing orders. Use account-scoped Cloud resource discovery for managed VPN locations and plans. Let the operator review a managed VPN request, follow the approved server, connect by its verified Link key and release it from the app. Operator clarification 2026-12-17. Share account-scoped discovery and reviewed order status across the CLI and opt-in MCP. Keep approval and provisioning with the operator. | Branch `vpn/managed-exits-1217` at `9e74920b9` implements account-scoped review, explicit start, recovery, verified Link peer selection and removal. Added account-scoped CLI discovery and order status plus opt-in read-only MCP tools. WebKit used a simulated account. Local Link enrollment and retirement tested. Pending review, integration and hosted acceptance. Production remains disabled. |

## 7. Risks

| Risk | Effect | Answer |
| --- | --- | --- |
| Tailcat is before version 1.0 | Its interface can change | Pin one version. Keep `anima-link` small. |
| Tailscale changes or stops the free relays | The free mode has no relay | LNK-007. Document a relay of our own. |
| The key list replaces tested Headscale rules | A fault opens the hub | Security review of S1 and S5. Tests for each rule of LNK-002 to LNK-005. |
| Two transports to maintain | More test cost | Accepted (OR-1). Keep the hub unaware of the transport where possible. |
| The hub is on a laptop | Gaps in checks | S8, and AWK-005 tells the operator. |
| Members and shares end the one-operator rule | Each operation needs a permission check; one missed check shows data to the wrong person | One permission model (Section 4.10). A test for each operation with each level. Security review of S14 and S15. |
| A member's client holds links to many hubs | A fault can mix data of two hubs | MHB-005. Each hub has its own key, session and cache. |
| Relayed traffic on hard networks (carrier NAT, mobile) | Slow remote display | Show the path (LNK-006). Offer the hosted relay. |

## 8. Acceptance criteria

1. On a Mac with no Tailscale client, the operator installs Anima, creates a hub and adds a
   device on the same LAN. The operator installs nothing else.
2. A second computer on a different network joins with an invite and opens an SSH session.
3. A second use of the invite fails. A revoked device cannot connect, and its open link closes.
4. The hub has no open inbound port on a public interface.
5. With "Keep awake" on, the hub writes check results for 8 hours with no gap while the computer is idle.
6. The current install mode (VPS and Headscale) passes its existing gates with no change.
7. One client shows the devices of two hubs in one list. When one hub is off, its devices show their age.
8. A person with a share opens a session to a shared device and cannot see its credential or a
   device outside the share.
9. After the owner removes that person, their open session closes and a new connection fails.

## 9. Operator rulings (2026-11-14)

| ID | Question | Ruling |
| --- | --- | --- |
| OR-1 | Does the link replace Headscale, or stay beside it? | Beside it. |
| OR-2 | Is this a new phase in spec Section 9? | Yes. |
| OR-3 | May the three spikes start? | Yes. |
| OR-4 | Is S13 (many hubs) in the first free version? | Yes. |
| OR-5 | Does Anima get an account directory at `anima.ing` for "Sign in"? | Yes, for the hosted mode. It must only find hubs (Section 3.1). Changed on 2026-11-16 (HM-R2 of [hosted-mode.md](../../proposals/hosted-mode.md)): for a hosted hub, a sign-in to the account is sufficient for a device to join. The free mode and the self-host mode keep this ruling. The directory and billing code are not open source. |
| OR-6 | Database: bundled PostgreSQL or SQLite? | Bundled PostgreSQL. |
| OR-7 | Does the Mac hub ship without RDP and VNC first? | No. It ships with remote display: RDP or VNC, the one that works best first. |
| OR-8 | Is "Keep awake with the lid closed" in the first version? | Yes, both levels, with an easy set-up step. |
| OR-9 | Shares and split custody on a hosted hub | For now, no shared devices on a hosted hub. Look again after the accelerator results. |

## 10. Open items

| ID | Item | Owner |
| --- | --- | --- |
| OI-1 | The three spike reports (Section 5). Done: [spike-link.md](spike-link.md), [spike-display.md](spike-display.md), [spike-database.md](spike-database.md) | Spike sessions |
| OI-2 | The spec delta for a new phase (OR-2): Sections 4.1, 4.2 and 9, and the `LNK`, `AWK`, `MHB`, `SHR` and `MBR` requirements | After the spike reports |
| OI-3 | Split custody for the hosted mode: the size is about one large work package. It is not planned in this document. | Operator, with the business session |
| OI-4 | macOS: does "Keep awake with the lid closed" need administrator rights? (Section 4.8). Answered: yes, once ([s8-stay-awake-tasks.md](s8-stay-awake-tasks.md), facts F-2 and F-3) | S8 task |
