# The record of the mockup attachable-sessions/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [attachable-sessions/index.html](../attachable-sessions/index.html)
- Owner: [agent-threads.md](../../proposals/agent-threads.md) Section 4.15 (THR-150 to THR-164; tasks TH124, TH125, TH127); direction decided (R-432), not approved
- Screens: [sessions](../../../apps/client/src/lib/sessions)
- State: Proposed
- Compared: Not compared
- Differences: None known. The mockup is drawn before the screens. Frame 3 is a phone chrome, not a built route. Frame 1 and Frame 2 show the Stop control and the list of sessions that run until stopped (R-432, OD-THR73).

- Compared: `1e8c99993a363ee3d4e1eddd239c4a6a7f22e551` (2026-12-26, RA-003). Search stays in the toolbar with a named field and full no-match message. In the 320 px phone and narrow 800 px desktop with doubled text, match navigation and close stay visible. The terminal retained its bounds and regained focus. The desktop tab clipping remains tracked by the remote tabs batch.

- Compared: `9c02479357ad59f9188e4c62177ce15493fa0898` (2026-12-26, RA-003). The toolbar, terminal view and search field match the reviewed baacbc2436 sources. WebKit at 800px with doubled text showed three separate icon controls beside the device name. Search kept the no-match text visible and the terminal in place across all three engines.

- Compared: `144e5c5af951df425af1374f26479f2d883e2802` (2026-12-27). WebKit. The 800px rail keeps Live sessions accessible at double text size. Duplicate VNC sessions show seconds only when needed. Landscape Stop targets are at least 44px high. The map and device list restore after resizing. 30 browser checks passed across three engines.

- Compared: `c8b69183b764b9d7fde4c6232dc165c2eb09cad1` (2026-12-27). At 800 px with doubled text, the WebKit SSH and VNC tabs match the session strip figure. The only pixel differences fall within the synthetic terminal prompt below the toolbar. Arrow keys moved focus, Enter switched sessions and the selected tab kept its close control. The proposal for reattachment remains untested here.

- Compared: `06d3a53dd35e95bcbd85a2a622228ca7183e3f72` (2026-12-27). After the tunnel update, the WebKit session strip at 800 px with double text matches the reference image byte for byte. The selected SSH tab keeps its underline and close button when switching back from VNC by keyboard. These synthetic checks cover tab switching only.

- Compared: `0eb3e069879cac1639b70b64b5cc3d1340858b70` (2026-12-27). The VNC toolbar now gives status messages two lines at 768 px without moving the display or session strip. After switching back to SSH by keyboard, the WebKit tabs at 800 px and double text match the session strip figure byte for byte. Reattachment remains outside this comparison.

- Compared: `c87bf651ed632f56d7be90f41e31a5d29a7b5d74` (2026-12-27). Compared the SSH opening step, session bar and modifier row with the phone layout. The 320 px WebKit capture at 200hows the complete request caption on two lines. The 390 px WebKit capture keeps Ctrl and Alt visibly latched. The 600 px Chromium landscape view shows the terminal and full-height session bar with the keyboard dismissed. All nine synthetic browser checks passed, including terminal refit after resize on portrait displays.

- Compared: `84ed43770f6fcd357139a5fa806030921f0e2425` (2026-12-27, RA-050 and RA-054). Compared the active session controls with attachable-sessions/index.html. The WebKit phone captures show the same session identity during reconnection and a restored shell with unlatched Ctrl and Alt keys. Disconnected input is inert and Reconnect accepts a touch.

- Compared: `60dd21d44814ad7569096d69f728e238204a45fd` (2026-12-28, DS-12). Compared the affected Sessions strip with the computer and phone session frames. WebKit at 1440 px keeps the VNC strip flush with the sidebar and preserves desktop dragging. In the phone layout no desktop drag region remains. The six controls fit in landscape and with simulated phone insets. Terminal attachment behavior is outside this change.

- Compared: `1b8d2579b890fcde1c143e57601abfd34430a1a5` (2026-12-28, MOB-021). Compared with the phone session in frame 3. The VNC shortcut menu retains focus through landscape rotation. At 530 and 568 px in WebKit the dock shows All displays beside the arrow, with room for Keys and typing. Portrait keeps the compact icon. The session stays connected.

- Compared: `b0858f70eac48b57e9e45e1ff2ba1571d6953a92` (2026-12-28, MOB-021). Rechecked frames 1 and 3 with the VNC session strip and picker together. WebKit at 1440 px shows the session across the available desktop width. On the simulated phone the display label clears its arrow in landscape and the keyboard regains focus after returning to portrait.

- Compared: `fb7e432787d671bc3f2bc5624ce85c815d04499e` (2026-12-28, DS-12). Compared the session strip with the selected terminal in Frame 1. At 800 px and doubled text in WebKit, SSH stays active when focus moves to VNC during resize. The full Close button clears the scroll arrows after animated opening and manual scrolling. At 1280 px the VNC workspace fills the space beside navigation and SSH regains its padding on return.
