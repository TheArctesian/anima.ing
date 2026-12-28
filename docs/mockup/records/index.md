# The record of the mockup index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [index.html](../index.html)
- Owner: [design-spec.md](../../spec/design-spec.md) Section 5; [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md) for the Projects screens
- Screens: [devices](../../../apps/client/src/routes/devices), [projects](../../../apps/client/src/routes/projects), [logs](../../../apps/client/src/routes/logs), [settings](../../../apps/client/src/routes/settings), [sign-in](../../../apps/client/src/routes/sign-in)
- State: Superseded by site-language/index.html (R-220)
- Compared: Not compared
- Differences: The Devices table has shorter rows and separate columns for each metric. It holds its own colours and has no link to the design tokens.

- Compared: `737e399ee83ead86e29b91bc938c47434c42c1e4` (2026-12-26, MOB-010), by source. The general client mockup does not show the [phone Leave or Runner panels](../mobile/index.html). The larger touch targets apply only to those panels. This layout stays the same.

- Compared: `273c02da1429a524649c3b73c4d219cee87c354b` (2026-12-26, MOB-010). Phone Settings shows the hub address above the status at [390 px](../mobile/hub-390.png). At [320 px and 200% text](../mobile/hub-320.png), the address wraps at a domain boundary below the Hub label. The status fits on one line in WebKit, Firefox and Chromium. Desktop screens are unchanged.

- Compared: `fef451a99a7807244fcea7afd14f266965e74c17` (2026-12-26, MOB-010). Phone Settings now uses the existing neutral dot and Unknown label when the check is inconclusive. The reachable row at 320 px with double text and 390 px still matches both reviewed WebKit captures byte for byte. All eight state checks passed.

- Compared: `f168141b24485bf827f0f3c0816fb5424e06bf70` (2026-12-26, MOB-010). Reviewed the 320px Runner failure and Leave retry dialogs plus the 390px unavailable state. Stale data stays labelled and retry and cancel remain reachable. All 21 browser checks passed.

- Compared: `00dd268e80b0cb3c2cbee858baada424ded73653` (2026-12-26, SET-004, MOB-010). Reviewed the shared Settings section list in WebKit. [Hub at 320 px and double text size](../mobile/settings-320.png) keeps the status above the phone bar. At [390 px](../mobile/settings-390.png) the address and status stay together. [Outside connections](../settings-v2/outside-320.png) wraps onto two lines in OpenDyslexic. The selected section and keyboard focus stay visible as the list scrolls. All 24 checks passed in Chromium, Firefox and WebKit.

- Compared: `786d4b7f2aee5a958e44703c45b51694b23064d2` (2026-12-26). Reviewed the shared phone Settings and confirmation controls on the merged WebKit build. At 320px the cleanup warning wraps above Cancel and Leave hub. The retained runner report remains readable after a failed refresh. The 390px light Leave action fits above navigation. All 18 focused browser checks passed across Chromium, Firefox and WebKit.
- Compared: `7c027f8a27f27d498df8a2cab0b1ffbf8e18f5b5` (2026-12-27). Checked the hub address editor against the compact sign-in controls. At 320 px with double text in dark WebKit, the invalid host explanation wraps beneath the focused field and Save and Cancel remain visible. At 390 px in light Chromium both actions remain clear of the error. Browser viewport resizing simulates the keyboard. Physical devices remain open.

