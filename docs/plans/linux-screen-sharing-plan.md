---
kind: Plan
state: Approved
evidence: Approved by R-475 (operator, 2026-11-28): LVS-001 to LVS-010 and tasks LVS-T1 to LVS-T5; LVS-D1 and LVS-D2 decided. LVS-T1 to LVS-T4 are integrated on dev; their live check HT-209 remains open. R-NEW-wayvncbundle approves LVS-012 to LVS-019 and tasks LVS-W1 to LVS-W3. The operator chose the direction in chat on 2026-11-28 ("ideally the user doesn't have to touch anything"), after the VNC session to pop-os failed.
---

# Plan: screen sharing on Linux with no credential to type

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: a support session of 2026-11-28 on pop-os (Pop!_OS 24.04, COSMIC, krfb 23.08 through the
RemoteDesktop portal, reached through the link).
Version: 3. Date: 2026-12-02.
Status: the header of this document holds the state (PLN-020). History: Draft (2026-11-28); Approved by R-475 (2026-11-28). Version 2 (2026-11-28) adds LVS-011 and OD-LVS1 from the remote access sweep of 2026-11-28 (the note "Ideas from Remote Access" of the business vault); they are not approved.
Map: [work-plan.md](../work-plan.md). It serves Section 4, row 4.16 (one-click install). It touches the
one-click remote display ([one-click-plan.md](one-click/one-click-plan.md),
[s2-vnc-tasks.md](one-click/s2-vnc-tasks.md)), the link ports of the hosted mode
([hosted-mode.md](../proposals/hosted-mode.md) HMD-048, HMD-049) and the daemon. This plan owns LVS-001 to LVS-019.
Identifiers: LVS-001 to LVS-010 and LVS-012 to LVS-019 approved; LVS-011 not approved.

## Problem

A VNC session to a Linux computer works only when two values agree that the operator sets by hand:
the password of the VNC server on the computer, and the VNC user name and password on the device
record of the hub. On 2026-11-28 the session to pop-os failed three times in a row:

1. The device record had a VNC user name. The gateway then allows only Apple's sign-in (security
   type 30). krfb offers only the VNC password (type 2). The gateway ended the session with
   "the device offers no sign-in method the gateway has", and the client showed only
   "Gateway error". [s2-vnc-tasks.md](one-click/s2-vnc-tasks.md) already lists this text
   as a known gap.
2. After the user name was cleared, the password on the device record did not agree with the
   password of krfb. The operator typed it again and it still did not agree. The gateway's VNC
   password answer was checked against a known answer and is correct; the stored value was wrong.
3. krfb keeps a generated password that has letters and digits that look the same (`l`, `1`, `O`,
   `0`). It is easy to type incorrectly.

The operator had to clear a field, find a password in a file over SSH and type it on a second
computer. The operator's direction: the user does not touch anything.

## Recommendation

The daemon on the Linux computer owns the VNC credential. When the operator turns on screen sharing
for that computer (the button of R-079), the daemon makes a new random password, writes it into the
VNC server's configuration, restarts the server, and sends the password to the hub over its own
signed-in connection. The hub stores it as the device's VNC credential, with no user name. The
operator never sees, types or stores the password.

The link already proves to the computer that a connection comes from its hub, and the computer
already decides which ports the hub may reach (HMD-049). So the password guards only against other
programs and users on the same computer and its network. A random password that nobody types is
enough for that, and it never is the operator's login password.

## Requirements

- **LVS-001.** On Linux, the screen-sharing button turns on VNC with no user name. A user name that
  is already stored for VNC on a Linux device is removed when the button runs.
- **LVS-002.** The daemon detects a supported VNC server on the computer: krfb through the
  RemoteDesktop portal (KDE, COSMIC); the bundled WayVNC backend extends this to a compatible existing Hyprland session (LVS-012 to LVS-019, operator, 2026-12-02). The bundled path requires no separate installation. For a desktop that uses krfb, a missing krfb still gives the package name in one sentence.
- **LVS-003.** The daemon makes a new password of 8 random characters from a set with no look-alike
  characters. 8 is the longest password that VNC password sign-in uses.
- **LVS-004.** The daemon writes the password in the format of the server (for krfb:
  `KStringHandler::obscure` into `krfbrc`, `desktopPassword` and `unattendedPassword`, with
  `noWallet=true` and `allowUnattendedAccess=true`), then restarts the server's user unit.
