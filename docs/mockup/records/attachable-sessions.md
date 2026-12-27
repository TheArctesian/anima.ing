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

- Compared: `3ef11de441232a43a0494158812850d6443a8766` (2026-12-26, DRS-T6). Read in the source, with no browser run: since the comparison before, `RemoteToolbar.svelte` changed only in its script, which passes the way of the session to the text of "Quality". No markup and no style of a layout changed, and the mockup does not show that text.

- Compared: `c8b69183b764b9d7fde4c6232dc165c2eb09cad1` (2026-12-27). At 800 px with doubled text, the WebKit SSH and VNC tabs match the session strip figure. The only pixel differences fall within the synthetic terminal prompt below the toolbar. Arrow keys moved focus, Enter switched sessions and the selected tab kept its close control. The proposal for reattachment remains untested here.

- Compared: `06d3a53dd35e95bcbd85a2a622228ca7183e3f72` (2026-12-27). After the tunnel update, the WebKit session strip at 800 px with double text matches the reference image byte for byte. The selected SSH tab keeps its underline and close button when switching back from VNC by keyboard. These synthetic checks cover tab switching only.

- Compared: `0eb3e069879cac1639b70b64b5cc3d1340858b70` (2026-12-27). The VNC toolbar now gives status messages two lines at 768 px without moving the display or session strip. After switching back to SSH by keyboard, the WebKit tabs at 800 px and double text match the session strip figure byte for byte. Reattachment remains outside this comparison.

- Compared: `21f91216bebc88adc0ad5fcd9de4511b16c86a09` (2026-12-26, DRS-T6). Read in the source, with no browser run: since the comparison before, `RemoteToolbar.svelte` changed only in its script, which passes the way of the session to the text of "Quality". No markup and no style of a layout changed, and the mockup does not show that text.
