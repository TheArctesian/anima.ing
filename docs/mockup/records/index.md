# The record of the mockup index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [index.html](../index.html)
- Owner: [design-spec.md](../../spec/design-spec.md) Section 5; [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md) for the Projects screens
- Screens: [devices](../../../apps/client/src/routes/devices), [projects](../../../apps/client/src/routes/projects), [logs](../../../apps/client/src/routes/logs), [settings](../../../apps/client/src/routes/settings), [sign-in](../../../apps/client/src/routes/sign-in)
- State: Superseded by site-language/index.html (R-220)
- Compared: Not compared
- Differences: The Devices table has shorter rows and separate columns for each metric. It holds its own colours and has no link to the design tokens.

- Compared: `2eb7e4d8a1043e8eb62d475a4ddb53dd53660617` (2026-12-26, DEV-011 and DEV-028). Checked the device connection editors with the wrapping phone navigation in `f5b57aef5b`. At 320 px with double text the [save warning](../mobile/index.html#secret-refusal) stays above the bar and [sharing instructions](../mobile/sharing-large.png) scroll between the title and Close. At [800 px](../site-language/rdp-medium.png) Set up fits alongside RDP. Other dialogs keep their existing sizing.

- Compared: `273c02da1429a524649c3b73c4d219cee87c354b` (2026-12-26, MOB-010). Phone Settings shows the hub address above the status at [390 px](../mobile/hub-390.png). At [320 px and 200% text](../mobile/hub-320.png), the address wraps at a domain boundary below the Hub label. The status fits on one line in WebKit, Firefox and Chromium. Desktop screens are unchanged.

- Compared: `fef451a99a7807244fcea7afd14f266965e74c17` (2026-12-26, MOB-010). Phone Settings now uses the existing neutral dot and Unknown label when the check is inconclusive. The reachable row at 320 px with double text and 390 px still matches both reviewed WebKit captures byte for byte. All eight state checks passed.

- Compared: `5573d16d260b0ba64a6ba84129d6560f47373a61` (2026-12-26, DEV-011). Reviewed the 320px RDP and VNC editor warnings and the 640 × 320 Screen Sharing dialog. Warnings wrap and the close action remains visible. All 54 browser checks passed.

- Compared: `8a2c4e551eb343672d3207ba9e690cf0518c8491` (2026-12-26, MOB-044). Reviewed the phone scanner camera fallback and renewed invite at 320px. All 30 scanner and invite checks passed after adding the authenticated synthetic shell. The combined dialog and phone navigation dependencies passed 17 WebKit checks across Agent Usage, phone Hub and connection editors. Native camera access remains unverified.

- Compared: `a5403ba52fe2e795918a711d0b696f728ecebfd8` (2026-12-26). CVM-030. The cloud form opts into a solid dialog. The provider and selected filename wrap at enlarged text, with a native file control inside a visible focus ring. The shared Devices route leaves other panels unchanged.

- Compared: `00dd268e80b0cb3c2cbee858baada424ded73653` (2026-12-26, SET-004, MOB-010). Reviewed the shared Settings section list in WebKit. [Hub at 320 px and double text size](../mobile/settings-320.png) keeps the status above the phone bar. At [390 px](../mobile/settings-390.png) the address and status stay together. [Outside connections](../settings-v2/outside-320.png) wraps onto two lines in OpenDyslexic. The selected section and keyboard focus stay visible as the list scrolls. All 24 checks passed in Chromium, Firefox and WebKit.

- Compared: `f38a86a42c647fecda2e9061fcc6d0d4a3954df1` (2026-12-26). WebKit kept the provider and filename readable in the narrow cloud dialog, the certificate subject wrapped above Test connection, and the rejected username next to Not saved. Reviewed the renewed device invitation at 320px and the network notice above phone navigation. All 111 focused browser checks passed across Chromium, Firefox and WebKit.
