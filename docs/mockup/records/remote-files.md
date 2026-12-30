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

- Compared: `144e5c5af951df425af1374f26479f2d883e2802` (2026-12-27). WebKit. The 800px rail keeps Live sessions accessible at double text size. Duplicate VNC sessions show seconds only when needed. Landscape Stop targets are at least 44px high. The map and device list restore after resizing. 30 browser checks passed across three engines.

- Compared: `c8b69183b764b9d7fde4c6232dc165c2eb09cad1` (2026-12-27). Compared the SSH toolbar under the shared session strip at 800 px and double text in WebKit. Files remains visible next to Search after switching back from VNC. The synthetic run covered session switching and the terminal toolbar. It did not exercise SFTP or the proposed drop target.

- Compared: `06d3a53dd35e95bcbd85a2a622228ca7183e3f72` (2026-12-27). The shared 800 px WebKit session strip matches the figure at double text. After switching from VNC to SSH, the Files icon remains beside Search above the terminal. This comparison covers the toolbar only. File transfers remain outside this check.

- Compared: `0eb3e069879cac1639b70b64b5cc3d1340858b70` (2026-12-27). Compared the shared session toolbar after the VNC status change. At 800 px and double text in WebKit, the Files button remains beside Search after switching from VNC back to SSH. The synthetic session test covers the toolbar only.

- Compared: `ade90cc3b29edc115e85746f761da06d97bf7c66` (2026-12-27). Reviewed the live SSH toolbar against frame 2. At 800 px with double text in WebKit, switching from VNC back to SSH keeps Files beside Search above the terminal. The phone connection styles apply only below 768 px. The proposed drop inbox was outside this comparison.

- Compared: `84ed43770f6fcd357139a5fa806030921f0e2425` (2026-12-27, RA-033). Compared with the live SSH workspace in Frame 2 of remote-files/index.html. The file panel and its connection to the active terminal are unchanged. The phone session disables keyboard dismissal on disconnect and discards a clipboard result that belongs to an earlier tunnel. Browser tests used a synthetic clipboard and a synthetic hub.

- Compared: `60dd21d44814ad7569096d69f728e238204a45fd` (2026-12-28, DS-12). Checked the shared session tab strip against the live-session reference. Only a VNC tab on a computer claims a window drag region. Verified the WebKit desktop strip and phone dock. No transfer, approval or SSH file interaction changed or was exercised by these VNC cases.

- Compared: `1b8d2579b890fcde1c143e57601abfd34430a1a5` (2026-12-28, MOB-021). Compared the session layout with the live SSH view in frame 2. The change applies only to the docked VNC picker. Its landscape label clears the arrow at 530 and 568 px in WebKit. The desktop VNC policy and tab controls remain reachable. SSH file controls are outside this selector.

- Compared: `b0858f70eac48b57e9e45e1ff2ba1571d6953a92` (2026-12-28, MOB-021). Compared the session strip shared with frame 2 after integrating the VNC drag and picker changes. Desktop VNC stays flush beside the sidebar, and the phone dock keeps the keyboard control separate from the display picker. No file panel changes.

- Compared: `e55a20c657de3e3f79b4a977c7d3606270979746` (2026-12-31, RA-005, RA-070). Compared frame 2 with the SSH session in WebKit at 1280 px in light and dark. The clipboard message is a toast at the bottom right and no longer covers the toolbar row. While it shows, the toast lies over the lower right corner of the terminal. The file panel was not opened in this comparison and its sources did not change.
