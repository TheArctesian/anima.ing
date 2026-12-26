# The record of the mockup index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [index.html](../index.html)
- Owner: [design-spec.md](../../spec/design-spec.md) Section 5; [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md) for the Projects screens
- Screens: [devices](../../../apps/client/src/routes/devices), [projects](../../../apps/client/src/routes/projects), [logs](../../../apps/client/src/routes/logs), [settings](../../../apps/client/src/routes/settings), [sign-in](../../../apps/client/src/routes/sign-in)
- State: Superseded by site-language/index.html (R-220)
- Compared: Not compared
- Differences: The Devices table has shorter rows and separate columns for each metric. It holds its own colours and has no link to the design tokens.

- Compared: `273c02da1429a524649c3b73c4d219cee87c354b` (2026-12-26, MOB-010). Phone Settings shows the hub address above the status at [390 px](../mobile/hub-390.png). At [320 px and 200% text](../mobile/hub-320.png), the address wraps at a domain boundary below the Hub label. The status fits on one line in WebKit, Firefox and Chromium. Desktop screens are unchanged.

- Compared: `fef451a99a7807244fcea7afd14f266965e74c17` (2026-12-26, MOB-010). Phone Settings now uses the existing neutral dot and Unknown label when the check is inconclusive. The reachable row at 320 px with double text and 390 px still matches both reviewed WebKit captures byte for byte. All eight state checks passed.

- Compared: `c11d91ae200099ec586b8ccf64fdaacebd2180a1` (2026-12-26, NAV-010). Reviewed both phone heads by source. Only the active document title changes. No visible title row, layout or style changes. All 12 Chromium, Firefox and WebKit checks passed across Devices, Settings, device details and Back in both themes.
