---
kind: Plan
state: In progress (R-451, operator, 2026-11-23)
evidence: The operator asked on 2026-11-23 to make VNC and RDP work on the same Mac from one Anima installation. The installed app reached the Mac over VNC on port 5900. The same Mac refused a connection on port 3389, and HMD-049 excludes macOS from the Link allowlist for that port.
---

# Bundle a macOS RDP host with Anima

Progress is in the plan register in [work-plan.md](../work-plan.md), Section 9. Version 1.1, 2026-12-02. Serves row 4.16, One-click install, and Reach. Version 1.1 adds MRDP-006 to MRDP-012 and OD-MRDP3 to OD-MRDP6 from the remote access sweep of 2026-11-28 (the note "Ideas from Remote Access" of the business vault). They are not approved, except MRDP-006 and MRDP-007, which R-NEW-maccapture (OD-MRDP3, 2026-12-02) approves as changed.

## Goal

An operator can use both VNC and RDP to reach a Mac after installing only Anima. The RDP host runs within the logged-in user's session. The app shows how to grant macOS permission and which connection is ready. The existing device row holds both connections.

[One-click task S2](../plans/one-click/s2-rdp-tasks.md) gives the hub an RDP client. This proposal covers the host on the Mac. [Hosted mode](../proposals/hosted-mode.md) owns HMD-049, the device-local list of ports through Link.

## Requirements

**MRDP-001.** Include and sign the RDP host in the Anima desktop package. Start it as the signed-in macOS user. Enable it only after a person on that Mac chooses RDP setup. An update must preserve the person's choice.

**MRDP-002.** Use public macOS APIs to capture the logged-in desktop and control it. Ask for Screen Recording and input permission during setup. If either is absent, show the missing permission, offer to open System Settings, and keep RDP unavailable. Keep enable, status and stop actions in the same local setup. An operator can keep Apple's VNC Screen Sharing on.

**MRDP-003.** Require TLS with Network Level Authentication and a dedicated RDP credential. Store the host credential and private key in the local credential store. Reuse the hub's existing certificate check and RDP credential flow. The hub cannot enable the host, consent for the Mac or read its private key.

**MRDP-004.** Listen on loopback. Change HMD-049 so Link can carry RDP to a macOS device only after local opt-in and readiness of the bundled host. Link must verify the connected peer audit token against the signed desktop bundle identity before it opens the route or forwards a new stream. A listener already on port 3389 is a setup error. Closing the route must also end active RDP sessions. VNC on port 5900 is independent.

**MRDP-005.** For the first release, show the active display and accept keyboard and pointer input through the existing Anima gateway. Show a local indicator while a remote session is active. Login-window access, additional displays, audio, clipboard and file redirection are outside the first release.

### From the remote access sweep (2026-11-28; MRDP-006 and MRDP-007 approved as changed, the rest not approved)

The remote access sweep of 2026-11-28 read the macOS hosts of Airhand and Sunshine in their source, and the documents of nine closed products (the note "Ideas from Remote Access" of the business vault). Each item here is Not approved, except MRDP-006 and MRDP-007, which R-NEW-maccapture (OD-MRDP3, 2026-12-02) approves as changed for task MRDP-T3. Task MRDP-T1 is in progress and can take an item that the operator approves before MRDP-T2. Nobody tested these items on a Mac.

**MRDP-006.** Approved as changed (R-NEW-maccapture, OD-MRDP3). Capture that survives. Task MRDP-T3, after MRDP-T2. The host must make the ScreenCaptureKit stream again when macOS stops it (the delegate of the stream), when the displays change, when the display sleeps, and when the Mac locks or unlocks. ScreenCaptureKit sends a frame only when the screen changes, and a sleeping display sends none, so the host wakes the display when a session starts and when it finds the display asleep (`IOPMAssertionDeclareUserActivity`). While a session is open, the host holds the power assertions against idle display sleep and idle system sleep (`PreventUserIdleDisplaySleep`, `PreventUserIdleSystemSleep`), and it releases them when the last session ends. It does not keep a closed laptop awake (`PreventSystemSleep`). If the stream cannot be made again within 10 s, the host ends the session with a reason, and the client shows the reason with Reconnect (RA-007); a session never waits on a frozen screen. The notice in an open session waits for RA-070 of the design specification (OD-74). Today: `crates/anima-rdp-host/mac_capture.m` makes one stream with no delegate (line 106), so a stop of the stream leaves the session waiting for a frame, and nothing holds the Mac awake for a capture. Source: sqlpxc/airhand@a608bb3 `client/src-tauri/src/host/capture/sck.rs:1-14,159,285-337` and `client/src-tauri/src/host/power.rs:1-40,186-240` (MIT, port with the notice); SunshineStream/Sunshine@738edb6 (GPL-3.0, idea only). Not verified on a Mac: that a lock or an unlock stops or stalls the stream of Anima's host. Idea 15 of the note.