- **LVS-005.** The daemon sends the password to the hub on its signed-in connection. The hub
  stores it as the device's VNC credential, in the same vault as a credential that an operator
  types. The password is in no log, error or metric (LOG-007), on the daemon and on the hub.
- **LVS-006.** The daemon sends a new password when the operator asks for one ("Make a new
  password" on the device page) and when it finds that the server's password is not the one it
  wrote. The hub replaces the old one.
- **LVS-007.** When the computer is reached through the link, the VNC server listens on loopback
  only, if the server can do that. If it cannot (krfb listens on each address), the daemon keeps a
  firewall rule that admits the port only on the VPN interface, and the device page says so.
- **LVS-008.** A device that offers only the VNC password while the device record has a user name
  ends with: "This VNC server does not use a user name. Clear the user name, or use Turn on screen
  sharing again." The hub sends a reason code for it; the client does not show "Gateway error" for it.
- **LVS-009.** A refused VNC password ends with: "The computer refused the VNC password. Use Turn on
  screen sharing again to make a new one." on a device whose password came from the daemon.
- **LVS-010.** The `anima` command and the MCP tool can start the screen-sharing setup of a device.
  No command or tool returns the password (CMD-030; the MCP rule of
  [cli-mcp-plan.md](cli-mcp-plan.md) Section 7).
- **LVS-011.** Not approved (OD-LVS1). On KDE, the daemon can give krfb the RemoteDesktop permission of the
  portal before its first start, with the permission store of `flatpak` (`flatpak permission-set
  kde-authorized`, as Sunshine does), so that no person must accept the dialog at the computer. It does
  this only after a person at the computer turns it on there, because it skips the consent dialog. The
  daemon also checks again when a desktop session starts after the daemon. COSMIC and GNOME have no such
  permission, so the first limit below stays for them. Source: SunshineStream/Sunshine@738edb6
  `src/platform/linux/portalgrab.cpp:695-760` (GPL-3.0, port with the notices). From the remote access
  sweep of 2026-11-28 (the note "Ideas from Remote Access" of the business vault, idea 35).

- **LVS-012.** The Linux app bundles a pinned private WayVNC executable and its required libraries. No separate installation is required. Anima updates the bundle with the app and does not alter a user's existing WayVNC configuration.
- **LVS-013.** The host attaches only to the logged-in user's existing Hyprland session. It checks actual capture, input and clipboard protocols and reports missing capabilities. RDP bridging, headless sessions and pre-login access are outside this scope.
- **LVS-014.** The local Screen sharing choice controls start and stop. Off closes tunnel access and stops the managed server. Pending remote setup or credential refresh must not override local consent.
- **LVS-015.** The server binds only loopback and requires a generated private VNC credential, published through the existing signed-in daemon report. No credential enters command arguments, the settings file, UI, logs or metrics.
- **LVS-016.** Ready requires the managed process, its listener and authentication verification. Missing resources, protocol failures, port conflicts, process exit and credential publication failure leave access closed.
- **LVS-017.** The host shares an existing output. Output selection and changes must not create a display or a new desktop session.
- **LVS-018.** The package contains pinned source versions and hashes, build inputs and the redistribution notices of each bundled library. Linux packaging verifies the private dependency closure.
- **LVS-019.** Support is not verified until recorded live checks cover authentication refusal and success, capture, keyboard and pointer, clipboard, monitor changes, reconnect, stop/start and update of the installed bundle.

## Limits

- The first start of krfb on COSMIC or KDE still shows the portal's permission dialog once, on the
  computer. A person at the computer must accept it. After that the restore token of the portal
  removes the dialog. A remote-only first setup is not possible with the portal.
- VNC password sign-in is weak: DES with 8 characters. It is acceptable only inside the link or the
  VPN, which this proposal keeps as the only way in (LVS-007).

## Open decisions

| ID | Question | Decision |
| --- | --- | --- |
| LVS-D1 | Does the daemon carry the patched krfb plugin (portal restore token) for krfb 23.08, or does it need krfb 24.02 or later, which has the restore token? | Decided (R-475): Anima carries the patched plugin for a krfb with no restore token; krfb 24.02 or later uses its own. |
| LVS-D2 | Which servers in the first release? | Decided (R-475): krfb first. Extended by the operator on 2026-12-02 to bundled WayVNC for an existing Hyprland session, tasks LVS-W1 to LVS-W3. |
| OD-LVS1 | Do you approve LVS-011 (permission for the KDE portal before the first start, after a yes at the computer)? From the remote access sweep of 2026-11-28. | Open. Recommendation: yes, after the security review. It removes the limit "needs a person" on KDE only, and only after a yes of a person at the computer. |

## Interfaces

R-475 adds these to K1 ([schema.graphql](../../contracts/schema.graphql)) and K8
([daemon-push.md](../../contracts/daemon-push.md) Section 11, the wire). All four tasks build against this text.

### K1 additions (LVS-T1 adds them to `contracts/schema.graphql`)

```graphql
enum ScreenSharingSetupState {
  "The hub holds the request; the daemon has not answered yet."
  PENDING
  "The daemon set the VNC password of krfb and the hub stored it."
  SET
  "The computer has no krfb (LVS-002)."
  NO_SERVER
  "The daemon could not set the password."
  FAILED
}

type ScreenSharingSetup {
  state: ScreenSharingSetupState!
  requestedAt: DateTime!
  finishedAt: DateTime
  "One sentence for the operator; never holds the password."
  message: String
}

enum VncCredentialSource {
  "An operator typed it."
  OPERATOR
  "The daemon of the device set it (LVS-005)."
  DAEMON
}

# On type Device:
#   screenSharingSetup: ScreenSharingSetup   (null: never asked)
# On type VncSettings (Device.vnc):
#   credentialSource: VncCredentialSource    (null: no credential stored)

# Mutation:
#   "Asks the device's daemon to set up krfb with a new VNC password (LVS-001, LVS-006). Linux devices
#    with an enrolled daemon only; else VALIDATION. Sets vnc.enabled, port 5900, username null."
#   setUpScreenSharing(deviceId: ID!): ScreenSharingSetup!

# SessionEndReason gets:
#   "The VNC server offers no sign-in that uses a user name, and the device record has one (LVS-008)."
#   VNC_USER_NAME_NOT_USED
```

### K8 Section 11 (the wire; LVS-T1 is the hub side, LVS-T3 the daemon side)

- **Ask.** While a setup of the device is `PENDING`, the hub answers each accepted push with `200` and
  `Accepted` holding `"screenSharing": { "setUp": "<request id, a UUID>" }`, also when the batch had no
  `keys` member. A daemon that does not know the member ignores it.
- **Do.** A daemon that sees a request ID that it has not finished runs LVS-002 to LVS-004 once for that ID:
  find krfb, make the password, write `krfbrc`, restart `krfb.service` (user unit), and check that krfb
  listens on 5900.
- **Tell.** `POST /daemon/v1/screen-sharing/vnc`, bearer daemon token, body
  `{ "device": "<id>", "request": "<id or null>", "outcome": "set" | "no_server" | "failed", "password": "<8 chars>" }`.
  `password` is present only with `set`. Checks in the order of the key fetch (Section 9): bearer, size
  (4 KiB), JSON (`MALFORMED`), device (`WRONG_DEVICE`). A `request` that is not the open one is `409 STALE`.
  `request: null` with `set` is the replacement of LVS-006 and needs no open request. The answer is `204`.
  On `set` the hub stores the password as the device's VNC credential (source `DAEMON`), sets
  `vnc.enabled = true`, port 5900, username null, and finishes the request as `SET`. One audit entry, never
  the password. The password is a `daemon_core::wire::KeyValue`-style type: no `Debug`, `Display` or
  `Clone`, wiped on drop, in no log (LOG-007).
- **Gateway.** `anima-gateway` ends a VNC opening whose device offers no method allowed because the hub
  sent a user name with Guacamole status `0x0303` (CLIENT_FORBIDDEN). The hub maps that status on a VNC
  session to `VNC_USER_NAME_NOT_USED`.

## The patched krfb plugin (LVS-D1)

The plugin must be built from the same source as the installed krfb: it links to `libkrfbprivate` of that
build and to the KDE Frameworks 5 of the distribution. A file that the Linux daemon release carries would
fit only one build of one distribution. So task LVS-T3 keeps, in `crates/daemon/krfb/`:

- `restore-token.patch`: the change to `framebuffers/pipewire` of krfb 23.08 (portal `persist_mode` 2, the
  restore token kept in krfb's state file). It is the `diff -u` of the first computer's build.
- `build-restore-plugin.sh`: takes the source package of the distribution, applies the patch, builds the
  plugin and installs it at `~/.local/lib/krfb-qtplugins/krfb/framebuffer/pw.so`. It needs the build
  dependencies of krfb, which need the root password once.

When the daemon writes krfb's user unit, and `dpkg-query` gives a krfb older than 24.02, and that plugin
is installed, the unit sets `QT_PLUGIN_PATH` to its folder. With no plugin the daemon logs a warning, and
the portal asks for permission at each start of krfb. A unit that exists already is kept as it is.

Follow-up (not in a task yet): build the plugin in the release workflow for each supported distribution
build of krfb older than 24.02 (first: Ubuntu 24.04, `4:23.08.5-0ubuntu3`), carry it with the Linux daemon,
and let the daemon install the file whose krfb version agrees with `dpkg-query`.

## Tasks

| Task | Work | Done when | State |
| --- | --- | --- | --- |
| LVS-T1 | Hub API: a daemon call that sets the device's VNC password, with no user name; the reason code of LVS-008 and LVS-009 | Hub tests: the call stores the credential, the password is in no log; the gateway's `NoMethod` with a user name gives the new reason | Review (2026-11-29): integrated with LVS-T1 to LVS-T4 on the branch `lvs/integration`; waits for HT-209 (LVS-T5) |
| LVS-T2 | `anima` command and MCP tool to start the setup (LVS-010) | Command tests; the coverage test (CMD-031) passes | Review (2026-11-29): integrated with LVS-T1 to LVS-T4 on the branch `lvs/integration`; waits for HT-209 (LVS-T5) |
| LVS-T3 | Daemon: detect krfb, write the password, restart the unit, send it to the hub (LVS-002 to LVS-006) | Daemon tests with a temporary `krfbrc`: the written value reads back as the password with KDE's own reader | Review (2026-11-29): integrated with LVS-T1 to LVS-T4 on the branch `lvs/integration`; waits for HT-209 (LVS-T5) |
| LVS-T4 | Client: the button and the texts of LVS-001, LVS-008 and LVS-009 | Client tests; no field to type for a Linux VNC password | Review (2026-11-29): integrated with LVS-T1 to LVS-T4 on the branch `lvs/integration`; waits for HT-209 (LVS-T5) |
| LVS-T5 | Live check | A human check: a new Linux computer, one click, a VNC session with no typed credential | Not started |

## Bundled WayVNC tasks (operator, 2026-12-02)

The operator approved a pinned private WayVNC executable with its required libraries
in the Linux application. Anima starts and stops it as the logged-in user through
the Screen sharing control, with access through its authenticated tunnel. This
extends LVS-D2 for the existing Hyprland session. It does not include RDP bridging,
headless sessions or pre-login access. These tasks serve priority row 4.16 and do
not take the existing LVS-T1 to LVS-T5 claims.

| Task | Work | State |
| --- | --- | --- |
| LVS-W1 | Pin WayVNC and its dependency sources, record all redistribution notices, bundle a private executable and required libraries with Linux trial and release packages, update it with Anima | Built in `e2eb2b1ce`: pinned private runtime, Linux packaging and dependency notices. Ubuntu baseline build and clean-container smoke passed; installed package check is HT-NEW-wayvncbundle |
| LVS-W2 | Detect required Wayland protocols, manage the bundled server under the logged-in user, use the existing managed VNC credential and authenticated tunnel, stop it and close access when disabled; preserve existing krfb setup | Built in `e2eb2b1ce`: supervised local host, authenticated publication, local consent and tunnel lifecycle. Validation limits are in the runtime report; HT-NEW-wayvncbundle remains Open |
| LVS-W3 | Verify the bundled build on installed Hyprland and Guacamole: authentication refusal and acceptance, input, clipboard, monitors, reconnect, start/stop and upgrade. Record physical checks before claiming support | Partial: protocol advertisement and live private-server authentication/reconnect/stop checks passed in the runtime report. Installed Guacamole, input, clipboard, monitors and update checks remain Open in HT-NEW-wayvncbundle |

The partial automated evidence for LVS-W3 is [the bundled runtime check](../research/wayvnc-bundle-check.md). The physical compatibility check is HT-NEW-wayvncbundle and remains Open.

CMD-030: this backend reuses the existing K8 credential report, hub credential store,
VNC session API and the existing command/MCP setup surface. The internal daemon
stdio host is an OS process used by the desktop app, not a new hub operation. The
local Screen sharing choice remains a trust decision; no MCP tool grants it
(CLI plan Section 7). A remote setup request cannot replace a locally selected host.
