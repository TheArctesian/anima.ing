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
- Compared: `58b21da20a4f181d4db4e35da46fe57e71c99d36` (2026-12-29, OS3-R30, AOS-048), by source. The new card "Machine check" is only on the Overview of a device with Anima OS, inside "Device details". This mockup draws no such device and no such card, so it stays the same.

- Compared: `65305319bce8f4bef10c9ef6a3bc7382d5170584` (2026-12-29, HM-T70), by source. The change is in the dialog that opens after "Enroll another device": a choice between the app and the command line, drawn in [computer-install](../computer-install/index.html). This mockup does not draw that dialog, and the page around it is the same.

- Compared: `803236e41512ae91d04ee955816a45801fc6d330` (2026-12-29, H229). Compared the shared offset focus style. The outline clears the Work title and icon in Chromium, Firefox and WebKit. The index Overview does not depict this card.

- Compared: `ed48f0e45ee0dbe9f7555bb40ea3f7bcc8720fe2` (2026-12-30, HM-T70), by source, after a merge of `dev`. The layout files that differ from `dev` are those of this branch, compared in its own line above. The changes of `dev` have their own lines.

- Compared: `f61a1cf8c4b551e3bd7d862c5de7cb0e5a8e2617` (2026-12-29, OS3-R30, AOS-048), by source, after a merge of `dev`. The layout files that changed after the line above are those of this branch, compared in its own lines above: the card "Machine check" of a device with Anima OS. It is after the Work card in "Device details", in one column and in two, so its late answer does not move the Work heading that `dev` now brings into view. This mockup does not draw the card. No new picture was made.

- Compared: `7df1cab4e8e9eec6bfb10187f6e1ebe9e1db1f1e` (2026-12-29, HMD-073). Compared the mockup device measurements by source. The change separates label text from a small note without changing CPU percentages or memory units.

- Compared: `575004704f72c2856f5612b2081c2ec874e6a7f4` (2026-12-29, HMD-046). Compared the device measurement labels and focus styles by source. Overview reflow leaves list status and measurements intact.

- Compared: `0decf726ebffb5338583aedc170e7f68e909d255` (2026-12-29, HMD-046). Compared the measurement typography and focus treatment by source. The Work heading and CPU action retain distinct outlines. Device list bars are unchanged.

- Compared: `e6909f8b76c88acd41fe215ec051cf38c9806918` (2026-12-30, OS3-R30, AOS-048), by source, after a merge of `dev`. The layout files that changed after the line above are those of the card "Machine check", compared in its own line above. `dev` changed the wrapping, the note and the focus of the readings inside the Metrics card; the two cards share no file, and neither changes the other. No new picture was made.

- Compared: `c295b77a43282e1439153eedaab99415a6f2e88c` (2026-12-30). The superseded Checks study places a response chart below 100 heartbeats and lists recent failures and slow responses. The phone shows 50 heartbeats, a response chart and a scrolling list including successful readings. In the recovered panel the latest 24 ms is fully readable at both widths. The missed response has a dash and Timed out on its own line. The earlier WebKit panel lost the reason at both widths and clipped milliseconds at 320 px.

- Compared: `0d1719beb26b9d6ed8c4a371bf8842fc94248c58` (2026-12-30). The Web interfaces editor offers HTTP check suggestions beside Add web interface and removes a draft row with a trash icon. On the phone the Panel label, URL and Add and Dismiss actions occupy three lines. The saved Dashboard has its own Delete button. The confirmation wraps the complete address, including the path beyond the visible end of the URL input. Cancel leaves Dashboard in place. The desktop editor and completed deletion were outside this comparison.

- Compared: `286dc126d5af8b9ec7e18d13946b540875818e95` (2026-12-30). WebKit domain-expiry.spec.ts at 320 px dark and 390 px light. The device check editor reports an invalid domain next to its field. An invalid hidden interval now reopens Advanced settings visibly. Cancel discards the draft and leaves the device intact.

- Compared: `4bcaaa787b78c80797dde26a3b7dadc79192e78e` (2026-12-30). WebKit, cloud-draft.spec.ts. From Add device, Server in your own cloud opens an opaque form. The 40 GB disk capacity fits in both phone profiles. Back leaves the order without placing it.

- Compared: `212d3f36a4ddacc1cbe684597544368b7425b1c7` (2026-12-30, HM-T70), by source, after a second merge of `dev`. The layout files that differ from `dev` are those of this branch, compared in its own line above. The changes of `dev` have their own lines.

- Compared: `4f98d6a13ea599a3e99954cfae3866179143ea4c` (2026-12-31, HM-T70), by source, after a third merge of `dev`. The layout files that differ from `dev` are `DevicesPage.svelte` and the install command of a cloud server, both of this branch and compared in its own line above. `dev` made the cloud dialog solid, with larger controls on a phone; the install command sits inside it, and `cloud-draft.spec.ts` passes on the merged build at 320 and 390 px in Chromium, WebKit and Firefox. The panel of this branch, "Enroll another device", is a different panel, which `dev` did not change. The other changes of `dev` have their own lines. No new picture was made.

- Compared: `248f4db8965edea1e258f33d1d9617e4b899962d` (2026-12-31, IT-9), by source. In Settings only the section Integrations changed: it draws its title on one line with its controls, and the phone rule that removes the space in a section leaves it out. This mockup does not draw that section, and the parts that it draws did not change.

- Compared: `56e0d5d68073f1064993774c309074b592a4e4e2` (2026-12-31, CVM-034 to CVM-036), by source. The dialog of the cloud servers lets its title wrap and its buttons grow. Nothing else of this screen changed, and this mockup does not draw that dialog. The dialog itself was looked at in WebKit at 320, 390 and 1280 px (several.spec.ts, paste.spec.ts).

- Compared: `81ebaff595fb3057276231c6ac4659d66850e439` (2027-01-01, CVM-034 to CVM-036), by source, after a merge of `dev`. Three things differ from the two comparisons above it: "Enroll another device" of HM-T70, which has its own line; the pictures and buttons in the dialog of the cloud servers; and, in Settings, the first server that opens after a cloud account connects. This mockup draws none of them, and the parts that it draws did not change.

- Compared: `bd1cce346b73c6f9fd00e769056f267ddc4815b1` (2027-01-01, CVM-035, OD-CVM6), by source. "New server" is beside "Add device" when a cloud account is connected, the dialog "Add device" has two groups, and the empty page has both buttons. This mockup draws the page for a person without a cloud account, which still has "Add device" alone. Its empty page is older; [devices-v2](../devices-v2/index.html) draws the empty page with both buttons.
- Compared: `e34a9bb8ab3c5197e970ad026fd98efe9b5cd3f4` (2027-01-02, VX-1), by source. The only change of the screens is a condition: the microphone button of a device and the section Voice control of Settings show only while the extension Voice control is on (EXT-025). This mockup does not draw them, so it stays the same.