**MRDP-007.** Approved as changed (R-NEW-maccapture, OD-MRDP3). A live permission list. Task MRDP-T3, after MRDP-T2, except the correction of the text, which MRDP-T1 takes. The setup of MRDP-002 becomes a screen of the desktop application, with its mockup first (PLN-019). It shows each macOS permission that the host needs with its state, and it reads the states again each 2 s while it is open. It uses the name of the pane that the installed macOS shows, from a table by version: "Accessibility" on macOS 26; "Device Control and Data Access" on 27.0 to 27.2 (from the release notes of TeamViewer 15.83.3; not verified on a Mac); and "System & App Protection Override" on 27.3, with the choice "At Any Time", not "Ask First", so that control works with nobody at the Mac. On 27.3 the pane also has the switch "Control Your Entire Mac and All Apps"; task MRDP-T2 checks on the Mac which choice the host needs, and the text follows that check. On a version that is not in the table, the text names no pane and says "Open System Settings". Screen Recording is headed "Screen & System Audio Recording", and only it needs a quit and a new start of Anima. MRDP-T1 corrects the text of the existing dialog for 27.3 now. Today: one dialog with two texts and links (`apps/desktop/src-tauri/src/link/rdp/host.rs:108-142`), and line 130 says "Accessibility" on each version. Source: dchapyshev/aspia@3e5e69c `source/host/ui/permission_dialog.cc:40-146` (GPL-3.0-or-later, idea only; it reads the states again each 1 s). The names of 27.3 were read on 2026-12-02 in the strings of System Settings on a Mac with macOS 27.3 (`SecurityPrivacyExtension.appex`, `Localizable.loctable`), not by opening the pane. The strings show that the anchors `Privacy_ScreenCapture` and `Privacy_Accessibility` still name these panes. Idea 20.

**MRDP-008.** Not approved (OD-MRDP4). The permission "Remote Desktop". The host can ask for the macOS permission "Remote Desktop" (`kTCCServiceRemoteDesktop`, anchor `Privacy_RemoteDesktop`) in place of Screen Recording, so that macOS does not ask again on a Mac with nobody at it. It needs an administrator and a new start of Anima. Splashtop, TeamViewer and Jump Desktop ask for it. Not verified: if macOS gives it to an application that is not on a list of Apple. Source: the documents of Splashtop (vault note "Ideas from Splashtop"); the pane was seen on a Mac with macOS 27.3. Idea 20.

**MRDP-009.** Not approved (OD-MRDP5). Lock at the end. When the last remote session to the Mac ends, the host must lock the Mac after a grace of 30 s for a reconnect. It must not lock while a different session is open. The operator can set it off for the Mac. Source: sqlpxc/airhand@a608bb3 (MIT, copy). Idea 6.

**MRDP-010.** Not approved (OD-MRDP5). A privacy screen. During a session, the host can make each screen of the Mac dark for a person at the Mac, with a window that the capture leaves out. It blocks local input except the events that the host sends. It must end the privacy screen before it locks the Mac (MRDP-009). Source: sqlpxc/airhand@a608bb3 `client/src-tauri/src/host/virtual_display/curtain.rs:14` and `block.rs` (MIT, port; its gamma method fails on M5 Pro and M5 Max with macOS 26); the Mac host of Chrome Remote Desktop in Chromium (BSD-3-Clause, port: a window that the capture leaves out and that stops on local input). Idea 26.

**MRDP-011.** Not approved (OD-MRDP6). Who is connected. The local indicator of MRDP-005 must list each connection, as a person or an agent, with Disconnect for each and Disconnect all. The hub sends the kind of the holder to the host. Today: no code for the indicator, and the tray item is fixed. Source: sqlpxc/airhand@a608bb3 (MIT, idea: a list, Disconnect all, a safety code that both sides compare); dchapyshev/aspia@3e5e69c (GPL-3.0-or-later, idea: Disconnect for each session). Idea 23.

**MRDP-012.** Not approved (OD-MRDP6). Tests from known faults. Before MRDP-T1 merges, its tests must have a case for each security advisory of Sunshine that applies to an RDP host. Source: the 15 security advisories of SunshineStream/Sunshine (vault idea sunshinestream-sunshine-09; the idea of the tests only).

