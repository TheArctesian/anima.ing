# The record of the mockup integrations/v2.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [integrations/v2.html](../integrations/v2.html)
- Owner: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.5 (tasks IT-8 and IT-9)
- Screens: The Settings section [integrations](../../../apps/client/src/lib/integrations)
- State: Built (approved by the operator, 2026-12-31, in chat: "Approve, build it"; the merge: "Yes, merge to dev")
- Compared: `248f4db8965edea1e258f33d1d9617e4b899962d` (2026-12-31, IT-9), with the synthetic hub at 1440 px (dark and light) and 390 px (dark) in WebKit; the page checks passed in WebKit and Chromium. The first use, the list with "Add more", the dialog Add, the sign-in of Claude Code and Codex and the panel after a connection agree.
- Compared: `75f300b8d717ae7b0591bb86ef75c0051323a20a` (2026-12-31, IT-10), with a hub in memory in a build that is not committed, at 1440 px and 390 px, dark and light, in WebKit. The accounts of a coding agent agree with the scene of Codex: name, Default, state, kind, bots, Test, and "Sign in again" as the main button of an account that needs it. Differences: the menu opens from an arrow that is joined to the main button, as in the other split buttons of the application. One account shows no name (THR-342). The page of this commit does not show accounts, because no hub serves them yet.
- Compared: `c31740fba67e6d5eabd4cd6ee9ebdfbe4c7ff3ca` (2027-01-01, IT-10), with sample answers of the hub at 1440 px and 390 px, dark, in WebKit. The page now shows the accounts, and they agree with the scene of Codex as in the comparison before this one. "Add account" is in the header of the agent. The way to give an API key does not show, because it waits for TH257.
- Compared: `305bb6b97bb0049dfef7b3548ce3e2d3da1bc0d7` (2027-01-01, IT-10), with sample answers of the hub at 1440 px and 390 px, dark, in WebKit. "Use an API key" shows one line below the sign-in, with the words about the bill and the spending limit, as the scene of an agent draws it. Differences: the words stand below the field, and the form has the button "Save the key" for a key that is typed or that does not have the shape of a key of the vendor. The question of "Make default" says that the vendor bills each request when the account is a key; the mockup does not draw this.
- Differences: A cloud connects with the button Connect, and its own page opens from a link in the form, because the form of the clouds is the work of a different branch. The application shows the state of the runner for an agent, and the servers of a cloud with "New server" and "Import server". A row that needs attention shows its reason and a dot. The strip above the application names the parts that wait for other work: several accounts and Test (built with IT-10), agents other than Claude Code and Codex, versions on each computer, the sign-in for clouds, domains and registries. The commands, the codes and the figures are samples.

The main rule of the layout is few steps (operator, 2026-12-31, relayed by the session that coordinates the Integrations
work: "Big thing throughout this entire thing is minimsing friction"). The button "Clicks and fields" shows the count.
The numbers were measured with real clicks in WebKit on 2026-12-31, the present page at `e5584c467c` and the mockup. They start at the open page with nothing connected.

The column Built is from the browser checks of IT-9 (`browser/acceptance/settings/integrations/connect.spec.ts`), with a hub of the test.
For Hetzner Cloud it adds one click for the link to the page of the vendor, which the check does not press.

| Flow | Before | Proposed | Built |
| --- | --- | --- | --- |
| Claude Code | 4 clicks, 1 field | 1 click, 1 field | 1 click, 1 field |
| Codex | 4 clicks, 0 fields | 1 click, 0 fields | 1 click, 0 fields |
| Hetzner Cloud | 4 clicks, 1 field | 2 clicks, 1 field | 3 clicks, 1 field |
| Cloudflare | Not possible in the application | 2 clicks, 1 field | Not built |

The mockup only draws three things. Their state after IT-9:

- The page of the vendor opens and the code goes to the clipboard from the one click. This is proved in Chromium with its real clipboard when the site may write to it. When a browser refuses, one button copies the code and opens the page, which is one more click. Safari and the desktop application are not proved (HT-553).
- A pasted code of Claude Code finishes by itself only when it has two long parts with `#` between them. No real code was compared with this shape. Any other value shows "Finish sign-in" and goes nowhere before that. The keys of the clouds do not connect by themselves yet.
- Not built: a Global API Key of Cloudflare (`cfk_`) is refused in the form, before it goes to the hub.
