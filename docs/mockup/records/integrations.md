# The record of the mockup integrations/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [integrations/index.html](../integrations/index.html)
- Owner: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.5 (ITG-001 to ITG-016; tasks IT-1 to IT-6), R-977, R-978, R-976
- Screens: The Settings section [integrations](../../../apps/client/src/lib/integrations)
- State: Superseded by integrations/v2.html (operator, 2026-12-31)
- Compared: `83f30a488a257d1d08537f8c09947d410d36fc30` (2026-12-27). Compared the list, the filters and the details of an agent, GitHub and a cloud with the synthetic hub at 1440 px (dark and light) and 390 px in Chromium; the same checks passed in WebKit and Firefox.
- Compared: `a9acdff66bf9bb38840e631699772eef84f185bb` (2026-12-27, IT-4 to IT-6), with the synthetic hub at 1440 px (dark and light) and 390 px in WebKit and Chromium. The group Books and films, the detail of Goodreads and the line about Notifications agree. The part "VPN exits on this computer" shows in the desktop application only, so it was compared by source and component tests.
- Compared: `9478fbe5f3b86073b77f6efd27be729a49cd9c3a` (2026-12-27, IT-3), with the synthetic hub at 1440 px (light) and 390 px in WebKit; the page checks passed in WebKit and Chromium. "Sign in" shows first for an agent with no sign-in, "Sign in again" beside "Copy again" and "Remove the copy" for one with a sign-in. The steps with the page and the code were compared by source and component tests.
- Compared: `393090d3ab1553cd7e1e269cfdd1463fd16621ff` (2026-12-31, ITG-010, IT-7), with the synthetic hub at 1440 px (dark and light) and 390 px in WebKit. The list, the filters and the detail agree. The clouds and the reading services now show their brand marks where the mockup draws letters. On a phone the state of a row is on a line below its facts, and the mockup draws it at the end of the row. All 12 page checks passed in WebKit.
- Compared: `248f4db8965edea1e258f33d1d9617e4b899962d` (2026-12-31, IT-9). The application has the layout of [integrations/v2.html](../integrations/v2.html) from this commit, so this mockup shows the page of before.
- Compared: `75f300b8d717ae7b0591bb86ef75c0051323a20a` (2026-12-31, IT-10), by source. This commit adds the accounts of a coding agent, which no page shows yet. [integrations/v2.html](../integrations/v2.html) draws them; this mockup still shows the page of before.
- Compared: `c31740fba67e6d5eabd4cd6ee9ebdfbe4c7ff3ca` (2027-01-01, IT-10), by source. The page now shows the accounts of a coding agent. [integrations/v2.html](../integrations/v2.html) draws them; this mockup still shows the page of before.
- Compared: `305bb6b97bb0049dfef7b3548ce3e2d3da1bc0d7` (2027-01-01, IT-10), by source. The page now takes an API key as an account of a coding agent. [integrations/v2.html](../integrations/v2.html) draws it; this mockup still shows the page of before.
- Differences: The mockup opens "Sign in" and "Copy from a computer" as steps with Back; the application shows both in the same part, with "Cancel sign-in". The application shows the servers of a cloud with "New server" and "Import server", and the state of the runner for an agent.