## Decisions

| Decision | Question | Result |
| --- | --- | --- |
| OD-MRDP1 | Which Macs are in the first proof? | Apple Silicon first. Evaluate Intel after the first proof (R-451). |
| OD-MRDP2 | Does RDP stay on after the app window closes? | Yes, for the current logged-in user, with an immediate local Stop action. Stop at logout (R-451). |
| OD-MRDP3 | Do you approve MRDP-006 (capture that survives) and MRDP-007 (a live permission list with the pane names of macOS 27)? From the remote access sweep of 2026-11-28. | **Decided (R-NEW-maccapture, operator, 2026-12-02: "d"):** yes to both, as changed, in a new task MRDP-T3 after MRDP-T2; MRDP-T1 takes only the corrected text for macOS 27.3. Sunshine and Aspia are ideas only (GPL); the port is from Airhand (MIT). The host makes the stream again after a stop, a change of the displays, sleep, a lock or an unlock; it wakes the display at the start of a session and holds the idle-sleep assertions until the last session ends, with no closed-lid assertion; it ends the session with a reason when the stream is not back within 10 s (RA-007); the notice waits for OD-74. The live list is a screen with its mockup, read again each 2 s, with the pane names by version, the switch of 27.3 checked in MRDP-T2, and "Open System Settings" on a version that is not known. The row said, 2026-11-28: Recommendation: yes, in MRDP-T1 before MRDP-T2. A frozen or black screen with no error is the first fault that the host will meet. |
| OD-MRDP4 | Which permission does the host ask for? (A) Screen Recording only, as today. (B) "Remote Desktop" (MRDP-008) when macOS gives it, else Screen Recording. From the remote access sweep of 2026-11-28. | Open. Recommendation: (B), after a check on a Mac that macOS gives it to Anima. |
| OD-MRDP5 | Do you approve MRDP-009 (lock at the end) and MRDP-010 (a privacy screen)? From the remote access sweep of 2026-11-28. | Open. Recommendation: yes for MRDP-009 now. MRDP-010 after MRDP-T2: the gamma method fails on new Macs, so it needs a check on more Macs. |
| OD-MRDP6 | Do you approve MRDP-011 (who is connected) and MRDP-012 (tests from the advisories of Sunshine)? From the remote access sweep of 2026-11-28. | Open. Recommendation: yes, both before the first release of the host. |

## Proof and work order

1. The [loopback proof](../research/bundled-macos-rdp/loopback.md) sent a captured test window through IronRDP and the installed Anima gateway. It also checked authentication, certificate pinning and input delivery to the host.
2. Prove screen frames and keyboard and pointer events on a Mac with public permissions. Start with one controlled display and measure the time to the first frame. If the OS requires an Apple entitlement, record that before choosing the signing design.
3. Add the host to the signed bundle and wire local setup and the Link allowlist. Verify deny by default, an occupied port, absent permission, restart, revocation and simultaneous availability of VNC and RDP.
4. On this Mac, use the same Anima device entry to connect over both protocols. Check RDP drawing and input from another device. Record the live result through the human test list.

## Tasks

| Task | Work | State |
| --- | --- | --- |
| MRDP-T1 | Bundle the Apple Silicon host, connect native capture and input, and add device-local setup and Link admission (MRDP-001 to MRDP-005). | In progress. Implementation is on the task branch and awaits the signed-bundle check. R-NEW-maccapture adds one change: the permission text names the pane that the installed macOS shows (MRDP-007). |
| MRDP-T2 | Run the signed bundle on a Mac, with VNC and RDP through the same device entry. Record the live result. | Not started. See the bundled macOS RDP entry in the human test list. |
| MRDP-T3 | Make the capture survive a stop, a change of the displays, sleep, a lock and an unlock, keep the Mac awake during a session, and add the live permission screen (MRDP-006, MRDP-007, R-NEW-maccapture). The screen needs its mockup first (PLN-019). | Not started. After MRDP-T2. |

## Sources

- [IronRDP server library](https://docs.rs/ironrdp-server/0.13.0/ironrdp_server/) and [upstream server example](https://github.com/Devolutions/IronRDP/blob/master/crates/ironrdp/examples/server.rs).
- [Apple ScreenCaptureKit](https://developer.apple.com/documentation/ScreenCaptureKit) and [persistent capture entitlement](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.persistent-content-capture).
