# The record of the mockup voice-control/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [voice-control/index.html](../voice-control/index.html)
- Owner: [voice-control-plan.md](../../plans/voice-control-plan.md) Section 5.7 (VOC-046 to VOC-048, VOC-021 to VOC-026; task VC4)
- Screens: [devices](../../../apps/client/src/routes/devices), [settings](../../../apps/client/src/routes/settings)
- State: Approved (R-949, R-955)
- Compared: `ab6d57c5a5` (2026-12-25, VC4), the voice parts of this Mac only: in WebKit at 1280 px in dark and light with the stand-in shell of `apps/client/browser/gallery/voice/`: the button, the setup in four states, the panel, the settings, and the page of the indicator in four states. Not compared in a real window of macOS (HT-530)
- Differences: Built: this Mac. Not built: the panel for a different machine, the phone, the sessions, the notice, the pairing and the list of requests (VC6, VC7). The setup has two steps, not three: the speech model, and the microphone with a button of its own, so the question of macOS never comes in the middle of a download. It does not ask for Accessibility and does not offer the model that picks the action, because nothing uses them before VC2 and VC3; Settings shows Accessibility only when the chosen key needs it. Settings has a row for the microphone. The texts say that Anima cannot press anything yet. The indicator has square corners, it also has Stop while it listens, and it says "Reading your words" in place of the words, which arrive only at the end. The wave does not follow the sound. The screens behind them are pictures of an older client, so take only the voice parts from this mockup. The mockup is a script: it does not listen and it does not act. The names, times, pairing codes and rows are examples. Option + Space is not tested against other shortcuts.

- Compared: `737e399ee83ead86e29b91bc938c47434c42c1e4` (2026-12-26, MOB-010), by source. The Voice control mockup does not show the [phone Leave or Runner panels](../mobile/index.html). The larger touch targets apply only to those panels. This layout stays the same.

- Compared: `273c02da1429a524649c3b73c4d219cee87c354b` (2026-12-26, MOB-010). Phone Settings shows the hub address above the status at [390 px](../mobile/hub-390.png). At [320 px and 200% text](../mobile/hub-320.png), the address wraps at a domain boundary below the Hub label. The status fits on one line in WebKit, Firefox and Chromium. Desktop screens are unchanged.

- Compared: `fef451a99a7807244fcea7afd14f266965e74c17` (2026-12-26, MOB-010). Phone Settings now uses the existing neutral dot and Unknown label when the check is inconclusive. The reachable row at 320 px with double text and 390 px still matches both reviewed WebKit captures byte for byte. All eight state checks passed.

- Compared: `f168141b24485bf827f0f3c0816fb5424e06bf70` (2026-12-26, MOB-010). Reviewed the 320px Runner failure and Leave retry dialogs plus the 390px unavailable state. Stale data stays labelled and retry and cancel remain reachable. All 21 browser checks passed.

- Compared: `00dd268e80b0cb3c2cbee858baada424ded73653` (2026-12-26, SET-004, MOB-010). Reviewed the shared Settings section list in WebKit. [Hub at 320 px and double text size](../mobile/settings-320.png) keeps the status above the phone bar. At [390 px](../mobile/settings-390.png) the address and status stay together. [Outside connections](../settings-v2/outside-320.png) wraps onto two lines in OpenDyslexic. The selected section and keyboard focus stay visible as the list scrolls. All 24 checks passed in Chromium, Firefox and WebKit.

- Compared: `786d4b7f2aee5a958e44703c45b51694b23064d2` (2026-12-26). Reviewed the shared phone Settings and confirmation controls on the merged WebKit build. At 320px the cleanup warning wraps above Cancel and Leave hub. The retained runner report remains readable after a failed refresh. The 390px light Leave action fits above navigation. All 18 focused browser checks passed across Chromium, Firefox and WebKit.

- Compared: `d1309c200eafbfa73cc689212d720cb445b56367` (2026-12-27, VOC-046). In the rendered setup board the second step asks for Accessibility. The current client asks for the microphone and keeps the experimental limitation below it. In the short 860 × 420 window with doubled type, WebKit shows the full numbered circle, microphone heading, explanation and focused button together. Keyboard Escape returns focus to the voice trigger. This uses the synthetic Mac shell and requests no real permission.
- Compared: `8e9f119463bed7e816ad6e1df172bc4d5505baa8` (2026-12-27, M3-11), by source. The three new rows of the Account section (Privacy policy, Support, Delete account) show only in the phone application. In a browser and on a computer the section has the same rows as before, so this mockup needs no change.
- Compared: `9b4fee29e1e3f53dfd0e6a2bc2cc9a7b3721b3d8` (2026-12-27, M5-10), by source. The rows of Solo through Apple in Plan and billing show only in the iPhone and iPad application. In a browser and on a computer the section has the same rows as before, so this mockup needs no change.

- Compared: `62d9c58ea49f21b964ca76394a8029afd5b41306` (2026-12-27, M3-11). Compared by source. The changed Open targets and error messages belong to the phone and tablet Account rows. The voice control mockup has no matching policy or deletion actions and its layout is unchanged.
