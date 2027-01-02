---
kind: Plan
state: In progress
evidence: Version 0.32 (2026-12-31) adds Section 19: each device in the SSH programs of the person, on by default (R-1002), and four steps from a new device to a session (R-1000). The requirements of 19.2 are approved and OD-CMD12 is decided (R-1001); those of 19.2.1 are not approved. Version 0.27 (2026-12-27) gives the output for a person its style (CMD-023, CMD-027, task T18). Version 0.26 (2026-12-25) builds MCP-025 and MCP-026 (R-120, tasks T11 to T13). Version 0.25 (2026-12-24) adds one command to `anima ssh` (CMD-030, RA-091), MCP-060, and builds MCP-024 (R-936). Version 0.24 (2026-12-23) adds `anima cloud account servers`, `anima cloud server import` and `forget`, and the tool `anima_cloud_found_servers` (R-930, CVM-T3). Version 0.23 (2026-12-23) adds `anima cloud account limit` and `anima cloud server end`, with no tool (R-929, CVM-T2). Version 0.22 (2026-12-23) adds `anima cloud account`, `anima cloud server` and five tools in the tool set `cloud` (R-928, CVM-T1). Version 0.21 (2026-12-19) adds `anima device os-update list`, `history` and `automatic`, and the MCP reads `anima_device_os_update_list` and `anima_device_os_update_history` (R-905, OS5-A7). Version 0.20 (2026-12-19) adds `anima update plan` and the MCP read `anima_update_plan` (R-914, OD-W72) to Section 7. Version 0.19 (2026-12-18) adds `anima update` and the MCP read `anima_update_status` (R-900, task U6-hub of the daemon and hub update plan) to Section 7; the rollout mutations have no tool. Version 0.17 (2026-12-15) adds the operator-only A2s storage check. Version 0.16 (2026-12-12) adds `anima agents tree raise`, `keep` and `approve` (TH83 and TH84 of agent-threads.md) to the commands with no MCP tool in Section 7. Version 0.15 (2026-12-12) records that `anima agents tree` (TH80 and TH82 of agent-threads.md, R-873) has no MCP tool, with the reason in Section 7. Version 0.14 (2026-12-11) adds `anima billing` and the tool set `billing` (`anima_billing_plan`) for the plan of the Anima.ing account (R-845, HM-T68); built on branch hub/billing-usage-20261211. Version 0.13 (2026-12-08) records R-770 (OD-THR149 to OD-THR152 of agent-threads.md): MCP tools may import, forget and start a new session on a node, and prompt and stop each thread; no tool answers, reads content or continues a session. Built by TH211 on branch sessions/th208-import-start. Version 0.12 (2026-12-08) records R-768: the exception of MCP-006 also lets a tool confirm the terms of a bot of Code (OD-THR141 B of agent-threads.md), with any write token; the tool waits for TH195. Version 0.11 (2026-12-08) records R-767: the exception of MCP-006 for agent sessions and bots of Code also holds for an API key of write scope; the tools wait for TH195 and TH201 of agent-threads.md, which the ruling names. Version 0.10 (2026-12-08) records R-766: MCP-006 gets an exception for agent sessions (list, start, run, pause, resume, stop and import them, and make, change and delete a bot of Code); no tool answers an approval or a question, changes "Who may ask", or reads or copies a sign-in. Not built; the tools wait for TH195 and TH201 of agent-threads.md. Version 0.9 (2026-12-04) records R-740, R-741 and R-739: Section 11 (`anima tui`) is approved, and TU2 to TU10 start when R8d is Done. Version 0.8 (2026-12-02) adds the operator-approved MI7 repair of Linux MCP startup and its connection check; installed checks remain open. Version 0.7 (2026-11-29) adds MCP-059 and OD-CMD11 from the operating systems sweep of 2026-11-29 (the vault note Ideas from Operating Systems); they are not approved. Version 0.6 adds items from the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers), and none of them is approved. R-440 (operator, first-hand, 2026-11-23) approves ROU-001 to ROU-016; the MCP-006 exception for a routed session or command line still has no effect before RT7. The command line and the MCP server are on `main`. The test against a real hub is open ([GH-60](../work-items/device-manager/GH-60.md)). R-120 (operator, 2026-11-16): the MCP server is fully automatic by default (MCP-024 to MCP-026); ruled and not built; tasks T11 to T13 build it (R-156), all Not started. Section 11 (2026-11-18) is the direction for `anima tui`, a read-only terminal screen. R-168 (operator, 2026-11-18, first-hand) decided OD-TUI1 to OD-TUI5 and OD-TUI8 and names task TU1. No TUI requirement is approved. TU1 has its record (2026-12-03); no other TU task is built. Version 0.18 (2026-12-18) adds the monthly usage and extra use to `anima billing` and `anima_billing_plan` (R-906, HM-T69). Version 0.17 (2026-12-15) adds the operator-only A2s storage check. Version 0.16 (2026-12-12) adds `anima agents tree raise`, `keep` and `approve` (TH83 and TH84 of agent-threads.md) to the commands with no MCP tool in Section 7. Version 0.15 (2026-12-12) records that `anima agents tree` (TH80 and TH82 of agent-threads.md, R-873) has no MCP tool, with the reason in Section 7. Version 0.14 (2026-12-11) adds `anima billing` and the tool set `billing` (`anima_billing_plan`) for the plan of the Anima.ing account (R-845, HM-T68); built on branch hub/billing-usage-20261211. Version 0.13 (2026-12-08) records R-770 (OD-THR149 to OD-THR152 of agent-threads.md): MCP tools may import, forget and start a new session on a node, and prompt and stop each thread; no tool answers, reads content or continues a session. Built by TH211 on branch sessions/th208-import-start. Version 0.12 (2026-12-08) records R-768: the exception of MCP-006 also lets a tool confirm the terms of a bot of Code (OD-THR141 B of agent-threads.md), with any write token; the tool waits for TH195. Version 0.11 (2026-12-08) records R-767: the exception of MCP-006 for agent sessions and bots of Code also holds for an API key of write scope; the tools wait for TH195 and TH201 of agent-threads.md, which the ruling names. Version 0.10 (2026-12-08) records R-766: MCP-006 gets an exception for agent sessions (list, start, run, pause, resume, stop and import them, and make, change and delete a bot of Code); no tool answers an approval or a question, changes "Who may ask", or reads or copies a sign-in. Not built; the tools wait for TH195 and TH201 of agent-threads.md. Version 0.9 (2026-12-04) records R-740, R-741 and R-739: Section 11 (`anima tui`) is approved, and TU2 to TU10 start when R8d is Done. Version 0.8 (2026-12-02) adds the operator-approved MI7 repair of Linux MCP startup and its connection check; installed checks remain open. Version 0.7 (2026-11-29) adds MCP-059 and OD-CMD11 from the operating systems sweep of 2026-11-29 (the vault note Ideas from Operating Systems); they are not approved. Version 0.6 adds items from the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers), and none of them is approved. R-440 (operator, first-hand, 2026-11-23) approves ROU-001 to ROU-016; the MCP-006 exception for a routed session or command line still has no effect before RT7. The command line and the MCP server are on `main`. The test against a real hub is open ([GH-60](../work-items/device-manager/GH-60.md)). R-120 (operator, 2026-11-16): the MCP server is fully automatic by default (MCP-024 to MCP-026); ruled and not built; tasks T11 to T13 build it (R-156), all Not started. Section 11 (2026-11-18) is the direction for `anima tui`, a read-only terminal screen. R-168 (operator, 2026-11-18, first-hand) decided OD-TUI1 to OD-TUI5 and OD-TUI8 and names task TU1. No TUI requirement is approved. TU1 has its record (2026-12-03); no other TU task is built.
---

# Anima command line and MCP plan

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

Version 0.33 (2027-01-01): Section 7 adds several cloud servers in one order with four tools of the tool set `cloud`, and `anima cloud server retry` (CVM-034, task CVM-T6). Version 0.32 (2026-12-31) adds Section 19: each device in the SSH programs of the person, on by default (R-1002), and four steps from a new device to a session (R-1000). The requirements of 19.2 are approved and OD-CMD12 is decided (R-1001); those of 19.2.1 are not approved. Version 0.31 (2026-12-30): the row `bots` of Section 7 gives the reason that Stop everything is a command and not a tool (WKS-057, task WK9). Version 0.30 (2026-12-30): the row `bots` of Section 7 gives the reason that a message to the lead of a workstream is a command and not a tool (WKS-048, task WK5). Version 0.29 (2026-12-30): the server gives its logo to the MCP client (MCP-061). Version 0.28 (2026-12-29): the row `bots` of Section 7 names the two tools of workstreams and the reason that the tools of a lead are not tools of `anima mcp` (WKS-014, WKS-030, task WK4). Version 0.27 (2026-12-27): the sign-in choice is a list with arrow keys, and messages, tables and help have one style at a terminal (CMD-020, CMD-023, CMD-027, task T18). Version 0.26 (2026-12-25): the switch of MCP-025, the audit of MCP-026 and the switch in Settings are built (R-120, tasks T11 to T13). Version 0.25 (2026-12-24): `anima ssh DEVICE -- COMMAND` runs one command, MCP-060 tells an agent of it, and the change tools are `allow` with nothing saved (R-936, task T11). Version 0.24 (2026-12-23): Section 7 adds `anima cloud account servers` with the tool `anima_cloud_found_servers`, and `anima cloud server import` and `forget`, with the reason that they have no tool (R-930, CVM-T3). Version 0.23 (2026-12-23): Section 7 adds `anima cloud account limit` and `anima cloud server end`, with the reason that they have no tool (R-929, CVM-T2). Version 0.22 (2026-12-23): Section 7 adds `anima cloud account`, `anima cloud server` and five tools in the tool set `cloud` (R-928, CVM-T1). Version 0.21 (2026-12-19): Section 7 adds the MCP reads `anima_device_os_update_list` and `anima_device_os_update_history` to the tool set `devices`, with the reason that the automatic switch has no tool (R-905, OS5-A7). Version 0.20 (2026-12-19): Section 7 adds the MCP read `anima_update_plan` to the tool set `releases` (R-914, OD-W72). Version 0.19 (2026-12-18): Section 7 adds the MCP read `anima_update_status` to the tool set `releases`, with the reason that the rollout mutations have no tool (R-900, U6-hub).

Version 0.18 (2026-12-18): `anima billing` and `anima_billing_plan` also give the monthly usage and extra use of the account (R-906; HM-T69 of hosted-mode.md).
Version 0.17 (2026-12-15) adds the A2s retained image check to Section 7 (R-884).

Version 0.16 (2026-12-12): Section 7 adds `anima agents tree raise`, `keep` and `approve` (TH83, TH84), with the reason that they have no MCP tool.

Version 0.15 (2026-12-12): Section 7 gives the reason that `anima agents tree` has no MCP tool (R-873).

Version 0.14 (2026-12-11): `anima billing` (`login`, `logout`) and the read-only tool `anima_billing_plan` in the new tool set `billing` read the plan of the Anima.ing account, never the hub (R-845, R-846; HM-T68 of [hosted-mode.md](../proposals/hosted-mode.md)). Built on the branch `hub/billing-usage-20261211`.

Version 0.13 (2026-12-08): R-770 records OD-THR152 A in the exception of MCP-006 (Section 7). Built by TH211.

Version 0.12 (2026-12-08): R-768 (operator, first-hand: "Any write token") lets a tool of the MCP-006 exception confirm the terms of a bot of Code. Not built.

Version 0.11 (2026-12-08): R-767 (operator, first-hand: "also the API key") lets an API key of write scope use the tools of the MCP-006 exception for agent sessions and bots; "Who may ask" stays with a login token. Not built.

Version 0.10 (2026-12-08): R-766 (operator, first-hand: "MCPs should be able to manage sessions") adds an exception to MCP-006 for agent sessions and bots of Code (Section 7). Not built.

Version 0.9 (2026-12-04): Section 11 (`anima tui`) is approved (R-739). R-740 decided OD-TUI6 and R-741 decided OD-TUI7. TU2 to TU10 are named and start when R8d is Done (R-168).

Version 0.8 (2026-12-02): MI7 repairs Linux key-store access when an agent removes the desktop environment, reports a key-store failure correctly, and adds a bounded connection check. The operator approved this work in chat.

Version 0.7 (2026-11-29): Section 17 adds MCP-059 and OD-CMD11 from the operating systems sweep of 2026-11-29 (vault note "Ideas from Operating Systems"). They are not approved.

Version 0.6 (2026-11-28): Section 7, "Monitoring reads", adds MCP-041 to MCP-043 and OD-MR1 and
OD-MR2 from the monitoring sweep of 2026-11-28 (vault note "Ideas from Monitoring"), and Section 13 adds CMD-039, CMD-040, MCP-054, MCP-055 and OD-CMD1, from the mesh VPN sweep
of 2026-11-28 (vault note "Ideas from Mesh VPN"). Section 14 adds CMD-041, MCP-044 to MCP-053 and OD-CMD2 to OD-CMD6, from the all-in-one sweep of 2026-11-28 (vault note "Ideas from All-in-One"). They are not approved.
Version 0.6 (2026-11-28) also: Section 15 adds MCP-056 (a fixed form of the metrics tool for a line
chart), CMD-042 (a command line that is older than its hub), two reserved names for functions of the design specification, and OD-MCP1, from the agent
multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers). None of them is
approved.
Version 0.6 (2026-11-28) also: Section 16 adds CMD-043 to CMD-045, MCP-057, MCP-058 and OD-CMD7 to OD-CMD10, from the remote access
sweep of 2026-11-28 (the note "Ideas from Remote Access" of the business vault). They are not approved.

Version 0.5 (2026-11-22): MCP-033 to MCP-035 count a group that can write a part only when the
group has a member other than the person and root, and check each link of a chain and the
interpreter of a script (R-442, 12.8).

Version 0.4 (2026-11-19): Section 12 adds `anima mcp install`, which puts the entry `anima` into the
configuration of each coding agent on this computer, and its control in the Settings section "MCP"
(MCP-027 to MCP-040, tasks MI1 to MI6). The operator asked for it (R-257).

Version 0.3 (2026-11-18): Section 11 adds `anima tui`, a read-only full-screen view of the
hub in a terminal (TUI-001 to TUI-083, tasks TU1 to TU10). The operator decided the direction in
R-168 (first-hand, 2026-11-18). The requirements are approved since version 0.9 (R-739). The idea folder
`docs/ideas/terminal-ui/` is deleted by the commit that adds the section (PLN-018).

Version 0.2 (2026-11-16): the MCP server is fully automatic by default (R-120, MCP-024 to
MCP-026).

Version 0.1 (draft, 2026-11-12). Operator instruction, 2026-11-12: "plan out a CLI first and then
a MCP such that coding agents like yourself can use it. The CLI should mirror all the app
functionality and so show the MCP". And: "all new features first get built into CLI then MCP then
the UI".

Identifiers: `CMD-nnn` for the command line, `MCP-nnn` for the MCP server, `TUI-nnn` for the terminal
screen (Section 11). The prefix `CLI-` is
already used for the graphical client (design specification Section 3.1), so this plan does not
use it. The decisions in this plan need a ruling number in [rulings.md](../rulings.md).

## 1. Purpose

The hub has one API (GraphQL, contract K1). The graphical client is one user of it. This plan adds
two more users of the same API, with one change to the hub: the actor kind of each audit log entry
(design specification Section 3.8.1, LOG-012 to LOG-020):

1. `anima`, a command line program for the operator and for scripts.
2. `anima mcp`, an MCP server in the same program, for coding agents.

## 2. What other tools do, and what Anima takes

| Tool | What Anima takes | What Anima does not take |
| --- | --- | --- |
| Azure CLI (Hosting benchmark, 2026-12-13) | Browser sign-in, explicit account and project selection, discoverable commands, stable JSON, readable tables, queries and resumable operations. See [Hosting acceptance](hosted-applications-plan.md#phase-1-acceptance). | No Azure runtime requirement or implied authority to provision. Keep Anima command names and output contracts. |
| Tailscale CLI | `--json` on each read command. Secrets from a file or standard input, never as an argument. | An output format that can change. Anima's JSON is the K1 field names, which are frozen. |
| Coolify CLI | Noun then verb (`server list`). Named contexts for more than one instance. | A token in a plain configuration file. |
| GitHub CLI (`gh`) | `auth login`, `auth status`, a token from standard input, a token from an environment variable, exit code 4 for "sign in". The `api` command for a raw request. | |
| clig.dev | Data on standard output, messages on standard error. Ask only when a person is at a terminal. A flag for each question. `NO_COLOR`. | |
| GitHub MCP server | Read-only by default. Tool sets that the operator selects. | |
| Sentry MCP server | The MCP server is a command of the CLI and uses its sign-in. | |
| Kubernetes MCP server | The server calls the API directly. It does not start the CLI. | |
| Coolify MCP server | Sensitive fields are never in a tool result. | |
| Anthropic tool guidance | A small number of tools, one for each task of an agent, not one for each API call. Names, not only IDs, in results. Short results by default. An error says what to do next. | |

Sources: the research notes of 2026-11-12 (tailscale.com/kb/1080/cli, github.com/coollabsio/coolify-cli,
cli.github.com/manual, clig.dev, modelcontextprotocol.io/specification/2026-07-28,
anthropic.com/engineering/writing-tools-for-agents, github.com/github/github-mcp-server).

## 3. Structure

- **CMD-001.** One crate, `crates/anima-cli/` (the folder that the extensions plan reserves for
  `anima run`), one binary, `anima`.
- **CMD-002.** One folder for each operator noun, with the names of the hub domains: `devices/`,
  `checks/`, `sessions/`, and so on. Each folder holds the GraphQL documents of that noun, its
  commands and its table output. The MCP tools live in `src/mcp/` (`src/mcp/tools/<set>.rs`, one
  file or folder for each tool set) and call the documents of the noun folders.
- **CMD-003.** `hub/` is the only code that talks to the network: the GraphQL request, the
  subscription socket, the error codes. The commands and the MCP tools both call the same typed
  operations. The MCP server must not start the `anima` program.
- **CMD-004.** Each GraphQL document is a `.graphql` file that is checked against
  `contracts/schema.graphql` when the crate is built or tested. A document that does not agree
  with K1 must fail the gates.
- **CMD-005.** The crate must not change the hub, K1 or any other contract.

## 4. Sign-in and tokens

The hub has two tokens that a program can hold (design specification INT-003):

| Token | Gets | Use |
| --- | --- | --- |
| Login token (user name, password, authenticator code; 30 days) | All operations | The operator at a terminal |
| API key (`anima_…`, read or write, expiry at most one year) | Not: sessions, files, credentials, trust decisions, device change or delete, retention, builds, VPN keys, API keys | Scripts and coding agents |

- **CMD-010.** `anima auth login` signs in by a one-time code, as `gh auth login` does
  (R-381; SGN-NEW-ask to SGN-NEW-status of Section 3b of
  [vault.md](../../contracts/extensions/vault.md)): it asks whether the hub is hosted by Anima.ing or
  self-hosted, shows a code and the address of a page, and waits while the person approves the
  code in the app or a browser. It never asks for a password or an authenticator code. With the app
  on the computer the app signs `anima` in, and nobody runs it.
- **CMD-011.** `anima auth login --with-token` reads an API key from standard input.
- **CMD-012.** The token is kept in the operating system key store (service `ing.anima.cli`,
  account: the hub origin). On Linux with no key store it is a file with mode `0600`, as the agent
  does (MET-013).
- **CMD-013.** `ANIMA_TOKEN` in the environment is used before the stored token. `ANIMA_HUB` and
  `--hub` select the hub. The default is `https://hub.anima.ing` (DNS-001).
- **CMD-014.** No command prints a stored token. No token goes into a URL, an argument, a log or
  an error message (LOG-007, SEC-009).
- **CMD-015.** A context is a name for one hub origin. `anima context add|use|list|remove`. The
  configuration file (`$XDG_CONFIG_HOME/anima/config.json`) holds contexts and no secret.
- **One sign-in (R-383, R-382; design in Section 3b of
  [vault.md](../../contracts/extensions/vault.md)).** The app signs `anima` in with a linked token of
  the kind `command_line`: `anima auth adopt --hub <origin> -` reads it from standard input
  (SGN-NEW-adopt). Signing out of the app signs `anima` out. `anima auth login` stays for a computer
  with no app. In a thread, `ANIMA_TOKEN` holds a token of the kind `thread` (SGN-NEW-thread), and
  `anima` sends the agent declaration (LOG-016) with each request that uses it. The limits of
  Section 7 stay limits of the MCP server; the command has no limits of its own for an agent.

## 5. Output and behaviour

- **CMD-020.** Each command prints a table for a person. With `--json` it prints JSON with the
  field names of K1: the bare value of the command's root field, with no envelope (a delete or
  revoke prints the bare ID string, an approval the bare boolean). Data goes to standard output;
  messages and errors go to standard error. A secret the hub shows once goes alone on standard
  output as one line (under its field with `--json`), with the "shown one time" note on standard
  error.
- **CMD-021.** Exit codes: 0 success, 1 failure, 2 wrong usage, 3 not found, 4 sign-in needed,
  5 not permitted, 6 conflict, 7 the hub or a dependency is not available. A command that waits
  for the state of an agent thread (`anima agents wait`, THR-197; `anima attach wait`, THR-157 of
  [agent-threads.md](../proposals/agent-threads.md)) also has a code of its own for each other
  end state (for example needs you, stalled, ended, state unknown), from a block that uses none of
  the numbers 1 to 7, and 124 for a timeout. Codes 1 to 7 keep the meanings above for such a
  command too: 2 for a target that matches more than one thread, 3 for one that is not found. The
  task that builds the first such command writes the numbers of the block here (R-535).
  `anima device watch --until` (CMD-044) also exits 124 at its timeout (R-501).
  `anima ask` (CMD-045) exits 0 for Allow, with a code of the block for Deny and for a thread
  that ends first, and 124 at its timeout (R-490).
- **CMD-022.** With `--json`, an error is `{"error":{"code","message","hint"}}` on standard error.
  `code` is a K7 code, or one of the local codes the hub has no code for: `USAGE` (wrong usage,
  exit 2), `FAILED` (a local failure such as an unreadable file, a failed write, a notification
  that did not arrive, or paging that stopped, exit 1) and `DECLINED` (the operator answered no
  to a confirmation, exit 1). `hint` is a command to run (the text shows it as ``run `...` ``) or
  a sentence (shown as it is). A usage error from the command line parser names the missing
  flags and points at the command's `--help`. Every string from the hub is cleaned of control
  characters before it reaches a terminal.
- **CMD-023.** A command asks a question only when standard input is a terminal. `--no-input`
  never asks and fails with the flag that is missing. A choice from a short list is made with the
  arrow keys or its number, and Enter takes the selected line; the first line is the default. A
  terminal that cannot draw the list (`TERM=dumb`, or narrower than 36 columns) gets the same
  question in words, with the same numbers and the same default.
- **CMD-024.** A command that deletes must ask for confirmation, or get `--yes` (DEV-014). For an
  action of the tier `name` of UI-033 of the [design specification](../spec/design-spec.md)
  (R-565), the question asks for the exact name of the thing, or the command takes
  `--confirm <name>`, and `--yes` does not waive it; the command sends the name in the argument
  `confirm` of the mutation, and the hub checks it. For a batch (DEV-033 and DEV-034 of the design
  specification, R-556) the value is the count of the devices: `--confirm <count>`.
  Every confirmation ends the same way: an answer other than `y` or `yes`, or other than the exact
  name for the tier `name`, is `DECLINED`, exit 1 with a message on standard error (and the JSON
  error under `--json`), so a script can tell that the delete did not run. Nothing is sent to the
  hub after a decline. What a question is about (a merge summary, the heads of a bulk merge) is
  shown on standard error before it is asked, with `--json` too: the operator never answers a
  question about something they were not shown.
- **CMD-025.** A secret that a command takes (a device password, a private key) comes from a
  prompt, from standard input (`-`) or from `--from-file`. Never from an argument.
- **CMD-026.** Lists take `--limit` and `--after` (the K1 cursor) and `--all`. `--all` stops
  with a failure when the hub repeats a cursor, and after 100,000 rows. The next-page hint keeps
  the filters and the `--limit` of the command that printed it.
- **CMD-027.** Colour is off when the output is not a terminal, `NO_COLOR` is set or `TERM` is
  `dumb`. At a terminal the output uses only the 16 ANSI colours, so that the scheme of the terminal
  applies, and never carries a meaning by colour alone: a status has the symbols of TUI-032, an error
  begins with `error:`, and the selected line of a list has a pointer. A table that is wider than the
  terminal changes its shape (the last column wraps or goes below its row, else each row becomes
  labels and values) and no value is cut. A pipe gets no colour, no symbol and no such change
  (operator, 2026-12-27: the style "A, pointer").
- **CMD-028.** `anima completion <shell>` prints shell completion.

## 6. Commands

"L" = needs the login token. All other commands also work with an API key (read commands with a
read key; change commands with a write key).

