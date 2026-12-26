# The record of the mockup remote-files/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [remote-files/index.html](../remote-files/index.html)
- Owner: [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md) Section 6.12 (AXT-090 to AXT-102; task AX59); proposed, not approved
- Screens: [sessions](../../../apps/client/src/lib/sessions)
- State: Proposed
- Compared: Not compared
- Differences: None known. The mockup is drawn before the new screens. Frame 4 is an ASCII diagram. The SFTP panel in frame 2 is already built (RA-032); the new drop onto the session and onto a Code thread is not. The Code page is owned by [agent-threads.md](../../proposals/agent-threads.md); this mockup shows the intended drop only.

- Compared: `604615033005c35b07b1ad058daedba0366c678d` (2026-12-26, RA-006, RA-067, MOB-021). Compared shared session controls with the [desktop VNC menu](../devices-v2/index.html#vnc-input) and [compact SSH tab](../mobile/index.html#remote-controls). The shortcut keycaps are specific to VNC. The file panel and drop interactions are unchanged.

- Compared: `90de6e93229051e193ece48987191f557ac3acff` (2026-12-26, RA-006 and DEV-003). Combined the VNC controls with map recovery. The phone and desktop shortcuts retain their reviewed layout. The 800 px camera recovers on return but the enlarged list still clips. The map guard leaves terminal and remote file controls unchanged.

- Compared: `e9aaad05870ecc1e18510b51e4e706f4ba99a9dc` (2026-12-26, MOB-021). Reviewed the [VNC dock](../mobile/index.html#remote-dock) at 320 × 568 and 568 × 320 in WebKit with doubled text. The key opens shortcuts and the keyboard identifies typing. The field stays focused after rotation. Browser emulation leaves the native keyboard and home indicator unverified.

- Compared: `aecb425893d9675e6eeb32c1b4317639e4393f75` (2026-12-26, MOB-021). Reviewed the [VNC dock](../mobile/index.html#remote-dock) in WebKit at 320 × 568 and 568 × 320 with enlarged text. Display controls precede the paired shortcuts and keyboard. Tab reaches typing, Escape restores the key and the focus mark fits. Six browser checks passed. Native keyboard and safe areas still need device testing.

- Compared: `2b629c469eb1fc358f8a8e2f6aec281fdc4785f6` (2026-12-26, MOB-021). Reviewed the [phone VNC controls](../mobile/index.html#remote-dock) in WebKit at 390 × 844 and with doubled text at 320 × 568 and 568 × 320. The trackpad keeps the gesture icons and wheel clear. Shortcuts and typing share one edge with distinct touch targets. Six browser checks passed. Device keyboard and safe areas remain open.

- Compared: `93e9120f211ad514d66bef52579e6e4c36b56889` (2026-12-26, MOB-021). Reviewed the [VNC dock](../mobile/index.html#remote-dock) at 390px and with double text at 320px and 568px in WebKit. The arrows now mark the active wheel and the tap target stays distinct. Six checks passed. RDP retains its field style. Native keyboard and insets remain unverified.

- Compared: `6b4c0301b51daccd86e141c85761e93f2e0064c0` (2026-12-26, MOB-021). Enter and Backspace stay local during composition. All 28 focused touch checks passed. The same remote source on 91db379ed0 matched the three reviewed [VNC controls](../mobile/index.html#remote-dock) captures in WebKit at 320, 390 and 568px byte for byte. Native IME remains unverified.

- Compared: `2db9c46ccd5a1b4940f04138d2ed0f48347c7516` (2026-12-26, MOB-021). The [phone dock](../mobile/index.html#remote-dock) stays within 48px and keeps 44px targets. Reviewed WebKit 320px and 568px at double text and 390px at default. All 27 session and VNC browser checks passed, including iPhone emulation in both orientations. Native IME remains open.

- Compared: `c072370979e019e94694f738501eec73bf5be062` (2026-12-26, MOB-021). Checked the 48px [phone dock](../mobile/index.html#remote-dock) and the matching remote source in the combined a72c0f8554 build. All three WebKit phone images matched at 320, 390 and 568px. Native keyboard and insets remain unverified.

- Compared: `c383b3c1135f4a9590bf57398b1e0eba9b79c15b` (2026-12-26, MOB-021). At 320px with simulated 24px side insets all six actions fit and retain 44px targets. The 568px and 320px viewport captures matched across d808851f51 and c383b3c113 in WebKit. Each passed 30 browser checks. Device keyboard and safe areas remain open.

- Compared: `646d3306551da3ba83a87ba484f7c6b5d3fdd1a0` (2026-12-26, RA-007). The session tab and file transfer remain unchanged. The VNC refusal stays inside the session pane. At 320 px and 200% text the named copy action remains fully visible after denial, with Reconnect directly above. The two actions share a row on the standard 390 px screen.

- Compared: `a5550cc2f57ef77f1dbde2af1e563be0cf1537c0` (2026-12-26). WebKit on the 8ef4348c89 integration. The phone VNC input fades into the keyboard row and leaves room for all six targets. Remote file controls are unchanged. The input changes also passed 12 checks on combined b51feac482.

- Compared: `653e856820bb248c84a65ee7e753256943d47221` (2026-12-26). WebKit. The VNC typing cue starts beside the keyboard at 390px. At 320px with doubled text the icon remains visible with a focus mark. Landscape leaves more space for composing text. No changes to desktop attach or file controls. All 6 browser checks passed across three engines.

- Compared: `8ae17f30086c11392d60a4f6259de363dd5e5ea0` (2026-12-26). In phone WebKit the keyboard stays aligned when Type becomes Typing. At doubled text size the 320px field keeps the icon and the landscape field fits the cue. The VNC bar stays inside the screen.

- Compared: `f897059b38d42259b3ffd4bf525f1ecf1bcdf93c` (2026-12-26). WebKit. With two displays at 356px the OpenDyslexic typing cue keeps 8px clear of the rounded edge. At 390px the light keyboard remains aligned. 21 browser checks passed across three engines.

- Compared: `734badbda0e861bbf5ced34cba15def0b5fcd253` (2026-12-26). WebKit. The dock changes affect remote control only. At 320px the shortcut and keyboard share a boundary and Back remains separate from the display controls. 18 browser checks passed across three engines.

- Compared: `1e8c99993a363ee3d4e1eddd239c4a6a7f22e551` (2026-12-26, RA-003). Search stays in the toolbar with a named field and full no-match message. In the 320 px phone and narrow 800 px desktop with doubled text, match navigation and close stay visible. The terminal retained its bounds and regained focus. The desktop tab clipping remains tracked by the remote tabs batch.

- Compared: `9c02479357ad59f9188e4c62177ce15493fa0898` (2026-12-26, RA-003). The toolbar, terminal view and search field match the reviewed baacbc2436 sources. WebKit at 800px with doubled text showed three separate icon controls beside the device name. Search kept the no-match text visible and the terminal in place across all three engines.

- Compared: `4295c3f48ee211169df462c948dfb0114085ddfc` (2026-12-27). WebKit. At 356px Nord and 390px Graphite the active keyboard sits beside the shortcut key and keeps its typing indicator clear of the trackpad. The desktop map and device panel return together after resizing. 36 browser checks passed across three engines.
