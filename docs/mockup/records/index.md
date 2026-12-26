# The record of the mockup index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [index.html](../index.html)
- Owner: [design-spec.md](../../spec/design-spec.md) Section 5; [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md) for the Projects screens
- Screens: [devices](../../../apps/client/src/routes/devices), [projects](../../../apps/client/src/routes/projects), [logs](../../../apps/client/src/routes/logs), [settings](../../../apps/client/src/routes/settings), [sign-in](../../../apps/client/src/routes/sign-in)
- State: Superseded by site-language/index.html (R-220)
- Compared: Not compared
- Differences: The Devices table has shorter rows and separate columns for each metric. It holds its own colours and has no link to the design tokens.

- Compared: `2eb7e4d8a1043e8eb62d475a4ddb53dd53660617` (2026-12-26, DEV-011 and DEV-028). Checked the device connection editors with the wrapping phone navigation in `f5b57aef5b`. At 320 px with double text the [save warning](../mobile/index.html#secret-refusal) stays above the bar and [sharing instructions](../mobile/sharing-large.png) scroll between the title and Close. At [800 px](../site-language/rdp-medium.png) Set up fits alongside RDP. Other dialogs keep their existing sizing.
