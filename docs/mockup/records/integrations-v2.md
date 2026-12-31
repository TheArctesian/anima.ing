# The record of the mockup integrations/v2.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [integrations/v2.html](../integrations/v2.html)
- Owner: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.5 (task IT-8)
- Screens: The Settings section [integrations](../../../apps/client/src/lib/integrations)
- State: Approved (operator, 2026-12-31, "Approve, build it"). IT-9 builds it. The application has the layout of [integrations/index.html](../integrations/index.html) until then.
- Compared: Not compared. No part of this layout is built.
- Differences: The strip above the application names the parts that wait for other work: several accounts and Test, agents other than Claude Code and Codex, versions on each computer, the sign-in for clouds, domains and registries. The commands, the codes and the figures are samples.

The main rule of the layout is few steps (operator, 2026-12-31, relayed by the session that coordinates the Integrations
work: "Big thing throughout this entire thing is minimsing friction"). The button "Clicks and fields" shows the count.
The numbers were measured with real clicks in WebKit on 2026-12-31, the present page at `e5584c467c` and the mockup. They start at the open page with nothing connected.

| Flow | Now | Proposed |
| --- | --- | --- |
| Claude Code | 4 clicks, 1 field | 1 click, 1 field |
| Codex | 4 clicks, 0 fields | 1 click, 0 fields |
| Hetzner Cloud | 4 clicks, 1 field | 2 clicks, 1 field |
| Cloudflare | Not possible in the application | 2 clicks, 1 field |

IT-9 must prove three things that the mockup only draws:

- The page of the vendor opens and the code goes to the clipboard from the one click. When a browser refuses, the button Copy the code stays, which is one more click.
- A pasted value connects by itself only when it has the shape of a key of that vendor. Any other value shows the button Connect and goes nowhere before that. The shape of each vendor is not checked yet.
- A Global API Key of Cloudflare (`cfk_`) is refused in the form, before it goes to the hub.
