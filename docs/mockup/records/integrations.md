# The record of the mockup integrations/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [integrations/index.html](../integrations/index.html)
- Owner: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.5 (ITG-001 to ITG-016; tasks IT-1 to IT-6), R-977, R-978, R-976
- Screens: The Settings section [integrations](../../../apps/client/src/lib/integrations)
- State: Built, not merged yet (approved by the operator, 2026-12-27, in chat: "Yes, build the integrations page")
- Compared: `83f30a488a257d1d08537f8c09947d410d36fc30` (2026-12-27). Compared the list, the filters and the details of an agent, GitHub and a cloud with the synthetic hub at 1440 px (dark and light) and 390 px in Chromium; the same checks passed in WebKit and Firefox.
- Compared: `a9acdff66bf9bb38840e631699772eef84f185bb` (2026-12-27, IT-4 to IT-6), with the synthetic hub at 1440 px (dark and light) and 390 px in WebKit and Chromium. The group Books and films, the detail of Goodreads and the line about Notifications agree. The part "VPN exits on this computer" shows in the desktop application only, so it was compared by source and component tests.
- Compared: `9478fbe5f3b86073b77f6efd27be729a49cd9c3a` (2026-12-27, IT-3), with the synthetic hub at 1440 px (light) and 390 px in WebKit; the page checks passed in WebKit and Chromium. "Sign in" shows first for an agent with no sign-in, "Sign in again" beside "Copy again" and "Remove the copy" for one with a sign-in. The steps with the page and the code were compared by source and component tests.
- Compared: `56e0d5d68073f1064993774c309074b592a4e4e2` (2026-12-31, CVM-034 to CVM-036), WebKit with the synthetic hub at 320 px (dark), 390 px (light) and 1280 px (dark), paste.spec.ts. The connect form of Amazon Web Services has the text of what a person can do, the name first, the region, the page, the rights, the command and one paste, as drawn. "Copy command" is beside the command and "Show whole command" below it. The forms of the other clouds were compared by source.
- Differences: The mockup opens "Sign in" and "Copy from a computer" as steps with Back; the application shows both in the same part, with "Cancel sign-in". The application shows the servers of a cloud with "New server" and "Import server", and the state of the runner for an agent.
