# Style guide for the user pages

This guide says how to write a page in `docs/user/`, so that each page reads the same way.

The pages are for people who have never used Anima.ing, and for coding agents that read the Markdown copy of the pages. Write so that both can follow a page with no other help.

Simplified Technical English (ASD-STE100) does not apply to the pages. The planning documents of this repository use it; the pages use this guide. This guide keeps three of its rules and permits more.

## Three rules that stay

1. **Write one instruction in one sentence.** "Open Settings. Select Devices." Not "Open Settings and select Devices, then …".
2. **Use the active voice.** "The hub runs the check every minute." Not "The check is run every minute."
3. **Use one word for one thing.** Use the words in the table below. Do not change a word to make the text more varied.

## What this guide permits

- Write "you" for the person who reads the page, and "we" for the Anima.ing project. "We recommend SSH."
- A descriptive sentence can be longer than 25 words when a shorter one would lose a fact. Prefer short sentences.
- Write the way you would explain the step to a person next to you: plain words, no jargon that the page does not explain.

## Words

The design specification (`docs/spec/design-spec.md`, Section 2) gives the terms. A page uses the word in the column "On a page". Use it the same way on each page.

| On a page | What it is | Do not write |
| --- | --- | --- |
| you | The person who uses Anima.ing (the "operator" of the specification) | the operator, the user |
| device | A computer, server, virtual machine or network appliance that Anima.ing manages | host, node, box, server (for any device) |
| hub | The Anima.ing server process that watches your devices | server, backend, controller |
| the app | The Anima.ing application on your computer or phone (the "client"). Name the platform when it matters: "the app on macOS" | the client, the desktop client, the GUI |
| `anima` | The command line program | the CLI tool, the binary |
| `anima mcp` | The MCP server of the command line, for AI agents | the MCP, the plugin |
| AI agent | A program that an AI model controls, for example a coding agent | bot, assistant |
| check | One test that finds if a device or a service is available | monitor, probe |
| session | One remote access connection from the app to a device | connection (for a session) |
| gateway | The process that turns RDP and VNC into a view in the app | proxy |

The titles of the side menu use "machines" ("Reach your machines"). In the text of a page, use "device".

## The shape of a page

- **Title and first sentence.** A page starts with its title, `# Title`, in sentence case. The next line is one plain sentence that says what the page is for: "This page shows how to open an SSH session to a device."
- **Steps.** A page that tells how to do a task gives numbered steps. Each step is one action. The last step is a check that tells you that it worked: "Run `anima devices list`. The new device is in the list."
- **Commands.** Put each command in its own code block that a person can copy. Do not put a `$` prompt or the output in the same block. Give the output in a second block when it helps. Write each command exactly as the [CLI reference](reference/README.md) shows it.
- **Choices.** When there are two or more ways to do one thing, compare them in a table. Then say which way we recommend, and why, in one sentence.
- **Limits.** Name each limit that you can meet, in plain words: "There is no public download yet." "The free hosted hub sleeps when no device is connected." Do not hide a limit, and do not make it sound smaller than it is.
- **Not public yet.** A function that is released but not public carries the tag "Not public yet", and one sentence that says how to get it.

## Tone

Plain and honest. Say what Anima.ing does, what it does not do, and what we recommend. Do not use words that sell: "seamless", "powerful", "simply", "just", "easy", "blazing". If a step is hard, say so and help.

## What a page does not hold

- **No planning words.** A page does not name a requirement identifier, a ruling, a plan, a task or a decision number. These are in the planning documents. A page does not link to `docs/plans/`, `docs/proposals/` or `docs/rulings.md`.
- **Only what is released.** A page describes only what you can get from a release. A function that is not released is not on a page.
- **No private business facts.** A page can describe the paid hosted option: what it does, what it includes and how to start it. A page does not give a price, a cost, a funding fact or a trademark finding. For a price, link to the pricing page of `www.anima.ing`. That page does not exist yet, so no page shows a price.
- **Numbers from their owner.** A number about the hosted hub (for example how many devices the free hub is good for) comes from the hosted-mode rules. When those rules change, the page changes.
- **No secrets.** An example uses a placeholder, such as `<hub-address>` or `<token>`, and the names `example.com` and `device-1`. Never put a real token, key, password or address in a page.

## Links

- Link to a different page with a relative link to its file, for example `../reach/ssh.md`. `bun run quality:documents` checks each relative link.
- Link to a source file of the code with its full address on GitHub.
- Do not link to a planning document.

## Where each rule comes from

This guide is not a page, so it can name its sources. The requirements are in [user-documentation.md](../proposals/user-documentation.md) Section 6.

| Part of this guide | Requirements |
| --- | --- |
| Three rules that stay; what this guide permits; words | UDOC-017; the design specification, Section 0 (rules 1, 4 and 6) and Section 2 |
| Tone | UDOC-018 |
| The shape of a page | UDOC-011 to UDOC-014, UDOC-016 |
| What a page does not hold | UDOC-019, UDOC-020, UDOC-050; constraints D2 and D3 of the proposal |
