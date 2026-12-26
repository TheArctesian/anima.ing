# One page for all integrations

- From: the operator, 2026-12-26
- Source: a chat with a coding session
- Status: Framed
- Serves: not known
- Owner if it becomes work: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.5 (Settings > Integrations, ENG-002, ITG-001 to ITG-008)
- Effort: M (an estimate). Recommendation: should

## The idea

Settings > Integrations becomes the one place for each account that the hub uses: the coding agents (Claude Code and Codex), GitHub, the person's own cloud accounts, and each later integration. A list on the left shows each one with its state. The part on the right connects it, repairs it and removes it. A new integration is one more row, not a new page.

The operator: "we need a unified panel for all of these integrations go in, so beyond just the CC and codecs, you also need for the bring your own cloud, so for all the clouds that we support, and then for future integrations as well as the GitHub page, all of these come in together or should be displayed as one integrations page."

The sketch is [index.html](index.html). Its names and figures are samples.

## Evidence

The application on `dev` at `4c7b492381` (2026-12-26). The accounts are in three places:

| Integration | Where it is today | Controls that the page must keep |
| --- | --- | --- |
| GitHub | Settings > Integrations | Connect GitHub, Install on GitHub, Continue in browser, Delete App on GitHub, Cancel, Use key file; for each account Sync now, Pause or Resume, Disconnect, Recent syncs, the health, the last sync and the last error |
| Hetzner Cloud, DigitalOcean, Vultr, Amazon Web Services, OVHcloud, Proxmox VE (CVM-030 to CVM-033) | A dialog of Devices | Connect account, New credentials, Limits, Disconnect, New server, Import server; for each server Install command, Automatic delete, Delete, Remove from list |
| Claude Code and Codex on the hub (THR-264) | The page of a bot | The state of the runner, Copy from a node, Remove the copy |
| Dawarich | The hub has the source. No screen for it was found in the client | Connect, Sync now, Pause or Resume, Disconnect |

## Overlap check

- extensions-plan.md Section 4.5 owns the page. ITG-001 groups the rows by extension and gives the page two tabs, Sources and Outputs. The sketch groups by kind of service and has no tabs, so the plan must change first.
- cloud-machines.md owns the rules of a cloud account, and agent-threads.md the sign-ins of the hub. Their rules do not change. Only a person connects or disconnects an account.
- API keys, Notifications, MCP and VPN stay sections of their own. The sketch does not move them.
- Checked on 2026-12-26 with a keyword search, not a full read.

## Narrowest version, and when to stop

- Narrowest version: the page with the three groups that exist (agents, GitHub, clouds), with the forms and the calls of today. Devices and the page of a bot get a link to it, and keep New server and the choice of a program.
- The button Sign in for a coding agent is new: the hub has no such call, so it needs a contract text of its own (CON-001). The rest needs no new function of the hub.
- Stop if: the operator prefers the accounts beside the work that uses them.

## Open questions

- Is the layout of the sketch right? (yes/no)

## Reviews
