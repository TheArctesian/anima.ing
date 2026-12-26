# The record of the mockup agent-tools-as-extensions/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [agent-tools-as-extensions/index.html](../agent-tools-as-extensions/index.html)
- Owner: [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md) Section 6 (AXT-004, AXT-005, AXT-010, AXT-013, AXT-015, AXT-017, AXT-021, AXT-022, AXT-033, AXT-035, AXT-045; tasks AX9 and AX13)
- Screens: [settings](../../../apps/client/src/routes/settings), [devices](../../../apps/client/src/routes/devices)
- State: Proposed
- Compared: Not compared
- Differences: None known. The mockup is drawn before the screens. The tool pane, the grant screen and the switch of each tool are not built. Behind R-738 (2026-12-04): the mockup draws one switch "Agent tools"; each tool now has a switch of its own. Compare it at 1040 px in the light and dark appearance when task AX9 is done. Behind the ruling R-389 (2026-11-23): it still draws Herdr and T3 Code as tools of the catalogue; the catalogue of the first version holds Hermes Agent only. The mockup is not drawn again; draw it again before its task compares it.

- Compared: `273c02da1429a524649c3b73c4d219cee87c354b` (2026-12-26, MOB-010). Phone Settings shows the hub address above the status at [390 px](../mobile/hub-390.png). At [320 px and 200% text](../mobile/hub-320.png), the address wraps at a domain boundary below the Hub label. The status fits on one line in WebKit, Firefox and Chromium. Desktop screens are unchanged.

- Compared: `fef451a99a7807244fcea7afd14f266965e74c17` (2026-12-26, MOB-010). Phone Settings now uses the existing neutral dot and Unknown label when the check is inconclusive. The reachable row at 320 px with double text and 390 px still matches both reviewed WebKit captures byte for byte. All eight state checks passed.

- Compared: `00dd268e80b0cb3c2cbee858baada424ded73653` (2026-12-26, SET-004, MOB-010). Reviewed the shared Settings section list in WebKit. [Hub at 320 px and double text size](../mobile/settings-320.png) keeps the status above the phone bar. At [390 px](../mobile/settings-390.png) the address and status stay together. [Outside connections](../settings-v2/outside-320.png) wraps onto two lines in OpenDyslexic. The selected section and keyboard focus stay visible as the list scrolls. All 24 checks passed in Chromium, Firefox and WebKit.

- Compared: `d968be871779c1441289ff000beddb090346c80c` (2026-12-26, MOB-015, DEV-022). Compared the changed device route by source. Only header layout and tab controls change here. The extension entries and their navigation remain unchanged.

- Compared: `8317fd65ef2ad60bccf8c1de6a29e0b84ca22cf3` (2026-12-26, UI-013, MOB-015). Compared by source. The larger touch targets apply only to phone device tabs. Extension entries keep their existing controls.

- Compared: `f0eb485e2dac1c165e3e8a2bd7fc0e977d7dde8e` (2026-12-26, UI-013, MOB-015). Compared by source. PhoneDeviceTabs clips labels underneath its scroll arrows. The Agents panel and extension dialogs are outside that tab list.
