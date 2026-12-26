# The record of the mockup remote-files/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [remote-files/index.html](../remote-files/index.html)
- Owner: [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md) Section 6.12 (AXT-090 to AXT-102; task AX59); proposed, not approved
- Screens: [sessions](../../../apps/client/src/lib/sessions)
- State: Proposed
- Compared: Not compared
- Differences: None known. The mockup is drawn before the new screens. Frame 4 is an ASCII diagram. The SFTP panel in frame 2 is already built (RA-032); the new drop onto the session and onto a Code thread is not. The Code page is owned by [agent-threads.md](../../proposals/agent-threads.md); this mockup shows the intended drop only.

- Compared: `1e8c99993a363ee3d4e1eddd239c4a6a7f22e551` (2026-12-26, RA-003). Search stays in the toolbar with a named field and full no-match message. In the 320 px phone and narrow 800 px desktop with doubled text, match navigation and close stay visible. The terminal retained its bounds and regained focus. The desktop tab clipping remains tracked by the remote tabs batch.

- Compared: `9c02479357ad59f9188e4c62177ce15493fa0898` (2026-12-26, RA-003). The toolbar, terminal view and search field match the reviewed baacbc2436 sources. WebKit at 800px with doubled text showed three separate icon controls beside the device name. Search kept the no-match text visible and the terminal in place across all three engines.
