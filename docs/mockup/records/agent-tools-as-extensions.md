# The record of the mockup agent-tools-as-extensions/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [agent-tools-as-extensions/index.html](../agent-tools-as-extensions/index.html)
- Owner: [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md) Section 6 (AXT-004, AXT-005, AXT-010, AXT-013, AXT-015, AXT-017, AXT-021, AXT-022, AXT-033, AXT-035, AXT-045; tasks AX9 and AX13)
- Screens: [settings](../../../apps/client/src/routes/settings), [devices](../../../apps/client/src/routes/devices)
- State: Proposed
- Compared: Not compared
- Differences: None known. The mockup is drawn before the screens. The tool pane, the grant screen and the switch of each tool are not built. Behind R-738 (2026-12-04): the mockup draws one switch "Agent tools"; each tool now has a switch of its own. Compare it at 1040 px in the light and dark appearance when task AX9 is done. Behind the ruling R-389 (2026-11-23): it still draws Herdr and T3 Code as tools of the catalogue; the catalogue of the first version holds Hermes Agent only. The mockup is not drawn again; draw it again before its task compares it.

- Compared: `737e399ee83ead86e29b91bc938c47434c42c1e4` (2026-12-26, MOB-010), by source. The Agent Tools mockup does not show the [phone Leave or Runner panels](../mobile/index.html). The larger touch targets apply only to those panels. This layout stays the same.

- Compared: `273c02da1429a524649c3b73c4d219cee87c354b` (2026-12-26, MOB-010). Phone Settings shows the hub address above the status at [390 px](../mobile/hub-390.png). At [320 px and 200% text](../mobile/hub-320.png), the address wraps at a domain boundary below the Hub label. The status fits on one line in WebKit, Firefox and Chromium. Desktop screens are unchanged.

- Compared: `fef451a99a7807244fcea7afd14f266965e74c17` (2026-12-26, MOB-010). Phone Settings now uses the existing neutral dot and Unknown label when the check is inconclusive. The reachable row at 320 px with double text and 390 px still matches both reviewed WebKit captures byte for byte. All eight state checks passed.

- Compared: `f168141b24485bf827f0f3c0816fb5424e06bf70` (2026-12-26, MOB-010). Reviewed the 320px Runner failure and Leave retry dialogs plus the 390px unavailable state. Stale data stays labelled and retry and cancel remain reachable. All 21 browser checks passed.

- Compared: `00dd268e80b0cb3c2cbee858baada424ded73653` (2026-12-26, SET-004, MOB-010). Reviewed the shared Settings section list in WebKit. [Hub at 320 px and double text size](../mobile/settings-320.png) keeps the status above the phone bar. At [390 px](../mobile/settings-390.png) the address and status stay together. [Outside connections](../settings-v2/outside-320.png) wraps onto two lines in OpenDyslexic. The selected section and keyboard focus stay visible as the list scrolls. All 24 checks passed in Chromium, Firefox and WebKit.

- Compared: `786d4b7f2aee5a958e44703c45b51694b23064d2` (2026-12-26). Reviewed the shared phone Settings and confirmation controls on the merged WebKit build. At 320px the cleanup warning wraps above Cancel and Leave hub. The retained runner report remains readable after a failed refresh. The 390px light Leave action fits above navigation. All 18 focused browser checks passed across Chromium, Firefox and WebKit.

- Compared: `8e9f119463bed7e816ad6e1df172bc4d5505baa8` (2026-12-27, M3-11), by source. The three new rows of the Account section (Privacy policy, Support, Delete account) show only in the phone application. In a browser and on a computer the section has the same rows as before, so this mockup needs no change.
- Compared: `9b4fee29e1e3f53dfd0e6a2bc2cc9a7b3721b3d8` (2026-12-27, M5-10), by source. The rows of Solo through Apple in Plan and billing show only in the iPhone and iPad application. In a browser and on a computer the section has the same rows as before, so this mockup needs no change.
- Compared: `f8013acf8ffb0fdb47e86213c000ea30808e5a62` (2026-12-27, TH157), in WebKit in dark at 390 and 1280 px with made-up data, and by source: Device details has one more card, Agents, between About and Work, only for a device whose metrics come from its daemon. [Frame 8 of the device overview](../device-overview-v2/index.html) draws it; this mockup does not. The other cards and the header are unchanged.
- Compared: `980b4e96426f3e77ae36cfe7d723a544da97938a` (2026-12-27, TH157), by source, after the merge of `dev`. Each screen file is the file of `dev` at `19bbcfa356cfd420a58c2f4602d12c1448f46227` or the file of this branch before the merge, and the comparisons above cover both. No new picture was made.

- Compared: `1c40b01ecf76a7bd41b53a1d9380b08f97ebded3` (2026-12-28, DS-14). Compared the agent tools study by source. The new error association is local to the device agent list. Extension switches and labels are unchanged.