| Noun | Commands |
| --- | --- |
| `auth` | `login`, `logout`, `status` |
| `context` | `list`, `add`, `use`, `remove` |
| `device` | `list`, `get`, `create`, `update` L, `delete` L, `wake`, `test`, `metrics` (`--watch`), `uptime`, `watch` |
| `device credential` | `set ssh\|rdp\|vnc` L, `clear ssh\|rdp\|vnc` L |
| `device trust` | `accept-host-key` L, `accept-certificate [--protocol rdp\|vnc]` L |
| `device screen-sharing` | `set-up <device>` (`--wait`, `--timeout <seconds>`, default 120: read until the setup is no longer `PENDING`; exit 1 for `NO_SERVER` or `FAILED`, 7 when the daemon did not answer in time), `status <device>`: the daemon of a Linux device sets up its VNC server with a password that nobody types. No command prints the password ([linux-screen-sharing-plan.md](linux-screen-sharing-plan.md), LVS-010) |
| `device keep-awake` | `<device> never\|on-mains\|always\|default`: when the daemon of the device keeps its computer awake (R-939). `device get` shows the mode and what the daemon does now |
| `site` | `list`, `create`, `set-wake-relay` |
| `tag` | `list` |
| `check` | `list`, `get`, `create`, `update`, `delete`, `pause`, `resume`, `heartbeats`, `defaults get\|set`, `notifications set`, `watch` |
| `maintenance` | `list`, `create`, `update`, `delete`, `start`, `stop` |
| `event` | `list`, `watch` |
| `audit` | `list` (`--actor user\|agent\|hub`, LOG-020), `verify` (the hash chain, LOG-027, R-138) |
| `session` | `list`, `end`, `watch` |
| `session command` | `list`, `add`, `remove`, `import <file>`, `export` (RA-051, R-639; not built): the saved commands of the operator, one line each. No command types one into a session: the person does it in a terminal of the client. |
| `ssh <device>` L | A terminal on the device through the hub (K4 Section 8). The credential stays on the hub. |
| `ssh <device> -- <command>` L | One command on the device in place of a terminal (K4 Section 8.8, RA-091, R-936). As with `ssh`, the words are joined with spaces and the shell of the device reads them. Standard input, standard output and standard error are those of the command, and the exit code is its own, or 255 when the device gave none. No MCP tool: MCP-006 and MCP-060. |
| `files` L | `ls`, `get`, `put` (K4 Section 9) |
| `web` | (in `anima_device_get`), `anima_route_list`, `anima_route_get`, and `anima_route_request_status` for the exact requesting credential | `anima_web_interface_create`, `anima_web_interface_update`, `anima_web_interface_delete`, and `anima_route_add` to prepare one pending private route under the dedicated opt-in. A self-hosted operator approves the exact revision in a separate signed-in browser with a fresh code. Direct route changes retain their existing authorization (SF-232, R-384). |
| `agent` | `status`, `enrol` L, `revoke` L, `need keychain\|none` L (what the daemon waits for from a person; the desktop application sets it by itself, R-364) |
| `capability` | `list` (`--tool <name>`, `--target <build target>`): the tool inventory of each device (compute plan CAP-020 to CAP-031) |
| `agents` | `usage` (`--device <id\|name>`, `--source claude-code\|codex`, `--repository <host/owner/name>`, `--since <day>`, `--until <day>`, `--days <1-366>`, `--by device,source,model,repository,day`, repeatable; device and source by default): the sessions, prompts, tool calls and tokens of Claude Code and Codex with an estimate of the cost, which is not the bill of a subscription, and the AIS-024 sentence for a daemon that runs as a system unit (R-135; AIS-020, AIS-021, AIS-024) |
| `snapshot` | `push` (`--remote`), `list`, `delete <ref>`: a commit of the working tree on a scratch ref of the forge (JOB-017, JOB-018). It uses git on this computer and makes no hub request. |
| `notify channel` | `list`, `create`, `update`, `delete`, `test` |
| `notify` | `settings get\|set`, `deliveries` |
| `retention` | `list`, `set` L |
| `release` | `list`, `next-version`, `publishing`, `create` L, `cancel` L, `log` (`--follow`) |
| `builder` | `list`, `enrol` L, `revoke` L |
| `vpn` | `status` (`--watch`), `invite` L, `router-key` L, `register` L, `renew` L, `approve-route` L, `remove` L, `expire` L, `rename` L (VPN-018 of [vpn-plan.md](vpn-plan.md), R-603; not built) |
| `billing` | (no verb: the plan, its price, the use of the month so far, the monthly usage and extra use (HM-T69), and how and when the account is billed), `login` (`--web`), `logout`: the Anima.ing account, never the hub. The command signs in to the account with a one-time code of WorkOS, as the application does, and keeps the refresh token in its key store apart from the token of each hub (R-845; HM-T68 of [hosted-mode.md](../proposals/hosted-mode.md)). The price is the figure of the pool (R-846). |
| `timeline` | `list` (`--from`, `--to`, `--category`, `--limit`, `--after`, `--all`; the last 24 hours when no time is given) (K-E3; TML-007) |
| `route` | `list` (`--application <id>`), `show <id>`, `add` L, `check` L, `remove` L: the public names of the applications (hosted-applications plan, H21, Section 12) |
| `record-link` | `list <record>`, `add <source> <target> --kind <kind>` (`--label`), `remove <id>`; a record is `kind:id` (K-E4; RLK-001, RLK-002, RLK-004). The noun `link` is the device link of S6 |
| `file` | `list <record>`, `upload <path> --owner <record>` (`--name`, `--key`, default `engine`, `--archive <id>`, `--keep-location`, `--type <media type>`), `download <id> --output <path>` (a new file only; never to a terminal), `remove <id>` (confirms), `archive add --owner <record> --name <name>`, `archive remove <id>` (confirms: it deletes the records that came from the archive) (K-E4 Section 9; FIL-001 to FIL-005). The bytes go through `/files/v1`, not through GraphQL |
| `extraction` | `list` (`--owner`, `--state proposed\|confirmed\|rejected`), `propose --owner --form --extension --origin client\|hub --fields <JSON>` (`--attachment <id>`), `confirm <id> --fields <JSON>`, `reject <id>` (K-E4 Section 10; VIS-001 to VIS-004) |
| `extension` | `list`, `on <key>` L, `off <key>` L (`on` prints "also sets X on" and asks unless `--yes`; `off` shows the hub's CONFLICT when another extension needs it) |
| `source` | `kinds`, `list` (`--source github`), `get <id\|label>` (runs with counts), `connect github` L (`--label`, `--organisation <login>`, `--no-browser`, `--state`, `--cancel`: without `--from-file` the hub makes the App and the operator presses Create and Install on GitHub; on a terminal it asks for the one-time link, prints it and opens it, then prints one line for each phase; off a terminal it never asks for the link and prints the hub page to open in a signed-in browser. `--from-file <path\|->` selects the manual route and requires `--label`, `--app-id` and `--installation-id`: the key comes from a 0600 file or standard input, never an argument, CMD-025. `--app-id` or `--installation-id` without `--from-file`, or `--state` with `--cancel`, is `USAGE`, exit 2. All of it is login-only; exit 6 is `CONFLICT` at start, 7 is `GITHUB_UNREACHABLE`. (operator, 2026-11-14; ruling number to be assigned); PRJ-039, PRJ-040), `sync`, `pause`, `resume`, `remove` L (`--keep-records` or `--delete-records`, one is required; it confirms, CMD-024), `watch [<id\|label>]` |
| `project` | `list` (`--left-out`, `--limit`, `--after`, `--all`), `get <slug>`, `leave-out <owner/name\|id>`, `restore <owner/name\|id>`, `resource confirm <slug> <kind>` |
| `pr` | `list <repo>` (`--state open\|closed\|all`, `--checks`; `pullRequests`; table: number, title, author, branches, draft, can merge, checks), `get <repo> <n>` (`--comments`; `pullRequest`, `issueComments`), `merge <repo> <n>...` L (`--method merge\|squash\|rebase`, required; `--sha`, required with one number whenever no question is asked: with `--yes`, `--no-input` or off a terminal; `--allow-failing-checks` and `--fork <owner/name>`, one number only; `--yes`. One number: `mergePullRequest`; 2 to 20: `mergePullRequests`, never one from a fork. It reads each pull request fresh. For one number it shows title, head, fork, merge state, checks and method, and sends the head it showed or the `--sha` given, which must equal the head it read. For several it shows each number, head (seven digits) and title, asks once and sends the heads it read; with `--yes` no one is asked, so those heads were read a moment before and confirmed by no one (the hub refuses any head that moved after the read). What it shows goes to standard error before the question, with `--json` too; each field from GitHub stays on its own line. One line for each result; exit 1 when any of several is not `MERGED` or `ALREADY_MERGED`) |
| `issue` | `list <repo>` (`--state`; `issues`), `get <repo> <n>` (`--comments`; `issue`, `issueComments`), `create <repo>` (`--title`, `--body-file <path\|->`, `--label`; `createIssue`), `comment <repo> <n>` (`--body-file <path\|->`; `addIssueComment`), `close <repo> <n>` (`--reason completed\|not-planned`) and `reopen <repo> <n>` (`setIssueOpen`). No confirmation; the body is never printed back |
| `workflow` | `list <repo>` (`workflows`), `start <repo> <workflow id\|path>` L (`--branch`, `--input name=value` repeated, at most 25, `--yes`; `dispatchWorkflow`; the question names the inputs, never their values, and no output or refusal shows a value), `runs <repo>` (`--branch`, `--status`, `--jobs`; `workflowRuns`; table with the commit), `run <repo> <run>` (`workflowRun`, with its jobs), `rerun <repo> <run>` L (`--failed`, `--yes`; `rerunWorkflowRun`, or `rerunFailedWorkflowJobs` with `--failed`), `cancel <repo> <run>` L (`--yes`; `cancelWorkflowRun`) |
| `forge code` | `ls <repo> [path]` (`--ref`; `codeDirectory`; table: kind, size, name), `show <repo> <path>` L (`--ref`; `codeFile`: the text on standard output, cleaned of control characters when it is a terminal; `BINARY` or `TOO_LARGE` is `FAILED`, exit 1, with the GitHub link) |
| `repo` | `commits <repo>` (`--ref`, `--checks`; `commits`), `branches <repo>` (`branches`), `releases <repo>` (`repositoryReleases`), `status set <repo> <sha>` L (`--state pending\|success\|failure\|error`, `--context anima/...`, `--description`, `--url`; `setCommitStatus`; no confirmation: the hub fences the context to `anima/`) |
| `key` | `list` L, `create` L (`--for user\|agent`, required, LOG-015), `revoke` L |
| `api` | Send a GraphQL document from a file or standard input |
| `mcp` | Start the MCP server (Section 7) |
| `docs` | `search`, `show`: approved and not built; [user-documentation.md](../proposals/user-documentation.md) owns them (UDOC-034, UDOC-035, task UD12; R-742) |
| `completion` | Shell completion |

The `pr`, `issue`, `workflow`, `code` and `repo` commands (operator, 2026-11-14; ruling number to be
assigned; PRJ-027 to PRJ-035, OD-E14) read GitHub live through the hub (K-E1 Section 13). `<repo>` is
`owner/name` or the repository ID (`ProjectRepository.id`). Lists take `--limit`, `--after`, `--all`
(CMD-026) and `--fresh`. Exit codes are CMD-021's: 3 not found, 5 not permitted, 6 conflict,
7 unavailable, 1 for a refused merge or a file it cannot show. `anima run` is reserved for Secrets
(SCR-006) and `release` is Anima's own, so workflow runs live under `workflow` and GitHub releases
under `repo`. `rerun` and `cancel` read the run first, show its commit in the prompt and send that
commit as `expectedHeadSha`; `merge` on a terminal reads the pull request and does the same, and whenever no question is
asked (`--yes`, `--no-input`, or off a terminal) `--sha` is required for one number, so `--yes` never
stands for the head (PRJ-029, PRJ-034). A pull request from a fork merges only alone, with
`--fork` equal to its head repository or that name typed at the terminal; `--yes` never stands for
it (PRO-013).

`watch`, `--watch` and `--follow` keep a subscription open: one line for each change, or one JSON
object per line with `--json`. `release log --follow` ends when the job is published, failed or
cancelled; the others end when you stop them.

Not in the command line, with the reason:

- RDP and VNC displays, and web interface tabs: they draw pixels. `anima session list|end` and
  `anima device wake` still apply.
- Broadcast typing (RA-052, R-639): the client sends the keys that a person types in
  one terminal to other terminals of the same client; the hub has no call for it.
- The phone key row, the compose sheet and local echo (MOB-082 to MOB-084 of
  [mobile-plan.md](mobile-plan.md), R-626, R-590): keys and text that a person
  types into a terminal of the client, and a guess drawn over that terminal; the hub has no call for
  them.
- The appearance settings, the updater and the builder pipeline of the desktop application: they
  are functions of that application, not of the hub.
- `anima run` (SCR-006) and `anima secrets` (SCR-013): they need the Secrets extension ([XP-04](../work-items/extensions/XP-04.md)). The
  command names are reserved. `anima secrets read` prints a value, so it has no MCP tool; the
  Secrets tools return secret handles only (SCR-015, MCP-004).
- `anima gateway` (MGW-015, MGW-016): it needs the Model gateway extension (extensions plan,
  Section 4.15). The command name is reserved.
- `anima job` (`start`, `status`, `log`, `stop`, `list`) and `anima artifact` (`list`,
  `fetch`): proposed, not approved and not built. They need the jobs proposal (JOB-012 to
  JOB-027). The command names are reserved.
- The operator password and the authenticator setup: they stay on the hub host
  (`anima-hub operator`).
- The change of the hub key (SEC-012 of the [design specification](../spec/design-spec.md), R-581):
  `anima-hub key rekey` and `anima-hub key check` stay on the hub host. They handle key material and
  change how the hub starts, so they have no MCP tool (MCP-004).
- An export as CSV (UI-035 of the [design specification](../spec/design-spec.md),
  R-565): `--json` gives the same rows. A CSV file is for a spreadsheet, and the client
  makes it.
- The saved views and the chosen columns of the device list (DEV-035 of the [design
  specification](../spec/design-spec.md), R-650): they are a control of the client. `anima
  devices list` and `anima_devices_search` take the same `is:` words.

Managed AnimaOS Code previews use `anima code node preview list|create|close`
for human-owned grant metadata and access changes. The dedicated browser/native
handoff is app-only because it returns a one-use session credential. No MCP tool
creates, revokes or launches these sessions (MCP-004, MCP-005); private session
listing requires the owning human principal. The additive protocol and exact
commands are in [managed-code.md](../../contracts/managed-code.md).

Managed workspace lifecycle is available to the person through
`anima code node workspace list|status|prepare|start|stop|reconcile`. The lifecycle
GraphQL fields are human-only and have no MCP tools: execution allocation and
termination are trust decisions (MCP-005), and their private lifecycle records
remain scoped to the same owner. Non-authorizing Code workspace discovery keeps
its existing MCP tool. See [managed-code.md](../../contracts/managed-code.md).

Managed provider sign-in uses the human-only `managedCodeProviderLogin` subscription
and interactive `anima code node login <device> <workspace> --generation <generation>`.
It shows transient Codex device challenges; `--provider claude` opens the Claude URL and reads a returned code with echo disabled. The reply uses the human-only `replyManagedCodeProviderLogin` mutation on the live session. Closing the command ends sign-in.
There is no MCP tool: this opens an authentication session and returns a sign-in code
(MCP-004, MCP-005). The Code app uses the same live flow and one-time reply. Real provider acceptance remains open.
Pointer (2026-11-29): the managed Claude sign-in shows the caution and tooltip of THR-232 of
[agent-threads.md](../proposals/agent-threads.md) Section 4.19 (proposed, not approved). The managed
Codex device-code flow has an information tip and no symbol. The flow itself is unchanged.

## 7. MCP server

The tool set "docs" (`anima_docs_search`, `anima_docs_read`) is approved and not built; [user-documentation.md](../proposals/user-documentation.md) owns it (UDOC-036, UDOC-037, task UD13; R-742).

For TC7 W3, [the Code proposal, Section 6.0.2](../proposals/agent-threads.md#602-the-git-stage-tc7-what-is-ruled-what-is-built-and-the-steps-that-connect-it) owns the three agent Git reads and their acceptance (R-473; no record of R-473 was found on 2026-11-28: it is in no document of the repository and not in [rulings.md](../rulings.md)). Apply MCP-004, MCP-008, MCP-009 and MCP-017 to the runner's typed projections and fixed errors. Keep the existing MCP tool policy on the stdio path. The runner must prove which live thread owns the socket peer before returning its repository summary.


- **MCP-001.** `anima mcp` is an MCP server on standard input and output. It uses the same
  context and token as the command line. A remote HTTP server is not planned: it needs OAuth and
  a hub change. Exception (R-280, OD-AXT23: "Yes, reverse MCP-001 for the hosted hub only and
  extend Remote MCP over HTTP"): a hosted hub also serves MCP over HTTP behind the Anima.ing
  sign-in ([agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md) AXT-071). A
  self-hosted hub keeps standard input and output only. Not approved (task AX21); no effect before
  that approval and the review of HMD-067.
- **MCP-002.** Each tool has one state: `allow` (listed; the agent may call it), `ask` (listed;
  each call needs the person's approval, MCP-013) or `off` (not listed, and refused if called,
  without a hub request). With nothing saved, every read tool and every change tool is `allow`:
  the server is fully automatic (operator ruling R-120, 2026-11-16; MCP-024). A tool that starts
  routed work follows these states and routes with no question when it is `allow` (R-243, ROU-009). The switch "Ask
  before destructive actions" (MCP-025) puts the destructive tools in state `ask`. Before R-120, a
  change tool was `off` with nothing saved.
- **MCP-003.** The hub token is the real limit. The server shows only the tools that its token
  can use. With an API key, the limits of INT-003 apply and the hub enforces them.
- **MCP-004.** No tool takes a secret and no tool returns one. Thus these are not tools: set a
  device credential, make an API key, enrol an agent or a builder, make a VPN key, make a
  notification channel (its address can hold a secret). `anima_check_update` does not replace
  the config of any HTTP check or SNMP check: the check read does not show an HTTP request body,
  so such a check may hold a secret that a new config would drop.
- **MCP-005.** No tool makes a trust decision: accept a host key or a certificate, or confirm the vendor terms of an
  agent on a device (`anima code terms`, THR-233, R-975). A person does that, in the client or with the command line.
- **MCP-006.** No tool opens a session or runs a command on a device. This is a rule of the tools and not of the agent:
  an agent may run `anima ssh DEVICE -- COMMAND` from a shell (MCP-060). Exception
  (R-243, "Multiplexer Q2: automatic for all work."): a tool may start work of a fixed type, or an
  agent run, on the machine that routing picks (ROU-001 to ROU-014 of
  [jobs.md](../proposals/jobs.md)). R-244 (OD-ROU1) adds routed sessions and command lines
  (ROU-015, ROU-016). R-440 approves ROU-001 to ROU-016. The exception still has no
  effect before the security review RT7. The proposal
  [routed-command-lines.md](../proposals/routed-command-lines.md) is withdrawn (R-936). The texts of K1 and K10 change only with task RT2 and
  its own acceptance (CON-001).
  Exception (R-435, OD-AXT42, AXT-096 of
  [agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md) Section 6.12): a
  grant of the operator may let a named agent start a file transfer on a device the grant
  names. The transfer writes only to the inbox of AXT-092, or reads only from that inbox. The
  tool must not carry file bytes in its arguments or its result. The hub may open a
  short-lived SSH session only for the files tunnel (AXT-093). Each transfer is audited
  (path and size, no content, LOG-007). A size limit applies: 100 MiB for each file and 500 MiB for each grant in 24 hours (R-696, OD-AXT45). The grant scope is
  decided (R-695, OD-AXT44): upload into the inbox of one named device only, no
  download and no `anima cp`, one grant for one agent and one device, and `ask` by default. An API key must not call `openFiles` (INT-003 is not lifted). Against
  the recommendation. Not approved: R-708 approved AXT-090 to AXT-102
  without this exception, which waits for F1, F2, F4 and F6 of the review AX63.
  Exception (R-439, OD-THR77, THR-177 and THR-180 of
  [agent-threads.md](../proposals/agent-threads.md) Section 4.16): the holder of a device lease
  (the caller's hub token, OD-THR78; an API key only with the key permission `DEVICE_LEASE`,
  R-724, OD-THR83, and the tool is listed for such a key only) may use `anima_device_open` on the one device of that
  lease: read the screen, tap, swipe, type, press a key or a button, and install an app from the
  thread's own worktree. The tool has no device selector and no command line. It must not
  confirm the wipe of a phone (THR-187). Each start, end and install is audited (THR-174).
  No effect before the security review TH145 passes with no High finding open.
  Exception (R-766, OD-THR137, THR-281 and THR-289 of
  [agent-threads.md](../proposals/agent-threads.md)): the MCP tools may manage agent sessions.
  Change tools under MCP-002 list, start, run, pause, resume, stop and import a session of an
  agent program, and make, change, confirm and delete a bot of Code (delete with `confirm`, MCP-007;
  the confirmation of the terms of THR-273 by R-768, OD-THR141 B). A
  start goes through the hub as a start of a thread does (R-458); a tool takes no command line.
  No tool answers an approval or a question of a session (MCP-005), changes "Who may ask" of a
  bot (MCP-005), or reads, copies or returns a sign-in (MCP-004). No tool returns the content of
  a session; a tool gives a reference only (THR-018). An API key of write scope may use these
  tools, also to make, change and delete a bot (R-767); INT-003 names no mutation of a bot.
  The audit entry names the MCP client. Not built: tasks TH195 and TH201 of that document, which
  R-767 names; the security read TH198 comes before the merge of the code of bots.
  Import and start (R-770, OD-THR148 to OD-THR152 of
  [agent-threads.md](../proposals/agent-threads.md) Section 6.16.1): the tools
  `anima_code_session_import`, `anima_code_session_forget` and `anima_code_session_start` mark,
  unmark and start a new session on a node. The start tool always names a node; a start on the
  hub waits for TH210 (OD-THR151 A). A start by an agent or an API key needs "takes work" on the
  node (OD-THR150 B). Only a person continues a session (OD-THR149 A): no tool takes the
  reference of a session to continue. OD-THR152 A: `anima_code_thread_prompt` and
  `anima_code_thread_stop` may prompt and stop any thread, with a key of write scope; the stop
  tool takes the ID of the thread alone and never sees a process (R-773); an answer
  stays person only, and no tool answers. No tool reads the content of a session. Built by TH211.
- **MCP-007.** A tool that deletes takes `confirm`, which must be the name of the thing. The tool
  passes it to the argument `confirm` of the mutation, and the hub makes the check (UI-033 of the
  [design specification](../spec/design-spec.md), R-565), so that the client, `anima`,
  an API key and a tool get the same rule. For a batch of DEV-033 of the design specification,
  `confirm` is the count of the devices (R-556).
- **MCP-008.** Text that comes from a device or a check (names, log lines, messages) is data. Each
  result gives it in named fields with a length limit, and the server instructions tell the agent
  not to obey it. R-711 (operator, 2026-12-04, OD-AXT28) extends it to the content of a file and the line
  of a search hit of a shared project folder (AXT-069 of
  [agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md)): the fields `content` (at most 64,000
  characters) and `line` (at most 500). It is built only when a ruling approves AXT-069.
- **MCP-009.** Each tool has a description, an input schema, an output schema, and the hints
  `readOnlyHint`, `destructiveHint` and `idempotentHint`. Each list takes `limit` and `after`.
  The default result is short; `detail: true` gives all fields.
- **MCP-010.** A hub error is a tool result with `isError` and a sentence that says what to do.
- **MCP-011.** Tool names are `anima_<noun>_<verb>`.
- **MCP-012.** The states are saved in the configuration file, by hub origin, under `mcp`: a
  default for each kind (`read`, `change`) and the operator's explicit choices by tool name
  (`tools`). A tool with no choice takes its kind's default, so a tool added later takes the
  default of its kind. The file holds no secret. The form before MCP-012 (`toolsets`, `write`)
  is read once as explicit choices and is not written again.
- **MCP-013.** When the agent calls a tool in state `ask`, the server asks the person at the
  MCP client to approve that one call. It sends an MCP elicitation request in form mode with
  one yes-or-no field (`approve`). The message names the tool, says how many argument values
  there are and shows each of them on its own line: nested keys as dotted paths, the identifying
  arguments (`device`, `check`, `site`, `id`, `name`, `confirm`) first, each value cleaned and cut
  at 120 characters with its full length. A key that the tool does not take is shown by name
  only. More than 40 values, or a message over 4,000 characters, is refused before the person is
  asked, with a sentence to send a smaller change. The call runs only after a clear yes. If the
  client did not declare elicitation, or the person declines or cancels, or there is no answer
  in 120 seconds, or the request fails, the call is refused with `isError`. Every refusal of a
  tool that is off, unknown or not approved tells the agent to ask the operator and not to change
  Anima's settings itself; it holds no command line. The server instructions say the same. The
  hub is not asked. A delete in state `ask` still needs its `confirm` (MCP-007).
- **MCP-014.** `anima mcp permissions show` prints one row for each tool: tool set, tool, kind
  (`read` or `change`), needs sign-in (`yes` or `no`) and state. `--json` gives
  `{ hub, summary, askDestructive, tools: [{ toolset, tool, kind, needsSignIn, destructive, state, description }] }`; the
  Settings panel reads this form. `permissions set` takes `--allow`, `--ask` and `--off` with
  comma lists of tool or tool set names; the bulk forms `--allow-all`, `--ask-all`, `--off-all`,
  narrowed by `--toolset <set>` and `--kind read|change`; and `--read-only` (every change tool
  `off`). Bulk forms apply first, then the switch, `--allow`, `--ask`, `--off`. `--ask-destructive` and
  `--no-ask-destructive` turn on and off the switch of MCP-025; `show` prints its state. An unknown
  name exits 2 and lists the valid names. `--allow-all` that covers change tools needs `--yes` or a
  yes at the terminal. `permissions reset` deletes the saved states of the hub and turns the
  switch off. A `set` or `reset` that widens access from a saved choice (a saved `ask` or `off`
  of a tool or of a kind's default moves toward `allow`, or the switch moves from on to off) needs
  a terminal on standard input; without one it exits 2, whatever `--yes` says, and names the
  terminal and the desktop app's Settings. A change toward `off` or `ask`, and turning the switch
  on, works anywhere. With R-120 the default is already `allow`, so nothing widens from the
  default.
- **MCP-015.** The flags of `anima mcp` apply to one run and only narrow: `--toolsets a,b` turns
  off every tool outside those sets; `--read-only` turns off every change tool. `--allow-write
  <sets>` stays for old start lines: a change tool with no saved choice is `allow` only in the
  sets that it names, so a start line that named its sets does not get more with MCP-024. With no
  set it changes nothing. A configuration file of the form before MCP-012 keeps its limits in the
  same way. A saved `off` or `ask` is never weakened by a flag. The token comes last: an API key never gets a tool that needs a
  login token, whatever is saved (MCP-003).
- **MCP-016.** The server instructions, the line on standard error at start, and
  `permissions show` state the current picture in plain words: the tool sets that are on, the
  change tools that are allowed, the tools that ask, and the tools that are off.
- **MCP-017.** Each tool has at least one integration test that calls it over JSON-RPC against
  the scripted hub (`tests/it/mcp/`).
- **MCP-061.** The server gives its logo in `serverInfo.icons` at `initialize`: one PNG of 64 pixels, inline as a
  `data:` address, so that a client fetches nothing. It is a copy of `apps/client/static/favicon.png`. The client
  decides if it shows the logo. The tools give no icon of their own: each listing would hold one copy for each tool.

### Settings panel

The desktop application has an "MCP" section on the Settings page. It sets the same states as
`anima mcp permissions` (CMD-030: the command line comes first; this is the graphical client).

- **MCP-018.** The section reads and saves the states through two shell commands that call the
  library of `anima-cli`: the same functions and the same configuration file as
  `permissions show`, `set` and `reset` (MCP-014), with the same atomic replace of the file. The
  shell does not start the `anima` program, does not parse its output, and does not read a token.
  The hub address is checked with the command line's own origin parser. An error that the
  shell returns is a code with fixed text; it holds no path and no file content (LOG-007).
  At the top the section says in plain words what the MCP server is, that the states apply to
  coding agents on this computer for this hub, that the hub token still limits everything, and
  that `anima mcp` starts it. It also says that Allow lets an agent use a tool without asking
  and that text an agent reads can steer it, what Ask does (the agent's app shows each call; if
  it cannot ask, the call is refused), and what MCP stands for.
- **MCP-019.** The section shows one group for each tool set, in the order of Section 7, closed
  by default. The group's name carries the number of tools in each state, in words ("3 allow,
  1 ask, 2 off"). A group opens to one row for each tool: its name in plain words, the tool ID
  in a secondary style, a "Read" or "Change" mark, a "Needs sign-in" mark with a hint where
  `needsSignIn` is true (the tool works only when `anima mcp` runs with the operator's own
  sign-in, never an API key; MCP-003), its description on request, and a choice of Allow, Ask
  or Off. A group header also says how many tools differ from the default ("2 changed from
  default"), when any do. A group with a tool that needs sign-in says in view what that means.
  A change tool that is on Allow shows a mark, in words, that it can change the hub without
  asking.
- **MCP-020.** Bulk actions are "Allow all", "Ask for all", "Read-only (turn off all changes)"
  (every change tool `off`) and "Reset" (MCP-014: `permissions reset`) for all tools. Each group has
  "Allow all", "Ask for all" and "Turn off changes" for its own set. Above them is the switch "Ask before
  destructive actions" (MCP-025); it is saved at once, on or off. "Allow all" asks for a
  confirmation first, because it turns on change tools without a question for each call, as
  `--allow-all` does (MCP-014). The question names its scope in the title ("Allow every tool on
  this hub?" or "Allow every Checks tool?"), says that the read tools of that scope are turned
  on too, and lists in at most three lines what an agent steered by text it reads could then do
  without asking: with an API key that can write, and with the operator's own sign-in. Only the
  consequences of the tools in the scope are listed; they come from data keyed by tool set,
  taken from "What a compromised agent can do" below. A single tool set to Allow from its row
  needs no question. "Reset" asks too, because the default allows every tool (MCP-024). Every other
  action is saved at once. A group has no "Reset":
  it would forget the states of every set.
- **MCP-021.** The choice for one tool is a radio group named after the tool. The arrow keys only
  move the focus and do not wrap from the last option to the first; Space or Enter chooses, so a
  key press never passes through Allow. A change shows at once and is saved after the changes
  before it, one at a time. If the shell refuses it, the control goes back to its earlier state
  and the section says: "Not saved", the tool or action that failed, the reason in fixed words,
  and that the control went back. The message stays until the operator dismisses it
  or the same control is saved. From the first paint the section holds a placeholder of
  thirteen closed groups, one for each tool set, as tall as the list, so that loading, a failed read and the loaded list take the same
  height and nothing below moves (SET-004, MOT-007); there is no delay before it shows. If the file
  cannot be read, the section shows an error without a path and a "Try again" button in that
  place.
- **MCP-022.** Every control can be reached with the keyboard and shows a focus ring. The state
  of a tool is a word, never a colour alone. After a change the section shows one quiet line
  ("Saved. Devices: every tool set to ask (7 tools).") in a polite live region, also for a bulk
  action; a failure is in an alert region. There is one message for a bulk action, not one for
  each tool.
- **MCP-023.** The section is shown in the desktop application only. The states are a file on
  this computer, which a browser cannot read, and the hub does not hold them: they belong to the
  computer that runs `anima mcp`, not to the account.

### Fully automatic by default (operator ruling R-120, 2026-11-16)

Ruled by the operator on 2026-11-16. MCP-024 is built (T11, R-936), and so are MCP-025 and MCP-026 (T11 to T13). It replaces the earlier defaults of MCP-002 and
of Settings "Reset", and the line under "Tools" below. The operator's words: "have destructive be
gated by an are you sure that can be ignored in the MCP settings, off by default (essentially fully
auto by default)".

- **MCP-024.** With nothing saved, every read tool and every change tool is `allow`. The server is
  fully automatic: an agent can change and delete without a question. A new tool takes this default
  too (MCP-012).
- **MCP-060.** (R-936.) The server instructions tell the agent that it may run `anima ssh DEVICE -- COMMAND`
  from a shell with no question, that the audit log keeps each command, and that the output is data (MCP-008). They
  do not say it to an agent with an API key, which cannot open a session (INT-003), or to an agent with no change tool on
  `allow`: the operator keeps that agent read-only, and the sentence would send it around that choice.
- **MCP-025.** Settings and `anima mcp permissions set` have one switch, "Ask before destructive
  actions". It is off for a new user. When it is on, every tool with `destructiveHint` (MCP-009) is
  in state `ask` (MCP-013) unless the operator chose a state for that tool. A tool has
  `destructiveHint` when its mutation has the tier `confirm` or `name` of UI-033 of the design
  specification (R-565). The operator's choices for single tools still win, and `off`
  still hides a tool. The switch only narrows: a kind whose default is `off` stays `off`. To allow every change
  tool at once (`--allow-all`, "Allow all") turns the switch off, because the destructive tools would still ask.
- **MCP-026.** Every destructive call that runs without a question must be in the hub's audit log
  with the tool, its arguments (cleaned, as in MCP-013) and the MCP client name, so the operator
  can see what an agent deleted. The tool, the arguments and the name are in `AuditEntry.change` as `mcpCall`
  (K7, "Tool call"). A server that the provider deleted has its entry also when a later step of the removal fails.
  They come from the MCP server of the agent's computer, so they are a claim and not a proof.
- Unchanged: MCP-004 (no secrets), MCP-005 (no trust decisions), MCP-006 (no command on a
  device), MCP-007 (a delete still names the thing in `confirm`) and MCP-008 (device text is
  data). The command line keeps CMD-024: a delete asks at the terminal unless it gets `--yes`.
- **How MCP-014 applies.** The default is already wide, so the rule that widening needs a terminal
  applies only to a change away from a saved `ask` or `off`, and to turning the switch of MCP-025
  off after it was on. The main risk is an agent that obeys text from a device or a web page
  (MCP-008) and then deletes without a question. The audit log (MCP-026) and the switch (MCP-025)
  are the answer to that risk.

### Tools

Every tool is `allow` by default (MCP-002, MCP-024, R-120). The switch of MCP-025 puts the destructive tools in state `ask`. L: needs a login token.

| Set | Read | Change |
| --- | --- | --- |
| `devices` | `anima_fleet_overview`, `anima_devices_search`, `anima_device_get`, `anima_device_metrics`, `anima_problem_brief` (PRB-009, with `anima problem brief`), `anima_device_os_update_list` and `anima_device_os_update_history` (R-905, OS5-A7: the reports and the update history of the Anima OS devices; the automatic switch has no tool, because it is the choice of the owner for the restarts of a device), `anima_capability_list`, `anima_compute_policy_list`, `anima_agents_usage`, `anima_agents_sessions`, `anima_container_list`, `anima_container_inspect` (H79 ordinary inventory summary), `anima_container_storage`, `anima_container_prune_plan` (H106 cleanup preview), `anima_container_volume`, `anima_container_networks`, `anima_container_updates`, `anima_container_update_skips` (HOST-056, task H319), `anima_compose_check`, `anima_compose_from_run`, `anima_catalogue_list`, `anima_catalogue_show`, `anima_catalogue_profiles`, `anima_catalogue_plan` | `anima_catalogue_install`, `anima_container_update_skip` and `anima_container_update_unskip` (HOST-056, task H319: they change only a record of the hub, so MCP-006 does not apply and the tier is none, UI-033), `anima_device_create`, `anima_site_create`, `anima_device_wake`, `anima_device_update` L, `anima_device_delete` L, `anima_compute_policy_set` L (R-335, task L1-5b of the compute plan: an API key sees it only when the key holds the permission `DEVICE_POLICY`; it sets no switch, so MCP-005 does not stop it), `anima_daemon_set_need` L (R-364; it takes no secret and makes no trust decision: it changes only what the device page says), `anima_device_keep_awake_set` L (R-939; it takes no secret and makes no trust decision), `anima_screen_sharing_set_up` L (LVS-010; the daemon makes the VNC password and sends it to the hub, so the tool takes and returns no secret, MCP-004), and the read tool `anima_screen_sharing_get` (the setup and the VNC settings, never the password) |
| `checks` | `anima_check_get` (with heartbeats and uptime) | `anima_check_create`, `anima_check_update`, `anima_check_set_paused`, `anima_check_delete` |
| `maintenance` | `anima_maintenance_list` | `anima_maintenance_create`, `anima_maintenance_update`, `anima_maintenance_delete`, `anima_maintenance_set_active` |
| `events` | `anima_events_search`, `anima_audit_list`, `anima_audit_verify` (R-138), `anima_settings_history` (SET-007, R-647; not built) | |
| `sessions` | `anima_sessions_list` | `anima_session_end`. No command and no tool types the stored password of a device into a terminal (RA-053, R-653): the person taps it in a terminal of the client, and an API key cannot hold a session. No command and no tool sets the pointer and scroll settings of RA-071 (R-646): they are settings of the graphical view of a session, kept in each client, and the command line and MCP show no desktop session. No tool reads or types the saved commands of RA-051 (R-639): no tool types into a session (MCP-006), and a saved command is for a person to type; the command line keeps them (`anima session command`). No command and no tool does the broadcast typing of RA-052: it exists only in the client, which sends the keys of a person on the tunnels that it already holds. |
| `notifications` | `anima_notifications_overview` (channels with no addresses, settings, deliveries) | `anima_notification_send_test`, `anima_check_set_notifications` |
| `web` | (in `anima_device_get`), `anima_route_list`, `anima_route_get` (a public name with its proof and state; never its certificate or key), `anima_domain_zones` and `anima_domain_status` (H115 scoped reads), `anima_domain_inspect` (H116 scoped ingress and guidance state), `anima_domain_plan` (H117 scoped manual wildcard preview) | `anima_web_interface_create`, `anima_web_interface_update`, `anima_web_interface_delete`, `anima_domain_connect` (H115 scoped preparation) and `anima_domain_ingress` (H116 scoped manual ingress preparation). Manual ingress selection uses the signed-in Hub browser. `addApplicationRoute`, `checkApplicationRoute` and `removeApplicationRoute` have no tool: publishing a name to the internet is a trust decision (MCP-005), and the hub refuses every API key and asks for a second factor (hosted-applications plan, Section 12, SF-232) |
| `releases` | `anima_releases_list`, `anima_release_publishing` (PRO-037), `anima_build_log`, `anima_update_status` (R-900: the Updates group of the daemon updates, or the update of one device; the same facts as `anima update status`), `anima_update_plan` (R-914: the steps that `startRollout` would keep for a version and a first machine; the same facts as `anima update plan`; it starts nothing) | `anima_release_create` L, `anima_build_cancel` L. The daemon updates have no change tool: `startRollout`, `pauseRollout`, `stopRollout`, `rollBackRollout`, `holdDeviceUpdate`, `tryDeviceUpdateAgain` and `setUpdateSetting` refuse an API key (OD-ROL-9 of the daemon and hub update plan), and each changes the program of the machines of the fleet; `anima update` takes the login token |
| `vpn` | `anima_vpn_status` | `anima_vpn_approve_route` L. None for the removal, the expiry and the rename of a node (VPN-018, R-603): removing and expiring a node are trust decisions (MCP-005), as `revokeLinkDevice` is, and a rename changes DNS names. |
| `billing` | `anima_billing_plan` (the same facts as `anima billing`; it uses the sign-in of `anima billing login` and starts none; R-845, HM-T68, HM-T69) | None: the plan changes on the page of the account. |
| `retention` | `anima_retention_list` | `anima_retention_set` L (it can only make a period longer: a shorter period needs the second step of SET-007, R-647, and a tool cannot take it) |
| `link` (FRN-009) | `anima_link_devices`, `anima_link_relay` (HMD-083) | None: `createLinkInvite` and `createComputerInstall` return a secret (MCP-004) and `revokeLinkDevice` is a trust decision (MCP-005). Choosing what runs on a paired phone is an operator trust decision (M6-6, MCP-005). Use `anima link android` with a signed-in session. The command line also has the three (`anima link invite`, `anima link install`, HM-T33; `anima link revoke`) |
| `extensions` | `anima_extensions_list` | `anima_extension_set` L (it can only turn an extension off: turning one on needs the second step of SET-007, R-647, and a tool cannot take it) |
| `timeline` | `anima_timeline_list` | |
| `records` | `anima_record_links_list`, `anima_files_list`, `anima_extractions_list`, `anima_locations_list`, `anima_location_context`, `anima_reminders_list`, `anima_reminder_get`, `anima_reminder_firings` | `anima_location_import`, `anima_reminder_add`, `anima_reminder_set`, `anima_reminder_remove`, `anima_reminder_set_enabled`, `anima_reminder_test`, `anima_reminder_snooze`, `anima_reminder_ack`. The three `anima location token` commands have no tool: an ingest token is a secret (K-E4 Section 13). `anima source connect dawarich` has no tool: it takes the API key of the server (R-261). `anima_record_link_add`, `anima_record_link_remove`, `anima_file_remove`, `anima_file_archive_add`, `anima_file_archive_remove`, `anima_extraction_propose`, `anima_extraction_confirm`, `anima_extraction_reject`. `anima file upload` and `anima file download` have no tool: a tool does not carry the bytes of a file (K-E4 Section 13) |
| `bots` | `anima_bot_list`, `anima_bot_get` (the instructions come in their own field; `pauseCause` and `pauseReason` say why the hub paused the bot, THR-297, THR-338), `anima_bot_triggers` (with the times that the hub missed, THR-298), `anima_bot_runs` (THR-296, TH234: how each run ended, in fixed words, with the active run), `anima_bot_import_preview` (THR-292, TH222: a repository or a link only, never the text of a file; it makes no bot), `anima_bot_draft` (THR-295, TH233: checks a draft and names what it leaves out; it makes nothing and calls no root; the card of the chat opens the form New bot with it) | `anima_bot_make`, `anima_bot_change`, `anima_bot_confirm` (it names the `revision` that `anima_bot_get` showed), `anima_bot_pause`, `anima_bot_resume`, `anima_bot_stop` (destructive hint), `anima_bot_delete` (`confirm` must equal the name, MCP-007). Any write token, also an API key of write scope (THR-262, R-767). No tool sets "Who may ask" (`setBotAskers`), answers an approval or a question of a run, starts a run (`runBot` has the command `anima code bot run` and no tool, TH193, R-778: a run starts a program with a push token on a node or the hub), or reads, copies or names the place of a sign-in (THR-281). Built in TH195. No tool for `copyAgentSignInToHub` or `agentSignInSources` (TH207, R-770): the copy moves a secret, and the read names the place of a sign-in (MCP-004); the commands `anima code bot copy-sign-in` and `anima code bot sign-in-sources` take the command-line token (R-771). No tool for `botExport` (TH222): `anima_bot_get` returns the same definition, and the command `anima code bot export` writes the file. Workstreams (WKS-030): `anima_workstream_list` and `anima_workstream_get` read, with the summary of the lead and its proposals to drop a piece (WK4); no tool changes a workstream. No tool for `tellWorkstreamLead` (WKS-048, WK5): the lead reads the text as the word of the person, so only the person sends it, with `anima code stream tell`; and `stopWorkstream` (WKS-029, WKS-057, WK9): it ends the work of each agent of a workstream, so only the person calls it, with `anima code stream stop`. The seven tools of a lead (`anima_workstream_read`, the ones that propose, WKS-014, and the one that starts a piece, WKS-051) are not tools of `anima mcp`: only the thread of a run that leads a workstream has them, from its daemon (K10 Section 6.5 E). |
| `sources` | `anima_sources_overview` (declarations, accounts and their last runs; covers `Query.sources` and `Query.sourceAccounts`) | `anima_source_account_sync`, `anima_source_account_set_paused`, `anima_source_account_remove` L (`confirm` must equal the account label, MCP-007), `anima_github_connect_start` L, `anima_github_connect_cancel` L, and the read tool `anima_github_connect_state` (any token; phase, failure, message, `appSlug`, `ownerLogin`, `installUrl`, `appSettingsUrl`, and the account id, label and health). The start tool returns `{ attempt: { id, phase, expiresAt }, link }` where `link` is the fixed `https://<hub>/connect/github`: no state, no ticket, no attempt id. Alone it does nothing until a signed-in operator presses Continue. The start tool's description tells the agent to give the link to the operator and not to open it. `appSlug`, `ownerLogin` and the label go through `mcp/untrusted.rs` (operator, 2026-11-14; ruling number to be assigned) |
| `projects` | `anima_projects_search` (with `group` and `ungrouped`), `anima_project_get`, `anima_project_groups_list` (PRO-059), `anima_project_build_list` (R-809; its placement line and the log are untrusted text) | `anima_project_build_queue` L (R-809: a desktop build of a public repository; the hub refuses an API key), `anima_repository_set_left_out` (one tool, `leftOut: bool`), `anima_project_resource_confirm`, `anima_project_group_create`, `anima_project_group_rename`, `anima_project_group_delete`, `anima_projects_set_group` (PRO-060 to PRO-063) |
| `repositories` (operator, 2026-11-14; ruling number to be assigned; PRJ-027 to PRJ-035, OD-E14) | `anima_pull_requests_list` (`pullRequests`; `detail: true` adds mergeability and checks), `anima_pull_request_get` (`pullRequest`, `issueComments`), `anima_issues_list` (`issues`), `anima_issue_get` (`issue`, `issueComments`), `anima_workflows_list` (`workflows`), `anima_workflow_runs_list` (`workflowRuns`), `anima_workflow_run_get` (`workflowRun`, with jobs), `anima_commits_list` (`commits`), `anima_branches_list` (`branches`), `anima_repository_releases_list` (`repositoryReleases`), `anima_code_directory_list` (`codeDirectory`; names only) | `anima_issue_create` (`createIssue`), `anima_issue_comment_add` (`addIssueComment`), `anima_issue_set_open` (`setIssueOpen`). A write key may call them; they return the issue or the comment without its body. The other GitHub changes have no tool (below) |

Fields with no MCP tool, with the reason (MCP-004): `Mutation.connectGithubApp` takes a secret (`GithubAppInput.privateKey`); `Subscription.sourceAccountChanged` is a subscription, and no subscription has a tool; `Mutation.openGithubConnect` returns a ONE-TIME link that opens the connection in a browser, and a tool may not return one (the hub also refuses it, FORBIDDEN, for a request that declares an agent); `Subscription.githubConnectChanged` is a subscription (operator, 2026-11-14; ruling number to be assigned); `Query.codeFile` returns the content of a file (operator, 2026-11-14; ruling number to be assigned). `Mutation.mergePullRequest` and `Mutation.mergePullRequests`: a merge is a trust decision (MCP-005), and the hub refuses every API key for them; `Mutation.rerunWorkflowRun`, `Mutation.rerunFailedWorkflowJobs` and `Mutation.dispatchWorkflow` run code with the repository's secrets, `Mutation.cancelWorkflowRun` stops a run, and `Mutation.setCommitStatus` can satisfy a required check and open a merge; the hub refuses every API key for each (operator, 2026-11-14; ruling number to be assigned). The command line has all seven, behind a confirmation. Text from GitHub (names, descriptions, paths) goes through `mcp/untrusted.rs` as named, length-limited fields (MCP-008).

The branch of an agent thread (MOB-076 of [mobile-plan.md](mobile-plan.md), R-576; not built) has no field in the MCP tool `anima_agents_threads`: THR-018 of [agent-threads.md](../proposals/agent-threads.md) keeps the row of that tool narrow, with the name of the folder and no branch. The command line shows the branch, the question and the counts of lines that MOB-076 adds to the summary of a thread. Whether the tool gives the question and the counts is for THR-018 to decide.

`anima_code_accounts` (read, tool set `agents`, THR-349, TH255) lists the accounts of agent programs that the hub holds for its bots and sessions, with the state of each and the bots that use it; it does not name the computer of a copy. `anima code account list|rename|default` are the commands; `anima code account remove` only says where to do it (R-771). `anima_code_account_test` (change, THR-347, TH256) and `anima code account test` start one short run that shows if the vendor takes the account; the command waits for the result, the tool answers at once. A tool that makes or changes a bot, and `anima_code_session_start` with `any_device`, take the ID of an account.

`anima_agents_profiles` (read, tool set `agents`) lists the account profiles of the runner of this computer (R-784, AU-16 of [extensions-plan.md](extensions-plan.md)): the program, the handle, the description and the default of each. It never returns the folder of a profile. Adding a profile (`anima agents profiles add`) and choosing the default (`anima agents profiles default`) have no tool: each sets up where a program signs in, and the runner refuses both from a process of an agent. `anima agents start --profile` chooses the profile of a thread; the tools that start a session take no profile, and the runner uses the default profile for them.

The tree of threads of this computer (TH80 and TH82 to TH84 of [agent-threads.md](../proposals/agent-threads.md), R-873) has the commands `anima agents tree show`, `anima agents tree letters`, `anima agents tree release`, `anima agents tree raise`, `anima agents tree keep` and `anima agents tree approve`, and no tool of `anima mcp`. The runner gives the tools of a tree only to the program of one thread, bound to that thread by its credential (THR-069), so a general tool would let an agent of one tree see the others. `letters` returns the text of agents, which only the person reads (THR-110). `release` lets agents go on past the limit of their tree, a trust decision (MCP-005). `raise` and `keep` answer the question at a soft limit, which only the person answers (THR-114: no tool raises a limit). `approve` passes the check "a person approved" of a report (THR-202), so a tool of an agent must not give it. The runner refuses `letters`, `release`, `raise`, `keep` and `approve` from a process of an agent.

The changes of an agent thread (MOB-086 of [mobile-plan.md](mobile-plan.md), R-618; step two, not built) have no MCP tool, because no MCP tool returns the content of a file (above); the command line gets the read when step two is built.

The model key (L1-9, [model-request Section 3.1](../../contracts/compute/model-request.md)): `Query.modelKey`, `Mutation.revealModelKey`, `Mutation.rotateModelKey` and `Mutation.revokeModelKey` have no MCP tool, because each returns or changes a secret (MCP-004). The command line has them as `anima model key show`, `rotate` and `revoke`.

**No MCP tool returns file content** (operator, 2026-11-14; ruling number to be assigned). The content of a file in a repository may hold a secret, and the hub cannot tell (MCP-004, as for `anima_check_update`); it is also the strongest carrier of instructions to an agent in the Projects slice. MCP-002 makes every read tool `allow` by default, so the content gets no tool rather than a read tool. An agent that needs the code has the checkout. `anima_code_directory_list` returns names only. Other text from GitHub in the `repositories` results (titles, bodies, comments, logins, branch names, labels, commit messages, check and job names) is given in named fields, cleaned and cut by `mcp/untrusted.rs`, where the key `body` is cut at 4,000 characters. Each tool description says that this text is data, and the server instructions gain one line for text from GitHub. One exception is decided (R-713, operator, 2026-12-04, OD-AXT25): the files of a shared project folder (AXT-070 of [agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md)), with the read tools `allow`. It is built only when a ruling approves AXT-070; `codeFile` keeps the rule.

`anima_container_list` (read, tool set `devices`) gives the Docker containers of one device
(HOST-001, R-149). No tool returns the log of a container: a log can hold a secret (MCP-004), so
`containerLog` is closed to every API key and only `anima containers logs` reads it.
`anima containers list --usage` and `anima_container_list` with `usage: true` give the latest
CPU and memory observation and sample time for each row of the exact device inventory (HOST-018,
R-820). This view returns only container ID, name and the typed observation. A null observation
means there is no current sample for that row. A present observation can omit CPU or the memory
limit. The ordinary inventory response stays the same.

`anima containers volume <device> <volume> --json` and `anima_container_volume` (H105, read,
`devices`) agree on the exact reported volume and its consumer IDs. The nullable `volume`
contains Docker's reported fields plus `useState` and `consumerEvidence`. The count and
identified consumers are reported separately when they disagree. Full container Details
keeps its existing operator authorization for mounts.
Read a cleanup preview with `anima containers prune-plan <device> --class images --class networks --json`
or `anima_container_prune_plan` in the `devices` set. H106 uses the same K1 storage read.
Give one or more distinct classes from Containers, Networks and Images. Estimates are for
the Docker engine and report no local eligibility. R-752 governs the existing operator request.

`anima_container_storage` and `anima_container_networks` (read, tool set `devices`) give the images,
volumes, Docker disk usage and networks of one device (HOST-020, R-150). The storage tool and
`anima containers storage <device> --json` give the original `images`, `volumes` and `usage` lists plus
`usageByType` (H104). The standard categories are `images`, `containers`, `localVolumes` and
`buildCache`. A missing category is null, as is a size or reclaimable estimate that Docker did
not report. Reported amounts keep Docker's rounded units and percentages.
`anima_container_list` also gives the
one state of each Compose project (HOST-019) and where Compose found the project (R-211, task H15;
`anima containers projects` lists the projects). `anima_container_updates` (read, tool set `devices`)
says for each container whether its public registry has a newer image (HOST-021); it pulls and
updates nothing. A newer image that the operator skipped (HOST-056, task H319; `anima containers skip`,
`unskip` and `skipped`, and the tools `anima_container_update_skip`, `anima_container_update_unskip` and
`anima_container_update_skips`) has the state `SKIPPED` and is in no count of newer images, until the
registry gives a different digest. `anima_compose_check` and `anima_compose_from_run` (read, tool set `devices`; HOST-022, task
H29) give the syntax check of a Compose file and the Compose file of one `docker run` command
(`anima containers check-file` and `anima containers from-run`). The hub reads only the text that
the agent gives: it reaches no device, runs nothing and keeps nothing. A problem of the check holds
a fixed code, a position, the number of its service and the name of a key that Compose defines,
never a text that the operator wrote. The converted file holds only the values of the command that
the agent gave. Only the field `composeFile` of `anima_compose_from_run` keeps its lines in the
cleaning of results (`mcp/untrusted.rs`); the tool gives the file only when that cleaning does not
change it (at most 4,000 characters, no control or invisible character), and else gives why and the
length of the whole file. `anima_catalogue_list` and `anima_catalogue_show` (read, tool set
`devices`; task H38 of [hosted-applications-plan.md](hosted-applications-plan.md)) list the entries
of the catalogue that ships with Anima and describe one, with the names of its environment variables
(never a value) and its Compose file, whose field `composeFile` keeps its lines and is cut at 4,000
characters (`anima catalogue list` and `anima catalogue show`). `anima_catalogue_install` (change,
tool set `devices`) asks for the install of an entry on a device, which R-234 opens to an API key and
an agent (`anima catalogue install`); the hub refuses it with a fixed reason until task H6 exists,
and it reaches no machine. `anima_catalogue_profiles` (read, tool set `devices`;
R-786, AOS-051 of [spare-computer-os.md](../proposals/spare-computer-os.md)) lists the GPU
hardware profiles of Anima OS with their facts and the fixed text that each is for Anima OS only
(`anima catalogue profiles`); it takes and returns no secret, decides no trust and changes no device.
`anima_catalogue_cloud` (read, tool set `cloud`; HOST-061, task H195 of
[hosted-applications-plan.md](hosted-applications-plan.md)) gives the cloud places of one entry in the order of R-912
(`anima catalogue cloud ENTRY`). It needs the sign-in of `anima billing login` and checks it before it asks the hub;
it reads the entry from the hub and the offers of the workload `app` from the account service, takes and returns no
secret, and orders nothing. The cloud tool set is off until an agent names it.
H73 adds `anima_catalogue_plan` (read, tool set `devices`; CLI `anima catalogue plan ENTRY DEVICE`).
It reads the exact shipped recipe revision and selected machine through existing K1 queries. The
report gives image digests, named volumes, bind mount count, environment variable names, reported
published-port overlaps and the dated Compose advertisement. The default request retains its
recipe-level refusal. Machine policy, final paths and host sockets remain unknown, and an install
requires its separate authorization and request.

H134 adds `anima catalogue plan ENTRY DEVICE_ID --also OTHER_DEVICE_ID`. Repeat `--also`
to compare up to eight distinct machine UUIDs. For `anima_catalogue_plan`, give the first
UUID in `device` and the remaining UUIDs in the `also` array. Omit overrides and the revision.
The comparison reads one recipe revision and one Compose target list. The rows in `machines`
keep input order. Port fit uses R-678. Read the monitoring status, freshness, Compose
advertisement and default request refusal separately before requesting a single install.

H74 adds explicit preparation to `anima catalogue install ID --device DEVICE --request` and
`anima_catalogue_install` with `request: true`. The command accepts `--recipe-revision`; the
tool accepts `recipeRevision`. They can pin the revision from the advisory plan or read the
current revision. Only the tested default install uses this mode, with the existing
`HOSTING_REQUEST` permission and separate browser approval. Follow the returned request ID
with `anima hosting status` or `anima_hosting_status`. The direct install path keeps its
original result and authority, including the browser-only shell refusal.
No tool returns the details of a container
(`containerDetail`, HOST-017): the command, the labels and the health-check command can hold a
secret as the environment can (MCP-004), so the root is closed to every API key and only
`anima containers inspect` reads it.
`anima_application_apply_status` and `anima_application_apply_targets` (read, tool set
`devices`) give a managed Compose apply's state and devices ready to accept applies.
Use `anima containers apply-status ID --checks 10` or set `checks` to 10 on
`anima_application_apply_status` to follow an existing deployment (H160).
One read is the default. Choose 1 to 20 reads. Each follow-up waits one second.
Tracking stops when work ends or the Hub reports an unknown state. If the last state is
still pending, use the same ID again. A timeout after 25 seconds, a refusal or a changed
application or machine ends tracking with an error. Each process can track up to four
applies at a time. The result format stays the same. No check resubmits an apply.
`Mutation.queueApplicationApply` has no MCP tool (CMD-030, K10 Section 6.4.12).
It accepts operator-authored Compose and environment files, which can hold secrets.
The operator submits them through Hosting or `anima containers apply` with a login.
`anima_application_back` (change, tool set `devices`) queues the way back of a managed application to its kept images, and `anima_application_back_status` (read) gives its state, its health and `dataNotRestored` (task H19, HOST-032): K10 Section 6.4.12 lets an API key or an MCP tool ask, because it pulls nothing and deletes nothing. The command is `anima containers back` and `back-status`.
`anima_application_remove_status` (read, tool set `devices`) gives the state of a removal of a managed application and what it removed. `Mutation.queueApplicationRemove` has no MCP tool (task H6, K10 Section 6.4.8): with `volumes` it deletes the data of the application, and the hub refuses each API key. The operator removes an application with `anima containers remove` and a login.
`anima_application_config` (read, tool set `devices`, H89) and `anima application config APP --device DEVICE` read the recorded restart declaration, version and receipt time for the exact installation. The Hub allows a sign-in, a linked command-line session with a current parent, or an Agent WRITE key with an independent current configuration grant. Key creation uses `--permission application-configuration --configuration-scope APP/DEVICE/RFC3339` from a Login or Browser credential. The browser keys form offers the same exact scope.

`anima_application_source` (read, tool set `devices`) gives where the Compose file of a managed application comes from: the repository, the path, the branch, the applied commit, how it follows the branch and a commit that waits or is held. It returns no file text. `Mutation.queueApplicationApplyFromRepository`, `Mutation.setApplicationFollow` and `Mutation.applyPendingSource` have no MCP tool (task H23, R-760): they choose what a machine runs, and the hub refuses each API key. The operator uses `anima containers apply --from`, `apply-follow` and `apply-pending` with a login.

`anima cloud account list|connect|options|disconnect` and `anima cloud server list|create|delete` (R-928, CVM-030 of
[cloud-machines.md](../proposals/cloud-machines.md)) have the tools `anima_cloud_accounts`, `anima_cloud_account_options`,
`anima_cloud_servers`, `anima_cloud_server_create` and `anima_cloud_server_delete`. They are in the tool set `cloud`, which an agent
gets only by name, and an API key needs the permission `CLOUD_SERVERS`. To connect and to disconnect an account have no tool: a
credential never passes through one (MCP-004), and an API key cannot do it (D-23). `anima cloud account limit` and
`anima cloud server end` (R-929, CVM-031, CVM-032) have no tool: a higher limit or a later end lets an agent spend more, and an
API key cannot do it (D-23). `anima_cloud_server_create` takes `deleteAfterHours` and `idleMinutes`.
`anima cloud account servers` (R-930, CVM-033) has the tool `anima_cloud_found_servers`. `anima cloud server import` and
`anima cloud server forget` have none: the import gives an install code, which is a secret (MCP-004), and it gives the hub power over a server
that a person made, so an API key cannot do it (D-23). For the same reason `anima_cloud_server_delete` is refused for an imported server.
`anima cloud server create NAME --count N` and `anima cloud server retry ORDER` (CVM-034) have the tools `anima_cloud_servers_plan`,
`anima_cloud_servers_create`, `anima_cloud_servers_order` and `anima_cloud_servers_retry`. The first and the third only read. The plan
gives the names, the price of each and the total; the tool tells the agent to get a yes for that total before the order.

`anima domain list`, `anima domain records`, `anima domain account list` and `anima domain change create|replace|remove|list|show`
(HOST-076, tasks H354 and H357 of [hosted-applications-plan.md](hosted-applications-plan.md)) have the tools `anima_dns_domains`,
`anima_dns_records`, `anima_dns_accounts`, `anima_dns_change_prepare`, `anima_dns_changes` and `anima_dns_change` in the tool set `web`. An API key needs
the permission `DNS`. `anima domain account connect` and `disconnect` have no tool: a token never passes through one (MCP-004), and
an API key cannot do it (D-23). `anima domain change approve` has none: it changes live DNS, which is a decision of a person
(MCP-005). The command asks at a terminal, and `--yes` does not answer it. The hub then asks for a new code of the
second factor for each approval, because a program on the same computer can use that sign-in.

`anima gateway list` (MGW-016, task MG-T4 of [extensions-plan.md](extensions-plan.md)) has the tool `anima_gateway_list` in the tool set `models`.
`anima gateway connect`, `models`, `offer` and `disconnect` have none: a key never passes through a tool (MCP-004), and only a person decides which
provider gets prompts (MGW-022), so an API key cannot do it (D-23).

`anima_adopted_apply_status` (read, tool set `devices`) gives the state, reason and health of a start, stop, restart or update of a Compose project adopted at the machine (task H16, R-823). `Mutation.queueAdoptedApply` has no MCP tool (R-823): the hub accepts only a login, a browser token or the `anima` login token. The operator runs `anima containers adopted` and `anima containers adopted-status`.
`Query.projectBuildPlacement` and `Mutation.setProjectBuildPin` require an
operator login and have no MCP tool. A project pin authorizes the named
node to receive private repository credentials (MCP-005, K10 Section 3).
The operator uses `anima project build placement`, `pin`, or `unpin`, or
the Projects build panel.
`anima_capability_list` (read, tool set `devices`) gives the tool inventory of each device
(CAP-030, CAP-031). `anima_agents_usage` (read, tool set `devices`) gives the use of the AI agent programs on each
device with the estimate of its cost and each daemon's state (R-135; AIS-020, AIS-021, AIS-024); it takes
and returns no secret, and the model, repository and device names are named fields capped by
`mcp/untrusted.rs` (MCP-008). `anima_agents_sessions` (read, tool set `devices`) gives the single sessions
that the daemons counted, the newest use first, with the same limits (AIS-025, AIS-026). `anima snapshot` has no tool: it changes no hub state and acts on a folder of
the computer that runs `anima mcp`, and an agent with a shell can run the command. `anima-daemon doctor` (MET-023 and MET-048 of the [design specification](../spec/design-spec.md)) has no tool and no hub API: it runs only on the device and changes nothing, and the view of the agent programs of all machines is AGL-014 of [agent-layer.md](../proposals/agent-layer.md) (R-546). No tool exports CSV (UI-035, R-565): an MCP tool returns JSON. No tool restores a version of the settings (SET-007, R-647): a restore can need the second step, a code that a tool cannot take (MCP-004); `anima settings restore` reads it from standard input.

The source-build commands `anima project build download` and `anima project build inspect-image`
use the private HTTP routes of [K10](../../contracts/work-route.md#inspect-the-image-of-a-completed-source-build).
These routes require an operator login. They form the private handoff to a separately authorized
Hosting operation.

Use `anima project build retained-summary FILE [--json]` for a saved A2r request
(A2s, R-884, CMD-030). Check the private file, original Hub and signed-in
operator before sending source inputs. Recover one successful job and attempt and call the
[K10 storage read](../../contracts/work-route.md#check-the-stored-image-of-an-exact-request-a2s).
Validate all five fields and the expected target. Show the archive size and selected digest
and say that the source is unproven. On an older Hub, refusal or invalid reply return no
evidence. Never queue, download, retry a submission or fall back to another image command.
This check has no MCP tool. Only the original human operator may use it.

Reserved tools, proposed and not built (jobs proposal JOB-012 to JOB-027):
the read tools `anima_job_status`, `anima_job_log`, `anima_jobs_list`
and `anima_artifacts_list`, and the change tools `anima_job_start`, `anima_job_stop` and
`anima_artifact_fetch`. MCP-006 stays: no tool takes a command line (JOB-015). When these tools
exist, the server instructions must say when to give work to a different machine: this computer
has no free memory, or a tool or a build target is absent. They must tell the agent to read
`anima_capability_list` first.

### Monitoring reads (not approved)

These requirements come from the monitoring sweep of 2026-11-28 (vault note "Ideas from
Monitoring"). R-489 (OD-MR1) approves MCP-041 and MCP-043, and MCP-042 is not approved. OD-MR2 is decided (R-491): the tool of CHK-021 is a change tool. The hub functions that
they read are in Section 6 of the design specification (CHK-016, CHK-021, MET-040, NOT-009), also
not approved.

- **MCP-041.** A time in the past. Approved (R-489, OD-MR1). `anima_device_metrics` must take `from`
  and `to`, back as far as the longest range of MET-003 (1 year, MET-040; R-592, OD-34), in place of a
  range. Until MET-040 is built, the window reaches back at most 7 days, the longest range of today (`MetricRange`
  of K1, `contracts/schema.graphql:818-822`). The `from` and `to` of K1 that MET-041 adds serve this tool too. It is built with MCP-056, in one form of the result (R-600). For each series it gives the highest
  value with its time, and for each bucket the average and the maximum. `anima_events_search` gets
  a limit for a search of all devices, 200 entries, and gives `truncated: true` and the full count
  when it cuts. `anima device metrics` and `anima event list` take the same (CMD-030). Today the tool
  takes only `HOUR`, `DAY` or `WEEK` and gives no time of a peak
  (`crates/anima-cli/src/mcp/tools/devices/metrics.rs`); `since` and paging of events are built
  (`crates/anima-cli/src/mcp/tools/events.rs:58-59,108`). (Sweep idea 17. Source: Pulse
  `docs/WHAT_HAPPENED_OVERNIGHT.md:36-118` at `rcourtman/Pulse@e6d4b3a`, MIT; the sweep read the
  documentation, not the code.)
- **MCP-042.** Alert notices. Not approved; it waits (R-489, OD-MR1). Today the MCP server declares the
  tools capability only (`crates/anima-cli/src/mcp/server.rs:182`); the competitors read do not send such notices
  (Netdata answers `resources/subscribe` with "not implemented", `src/web/mcp/mcp-resources.c:139-143` at
  `netdata/netdata@8939dfd3`), and it is not verified that coding agents act on a notification of an MCP server. When an outage opens or closes (CHK-016), or a
  metric alert fires or clears (NOT-009), `anima mcp` sends an MCP notification that holds the
  identifiers only, no text. Each device is an MCP resource with its status. The tools stay read
  tools, so MCP-005 and MCP-006 do not change. (Sweep bets pulse-rcourtman-08 and nezha-17.)
- **MCP-043.** The values of a change. Approved (R-489, OD-MR1). When a change tool is in the state
  `ask` (MCP-013), the question to the person shows the current values, which the server reads
  from the hub, beside the new values. It does not show values that the agent gives as current.
  The person still answers in the client (MCP-005). Today the question shows each argument.
  (Sweep bet openstatus-05. Source: OpenStatus `packages/services/src/agent-tools/types.ts:74-134`
  (`loadBefore`) at `openstatusHQ/openstatus@31b8381`, AGPL-3.0, idea only.)

| Id | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-MR1 | Do you approve MCP-041 to MCP-043? | Yes. An agent then reads what happened in a past window, hears of an alert without a poll, and the person sees the real current value before a yes. | Decided (R-489, operator, 2026-11-29: "B"): MCP-041 and MCP-043 are approved; MCP-042 is not approved and waits. The window of MCP-041 reaches back 7 days until MET-040 is decided. |
| OD-MR2 | If CHK-021 (test a check once) is approved, is its tool `anima_check_test` a read tool, `allow` by default (MCP-024)? | Yes. It changes nothing and stores nothing. The hub sends the request, not a device, so MCP-006 does not apply. The address policy of the check type and the limits of INT-006 apply. | Decided (R-491, operator, 2026-11-29: "B"): a change tool, `allow` by default (MCP-024, R-120); the hub function is a mutation, so a `read` key cannot run it and `--read-only` turns it off. A read tool would let an agent with a `read` key make the hub reach each address of the private and VPN ranges (`crates/hub/src/fleet/targets.rs`). The recommendation of the row was not taken. |

## 8. The rule for new functions

- **CMD-030.** A new function is built in this order: the hub API, the command line, the MCP
  tool, then the graphical client. A function is not complete until each of the three has it or
  Section 6 or 7 gives the reason that it does not.
- **CMD-031.** A test must compare the root fields of K1 with the fields that the command line
  uses. A K1 field that no command uses, and that is not in a list of exceptions with a reason,
  must fail the gates.

## 9. Open points

1. **A session for an agent.** `anima ssh` gives the operator a terminal on any device. The same
   as an MCP tool would let a coding agent run a command on each device, with the stored
   credential. Decided (R-936): there is no tool, and an agent with a shell runs
   `anima ssh DEVICE -- COMMAND` with no question (MCP-060).
2. **Who did it.** Decided (operator, 2026-11-13) and built: each audit log entry has an actor
   kind, User, Agent or Hub (design specification Section 3.8.1, LOG-012 to LOG-020). `anima mcp`
   sends the agent declaration with each request (LOG-016). `anima key create` takes the
   "made for" attribute with `--for` (LOG-015). `anima audit list` has the Actor, Token and Key
   columns and `--actor`, and `anima_audit_list` has the fields and an `actor` filter (LOG-020).
   The contract change still needs a programme ruling number (design specification OD-15).
3. **Login token for the MCP server.** The "L" tools work only when the operator starts
   `anima mcp` with a login token. That gives the agent more than INT-003 permits an API key.
   With R-120 they are `allow` by default like every tool (MCP-002, MCP-024), and the operator
   can set them to `ask` or `off`, or decide to remove them.
4. **Distribution.** Decided (operator, 2026-11-13) and built (branch `fix/bundle-anima`):
   `anima` is inside the disk image and the AppImage of the desktop application, at the same
   version, and Settings > Updates > Command line tool puts it on the `PATH` (design
   specification Section 3.11, INS-001 to INS-009). There is no package manager channel
   for the desktop application, the daemon or the hub (INS-008). The command line alone also has a
   Homebrew formula and a crates.io crate (operator, 2026-11-18, R-151; INS-010 to INS-013; tasks R8a to R8d of
   [projects-and-builds-plan.md](projects-and-builds-plan.md); not built). The mechanisms are decided by the implementation and need a real release to
   confirm the signature, the notarization and the AppImage launcher (design specification
   OD-16, OD-17, OD-18).
5. **MCP protocol version.** The current revision is 2026-07-28. The Rust SDK (`rmcp`) can speak
   it and the earlier revisions. Which revision each coding agent uses was not verified.
6. **SNMP secrets after a host change.** Fixed (design specification SEC-010, security review
   2026-11-13). Before the fix, the hub kept a check's SNMP community and v3 passwords when the
   device's host changed, so an agent with `anima_device_update` could set the host to an
   address it chose, and the next SNMP check sent the community there. Now the hub binds the
   SNMP secrets to the device host for which they were entered, inside the encrypted value. At
   each probe it compares that host with the host it sends to. If they are different, it sends
   nothing, removes the secrets, records a failed attempt and writes a Warning event that tells
   the operator to enter the secrets again. The check is made at the point of use, so it
   protects against every way a host can change. Secrets stored before the fix are bound to the
   host that their device had when migration 0324 ran. The stored SSH, RDP and VNC credentials
   of a device are fixed the same way (design specification SEC-011): after a host change the
   hub sends none of them until the operator enters it again or changes the host back.
7. **`ask` trusts the MCP client.** The server cannot see who answers the approval request.
   Whatever answers it (the person, the client's own rule, or a client that the agent controls)
   decides.
8. **Who writes the start.** The flags of `anima mcp` (`--allow-write`, `--toolsets`) and the
   configuration location (`XDG_CONFIG_HOME`, `--context`) come from whoever writes the MCP
   client's configuration. That includes a project `.mcp.json` in a repository.
9. **The audit log cannot tell who acted.** Decided (operator, 2026-11-13) and built: the actor
   kind tells an agent from the operator (LOG-012, LOG-014), and the token kind with the key name
   tells an API key from a login token (LOG-018). See point 2. One limit stays: a program that
   holds the operator's login token and sends no declaration is recorded as User.
10. **Accepted risk: the operator's own account.** `anima mcp permissions set` and `reset` widen
    access only with a terminal on standard input (MCP-014). A program that runs commands as the
    operator can still edit the configuration file by hand, start the server with
    `--allow-write`, or run the command inside a pseudo-terminal. With R-120 the default is already wide, so the check
    protects only a saved `ask` or `off`. The check stops an agent from
    widening its access by accident or because a refusal told it how; it does not stop an agent
    that sets out to do it. The hub token stays the real limit (MCP-003).
11. **SET-004 lists the sections.** Closed (operator, 2026-11-13): `docs/spec/design-spec.md` SET-004
    now names the "MCP" section (MCP-018..023). The design specification also records that the
    section list and the jump menu of SET-004 are not built.

### What a compromised agent can do

An agent can be steered by text it reads. What it can do then depends on the token and the
tools that are on:

1. **Read API key.** Read the whole fleet, events, the audit log, sessions with client
   addresses, VPN nodes and build logs. It can also spend the GitHub budget of each connected
   account down to the reserve: every `repositories` read tool asks GitHub live, and once 500
   or fewer requests are left, every live read stops, the operator's too, until GitHub's reset
   (`UNAVAILABLE`; contracts/extensions/sources.md, Budget). The sync keeps its share. The
   limit is the hour GitHub allows; nothing in Anima limits one key's share.
2. **Write API key, every change tool allowed.** Pause every check and empty its notification
   channels, start maintenance windows, delete checks, maintenance windows and web interfaces,
   end every live session, point web interfaces at other addresses, point HTTP checks at
   internal URLs, send wake packets and test notifications.
3. **Login token, everything allowed.** All of the above, and also delete every device with its
   stored credentials, approve a VPN route, cancel builds, set every retention period to the
   minimum and start a release.
   With a write key or a login token it can also start a GitHub connection (`anima_github_connect_start`), which does nothing until the operator presses Continue on the hub page and then Create and Install on GitHub, behind GitHub's own confirmation. It cannot finish the flow, and it is given no one-time link (operator, 2026-11-14; ruling number to be assigned).
4. **Projects, the first GitHub changes** (operator, 2026-11-14; ruling number to be assigned). With a
   write key and the issue tools on, it can make issues and comments and close or open issues on
   every repository the GitHub App can reach. It cannot merge a pull request, run a workflow again,
   cancel a run, start a workflow, write a commit status or read the content of a file, with any
   token: those have no tool.
   - **It can carry text out.** It can copy text it read from a private repository (an issue, a
     comment, a pull request, a commit message, a file in its own checkout) into an issue or a
     comment in any repository the GitHub App can reach, a public one included. What limits it:
     the issue tools are `allow` by default (MCP-024, R-120) and the operator can set them to `ask`
     or `off`; `ask` shows each call's values before it runs (MCP-013), the App reaches only the repositories it was installed on,
     and the audit log records each change with the key that made it (PRJ-028, LOG-018). Nothing
     checks where the text came from.
   - **A comment can start a workflow.** An issue or a comment made through the GitHub App is an
     event like any other: a workflow of that repository that listens for `issue_comment`,
     `issues` or a label event runs, with the repository's secrets, and its steps may read the
     text the agent wrote. So the issue tools can start code that `workflow start` would need a
     login token and a confirmation for. This was not tested against GitHub.
   - **The issue tools are on without being named.** A tool with no choice of its own takes its
     kind's default (MCP-012), which is `allow` (MCP-024, R-120). An operator who did not name
     them has them on. This is the model as decided; the risk is accepted here, not changed. `anima mcp
     permissions show` and the line at start (MCP-016) list them.
5. **The operator's login token, no declaration.** A program that obtains the operator's stored
   login token (from the key store or the token file, or from `ANIMA_TOKEN`) and sends no agent
   declaration is recorded as User (LOG-016; open point 9). It can do everything the operator
   can through the hub, with no MCP state in the way: merge a pull request, a fork's included
   (the fork's name is typed into a request like any other value; PRO-013 binds the command
   line, not the hub), run and start workflows, write commit statuses and delete devices.
   Nothing in Anima tells it from the operator.

4. **`anima_job_start` allowed (proposed, not built).** Run the build steps and the test steps
   of a project on each machine that takes work, with the content of a scratch ref that the
   agent wrote. Build scripts are code. Thus this is code execution inside the limits of a job: a
   container, or the build user on a Mac, with no daemon token, no home folder and no project
   secret (JOB-020). It can also fill the disk of a machine with artifacts up to the limit of
   the device policy. `anima_capability_list` shows the tools and versions of each machine.

## 10. Work

The tasks of the terminal screen (TU1 to TU10) are in Section 11.8, not in this table.

The state of each task is in the table (PLN-006). T1 to T10 are Done: each commit is the first commit that adds the code of the task to `main`, found on 2026-11-18 (`git log --diff-filter=A`). Their behaviour was not tested again. T11 to T13 are the R-120 work (R-156); they are Not started.

| Task | Content | Builder | Tag | State | Commits |
| --- | --- | --- | --- | --- | --- |
| T1 | Crate, `hub/`, contexts, sign-in, token store, output, exit codes, `api`, `device list\|get`, the K1 coverage test | Opus | security | Done | `6cc9d6ad` |
| T2 | `device` (the rest), `site`, `tag`, `web`, `agent` | Sonnet | security (credentials) | Done | `9c6833aa` |
| T3 | `check`, `maintenance` | Sonnet |  | Done | `6615375e` |
| T4 | `event`, `audit`, `notify`, `retention`, `key`, and the `watch` commands (subscriptions) | Sonnet |  | Done | `b42f2de7` |
| T5 | `release`, `builder`, `vpn` | Sonnet | security (keys shown once) | Done | `04f64e10` |
| T6 | `session`, `ssh`, `files` | Opus | security | Done | `f3303c43` |
| T7 | `anima mcp`: server, tool sets, read tools, change tools | Opus | security | Done | `f5819b94` |
| T8 | Review (CUPID, tests), security review, gates | Sonnet, Opus |  | Done, unverified (no commit found) | — |
| T9 | Per-tool states `allow`, `ask`, `off`; `permissions show\|set\|reset`; `ask` by elicitation; the `sessions` tool set (MCP-012..017) | Opus | security | Done | `f5819b94` |
| T10 | The MCP permissions panel in the desktop Settings page, on the library behind `permissions show\|set\|reset` (MCP-018..023) | Sonnet | security (file write) | Done | `f27a56a1` |
| T11 | R-120, the library and the command: the built-in state of the change tools is `allow`, and the switch "Ask before destructive actions" (MCP-024, MCP-025) in `permissions show\|set\|reset` | Opus | security | In progress: MCP-024 is built on `agents/looser-access` with MCP-060 and `anima ssh DEVICE -- COMMAND` (R-936); the switch of MCP-025 is built on `cli/mcp-auto-default` | — |
| T12 | R-120, the audit: each destructive call that runs without a question is in the hub's audit log with the tool, the cleaned arguments and the MCP client name (MCP-026) | Opus | security | In progress: built on `cli/mcp-auto-default` | — |
| T13 | R-120, the desktop Settings panel: the switch "Ask before destructive actions", off for a new user (MCP-025), on the library of T11 | Sonnet |  | In progress: built on `cli/mcp-auto-default`; waits for HT-526 | — |
| T14 | R-383, the command: `anima auth adopt --hub <origin> -` (the token on standard input, checked with `me`, stored as CMD-012 says), `anima auth logout --hub <origin>` called by the app, and the agent declaration with each request that uses a thread token from `ANIMA_TOKEN` (K-E5 Section 3b) | Opus | security (E0-6 T9) | In progress (2026-11-23) on `engine/e0-6-t8-hub-tokens` with E0-6 T8: `anima auth adopt --hub <origin> -` is built (the token on standard input only, refused from a terminal and for an API key, checked with `me`, stored as CMD-012 says; the hub becomes the context `app` and the current context, so that the link address of a hosted hub, `http://127.0.0.1:<port>`, is the hub of the command line), and the error of the hosted gateway (HOSTED_ADDRESS) sends the person to the app. No MCP tool: it takes a token (Section 7). `anima auth logout` of an adopted token revokes only that token. Not built: the agent declaration of a thread token (with TH114). Waits: the command line alone on a hosted hub (HM-T40, the hosted part of T16, the command line that runs `anima-link` itself). | — |
| T15 | R-382, the desktop app: on each hub, at the sign-in, put `anima` on `PATH` with no click (the checks of INS-002 to INS-009 stay), write the line of `PATH` into the profile of the login shell (zsh, bash or fish) one time, marked as Anima's, never when it is there and never into a link to a place outside the home folder, and name the file; then get the command-line token and run `anima auth adopt`; at the sign-out run `anima auth logout`. After U14 of [daemon-and-hub-update-plan.md](daemon-and-hub-update-plan.md), which changes the same start of the app (`+layout.svelte`) | Opus | security (E0-6 T9) | Not started. Needs T14 and E0-6 T8 | — |
| T16 | R-381, the command: `anima auth login` by a one-time code (`--hosted`, `--hub`, `--web`, `--clipboard`, `--with-token` for an API key; `--no-input` and `--json` as CMD-020 and CMD-023 say), `anima auth status` and `anima auth logout` in the shape of `gh` (SGN-NEW-ask to SGN-NEW-status); the prompt for a password and a code goes | Opus | security (E0-6 T9) | In progress: browser login, hosted login, API-key input, session listing and revoke implemented; validation and separate security review running. Clipboard and richer status metadata remain outside this initial repair. | — |
| T17 | R-381, the client: the page `/device` of the hub and the same screen in the app: the code, the computer, the address, the time and the plain words of SGN-NEW-approve, then Approve or Deny; the list of sign-ins with revoke | Sonnet | security (E0-6 T9) | In progress: approval page and session revocation implemented; validation and separate security review running. | — |
| T18 | The style of the command line at a terminal (CMD-020, CMD-023, CMD-027; operator, 2026-12-27): the sign-in list, `error:` and `hint:`, confirmations, tables and the grouped help | Opus | — | Testing (2026-12-27): built on the branch `cli/terminal-style`. The check of the operator on Nightly is next | — |

### Tasks of R-120 (T11 to T13)

R-120 (operator, 2026-11-16) is built on the branches `agents/looser-access` and `cli/mcp-auto-default`; the text of each task below is from before that. Build in the order T11, T12, T13. One pull request for each task.

**T11. The default and the switch.**
- Why: MCP-024 and MCP-025 are ruled and the code does the opposite.
- Current state: `built_in(Kind::Change)` is `Off`. No switch "Ask before destructive actions" exists in the library or in `permissions set`.
- Change: make the built-in state of a change tool `allow`. Add the switch of MCP-025 to the saved permissions, `permissions show`, `set` and `reset`. When it is on, each tool with `destructiveHint` is `ask` unless the operator chose a state for that tool. Keep `off` hidden and the choices for single tools first (MCP-025). Keep MCP-014 as MCP-014 says for a change away from a saved `ask` or `off`.
- Acceptance: pass when a new user has `allow` for every read and change tool, the switch is off, turning it on makes each destructive tool `ask`, a saved tool state still wins, and `off` still hides a tool; fail otherwise.
- Check: `cargo nextest run -p anima-cli mcp`, `cargo clippy -p anima-cli --all-targets -- -D warnings`, `bun run gates`.
- Out of scope: the audit (T12), the Settings panel (T13), CMD-024 (the command line keeps its question).
- Always: write the test of each state first. Ask: before a change to MCP-004 to MCP-008, which do not change. Never: let a tool take or return a secret.
- Done: the commit that merges the change and sets T11 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task T11 of docs/plans/cli-mcp-plan.md (R-120, MCP-024, MCP-025). Change the built-in state of the change tools to allow and add the switch 'Ask before destructive actions' to the permissions library and to the permissions show, set and reset commands. Run bun run gates."

**T12. The audit of an unasked destructive call.**
- Why: MCP-026 says that the operator must see what an agent deleted.
- Current state: not verified. The audit log has the actor `agent` (LOG-020). Whether an entry holds the tool, the cleaned arguments and the MCP client name is not checked.
- Change: check the entry that a destructive MCP call writes. Add what MCP-026 names and the hub does not yet hold. Use the clean-up of MCP-013 for the arguments. Write no secret (MCP-004, LOG-007).
- Acceptance: pass when a test calls a destructive tool in state `allow` and finds one entry with the tool, the cleaned arguments and the MCP client name, and finds none when the call was refused; fail otherwise.
- Check: `cargo nextest run -p anima-cli -p anima-hub audit`, `bun run gates`.
- Out of scope: the hash chain (R-138); the Settings panel.
- Always: one entry for each call. Ask: before a new field in K1 (CON-001). Never: log a token or a secret argument.
- Done: the commit that merges the audit change and sets T12 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task T12 of docs/plans/cli-mcp-plan.md (R-120, MCP-026). First check what the audit entry of a destructive MCP call holds. Add the tool, the cleaned arguments and the MCP client name. Write no secret. Run bun run gates."

**T13. The Settings switch.**
- Why: the operator sets the switch of MCP-025 in the desktop Settings page as well as in the command line.
- Current state: `apps/client/src/lib/mcp/` has the panel of T10 with per-tool states and no switch.
- Change: add the switch "Ask before destructive actions", off for a new user, on the library of T11 (MCP-018 to MCP-023 keep their rules). Update the Settings mockup in the same commit when it changes (PLN-019).
- Acceptance: pass when the switch shows off for a new user, turning it on writes the saved state, and the panel shows each destructive tool as `ask`; fail otherwise.
- Check: `bun run --filter '*' test`, `bun run gates`.
- Out of scope: the audit; per-tool changes.
- Always: use the tokens. Ask: before a new route. Never: write the file from the page without the library of T10.
- Done: the commit that merges the switch and sets T13 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task T13 of docs/plans/cli-mcp-plan.md (R-120, MCP-025). Add the switch 'Ask before destructive actions' to the MCP section of the Settings page, on the library of T11. Run bun run gates."

Done when: `bun run gates` passes; each row of Section 6 works against a test hub; the coverage
test of CMD-031 passes; an MCP client lists the tools and reads the device list.

## 11. The terminal screen: `anima tui`

Status: Approved (R-739, operator, 2026-12-04: "A for the approval"; PLN-007). Before that: Direction decided. Version 0.3 (2026-11-18). R-168 (operator, 2026-11-18, first-hand, Grok Bot chat) decided OD-TUI1 to OD-TUI5 and OD-TUI8: `anima tui` is a subcommand; version 1 is a read-only dashboard that hands off to `anima ssh`; the work starts after R8a to R8d; the screen has row 4.20; the design specification wording is changed; a bare `anima` stays exit 2; the screen does not wait for OD-25; Windows is out of scope; and TU1 may run before R8d. Before R-168, Anima Product Ideas had relayed the first answers from its own chat; the operator confirmed them first-hand. R-168 decided the open decisions only and named TU1 (a measurement, a record only). Version 0.9 of the plan (2026-12-04): TU1 is done, and R-740 (operator, 2026-12-04, "A for OD-TUI6") decided OD-TUI6: three subscriptions, with a re-read every 60 seconds and every 15 seconds (TUI-021). R-741 (operator, 2026-12-04, "A for OD-TUI7") decided OD-TUI7: the screen may add at most 2,000,000 bytes to the stripped file (TUI-070). **R-739 (operator, 2026-12-04) approved TUI-001 to TUI-083** and named TU2 to TU10. They start when R8d is Done (R-168, OD-TUI1). The idea folder `docs/ideas/terminal-ui/` is deleted in the commit that adds this section (PLN-018).

This section is part of this plan and not a new document. The plan already owns the command line (CMD), and a terminal screen shows functions that the command line already has (PLN-004). It uses a new identifier prefix, `TUI-nnn`, so that the numbers of the other proposals of the command line are not used (CMD-032 to CMD-038 belong to [shell-prompt.md](../proposals/shell-prompt.md)). A search of every branch on 2026-11-18 found no `TUI-` identifier, no `TU` task and no row 4.20.

### 11.1 Purpose and scope

A person who works only in a terminal cannot use the desktop application: for example over SSH, on a server with no desktop, or on a small machine. Today that person gets one-shot commands and `--watch` lines, not one live screen. `anima tui` is a full-screen, read-only view of the hub in the terminal. It shows what is wrong, and it hands the terminal to `anima ssh` when the person wants to enter a device.

| In version 1 | Later, with its own approval | Never in this section |
| --- | --- | --- |
| Devices with live status. The checks and the last events of the selected device. All events. Open sessions. Filter, sort, help. A key that hands the terminal to `anima ssh`. | A terminal pane inside the screen (TUI-042). Views of the Needs You inbox or the agent usage counts. A command that changes a device. A mouse. | A second program. A new hub function. Any change to K1 to K7. A change tool of any kind. A login form inside the screen. Windows. |

Why Ratatui. It is the common Rust library for full-screen terminal programs: version 0.30.2, published 2026-06-19, MIT licence, minimum Rust 1.88, 72.8 million downloads (crates.io, read on 2026-11-18). The repository pins Rust 1.100.0 (`rust-toolchain.toml`), so the minimum is met. `anima-cli` already has `crossterm`, a raw-mode guard, a live subscription client and `anima ssh`. The competitor tools that the idea named (Herdr, Agent Manager, Homebutler) are in the history of the deleted idea folder.

### 11.2 Rules

"The screen" means `anima tui`.

**The command and its limits**

- **TUI-001.** The screen must be the subcommand `anima tui` of the program `anima`. It must not be a second program or a second binary (CMD-001). The code must be one folder, `crates/anima-cli/src/tui/`. A screen is not a hub noun, so this folder is the one exception to the naming of CMD-002. A GraphQL document that the screen needs and that no command has goes in the folder of its noun (for example `checks/`), as CMD-002 says.
- **TUI-002.** The screen must start only when standard input and standard output are both terminals (CMD-023, CMD-027). If one is not, `anima tui` must fail with a usage failure, exit code 2 (CMD-021), and the hint must name a command that works in a pipe, for example `anima device list --json`. The flag `--json` is a usage failure for this command.
- **TUI-003.** The screen is part of the command line. It is not the client, and it adds no function that the hub, the command line and the MCP server do not already have. It must call only the operations of K1. It must not change the hub, K1 or any other contract (CMD-005).
- **TUI-004.** The screen must be read-only. Its code must send no mutation of K1. A test must read each GraphQL document of the folder and fail when one is a mutation. The one action that is not a view is the hand-off of TUI-040, and that code is the code of `anima ssh`.
- **TUI-005.** A bare `anima` with no subcommand must stay a usage failure, exit code 2. It must not open the screen. A test must pin this: no test pins it today. (Why: the screen must be a choice, and a script that runs `anima` by mistake must not hang on a terminal.)

**What the screen shows**

- **TUI-010.** The devices view must list each device: a status (symbol and word, TUI-032), the name, the kind, the site and the tags. It must show a device in maintenance as maintenance. The default order must be the worst status first, then the name, so that a problem is at the top. The person can change the order to the name.
- **TUI-011.** The detail of the selected device must show its host, address, operating system, kind, site and tags, its checks (name, type, status, paused) and its last ten events. The checks must come from a document that does not select the `config` of a check, because the path of a push check holds its token (the document of `check list` has the same limit).
- **TUI-012.** The events view must show new events at the top, as they arrive. It must keep at most 500. The person can set the lowest severity and can limit the view to the selected device.
- **TUI-013.** The sessions view must list the open sessions: the device, the protocol, the operator name and the time since the start. It must update when a session starts or ends.
- **TUI-014.** A header must show the hub origin and the context name, the state of the live connection (live, reconnecting, or stale with its age), and the count of devices that are up, degraded, down and in maintenance. It must never show a token. A footer must show the keys that work now.
- **TUI-015.** The person can filter the devices by a part of the name with `/`. The filter works on the list that the screen holds. It sends no request.

**Live data**

- **TUI-020.** The screen must read the hub only through `hub/` (CMD-003): the same typed operations and the same subscription client as the `watch` commands. It must add no network code. Each GraphQL document must be a `.graphql` file that the gates check against K1 (CMD-004).
- **TUI-021.** The screen must load each list once at the start. Then it must keep the lists live with three subscriptions: `deviceStatusChanged`, `eventAdded` and `sessionChanged`. It must read the list of devices and the list of sessions again every 60 seconds, because a new or deleted device has no subscription. It must read the checks and the last events of the selected device again every 15 seconds, and when the selection changes. The two intervals are decided (R-740, OD-TUI6): TU1 measured 10 requests and about 17 KB each minute with 50 devices.
- **TUI-022.** The client of one subscription opens one socket (`hub/subscription.rs` runs one operation for each socket). The screen therefore opens three sockets and must close all three when it ends. The hub limits the open connections of each client address to 64, not the sockets of one token; the three sockets share these 64 with each other client on that address (TU1, R-739).
- **TUI-023.** When a socket closes, the screen must open it again after 1 second, then 2, 4, 8, 16 and 30 seconds, and keep 30 seconds. After each new connection the screen must read every list again. It must not assume that it saw each event. During the wait the header says "reconnecting". The data on the screen stays, and its age is shown.
- **TUI-024.** The screen must keep a bounded amount of data: at most 1,000 devices, 500 events and 200 sessions. If the hub has more devices, the screen must say "Showing the first 1,000 of N" and must not fail. These limits are the rule (R-739). A task that finds one of them wrong asks the operator.

**The terminal**

- **TUI-030.** The screen must use the alternate screen and raw mode. It must restore the terminal on every exit: a normal exit, an error, a panic, `SIGINT`, `SIGTERM` and `SIGHUP`. It must use the guard `raw_mode.rs` and the signal code of `anima ssh`, and not copy them. It must not turn on the mouse, bracketed paste or the focus events. It must not write to the clipboard (OSC 52) and must not write a link (OSC 8).
- **TUI-031.** The screen must redraw when the window changes size. If the window is smaller than 80 columns by 24 lines, it must show one line, "Make the window at least 80 by 24", and nothing else, and it must not fail. This minimum is the rule (R-739); the layout of 11.4 was drawn at this size.
- **TUI-032.** The screen must use only the 16 ANSI colours of the terminal, so that the colour scheme of the terminal applies (RA-010 gives the Nord scheme of the application terminal). It must never carry a meaning by colour alone: a status is a symbol and a word (`▲ up`, `▼ down`, `◆ degraded`, `■ maintenance`, `? unknown`; for a terminal that cannot draw them, `+`, `!`, `~`, `m`, `?`). When `NO_COLOR` is set, it must use no colour (CMD-027).
- **TUI-033.** The keys must be: up and down or `k` and `j` to select; `Tab` or `1`, `2`, `3` to change the view; `/` to filter; `s` to change the order; `e` to limit the events to the selected device; `t` to hand off (TUI-040); `r` to read the lists again now; `?` for help; `Esc` to close a filter or the help; `q` or `Ctrl-C` to quit. No key sends a change to the hub.
- **TUI-034.** Each string that comes from the hub (a name, a tag, an event message, a check message) must be cleaned of control characters with `output::text::clean` before it is drawn (CMD-022), and must be cut to the width of its column with an ellipsis, by the display width of the characters. The screen must never write a string from the hub to the terminal as it is.

**The hand-off to `anima ssh`**

- **TUI-040.** The key `t` on a device must hand the terminal to `anima ssh` for that device. The screen must leave the alternate screen and restore the terminal, run the code of `anima ssh` in the same process (not a child process), and, when the session ends, enter the alternate screen again and read every list again. The hand-off needs the login token (INT-003: an API key must not call `startSession`). With an API key or no login token, the screen must stay open and show the footer line "Opening a terminal needs a login token: run `anima auth login`".
- **TUI-041.** If `anima ssh` fails, the screen must come back and show the failure as a line in the footer, with the hint of the failure. It must not show a stack or leave the terminal in raw mode.
- **TUI-042.** A terminal pane inside the screen is not in version 1. It needs a terminal emulator in the program, and it needs the rules of [ssh-terminal.md](../proposals/ssh-terminal.md) (OSC 52 off, links only after a confirmation). It needs its own proposal and approval (R-739).

**Sign-in and the hub**

- **TUI-050.** The screen must find its hub and its token as CMD-010 to CMD-015 say (`--hub`, `ANIMA_HUB`, a context, `ANIMA_TOKEN`, the key store). If there is no token, or the hub is not reachable, the command must fail before it enters the alternate screen, with exit code 4 or 7 (CMD-021) and a message on standard error. The screen has no password form.
- **TUI-051.** If the hub refuses the token while the screen runs (close code 4403), the screen must show "Signed out. Run `anima auth login`", stop all reconnects, keep the last data with its age, and accept only `q`. After `q` the exit code must be 4.
- **TUI-052.** The screen must work with a read API key (`anima auth login --with-token`). This is the only way for a hosted hub until OD-25 is decided: the standalone command line has no other way to sign in to a hosted hub (HMD-032, HMD-038, R-129; OD-25 is not ruled). The screen must not wait for OD-25. Only the hand-off (TUI-040) needs the login token.

**Platforms**

- **TUI-060.** The screen is for macOS and Linux. The crate uses Unix signals (`tokio::signal::unix`) and Unix file modes (`private_file.rs`), so the whole of `anima-cli` does not build on Windows today. The standalone files of R8b are a macOS universal file and a Linux x86_64 file only. Windows is out of scope. A Linux aarch64 file is also out of scope in R8b: a small machine of that kind uses `cargo install anima-cli` (INS-011).

**Build and code**

- **TUI-070.** The screen must add the crate `ratatui` 0.30 (MIT, compatible with the licence of this repository) to the workspace and to `anima-cli`, and no other direct dependency, unless TU1 shows that one is needed. The version is the line `0.30` in `Cargo.toml`, and `Cargo.lock` pins it. INS-011 holds: every dependency of `anima-cli` must be on crates.io. TU1 measures the growth of the standalone `anima` file and the build time. The growth that the screen adds to the stripped standalone `anima` file must be at most 2,000,000 bytes (R-741, OD-TUI7). TU10 measures it again. If it is more, the builder must stop and ask the operator.
- **TUI-071.** The code must follow the repository rules: at most 300 code lines in a file, at most 12 files in a folder (REPO-005), no weak names (CQ-030, so no `utils`, `helpers`, `handler`, `info`, `item`), no `unsafe` code, and Clippy `pedantic` as an error.

**Tests**

- **TUI-080.** The change of state must be a pure function: `update(state, action)` gives a new state and a list of effects, and does no input or output. The drawing of each view must be a pure function of the state: `draw(&state, &mut Frame)`. Tests must call both with no terminal and no network.
- **TUI-081.** Each view must have a test with the Ratatui `TestBackend` that compares the drawn buffer with the expected lines. The states are: empty, loaded, selected, filtered, stale, reconnecting, signed out, too small, a long name and a hostile name (a string with an escape sequence must not reach the buffer). The tests need no new dev dependency: `Buffer::with_lines` is enough.
- **TUI-082.** A test of the end-to-end suite (`crates/anima-cli/tests/it/end_to_end/`, which runs against the real hub with `RealHub`) must start `anima tui` on the pseudo-terminal of `tests/it/kit/terminal.rs`, find a device name from the real hub on the drawn screen, press `q`, and prove that the terminal mode is restored (`assert_modes_restored`, as the sign-in tests do). A second test must press `t` against the test SSH server of `tests/it/kit/tunnel_hub.rs` and prove that the hand-off runs and returns.
- **TUI-083.** Each failure of 11.5 must have a test. A human check must exist for a real terminal (macOS Terminal, a Linux console over SSH, `tmux`, a resize, a window below 80 by 24). The entry in [need-human-testing.md](../need-human-testing.md) is added in the commit of task TU10 (PLN-014). A task is Done only after the operator sets it to Passed.

### 11.3 The change to the design specification (made, R-168)

The design specification Section 2 says that the command line "is not the client". A terminal screen does not conflict with this, because of TUI-003: it adds no function, it uses K1 like the command line, and the `CLI-nnn` rules of the graphical client (the client uses the same user interface code on all platforms) do not apply to it. The words must still say it, or a reader can think that the command line became a client. The operator approved the change (OD-TUI2, R-168), and the commit that records R-168 made it. The table gives the old and the new text.

| Place | Before | Now |
| --- | --- | --- |
| Section 2, term "Command line" | "The `anima` program. The operator and scripts use it in a terminal (Section 6.10). It is not the client." | "The `anima` program. The operator and scripts use it in a terminal (Section 6.10). Its full-screen view, `anima tui`, is part of it. Neither is the client." |
| Section 6.10 | No text about a full-screen view. | One sentence: "`anima tui` is a read-only full-screen view of the hub in a terminal. It shows functions that the command line already has (TUI-003)." |
| [ownership.md](../plan/ownership.md) of the plans, row of the command line | Concerns CMD and MCP. | Concerns CMD, MCP and TUI. |

### 11.4 The screen

The wireframe is 80 columns wide. The mockup [docs/mockup/terminal-ui/index.html](../mockup/terminal-ui/index.html) shows the same screens with the terminal tokens (`design/tokens/terminal.tokens.json`, the Nord scheme). Ratatui draws the box lines. The signs are examples.

```text
 anima  hub.anima.ing (home)                      ● live    ▲ 14  ◆ 1  ▼ 2  ■ 1
  1 Devices  2 Events  3 Sessions                           sorted: worst first 
┌ Devices (18) ─────────────────────────┐┌ web-02 ─────────────────────────────┐
│ ▼ down   web-02     server  home      ││ host   web-02.lan   10.0.0.12       │
│ ▼ down   nas-01     server  home      ││ os     Linux        kind server     │
│ ◆ deg.   build-mac  mac     office    ││ site   home    tags  prod, web      │
│ ■ maint. backup-01  server  home      ││                                     │
│ ▲ up     ollama     server  home      ││ Checks                              │
│ ▲ up     pve-01     server  home      ││ ▼ ping      down     60 s           │
│ ▲ up     router     network home      ││ ▲ https     up       60 s           │
│ ▲ up     studio     mac     office    ││                                     │
│ ...                                   ││ Events                              │
│                                       ││ 14:02 ERR  ping failed 3 times      │
│                                       ││ 13:58 WARN https slow (2.4 s)       │
│                                       ││ 13:41 INFO came back up             │
└───────────────────────────────────────┘└─────────────────────────────────────┘
 ↑↓ select  / filter  s order  t terminal  r refresh  Tab view  ? help  q quit
```

The other states, in words:

- **Stale.** The header shows `◌ reconnecting (retry in 8 s)` and the age of the data, for example `data 41 s old`. The lists stay.
- **Signed out.** The header shows `✖ signed out`. One line of the footer says "Signed out. Run `anima auth login`." Only `q` works.
- **Empty hub.** The list says "No devices yet. Add one in the application or with `anima device create`."
- **Too small.** One line: "Make the window at least 80 by 24".
- **No colour.** The same text, with no colour. The symbols and the words carry the meaning (TUI-032).

### 11.5 Review of the scope and the design

**Scope.** The narrowest version of the idea is kept: read-only, three views, one hand-off. These parts were considered and left out, each with its reason.

| Part | Decision | Reason |
| --- | --- | --- |
| A terminal pane inside the screen | Later (TUI-042) | It needs a terminal emulator in the program and the rules of the SSH proposal. It doubles the size of the work. The hand-off gives the same use at a fraction of it. |
| A command that changes a device (wake, pause a check) | Never in this section | The operator answered "read-only" (OD-TUI1). A change tool also needs the confirmation rules of CMD-024 inside a full-screen program. |
| A mouse | Later, not planned | Mouse capture takes away the selection and copy of the terminal. |
| A login form | Never in this section | `anima auth login` exists. A password form in a full-screen program needs the hidden prompt in a second place (CMD-010). |
| Views of the Needs You inbox, the agent usage and the audit log | Later | Each is an own idea or a built command; add a view after version 1 is used. |
| Open `anima tui` when `anima` has no subcommand | No | See OD-TUI4: a script must not hang. |

**Design review.** Each score is for the draft of this section, from 0 (bad) to 10 (right). The last column says what would make it 10, and what the draft already did about it.

| Dimension | Score | What would make it 10, and what the draft did |
| --- | --- | --- |
| Information hierarchy | 8 | Worst status first (TUI-010) puts a problem at the top; the header counts show the state of the hub at a glance. To reach 10 the counts would link to a filter of that status (a key `f`); left for after the first use. |
| Consistency with the command line and the application | 8 | The names, the status words and the filters are those of `anima device list`; the order "worst first" is the one of `--sort status`. The application shows the same status colours; the screen uses the terminal's ANSI scheme (TUI-032) and so follows the terminal, not the application. |
| States: empty, loading, error | 8 | Empty hub, reconnecting, stale, signed out and too small each have a line (11.4). A first load shows "Loading devices" until the first answer; a slow hub shows it for as long as it takes. A load that fails shows the failure of the hub. |
| Keyboard model | 8 | Few keys, one meaning each, shown in the footer, `?` for help, `q` and `Ctrl-C` both quit. Not 10: the keys `j` and `k` and `/` are the habit of `vim` and `less`; a person who does not know them has the arrows and the footer. |
| Colour and accessibility | 8 | No meaning by colour alone (symbol and word); 16 ANSI colours so that the terminal scheme and its contrast apply; `NO_COLOR` works. A screen reader does not read a full-screen program well; that cannot be fixed here, and `anima device list` stays the way for such a person. The help says so. |
| Small windows | 7 | 80 by 24 is the minimum. Below it, one line. Between 80 and about 100 columns the detail pane is narrow and cuts names with an ellipsis. To reach 10 the detail pane would hide under 100 columns and show on `Enter`; the task TU5 does this. |
| Terminal compatibility | 7 | Alternate screen and raw mode work in `tmux`, over SSH and in the common terminals. No mouse, no OSC 52, no OSC 8 avoids the unsafe ones. Not tested in a real terminal yet: HT entry in TU10. |
| Not generic | 7 | The one use that others lack is the hand-off to a terminal through the hub, with the credential kept on the hub. It is drawn into the wireframe (`t terminal`). |

**Result of the review.** Two changes came from it and are in the rules: the detail pane hides under 100 columns (task TU5), and the stale state shows the age of the data (TUI-014, TUI-023).

### 11.6 Engineering

**What already exists, and is reused.** `hub/` (the request, the subscription socket, the error codes). The typed documents of `device list`, `event list`, `check list`, `session list` and the four `watch` documents. `raw_mode.rs` (restores on every exit and on a panic). The signal code of `anima ssh` (`sessions/terminal/console.rs`). `output::text::clean`. `environment.rs` (which streams are terminals). The test kit: `RealHub`, the pseudo-terminal `Terminal`, `assert_modes_restored`, `subscription_hub.rs` and the test SSH server in `tunnel_hub.rs`.

**Data flow.**

```text
 keys ─────────┐                               ┌── effects: read a list, open a socket,
 window size ──┤                               │   hand off to ssh, quit
 timer tick ───┼─► Action ─► update(state) ─►──┤
 hub answers ──┘      ▲                        └── new State ─► draw(&State, Frame) ─► terminal
 socket events ───────┘
 (feed tasks send Action values over one channel; a draw loop selects over keys, the tick and the channel)
```

- The draw loop runs on the `current_thread` runtime of `main`. It selects over the `crossterm` event stream, a one-second tick and one `mpsc` channel. TU1 proved that the `event-stream` feature of `crossterm` works on the `current_thread` runtime ([spike](../research/terminal-ui/spike.md)). The hand-off to the key reader of `anima ssh` was not tested; TU9 tests it (R-739).
- Three feed tasks, one for each subscription, and one polling task send `Action::Hub(..)` values. Each task owns its socket and its backoff (TUI-023). Dropping the screen ends them.
- The folder `src/tui/`: `state.rs` (types: `View`, `Screen`, `Snapshot`, `Connection`), `action.rs`, `update.rs` (pure), `keys.rs`, `feed/` (loads, subscriptions, backoff), `view/` (`header.rs`, `devices.rs`, `detail.rs`, `events.rs`, `sessions.rs`, `help.rs`, one file each), `terminal.rs` (the guard, the loop) and `handoff.rs`. The 300-line and 12-file limits shape this layout (TUI-071).
- A device is a value of the K1 type, and a status is the K1 enum, not a string. The screen has no second copy of a K1 type that it can avoid.

**Failure modes.** Each row has a test (TUI-083) or a human check.

| Failure | What the person sees | What the code does |
| --- | --- | --- |
| No token at the start | Message on standard error, exit 4 | Fails before the alternate screen (TUI-050). |
| Hub not reachable at the start | Message on standard error, exit 7 | Fails before the alternate screen. |
| Hub refuses the token while running | "Signed out", last data with age | Stops all reconnects, only `q`, exit 4 (TUI-051). |
| A socket closes | "reconnecting", data stays with its age | Backoff 1 to 30 s, then all lists again (TUI-023). |
| The hub is slow | Data ages; the header shows the age | A request has the timeout of `hub/`; a late answer is dropped if the view changed. |
| A hub with many devices | "Showing the first 1,000 of N" | Bounded lists (TUI-024). |
| A hostile device name or message | A cleaned, cut string | `output::text::clean`, width cut (TUI-034). |
| Window too small | One line | No draw of the views (TUI-031). |
| The program panics | The terminal is normal again, then the panic text | The guard restores before the panic prints (TUI-030). |
| `SIGTERM`, `SIGHUP`, closed terminal | The terminal is normal again | The signal code of `anima ssh` (TUI-030). |
| `anima ssh` fails in the hand-off | The screen returns; one line with the failure and its hint | TUI-041. |
| The login token is missing for the hand-off | One footer line, the screen stays | TUI-040. |

**Trust boundaries.**

| Boundary | Rule |
| --- | --- |
| Hub to screen | Every string is untrusted. It is cleaned and cut before it is drawn (TUI-034). The screen writes no link and no clipboard sequence (TUI-030). |
| Token | The token stays in `hub/` and in the key store (CMD-012, CMD-014). The screen has no code that reads it, shows it or writes it to a log. |
| Checks | The screen never selects the `config` of a check, because a push check's path is a token (TUI-011). |
| Screen to hub | Queries and subscriptions only (TUI-004). A test lists the documents. |
| Hand-off | The credential of the device stays on the hub (`anima ssh`, K4 Section 8). The screen does not see it. The screen changes nothing about how the hub relays the terminal. |

**Blast radius.** What a build of this section touches, and what it must not.

| Place | Change | Risk and check |
| --- | --- | --- |
| `crates/anima-cli/src/tui/` | New folder | The 300-line and 12-file limits (`bun run quality:limits`). |
| `crates/anima-cli/src/cli/program.rs`, `cli.rs`, `lib.rs` | One variant, one arm, one `mod` line | The command tree test and the completion output change by one command; the K1 coverage test (CMD-031) is not affected. |
| `Cargo.toml` (workspace), `crates/anima-cli/Cargo.toml`, `Cargo.lock` | The crate `ratatui` | **The `crossterm` features.** `ratatui-crossterm` 0.1.2 depends on `crossterm` 0.29 with its default features on. The workspace sets `default-features = false` for `crossterm`. Cargo unites the features, so the build turns on `events`, `bracketed-paste`, `windows` and `derive-more` for `anima-cli`, and adds `signal-hook` and `signal-hook-mio`. `anima-cli` is the only crate that uses `crossterm`, so the effect stays in this crate. TU1 must read the result and check that the signals of `anima ssh` still work. |
| The standalone `anima` file (R8b) and the crate (R8a) | The file and the crate grow | Measured by TU1: +905,224 bytes (3.1%) of the stripped file. The limit is 2,000,000 bytes (R-741, TUI-070). The Homebrew channel is the reason for the limit. |
| The MCP server (`src/mcp/`) | None | A test must show that `anima mcp` starts and lists the same tools. |
| The hub, K1 to K7, the application, the daemon | None | TUI-003. The gates `cargo nextest run --workspace` and `bun run gates` must pass unchanged. |
| The design specification | Section 2 and Section 6.10, one sentence each (11.3, R-168) | Made in the commit of R-168. |
| `docs/` | This section, the row 4.20, the mockup, the ownership row | The documents gate. |

**NOT in scope** (kept short): a mouse, a login form, a change tool, a terminal pane, Windows, Linux aarch64, the views of other ideas, a theme file, a configuration file for keys.

### 11.7 Open decisions

PLN-018 asks for one question for each row that the operator answers with yes, no or one choice, and a recommendation. R-168 decided OD-TUI1 to OD-TUI5 and OD-TUI8. R-740 decided OD-TUI6, and R-741 decided OD-TUI7. No decision of this section is open.

| Id | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-TUI1 | Do you confirm four answers that Anima Product Ideas relayed from its chat: `anima tui` is a subcommand; version 1 is a read-only dashboard that hands the terminal to `anima ssh` (a terminal pane later); it starts after R8a to R8d of R-151; and it has a new priorities row of its own (row 4.20)? | Yes. It matches what was relayed. | Decided: yes, R-168 (operator, first-hand: "OD-TUI1: yes, I confirm."). |
| OD-TUI2 | Do you approve the wording change of the design specification Section 2 and Section 6.10 (11.3): the full-screen view is part of the command line, and neither is the client? | Yes. The `CLI-nnn` rules of the graphical client stay for the application only. | Decided: yes, R-168 ("OD-TUI2: yes."). Made in the design specification. |
| OD-TUI3 | Does a bare `anima` with no subcommand stay a usage failure, exit code 2 (TUI-005)? | Yes. A script that runs `anima` by mistake must not wait on a screen. A person types `anima tui`. | Decided: yes, R-168 ("OD-TUI3: yes."). |
| OD-TUI4 | Does the screen wait for OD-25 (sign-in of the standalone command line to a hosted hub)? | No. It works with a read API key now (TUI-052). Only the hand-off waits for a login token. | Decided: no, do not wait, R-168 ("OD-TUI4: no, don't wait."). |
| OD-TUI5 | Is Windows out of scope for the screen and for `anima ssh` (TUI-060)? | Yes. The crate does not build on Windows today, and R8b has no Windows file. | Decided: yes, R-168 ("OD-TUI5: yes, Windows out of scope."). |
| OD-TUI6 | Are three subscriptions plus a re-read every 60 seconds the way to keep the data live (TUI-021)? The other ways are: only a re-read every few seconds (simpler, more load), or a subscription for each list including checks (four sockets). | Three subscriptions, a re-read of the lists every 60 seconds and of the selected device every 15 seconds. TU1 measures the load before the numbers are fixed. | Decided (R-740, operator, 2026-12-04: "A for OD-TUI6"): three subscriptions, a re-read of the lists every 60 seconds and of the selected device every 15 seconds. Measured ([spike](../research/terminal-ui/spike.md)): 10 requests and about 17 KB each minute with 50 devices and no checks; the hub caps 64 connections for each client address, not for each token. |
| OD-TUI7 | Is a growth of the standalone `anima` file up to a limit that you name after TU1 measures it acceptable (TUI-070)? | Ask after TU1. The measure comes first, so the question has a number. | Decided (R-741, operator, 2026-12-04: "A for OD-TUI7"): at most +2,000,000 bytes (about 6.8%) of the stripped file. TU10 measures it again and stops if it is more. TU1 measured +905,224 bytes (3.1%) ([spike](../research/terminal-ui/spike.md)). |
| OD-TUI8 | May TU1, the measurement of size and dependencies, run before R8d, as a record in `docs/research/` (PLN-007 allows a measurement in the state Draft)? | Yes. It builds no product code, and its result can change OD-TUI7 before R8 ends. | Decided: yes, R-168 ("OD-TUI8: yes."). TU1 may run before R8d. |

### 11.8 Tasks of the terminal screen (TU1 to TU10)

TU1 is free to build now: R-168 decided OD-TUI8 (yes) and names TU1. It writes a record in `docs/research/terminal-ui/` and no product code. TU1 is done, and its growth is under the limit of OD-TUI7 (R-741). R-739 approved the requirements and names TU2 to TU10 (PLN-007). They start when R8d is Done (R-151, OD-TUI1). Build in the waves below. One pull request for each task. Each task starts with a claim ([claims/](../claims/README.md), PLN-022) and ends with its state in this table (PLN-008, PLN-009).

| Task | Wave | Content | Builder | Tag | State | Commits |
| --- | --- | --- | --- | --- | --- | --- |
| TU1 | 1 | Spike and decision record: dependency count, file size, build time, the `crossterm` features, the event stream on a `current_thread` runtime, the socket limit of the hub, the load of the polling | Opus | | Done (`5dbacd3be`): [spike](../research/terminal-ui/spike.md), decision line "ask" (OD-TUI7). R-741 then named the limit, 2,000,000 bytes; the measured growth is under it | — |
| TU2 | 2 | The skeleton: the dependency, `anima tui`, the guard, the refusal off a terminal, an empty frame, `q`, the `TestBackend` helper, the bare `anima` test | Sonnet | | Not started. Named by R-739. Waits for R8d | — |
| TU3 | 3 | State, actions and the pure `update`: types, keys, selection, filter, order, stale | Sonnet | | Not started. Named by R-739. Waits for R8d | — |
| TU4 | 4 | The feed: the first loads, the three subscriptions, the polling, the backoff, the loss of sign-in | Opus | security | Not started. Named by R-739. Waits for R8d | — |
| TU5 | 4 | The devices view and the detail pane, with the header and the footer, and the hiding of the detail under 100 columns | Sonnet | | Not started. Named by R-739. Waits for R8d | — |
| TU6 | 5 | The events view | Sonnet | | Not started. Named by R-739. Waits for R8d | — |
| TU7 | 5 | The sessions view | Sonnet | | Not started. Named by R-739. Waits for R8d | — |
| TU8 | 5 | The hand-off to `anima ssh` | Opus | security | Not started. Named by R-739. Waits for R8d | — |
| TU9 | 6 | The end-to-end tests on a pseudo-terminal, each failure of 11.6, the hostile-text test | Opus | security | Not started. Named by R-739. Waits for R8d | — |
| TU10 | 7 | The help text, the completion, the entry in need-human-testing.md, the mockup comparison, the state of this section | Sonnet | | Not started. Named by R-739. Waits for R8d | — |

Waves: TU4 and TU5 can run at the same time, because they need only TU3 and touch different folders. TU6, TU7 and TU8 can run at the same time. TU8 needs only TU5.

**TU1. Spike and decision record.**
- Why: three facts decide the cost and none is measured: the growth of the file, the effect of the `crossterm` features, and the load on the hub.
- Needs: nothing more. R-168 (OD-TUI8) lets it run before R8d. A copy of the repository on a branch of its own. It produces no product code.
- Change: add `ratatui` 0.30 to a throwaway branch. Build the release `anima` for the host before and after, and write both sizes (stripped), the build time and the number of new crates (`cargo tree`). Read the features that `crossterm` has after the change. Run a small `event-stream` loop on the `current_thread` runtime and press keys and resize the window. Read the hub code for a limit of sockets for each token, and test three sockets against the loopback hub. Count the requests of the polling of TUI-021 for a hub with 50 devices. Write the result in `docs/research/terminal-ui/spike.md` (a record, PLN-010) and put the numbers in OD-TUI6 and OD-TUI7.
- Acceptance: pass when the record holds each number named above, says whether `anima ssh` signals still work, and says "go" or "stop" against the limit of OD-TUI7 (or "ask" if the operator has not named one); fail otherwise.
- Check: `cargo build --release -p anima-cli`, `cargo tree -p anima-cli --edges normal | wc -l`, `ls -l target/release/anima`, `bun run quality:documents`.
- Out of scope: any code that stays in `crates/`. The Homebrew files.
- Always: write the numbers, not words. Ask: before a version of `ratatui` other than 0.30. Never: merge the throwaway branch.
- Done: the commit that merges the record and sets TU1 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU1 of docs/plans/cli-mcp-plan.md (Section 11.8). On a throwaway branch add ratatui 0.30 to crates/anima-cli and measure: the release file size before and after, the build time, the new crates, the crossterm features after unification, an event-stream loop on a current_thread runtime with key and resize events, the hub's limit of sockets for one token, and the polling load for 50 devices. Write only docs/research/terminal-ui/spike.md with the numbers and a go, stop or ask line. Merge no product code."

**TU2. The skeleton.**
- Why: every later task needs the command, the guard and a way to test a frame.
- Needs: TU1 (go), R8d Done, an approval of TUI-001, TUI-002, TUI-005, TUI-030 and TUI-071 by ruling.
- Change: add `ratatui` 0.30 to the workspace and to `anima-cli`. Add `src/tui/` with `terminal.rs` (the guard that uses `RawMode` and the alternate screen, and the signal code of `anima ssh`) and `anima tui` as a variant of the `program` group. Off a terminal it fails with a usage failure (TUI-002). It draws one empty frame with the header text and ends on `q` or `Ctrl-C`. Add the `TestBackend` helper. Add a test that a bare `anima` is exit 2.
- Acceptance: pass when `anima tui` on a pseudo-terminal draws a frame and `q` restores the terminal, `anima tui | cat` and `anima tui --json` exit 2 with the hint of TUI-002, a bare `anima` exits 2, and `anima mcp` lists the same tools as before; fail otherwise.
- Check: `cargo nextest run -p anima-cli`, `cargo clippy -p anima-cli --all-targets -- -D warnings`, `bun run gates`.
- Out of scope: any hub request. Any view.
- Always: the guard first, with a test that a panic restores the terminal. Ask: before a new dependency other than `ratatui`. Never: copy `raw_mode.rs`.
- Done: the commit that merges the skeleton and sets TU2 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU2 of docs/plans/cli-mcp-plan.md (TUI-001, TUI-002, TUI-005, TUI-030, TUI-071). Add ratatui 0.30, the folder crates/anima-cli/src/tui/ with the terminal guard (reuse raw_mode.rs and the signal code of anima ssh), the subcommand anima tui, the refusal off a terminal, one empty frame, q and Ctrl-C, a TestBackend helper, and a test that bare anima exits 2. No hub request and no view."

**TU3. State, actions and `update`.**
- Why: a pure state machine makes each later task testable with no terminal and no network (TUI-080).
- Needs: TU2.
- Change: add `state.rs`, `action.rs`, `keys.rs` and `update.rs`. The types hold devices, events, sessions, the view, the selection, the filter, the order, the connection state and the age of the data. `update` handles the keys of TUI-033, the filter, the order, the bounds of TUI-024 and the stale rule. It sends effects as values and does no input or output.
- Acceptance: pass when tests show, for each key and each state change, the new state and the effects; the filter works on the held list; the lists keep their bounds; and no function of the folder reads the clock or the network (the tick is an action); fail otherwise.
- Check: `cargo nextest run -p anima-cli tui`, `cargo clippy -p anima-cli --all-targets -- -D warnings`, `bun run quality:limits`.
- Out of scope: drawing. The hub.
- Always: write the test of a rule first. Ask: before a key that is not in TUI-033. Never: let `update` do input or output.
- Done: the commit that merges the state and sets TU3 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU3 of docs/plans/cli-mcp-plan.md (TUI-010, TUI-012, TUI-015, TUI-024, TUI-033, TUI-080). In crates/anima-cli/src/tui/ add state.rs, action.rs, keys.rs and update.rs: a pure update(state, action) that returns a new state and effects. Test each key and each bound. No drawing, no network, no clock."

**TU4. The feed.**
- Why: the screen is only useful when its data is live and survives a lost connection (TUI-020 to TUI-023, TUI-051).
- Needs: TU3.
- Change: add `feed/`. The first loads use the typed documents of `device list`, `event list`, `session list` and a new narrow document in `checks/` for the checks of a device that does not select `config` (TUI-011). Three subscriptions use `hub/subscription.rs`. A polling task reads the lists again at the intervals of OD-TUI6. A socket that closes opens again with the backoff of TUI-023 and then all lists are read again. A refused token (4403) ends all tasks and sends the action of TUI-051. Every task ends when the screen ends.
- Acceptance: pass when tests with a fake hub show: the first loads become actions; an event becomes an action; a closed socket opens again after 1, 2, 4, 8, 16, 30 and 30 seconds (with a fake clock) and then all lists are read again; a 4403 stops all tasks; and dropping the screen closes all sockets; fail otherwise.
- Check: `cargo nextest run -p anima-cli tui`, `bun run gates`.
- Out of scope: drawing. Any new network code outside `hub/`.
- Always: bound each channel and each list. Ask: before a K1 field is needed. Never: log or show a token; select `config` of a check.
- Done: the commit that merges the feed and sets TU4 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU4 of docs/plans/cli-mcp-plan.md (TUI-020 to TUI-024, TUI-051). In crates/anima-cli/src/tui/feed/ load devices, events, sessions and the checks of the selected device (a new graphql document in checks/ with no check config), keep them live with the deviceStatusChanged, eventAdded and sessionChanged subscriptions of hub/subscription.rs, poll at the intervals of OD-TUI6, reconnect with 1 to 30 second backoff and reread all lists after each reconnect, and stop on a 4403. Send Action values over one bounded channel. Test with a fake hub and a fake clock. Never log or show a token."

**TU5. The devices view and the detail pane.**
- Why: this is the screen that the person sees first (TUI-010, TUI-011, TUI-014, TUI-031, TUI-032, TUI-034).
- Needs: TU3.
- Change: add `view/header.rs`, `view/devices.rs`, `view/detail.rs` and the footer. Draw the wireframe of 11.4. Use only the 16 ANSI colours. Draw a status as a symbol and a word. Clean and cut each string. Hide the detail pane under 100 columns and show it on `Enter`. Draw the "too small", "empty" and "signed out" states.
- Acceptance: pass when `TestBackend` tests compare the buffer for: empty, loaded, selected, filtered, stale, signed out, too small, a long name and a hostile name (no escape sequence in the buffer), and with `NO_COLOR` no colour in the buffer; fail otherwise.
- Check: `cargo nextest run -p anima-cli tui`, `bun run quality:limits`, `bun run quality:names`.
- Out of scope: the events and sessions views. The hub.
- Always: draw from the state only. Ask: before a colour other than the 16. Never: write a hub string without `output::text::clean`.
- Done: the commit that merges the view and sets TU5 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU5 of docs/plans/cli-mcp-plan.md (TUI-010, TUI-011, TUI-014, TUI-031, TUI-032, TUI-034, TUI-081). In crates/anima-cli/src/tui/view/ draw the header, the footer, the devices list and the detail pane of the wireframe in Section 11.4 as pure functions of the state. 16 ANSI colours only, status as symbol and word, strings cleaned and cut, detail pane hidden under 100 columns. Test each state with TestBackend, including a hostile name."

**TU6. The events view.**
- Why: TUI-012.
- Needs: TU3, TU5 for the header and the footer.
- Change: add `view/events.rs`: the list at the top-new order, the severity filter, the limit to the selected device.
- Acceptance: pass when `TestBackend` tests show the order, the bound of 500, each severity filter and the device limit; fail otherwise.
- Check: `cargo nextest run -p anima-cli tui`, `bun run quality:limits`.
- Out of scope: the other views.
- Always: clean each message. Ask: before a key that is not in TUI-033. Never: draw a raw message.
- Done: the commit that merges the view and sets TU6 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU6 of docs/plans/cli-mcp-plan.md (TUI-012, TUI-034). Add crates/anima-cli/src/tui/view/events.rs: events newest first, at most 500, severity filter, limit to the selected device. Pure draw function, TestBackend tests, cleaned messages."

**TU7. The sessions view.**
- Why: TUI-013.
- Needs: TU3, TU5.
- Change: add `view/sessions.rs`: the open sessions with the device, protocol, operator name and the time since the start; it follows the `sessionChanged` actions.
- Acceptance: pass when `TestBackend` tests show a start, an end, an empty list and the bound of 200; fail otherwise.
- Check: `cargo nextest run -p anima-cli tui`, `bun run quality:limits`.
- Out of scope: ending a session (that is `anima session end`, a change).
- Always: clean each string. Ask: before any key that ends a session. Never: add one.
- Done: the commit that merges the view and sets TU7 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU7 of docs/plans/cli-mcp-plan.md (TUI-013). Add crates/anima-cli/src/tui/view/sessions.rs: open sessions with device, protocol, operator and time since the start, updated by the sessionChanged actions, at most 200. Pure draw function, TestBackend tests. No key that ends a session."

**TU8. The hand-off to `anima ssh`.**
- Why: this is the one use that goes beyond a view (TUI-040, TUI-041).
- Needs: TU5.
- Change: add `handoff.rs`. On `t`, if the login token is present: leave the alternate screen and restore the terminal, run `SshArgs::run` for the selected device in the same process, then enter the alternate screen again and read all lists again. If the token is missing or is an API key, show the footer line of TUI-040. If `anima ssh` fails, come back and show the failure and its hint.
- Acceptance: pass when a test with the test SSH server shows: `t` leaves and restores the terminal, the session runs and ends, and the screen returns with fresh lists; a missing token leaves the screen open with the footer line; a failure returns and shows the hint; the terminal mode is restored in all three cases; fail otherwise.
- Check: `cargo nextest run -p anima-cli tui handoff`, `cargo nextest run -p anima-cli end_to_end`, `bun run gates`.
- Out of scope: a terminal pane (TUI-042). A change to `anima ssh`.
- Always: restore first, then run. Ask: before any change to `sessions/terminal/`. Never: start a child process; read a credential of the device.
- Done: the commit that merges the hand-off and sets TU8 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU8 of docs/plans/cli-mcp-plan.md (TUI-040, TUI-041). Add crates/anima-cli/src/tui/handoff.rs: on the key t leave the alternate screen, restore the terminal, run the code of anima ssh for the selected device in the same process, then return, enter the screen again and reread the lists. Without a login token show the footer line and stay. If ssh fails, return and show the failure. Test with the test SSH server of tests/it/kit/tunnel_hub.rs. No child process."

**TU9. End-to-end tests and failure modes.**
- Why: the screen is only proven when it runs on a pseudo-terminal against a real hub (TUI-082, TUI-083).
- Needs: TU4, TU6, TU7, TU8.
- Change: add tests in `tests/it/end_to_end/` that start `anima tui` on the pseudo-terminal of `tests/it/kit/terminal.rs` against `RealHub`, find a device name, press `q` and prove that the mode is restored; refuse a token; close a socket and see the reconnect; send a hostile device name and prove that no escape sequence reaches the terminal; and check each row of the failure table of 11.6.
- Acceptance: pass when each row of the failure table has a test that passes, and the hostile name test fails when `output::text::clean` is removed; fail otherwise.
- Check: `cargo nextest run -p anima-cli end_to_end`, `bun run gates`.
- Out of scope: new features. A real terminal (TU10).
- Always: test against the real hub code, as the suite does. Ask: before a change to the test hub. Never: a test that needs a network outside the machine.
- Done: the commit that merges the tests and sets TU9 to Done.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU9 of docs/plans/cli-mcp-plan.md (TUI-082, TUI-083). In crates/anima-cli/tests/it/end_to_end/ start anima tui on the pseudo-terminal of tests/it/kit/terminal.rs against RealHub: a device name shows, q restores the mode, a refused token, a closed socket and its reconnect, a hostile device name with an escape sequence, and each row of the failure table of Section 11.6. Prove that the hostile test fails when output::text::clean is removed."

**TU10. Help, completion, the human check and the state.**
- Why: a person must find the screen and the operator must be able to check it on real terminals (TUI-083, PLN-014, PLN-019).
- Needs: TU9.
- Change: write the `--help` text and the `?` help screen (with the note about screen readers). Check that `anima completion` lists `tui`. Add the entry `HT-nnn` in need-human-testing.md (macOS Terminal, a Linux console over SSH, `tmux`, a resize, below 80 by 24, a hand-off). Compare the screen with the mockup and write the commit in the mockup index. Measure the growth of the stripped `anima` file that the screen adds, the way TU1 did (a release build with the screen and one without it, on the same base), and stop and ask the operator if it is more than 2,000,000 bytes (TUI-070, R-741). Set the state of Section 11 and the header of this plan.
- Acceptance: pass when `anima tui --help` and the `?` screen exist, the completion lists `tui`, the entry exists with its steps, the mockup row names the commit of the comparison, and the measured growth is at most 2,000,000 bytes; fail otherwise.
- Check: `bun run quality:documents`, `bun run gates`.
- Out of scope: a new feature.
- Always: take the next free `HT-` number on `main` at that time. Ask: before the state Done (the check must be Passed, PLN-009). Never: set Done before the operator sets the entry to Passed.
- Done: the commit that merges these changes. The task is Done after the operator sets the entry to Passed.
- Prompt: "Follow AGENTS.md 'Start of a session'. Claim and build task TU10 of docs/plans/cli-mcp-plan.md (TUI-083). Write the help of anima tui and the ? screen, check the completion, add the next free HT entry for real terminals to docs/need-human-testing.md, compare the screen with docs/mockup/terminal-ui/index.html and write the commit in docs/mockup/README.md, and update the state of Section 11."


## 12. Install into coding agents: `anima mcp install`

The operator, 2026-11-19, of the Settings section "MCP": "also would like an MCP install here that
install to every coding agent" (R-257). Today a person adds `anima mcp` to each agent by
hand. This section adds one command that does it, and one control in Settings that calls the same
library (CMD-030: the command line first).

### 12.1 Requirements

- **MCP-027.** `anima mcp agents` must list each coding agent that it knows, with one state:
  `not_installed` (the agent is not on this computer), `not_set_up`, `set_up` (an entry `anima` starts
  the `anima` of MCP-033), `different` (an entry `anima` is there and starts a different program or has
  different arguments) or `unreadable` (its file cannot be read as its format). An agent is on this
  computer when its program is on `PATH` or its configuration folder exists (12.2). The command reads
  only; it changes no file and starts no program of an agent that 12.2 sets up through a file.
- **MCP-028.** `anima mcp install` must set up each agent that is on this computer and is `not_set_up`
  or `different`. `--agent <id>` (repeatable) limits it to the agents named. `anima mcp uninstall`
  takes the entry out again, with the same `--agent`.
- **MCP-029.** `--dry-run` must print, for each agent, each file that the command would write with the
  backup it would make, or each command line it would run, and must change nothing. Without `--dry-run`
  and without `--yes` the command prints the same list and asks once before it does anything
  (CMD-024). With `--json` the list and the result are JSON.
- **MCP-030.** Where an agent is set up through a file, the command changes only the member `anima` of
  the servers object. Each other byte of the file stays as it was: comments, the order of the members,
  trailing commas, line ends and white space. A file that is not there is made with only the objects
  that the entry needs. The command never formats or sorts the file.
- **MCP-031.** A file is written through a temporary file in the same folder, which is then renamed
  over it, so a reader never sees half of it. The new file keeps the permission bits of the old one; a
  new file is `0600`.
- **MCP-032.** Before the first change of a file, the command keeps one copy of the file as it was,
  beside it, named `<file>.before-anima`. A copy that is already there is not replaced: it is the file
  as it was before Anima first changed it. `uninstall` leaves the copy.
- **MCP-033.** The entry starts `anima` by an absolute path with the one argument `mcp`. The path is
  the program that runs the command, or the value of `--command`. The command refuses a path that is
  not absolute, that is not a regular file that can be run, or whose file or folder a different user
  can write. It checks each symbolic link on the way to the file, the file, and each folder above
  them. A different user can write a part when a user other than the person and root owns it, when
  each user can write it, or when its group can write it and that group has a member other than the
  person and root: a name in the list of members of the group, or an account whose own (primary)
  group it is. A group whose members cannot be read counts, and so does each group of a computer
  that also takes accounts or groups from a directory service, but the private group of an account.
  A part of root that root's group or, on
  macOS, the group `admin` can write counts as root's (R-442). The entry holds no environment variable, no token, no key and no hub address: `anima mcp`
  uses the context and the sign-in that the `anima` command already holds (MCP-002).
- **MCP-034.** The command must refuse a configuration file, and change nothing of it, when: the file
  or a folder of its path below the home folder is a symbolic link; the file is not a regular file; a
  different user owns it or can write it or its folder (a group counts as MCP-033 says); it is larger than 1 MiB; or it cannot be read
  as its format (MCP-030). It says which agent and why, goes on with the other agents, and ends with a
  failure. It never follows a path that the file itself names. When a different user can write the
  file or its folder, it also names who and gives the member that the person can add themselves.
- **MCP-035.** Where an agent has its own command to add and remove a server at user scope (12.2), the
  command runs that program with a fixed list of arguments and no shell. It runs the program that
  `PATH` gives, by its absolute path, and prints that path in the list of MCP-029. It passes no
  secret. It does not read or parse the agent's file. The program gets the check of MCP-033, and so
  does the interpreter that a script names on its first line; for `env`, each folder of `PATH` that
  `env` looks in until it finds the program; an option of `env` or a `PATH=` that changes which
  program `env` finds fails the check. The program runs with only the folders of `PATH` in which no
  user other than the person and root can replace a program or make one (the sticky bit does not
  stop that); `env` looks only there. A program that fails
  the check is not run: the list names who can change it and gives the command that the person can
  run themselves.
- **MCP-036.** `uninstall` removes only an entry that is `set_up`: one that starts the `anima` of
  MCP-033. An entry `anima` that is `different` was not made by this program, or was changed by a
  person: `uninstall` leaves it and says so, unless `--force` is given. The objects that held the
  entry stay, also when they are then empty.
- **MCP-037.** The command changes no permission of a tool. The states of `anima mcp permissions`
  (MCP-012) already apply to each agent that starts `anima mcp` for the hub.
- **MCP-038.** An agent that starts `anima mcp` while the command line is not signed in gets no tool:
  the program ends before any protocol output with the failure of CMD-013 ("You are not signed in to
  ...") on standard error, as it does today (MCP-003). The install does not sign in and does not need
  a sign-in. On a hub that Anima.ing hosts, the sign-in of the standalone command line waits for
  OD-25; until then `anima mcp` works there with an API key in the token store, which the install
  never copies.
- **MCP-039.** The Settings section "MCP" of the desktop application must have a part "Coding agents"
  above the tool groups: one row for each agent that is on this computer, with its state in words, a
  button "Set up" or "Remove" for the row, and one button "Set up all". Before a change it shows the
  list of MCP-029 and a button that confirms. It reads and changes through shell commands that call
  the library of MCP-027 and MCP-028, as the permissions do (MCP-018); it starts no `anima` program.
  One sentence says: "This changes no permission: the tool groups below apply to every agent." When
  the command line tool is not installed (INS-002), the part says so and offers that step first
  (Settings, Updates), because the entry needs the path of the installed `anima`.
- **MCP-040.** Each way of 12.2 has a test that proves it against a temporary home folder: the bytes
  that stay, the copy, the refusal of a symbolic link, the dry run. No test and no gate reads or
  writes a real configuration of an agent. What only a real agent can show is one entry of
  [need-human-testing.md](../need-human-testing.md) (HT-062).

### 12.2 The agents and the way for each

Read from the documentation of each product on 2026-11-19. "File" means MCP-030 to MCP-034; "own
command" means MCP-035. A path is below the home folder.

| Id | Agent | On this computer when | Way | Place | Entry | Documentation |
| --- | --- | --- | --- | --- | --- | --- |
| `claude-code` | Claude Code | `claude` is on `PATH` | Own command: `claude mcp add --transport stdio --scope user anima -- <anima> mcp`; `claude mcp remove anima`; state from `claude mcp get anima` | `~/.claude.json` (the program's own file, which also holds account state: not written by Anima) | | https://code.claude.com/docs/en/mcp |
| `claude-desktop` | Claude Desktop | its folder exists | File | macOS `Library/Application Support/Claude/claude_desktop_config.json`, Linux `.config/Claude/claude_desktop_config.json`; key `mcpServers` | `{"command": <anima>, "args": ["mcp"]}` | https://modelcontextprotocol.io/docs/develop/connect-local-servers |
| `codex` | Codex CLI | `codex` is on `PATH` | Own command: `codex mcp add anima -- <anima> mcp`; `codex mcp remove anima`; state from `codex mcp get anima --json` | `~/.codex/config.toml` (TOML: not written by Anima) | | https://learn.chatgpt.com/docs/extend/mcp?surface=cli |
| `cursor` | Cursor | `.cursor` exists | File | `.cursor/mcp.json`; key `mcpServers` | `{"type": "stdio", "command": <anima>, "args": ["mcp"]}` | https://cursor.com/docs/context/mcp |
| `vscode` | VS Code, agent mode | `code` is on `PATH` or `.copilot` exists | File | `.copilot/mcp-config.json`; key `mcpServers` | `{"type": "stdio", "command": <anima>, "args": ["mcp"]}` | https://code.visualstudio.com/docs/agents/reference/mcp-configuration |
| `gemini` | Gemini CLI | `gemini` is on `PATH` | Own command: `gemini mcp add -s user anima <anima> mcp`; `gemini mcp remove -s user anima`; state from `gemini mcp list` | `~/.gemini/settings.json` | | https://geminicli.com/docs/tools/mcp-server/ |
| `opencode` | opencode | `opencode` is on `PATH` or `.config/opencode` exists | File (it has no command that removes) | `.config/opencode/opencode.jsonc` when it exists, else `opencode.json`; keys `mcp`, `servers` | `{"type": "local", "command": [<anima>, "mcp"]}` | https://opencode.ai/docs/mcp-servers/ |
| `zed` | Zed | `.config/zed` exists | File | `.config/zed/settings.json`; key `context_servers` | `{"command": <anima>, "args": ["mcp"], "env": {}}` | https://zed.dev/docs/ai/mcp |

Not in the first build, with the reason: Devin Desktop (formerly Windsurf) and Cline have their own
commands and can follow as rows; Amp documents no command that removes and uses the literal key
`amp.mcpServers`; Goose is YAML with no command for a script. What the documentation does not state:
how to know that an application is installed other than by its folder; the exact place of the user
scope in `~/.claude.json`; the path of the profile file of VS Code (so the file of Copilot is used);
whether the settings file of Zed is at that path on each system; whether opencode still reads the
earlier place `mcp.<name>`. Each is a line of the check HT-062.

### 12.3 Security

The command writes the configuration of other programs, and its entry makes those programs start
`anima`. The review of 12.5 (task MI5) must answer, with the code:

1. A hostile file that is already there: can it make the writer change bytes outside the member
   `anima`, write outside the file, or use more than a bounded amount of memory or stack? (MCP-030,
   MCP-034: a size limit, a depth limit, no path taken from the file.)
2. Symbolic links: a file or a folder of the path that points elsewhere (MCP-034), and the window
   between the check and the rename (MCP-031: the rename replaces the name and follows no link).
3. A configuration in a shared folder: a folder or a file that a different user can write (MCP-034;
   who counts as a different user: 12.8).
4. The `anima` of the entry: a fixed absolute path that no different user can replace (MCP-033); what
   an agent starts when that file is later removed or replaced by an update.
5. The own command of an agent (MCP-035): which program runs, with which arguments, and what a
   hostile `PATH` could do; no shell.

### 12.4 Open decisions

| Id | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-MI1 | Does "Set up all" also replace an entry `anima` that a person wrote and that starts a different program (state `different`)? | Yes, after the list shows it as "replaces your entry", with the copy of MCP-032. `uninstall` leaves such an entry unless `--force`. | Open. |
| OD-MI2 | Which agents are in the first build: the eight of 12.2? | Yes. Devin Desktop and Cline follow when a person asks. | Open. |
| OD-MI3 | May the command run the own program of an agent (`claude`, `codex`, `gemini`) to set it up, or must it only write files? | Run the own program: it is what the documentation of each names, and Anima then never writes a file that holds account state. | Open. |
| OD-MI4 | Does the application set up the agents by itself at the first sign-in? | No. It writes the files of other programs: it happens only after a person selects the button and sees the list. | Open. |

### 12.5 Tasks (MI1 to MI6)

R-257 names MI1 to MI6. The builds follow the recommendations of 12.4 until the operator
decides differently.

| Task | Content | State | Commits |
| --- | --- | --- | --- |
| MI1 | The member editor for JSON with comments (MCP-030) and the safe file write with the copy (MCP-031, MCP-032, MCP-034), with their tests | In progress | `37d557ea` and `5b10f6a6` on the branch `mcp/install`: built and tested; reviewed (12.6) |
| MI2 | The agents of 12.2, their states (MCP-027) and `anima mcp agents`, `install`, `uninstall` with `--agent`, `--dry-run`, `--command`, `--force` (MCP-028, MCP-029, MCP-033, MCP-035, MCP-036), with tests against a temporary home folder (MCP-040) | In progress | `37d557ea` and `5b10f6a6` on the branch `mcp/install`: built and tested against a temporary home folder; not tried with a real agent (HT-062); reviewed (12.6) |
| MI3 | The mockup of the part "Coding agents" in [docs/mockup](../mockup/README.md) and on the screens canvas (PLN-019) | In progress | The mockup [mcp-agents/index.html](../mockup/mcp-agents/index.html) is drawn and is on the screens canvas; the operator did not see it |
| MI4 | The shell commands of the desktop application and the part "Coding agents" of the Settings section (MCP-039) | In progress | `3ed276d2` on the branch `mcp/install`: built, with tests of the client part and of the answer of the shell. Not seen: the part is in the desktop application only, and no desktop build was made. The shell commands were not in the review of 12.6 |
| MI5 | The security review of 12.3 by a reviewer that did not write the code; its findings and the corrections, before the merge | In progress | The review of the command line part is done and its corrections are `5b10f6a6` (12.6). The review of the Settings part (MI4) is done (12.7); its corrections are on the branch `mcp/settings-review`. Two findings are open (12.7, rows 2 and 5). The exact group check (R-442) is on the branch `cli/mcp-install-exact-group`, with its own review (12.8) |
| MI6 | The entry HT-062: each agent of 12.2 on a real Mac and a real Linux computer | Not started | |
| MI7 | Linux MCP startup with a reduced environment: preserve access to the existing key store, distinguish an unavailable store from a missing sign-in, and expose a bounded connection check in the command and Settings (CMD-012, CMD-014, MCP-027, MCP-039, MCP-040). No credential copy. | Built; waits for HT-231 | `30da68ba8`: focused regressions and the reduced-environment check on framework pass; installed checks remain open. Operator approved the product repair, 2026-12-02. |

### MI7. Linux startup and connection check (operator, 2026-12-02)

MI7 is approved by the operator's instruction to build the product repair. It serves the
command line and MCP row of the work plan. It changes no hub API and copies no credential.

- Before the Linux command starts its runtime, if neither session-bus address nor runtime
  directory is set, it may restart itself with the bus of the effective user below `/run/user`.
  The runtime directory must belong to that user, have no group or other access, and not be a
  symbolic link. The bus must be a socket of that user, not a symbolic link. An explicit setting
  is not replaced. An elevated process does not discover a different user's bus. This also repairs
  existing agent entries without writing a machine address in their files (MCP-033).
- A key store that cannot be reached, with no usable file credential, is a key-store failure,
  not a missing sign-in (CMD-012, CMD-022). The error gives a next step without a secret.
  The existing authority of a file credential and logout marker stays unchanged.
- `anima mcp doctor` starts the installed command with a reduced environment, runs MCP
  initialization and tool discovery, and ends the child within a fixed time. It returns a
  fixed status and tool count, never the contents of a tool or a child's error output.
  It makes no tool call and changes no permission. Its JSON result is also used by Settings.
- Settings calls the same check with the installed command. Configuration is labelled
  "Configured", with connection health shown separately and a button to check it again.
  A successful self-check does not prove that an external agent connected (MCP-050 owns that).
- CMD-030: this local diagnostic needs no hub API. It has no MCP tool, because starting another
  MCP server from a tool is not needed; the command and the desktop shell share the diagnostic.
- Tests use temporary homes and synthetic credentials. The checks cover missing and explicit
  session variables, an unsafe runtime path, headless failure, file credentials, successful
  initialization, malformed output and the deadline. Real agent and key-store checks stay in
  the human-testing list (MCP-040).

### 12.6 The security review of the command line part (2026-11-19)

A reviewer that did not write the code read it and tried it in a temporary folder: break attempts
and three million made-up inputs to the member editor. It changed no file of the repository and read
no real configuration. It found no panic, no read past the end, no unbounded stack or time, no path
taken from the content of a file, no secret written or printed, and that the rename follows no link.
Its findings and what was done (`5b10f6a6`):

| # | Finding | Done |
| --- | --- | --- |
| 1 | Taking out the member could join the next member of the same line to a comment of the line before: that member was then lost | Corrected, with a test |
| 2 | The number for `O_NOFOLLOW` was right for macOS and Linux x86_64 only | Corrected: the value of each system, from `rustix` |
| 3 | For an agent with its own command, the entry of a person was removed before the add, and the list did not show the removal | Corrected: the removal runs only for the state `different` and is a line of the list. Open: `claude mcp remove anima` names no scope (the documentation shows none); OD-MI1 decides if a replacement happens at all |
| 4 | The program of an agent ran in the folder of the caller and could read the project configuration there | Corrected: it runs in the home folder. Open: no time limit on that program |
| 5 | The check of the `anima` path looked at one folder only, not at the folders above it or at what a link points at, and took the owner of the home folder as the user | Corrected: each folder above the path and above the real file; the user is the user of the process; a home folder of a different user is refused. Open: a program that root owns passes, which is intended for a system install |
| 6 | Each file with a group write bit was refused, as the usual mask of Ubuntu and Fedora gives | Corrected: a group write bit is refused only when the group is not the private group of the user; a new folder is `0700` |
| 7 | The state of an agent with its own command was read by a search for the path as a part of the text | Partly: the path must be a whole word. Open: the other arguments of that entry are not read; the output of `claude mcp get` and `gemini mcp list` has no documented form |
| 8 | A key that is there twice: this program changed the first, a reader takes the last | Corrected: refused |
| 9 | Comments inside an empty object or beside the member were dropped; Windows line ends became mixed; a missing comma was accepted | Corrected, with tests. An object that held only space comes back as an empty object with no space |
| 10 | A link at the name of the copy made the write go on with no copy; a failed write left half a copy | Corrected: a link there is refused; the copy appears whole or not at all |
| 11 | The library took any path of `anima` unchecked | Corrected: it takes only a path that the check returned |
| 12 | A path with `$` or braces is a variable in the files of some agents | Corrected: refused, as is a path that is not text |
| 13 | A file that an agent saved between the read and the write was overwritten; under `sudo` the files became root's | Corrected: the file is read again before the rename and a change is refused |
| 14 | Notes | Open: a file that starts with a byte order mark is refused; the home folder itself is not checked; access lists are not read; the path of the running program differs by system (the Settings part must pass the installed path, MCP-039); the copy keeps the other entries of the file for as long as it stays |

### 12.7 The security review of the Settings part (2026-11-21)

A reviewer that did not write the code read the Settings part (MI4, `3ed276d2`) as it is on `dev`: the
two commands of the desktop shell, their capability, the installed `anima` and the login `PATH`, and the
client. It changed no file and read no real configuration. It found sound: only the main web view can
call the two commands (the capability names only `main`, and the command checks the label); the client
cannot choose a path, a program or arguments; the login shell runs fixed text with a time limit; no
error carries a path or the text of a file; the work runs off the main thread. Its findings and what was
done (branch `mcp/settings-review`):

| # | Finding | Done |
| --- | --- | --- |
| 1 | High. On macOS, `/Applications` is owned by root with the group `admin`, which can write it (mode 0775). The check of `anima` counted that folder as one that a different user can change, so the part refused the installed `anima` of each normal install | Corrected: on macOS, a folder of root that only the group `admin` can also write counts as fixed, since a member of `admin` can become root. Tests of each case |
| 2 | Medium. Opening Settings runs the own programs of some agents (`claude mcp get`, `codex mcp get`, `gemini mcp list`) to read their state, with no time limit. Those programs may start the configured server to report its state | Partly: each such program now stops after 20 seconds, and its state is then "cannot be read". Open: whether to read those agents only after a click. The reviewer did not check if they start the server; a person checks it in HT-062 |
| 3 | Medium. The programs of the agents found on `PATH` were not checked as `anima` is: a program in a folder that a different user can write was run | Corrected: the program, what it links to and each folder above them get the check of `anima`; a program that a different user can replace is not run, and its row says why. A test |
| 4 | Medium. On Linux the entry runs the launcher, and the launcher runs the `AppImage` file; only the launcher was checked | Corrected: the shell also checks the `AppImage` file with the check of `anima` |
| 5 | Low. The shell did not enforce the list that the page showed: no agent named meant each agent, and the page could ask to force | Partly: the command of the shell now refuses a change that names no agent or asks to force. Open: the shell does not compare the state that the page showed with the state at the change |
| 6 | Low. Two changes at the same time could race on the own program of an agent | Corrected: one read or change at a time |

### 12.8 The exact group check (2026-11-22)

`anima mcp agents` on the operator's Mac said of Claude Code and Codex "not changed: its program is
in a folder that a different user can change". Both are installed with Homebrew: `/opt/homebrew/bin`
and `/opt/homebrew/Caskroom` belong to him, with the group `admin` and mode 0775, and the group
`admin` of that Mac has only root and him. The check counted each group write bit as a different
user unless the group was the private group of the person (the number of the group is the number
of the user). R-442 changes that rule for the program of an agent, for `anima` and for
the configuration files.

What the check reads, before and after:

| Part | Before | After |
| --- | --- | --- |
| A group that can write a part | Counts, unless the group's number is the person's number, or the group is root's | Counts only when the group has a member other than the person and root: on Linux a name in the list of members of each entry of `getent group` with its number, or an account of `getent passwd` whose own group it is; on macOS a name of the group's record, the account of each member that the record names by identifier, or an account whose `PrimaryGroupID` it is (`dscl`). A name with no account counts. Each group is read once for each listing |
| A group whose members cannot be read | Not read | Counts: no group entry, a failed or slow (10 s) program, more than 16 MiB, a line that cannot be read, a computer whose `/etc/nsswitch.conf` names a source other than `files` and `systemd` for `passwd`, `group` or `initgroups`, or names one of them twice (the private group of an account is read all the same); and on macOS a search path in use that names a directory other than the local one, a group whose members the system calculates (`everyone`, `localaccounts` and five others), a record with no list of members or with a different group number, a nested group, or a member identifier of no local account |
| A part of root that root's group, or on macOS the group `admin`, can write | Fixed | Fixed, as before (12.7, row 1) |
| A different owner (not the person or root), a write bit for each user | Counts | Counts, as before |
| The program on `PATH` and what it links to | The path and the folders above it, and the real file and the folders above it | Each link of the chain, also a link inside a link, the real file, and the folders above each of them |
| A script | Not read | The interpreter of its first line, and for `env` each folder of `PATH` that `env` looks in until it finds the program, and that program: the first file of that name that the person can run, and each entry of that name before it, in the folders of `PATH` that the program runs with; up to four scripts that start one another. An interpreter that is not a file that the person can run, a script that cannot be read, a line with a blank other than a space or a tab or with a control character, on Linux more than one word after `env` without `-S`, an option of `env` other than `-S` and `-v`, a `PATH=`, a quote, an escape or a variable before the program, and a program that `env` does not find count as not known |
| The `PATH` that the program runs with | The `PATH` of the caller | Only the folders in which no user other than the person and root can replace a program or make one, also with the sticky bit, as absolute paths (a relative folder is read from the home folder); a folder that is not there counts by the nearest folder above it. The others are left out, not refused (as the folders under `/var/run` that macOS puts on each login `PATH`). With no folder left, the program is not run |
| The programs that read the members | | `/usr/bin/dscl` and `getent` from a fixed path, only when no user but root can change them, with no environment but `LC_ALL=C`. A program, also an agent's, that runs past its time is stopped, and its output is not waited for past the limit |

When the check refuses, the row says which part, who can change it (the owner, each user, the group
and its other member, or a group whose members could not be read) and what the person can do
themselves: the command of the agent's own program, or the member to add to the file.

What it does not cover: a group administrator or a group password of `/etc/gshadow`, which only
root can read and set, and a member of the private group of the person that a directory service
gives and `getent` does not list; a library or a module that a program loads when it runs, and an
entry of a folder of `PATH` that passes the check other than the program that `env` runs (as a link
to a program of a different user that the agent starts by name); on
Linux, a program that does not start although the person can run it (its loader is not there, or
a network file system fails), after which `env` goes on to the next entry of the name, which is not
read; access lists on Linux and macOS; a part that changes
between the check and the run. The account database is read with no time limit of its own
(`getgrgid`, `getpwuid`); a program that a stopped agent's program started (as the native program
that the `codex` of npm starts) is not stopped.

A reviewer that did not write the code read the change (`b10e185f`) and changed no file. It found
nothing High. It found sound: each source of a member that fails, or a text that cannot be read, gives
unread; the programs that read the members are root's, run with no shell and no environment; the
chain of links covers each case of the check before; nothing that the check of 12.6 and 12.7 refused
is accepted outside the ruling; the messages carry no text of a file and no control character; the
Windows check is the same as before. Its findings and what was done:

| # | Finding | Done |
| --- | --- | --- |
| 1 | Medium. A directory service need not list each member: SSSD with `ignore_group_members` or without enumeration, winbind without nested groups, and on macOS Active Directory, whose accounts can have a local own group | Corrected: on a computer that takes accounts or groups from a source other than its files and systemd (Linux), or from a directory other than the local one (macOS), each group counts as unread. Each entry of a group number is read |
| 2 | Medium. On macOS, the members by identifier were compared with the names only by count: a name listed twice hid a different member by identifier | Corrected: each identifier is named by its local account; one of no local account gives unread |
| 3 | Medium. A folder with the sticky bit that each user can write was fixed on the `PATH` that `env` searches: a different user can make the program there | Corrected: each folder that `env` looks in is checked for who can make an entry in it, also with the sticky bit |
| 4 | Low. The search of `env` stopped at a file that the person cannot run; `env` goes on to the next folder | Corrected: the program is the first file that the person can run (`access`), and each entry of the name before it is checked |
| 5 | Low. `env -i` searches folders of its own; a quote or a variable that `env -S` reads changes the name; a program that is not found was accepted | Corrected: each of these counts as not known |
| 6 | Low. A script that the person cannot read counted as no script, but the system can start it | Corrected: it counts as not known |
| 7 | Low. Names are split at spaces and colons, and an account is found by its name: a name with a space, or a directory account with the name of the person, could hide a member | Answered: only root or the administrator of a directory can make such a name, and a directory now gives unread (row 1) |
| 8 | Low. The time limit did not stop a program that a stopped program started and that held its output: `anima mcp agents` and Settings could wait | Corrected: the output is not waited for past the limit. A program that the stopped program started is not stopped (second review, row 6) |
| 9 | Low. The agent ran with the whole `PATH`, but only the folders up to the interpreter were checked | Answered: a check of each folder of `PATH` refused each agent on macOS (second review, row 1). A program that the agent starts by name is not covered, as a library that it loads |
| 10 | Low. The message tells the person to run, by hand, a program that a different user can change | Answered: the task asks for that command; the message first names who can change it, so that the person decides |
| 11 | Low. On Linux, a member of the group 0 is not root, so a part of root that the group 0 can write could be read | Answered: kept by the ruling, as 12.7, row 1 |

The same reviewer then read the corrections (`aa6c5f02`). It found each of the eleven rows corrected or
answered, and these new findings:

| # | Finding | Done |
| --- | --- | --- |
| 1 | High. The check of each folder of `PATH` (row 9) refused Claude Code and Codex of Homebrew on each Mac: macOS puts folders under `/var/run/com.apple.security.cryptexd` on each login `PATH`; they are not there, and `/private/var/run` belongs to root with the group `daemon` (mode 0775), whose member is the account `daemon` | Corrected: only the folders that `env` looks in, up to the program that it runs, are checked. Shown on the operator's Mac with a temporary home folder: Claude Code and Codex are `not set up`, with the command that `install` runs |
| 2 | Medium. RHEL names `sss` in `nsswitch.conf` also with no directory, and gives a user with a private group the mask 002: each group, also the private group of the person, was unread, which the check of 12.6 accepted | Corrected: the private group of an account (the number and the name of the account, and its own group) is read also when a directory service gives accounts |
| 3 | Low. macOS: the search policy of the custom path was read, not the search path in use | Corrected: `SearchPath` is read |
| 4 | Low. A line of `nsswitch.conf` that comes again counts, and `initgroups` was not read | Corrected: a database named twice, or `initgroups` with a different source, gives unread |
| 5 | Low. Only the interpreter of the first entry with an execute bit was followed | Corrected with row 4 above: the entry that the person can run is followed |
| 6 | Low. A process group of its own keeps Ctrl-C from the agent's program, and stops a helper of a program that ended | Corrected: no process group of its own; the output is not waited for past the limit. A program that ended but left its output open past the limit still counts as failed, which is the safe reading |

A different reviewer, new to the change, then read only those corrections (`39f9e533`). It found
nothing High, found the check of each folder that `env` looks in sound, and found these:

| # | Finding | Done |
| --- | --- | --- |
| 1 | Medium. The private group of a different account was read with a directory service: without enumeration, `getent` does not list that account, so the group of a directory user `bob` had no member | Corrected: the account whose private group it is counts as a member, found by its number |
| 2 | Medium. With only the folders that `env` looks in checked, the agent's program ran with the whole `PATH`: a program that it or a server that it starts (`npx`, `uvx`) finds by name came from a folder that was not checked | Corrected: the program runs with only the folders of `PATH` that pass the check, and `env` is read over the same folders. A folder that a different user can write is left out, not refused |
| 3 | Low. `env` goes on to the next folder when the program that it found does not start (its interpreter cannot be run, or is a folder), to an entry that was not read | Corrected: each interpreter must be a file that the person can run, so `env` stops at the program that was read. The loader of Linux is not read (the limits above) |
| 4 | Low. The kernel splits the first line only at spaces and tabs, and Linux gives `env` the rest of the line as one word: a line of Windows (`\r`) or `node --flag` made `env` look for a different name | Corrected: such a line counts as not known |
| 5 | Low. glibc also reads `passwd files sss`, with a blank in place of the colon | Corrected: such a line counts |
| 6 | Low. The account database has no time limit of its own; a program that a stopped program started lives on | Answered: written in the limits above |

The same reviewer read those corrections (`fa677281`): nothing High or Medium, each finding fixed or
answered. Its new findings, each Low, were corrected in the next commit: a relative or empty folder of
`PATH` was given to the program as it was, so a program in a different folder found a different one
(now absolute; with no folder the program is not run); a dangling link of the name after the program
that `env` runs refused the agent (the check now stops at that program); glibc ends the name of a
database also at the other blanks. The entries of a folder that passes, other than the program that
`env` runs, are not read (the limits above).

### Anima OS update controls (OS5-R1)

`anima device os-update <device> [status|check|download|activate|rollback]` uses the authenticated Hub API. Activation and rollback require `--confirm-restart` and `--review-revision`. Use the selected action's revision from the device status. The MCP tool `anima_device_os_update` exposes status, check and download. The desktop and CLI own confirmation for restart actions. `anima device os-update list`, `anima device os-update <device> history` and `anima device os-update <device> automatic on|off` (R-905, OS5-A7) read the reports and the history of the Anima OS devices and turn the unattended activation of one device on or off; the switch needs a login token and has no MCP tool. `anima device get` shows the release, the waiting release, the boot state, the switch and "Expected offline until". `anima device get` and `anima_device_get` also give the checks that an Anima OS device makes of itself (AOS-048, OS3-R30): each check with its state and its help link, never a reason.

## 13. From the mesh VPN sweep (2026-11-28; not approved)

The mesh VPN sweep of 2026-11-28 (the note "Ideas from Mesh VPN" of the business vault; checked against `origin/dev` at `9491da4dd`). Each requirement in this section is Not
approved. Each reads only, so it stays inside MCP-005 and MCP-006.

- **CMD-039.** Approved (R-513, OD-CMD1). `anima link why <device> <device>` and `anima vpn why <device> <device>` must list each reason why one device cannot reach the other: no grant, an expired key, a pause (LNK-010), a relay that is down, a device that is offline, a client that is too old (LNK-012). Each reason has a code from a fixed list, with Unknown for a code that the client does not know, and the repair in one line. The MCP tool `anima_link_why` gives the same answer. Source: openziti/ziti@10d219f `ziti/cmd/edge/policy_advisor.go:326-385` (Apache-2.0, port); firezone/firezone@eb27367 `rust/libs/connlib/tunnel-proto/src/messages/client.rs:326-337` (the list with `Unknown`; Apache-2.0, copy; corrected 2026-11-29 from lines 150-156, which hold the message that carries the reason). The link has no access rules, so it has fewer reasons than the VPN. The reasons for a pause and for an old client come when OD-LNK2 approves LNK-010 and LNK-012 (R-513).
- **CMD-040.** Approved (R-513, OD-CMD1); its task waits for LNK-028 (approved as changed, R-585, OD-LNK7: the signal is the verb `status` of the control socket of the link). `anima link wait --timeout <seconds>` must wait until the hub answers through the link and exit with 0, or exit with a code of its own after the timeout. It reads the signal of LNK-028 ([one-click-plan.md](one-click/one-click-plan.md)). Source: tailscale/tailscale@1477913 `cmd/tailscale/cli/wait.go:23-75` (BSD-3-Clause, copy).
- **MCP-054.** Approved (R-513, OD-CMD1). A golden file must hold the name, the description and the input schema of each MCP tool. A test must fail when a tool changes and the file does not. Source: slackhq/nebula@12d7350 `command_surfaces_test.go:16-24` and `testdata/command_surfaces.golden` (MIT, copy the method). Today `tests/it/mcp/listing.rs` pins the 21 names of the read tools and their annotations, not the descriptions or the schemas. More evidence (all-in-one sweep): Higangssh/homebutler@9472276 `internal/contract/surface.go:1-16` and `testdata/surface.golden:1-30` (MIT, copy); a measured token budget of `tools/list` (ThinRemote cut its list from 27,600 to 8,000 tokens); and a test of the list of tools that are not exposed on purpose.
- **MCP-055.** Approved (R-513, OD-CMD1). A test must fail when an API operation is not an MCP tool and is not in a list of the operations that are not tools, with a reason, as CMD-031 does for the command line. Source: netbirdio/netbird@f9f6bc5 `management/internals/modules/mcpapi/openapi_test.go:97-100` (AGPL-3.0, because the folder `management/` of NetBird is AGPL-3.0: idea only; the licence is corrected by R-664).

| ID | Question | Recommendation |
| --- | --- | --- |
| OD-CMD1 | Do you approve CMD-039, CMD-040, MCP-054 and MCP-055? | Decided (R-513, operator, 2026-11-29: "A"): all four as written; the reasons of CMD-039 for a pause and an old client come with OD-LNK2, and CMD-040 waits for LNK-028 (OD-LNK7). The row said, 2026-11-28: Yes. They read only. CMD-039 turns "it does not connect" into a sentence for a person and for an agent. |

## 14. From the all-in-one sweep (2026-11-28; not approved)

The all-in-one sweep of 2026-11-28 read twenty tools that manage machines and agents in their source (the note "Ideas from All-in-One" of the business vault; checked against `origin/dev` at `9491da4dd`). Each requirement in this section is Not approved. MCP-004, MCP-005 and MCP-006 stay as they are: no requirement here lets a tool run a command, open a session or make a trust decision. Nothing here is legal advice.

- **MCP-044.** Approved (R-486, OD-CMD2). An agent key (INT-003, made for an AI agent) can list the operations that it may use, by name or by group, beside its read or write scope. The MCP server must list only a tool whose each operation the key permits, and only the devices in the reach of the key (MCP-003). A call of a tool that the key does not permit is refused with the name of the tool and the reason, and is audited (MCP-048). A device that an agent made with the key is in the reach of that key. The reach can also be a smart tag of DEV-036 of the design specification whose rule reads only facts that the operator sets (R-650). The hub enforces the list; the local permissions of `crates/anima-cli/src/mcp/permissions.rs` are a second limit, not the first. Source: nezhahq/nezha@583b95c `model/api_token.go:13-111,133-150` (scopes by device and by verb; WTFPL, copy); fleetdm/fleet@99425786d `server/fleetmcp/routes.go:20-25,111-170` (each tool mapped to its API routes, and the other tools hidden; MIT, port). The reach of a key by a set of devices is idea 21 of the mesh VPN sweep. All-in-one sweep, idea 2. Today `ApiKey` has the scope READ or WRITE and the "made for" USER or AGENT (`contracts/schema.graphql:61-111`), and `ApiKeyInput` has no device or operation field. The guard of the hub already limits each kind of token to a set of root fields (`Roots::Only`, `Roots::AllBut` in `crates/hub/src/fleet/access/guard.rs:226-233,315-322`). The reach by devices covers each root that takes or returns a device, and the task tests each (R-486).
- **MCP-045.** Approved (R-486, OD-CMD2). A grant of a tool keeps a hash of the description and of the input schema that the operator approved. A new version of the tool that only removes arguments or values keeps the grant; each other change needs a new approval. Source: 1Panel-dev/1Panel@f179365b8 `core/app/model/mcp.go:27-32`, `core/utils/mcp/contract.go:150-162,251` and `core/utils/mcp/authorization.go:19-95` (GPL-3.0, idea). A bet of the all-in-one sweep (1panel-06). With nothing saved a tool is `allow` (MCP-024, R-120), so the state of a changed tool until its new approval is written and reviewed with the task (R-486).
- **MCP-046.** Approved (R-503, OD-CMD3; changed). `anima_device_get` and `anima_fleet_overview` must also return the note of the device (DEV-038 of the design specification), a flag "Do not touch" that the operator sets, and the monitoring mode (MW-005). The hub refuses each change of a device that has the flag when an agent asks for it: with an API key made for AGENT (INT-003) or with the header `Anima-Actor: agent` (K7). A change tool gives that refusal (R-503). The rule that a read of events says when it cut the list is MCP-041. The note is text of the operator and is marked as data (MCP-008). A tool that writes a note is an addition of Anima. Source: rcourtman/Pulse@e6d4b3a `docs/AGENT_SUBSTRATE.md:141-158` (the state of the operator for agents; MIT, idea). All-in-one sweep, idea 6. Today the device tools return the maintenance flag and the tags (`crates/anima-cli/src/mcp/`).
- **MCP-047.** Approved (R-487, OD-CMD4). DEV-034, which its task waited for, is approved (R-556, OD-47), and its change tool uses the batch calls of DEV-033; the ceiling is the 200 devices of DEV-033. Plan first for a change of many devices. A read tool `anima_fleet_resolve` takes a target that is exactly one of these: device identifiers, tags, or all, with a ceiling on the count. It returns the exact devices with their names, their current state and "already in that state". The change tool takes the same target and the count, and refuses when the set changed after the read. The question of MCP-013 names the devices by name, not by identifier. Source: the single target and the ceiling from everwas/everwas@2b05785 `server/src/everwas/mcp/tools_actions.py:39,42-113` and `server/src/everwas/services/jobs.py:59-80,118-158` (AGPL-3.0, "or later" not checked: idea); the read step from fleetdm/fleet@99425786d `server/fleetmcp/mcp_tools_queries.go:67-85` (MIT, port). The refusal of a set that changed is the design of Anima. All-in-one sweep, idea 7. It uses DEV-034 of the design specification, and MCP-006 still forbids a command on a device. Today only the question of MCP-013 exists, with the raw arguments and no device names.
- **MCP-048.** Approved (R-503, OD-CMD3). The hub must audit each MCP call under the name of its key, also a call that the key or the permissions refused and a call that the person declined; the MCP server reports such a call to the hub. The entry has the tool, the cleaned arguments (MCP-013, MCP-026), the duration, the address, an outcome from a fixed list (done, refused, declined, failed) and a diagnostic identifier that the agent also gets and that one log line has. A call that changes something fails when its audit entry cannot be written. Source: nezhahq/nezha@583b95c `cmd/dashboard/controller/mcp_audit.go:15-80` and `model/mcp_audit.go:5-42` (the row; WTFPL, copy); the closed failure from 1Panel-dev/1Panel@f179365b8 `core/app/service/mcp_call_admission.go:18-20,52-110` (GPL-3.0, idea); the diagnostic identifier from runtipi/runtipi@881559a `packages/backend/src/modules/mcp/tool-registry.ts:10-16,42-61` (GPL-3.0, idea). Nezha keeps only a SHA-256 of the arguments; MCP-026 asks for the cleaned arguments, and MCP-048 keeps MCP-026. All-in-one sweep, idea 9. Today a call that reaches the hub is in the hash-chained audit log with the name of the key (`crates/hub/src/fleet/events/chain.rs`); a call that the MCP server refused or that the person declined is not. It extends task T12.
- **MCP-049.** Approved (R-487, OD-CMD4); built first of the three. One switch at the hub pauses each change by an agent: through an agent key, through an MCP call and through a thread of an agent. The hub reads the switch at each call. When the hub cannot read the switch, it takes the state as paused. Reads still work. While the switch is on, the client shows it beside the hub status (NAV-003). Source: openrmm-project/openrmm@daf2740 `internal/ai/autonomy.go:112-145` (AGPL-3.0-only, idea). All-in-one sweep, idea 13. Today MCP-020 turns off all changes in the local permissions of one client; no switch at the hub covers each path of an agent.
- **MCP-050.** Approved (R-503, OD-CMD3). The MCP server must read `clientInfo` of the `initialize` request and give the name and the version of the client to the hub with each call. The hub keeps the last 10 clients of each key in memory ("Claude Code, 2 minutes ago"). The name is what the client says: a label, not a proof. `anima mcp install --wait` (MCP-028) must wait until the hub sees the first call of that agent, and say so ("Claude Code made its first call"), or say after a time-out that no call came. Source: getumbrel/umbrel@1cd9cd6 `packages/umbreld/source/modules/mcp/mcp.ts:45-55,326-409` (PolyForm Noncommercial: idea only). All-in-one sweep, idea 17. It gives the client name of MCP-026 (task T12). Today no code reads `clientInfo`, and MCP-028 writes the configuration with no proof that the agent works.
- **MCP-051.** Approved (R-487, OD-CMD4). With the setting "Review what agents make", a check, a maintenance window or a notification rule that an agent makes is made Off, with the name of the agent, and the answer of the tool says that it waits for a review. The database refuses to turn on a row that no person reviewed. A proposal to change a row keeps the hash of the row that the agent read, and is old when the row changed. The person reviews in the client. Source: openrmm-project/openrmm@daf2740 `internal/ai/tools_config.go:20-38,102-113`, `011_ai_config_proposals.sql:17-38` (the check) and `038_edit_proposals.sql:1-27` (the hash) (AGPL-3.0-only, idea). All-in-one sweep, idea 22. It keeps MCP-005 and THR-031: an agent does not approve its own work. R-120 makes the tools automatic by default, so the setting is off by default unless a ruling changes R-120. Today `anima_check_create` makes a check that runs at once.
- **MCP-052.** Approved (R-500, OD-CMD5 option A′). Read-only device queries from a closed set: the programs, the services, the errors of the journal, the disk, the ports that listen, a restart that is needed and the installed software. Each is an MCP read tool and a part of a "System" tab of the device. The hub asks the daemon for one query of a list that is compiled into the daemon, with a new K10 work type, `device_query`, which the daemon does itself, as it does model work. The hub and the daemon both check each parameter against its closed set and refuse a value that is not in it. Only an enum or a bounded integer changes what the daemon reads. A text parameter, for example the name of a unit, only filters what a fixed read returned: it is never a part of a command line, as in the systemd check of the hub (`crates/hub/src/fleet/checks/probe/systemd.rs:9-17`). A query gives the names of processes, never their command lines. No query reads the contents of a file or sends a probe from the device into the network. The result has a size limit and goes through the redaction of LOG-007 (the errors of the journal can hold a secret). Each call is one entry of the audit log. The type has a claim condition of its own, so that a device with the work switch off can answer; it is written with the change of K10. A security review of the type and of the readers is done before the type is in force. No command line runs (MCP-006 stays), and the reads stay inside MET-002. This applies the principle of CAP-021 of [compute-plan.md](compute-plan.md) (the hub cannot send a probe or a command line to the daemon) to a new reader; the text of CAP-021, which binds the tool inventory, does not change. Sources: openrmm-project/openrmm@daf2740 `internal/protocol/devicequery.go:17-72` and `cmd/agent/devicequery.go:171-205,374-381` (AGPL-3.0-only, an idea only: a filter on the data that the agent read, and an integer for the journal); Termix-SSH/Plugin-AI@2fb205a `src/backend/tools/command-allowlist.ts:1-130` (Apache-2.0) parses command strings, which this rule does not use. All-in-one sweep, idea 25. R-115 listed read-only service discovery and the restart that is needed as later work; a live log tail over the SSH of the hub stays later work.
- **CMD-041.** Approved (R-511, OD-CMD6; changed). `anima job start --wait`, the command of JOB-017 for the jobs of [jobs.md](../proposals/jobs.md), must wait for the end of the job, print its log, and exit with a code that follows the result. Ctrl+C stops the wait and not the job; a different command stops the job. Source: semaphoreui/semaphore@fd6562b `cli/cmd/client/exit.go:13-26,63-70,86-119` and `cli/cmd/client/waiter.go:44,273-275` (MIT, port). A bet of the all-in-one sweep (semaphore-ui-03). Today no command starts a job (`crates/anima-cli/src/jobs.rs:44-60`) and K1 has no mutation that starts one, so the task waits for a function of the hub that starts a job (R-511).
- **MCP-053.** Approved (R-511, OD-CMD6; changed). The release must build a desktop extension for Claude Desktop (`.mcpb`) that starts `anima mcp` with only the read tools on. `anima mcp install` writes no instruction file: the server gives its instructions at `initialize` (`crates/anima-cli/src/mcp/server.rs:162-175`, MCP-008, MCP-016) (R-511). Source: Higangssh/homebutler@9472276 `mcpb/manifest.json:1-46` and `scripts/build-mcpb.sh:1-13` (MIT, copy); fleetdm/fleet@99425786d `cmd/fleetctl/fleetctl/templates/new/AGENTS.md:1-12` (MIT, idea). A bet of the all-in-one sweep (homebutler-06, fleet-fleetdm-18).

Idea 32 of the sweep, a golden file of the MCP surface, is MCP-054 (Section 13). It is not defined a second time here; its evidence from this sweep is in MCP-054.

| ID | Question | Recommendation |
| --- | --- | --- |
| OD-CMD2 | Do you approve MCP-044 (the operations and the devices of an agent key, enforced by the hub) and MCP-045 (a grant keeps the hash of the tool that was approved)? | Decided (R-486, operator, 2026-11-29: "A"): both as written; the reach by devices covers each root that takes or returns a device, and the state of a changed tool until its new approval is written with the task. The row said, 2026-11-28: Yes. The safe default for an agent key is "these three machines, read only", and only the hub can enforce it. |
| OD-CMD3 | Do you approve MCP-046 (the note and the flag "Do not touch" in the device reads), MCP-048 (the audit of refused and declined calls) and MCP-050 (the name of the agent client, and the proof of its first call)? | Decided (R-503, operator, 2026-11-29: "B"): all three; the hub refuses each change by an agent of a device marked "Do not touch", and the rule of the cut list of events is MCP-041 only. The row said, 2026-11-28: Yes. They read or record only. MCP-048 shows the entry that an operator wants most: a refused attempt. |
| OD-CMD4 | Do you approve MCP-047 (plan first for a change of many devices), MCP-049 (one switch at the hub pauses each change of an agent) and MCP-051 (what an agent makes waits for a review, as a setting)? | Decided (R-487, operator, 2026-11-29: "A"): all three as written, MCP-049 first; the task of MCP-047 waits for DEV-034 (OD-47). The row said, 2026-11-28: Yes, MCP-049 first: it is one control in an incident in place of the revocation of each key, and it fails closed. |
| OD-CMD5 | Do you want a ruling that permits typed parameters for the fixed reads of CAP-021, so that MCP-052 can be built? | Decided (R-500): A′. MCP-052 is approved with a closed list of queries in the daemon and a new K10 work type `device_query`. A text parameter only filters what a fixed read returned; only enums and bounded integers change the read; process names, never command lines; no contents of a file and no probe into the network; a result with a size limit and redaction; a claim condition of its own; a security review before the type is in force. K10 changes under CON-001. |
| OD-CMD6 | Do you approve CMD-041 (`anima job run --wait`) and MCP-053 (a desktop extension for Claude Desktop, and an instruction file for each agent)? | Decided (R-511, operator, 2026-11-29: "B"): CMD-041 as `anima job start --wait`, whose task waits for a hub function that starts a job; MCP-053 as the desktop extension only, with no instruction file. The row said, 2026-11-28: Yes. Both are small. MCP-053 makes the first setup of Claude Desktop one click. |
## 15. Items from the agent multiplexer sweep (proposed, not approved)

Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers).
MCP-056 is approved as changed (R-600, OD-MCP1) and is built with MCP-041. CMD-042 is approved as changed (R-604, OD-68 of the design specification) and waits for ROL-061. The reserved names in 15.2 follow the open decisions of the design
specification that own their functions; they add no tool before those decisions.

### 15.1 Metrics in a form for a line chart

- **MCP-056.** Approved as changed (R-600, OD-MCP1). The result of `anima_device_metrics` must have
  a fixed form that a client can draw as a line chart with no guess: a member `shape` with the version of the
  form (first `1`); for each series, `kind`, `label`, the GPU index when there is one, `unit`, and the highest
  value with its time (MCP-041); and, with `detail`, the points in the order of time, each with `at`, `value` (the
  average), `min` and `max`. MCP-041 and MCP-056 are built together, so that the form changes once. With
  `detail`, a series has at most 60 points. When it has more, neighbouring buckets are merged, not skipped: the
  average of their values, the least minimum, the greatest maximum and the time of the first; the newest bucket
  is always kept, and `downsampled: true` and `pointCount` say so. Today the tool keeps each n-th point
  (`crates/anima-cli/src/mcp/tools/devices/metrics.rs:38,101`), so a peak and the newest bucket can be lost.
  `anima` gives each `MetricKind` one unit of a closed list: `percent`, `bytes`, `bytesPerSecond`, `seconds`,
  `celsius`, `watts`, and `none` for the load. This table is new code in `anima`; today only the graphical
  client has one (`apps/client/src/lib/metrics/overview-charts.ts`). A kind that this `anima` does not know has
  `unit: null`, and a test fails when a `MetricKind` of the schema of the command line has no unit. The
  description of each `MetricKind` in K1 states its unit, the network in bytes for each second; this is a change
  of the text of K1 only, and R-600 is its ruling (CON-001). The output schema of the tool declares
  `shape` and the members of a series and of a point (MCP-009). The points stay in the order of time (the hub
  sorts them, `crates/hub/src/fleet/metrics/store/chart.rs:37`), and a test holds it. A change of the form raises
  `shape`. `anima device metrics --json` keeps the field names of K1 (CMD-020) and does not get `shape` or
  `unit`. Source: Pulse `internal/ai/tools/tools_metrics.go:804-835` and
  `internal/ai/tools/storage_metrics_history.go:66-77` at `rcourtman/Pulse@e6d4b3a` (MIT, port with the notice:
  the merge of buckets that keeps the newest, and `unit` and `downsampled` in the result); Netdata
  `src/web/mcp/mcp-tools-query-metrics.c:179-217` at `netdata/netdata@8939dfd3` (GPL-3.0, idea only: a reduction
  to the points asked for by the average, the minimum or the maximum).

Evidence. Today the tool gives, for each series, the last, lowest and highest value and the count
of points, and with `detail` at most 60 points
(`crates/anima-cli/src/mcp/tools/devices/metrics.rs:40-55`, `summary()` at lines 80-104). It reads
the fields `kind`, `label`, `gpuIndex` and `points { at value min max }`
(`crates/anima-cli/src/devices/metrics.graphql`). It gives no unit and no version of the form, so a
client must know each kind to draw an axis. The drawing of such a chart in a thread of Code is a
subject for [agent-threads.md](../proposals/agent-threads.md), not for this plan. Source: Claude
Code draws charts from a tool result in a part that is not open source (its licence says "All
rights reserved"). This is an idea only: no code and no form is copied from it.

### 15.2 Reserved names (proposed, not built)

- `anima device troubleshoot <device>` and the read tool `anima_device_troubleshoot`: the connection
  troubleshooter, RA-056 to RA-059 of the design specification (approved as changed,
  R-656, OD-66; not built). The tool gives hop 4 only from the last check or session
  of the device: it opens no connection to the service (MCP-006) and accepts no host key (MCP-005).
  The command runs a live hop 4 only with a login token, and the hub refuses a live hop 4 to an API
  key (RA-059).
- `anima device stay-awake <device> [never|mains|always]` and the change tool
  `anima_stay_awake_set`: the setting of AWK-010 of the design specification (R-485, OD-61). The state of
  the hold is in `anima device get` and in `anima_device_get` (AWK-013).

### 15.3 A command line that is older than its hub

- **CMD-042.** `anima` below the lowest client version that the hub gives (ROL-061 of
  [daemon-and-hub-update-plan.md](daemon-and-hub-update-plan.md)) must print one line with the
  lowest version and the way to update, and must not send the command. With `--json`, that line is
  the message of the error of CMD-022. The desktop application shows the same state as UPD-015 of
  the [design specification](../spec/design-spec.md) Section 3.9. `anima` reads the lowest version from the field of
  ROL-061 at its first call to the hub in a run, before it sends the command. CMD-042 waits for ROL-061 and for the
  ruling on the change of K1 that ROL-061 needs (CON-001). (Approved as changed: R-604, OD-68 of the design
  specification.)

### 15.4 Open decisions

| Id | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-MCP1 | Does `anima_device_metrics` get the fixed form of MCP-056 (`shape`, `unit`, the points in the order of time)? | Yes. It is a change of the MCP tool only, with no change of K1 and of the command line, and an agent or a client can then draw the series with no table of kinds. | Decided (R-600, operator, 2026-12-02: "D"): yes, as changed. The points keep `min` and `max`; `shape` 1 carries the peak of MCP-041, and MCP-041 and MCP-056 are built together; the 60 points are made by a merge of buckets that keeps the newest, with `downsampled` and `pointCount`; `anima` maps each kind to a unit of a closed list, with `unit: null` for a kind it does not know and a test, and K1 states the unit of each kind (a change of text, CON-001); the output schema declares the form (MCP-009); a test holds the order of time. The row said that the command line takes the unit from the kind: that table is new code. |

## 16. From the remote access sweep (2026-11-28; not approved)

The remote access sweep of 2026-11-28 read 19 tools in their source and 9 closed products in their documents (the note "Ideas from Remote Access" of the business vault; checked against `origin/dev` at `3ff9f95ba`). Each requirement in this section is Not approved. The order of the build is CMD-030: the hub API, then the command, then the MCP tool.

Not in this section: `anima ssh-config` with a ProxyCommand through the hub, so that the plain `ssh`, `scp` and `rsync` work (idea 11 of the note). The hub holds the credential and checks the host key (INT-003), so that needs a new model of sign-in, a ruling and the security review. Section 19 has it now.

- **CMD-043.** Approved (R-529, OD-CMD7); its task waits for the build of RA-067, which R-644 (OD-73, 2026-12-02) approves as changed. Session quality on the command line. `anima sessions list` must show the numbers of RA-067 (design specification) for each live session, and `anima sessions list --watch --json` must stream them. When a session ends, the hub keeps one summary: the length, the end reason and the mean of each number, with no content (RA-008). Source: apache/guacamole-server@bb1ba8e `src/libguac/user-handlers.c:120-150` (Apache-2.0, idea: the processing lag). Idea 28.
- **MCP-057.** Approved (R-529, OD-CMD7); its task waits for the build of RA-067, which R-644 (OD-73, 2026-12-02) approves as changed. The MCP tool that lists the sessions must also return the numbers of CMD-043. It stays a read tool, so MCP-006 holds. Today: the MCP session tools are List and End only (`crates/anima-cli/src/mcp/tools/sessions.rs:45`). Idea 28.
- **CMD-044.** Approved as changed (R-501, OD-CMD8). Wait for a device. `anima device watch --device <device> --until up --timeout <seconds>` must read the status once and then follow its changes. It must end with exit code 0 when the device is Up, with the codes 1 to 7 of CMD-021 for what they mean, and with 124 at the timeout. `anima ssh` gets no `--wait`: after a wake it keeps the wait of the hub (K4 Section 1), and after a restart with no Wake-on-LAN the wait runs first and then `anima ssh`. The wait stays in the command line; no MCP tool waits (MCP-006). Today: `device watch` streams and never ends by itself (`crates/anima-cli/src/devices/watch/status.rs`). Source: cloudflare/cloudflared@ead8b81 (Apache-2.0, idea: `cloudflared tunnel ready` gives an exit code for readiness only). Idea 34.
- **MCP-058.** Approved as changed (R-515, OD-CMD9). A server with no valid sign-in. When `anima mcp` starts with no token, or with a token that the hub refuses at `me`, it must serve one tool that returns only a text: why the other tools are missing, and the command that signs in (`anima auth login`). The same text goes in `instructions`. The server declares `tools.listChanged`. Each call of that tool reads the sign-in again; once `me` passes, the server selects the real tools as at a start (MCP-003, MCP-024) and sends `notifications/tools/list_changed`, so no restart is needed. With `ANIMA_TOKEN` set, the text says to set a new one and restart. No tool signs in or takes a secret, so MCP-005 and MCP-006 hold. Today: `anima mcp` exits with code 4 before any MCP output (`crates/anima-cli/src/mcp.rs:91-92`), and declares the tools capability without `listChanged` (`crates/anima-cli/src/mcp/server.rs:182`). Source: rockdesk-io/rockdesk-skill@fe29fb3 `mcp/npm/bin/rockdesk-mcp.js:197-227, 275, 285-293` (MIT, port the pattern with the notice; its installer is not taken; vault note "Ideas from RockDesk"). Which MCP clients load the tools again on the notice is not verified. Idea 39.
- **CMD-045.** Approved as changed (R-490, OD-CMD10). Ask a person. `anima ask "<question>"` makes a request of the thread it runs in, through the runner, with Allow and Deny; the clients of the thread show it, the phone among them (R-429). The question is marked as text of an agent, and the push holds fixed words only (R-525). The command waits, then ends with exit code 0 for Allow, with a code of the block of CMD-021 for Deny and for a thread that ends before an answer, and with 124 at the timeout (R-535). Outside a thread it refuses with a sentence that says why. Only a person answers (THR-031; R-315 refuses an answer from a process of an agent), so MCP-005 holds. It runs no command on a device. It must use the approval path of agent threads (R-429) and not make a second one. Source: the command `rds ask` of RockDesk (proprietary; idea only; vault idea rockdesk-09).

### 16.1 Open decisions

| Id | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-CMD7 | Do you approve CMD-043 and MCP-057 (session quality on the command line and in the MCP list of sessions)? From the remote access sweep of 2026-11-28. | Yes, after RA-067 of the design specification. An agent can then tell a slow link from a device that does not answer. | Decided (R-529, operator, 2026-11-29: "A"): both as written; the tasks wait for RA-067 (OD-73). |
| OD-CMD8 | Do you approve CMD-044 (wait for a device, and connect when it is Up)? From the remote access sweep of 2026-11-28. | Yes. An agent needs a wait that ends, for example after Wake-on-LAN. | Decided (R-501, operator, 2026-11-29: "B"): `anima device watch --device <device> --until up --timeout <seconds>`, with 124 at the timeout; no `--wait` on `anima ssh`. |
| OD-CMD9 | Do you approve MCP-058 (one tool that explains a missing sign-in)? From the remote access sweep of 2026-11-28. | Yes. The agent can then tell the person what to do, in place of a server that stopped. | Decided (R-515, operator, 2026-11-29: "B"): also a token the hub refuses at the start, the same text in `instructions`, and the real tools loaded after the sign-in with no restart. |
| OD-CMD10 | Do you approve CMD-045 (`anima ask`: a yes or a no from a person)? From the remote access sweep of 2026-11-28. | Yes, on the approval path of agent threads only. | Decided (R-490, operator, 2026-11-29: "b"): a request of the thread it runs in, with the exit codes of a wait (0, a code of the block for Deny, 124 at the timeout); it refuses outside a thread. |

## 17. From the operating systems sweep (2026-11-29; not approved)

- **MCP-059.** Approved as changed (R-637, OD-CMD11). One table of rules for the roots of the hub. The hub keeps one table with a row for each root field of K1 and of the TH30 additions (`contracts/agent-threads.graphql`). Each row states which token kinds may select the root (login, browser, command line, API key, builder, signed out); for a mutation, its tier of R-565 (`none`, `confirm` or `name`); its operation name for MCP-044; and whether its resolver checks the token or an argument again, as `requestDeviceOsUpdate` checks the token with `person_only` (`crates/hub/src/fleet/os_updates/graphql.rs:54`). `kind_roots`, `SIGNED_OUT_MUTATIONS` and `BUILDER_FIELDS` (`crates/hub/src/fleet/access/guard.rs:28-33, 227-233, 273-285`) read the table, and an API key gets an allow list from it in place of `API_KEY_REFUSED_ROOTS` (`guard/refused.rs:33`); the hand-written copy of D-23 (`tests/key_roots/d_23.rs`) stays as a second list of the closed roots. A hub test fails when a root of K1 has no row or a row names no root. A test of `anima` derives the roots of each MCP tool from its GraphQL documents, as the test of CMD-031 does (`crates/anima-cli/tests/it/coverage.rs:128-160`), and fails when a tool that is not `Access::Login` calls a root that is closed to an API key, when a `Login` tool calls only open roots, or when a result of a tool has a key outside its declared output fields (`crates/anima-cli/src/mcp/definition.rs:60-70`). There is no allow list for each entry point: the hub cannot tell MCP from the web or a script, and the hub token is the limit (MCP-003); the local states of MCP-002 stay a second limit. The routes of the daemon and of the builder keep their own rules (K8, K10). No field of K1 changes, because the table is hub code; if the rule moves into the descriptions of K1, that needs one ruling of CON-001. One task builds the table with the tier table of R-565, before the operation list of MCP-044, so that both take their names from the same rows. Until then, `createIssue`, `addIssueComment` and `setIssueOpen`, which K1 marks closed to API keys with temporary words (`contracts/schema.graphql:4880-4881`) and which have only the guard `Authenticated` (`crates/hub/src/work/projects/issues/changes.rs:41, 59, 86`), get the words of D-23 and go on the refused list. Today two tests tie the refused list to K1 (`crates/hub/src/fleet/access/tests/key_roots.rs`): each refused name is a root, and each root whose description says "Login or browser token only" or "never an API key" is listed; a new root whose description says nothing is open to an API key with no failure. Each of about 151 MCP tools has `Access::Read`, `Write` or `Login` set by hand (`crates/anima-cli/src/mcp/catalogue.rs:30-40`), and no test ties a mark to the roots that the tool calls. Source: Talos Linux `siderolabs/talos@06f8d78a3:internal/app/machined/pkg/system/services/machined.go:39` and `machined_test.go:37-60` (MPL-2.0, idea; a test in both directions); Fleet `fleetdm/fleet@99425786:server/fleetmcp/routes.go:20-25` and `routes_test.go:29-71` (MIT, port with the notice; each MCP tool mapped to the routes that it may call); Unraid `unraid/api@023a3ca:api/eslint/require-graphql-authorization.mjs:1-96` (GPL-2.0-or-later, idea); TrueNAS `truenas/middleware@19d6571:tests/unit/test_role_manager.py:109-117` (LGPL-3.0, idea). Not verified: the counts of roots and tools; that an API key with write scope can call `createIssue` (read, not run); whether a tool marked `Write` calls a refused root; whether a result of a tool has a key outside its schema; the lines of Fleet and Unraid. Operating systems sweep, idea 32.

### 17.1 Open decisions

| ID | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-CMD11 | Do you approve MCP-059 (one role table for each hub method and MCP tool, with a test that fails when a rule is missing)? From the operating systems sweep of 2026-11-29. | Yes. Today a new root field of the API-key rule is permitted by default; a test that fails closes that gap before more tools come. | Decided (R-637, operator, 2026-12-02: "D"): yes, as changed. One table of the roots of K1 in the hub that also holds the tier of R-565, the operation name of MCP-044 and a mark for a root whose resolver checks an argument again; an allow list for API keys from it; a hub test in both directions; an `anima` test that ties the mark of each MCP tool to the roots that it calls and its result to its output fields; no allow list for each entry point (MCP-003); the three issue roots closed until the table exists. |

## 18. Durable MCP remote jobs (operator approved, 2026-12-02)

This work serves priority row 4.3. The operator explicitly approved automatic durable remote
execution, in a separate task branch, integrated with MI7 without changing its claim or work.
The implementation records the narrow exception to MCP-006 and its contract before code.
The owner of command execution remains [routed-command-lines.md](../proposals/routed-command-lines.md).
Interactive attach and tasks TH121 to TH128 are not this task.

| Task | Work | State | Evidence |
| --- | --- | --- | --- |
| MRJ1 | Durable non-interactive remote jobs: remote supervision, stable idempotent identity, host/cwd/commit and PID/start identity, bounded recoverable output, atomic final status, unknown without completion, status/output and explicit cancellation. Keep authorization, secret and trust rules. Build hub API, command, then MCP (CMD-030). | Not started | Operator implementation approval, 2026-12-02. Separate branch from `origin/dev`; integrate with `fix/mcp-linux-auth`, without changing MI7. |

## 19. Each device in the SSH programs of the person (19.2 approved, 19.2.1 not approved)

Source: the operator, 2026-12-31 (R-1002). This section owns the function that REP-025 of
[machine-profiles.md](../proposals/machine-profiles.md) named. It takes the subject that Section 16 left out.

The goal: a person signs in to Anima.ing one time, and each device is then a machine in each program that uses SSH.
Examples are Claude Code, Codex, Herdr, T3 Code, Zed, VS Code, `scp` and `rsync`. The person needs a hub and the
command `anima`. The person does not need the graphical client.

### 19.1 How it works

The SSH configuration of the person gets one entry for each device. The entry starts `anima` as its `ProxyCommand`.
`anima` speaks SSH to the program on the same computer, and it carries the session through the hub with the sign-in
of the person, as `anima ssh` does. This part is the bridge. The hub keeps the credential of the device and compares
the host key of the device (K4 Section 8.3). Thus the bridge needs no new key and no change on the device.

### 19.2 Requirements (approved, R-1001)

- **CMD-046.** On by default. A sign-in with `anima auth login` or in the desktop application must write the entries,
  with no question. It must say one time how many devices it added, and give the command that turns the function off.
  `anima ssh-config off` must remove each entry and must stay in force after the next sign-in. A sign-out must remove
  the entries. A sign-in with an API key must write no entry (INT-003).
- **CMD-047.** The file of the person stays correct. `anima` must change only its own marked block in `~/.ssh/config`.
  The block must be at the start of the file and must end with `Match all`, so that the lines after it keep their
  meaning. The write must be atomic and must keep the mode, the owner and a symbolic link. If the file is read-only,
  `anima` must change nothing and must print the lines to add. If `ssh -G` refuses the new file, `anima` must put the
  old file back.
- **CMD-048.** Names. Each entry must have a concrete name, because some programs ignore a pattern. The name is the name
  of the device in small letters, digits and hyphens. It must have no dot, so that it cannot hide a host of the internet.
  If the person has an entry with that name, or two devices give the same name, the name must be `anima-<name>`, with a
  number if necessary. After a new name of a device, the old name must continue to work until the device is deleted,
  because other programs save it.
- **CMD-049.** No question at a connection. The bridge must give its own host key, made on this computer, and the block
  must name a file of known hosts that `anima` owns. The program must see no question about a host key, a password or a
  passphrase. If the hub has no accepted host key or no credential for a device, the block must leave the device out, and
  `anima ssh-config status` must say why.
- **CMD-050.** What the bridge must carry: a terminal, a command with its exit status and separate standard error, SFTP,
  many channels at the same time in one connection, and a forward from the program to a port on the loopback address of
  the device. The programs in 19.3 start a server on the device and connect to it, so a terminal alone is not
  sufficient. The bridge must refuse the forward of an agent, of X11, of a remote port and to an address that is not
  loopback. It must carry a command with a terminal, which K4 does not have. One connection of a program must count as one session (RA-036), with one audit entry for its start and one
  for each command (R-936).
- **CMD-051.** A failure must be clear and quick. The bridge must never wait for input. It must write one line to standard
  error with the cause and the next step, for example "The sign-in ended. Run: anima auth login". It must use the wake of
  the hub for a device that sleeps. It must keep an idle connection alive.
- **CMD-065.** Speed. The bridge must keep one session of the hub open for each connection of a program, and must open each
  channel in it. When the two devices can reach each other, the bridge must use the direct path of DRS-012. A command in a
  connection that is open must add at most one trip to the device. SC0 measured 4 s for each command without this, and 25 s
  for Herdr to look at a device ([sc0-bridge.md](../research/ssh-programs/sc0-bridge.md)).
- **CMD-052.** The list stays current with no action. A new device must appear, and a deleted device must go, in at most
  5 minutes while the computer is awake (OD-CMD13). `anima` must write the files only if the content changed.
- **CMD-053.** A program with its own list. For Claude Code, `anima` must add each device to `sshConfigs` in
  `~/.claude/settings.json`, with the name "<device> (Anima)". It must do this only if that folder exists. It must
  change only entries with its own identifiers. If the file is not correct JSON, it must change nothing and say so. A
  program that reads the SSH configuration must get no code of its own.
- **CMD-054.** `anima ssh-config status`, `on`, `off`, and `check [DEVICE]`. `check` must connect with the `ssh` of the
  computer, as the other programs do. It must test the terminal, a command, SFTP and a forward, and must show the time to
  the first answer. It must say if `claude`, `codex` and `herdr` are on the `PATH` of the login shell of the device.
- **MCP-062.** The read tool `anima_ssh_config_status` and the change tool `anima_ssh_config_set` (on or off). They return
  no secret and open no session (MCP-005, MCP-006). The change tool must also
  show and hide many devices (CMD-062). `anima_cloud_server_create` and the reads of a device must give the
  SSH name when there is one, so that an agent can tell the person which machine to select.

### 19.2.1 From a new device to a session in four steps (R-1000; the text of the requirements is not approved)

The person does four things for a new device:

1. Paste one command on the device. The person copies it from Anima.ing.
2. Approve one time, with the password of an administrator of that device.
3. Sign in to Codex or Claude Code on the device. This is necessary one time for each device.
4. Select the device in the program.

After that, only step 4 is necessary. The count before this plan is 12: five to join and to open SSH in Anima.ing, four to
set up SSH for a different program, and three to install, sign in and select. It is a count from the code and the
documents, not a measured run.

- **CMD-055.** The join must need no step of the person other than steps 1 and 2. It must end with one line that says that
  the device is ready, and with the command of step 3 for each tool that it installed. A second run must continue after
  a failed step and must not make a second device.
- **CMD-056.** The join must turn on SSH as HM-T41 does (R-449), with one approval of the administrator for all its work.
  The command must say before the approval that it opens SSH. `--no-ssh` must leave SSH off. If the device has an SSH
  server that works, the join must use it and must not change its configuration.
- **CMD-057.** The join must set up the sign-in of the hub, so that the person saves no login. The hub must make a new key
  pair for this device only. The private key must stay in the hub (SEC-003) and must be bound to this device (SEC-011).
  The join must add only the public key to the user that ran the command, with a mark, and with no permission to forward an
  agent or X11. The removal of Anima.ing from the device must remove that line.
- **CMD-058.** The join must vouch for the host key. It sends the public host key of the device through the link together
  with its one-time claim. The hub must accept the key only with a valid claim and only for the device of that claim.
  It must write an audit entry with the fingerprint and the words "accepted by the join". At the first connection, a
  different key must stop the connection (SEC-007). After the join, a new host key must need a person, as today. The
  daemon, an API key and an MCP tool must never accept a host key (MET-046, MCP-005).
- **CMD-059.** The join must install the coding tools that the person selected when they made the command. Codex and Claude
  Code are selected at first. It must use the installer that the vendor publishes, as the user and not as root. A tool
  that is on the device must stay as it is. A failed tool must not stop the join. Anima.ing must never copy the sign-in
  of a tool from one computer to a different one.
- **CMD-060.** A server that Anima.ing makes in the cloud (CVM-030) must do steps 1 and 2 at its first start. The person then
  does only steps 3 and 4.

**Many devices at one time.** The operator asked for this on 2026-12-31: "should be able to mass pick of slecet multiple
devices as well". The text of these requirements is not approved.

- **CMD-061.** Set up many devices that Anima.ing has already. The person selects devices with the bulk selection of DEV-033,
  or with `anima ssh-config setup --ids ... --count N`, `--tag <tag>` or `--all`. One confirmation starts the work for all
  of them. For each device, Anima.ing must install the selected coding tools through the SSH session that it can already
  open, with no visit to the device. A device whose SSH is off, or whose host key is not accepted, must stay unchanged, and
  its line must give the command of step 1. The result must have one line for each device: ready, needs a step, or failed
  with the cause. A failure must not stop the other devices, and a second run must do only what is missing. This is a bulk
  action that runs a command on a device, which DEV-034 leaves out, so SC8 needs its own security review.
- **CMD-062.** Select which devices the programs show. All devices that can open SSH are shown at first (CMD-046). The person
  can show or hide many devices in one action: `anima ssh-config show` and `hide`, with the selectors of CMD-061. A hidden
  device must stay hidden after a new sign-in. The choice is for the person, so that each of their computers has it.
- **CMD-063.** Join many new devices. The person gives a number and a template for the names, and gets the pack of LNK-016:
  one command for each device, in one list to copy or in one file with the mode 0600. Each code must work for one device
  only. The coding tools and the tags must apply to the whole pack. The list must show which devices joined.
- **CMD-064.** The sign-in of step 3 stays one for each device and tool. After CMD-061 or CMD-063, Anima.ing must show one list
  of the devices that need it, and must open the sign-in of the next device when one ends.

A program selects the machine of a session itself. Codex and Claude Code show one selection for each session, and Anima.ing
cannot change that. One prompt for many devices is a function of the Code page, not of this section.

The one-line installation is Section 8.1 of [hosted-mode.md](../proposals/hosted-mode.md) (HM-T33), its short form is HM-T70
and the setup of SSH is HM-T41. These requirements extend that work and must not make a second installer. When SC6 is
built, SEC-006 of the design specification and Section 6 of K4 get the exception of CMD-058 (CON-001).

### 19.3 The programs (documents read on 2026-12-31; none is tested with Anima.ing)

| Program | How it finds a machine | What the person does |
| --- | --- | --- |
| Codex | Concrete names in `~/.ssh/config` | Selects it. `codex` must be on the device, with a sign-in |
| Claude Code | `sshConfigs`; it also accepts an SSH name | Selects it. The application installs its part on the device |
| Herdr | A name of the SSH configuration | `herdr --remote <name>` |
| T3 Code | The `ssh` of the computer (from a guide of a different vendor) | Adds an SSH environment with the name |
| Zed, VS Code | The SSH configuration | Selects the name |
| Cursor | Its own SSH extension, with reported defects | Selects the name |

Not in this section: the cloud environments of Codex, which run only at OpenAI, and the self-hosted environments of
Claude Code, which need a Team or Enterprise account and a key that an administrator makes.

### 19.4 Security

A program that runs as the person can already use `anima ssh` (R-936). The entries make this easier to find, and
CMD-050 adds the forward to a loopback port, which can reach a service that has no password. A security review of the
bridge and of the forward is necessary before SC2 merges. The entries never turn on SSH on a device. Only the join does,
with the approval of an administrator on that device (CMD-056). The bridge listens on no port.

The join gives the hub a way into the device and vouches for its host key. The risk: if a person changed the device or the
command before it ran, Anima.ing trusts that device with no question. The operator accepted this risk
(R-1000). The limits are the one-time claim, the audit entry and SEC-007 for each later change. A security
review of CMD-056 to CMD-059 is necessary before SC5 or SC6 merges.

### 19.5 Open decisions

| ID | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-CMD12 | How does the program sign in to the device? (A) The bridge of 19.1. (B) A raw path through the hub, with a short-lived certificate for the computer of the person, as an extension of RA-077. | (A). It works with each credential that the hub has and needs no change on the device. Weakness: Anima.ing must carry each SSH function that the programs use, and the hub can read the session, as it can today for `anima ssh`. (B) keeps the session closed to the hub, but each device must first trust the key of the hub, and RA-077 is not built. | Decided (R-1001, operator, 2026-12-31): (A), as recommended. |
| OD-CMD14 | How does the command of step 1 get its one-time code? LNK-008 and Section 8.1 of hosted-mode.md keep the code out of command lines and out of the history of the shell. (A) The command that a person copies from Anima.ing holds the code and gives it to the script on standard input. (B) The command holds no code, and the person approves the device on a phone (HM-T70). | (A) when the person copies the command from Anima.ing, and (B) for the public command. (A) gives four steps and (B) gives five. The code of (A) works one time and for 15 minutes, and it is not in the list of processes. Weakness: it is in the history of the shell and in the clipboard. A person who sees it before it is used can join a different computer with the name of this device. | Open |
| OD-CMD15 | Must the bridge carry the forward from a port of the device to the computer of the person (`ssh -R`)? Codex opens one for its desktop tools, and CMD-050 refuses it. (A) Refuse it. (B) Permit it only to a loopback port of the computer. | (A). The graphical program of Codex connects and completes a task without it (SC0). Its desktop tools are not tested. With (B), a program on the device can reach that port of the computer. | Open |
| OD-CMD13 | What keeps the list current when no Anima.ing program is open? (A) A small timer of the person (a `LaunchAgent` or a systemd user timer). (B) Only a run of `anima` and the open application. | (A). With (B), a new device is not in the list of a different program until the person runs `anima`. Weakness: one more background unit. | Open |

### 19.6 Tasks

| Task | Work | State | Evidence |
| --- | --- | --- | --- |
| SC0 | A test with a real device and a prototype of the bridge that does not merge: Codex, Claude Code, Herdr and T3 Code. Record which channels each uses, how many connections it opens, if it accepts `ProxyCommand` and `Include`, and the time to the first answer against plain `ssh`. | In progress | [sc0-bridge.md](../research/ssh-programs/sc0-bridge.md): the bridge works with no change of the hub, Herdr works completely, and the graphical program of Codex completed a task (operator, 2026-12-31). Those of Claude Code and T3 Code are not run; the operator left them for later |
| SC1 | The hub and K4: many channels, SFTP and the loopback forward in one session (CMD-050, CON-001) | Not started | Agent: 19.2 is approved (R-1001). SC0 has the results that this task needs |
| SC2 | The bridge in `anima` (CMD-049 to CMD-051, CMD-065), with the security review of 19.4 | Not started | Waits for SC1. The direct path of CMD-065 waits for DRS-T7 of [direct-sessions-plan.md](direct-sessions-plan.md) |
| SC3 | The files, the names, the default and the commands (CMD-046 to CMD-048, CMD-052 to CMD-054) | Not started | Waits for SC2 and OD-CMD13 |
| SC4 | The MCP tools (MCP-062), then the switch and the notice in the desktop application | Not started | Waits for SC3 |
| SC5 | The join opens SSH and sets up the key of the hub, with one approval (CMD-055 to CMD-057), with the security review of 19.4 | Not started | Waits for HM-T70, OD-CMD14 and the approval of 19.2.1 |
| SC6 | The join vouches for the host key: the hub, K4 and SEC-006 (CMD-058, CON-001), with the security review of 19.4 | Not started | Waits for SC5 |
| SC7 | The coding tools in the join and the servers in the cloud (CMD-059, CMD-060) | Not started | Waits for SC6 |
| SC8 | Many devices: the setup, the choice of what the programs show, the pack and the list of sign-ins (CMD-061 to CMD-064) | Not started | Waits for SC7, the build of DEV-033 and LNK-016 |

The function is complete when a person does the four steps of 19.2.1 on a new device and gets a session in the program, with
no other step and no question. SC3 and SC7 add this as a human check for each program in 19.3, with a count of the steps.
