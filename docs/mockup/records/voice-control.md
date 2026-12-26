# The record of the mockup voice-control/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [voice-control/index.html](../voice-control/index.html)
- Owner: [voice-control-plan.md](../../plans/voice-control-plan.md) Section 5.7 (VOC-046 to VOC-048, VOC-021 to VOC-026; task VC4)
- Screens: [devices](../../../apps/client/src/routes/devices), [settings](../../../apps/client/src/routes/settings)
- State: Approved (R-949, R-955)
- Compared: `ab6d57c5a5` (2026-12-25, VC4), the voice parts of this Mac only: in WebKit at 1280 px in dark and light with the stand-in shell of `apps/client/browser/gallery/voice/`: the button, the setup in four states, the panel, the settings, and the page of the indicator in four states. Not compared in a real window of macOS (HT-530)
- Differences: Built: this Mac. Not built: the panel for a different machine, the phone, the sessions, the notice, the pairing and the list of requests (VC6, VC7). The setup has two steps, not three: the speech model, and the microphone with a button of its own, so the question of macOS never comes in the middle of a download. It does not ask for Accessibility and does not offer the model that picks the action, because nothing uses them before VC2 and VC3; Settings shows Accessibility only when the chosen key needs it. Settings has a row for the microphone. The texts say that Anima cannot press anything yet. The indicator has square corners, it also has Stop while it listens, and it says "Reading your words" in place of the words, which arrive only at the end. The wave does not follow the sound. The screens behind them are pictures of an older client, so take only the voice parts from this mockup. The mockup is a script: it does not listen and it does not act. The names, times, pairing codes and rows are examples. Option + Space is not tested against other shortcuts.

- Compared: `2eb7e4d8a1043e8eb62d475a4ddb53dd53660617` (2026-12-26, DEV-011 and DEV-028). Checked the device connection editors with the wrapping phone navigation in `f5b57aef5b`. At 320 px with double text the [save warning](../mobile/index.html#secret-refusal) stays above the bar and [sharing instructions](../mobile/sharing-large.png) scroll between the title and Close. At [800 px](../site-language/rdp-medium.png) Set up fits alongside RDP. Other dialogs keep their existing sizing.

- Compared: `273c02da1429a524649c3b73c4d219cee87c354b` (2026-12-26, MOB-010). Phone Settings shows the hub address above the status at [390 px](../mobile/hub-390.png). At [320 px and 200% text](../mobile/hub-320.png), the address wraps at a domain boundary below the Hub label. The status fits on one line in WebKit, Firefox and Chromium. Desktop screens are unchanged.

- Compared: `fef451a99a7807244fcea7afd14f266965e74c17` (2026-12-26, MOB-010). Phone Settings now uses the existing neutral dot and Unknown label when the check is inconclusive. The reachable row at 320 px with double text and 390 px still matches both reviewed WebKit captures byte for byte. All eight state checks passed.

- Compared: `5573d16d260b0ba64a6ba84129d6560f47373a61` (2026-12-26, DEV-011). Reviewed the 320px RDP and VNC editor warnings and the 640 × 320 Screen Sharing dialog. Warnings wrap and the close action remains visible. All 54 browser checks passed.

- Compared: `8a2c4e551eb343672d3207ba9e690cf0518c8491` (2026-12-26, MOB-044). Reviewed the phone scanner camera fallback and renewed invite at 320px. All 30 scanner and invite checks passed after adding the authenticated synthetic shell. The combined dialog and phone navigation dependencies passed 17 WebKit checks across Agent Usage, phone Hub and connection editors. Native camera access remains unverified.

- Compared: `a5403ba52fe2e795918a711d0b696f728ecebfd8` (2026-12-26). CVM-030. The cloud form opts into a solid dialog. The provider and selected filename wrap at enlarged text, with a native file control inside a visible focus ring. The shared Devices route leaves other panels unchanged.

- Compared: `00dd268e80b0cb3c2cbee858baada424ded73653` (2026-12-26, SET-004, MOB-010). Reviewed the shared Settings section list in WebKit. [Hub at 320 px and double text size](../mobile/settings-320.png) keeps the status above the phone bar. At [390 px](../mobile/settings-390.png) the address and status stay together. [Outside connections](../settings-v2/outside-320.png) wraps onto two lines in OpenDyslexic. The selected section and keyboard focus stay visible as the list scrolls. All 24 checks passed in Chromium, Firefox and WebKit.

- Compared: `f38a86a42c647fecda2e9061fcc6d0d4a3954df1` (2026-12-26). WebKit kept the provider and filename readable in the narrow cloud dialog, the certificate subject wrapped above Test connection, and the rejected username next to Not saved. Reviewed the renewed device invitation at 320px and the network notice above phone navigation. All 111 focused browser checks passed across Chromium, Firefox and WebKit.