- Compared: `3a898a4969269c48daf9411144df98718a0e473f` (2026-12-27). Rechecked the 320 WebKit editor after the dev refresh. Focus and validation stay distinct, the host name example wraps and both actions remain visible. All 42 sign-in, recovery and navigation checks passed.
- Compared: `8e9f119463bed7e816ad6e1df172bc4d5505baa8` (2026-12-27, M3-11), by source. The three new rows of the Account section (Privacy policy, Support, Delete account) show only in the phone application. In a browser and on a computer the section has the same rows as before, so this mockup needs no change.
- Compared: `9b4fee29e1e3f53dfd0e6a2bc2cc9a7b3721b3d8` (2026-12-27, M5-10), by source. The rows of Solo through Apple in Plan and billing show only in the iPhone and iPad application. In a browser and on a computer the section has the same rows as before, so this mockup needs no change.
- Compared: `8089d1ac11c9a2b3add12bd1236e8c9c4c8fe65c` (2026-12-27, M5-10), by source, after the merge of `dev`. The sign-in screens are the files of `dev` at `7ed3e61e139738b6367eb3e3a343b8237b81f338`, which the comparisons above cover, and the other screens are the files of this branch before the merge.
- Compared: `83f30a488a257d1d08537f8c09947d410d36fc30` (2026-12-27, IT-1, IT-2), by source. This mockup draws neither the section Integrations nor the dialog of your own cloud. The other sections stay the same.
- Compared: `a9acdff66bf9bb38840e631699772eef84f185bb` (2026-12-27, IT-1), by source. The Settings page only keeps the section Integrations mounted after its first opening and puts the open integration in the address. Its layout, and what this mockup draws, stay the same.
- Compared: `5f26f568ce33c3ecd2003d8c1731172fe510746a` (2026-12-27, IT-3), by source. The files that changed after the line above came with the merge of `dev`, which compared them in its own lines above. IT-3 changes nothing that this mockup draws after its own comparison.
- Compared: `a76f8ea7a14e3d0915280afb2e0492c0eea09327` (2026-12-27, IT-3), by source, after a merge of `dev`. `dev` compared the screens that it changed in its own lines above. The Settings page is the one screen that both sides changed: `dev` added rows of the phone application to the Account section and IT-1 keeps the section Integrations mounted, so neither changes the other.
- Compared: `50b752c6fb1377ba55726d6cd23248af5f9dfa93` (2026-12-27, IT-3, SET-004), by source, after a merge of `dev`. The narrow row of Settings sections now stays where the person moved it when a chip changes its size; its look and layout stay the same. `dev` compared the screens that it changed in its own lines above.
- Compared: `f8013acf8ffb0fdb47e86213c000ea30808e5a62` (2026-12-27, TH157), in WebKit in dark at 390 and 1280 px with made-up data, and by source: Device details has one more card, Agents, between About and Work, only for a device whose metrics come from its daemon. [Frame 8 of the device overview](../device-overview-v2/index.html) draws it; this mockup does not. The other cards and the header are unchanged.
- Compared: `9a500561e6cda0cc43b47a3eddcf6da720fec2f7` (2026-12-27, TH157), by source, after the merge of `dev`. The sign-in screens are the files of `dev` at `7ed3e61e139738b6367eb3e3a343b8237b81f338`, which the comparisons above cover, and the other screens are the files of this branch before the merge.
- Compared: `980b4e96426f3e77ae36cfe7d723a544da97938a` (2026-12-27, TH157), by source, after the merge of `dev`. Each screen file is the file of `dev` at `19bbcfa356cfd420a58c2f4602d12c1448f46227` or the file of this branch before the merge, and the comparisons above cover both. No new picture was made.
- Compared: `0bc4a099210575a84b74b094cb7a06420744967f` (2026-12-28, IT-3), by source, after a merge of `dev`. The files that changed after the line above are those of this branch, compared in its own lines above. `dev` changed none of them, and the screens that it changed have their own lines.

- Compared: `1c40b01ecf76a7bd41b53a1d9380b08f97ebded3` (2026-12-28, DS-14). Checked the device shell by source and the 320 px WebKit device view. The Agents card wraps within its own column and the retry action stays above the bottom bar.
- Compared: `c1c44664b72d3c6b8ff732ba4dad65e6ba5b9e45` (2026-12-28, IT-3), by source, after a merge of `dev`. The files that changed after the line above are those of this branch, compared in its own lines above. `dev` changed none of them, and the screens that it changed have their own lines.

- Compared: `d968be871779c1441289ff000beddb090346c80c` (2026-12-26, MOB-015, DEV-022). The phone connection icon follows the desktop row mapping. Setup keeps its text. At 320px the controls and Settings remained in view.

- Compared: `8317fd65ef2ad60bccf8c1de6a29e0b84ca22cf3` (2026-12-26, UI-013, MOB-015). The phone device arrows keep their compact shape. Each responds to a 44 × 44 px touch area including its transparent border.

- Compared: `f0eb485e2dac1c165e3e8a2bd7fc0e977d7dde8e` (2026-12-26, UI-013, MOB-015). Reviewed the phone device header in WebKit. The scroll buttons and More have separate targets. Only the phone device strip clips the scrolling labels, leaving the shared tab component unchanged.

- Compared: `e4bf570936cbed77b087f623ed939b398654447b` (2026-12-28, MOB-015, DEV-022). Compared index.html with the refreshed connection controls. Reviewed shared component scope in source. The device connection glyphs and open menu repositioning on resize leave this board’s content unchanged. Visual checks covered the phone device header only.
