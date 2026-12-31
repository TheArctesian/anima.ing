# Security Findings

| Item | Value |
| --- | --- |
| Document | The list of security findings and the state of each |
| Date | 2026-11-16 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Kind | Record. It adds no requirement (PLN-010). |

This document lists each security weakness that a person or an agent found in Anima.ing. It is
not a GitHub issue list. A requirement that corrects a finding goes in the plan or the proposal
that owns the area.

## How to use this list

- Each entry has an identifier `SF-nnn`. Do not use an identifier again. `SEC-nnn` identifiers
  are requirements of the design specification. Do not use them here.
- An entry gives: what the weakness is, where it is (files), the effect and who can cause it,
  the mitigation that is present now, the state, and a link to its commit or its human test
  (`HT-nnn` in [need-human-testing.md](need-human-testing.md)).
- The states are Open, Accepted and Corrected:
  - Open: the weakness is present, or a correction is built but a person did not test it.
  - Accepted: the operator accepts the weakness as it is. The entry gives the reason.
  - Corrected: the correction is merged and its tests and its human test passed.
- Only the operator sets an entry to Accepted or Corrected. If the operator tells an agent the
  decision, the agent writes it in the entry with the date.
- When a correction is built, write "built" and the commit. Do not write "corrected" until the
  operator closes the entry (`AGENTS.md`, section "Human testing").
- Do not delete an entry. Move a closed entry to "Closed" at the end of this document.

## Open

| Entry | Subject | Area | State |
| --- | --- | --- | --- |
| SF-001 | "This machine" can show and probe the address of another overlay network | Desktop app | Open |
| SF-002 | The web view chooses the login server that the desktop shell trusts | Desktop app | Open |
| SF-003 | The hub selects the code that runs on a machine | Work route (contract K10, not built) | Open |
| SF-004 | A job can take the daemon token through the port of the link | Work route (contract K10, not built) | Open |
| SF-005 | A machine keeps a job after its lease ended | Work route (contract K10, not built) | Open |
| SF-006 | Each enrolled device can get the secrets of a project | Work route (contract K10, not built) | Open |
| SF-007 | The switch at the machine depended on the hub | Work route (contract K10, not built) | Open |
| SF-008 | A registration of a runner stays after its item | Work route (contract K10, not built) | Open |
| SF-009 | A project secret did not depend on the code that runs | Work route (contract K10, not built) | Open |
| SF-010 | The log of a job carries text to the client and to an AI agent | Work route (contract K10, not built) | Open |
| SF-011 | A device can hold the queue | Work route (contract K10, not built) | Open |
| SF-012 | The log of the machine could not check the hub | Work route (contract K10, not built) | Open |
| SF-014 | The hub can name an old runner program | Work route (contract K10, not built) | Open |
| SF-015 | The profile `contained` is a list of refused things, and many keys of Compose that are not in it give the rights of the machine | Container work types (proposed text for contract K10, not built) | Open |
| SF-016 | A bind path below the folder of the application passes the rule with a symbolic link, and a container can write the Compose file that the daemon will start | Container work types (proposed text for contract K10, not built) | Open |
| SF-017 | The check and the start do not read the same input | Container work types (proposed text for contract K10, not built) | Open |
| SF-018 | The right to use Docker makes the user of the daemon an administrator of the machine, and the profile is a restraint of the same program | Container work types (proposed text for contract K10, not built) | Open |
| SF-019 | `adopted_apply` takes the path of the file from labels that each user of Docker can write, and runs it with no profile | Container work types (proposed text for contract K10, not built) | Open |
| SF-020 | `container_action` works on each container of the machine, so the adopted list does not limit it, and an API key can stop the things that the daemon and the hub need | Container work types (proposed text for contract K10, not built) | Open |
| SF-021 | `docker_prune` and `application_remove` let an API key delete each container of the machine, and the rule for volumes is only in the hub | Container work types (proposed text for contract K10, not built) | Open |
| SF-022 | `container_follow` gives the hub the log of each container of the machine | Container work types (proposed text for contract K10, not built) | Open |
| SF-023 | The check of the hub reads the files and the addresses of the hub | Container work types (proposed text for contract K10, not built) | Open |
| SF-024 | The reader opens files outside the folder before a rule refuses them, and the text does not say what the log of an `application_apply` holds | Container work types (proposed text for contract K10, not built) | Open |
| SF-025 | `application_back` starts a file that the profile of today did not check, and the text does not say how it sets the images | Container work types (proposed text for contract K10, not built) | Open |
| SF-026 | The environment file breaks three rules of Section 8, and the device list of SF-006 does not protect it | Container work types (proposed text for contract K10, not built) | Open |
| SF-027 | A published port and the network of a container are permitted with no rule | Container work types (proposed text for contract K10, not built) | Open |
| SF-028 | The project name is the first 12 characters of a UUID, and the form of the UUID has no rule | Container work types (proposed text for contract K10, not built) | Open |
| SF-029 | The limits of an item do not apply to the containers that it starts, and one item holds the one slot of the machine | Container work types (proposed text for contract K10, not built) | Open |
| SF-030 | To set the switch off, or the profile back to `contained`, does not change what runs | Container work types (proposed text for contract K10, not built) | Open |
| SF-031 | An image is named by a tag, and a file can start each image that the machine has or can pull | Container work types (proposed text for contract K10, not built) | Open |
| SF-032 | The log of the machine has no members for the container types | Container work types (proposed text for contract K10, not built) | Open |
| SF-033 | Points that an implementer must guess | Container work types (proposed text for contract K10, not built) | Open |
| SF-034 | Section 4.5: three rules are on the final form, where they cannot apply, and a variable passes the check before the reader | Container work types (proposed text for contract K10, not built) | Open |
| SF-035 | Section 4.1: an administrator program runs `docker` and the Compose plug-in, and no rule says who can write them | Container work types (proposed text for contract K10, not built) | Open |
| SF-036 | Section 4.5: "at any level" with a list of two levels | Container work types (proposed text for contract K10, not built) | Open |
| SF-037 | Section 4.5, top level: `networks` and `volumes` are "no X" lists again | Container work types (proposed text for contract K10, not built) | Open |
| SF-038 | `secrets` and `configs`: three sentences that do not agree | Container work types (proposed text for contract K10, not built) | Open |
| SF-039 | Section 4.2: the binding to the origin and the device has no mechanism; Section 4.1 does not say what the socket gives | Container work types (proposed text for contract K10, not built) | Open |
| SF-040 | Section 4.9: "or the user that owned it at the adoption" | Container work types (proposed text for contract K10, not built) | Open |
| SF-041 | Images: "no login" has no way, and an image that is on the machine can be started | Container work types (proposed text for contract K10, not built) | Open |
| SF-042 | The environment: the prefix rule is a list of refused names | Container work types (proposed text for contract K10, not built) | Open |
| SF-043 | `labels` | Container work types (proposed text for contract K10, not built) | Open |
| SF-044 | Values with no upper limit | Container work types (proposed text for contract K10, not built) | Open |
| SF-045 | Section 4.12, "All containers" on | Container work types (proposed text for contract K10, not built) | Open |
| SF-046 | Section 4.14: "where the table says 'User only', the settings at the machine are the second control" | Container work types (proposed text for contract K10, not built) | Open |
| SF-047 | Contradictions with K10 0.3 that Section 4.3 does not change | Container work types (proposed text for contract K10, not built) | Open |
| SF-048 | Points that an implementer must guess | Container work types (proposed text for contract K10, not built) | Open |
| SF-049 | Section 4.1, how the kind of engine is decided. High on a Mac, Low elsewhere | Container work types (proposed text for contract K10, not built) | Open |
| SF-050 | Section 4.1, engine of a user: the accepted user need not be the owner of the engine. Medium | Container work types (proposed text for contract K10, not built) | Open |
| SF-051 | Section 4.2, "The owner sets the settings off when he moves a machine to a different hub". Medium | Container work types (proposed text for contract K10, not built) | Open |
| SF-052 | Section 4.5 steps 1 and 5, the reader and the writer of YAML have no rules. Medium (not verified) | Container work types (proposed text for contract K10, not built) | Open |
| SF-053 | Section 4.5 step 3, the filling of variables is not fully said. Medium to Low | Container work types (proposed text for contract K10, not built) | Open |
| SF-054 | Section 4.5, `image`: "the characters that a registry permits". Low | Container work types (proposed text for contract K10, not built) | Open |
| SF-055 | Section 4.5, value rules that are missing for permitted keys | Container work types (proposed text for contract K10, not built) | Open |
| SF-056 | Section 4.5, "the lower of the value of the file and its own limit". Medium (not verified) | Container work types (proposed text for contract K10, not built) | Open |
| SF-057 | Section 4.5, `content` of a top-level secret. Low (not verified) | Container work types (proposed text for contract K10, not built) | Open |
| SF-058 | Sections 4.6, 4.7, 4.10: `application_back` checks the final form with a list that refuses a final form. Medium | Container work types (proposed text for contract K10, not built) | Open |
| SF-059 | Section 4.8, "It runs Compose in the recorded folder, as the owner would". Medium | Container work types (proposed text for contract K10, not built) | Open |
| SF-060 | Sections 4.3 and 4.7, the queue. Medium to Low | Container work types (proposed text for contract K10, not built) | Open |
| SF-061 | Section 4.3, contradictions with K10 0.3 that remain. Medium for the first, Low for the others | Container work types (proposed text for contract K10, not built) | Open |
| SF-062 | Section 4.13, what the key gives to a catalogue install. Medium to Low | Container work types (proposed text for contract K10, not built) | Open |
| SF-063 | Sections 4.1, 4.2 and 4.3 (Section 9), sentences that are false on an engine of a user. Low | Container work types (proposed text for contract K10, not built) | Open |
| SF-064 | Section 4.1, the path-write rule and the plug-in. Low (not verified) | Container work types (proposed text for contract K10, not built) | Open |
| SF-065 | Section 4.3, the paragraph of K10 Section 3 does not name each power. Low | Container work types (proposed text for contract K10, not built) | Open |
| SF-066 | The table of actors gave an API key the stop and the restart of an adopted project, which R-234 does not list | Container work types (proposed text for contract K10, not built) | Open |
| SF-067 | The table of actors gave an API key the update of a catalogue application, which R-234 does not list | Container work types (proposed text for contract K10, not built) | Open |
| SF-068 | The text said the risk of R-235 more softly and more narrowly than the ruling | Container work types (proposed text for contract K10, not built) | Open |
| SF-069 | The text said the risk of R-231 without the words "on each machine" | Container work types (proposed text for contract K10, not built) | Open |
| SF-090 | A routed session is a full login of the operator for each agent key, and it defeats each setting at the machine | A command line or a session for an agent (proposal, no code) | Open |
| SF-091 | The isolation that the command line depends on is a proposal: not accepted, not built, not measured on Linux | A command line or a session for an agent (proposal, no code) | Open |
| SF-092 | The option "as the user of the daemon" of OD-RCL2 gives the daemon token and the applications socket | A command line or a session for an agent (proposal, no code) | Open |
| SF-093 | No permission at the hub for a key: each write key gets the function, and the MCP state is not a control | A command line or a session for an agent (proposal, no code) | Open |
| SF-094 | The setting of RCL-006: one switch for two mechanisms, with the weaker protection, and for a session it is not at the machine | A command line or a session for an agent (proposal, no code) | Open |
| SF-095 | A hub that the owner of the machine does not control: the list of R-185 is lost, and RCL-007 names the wrong control | A command line or a session for an agent (proposal, no code) | Open |
| SF-096 | A command shares its isolation with `build` and `runner`: what it leaves can reach a later job that has a secret | A command line or a session for an agent (proposal, no code) | Open |
| SF-097 | The network of a command: the public internet is open, the limits are not measured, and "unless the owner set otherwise" is a setting with no text | A command line or a session for an agent (proposal, no code) | Open |
| SF-098 | Section 8 states as fact two things that the W2 record says are not checked | A command line or a session for an agent (proposal, no code) | Open |
| SF-099 | The text does not say what file system a container command has; the inventory is of the tools of the host | A command line or a session for an agent (proposal, no code) | Open |
| SF-100 | The audit entry: 4 KiB of a command line of up to 1 MiB, a secret that stays one year, and no entry in the log of the machine | A command line or a session for an agent (proposal, no code) | Open |
| SF-101 | The limit of 30 starts does not limit: 30 commands of one hour hold each slot, "caller" has no definition, queued work counts later | A command line or a session for an agent (proposal, no code) | Open |
| SF-102 | The queue: a command starts when the owner sets the switch on later; a refusal takes the machine out of work; two names for one cause | A command line or a session for an agent (proposal, no code) | Open |
| SF-103 | The output of a command instructs the agent that has a shell; a stolen daemon token can take commands and give false results | A command line or a session for an agent (proposal, no code) | Open |
| SF-104 | The working tree: the text says a command has no repository and then gives it one; a private checkout with no secret; source of a private repository can leave | A command line or a session for an agent (proposal, no code) | Open |
| SF-105 | A session needs no tool of Anima to be used by a key; the start command of an SSH session; the idle limit does not bind an agent | A command line or a session for an agent (proposal, no code) | Open |
| SF-106 | A command line removes the click rules that R-196 made absolute (install of Hermes, AXT-021) | A command line or a session for an agent (proposal, no code) | Open |
| SF-107 | A command can run two times or continue with no hub: the lease rules for `command` are not written | A command line or a session for an agent (proposal, no code) | Open |
| SF-108 | The hub selects the kind, and `native` is the weaker isolation; `actor` has the value `hub`; PRO-024 is not named | A command line or a session for an agent (proposal, no code) | Open |
| SF-109 | The arguments are visible on the machine and in the lists of the hub; two daemons on one Mac share one build user | A command line or a session for an agent (proposal, no code) | Open |
| SF-110 | The environment, the search path and the input of the command are not written | A command line or a session for an agent (proposal, no code) | Open |
| SF-111 | The texts that Section 2 missed | A command line or a session for an agent (proposal, no code) | Open |
| SF-112 | The gate of Section 9 is weaker than ROU-014 | A command line or a session for an agent (proposal, no code) | Open |
| SF-113 | "No shell" and "`startSession` stays closed" are true and protect nothing | A command line or a session for an agent (proposal, no code) | Open |
| SF-114 | A kept session on a hub of Anima.ing can be reached only if that hub gets a login, and then it is a shell of the vendor | The agent layer of Anima (proposal, no code) | Open |
| SF-115 | Nothing at the machine proves that a start comes from the operator | The agent layer of Anima (proposal, no code) | Open |
| SF-116 | The interface from the daemon to the unit with no sandbox is not written | The agent layer of Anima (proposal, no code) | Open |
| SF-117 | "No AI agent starts, stops or types into a kept session" has no mechanism | The agent layer of Anima (proposal, no code) | Open |
| SF-118 | "By its name" is a lookup in the search path, and the configuration of a repository runs at the start | The agent layer of Anima (proposal, no code) | Open |
| SF-119 | A setting "that the hub cannot set" is kept by a daemon of the user, so each program of that user can write it | The agent layer of Anima (proposal, no code) | Open |
| SF-120 | A signal does more than change a state: it makes rows, causes a push and sends an alert | The agent layer of Anima (proposal, no code) | Open |
| SF-121 | The signal drops the folder, so the exclusion of a repository is known too late | The agent layer of Anima (proposal, no code) | Open |
| SF-122 | A hub of Anima.ing gets a timeline of the work of a person, joined to the usage counts | The agent layer of Anima (proposal, no code) | Open |
| SF-123 | The installer: one `notify` program of Codex, the path of the entry, a link, the mode of the copy | The agent layer of Anima (proposal, no code) | Open |
| SF-124 | No rule that the hook prints nothing, logs nothing and leaves no crash report | The agent layer of Anima (proposal, no code) | Open |
| SF-125 | The alert gives a third party the name of the machine, the address of the hub and the times of work; it conflicts with NOT-003, NOT-005 and NOT-007 | The agent layer of Anima (proposal, no code) | Open |
| SF-126 | The alphabet of a branch name stops an injection, not a disclosure | The agent layer of Anima (proposal, no code) | Open |
| SF-127 | The signal file has no size limit and no rule for a link, a pipe or a truncation | The agent layer of Anima (proposal, no code) | Open |
| SF-128 | `Notification` is not only "waiting", nothing ends Waiting, and "Unknown, active" is a seventh state | The agent layer of Anima (proposal, no code) | Open |
| SF-129 | The version of a program and "hooks installed" leave the device but are not in the list of fields | The agent layer of Anima (proposal, no code) | Open |
| SF-130 | The gate covers the kept sessions and High findings only | The agent layer of Anima (proposal, no code) | Open |
| SF-131 | A unit of a user ends at logout unless linger is set | The agent layer of Anima (proposal, no code) | Open |
| SF-147 | "Only a person answers an approval" has no mechanism: an agent of the same user reaches the socket, the command and the login token (High) | Agent threads (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR18: "Accept it across any device. If my other desicons are contridicarty to this I want them changed."). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-148 | Settings of the project or the user of the agent program (allow rules, hooks, MCP servers, the policy of Codex) can answer before the approval tool is asked (not verified) (High) | Agent threads (proposal, no code) | Open |
| SF-149 | "Relay without a copy" is a promise of the hub: a hub controller can pull each thread of each device that is online (High) | Agent threads (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR4: "Yes, plain on the hub"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-150 | W7 proves the device to the hub, not the hub to the machine; a prompt of the hub is a command that the hub names, with no isolation (High) | Agent threads (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR12 and OD-THR20: "No, with the guards only"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-151 | The daemon token and the login token of the command line are in reach of an agent of the same user; in stage 3 one poisoned file reaches each machine (High) | Agent threads (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR18: "Accept it across any device."). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-152 | THR-034 names a key of a client that no plan owns, and does not say what is signed (High) | Agent threads (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR5: "Through the hub"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-153 | THR-029 bans only MCP tools; an API key and the `anima` command can read entries (High) | Agent threads (proposal, no code) | Open |
| SF-154 | The main web view is a new reader with open `https:` egress, and later would send prompts and answer approvals; P9 was too kind (High) | Agent threads (proposal; the read side is built on a branch) | Open |
| SF-155 | The switch, the folder list and the mode can be written by the user of the agent; TH33 misread USE-004; nothing stops the hub from sending Full access (Medium) | Agent threads (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR18: "Accept it across any device."). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-156 | The recommendation of OD-THR8 conflicts with MCP-006 and AGL-003; change tools are `allow` by default (Medium) | Agent threads (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-290, OD-THR8: "Yes, within limits"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-157 | The built MCP tool gave the full title, the path of the folder and the branch, with no exclusion (Medium) | Agent threads (proposal; the read side is built on a branch) | Accepted by the operator (2026-11-20, relayed; R-296, OD-THR13: "Yes, cleaned and capped"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-158 | Nobody is named as the holder of the setting of option A of the event log (Medium) | Agent threads (proposal, no code) | Open |
| SF-159 | The long poll of THR-026 is not written against K10 and K8 (Medium) | Agent threads (proposal, no code) | Open |
| SF-160 | The idle stop and the life of a thread have no limits, no containment of child processes, no rule for a restart of the daemon (Medium) | Agent threads (proposal, no code) | Open |
| SF-161 | The `git` of the runner runs hooks and configuration that the agent can write; checkpoints take untracked secrets; worktree names come from the prompt (Medium) | Agent threads (proposal, no code) | Open |
| SF-162 | The label of the source of a prompt and the audit rest on the hub; no log at the machine (Medium) | Agent threads (proposal, no code) | Open |
| SF-163 | The event log is a second copy with no retention, deletion or limit; redaction is best effort (Medium) | Agent threads (proposal, no code) | Open |
| SF-164 | Wider conflicts with BOT-020, BOT-032, BOT-033 and AXT-045: a subscription login driven through a hosted hub (Medium) | Agent threads (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-290, OD-THR3: "No we can use account methods everyone else is doing it"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-165 | Gaps of THR-040: no deny list, the source of `PATH`, `SSH_AUTH_SOCK`, a prompt in the process list (Medium) | Agent threads (proposal, no code) | Open |
| SF-166 | A forged session file shows as a thread, and a resume would load its history; the ID of a Codex row came from the content (Medium) | Agent threads (proposal; the read side is built on a branch) | Open |
| SF-167 | No rule to fail closed for an unknown event, kind of request or version of the program (Medium) | Agent threads (proposal, no code) | Open |
| SF-168 | Limits missing in the code: the summary title, the patch, the whole thread, the line of a glance (Low) | Agent threads (proposal; the read side is built on a branch) | Open |
| SF-169 | The file reader followed a link at the root folders and checked no owner and no hard link (Low) | Agent threads (proposal; the read side is built on a branch) | Open |
| SF-170 | The reader can show what did not happen: the output wrapper of Codex, the rule for typed text, no end of a turn for Claude Code (Low) | Agent threads (proposal; the read side is built on a branch) | Open |
| SF-171 | TH4 was marked built, but the page was not on the branch at the time of the read (Low) | Agent threads (proposal; the read side is built on a branch) | Open |
| SF-172 | Rows of Section 8 that were wrong or too kind (P2, P3, P10, P13), and rows that were missing (Low) | Agent threads (proposal, no code) | Open |
| SF-173 | Open decisions and conflicts that were missing (Low) | Agent threads (proposal, no code) | Open |
| SF-174 | Members about the account and its limits in the streams of the programs conflict with AIS-022 (not verified) (Low) | Agent threads (proposal, no code) | Open |
| SF-180 | A start of a child on a different machine has no signer: no person is at a client, and the rule that a child has no more than its parent is kept only by the hub (High) | Agent threads, version 2 (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR20 and OD-THR35: "Trust the hub, keep the guards"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-181 | A machine of the pool has no person at the machine, so each guard at the machine (the switch, the folder list, the trust question) is set by the pool and the hub (High) | Agent threads, version 2 (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR20 and OD-THR35: "Trust the hub, keep the guards"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-182 | "A device of the account" gives a machine of the pool a path to the devices of the owner, a daemon token that claims work, and a place in "any machine" (High) | Agent threads, version 2 (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-294, OD-THR36: "Yes, like any device"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-183 | "Inside the allowance" cannot be checked at the start: the hours are not known, parallel requests race, no cap on machines or size, no end (High) | Agent threads, version 2 (proposal, no code) | Open |
| SF-184 | The offer of a larger plan can be caused by text that steers an agent and answered by a program; the card rests on figures of the hub (High) | Agent threads, version 2 (proposal, no code) | Open |
| SF-185 | The hard stops for what cannot be undone were named in THR-065 and enforced nowhere; THR-081 itself deletes a disk with no question (High) | Agent threads, version 2 (proposal, no code) | Open |
| SF-186 | Who may ask the pool for a machine was a note in P18, not a requirement; a call from the hub to the pool is against CVM-015 (Medium) | Agent threads, version 2 (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR20 and OD-THR35: "Trust the hub, keep the guards"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-187 | Reports and messages are text that steers, and they go up to the machine that is trusted most; no limit on messages or turns (Medium) | Agent threads, version 2 (proposal, no code) | Open |
| SF-188 | The tools of a tree give content of a thread, against THR-029; briefs and reports go through the hosted hub (Medium) | Agent threads, version 2 (proposal, no code) | Open |
| SF-189 | The binding of the tools to a tree binds the tools only; a child with full access can use the command, the socket or the login token (Medium) | Agent threads, version 2 (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR18: "Accept it across any device."). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-190 | The placement is not written against the routing rules of jobs.md; THR-049 and THR-071 disagree; OD-THR25 changes BOT-032 without saying so (Medium) | Agent threads, version 2 (proposal, no code) | Open |
| SF-191 | Each option of OD-THR28 was against a rule or against THR-079; an API key is a bill beyond the plan (Medium) | Agent threads, version 2 (proposal, no code) | Open |
| SF-192 | The removal rested on the word of the hub; more stays than the disk; the kind of isolation of a machine of the pool was not said (Medium) | Agent threads, version 2 (proposal, no code) | Open |
| SF-193 | Where the settings "ask first" and the limits are kept was not said; the hub or a steered agent could loosen them (Medium) | Agent threads, version 2 (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-292, OD-THR18: "Accept it across any device."). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-194 | The turned OD-THR7 had no condition for a prompt from the hub; the environment of a child on a different machine was not defined (Medium) | Agent threads, version 2 (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-290, OD-THR7: "Your login's environment"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-195 | The one stop of the turned OD-THR21 (trust a folder one time) does not fit a worktree, a fresh clone or a machine with no person (Medium) | Agent threads, version 2 (proposal, no code) | Accepted by the operator (2026-11-20, relayed; R-290, OD-THR21: "Yes, with a notice"). The weakness stays; Section 8.2 of the proposal has the guard that is left |
| SF-196 | Stage 8 disagreed with cloud-machines.md and HMD-073, and Section 11 did not list it (Medium) | Agent threads, version 2 (proposal, no code) | Open. 2026-12-03 (R-630): the text is corrected to form B of HMD-073 and to R-309; left: the allowance in the contract of TH90 and the security read of TH91 |
| SF-197 | The turned text of OD-THR8 was in the wrong table; some rows of Section 8 were stale (Low) | Agent threads, version 2 (proposal, no code) | Open |
| SF-198 | A side chat with a different program or model sends the whole conversation to a second vendor (Low) | Agent threads, version 2 (proposal, no code) | Open |
| SF-199 | A stop by one process group leaves commands alive (High; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-200 | With THR-048 withdrawn, "text is drawn as text" is the only wall between a remote author and a command with full access through the main web view, and it was not named as a guard (High; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-201 | The text did not say what leaves the computer in stage 1b, mixed two switches, and did not say if a title goes with the switch off (High; stage 1b, 2) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-202 | The account methods of Codex had no closed list, the sign-in was not held to the machine, and nothing said if the hub gets the account, the plan and the limits (High; stage 1b, 3) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-203 | Sentences that bind still said the opposite of an answer (THR-065, THR-021, THR-051, THR-031, THR-033, THR-040, THR-046) (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-204 | Rows of Section 8 still claimed a guard that is withdrawn (Medium; stage 1b to 8) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-205 | THR-049 said that no program runs after a restart, against the holder; the ID of a request after a restart of the daemon was not defined (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-206 | "The holder takes commands only from the daemon" cannot hold against a program of the same user (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-207 | The end of the holder, its update, the versions of its protocol and agents with no holder were not written (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-208 | "No byte is lost" had no limit of size, and the kept output is one more copy (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-209 | THR-040 named variables only: descriptors, the environment of the holder, the working folder and a secret by its value were missing (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-210 | The credential of the MCP server of a thread was not defined (Medium; stage 1b, 7) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-211 | The soft limits did not say who counts or what a tool gets at the limit; the start tool came before the limits (Medium; stage 1b, 7) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-212 | "Allow for the session" had no rule; "a missing answer is a decline" was against THR-087 (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-213 | The log at the machine "that the hub cannot change" claimed too much (Medium; stage 1b, 3) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-214 | The socket was not said to be a file; the client did not check its owner; the runner was not forbidden in a system unit (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-215 | Full access, the default, was not measured in TH10 (Medium; stage 1b) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-216 | The values of the arguments had no rule (Medium; stage 1b, 3) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-217 | TH33 was one line (Medium; stage 3) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-218 | One machine with the switch on can, through an agent, turn the switch on at each machine that it reaches (Medium; stage 3, 7) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-219 | No rule for how long the hub keeps the content of threads, for its delete, its copies and the log of the database (Medium; stage 2) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-220 | The redaction covers tool outputs only, and its clause of known secrets is empty now (Medium; stage 2) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-221 | Task rows that were stale; `approve` had no task in stage 1b (Low; stage 1b to 6) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-222 | Section 11 missed MCP-004, AIS-018, BOT-066, BOT-032, LOG-007 (Low; stage 1a to 3) | Agent threads, version 3 (proposal; no code of the drive side) | Open |
| SF-070 | Sections 6.4.1 and 6.4.2: "the administrator" has two meanings. Medium | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-071 | Section 6.4.1: the write check names "a real file", and the socket is one. Medium | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-072 | Sections 6.4.2 and 6.4.7: who writes the adoption record on an engine of a user. Medium | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-073 | Section 7 paragraph: "A hub keeps a member of `result` as the machine sent it." Medium | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-074 | Section 4 paragraph: a `stop` waits behind a running item, and a key has no limit on installs. Medium | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-075 | Sections 4 and 7 paragraphs: an item that no machine claims has no end. Medium | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-076 | Section 7 paragraph and 6.4.1: the machine has no exclusion and no time limit of its own. Medium | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-077 | Sections 6.4.1 and 6.4.4, `ports`: no lowest version of the engine. Medium (not verified) | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-078 | Section 6.4.7: the comparison at adoption reads three fields. Low to Medium (not verified) | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-079 | Section 12: a `container_action` item makes a machine busy. Low (not verified against K8) | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-080 | Section 6.4.4 steps 1, 3 and 5: rules that two honest implementers build differently. Low each | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-081 | Section 6.4.4 step 3: the variable form and the environment file. Low | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-082 | Section 6.4.4 step 5: characters that the reader of Compose can take as a line end or refuse. Low (not verified) | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-083 | Section 6.4.1: the environment and configuration rules are said for `docker` only. Low | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-084 | Section 7 paragraph: `limits.seconds` has no maximum for three types, and some refusals have no cause. Low | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-085 | Section 6.4.2: the pair of origin and device. Low | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-086 | Section 6.4.1: the paths are checked "at each start" only. Low | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-087 | Section 6.4.2, row "Registries with a login". Low | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-088 | Eleven sentences of contract K10 version 0.4 contradict each other | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-089 | The clean-up with "All containers" on can remove an adopted project, against R-211 | Container work types (contract K10 Section 6.4, not built) | Open |
| SF-139 | A failed stop or a refused image removal left `files/` with its secret values. High | The applications program (task H31, part 1) | Open |
| SF-137 | The clean-up compared names of images, not digests, and could remove a kept image. Medium | The applications program (task H31, part 1) | Open |
| SF-132 | It is not proven that each Compose version obeys `--host` and `--config`. Medium | The applications program (task H31, part 1) | Open |
| SF-138 | The records said that a new version runs before its start. Medium | The applications program (task H31, part 1) | Open |
| SF-134 | The debug text of a plan showed values of the environment file. Low | The applications program (task H31, part 1) | Open |
| SF-136 | A record of the pair that cannot be read looked like no record. Low | The applications program (task H31, part 1) | Open |
| SF-140 | The settings file is checked for its owner and mode only. Low | The applications program (task H31, part 1) | Open |
| SF-133 | Forms that compose-rules accepted: carriage returns, `=` in a name, two texts for one target. Low | The applications program (task H31, part 1) | Open |
| SF-135 | One origin of a hub could have two texts. Low | The applications program (task H31, part 1) | Open |
| SF-144 | The converter writes each network alias for each network, so a small command makes a very large file. High | Compose file check and `docker run` converter (task H29) | Open |
| SF-141 | One request can hold about 250 checks of the largest file. Medium | Compose file check and `docker run` converter (task H29) | Open |
| SF-146 | The writer of the converter leaves characters that YAML does not print. Low | Compose file check and `docker run` converter (task H29) | Open |
| SF-145 | The reader of shell words keeps as text an expansion that a shell does. Low | Compose file check and `docker run` converter (task H29) | Open |
| SF-142 | A problem of the check shows a secret that the operator wrote in the place of a key. Low | Compose file check and `docker run` converter (task H29) | Open |
| SF-143 | The MCP cleaning can change the Compose file that an agent gets. Low | Compose file check and `docker run` converter (task H29) | Open |
| SF-231 | The proxy of the hub could reach the dial socket of the link, and so port 22 of each machine. High | The routing of the domains of applications on the hub (task H21, design) | Open |
| SF-232 | Who may make an application public was not stated. High | The routing of the domains of applications on the hub (task H21, design) | Open |
| SF-234 | The token of the proof of a name, and the names that Anima gives, could be taken by a different hub. Medium | The routing of the domains of applications on the hub (task H21, design) | Open |
| SF-229 | Forwarded headers of the client were kept, and the log could hold tokens of an application. Medium | The routing of the domains of applications on the hub (task H21, design) | Open |
| SF-233 | The target of a route could change after it was made public, or be a port of a session. Medium | The routing of the domains of applications on the hub (task H21, design) | Open |
| SF-228 | Certificates under the shared address of the pool, and the owner of the ACME key. Medium | The routing of the domains of applications on the hub (task H21, design) | Open |
| SF-230 | Public traffic can slow the sessions on the same link. Medium | The routing of the domains of applications on the hub (task H21, design) | Open |
| SF-227 | Smaller points: claims about the door, wake, abuse and a hub on the same site. Low | The routing of the domains of applications on the hub (task H21, design) | Open |
| SF-325 | The proof of a name is read again only when a person asks. Low | The routing of the domains of applications on the hub (task H21, code) | Open |
| SF-330 | A change of a route asks for no new second factor. Low | The routing of the domains of applications on the hub (task H21, code) | Accepted by the operator (2026-11-22, relayed; R-384: a Full access agent adds a route with no approval, one rule for each caller). The rule of `bb0bce295` that only a browser token adds a public route goes; the consent at the machine (OD-HOST-43) stays |
| SF-391 | The consent at the machine is the one guard left for a public route, and nothing sets it yet. Low | The routing of the domains of applications on the hub (task H21, code) | Open |
| SF-392 | On a hosted hub a route is added with no second factor. Medium | The routing of the domains of applications on the hub (task H21, code) | Accepted by the operator (R-430; option B, 2026-11-23) |
| SF-466 | A claim with no member `publicPorts` keeps the consent, so a withdrawal can take 10 minutes. Medium | The consent at the machine of a public route (task H21, SF-391, code) | Corrected (R-827) |
| SF-468 | The audit entry of a lapse named the address of the device whose claim ran it. Low | The consent at the machine of a public route (task H21, SF-391, code) | Corrected |
| SF-467 | The check for the socket of the engine missed short mounts, other sockets and folders above the socket. Low | The consent at the machine of a public route (task H21, SF-391, code) | Corrected |
| SF-470 | Two runs of the settings writer at one time can lose one change. Low | The consent at the machine of a public route (task H21, SF-391, code) | Open |
| SF-469 | A table read between the check of a connection and its watch was missed. Low | The consent at the machine of a public route (task H21, SF-391, code) | Corrected |
| SF-331 | The target of a route came from the person, not from the record of the application. Medium | The routing of the domains of applications on the hub (task H21, code) | Open (built in `274463241`) |
| SF-332 | The proxy opened a tunnel for each `Upgrade: websocket` without the answer 101. Medium | The routing of the domains of applications on the hub (task H21, code) | Open (built in `274463241`) |
| SF-327 | No time limit and no cap before the name of a connection was known. Medium | The routing of the domains of applications on the hub (task H21, code) | Open (built in `68c9a7ab5`) |
| SF-328 | The protocol of a public stream was only a label that the person picked. Medium | The routing of the domains of applications on the hub (task H40, code) | Open (built in `bb0bce295`) |
| SF-329 | The socket of the interface of the proxy checked no peer and had no set mode. Medium | The routing of the domains of applications on the hub (task H21, code) | Open (built in `274463241`) |
| SF-326 | The head accepted two lengths, a length that is not digits, and `_` in a header name. Low | The routing of the domains of applications on the hub (task H21, code) | Open (built in `274463241`) |
| SF-224 | The static test of a recipe let a service run as root with each capability, and change its code at the start. High | The catalogue and its PostgreSQL entry (tasks H36, H24) | Open (built in `a7855335`) |
| SF-226 | A variable could give the image, a published port or its address after the static test. Medium | The catalogue and its PostgreSQL entry (tasks H36, H24) | Open (built in `a7855335`) |
| SF-225 | The list of secret names was short, and a secret written in the Compose file was not refused. Low | The catalogue and its PostgreSQL entry (tasks H36, H24) | Open (built in `a7855335`) |
| SF-223 | The password of a database user, the names of two applications and the extensions of PostgreSQL were too permissive. Low | The catalogue and its PostgreSQL entry (tasks H36, H24) | Open (built in `a7855335`) |
| SF-251 | A command, an entrypoint or a health check could run a shell, a download or a variable, and an exception applied to each service. Low | The catalogue and its PostgreSQL entry (tasks H36, H24) | Open (built in `cb5098bb`) |
| SF-252 | The hub read none of the class, the origin and the optional parts of an entry; the form took any image name; a recipe could publish a port of Anima; an interpreter with inline code passed the shell check. Medium | The catalogue of LinuxServer.io (task H39) | Open (built in `30019f90`) |
| SF-255 | A new or changed generated entry is merged with no named person who read it. Medium | The catalogue of LinuxServer.io (task H39) | Open (built in `d8efdad0`) |
| SF-253 | The shell gate trusted the header that names an agent, and the digest gate was friction only. Medium | The catalogue of LinuxServer.io (task H39) | Open (built in `1538959f`) |
| SF-254 | The ports of Anima missed the link, two entries published one port, more interpreters ran inline code, and a new digest could keep a passed test. Low | The catalogue of LinuxServer.io (task H39) | Open (built in `d8efdad0`) |
| SF-243 | A pinned image still downloads code at its start. High | The catalogue of LinuxServer.io and the streams of the hub (design) | Open |
| SF-244 | No person reads the changes of the generator before the merge. High | The catalogue of LinuxServer.io and the streams of the hub (design) | Open |
| SF-250 | Tier 2 goes beyond the rulings, and the tier is checked only at the hub. High | The catalogue of LinuxServer.io and the streams of the hub (design) | Open |
| SF-247 | Entries that are a shell: desktops, code editors, SSH, with no password. High | The catalogue of LinuxServer.io and the streams of the hub (design) | Open |
| SF-245 | How a private route is limited was not stated. High | The catalogue of LinuxServer.io and the streams of the hub (design) | Open |
| SF-248 | Streams: a false UDP rule, public TCP of services that trust localhost, an open list of ports, open redirects. Medium | The catalogue of LinuxServer.io and the streams of the hub (design) | Open |
| SF-246 | Images start as root with nothing added to contain them; the rule of `shm_size`. Medium | The catalogue of LinuxServer.io and the streams of the hub (design) | Open |
| SF-249 | The machine tests run images that are not trusted. Medium | The catalogue of LinuxServer.io and the streams of the hub (design) | Open |
| SF-335 | A fetch of an operational key during the removal of its device gives the value, and the removal does not name the key. Low | The operational keys (E0-6, K-E5 Section 2) | Open (built on the branch `engine/e0-6-security-review`) |
| SF-338 | `anima-daemon uninstall` keeps the key cache when the delete of the token fails. Low | The key cache of the daemon (E0-6, K-E5 Section 2.1) | Open (built on the branch `engine/e0-6-security-review`) |
| SF-336 | `anima-daemon key read` can give a dropped version while a save or a delete in the Keychain waits for the person. Low | The key cache of the daemon on macOS (E0-6, K-E5 Section 2.1) | Open |
| SF-334 | An API key can read a vault key offer and can replace or delete a sealed record. Medium | The sealed records (E0-6, K-E5 Section 3) | Open |
| SF-337 | A reveal with a valid new code passes for a login token that was deleted during the request. Low | The sealed records (E0-6, K-E5 Section 3) | Open |
| SF-333 | A login token with the declaration of an AI agent can change and grant operational keys. Low | The operational keys (E0-6, K-E5 Section 2.2) | Open |
| SF-394 | The general operational-key API can change the hub-managed model key. Medium | The model key (L1-9, RTR-004, SEC-C-012) | Open (built) |
| SF-354 | A connection that is open when its route is removed stays up. Medium | The routes of the hub (task H21) | Open |
| SF-355 | A removed redirect keeps answering until the proxy reads its table again, or while it cannot. Low | The routes of the hub (task H21) | Open |
| SF-179 | A program of the same user can listen at the socket of the link and get the daemon token and an enrolment code; on macOS this goes around the Keychain. Medium | The daemon on a computer of a person (task HM-T23) | Open |
| SF-178 | On macOS, a daemon enrolled with an old link origin sends its token to a socket in the folder that the environment names. Low | The daemon on a computer of a person (task HM-T23) | Open |
| SF-175 | The copy of the daemon in `~/.local/bin` is not checked after the installation. Low | The daemon on a computer of a person (task HM-T23) | Open |
| SF-177 | On macOS the access lists of the folders of the copy and of the socket are not read. Low | The daemon on a computer of a person (task HM-T23) | Open |
| SF-176 | On Linux the token and the key cache are plain files that each program of the user and each backup of the home folder can read. Low | The daemon on a computer of a person (task HM-T23) | Open |
| SF-238 | A hosted hub that the pool gave no public origin took browsers at the old shared address. Medium | The browser session of a hosted hub (task HM-T32) | Open (built) |
| SF-239 | An open page keeps the browser session from its end after 30 minutes with no request. Medium | The browser session of a hosted hub (task HM-T32) | Open (built) |
| SF-236 | A browser session of a hosted hub cannot be ended from outside the browser, and each entry leaves the token of before usable. Medium | The browser session of a hosted hub (task HM-T32) | Open (built) |
| SF-237 | A browser session can make an API key that lasts longer than the session. Low | The browser session of a hosted hub (task HM-T32) | Open |
| SF-241 | A remote session that a browser opened stays open after the browser session of the hub ends. Low | The browser session of a hosted hub (task HM-T32) | Open |
| SF-240 | Behind the gateway each browser has the loopback address of the container. Low | The browser session of a hosted hub (task HM-T32) | Open |
| SF-341 | An account with a known password at the first start, on a port that each local user reaches | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Open, narrowed (R-371) |
| SF-353 | Each local user of the machine reaches the port of the program on `127.0.0.1` | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Open, narrowed (R-371) |
| SF-393 | A hosted hub reaches the hubs of other accounts and the host of the pool. High | The hubs of the hosted pool (R-030, R-129) | Open |
| SF-396 | The router control client follows redirects, has no response size cap and relies on prior listener checks | Model work at the machine (L1-20 and L1-11) | Open |
| SF-395 | The pull and the load check use different case rules for model file names | Model copy validation (L1-8) | Open |
| SF-401 | The relay of a paid hosted hub admits each client, and a relay that verifies keys refuses the hub itself. Medium | The relay of a paid hosted hub (task HM-T44; not deployed) | Open |
| SF-398 | `derper` at the pinned version has no limit of connections for each client. Medium | The relay of a paid hosted hub (task HM-T44; not deployed) | Open |
| SF-397 | One hub or one client can use the capacity of both relay nodes and of the pool host. Medium | The relay of a paid hosted hub (task HM-T44; not deployed) | Open |
| SF-400 | Two relay nodes that are not meshed split a hub from its device. Medium | The relay of a paid hosted hub (task HM-T44; not deployed) | Open |
| SF-399 | The pinned `derper` writes no log of connection events. Low | The relay of a paid hosted hub (task HM-T44; not deployed) | Open |
| SF-402 | No path carries a terminal to a container and keeps the rules of K10. High | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove |
| SF-407 | A terminal request on the socket of the applications program gives each program of the daemon user a shell in each container that it reaches. High | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove; residual SF-482 |
| SF-408 | A shell in some containers is a shell on the machine as its administrator. High | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (second re-read, 2026-12-10), with the volume row subject to SF-490; code still to prove |
| SF-409 | The text does not say which user, which command and which values of the request reach `docker exec`. Medium | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove |
| SF-410 | The end of a session does not end the processes that it started in the container. Low | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove; residual SF-486 |
| SF-411 | A container terminal shows the sealed values of the environment file, and the text does not say where its output may not go. Medium | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove |
| SF-412 | "No MCP tool opens it" is a rule of the tool list; the hub cannot refuse an agent that uses the command line. Medium | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove; the row of Section 7 of cli-mcp-plan.md comes with the build |
| SF-413 | The idle limit of RA-037 is not built, so an open tab keeps a shell in a container with no end. Low | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove; SF-485 asks one sentence |
| SF-414 | The record of a session does not say which container, which user or which token. Low | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove; the record of the hub is only in Section 20.4 of the proposal (SF-476) |
| SF-403 | No limit of rate for the start of a session, and none at the machine. Low | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove; the limits of the hub are only in Section 20.4 of the proposal (SF-476) |
| SF-404 | The new leg from the hub to the daemon has no stated limits, and on a hosted hub the ticket is not bound to a browser. Low | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove |
| SF-405 | On a hosted hub the sign-in alone opens a shell in the containers of each machine of the account. Medium | The terminal in a container (task H12, HOST-024; not built) | Open: the text does not close it (SF-472, SF-476) |
| SF-406 | The output of a container is less trusted than the output of the operator's own device. Note | The terminal in a container (task H12, HOST-024; not built) | Open: closed by text (read of 2026-12-10); code still to prove |
| SF-497 | One rejected or oversized list stops all work on the machine. High | The adopted list (contract K10 version 0.9, task H16) | Open |
| SF-496 | "64 KiB" and "1,024 bytes" are not defined exactly. Medium | The adopted list (contract K10 version 0.9, task H16) | Open |
| SF-495 | The ruling is a placeholder and its words are not quoted. Medium | The adopted list (contract K10 version 0.9, task H16) | Open |
| SF-498 | The state of a project on the screen is not clear when `complete` is false. Low | The adopted list (contract K10 version 0.9, task H16) | Open |
| SF-492 | The text does not say when the daemon reads the list. Low | The adopted list (contract K10 version 0.9, task H16) | Open |
| SF-493 | A path can carry text aimed at an AI agent, and "control character" leaves out format characters. Low | The adopted list (contract K10 version 0.9, task H16) | Open |
| SF-494 | Write load on the hub, and the paths show account names. Low | The adopted list (contract K10 version 0.9, task H16) | Open |
| SF-483 | The check "more rights" of K10 Section 6.4.14 is narrower than the profile `contained`: a read-only bind of a folder that holds the socket of the engine passes. High | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (second re-read, 2026-12-10), with the volume row subject to SF-490; code still to prove |
| SF-476 | The checks of the hub for `startContainerTerminal` (D4, D5, the limits, the record) and the check of the token each 15 seconds are in no contract file. Medium | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-472 | The device approval of D5 conflicts with K-E5 Section 3a: only the login token that asked can use an approval, and a browser token is not one. Medium | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-487 | The protocol on the socket before `ready` is not defined: K10 Section 6.4.1 has no frame, and the form of `ready` on the socket is not given. Medium | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-475 | The causes of an end at the machine have no `endReason` in K4, and `IDLE` shares the close code 4002 with `TIMEOUT`. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-480 | K10 and the proposal give two orders for the leg and the socket, and two different waits of 10 seconds. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-482 | The last sentence of K10 Section 3 says that a terminal needs the hub; a program of the user of the daemon can still take an opening of the operator. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-485 | Which rows of K4 Sections 1, 6 and 8 apply to the container terminal, and RA-037 set off, can be read two ways. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-486 | The end ends only the processes of the session of the exec; a process that leaves that session stays. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-488 | A stray word in K10 Section 15.9, and the status line of K10 that says that no separate reviewer read the text. Note | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-489 | The list of what is permitted does not name the masked and read-only paths, so a container with `systempaths=unconfined` passes and its root user can write `/proc/sys`. High | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (second re-read, 2026-12-10); code still to prove |
| SF-477 | Two rows of the list of what is permitted are wider than K10 Section 6.4.4: a bind of a different application, and each named network. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10); code still to prove |
| SF-481 | On a hosted hub, the automatic reconnect of RA-054 after `TIMEOUT` or `GATEWAY_ERROR` needs a new device approval for each try. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10); code still to prove |
| SF-491 | K10 Section 3 says that a program takes an opening "in its 30 seconds"; with the tolerance of Section 15.9 it is up to 150 seconds. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-474 | The change of APR-NEW-consume applies to each kind of approval, also to `sealed_record.reveal`. Note | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10) |
| SF-473 | K4 Section 14.0 asks for the device approval before the checks of the device and the limits, and does not say if a later refusal uses the approval. Note | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10); code still to prove |
| SF-490 | K10 Section 6.4.14 asks for a named volume with no driver options, but its closed list of engine calls has no inspect of a volume, and the inspect of a container does not show the options. Medium | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10); code still to prove |
| SF-478 | The list of what is permitted reads no limit of resources: a container with `--ulimit rtprio=99`, a negative `OomScoreAdj`, a `CgroupParent` or no limit of processes passes. Medium | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10); code still to prove |
| SF-479 | A shell in an adopted container keeps `NET_RAW`, can be on the default `bridge`, and can be on a project network with driver options, which `contained` does not give. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10); code still to prove |
| SF-484 | The users `00`, `-0` and `0000:0` run as root and are shown with no note that the shell runs as root. Low | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10); code still to prove |
| SF-471 | An anonymous volume of the image fails the volume row, so most adopted containers need "Terminal with more rights", which skips each row. Note | The terminal in a container (task H12, HOST-024; contract text K4 Section 14 and K10 version 0.10; not built) | Open: closed by text (2026-12-10); code still to prove |
| SF-424 | A runner function uses an installation token with each permission of the App on each repository. Medium | The GitHub provider for runners (task B2, K-E1; not built) | Accepted by the operator (2026-12-06, relayed; R-757, OD-W56 question a: B, "Single operator"). The weakness stays |
| SF-423 | On a private repository whose owner lets fork pull requests run workflows, the job of a fork runs on a machine of Anima. Medium | The GitHub provider for runners (task B2, K10 Section 6.2; not built) | Accepted by the operator (2026-12-06, relayed; R-757, OD-W56 question c: C, "Single operator"). The weakness stays |
| SF-427 | A YAML escape makes a new variable that the hold for a new variable did not see. High | A Compose file from a repository (task H23, HOST-039) | Open (corrected on the branch `hosted/h23-repo-source`) |
| SF-429 | An application that the operator removed came back at the next commit of its branch. High | A Compose file from a repository (task H23, HOST-039) | Open (corrected on the branch `hosted/h23-repo-source`) |
| SF-431 | The check of a branch applied a commit from a source that the operator changed during the check. Medium | A Compose file from a repository (task H23, HOST-039) | Open (corrected on the branch `hosted/h23-repo-source`) |
| SF-430 | Under REVIEW, `applyPendingSource` applies the commit that waits at the call, which may be newer than the commit that the operator read. Medium | A Compose file from a repository (task H23, HOST-039) | Accepted by the operator (2026-12-05, R-759: "Single operator"). The weakness stays |
| SF-428 | The apply was queued before the source was recorded. Medium | A Compose file from a repository (task H23, HOST-039) | Open (corrected on the branch `hosted/h23-repo-source`) |
| SF-432 | A symbolic link in the repository leads the read of the Compose file to a different file. Low | A Compose file from a repository (task H23, HOST-039) | Open (corrected on the branch `hosted/h23-repo-source`) |
| SF-426 | The check of each branch reads 100 commits, and many sources can use the GitHub allowance of one account. Low | A Compose file from a repository (task H23, HOST-039) | Open (the read of the head is corrected on the branch `hosted/h23-repo-source`) |
| SF-425 | An AI agent with the `anima` command and a login token can switch AUTO on. Low | A Compose file from a repository (task H23, HOST-039) | Accepted by the operator (2026-12-05, R-759: "Single operator"). The weakness stays |
| SF-422 | A job can reach the public address of its machine or of its router. Medium | Linux jobs (task W4) | Open (built in `8c6e46b84`) |
| SF-420 | The network rule denies the hub by the addresses of the day of `jobs on`. Low | Linux jobs (task W4) | Open (built in `8c6e46b84`) |
| SF-419 | The disk limit of a job is a watch, not a quota. Medium | Linux jobs (task W4) | Open (built in `8c6e46b84`) |
| SF-416 | `jobs on` copies files that the person can change while it waits for the answer. Medium | Linux jobs (task W4) | Open (built in `8c6e46b84`) |
| SF-417 | The limits of memory and processes may not hold in the cgroup of the unit, and a job has no limit of processor. Medium | Linux jobs (task W4) | Open (built in `8c6e46b84`) |
| SF-418 | The configuration of podman of the computer reaches each job. Low | Linux jobs (task W4) | Open |
| SF-421 | Small gaps of the jobs program. Low | Linux jobs (task W4) | Open |
| SF-433 | A failed lookup of the name of the hub leaves the hub out of the network rule. Low | Linux and Mac jobs (tasks W4, W4-mac) | Open |
| SF-436 | A native job may start a job of launchd that runs outside the sandbox profile while the job runs. Medium | Mac jobs (task W4-mac) | Accepted by the operator (2026-12-07, R-763): the bootout stays until step 5 of HT-322 |
| SF-434 | The build user may be in the group `staff` through a nested group. Medium | Mac jobs (task W4-mac) | Open (corrected in the code of W4-mac; HT-322 checks it) |
| SF-437 | The memory limit of a native job does not count compressed and swapped memory. Medium | Mac jobs (task W4-mac) | Accepted by the operator (2026-12-07, R-763) until task W4-mac-mem |
| SF-435 | The ID of the build user can be the ID of a later role account of macOS or of a user of a network directory. Low | Mac jobs (task W4-mac) | Open |
| SF-438 | Names, ICMP, datagrams in and Bonjour still pass the network rule of a native job. Low | Mac jobs (task W4-mac) | Open |
| SF-442 | An install or a run of an agent on the hub runs as the user of the hub, with its secrets. Critical | Bots on the hub (tasks TH204, TH193; TH198) | Open: the runner container lane (R-771); no code calls the install or writes a sign-in for a run |
| SF-440 | An edited comment passes the gate under its first author. Medium | Bots, events of GitHub (task TH191; TH198) | Open (built in commit a34cc44b0) |
| SF-441 | Refused events of strangers fill the tables of bots and the audit with no limit. Medium | Bots, events of GitHub (task TH191; TH198) | Open (built in commit a34cc44b0) |
| SF-439 | An AI agent with the token of the `anima` command can change who may ask a bot and the sign-ins of the hub. Medium | Bots (tasks TH190, TH204; TH198) | Open (built in commits ea50f300a and ed0c77617); an agent on the computer of the person can still read the token of the person (accepted, R-771) |
| SF-443 | A copied sign-in on the hub outlives its source and its run. Medium | Bots on the hub (task TH204; TH198) | Open: the runner container lane; the removal at the deletion of a node is built in commit ea50f300a |
| SF-444 | A resumed Codex thread did not keep the folder of Anima read-only. High | Agent threads, the start that continues a session (task TH209) | Open: the refusal is built on the branch `sessions/th209-daemon-resume`; the send of the profile on `thread/resume` waits for step 8 of HT-344 |
| SF-445 | `answerAgentThreadRequest` takes a login that declares an AI agent. Medium | Agent threads, a session on a node or on the hub (task TH210) | Open (built in commit e8118a404) |
| SF-448 | The frame of a command on the hub leaves before its receipt commits. Low | Agent threads, a session on the hub (task TH210) | Open (built in commit e8118a404) |
| SF-446 | A command on the hub names no launch that the database checks. Low | Agent threads, a session on the hub (task TH210) | Open (built in commit e8118a404) |
| SF-447 | The hub ends its orphan sessions after the runner can take a new session. Low | Agent threads, a session on the hub (task TH210) | Open (built in commit e8118a404) |
| SF-449 | The socket of the database in the runtime folder was not walled, and peer sign-in maps the person to the superuser. High | Agent threads, the one-click hub (task TH220) | Open (built in commit 589d25299) |
| SF-450 | A run could start a program outside the wall through the session bus of systemd or through launchd. High | Agent threads, the one-click hub (task TH220) | Open (Linux built in commit 589d25299; macOS launchd not denied) |
| SF-451 | The wall took its folders from the environment of the run, which a start file of the shell can change. Medium | Agent threads, the one-click hub (task TH220) | Open (built in commit 589d25299) |
| SF-452 | A renamed hub folder was read as no hub, so the next run started with no wall. Medium | Agent threads, the one-click hub (task TH220) | Open (built in commit 589d25299) |
| SF-463 | A Cloudflare token for a zone that several hubs share lets each of those hubs change the names of the others. High | Routes, the DNS-01 issuer (task H22) | Open |
| SF-465 | The token of the zone can change each record of the zone, also the name of the hub. Medium | Routes, the DNS-01 issuer (task H22) | Open |
| SF-461 | The hub keeps a certificate whose key is not the key of its request. Low | Routes, the DNS-01 issuer (task H22) | Open |
| SF-460 | The requests to Cloudflare and to the authority permit private and VPN addresses. Low | Routes, the DNS-01 issuer (task H22) | Open |
| SF-464 | Nothing checks the owner, the mode or a link of the token file of the zone. Low | Routes, the DNS-01 issuer (task H22) | Open |
| SF-462 | A record of a challenge can stay in the zone with no try to remove it. Low | Routes, the DNS-01 issuer (task H22) | Open |
| SF-454 | The port of an application on the link names a port, not the program of the application, so the hub reaches each program that takes that port. High | Hosted applications, the port of an application through the link (task H35) | Open: design; Section 11.2 of the proposal is corrected, the path is decided by R-801 (B) |
| SF-459 | The request of the link names a port, so each hub function that dials reaches the port of an application. High | Hosted applications, the port of an application through the link (task H35) | Open: design; Section 11.2 point 3 is the correction |
| SF-458 | On an engine of a user the record of the applications program is written by the user of the daemon, so the daemon can point a consent at a different port. High | Hosted applications, the port of an application through the link (task H35) | Open: design; Section 11.2 point 1 is the correction |
| SF-456 | An entry that leaves the list by a different writer does not end its live streams. Medium | Hosted applications, the port of an application through the link (task H35) | Open: design; Section 11.2 point 6 is the correction |
| SF-455 | The application sees each request of the hub as a request from its own computer or network. Medium | Hosted applications, the port of an application through the link (task H35); routes (task H21) | Open: decided by R-802 (A); waits for the build |
| SF-457 | The loopback port of the hub for guacd and the socket of the route proxy tell hubs apart only by the network namespace and the folder. Medium | Hosted applications (task H35); the pool of hosted hubs | Open: design; Section 11.3 states the condition |
| SF-532 | A rollback can follow a replacement installation while admission waits for the device. Medium | Hosting (H19, H128) | Open (built in commit bc3fcfb1d) |
| SF-453 | The design records no consent and no reach of the port of an application. Low | Hosted applications, the port of an application through the link (task H35) | Open: design; Section 11.2 point 7 is the correction |
| SF-530 | A parent that is not in Full access gets commands run with no question: a child in its folder runs the hooks and the MCP servers of project files that the parent wrote. High | The tree of threads (tasks TH80, TH82 to TH84; TH82S to TH84S, 2026-12-12) | Fixed by commit 0d16d6434 |
| SF-528 | A link inside the folder of the parent gives the child a folder outside it. Medium | The tree of threads (tasks TH80, TH82 to TH84; TH82S to TH84S, 2026-12-12) | Fixed by commit 0d16d6434 |
| SF-529 | One tree fills the mailbox of the runner, so each letter and each report of each other tree is refused. Medium | The tree of threads (tasks TH80, TH82 to TH84; TH82S to TH84S, 2026-12-12) | Fixed by commit 0d16d6434 |
| SF-525 | The broker does not check that the caller of a credential is a process of its thread: a copied credential starts a child with the reach of a different thread. Medium | The tree of threads (tasks TH80, TH82 to TH84; TH82S to TH84S, 2026-12-12) | Accepted: R-874 |
| SF-527 | A pipe stops a thread of the runner for each check of a file; a hard link and a swapped link read a file outside the folder of the child. Low | The tree of threads (tasks TH80, TH82 to TH84; TH82S to TH84S, 2026-12-12) | Fixed by commit 0d16d6434 |
| SF-526 | A check of a branch reads refs of this computer that the child can move. Low | The tree of threads (tasks TH80, TH82 to TH84; TH82S to TH84S, 2026-12-12) | Open |
| SF-504 | A list of many empty jobs or schedules copied the soul of a profile into each one before the limit of drafts held. High | Bots, the import (task TH222; TH224) | Open (built in commit 976cb01ad) |
| SF-505 | An API key reads the Markdown of any repository of the hub through the import, which `codeFile` refuses to it. Medium | Bots, the import (task TH222; TH224) | Open (built in commit 6e3f44c38, R-842) |
| SF-503 | The client sent files whose names may hold a secret to the hub in an import. Medium | Bots, the import in the client (task TH223; TH224) | Open (built in commit 976cb01ad) |
| SF-506 | The names that stay behind were deduplicated in quadratic time with no limit. Low | Bots, the import (task TH222; TH224) | Open (built in commit 976cb01ad) |
| SF-507 | "Stays behind" could show a value: a key in the form of a UUID, or a token where a schedule goes. Low | Bots, the import (task TH222; TH224) | Open (built in commit 976cb01ad) |
| SF-531 | Application history can cross a session change. Medium | Hosting H142 | Open (built in f3f937541) |

### SF-001: "This machine" can show and probe the address of another overlay network

Requirements: ADR-005
([cve-watch-and-network-awareness.md](proposals/cve-watch-and-network-awareness.md)),
R-060 ([rulings.md](rulings.md)).

What it is: the desktop app found its own address on the Anima VPN as the lowest IPv4 address
of this computer in `100.64.0.0/10`. Headscale, Tailscale and NetBird all give addresses in
that range. On a computer that also runs NetBird or another overlay network, the app could
select an address that is not an Anima node.

Where: `apps/desktop/src-tauri/src/this_machine.rs` (`read()`) and
`apps/desktop/src-tauri/src/this_machine/address.rs` (`vpn_address_among`, now removed).

Effect: "This machine" in Add device showed the wrong address, and the SSH check (TCP port 22)
connected to it. The device that the operator added then had a host on a different network.
"Already added" (R-060), the device `/32` in the VPN policy (R-061) and the VPN match
(VPN-011) used the same wrong address. Nobody must attack to cause it: a second overlay network
on the same computer is sufficient. An administrator of that other network controls the node
that receives the probe and, later, the sessions of the operator.

Mitigation now: built and merged to `main` (fast-forward of `claude/vpn-own-address`). No
person tested it yet.

- bdb321f1: the desktop shell asks the Tailscale client for its own address
  (`tailscale status --json`, `Self.TailscaleIPs`). It accepts the address only when the client
  runs and is logged in to the Anima login server (`tailscale debug prefs`, `ControlURL`). It
  does not read the interfaces. Each question to the client has a limit of 1 second.
- 71bfcbdb: the hub is the one source of the login server (`Query.vpnLoginServer`).

State: Open, until the human test [HT-017](need-human-testing.md#ht-017-this-machine-with-the-anima-vpn-and-netbird-together)
passes.

### SF-002: the web view chooses the login server that the desktop shell trusts

Requirements: ADR-005, R-060. Found while SF-001 was built (71bfcbdb).

What it is: the shell command `this_machine_read` takes the login server URL as an argument
from the web view (`loginServer`). The shell accepts the VPN address of a Tailscale client that
is logged in to that URL. The shell does not check the URL against the hub.

Where: `apps/desktop/src-tauri/src/this_machine.rs` (`this_machine_read`),
`apps/desktop/src-tauri/src/this_machine/vpn_client.rs` (`signed_in_to`),
`apps/client/src/lib/desktop/this-machine.ts` (`readThisMachine`).

Effect: script that runs in the web view, for example after a cross-site scripting fault, can
send a different URL. The shell then reports, and probes with a TCP connection to port 22, the
own address of this computer on a tailnet that the script chooses. The address can be the
address on a tailnet that is not Anima's, so the operator can add the wrong host. Only script in
the web view can cause it.

Mitigation now:

- The shell accepts only an IPv4 address inside `100.64.0.0/10`.
- The shell accepts only an address that the local Tailscale client reports for this computer.
  The script cannot name a different computer.
- Each question to the Tailscale client has a limit of 1 second, and the SSH check has a limit
  of 300 ms. The script cannot make the shell wait for a long time.
- No secret crosses: the shell sends no credential, token or key to the address. The SSH check
  only opens and closes a TCP connection.

Options to close it (not built):

- The shell compares the URL with an allow list, for example the login server of the hub that
  the app signed in to, kept by the shell.
- The shell takes the login server only from the hub, with its own request, and the web view
  passes nothing.

State: Open.

## The security read of the agent threads proposal (2026-11-20)

R-286 asks for the behaviour of T3 Code as a native part of Anima; the proposal is [agent-threads.md](proposals/agent-threads.md). A separate reviewer agent read version 1 on 2026-11-20. It got the proposal, the documents that it stands on, the code of the read side (the branch `threads/read-side`) and eight positions of an attacker, and no opinion of the session that wrote the proposal. Its report, with the scenario and the proposed change of each finding, is the record [agent-threads-review-2026-11-20.md](research/agent-threads/agent-threads-review-2026-11-20.md). The findings F1 to F28 of that record are the entries SF-147 to SF-174, in the same order: 8 High, 13 Medium, 7 Low. Section 9 of the proposal says what was done for each. No code of the drive side exists; the entries about the read side (F8, F11, F20, F22 to F25) have corrections that are built on the branch and that no person and no second reviewer checked. The choices that only the operator can make are OD-THR18 to OD-THR22 and OD-THR2 to OD-THR8 of the proposal.

A second separate reviewer read the parts that version 2 of the proposal added (the principle of reach, the tree of threads and the tools of an agent, a thread on a chosen machine, machines of the pool inside the allowance of a plan, and the four recommendations that were turned), with the frame of the operator: "maximum agent reach is a good thing". It looked for the ways by which a different party uses the reach of the agent, and for a cost or a loss that cannot be undone. Its report is the record [agent-threads-review-2-2026-11-20.md](research/agent-threads/agent-threads-review-2-2026-11-20.md). Its findings G1 to G19 are the entries SF-180 to SF-198, in the same order: 6 High, 11 Medium, 2 Low. Section 9.1 of the proposal says what was done for each. The choices for the operator are OD-THR20 and OD-THR35 to OD-THR37, and OD-THR25 to OD-THR28.

On 2026-11-20 the operator answered 36 open decisions of the proposal (relayed). Seventeen entries above have the state "Accepted by the operator", with his words; Section 8.2 of the proposal lists each accepted risk and the guard that is left. A third separate reviewer then read version 3 with those answers as given facts, to check that the text says what he accepted and nothing wider, and that each guard that is left can be built and tested. Its report is the record [agent-threads-review-3-2026-11-20.md](research/agent-threads/agent-threads-review-3-2026-11-20.md). Its findings H1 to H24 are the entries SF-199 to SF-222: 4 High, 18 Medium, 2 Low. Section 9.2 of the proposal says what was done for each, and Section 6.2.1 is the list for the review of the code of stage 1b.

## The security review of the work route (task W1, 2026-11-18)

R-160 and [jobs.md](proposals/jobs.md), "Needs", ask for a security review of the work route before code. The review read the proposed contract K10, [work-route.md](../contracts/work-route.md), version 0.1. A separate reviewer agent did it; it got the text and the limits of [jobs.md](proposals/jobs.md), "Decision", and of R-160, and no opinion of the session that wrote the text. No code exists for the contract, so each entry is about the text. Version 0.2 of the contract has the changes that the entries name. Each entry stays Open: only the operator closes one (see "How to use this list"). Four needed his decision. He decided SF-004 on 2026-11-18 (R-172: correct it first). SF-003, SF-006 and SF-013 still wait for him. "Severity" is the word of the reviewer.

What the reviewer found sound in version 0.1: the result of an item is fixed codes only; the daemon refuses a member that it does not know; the machine uses the lower of two limits; a secret is given one time for one attempt, with one refusal for each cause; only the daemon opens a connection; the stop path.

The eight limits of [jobs.md](proposals/jobs.md) and R-160, as the reviewer judged version 0.1:

| Limit | Judgement | Entry |
| --- | --- | --- |
| Only the work types of a fixed list; no command from the hub | Holds in part: the hub selects the repository and the JIT configuration | SF-003 |
| A job has no access to the daemon token or the home folder | Holds in part: it depends on task W2, and the port of the link is a gap that W2 cannot close | SF-004 |
| A machine that is set off at the machine stays off | Holds in part: true with an honest hub | SF-007 |
| Each item is in the audit log, and the machine keeps its own log | Holds in part: the log of the machine was thin | SF-012 |
| The daemon listens on no port and connects only to the hub | Holds in part: no port holds; the runner program comes from GitHub (W1-P1 of the contract) | — |
| A secret for one job, recorded and deleted | Holds in part | SF-005, SF-006, SF-008 |
| A job reads the local copy and does not call the service (PRO-006) | Holds: this version gives a job no credential of such a service and no token of Anima | — |
| An installation builds only the projects of its own hub | Holds in part: only the hub says so; the daemon cannot check it | SF-003, SF-006 |

### SF-003: The hub selects the code that runs on a machine

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: High.

What it is: The fixed list of work types has no type that runs a command (USE-006). But the hub names the repository and the commit of a `build`, and gives a `runner` a JIT configuration that the daemon passes on with no check. The code of that repository, or the steps of a workflow, then run on the machine.

Where: [work-route.md](../contracts/work-route.md), Sections 3, 4 and 6.2.

Effect, and who can cause it: A person who controls the hub, with nothing else. With R-160 that can be a person who is not the owner of the machine: a hosted hub runs on the pool. Effect: code of their choice on each machine that takes work, inside the isolation of task W2.

Mitigation now: Version 0.2 says this in plain words in Section 3. It adds a list of owners and repositories that the owner of a machine can set at the machine, and the check of the JIT configuration if task B1 shows that it can be read. The isolation of task W2 is the limit.

State: Open. The operator decided on 2026-11-18 (R-185: "A: allow-list at machine"): he accepts that the hub selects the repository, with the list at the machine. The owner of each machine lists the owners and the repositories of GitHub that it builds; the machine refuses each other item, and a machine with no list refuses each item that names a repository. Version 0.3 of the contract has this rule. No code exists: task W4 builds the list and its test. The entry stays Open until then; only the operator closes it.

### SF-004: A job can take the daemon token through the port of the link

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: High.

What it is: In the link mode the daemon sends its token to a local port. K8 Section 1 says that a program of a local user that listens on that port when the link does not would receive the token. The work route puts code that is not trusted on the same machine. The isolation design cannot close it: it is the transport.

Where: [work-route.md](../contracts/work-route.md), Section 2; K8 Section 1.

Effect, and who can cause it: The author of a job (for example a pull request from a fork), when the link is down or starts again. Effect: the token of the machine, and with it claim, report and secret in the name of the machine.

Mitigation now: Version 0.2: a machine in the link mode takes no item until K8 has its Unix socket, with a ruling. Task W2 gets the requirement that the network of a job has no loopback address, no link interface and no private range.

State: Open. The operator decided on 2026-11-18 (R-172: "A: fix it first"): the daemon talks to the link over a Unix socket that only it can open, before any runner work. The risk is not accepted. Task W0 of [projects-and-builds-plan.md](plans/projects-and-builds-plan.md) is built on the branch `daemon/w0-link-socket` (2026-11-18): the link makes a Unix socket for the daemon that only its user can open, and the daemon sends its token to no TCP port. It is not checked on a real machine: [HT-037](need-human-testing.md). The entry stays Open until the operator closes it. What the change does not close: a program of the same user as the daemon can open the socket, so a job must run as a different user (task W2). Until then a machine that reaches its hub through the link takes no item, so the runner path does not work through a hosted hub. Built on the branch `daemon/w4-linux-jobs` (2026-12-05): on Linux each job runs as the system user `anima-jobs` in a rootless container with no loopback (task W4); not checked on a real machine: HT-312.

### SF-005: A machine keeps a job after its lease ended

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: High.

What it is: Version 0.1 let a job continue for 600 seconds with no contact, and the hub gave a `build` to a second machine after 90 seconds. Two machines then ran one build with its secrets. A machine whose token was revoked continued for 10 minutes.

Where: [work-route.md](../contracts/work-route.md), Sections 7 and 11.

Effect, and who can cause it: A network fault, an attacker who drops packets, or a stolen token. Effect: one build runs two times, with side effects; a recipe that publishes can run two times.

Mitigation now: Version 0.2: a `build` ends on the machine when the time of the lease has passed with no accepted report. A `runner` continues, because the hub makes no second attempt of it. A refused token ends each job at once.

State: Open. The text is changed. Built on the branch `daemon/w4-linux-jobs` (2026-12-05): the daemon ends a `build` at the end of its lease and a `runner` at its orphan time (`crates/daemon-core/src/work/holding.rs`, with tests); not checked on a real machine: HT-312.

### SF-006: Each enrolled device can get the secrets of a project

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: High.

What it is: The only test of the secret route was that the device holds the item. A second machine of the hub, or a stolen daemon token, can claim with the types that it invents and then get a project secret, a repository token or a JIT configuration.

Where: [work-route.md](../contracts/work-route.md), Sections 2 and 8; W1-P4.

Effect, and who can cause it: A second machine that is enrolled at the hub, or a person with a stolen daemon token. Effect: the secrets of a project; a JIT configuration that is used on a different computer gets the secrets of the workflow.

Mitigation now: Version 0.2: the operator names the devices that get items with secrets for each project, and the placement and the secret route check it. The audit entry of each release stays. Not in the text: a key of the device that signs each request, so that a token alone is not sufficient.

State: Open. The operator decided on 2026-11-18 (R-186: "A: device list, key later"): the device list for each project now (task W3 builds it), and the key of the device that signs each request as task W7 of [projects-and-builds-plan.md](plans/projects-and-builds-plan.md), before a machine that he does not own alone takes work. No code exists. The entry stays Open until the list is built and tested; the key is then the rest of the finding.

### SF-007: The switch at the machine depended on the hub

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: Medium.

What it is: A daemon whose switch is off still sends a claim, and version 0.1 only said that the hub answers 204. A hub that answers with an item was not covered.

Where: [work-route.md](../contracts/work-route.md), Sections 3, 4 and 5.

Effect, and who can cause it: A person who controls the hub. Effect: work on a machine that its owner set off (USE-004).

Mitigation now: Version 0.2: the daemon drops such an answer and starts nothing; the switch is kept where no job and no other user can write it, and an update does not change it.

State: Open. The text is changed; no code exists.

### SF-008: A registration of a runner stays after its item

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: Medium.

What it is: The hub makes the registration at GitHub when the machine asks for the secret. Version 0.1 removed it only when a lease ended. After a lost answer, or after a report `failed`, a configuration that works was left.

Where: [work-route.md](../contracts/work-route.md), Sections 6.2, 7 and 8.

Effect, and who can cause it: A machine that reports a false state, or a lost answer. Effect: a runner that the hub does not know can take a job of the repository.

Mitigation now: Version 0.2: the hub removes the registration at each end of an attempt and does not trust the report; it revokes the repository token.

State: Open. The text is changed; no code exists.

### SF-009: A project secret did not depend on the code that runs

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: Medium.

What it is: `commit` was any 40 characters, and nothing in an item said that the code is of a fork or of a scratch ref. The rule that such code gets no project secret (PRO-030, JOB-020) was only in the hub, outside the contract.

Where: [work-route.md](../contracts/work-route.md), Sections 6.1 and 8.

Effect, and who can cause it: The author of a pull request from a fork, if the hub makes an error; a caller with an API key (JOB-020). Effect: a project secret in code that is not trusted.

Mitigation now: Version 0.2: the member `origin`; the hub writes `default_branch` only after it verified the commit; an item with `other` names no project secret, and the daemon refuses one that does.

State: Open. The text is changed; no code exists.

### SF-010: The log of a job carries text to the client and to an AI agent

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: Medium.

What it is: The log of a `build` is up to 2 MiB of output of code that is not trusted. A length limit does not remove control characters or direction marks, and it does not stop text that gives instructions to an AI agent. A job that has a secret can write it in a form that no pattern finds.

Where: [work-route.md](../contracts/work-route.md), Section 7.

Effect, and who can cause it: The author of a job. Effect: false text in the client, instructions to an agent that reads the log through MCP, and a way out for a project secret.

Mitigation now: Version 0.2: the two sides remove control and direction characters and cut each line; MCP gives a log only as text that is not trusted; the text says that redaction is a best effort and that the control is to give no secret to code that is not trusted (SF-009).

State: Open. The text is changed; no code exists. The risk of instructions in a log stays for each agent that reads logs (MCP-008).

### SF-011: A device can hold the queue

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: Medium.

What it is: A refusal was not an attempt and had no limit. A device could claim and refuse with no end, or report `preparing` with no end. A lost answer to a claim used one of the three attempts.

Where: [work-route.md](../contracts/work-route.md), Sections 4, 5 and 7.

Effect, and who can cause it: An enrolled machine with a fault, or a stolen token. Effect: items do not run; a build fails after three lost answers.

Mitigation now: Version 0.2: the hub ends an attempt at its time limit; a device with 5 refusals or lost leases in 1 hour gets no item for 1 hour; a lease that the machine does not name in `holds` ends with no attempt counted.

State: Open. The text is changed; no code exists.

### SF-012: The log of the machine could not check the hub

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: Low.

What it is: The machine's own log had only the id, the type, the repository, the times and the outcome, and the text did not say when it is written or who can write it.

Where: [work-route.md](../contracts/work-route.md), Section 9.

Effect, and who can cause it: A person who controls the hub; a job. Effect: the owner of a machine cannot see afterwards what the hub made it run.

Mitigation now: Version 0.2: the entry is written before the start, also for a refused item, with the commit, the recipe or the runner program and the purposes of the secrets, outside the isolation.

State: Open. The text is changed. Built on the branch `daemon/w4-linux-jobs` (2026-12-05): the daemon writes the entry of the log of the machine before `preparing`, and refuses the item when it cannot (`crates/daemon/src/runtime/jobs.rs`).

### SF-014: The hub can name an old runner program

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: Note.

What it is: The hub names the version and the SHA-256 of the runner program. A hub could name an old version with a known fault.

Where: [work-route.md](../contracts/work-route.md), Section 6.2.

Effect, and who can cause it: A person who controls the hub. Effect: small, inside the isolation.

Mitigation now: Version 0.2: the daemon holds the lowest version that it accepts.

State: Open. The text is changed. Built on the branch `daemon/w4-linux-jobs` (2026-12-05): the steps of a runner take the version and the SHA-256 that the checks of the item passed, and the runner starts only when the SHA-256 of the program is that one (`crates/daemon-core/src/work/steps.rs`).

## The security review of the container work types (task H14, 2026-11-19)

R-209 (operator, 2026-11-19) approves Section 4 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md) as the text of the container work types for a security review; it becomes version 0.4 of contract K10 when the review has no finding that he has not decided. A separate reviewer agent did the review on 2026-11-19. It got Sections 4.1 to 4.3 of the proposal as one file, the contract [work-route.md](../contracts/work-route.md) version 0.3, K8 and the entries SF-003 to SF-014. It was told not to read the proposal itself, which holds the judgement of the session that wrote the text, and it says that it did not. No code exists, so each entry is about the text. The entries below are the text of the reviewer; only the identifiers were changed, from its provisional numbers to SF-015 to SF-033, and a line "State" was added to each.

The reviewer found 19 weaknesses: 7 of severity High, 10 Medium and 2 Low. The largest: the profile `contained` is a list of refused things, and many keys of Compose that it does not name give the rights of the machine (SF-015). Thus the sentence of the proposed text, that a file of the profile `contained` cannot ask for the rights of the machine, is not true as written.

Two facts of Docker were checked by the reviewer against public documentation (a named volume of the `local` driver calls `mount` with the options of the file; `--volumes-from` copies the volume definitions of a different container). Each other behaviour of Docker or Compose in the entries is marked "not verified" where it was not checked.

The operator answered the eight choices on 2026-11-19 (R-226 to R-233), and each entry has an "Update" in its State line. The session that wrote the corrected text then wrote here that no entry had a finding that he had not decided. A second read by a separate reviewer on the same day says that this is not true: see "The second read of the container work types" below. SF-019, SF-020 with SF-033, and SF-031 still have a part that he has not decided, and the corrected text has new weaknesses (SF-034 to SF-048). Two parts are Accepted against the recommendation: the update of an adopted stack (SF-019, R-232) and the secrets of an application before the key of the device (SF-026, R-231). Before his answers this paragraph said: eight choices need the operator. They were the open decisions OD-HOST-14 to OD-HOST-21 of [hosted-applications-plan.md](plans/hosted-applications-plan.md), each with the options and the recommendation of the reviewer. The text of the reviewer for them:

1. **SF-018, how the daemon holds the right to use Docker.** Options: (A) the user of the daemon is in the group `docker`: simple; a compromise of that user or of the daemon is a compromise of the machine, and the profile protects only against an honest daemon. (B) a small helper that runs as root, holds the profile, the switch and the lists, does the check of 6.4.3 and is the only program that speaks to Docker; the daemon that speaks to the hub has no right to Docker. (C) rootless Docker for Anima's applications only: the limit is the kernel, but adopted projects and other containers are out of reach. Recommendation: B. With A, write in Section 3 that the switch makes the user of the daemon an administrator, and do not offer the profile as a control against a hub that is not trusted.
2. **SF-020, SF-021, SF-022, the scope of the container types.** Options: (A) each container of the machine, as the text; (B) only applications of Anima and adopted projects, with a setting "All containers" at the machine, off by default. Recommendation: B. The adopted list has no meaning with A.
3. **SF-021, removal of volumes with a hosted hub.** The actor rule is in the hub only. Options: (A) accept that a person who controls the hub can delete the data of each application; (B) a setting at the machine, off by default, "The hub may delete volumes"; (C) wait for the key of the device (W7) and a signature of the operator on such an item. Recommendation: B now, C with W7.
4. **SF-019, `adopted_apply` with no profile and with `pull`.** Options: (A) as the text, with the recorded paths of SF-019; (B) no `pull` for an adopted project; (C) the owner sets `pull` for each adopted project at the machine. Recommendation: C, off by default.
5. **SF-027, published ports and the network of a container.** Options: (A) each port on each address, as the text; (B) `127.0.0.1` by default and all addresses by a setting at the machine. Recommendation: B. The reach of a container into the local network and the overlay network cannot be closed in this version; it must be said in Section 3 and accepted.
6. **The profile `full` at all (Section 3, 6.4.3).** With `full`, each API key and each agent that can make `application_apply` can become the administrator of the machine, and the text has no actor rule for it. Options: (A) keep `full`, and the hub makes an `application_apply` for a `full` machine only for a login or a browser session; (B) no `full` in this version: a file that needs more goes through adoption at the machine. Recommendation: B; `adopted_apply` already serves the owner who wants a file with no limit.
7. **SF-031, images by tag.** Options: (A) accept tags; (B) a digest for each recipe of the catalogue, tags for the files of the operator. Recommendation: B.
8. **SF-026, `application_apply` before task W7.** A stolen daemon token of the machine gets the environment file. Options: (A) accept until W7; (B) no `environment_file` through the route before W7 on a machine that the operator does not own alone. Recommendation: B, the same condition as R-186.

What the reviewer checked and found sound:

- `container_action` and `container_follow` take only a full identifier of 64 hexadecimal characters that the engine must have; there is no name, no short form, no `kill`, `pause` or `remove`. No injection through that member.
- The daemon starts `docker` with a list of arguments and no shell; no container type takes a path or a command line as a member of `parameters`.
- `file_not_permitted` reports a fixed code and no text of the file; the results (`health`, the counts of the prune, `data_not_restored`) are fixed codes and numbers, as Section 7 asks.
- The check of the machine is named as the control and the check of the hub as a courtesy. That order is correct (the fault of the hub check is SF-023).
- `adopted_apply` has no `down` and does not change the file; the hub names no path in any type.
- The project name has a fixed prefix that the hub does not choose (the fault is the length, SF-028).
- The SHA-256 of the two files binds the item to the file that the hub sent, and gives the log of the machine a value to record. It is not a control against a person who controls the hub, and the text does not claim that it is.
- The log of `container_follow` takes the rules of Section 7 (control characters, line limit, 2 MiB), and no MCP tool returns it; the rest of SF-010 is unchanged and not reopened.
- No type exists for `exec`, a terminal, or reading a file of a volume; the terminal is left to its own review (the limit of that statement is SF-031 c).
- SF-004 (the link port), SF-005, SF-008, SF-009, SF-011 and SF-014 are not reopened by the new text, apart from what SF-018, SF-026, SF-029 and SF-033 name.

### SF-015: The profile `contained` is a list of refused things, and many keys of Compose that are not in it give the rights of the machine

Requirements: task H14; the proposed text of the container work types, Section 6.4.3; Section 3 (the new paragraph). Severity: High.

What it is: The table refuses seven groups. Each key that the table does not name is permitted. Compose has many more keys, and each new version of Compose adds keys. The daemon reads the file with the Compose program of the machine, so a newer Compose gives a final form with keys that the daemon does not know. The sentence "such a file cannot ask for the rights of the machine" is not true with this table.

Where: Section 6.4.3, the table and the sentence "A named volume, a published port and a network of the project are permitted". The rules speak only of "a service"; no rule speaks of the top-level `volumes`, `networks`, `secrets`, `configs`, `name`, `include`.

Effect, and who can cause it: A person who controls the hub, and an API key or MCP tool if the hub lets it make `application_apply` (the text has no rule), on a machine with `contained`. Concrete ways:

- A named volume with `driver: local` and `driver_opts` `type: none`, `o: bind`, `device: /` mounts each path of the machine. With `type: ext4`, `device: /dev/sda1` it mounts a disk. With `type: nfs` or `cifs` it mounts a remote share. This passes `bind_outside` and `docker_socket`. (Verified in part: the Docker documentation shows the block device and says that the driver calls `mount`.)
- `volumes_from: ["container:<name>"]` gives each mount of a different container of the machine, also its bind mounts. If one container of the machine has the Docker socket (Portainer, Traefik, Watchtower), the service gets the socket. It also gives the data of each other project. (Verified in part.)
- A top-level volume with `external: true` and a `name` mounts the volume of a different project.
- `device_cgroup_rules: ["b *:* rwm"]`. The default capabilities of Docker include `MKNOD`, so the container makes a node of the disk and reads and writes it. `privileged` names only "a device", an implementer will read that as `devices`. (Not verified.)
- `pid: "container:<id>"`, `ipc: "container:<id>"`, `network_mode: "container:<id>"` or `"service:<x>"`. `host_namespace` names only the namespaces "of the machine". With the process list of a different container the service reads `/proc/<pid>/environ` and `/proc/<pid>/root` of it. (Not verified.)
- `security_opt` with `systempaths=unconfined` or `label=disable`. The code `security_off` names three examples and the judgement "turns a protection off".
- `gpus`, `deploy.resources.reservations.devices`, a CDI device name, `runtime`, `cgroup: host`, `cgroup_parent`, `userns_mode: host` (the text says "the user list", which is not a term of Docker), `uts: host`, `sysctls`, `oom_score_adj: -1000`, `use_api_socket` (a newer key that gives the socket of the engine to the service; not verified), `provider` (Compose starts a program of the machine, not a container; not verified), `models`.
- A top-level network with `external: true` (the network of a different project), with the driver `macvlan` or `ipvlan` and a `parent` interface, or with `driver_opts` such as `com.docker.network.bridge.name`.
- `secrets` and `configs` with `environment:` read a variable of the process that runs Compose, which is the daemon.
- `logging` with a driver that sends lines to an address (`syslog`, `gelf`, `fluentd`).
- A top-level `name` changes the project name if the daemon does not give `-p` (the text does not say that it does).

Mitigation now: The rules are applied to the final form, which is correct. The list itself is the fault.

Proposed change: Replace the table of refused things by a list of permitted things, with the rule of Section 5 ("a daemon refuses a member that it does not know"):

"With the profile `contained` the daemon refuses a file whose final form has a key, at any level, that is not in the list below, or a value that breaks its rule (`file_not_permitted`, code `key_not_permitted`). The list is fixed in the daemon program. Services: `image`, `command`, `entrypoint`, `environment`, `restart`, `depends_on`, `healthcheck`, `user`, `working_dir`, `hostname`, `stop_signal`, `stop_grace_period`, `read_only`, `tmpfs`, `init`, `cap_drop`, `expose`, `mem_limit`, `cpus`, `pids_limit`, `labels` (no key that starts with `com.docker.`), `logging` (driver `json-file` or `local` only), `security_opt` (only `no-new-privileges:true`), `ports` (rule of SF-027), `volumes` (type `volume` with a volume of this file, or type `bind` with the rule of SF-016; no other type), `networks` (networks of this file only). Top level: `services`; `volumes` with no `driver`, no `driver_opts`, no `external` and no `name`; `networks` with no `driver` other than `bridge`, no `driver_opts`, no `external`, no `name`; `secrets` and `configs` with `content`, or `file` below the folder of the application. `name`, `include`, `extends` with `file`, and each other key are refused. The daemon always gives the project name and the file path as arguments."

Correct the sentence of Section 3 only after this change.

Confirmed from the text; each named way depends on Docker behaviour as marked.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): R-228: no profile `full` in the first version. The list of refused things is replaced by a list of permitted things (Section 4.5). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: corrected in part: SF-034, SF-036, SF-037, SF-038.

### SF-016: A bind path below the folder of the application passes the rule with a symbolic link, and a container can write the Compose file that the daemon will start

Requirements: task H14; the proposed text of the container work types, Sections 6.4.3 (`bind_outside`, `file_outside`), 6.4.4, 6.4.7. Severity: High.

What it is: The folder of an application holds the Compose file, the environment file, the kept files of earlier versions and the bind mounts. A container is root in its bind mount (Docker has no user remap by default). The text does not say that the path check follows links, and it does not refuse a bind mount of the folder itself.

Where: Section 6.4.3, "A bind mount whose path on the machine is not below the folder of the application"; Section 6.4.4, "The folder holds the Compose file, the environment file, and the bind mounts".

Effect, and who can cause it: (a) A person who controls the hub, in two items, on a `contained` machine. Item 1: a service with the bind mount `./d:/d` and the command `ln -s / /d/x`. Item 2: a service with the bind mount `./d/x:/host`. The text of the path is below the folder; Docker follows the link and mounts `/`. (b) The author of an image, with a recipe that binds `.` or a folder that holds the files: the container changes `compose.yaml`, the `.env` file, a kept earlier file, or adds `compose.override.yaml`. The next `application_back`, the next start by the daemon, or the "ordinary `docker compose` command" of the owner then starts a file that no check saw. (c) The author of an image and a local user: the container writes a set-user-ID file of root in its bind mount; a local user who can reach the folder runs it. The text sets the access only for the environment file, not for the folder.

Mitigation now: None in the text.

Proposed change: Section 6.4.4: "The folder of an application has two parts. `files/` holds the Compose file, the environment file and the kept files; no mount can name it. `binds/` holds one folder for each bind mount. A bind mount of the profile `contained` names exactly `binds/<name>`, where `<name>` is 1 to 64 characters of `a-z`, `0-9`, `-`, `_`; a longer path is refused. The daemon makes that folder itself, and directly before the start it checks, without following a link, that it is a real folder below a real `binds/`. The top folder of all applications is owned by the user of the daemon (or root) and has no access for the group or others. The daemon gives the path of the Compose file as an argument, so that no override file is read." Add to 6.4.3 that the check of a path is on the real path, not on its text. Say that the owner must not run `docker compose` in `files/` with files that he did not read, or drop the sentence "An ordinary `docker compose` command in that folder works".

(a) depends on Docker following a link in a bind source: not verified, but well known. (b) and (c) are confirmed from the text.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): The folder has `files/` and `binds/` (Section 4.6). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: corrected in part: SF-038.

### SF-017: The check and the start do not read the same input

Requirements: task H14; the proposed text of the container work types, Sections 6.4.2, 6.4.3. Severity: High.

What it is: The daemon checks "the final form" and then starts `docker compose up`, which reads the file again. The text does not say that the two readings have the same input. The SHA-256 covers only the main file.

Where: Section 6.4.3, first paragraph; Section 6.4.2, "The machine checks the file ... before it writes anything".

Effect, and who can cause it: A person who controls the hub, or the author of an image with a bind mount. Ways:

- `include`, `extends: file:` or `env_file` name a file in a bind mount. A container of the earlier version, which still runs, changes that file after the check.
- `include` with a remote source (a Git or OCI address, where Compose permits it; not verified) gives one content to the check and a different content to the start.
- A variable `${X}` of the file comes from the `.env` file and from the environment of the process. If the check runs in a different folder, with a different environment, or before the environment file is written ("before it writes anything"), the final form of the check is not the final form of the start. Example: `privileged: ${P:-false}`.
- The `.env` file can set `COMPOSE_FILE`, `COMPOSE_PROFILES` and `COMPOSE_PROJECT_NAME` (not verified). A service with `profiles` is not in the default final form, and the owner or a later command can start it.
- The text does not say what "the environment file" is: the `.env` file that fills variables of the Compose file, or a file that `env_file` names. An implementer must guess.
- A variable of the file also reads the environment of the daemon, so a file can copy a variable of the daemon into a container.

Mitigation now: The rule is applied to the final form. That is necessary and not sufficient.

Proposed change: Section 6.4.3: "The daemon makes the final form one time, with all profiles on, in the folder `files/`, with an empty environment and the environment file of the item as the only source of variables. It refuses a file whose reading needs a file outside `files/` or an address. It refuses an environment file that sets a name that starts with `COMPOSE_` or `DOCKER_`. It applies the rules to that final form, writes the final form to `files/`, and starts the project from the final form only, with the project name and the file path as arguments and the same empty environment. The log of the machine records the SHA-256 of the final form." Section 6.4.4 then says that the file in the folder is the final form (this changes "Anima keeps no ... private form": the final form is still a plain Compose file). Define "environment file" in Section 6.4.2.

Confirmed from the text; the single ways depend on Compose behaviour as marked.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): One final form, made one time; the start reads only it (Section 4.5). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: corrected in part: SF-034, SF-042.

### SF-018: The right to use Docker makes the user of the daemon an administrator of the machine, and the profile is a restraint of the same program

Requirements: task H14; the proposed text of the container work types, Section 13, W1-P6; Section 3 (two new rows); K8 Sections 1 and 2. Severity: High.

What it is: On Linux the right to use Docker is membership of the group `docker` or root. Each is the right of the administrator. K8 says that the daemon runs as a user, that its token is in a file of that user, and that "a program of the same user ... can also read the token store". After the switch goes on, each program of that user can use Docker with no profile. The profile, the switch and the adopted list are then checks inside a program that already holds the full right. Three more gaps: (1) the text says that the administrator is needed for the switch, but not for the profile `full` and not for the adopted list; (2) "setting the switch off takes the right back" is not true for a process that runs (a group stays until the process ends) and not possible where the user owns the socket (Docker Desktop on a Mac, rootless Docker); (3) the text does not say what happens to the switch, the profile and the adopted list when the daemon is enrolled at a different hub. `anima-daemon enrol --hub` is a command of the user of the daemon.

Where: W1-P6; Section 3, the row "If the machine takes container work"; K8 Section 2, the token file.

Effect, and who can cause it: (a) A program of the user of the daemon (a faulty program, a job if W2 fails): administrator of the machine. (b) A fault in the daemon that a hub or a Compose file can reach (the daemon now parses 256 KiB of YAML from the hub and the output of Docker): administrator, not a user. (c) A local user who is not the administrator and who runs the daemon: after the administrator set the switch on, that user enrols the daemon at a hub of their own and, with `full` or with SF-015, becomes the administrator. (d) A person with a stolen daemon token cannot make an item, but can claim the items of that machine and get the environment file (SF-026).

Mitigation now: W1-P6 names the question and gives it to task W2. The text gives no limit.

Proposed change: Decide W1-P6 before the contract is accepted, not in W2; the contract cannot be judged without it. The choice is the owner's (see the list below). Whatever the choice, add to Section 3: "The switch 'Manage applications', the profile and the list of adopted projects are in a file that only the administrator of the machine can write; the daemon reads it. They are bound to the origin of the hub and the device identifier at the time they were set. An enrolment at a different origin, or as a different device, sets the switch off, the profile to `contained` and the list to empty." And add to the paragraph of Section 3: "On a machine whose switch is on, a person who controls the user of the daemon is the administrator of the machine."

Confirmed from the text and from K8. The statement on the group `docker` is general Docker knowledge.

State: Open. The text is a proposal and no code exists. It needs a decision of the operator: OD-HOST-14 of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Update, 2026-11-19, after the answers of the operator (R-226 to R-233): R-226: a separate program with the rights of the administrator is the only one that talks to Docker; the settings are bound to the hub and the device (Sections 4.1 and 4.2). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: each program of the user of the daemon can ask the applications program with no hub (SF-039); OD-HOST-24.

### SF-019: `adopted_apply` takes the path of the file from labels that each user of Docker can write, and runs it with no profile

Requirements: task H14; the proposed text of the container work types, Section 6.4.5. Severity: High.

What it is: The adopted list holds only project names. The path of the file comes from the labels `com.docker.compose.project.config_files` and `working_dir` of a container at the time of the item. Each party that can make a container can write those labels. The file at that path, and its `.env`, its includes and its `build` folders, can be writable by a user who is not the administrator. The profile does not apply, on the reason "the file is the file of the owner"; the daemon cannot know that.

Where: Section 6.4.5, second and fifth items.

Effect, and who can cause it: (a) A local user who can write the folder of an adopted project (a project in a home folder or a shared folder, started one time by the administrator): the user changes the file to ask for `privileged`, then waits for the next `adopted_apply`, or asks for it through the hub. Effect: administrator. (b) A party that can make one container with the label of an adopted project name and a path of its choice. If a file of `application_apply` can set those labels on a service (Compose puts its own labels last, as far as I know; not verified), a person who controls the hub goes from `contained` to no limit. (c) A person who controls the hub, with `pull: true`: the adopted project gets the image that the registry has now. If that project has the Docker socket, the author of that image, or a person who took the tag, is the administrator. (d) `up` applies a file that the owner changed and did not yet want to apply, and builds a `build` section.

Mitigation now: The owner adopts by name at the machine. `down` does not exist.

Proposed change: "At adoption the daemon records, for each project, the real path of each Compose file and of the project folder, as the labels give them at that time, and shows them to the owner. `adopted_apply` uses the recorded paths, never the labels of the time of the item. It refuses the item when a recorded file, or a folder above it, can be written by a user other than root or the user that adopted it (`not_adopted`). It gives the paths and the project name as arguments. `up` never builds (`--no-build`)." Add to 6.4.3 that a label whose key starts with `com.docker.` is refused in each profile. For `pull` on an adopted project the owner must choose (list below).

(a), (c) and (d) are confirmed from the text. (b) depends on Compose behaviour that I did not verify.

State: Open. The text is a proposal and no code exists. It needs a decision of the operator: OD-HOST-17 of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Update, 2026-11-19, after the answers of the operator (R-226 to R-233): The paths are recorded at the adoption, `up` never builds, and a file that others can write is refused (Section 4.9). The part `pull` is decided by R-232: the operator accepts that the hub can make an adopted stack get and start new images. For that part the state is Accepted (R-232, 2026-11-19), with his reason: no setting for each stack; the screen says what an update does. The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: ways (a) and (d) are not corrected: a user who is not the administrator can still change the file of an adopted project (SF-040); OD-HOST-23. R-235 (2026-11-19): for ways (a) and (d) the state is Accepted: Anima does not check if the file of an adopted stack changed.

### SF-020: `container_action` works on each container of the machine, so the adopted list does not limit it, and an API key can stop the things that the daemon and the hub need

Requirements: task H14; the proposed text of the container work types, Section 6.4.1; Section 3 (the new paragraph). Severity: High.

What it is: The only test is that the identifier exists. The text gives no rule on which actor may make the item. The control `not_adopted` exists for `adopted_apply`, but `stop`, `start` and `restart` of the same containers need no adoption.

Where: Section 6.4.1.

Effect, and who can cause it: An API key, an AI agent through an MCP tool, or a person who controls the hub. (a) `stop` of the container of the VPN, the DNS, the reverse proxy or the link of the machine: the machine loses its network and the daemon cannot reach the hub; only a person at the machine can correct it. (b) Where the hub and its PostgreSQL run in Docker on a machine with the daemon: `stop` of the database of the hub. No item can then start it again. (c) `stop` of the isolation of a `build` or a `runner` item, if task W2 uses the same Docker (the text does not say). (d) `start` of a container that stopped: a one-time container runs its command again (a migration, a restore, a clean-up, a stopped `--privileged` tool). (e) An agent that reads text that is not trusted (SF-010) can be led to do each of these.

Mitigation now: The identifier is full and checked; there is no `kill`, `pause` or `remove`. The Section 3 paragraph says that a person who controls the hub "can stop each container".

Proposed change: The owner chooses the scope (list below). My proposal: "`container_action` works only on a container of an application that Anima installed, or of an adopted project (the daemon reads the project label and checks it against its own records). Each other container is refused (`not_adopted`), unless the owner set 'All containers' at the machine. The daemon holds a list of protected containers that the owner sets at the machine; it refuses each item for them. `start` is permitted only for a container whose restart policy is not `no`, or that Anima installed." And in the hub requirements: which actor kinds may make each container type.

Confirmed from the text.

State: Open. The text is a proposal and no code exists. It needs a decision of the operator: OD-HOST-15 of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Update, 2026-11-19, after the answers of the operator (R-226 to R-233): R-227: only applications of Anima and adopted projects, with "All containers" at the machine; protected containers; the rule for `start` (Sections 4.7 and 4.8). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: which actor may ask for each type is not decided: OD-HOST-22. R-234 (2026-11-19) decides which actor may ask for each type.

### SF-021: `docker_prune` and `application_remove` let an API key delete each container of the machine, and the rule for volumes is only in the hub

Requirements: task H14; the proposed text of the container work types, Sections 6.4.6, 6.4.8. Severity: High.

What it is: `docker_prune` with `containers` removes each stopped container of the machine, not only those of Anima. With `container_action` `stop` first (SF-020), an API key or MCP tool removes each container: its writable layer, its log, and for a container made with `docker run` its whole configuration. The rule "`volumes` only for a login or a browser session" is a rule of the hub; the machine cannot see the actor kind. The text does not say if `images` means images with no tag or each image with no container, and if `volumes` means anonymous volumes or each volume with no container.

Where: Section 6.4.8; Section 6.4.6, first item.

Effect, and who can cause it: An API key or an AI agent: each container of the machine is deleted, and each image, also the images that `keep` holds for `application_back` (they have no container). A person who controls the hub: the same, and then `volumes`, which deletes the data of each project of the machine, also of projects that the owner did not adopt. This is more than the Section 3 paragraph says ("can stop each container").

Mitigation now: The hub rule for volumes. `application_remove` names only an application of Anima.

Proposed change: "`docker_prune` removes only things that have the project label of an application that Anima installed, or, for `images`, images with no tag and images that the daemon pulled for an application and no container uses. The daemon never removes an image that `keep` holds. `containers` and `volumes` of other projects need the setting 'All containers' of the owner at the machine. A volume is removed only by `application_remove` of its application." For a hosted hub, the owner must choose if removal of volumes needs a second control at the machine (list below). Define the two words exactly, with the Docker command and its flags.

Confirmed from the text; the meaning of the Docker commands is the undefined point.

State: Open. The text is a proposal and no code exists. It needs a decision of the operator: OD-HOST-16 (and OD-HOST-15) of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Update, 2026-11-19, after the answers of the operator (R-226 to R-233): R-227 and R-230: the prune reaches only things of Anima; a volume goes only with its application and only with the setting "The hub may delete volumes" at the machine; the signature of the operator with task W7 (Sections 4.10 and 4.12). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-022: `container_follow` gives the hub the log of each container of the machine

Requirements: task H14; the proposed text of the container work types, Section 6.4.9. Severity: Medium.

What it is: The item names any container. The rules "only to a login or a browser session" and "the hub deletes the lines when the item ends" are rules of the hub. `tail: 200` sends old lines, not only new lines; the text gives `tail` no limit.

Where: Section 6.4.9.

Effect, and who can cause it: A person who controls the hub (with a hosted hub, not the owner): the logs of each container of the machine, also of projects that are not adopted, with the secrets that they hold, by one item after the other. An API key, if the hub lets it make the item: the lines leave the machine and are in the hub for 900 seconds, and the item holds the one slot of the machine (SF-029). The Section 3 paragraph does not name this power.

Mitigation now: The redaction and the character rules of Section 7; the hub rules above.

Proposed change: "`container_follow` works on the containers that `container_action` works on (SF-020). `tail` is 0 to 1,000. The hub makes the item only for an act with a login or a browser session." Add the power to the Section 3 paragraph: "can read the log of each such container".

Confirmed from the text.

State: Open. The text is a proposal and no code exists. It needs a decision of the operator: OD-HOST-15 of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Update, 2026-11-19, after the answers of the operator (R-226 to R-233): R-227: the scope of Section 4.7; `tail` has a limit; only a login or a browser session (Section 4.13). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-023: The check of the hub reads the files and the addresses of the hub

Requirements: task H14; the proposed text of the container work types, Section 6.4.3, last paragraph. Severity: Medium (High for a hosted hub that has more than one operator).

What it is: "The hub applies the same rules" to the final form. To make the final form, the reader opens each file that `include`, `extends`, `env_file`, a secret `file` or a config `file` names, and can get a remote include. On the hub those paths are paths of the hub.

Where: Section 6.4.3, "The hub applies the same rules before it makes an item".

Effect, and who can cause it: An operator of a hosted hub, an API key, or an agent that can send a Compose file. `env_file: /proc/self/environ` or a path of a secret of the hub goes into the final form or into an error text that the editor shows (HOST-022). A remote include makes the hub send a request to an address in its own network.

Mitigation now: None in the text.

Proposed change: "The hub checks the text of the file only. It refuses, before it reads anything, a file with `include`, `extends` with `file`, `env_file`, or a `file` of a secret or config that is not a relative path with no `..`. It opens no file and no address for the check, and it shows no text of an error of the reader."

Confirmed from the text; it depends on how the hub makes the final form.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): The hub checks the text only and opens no file (Section 4.5). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-024: The reader opens files outside the folder before a rule refuses them, and the text does not say what the log of an `application_apply` holds

Requirements: task H14; the proposed text of the container work types, Sections 6.4.2, 6.4.3, Section 7 (log). Severity: Medium.

What it is: `file_outside` is applied to the final form, thus after the reader opened `env_file: /home/<user>/.ssh/id_ed25519` or a file of the daemon. The report has a fixed code, but the text does not say if the output of the Compose program goes into `log.text` of the item. An error of the environment reader can quote the line that it could not read (not verified).

Where: Section 6.4.3, first paragraph; Section 7, "Log" has rules for `build` and `runner` only.

Effect, and who can cause it: A person who controls the hub, or an API key that can make the item: lines of a file that the user of the daemon can read reach the hub in the log of the item. The redaction finds only known patterns.

Mitigation now: "The report names the rule by a fixed code, never text of the file."

Proposed change: Section 7: "For a container type other than `container_follow`, the log holds only lines of the daemon: the step, the fixed code, the identifier of each image. It holds no output of the Docker program." Section 6.4.3: "Before it gives the file to the reader, the daemon refuses a file that names a path that is absolute or has `..`" (with SF-017, a file outside `files/` is never opened).

Confirmed from the text; the content of the error text is not verified.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): No output of Docker in the log of an item; no path outside `files/` is opened (Sections 4.3 and 4.5). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: corrected in part: SF-034.

### SF-025: `application_back` starts a file that the profile of today did not check, and the text does not say how it sets the images

Requirements: task H14; the proposed text of the container work types, Section 6.4.7; Section 6.4.2 (`keep`). Severity: Medium.

What it is: The item brings back "the Compose file and environment file of that time". The text does not say that the daemon applies the profile again. It does not say how the project gets the earlier image identifiers: a change of the file, or a new tag on the old image.

Where: Section 6.4.7.

Effect, and who can cause it: (a) An API key or a person who controls the hub: a machine was `full`, the owner set it back to `contained`; `application_back` starts the earlier file with its `privileged` service. The same after an update of the daemon with a new rule. (b) If the daemon sets the tag `name:tag` on the old image, each other project of the machine that uses that tag gets the old image at its next start. (c) The kept file is in the folder, so SF-016 (b) applies. (d) The item brings an application back to an image with a known fault (as SF-014). (e) `docker_prune` with `images` removes the kept images (SF-021).

Mitigation now: The identifiers of the images are kept, not the tags. `data_not_restored` is said.

Proposed change: "`application_back` applies the rules of the profile of the machine at that time to the kept file, as `application_apply` does, and records the profile. The kept files are in `files/` and no mount can name them. The daemon starts the earlier images by identifier in a copy of the final form; it sets no tag. One `application_back` goes back one step; a second one is refused until the next `application_apply`."

Confirmed from the text.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): The rules are applied again, one step back, by identifier (Section 4.11). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-026: The environment file breaks three rules of Section 8, and the device list of SF-006 does not protect it

Requirements: task H14; the proposed text of the container work types, Section 8 (two new purposes); Sections 6.4.4, 6.4.7, 9. Severity: Medium.

What it is: Section 8 says that the machine "writes the value to no file outside the isolation", "deletes the value when the step has it", and asks "only after the isolation exists". An item of the kind `host` has no isolation, and the environment file stays in the folder, with the copies of earlier versions for `application_back`. The table says "Life: the item", which is not true. The control of SF-006 (the operator names the devices of a project) becomes "the one machine of the application": a stolen token of that machine passes it. The text does not say what `project` and `repository` of the `Item` are for a container type.

Where: Section 8 of the proposed text; Section 6.4.4, "Only the daemon and the administrator of the machine can read the environment file"; Section 9, "if it made one outside the folder".

Effect, and who can cause it: A person with the daemon token of the machine (SF-018 says who can read it): they send claims in place of the daemon, hold the next `application_apply`, and get the environment file with each secret of the application. This reopens SF-006 for a new purpose; task W7 (the key of the device) is the planned control and is not built. Each user of the machine with the right to use Docker reads the same values with `docker inspect`; "only the daemon and the administrator" is thus not true where a different user has that right.

Mitigation now: The file goes to the holder only, one time for one attempt, with an audit entry.

Proposed change: Section 8: "For an item of the kind `host`, the rules 'no file outside the isolation' and 'deletes the value' do not apply to `compose_file` and `environment_file`: the machine keeps them in `files/` of the application, with mode 0600, for the life of the application and of its kept versions. `application_remove` deletes them in each case, not only with `volumes` true." Change "Life" to "The application". Say that the values are also readable by each user of the machine who can use Docker. Say that an item of a container type has `project` null and no `repository`, and that the daemon refuses one that has them. Record that W7 must come before a machine that the operator does not own alone takes `application_apply`.

Confirmed from the text.

State: Open. The text is a proposal and no code exists. It needs a decision of the operator: OD-HOST-21 of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Update, 2026-11-19, after the answers of the operator (R-226 to R-233): The text says the true life of the two files and what a stolen token gets (Section 4.3). The part "before task W7" is decided by R-231: the operator accepts that, until task W7, a stolen daemon token of a machine yields the secrets of the applications of that machine. For that part the state is Accepted (R-231, 2026-11-19); task W7 is the planned correction. The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-027: A published port and the network of a container are permitted with no rule

Requirements: task H14; the proposed text of the container work types, Section 6.4.3 ("a published port ... permitted"). Severity: Medium.

What it is: A `contained` file can publish each port on each address of the machine, and its containers have the network of the machine.

Where: Section 6.4.3.

Effect, and who can cause it: A person who controls the hub; the author of an image. (a) A published port of Docker passes the firewall of the machine on Linux (`ufw`, `firewalld`; not verified here, well known), so a service is open to the network of the machine. (b) A port on `127.0.0.1` takes the place of a local service that is not running, and local programs trust it. K8 Section 1 names this class for the old port of the link. (c) A container reaches the local network, the overlay network of Anima, the services of the machine on the gateway address and, on a cloud server, the metadata address. The default capability `NET_RAW` lets it send false ARP answers on its bridge. For a job, SF-004 asked for "no loopback address, no link interface and no private range"; an application has no such rule.

Mitigation now: None in the text. To host an application is to give it a network; the question is what the text says and what the default is.

Proposed change: "With `contained`, a published port names a port of the machine from 1024 to 65535 and no address, or the address `127.0.0.1`; the owner sets at the machine if a port is published to all addresses. The daemon adds `cap_drop: [NET_RAW]` to each service, or refuses a file that does not have it." Add to the Section 3 paragraph: "The containers of such a file can reach each address that the machine can reach, and can open a port of the machine." The default is the owner's choice (list below).

Confirmed from the text; the firewall behaviour is not verified.

State: Open. The text is a proposal and no code exists. It needs a decision of the operator: OD-HOST-18 of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Update, 2026-11-19, after the answers of the operator (R-226 to R-233): R-229: a port only on the machine itself unless "Open to the network" is set at the machine; no `NET_RAW` (Section 4.5). The operator was told that a container can reach what the machine can reach on the local network and on the network of Anima, and selected with that sentence in front of him (R-229). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-028: The project name is the first 12 characters of a UUID, and the form of the UUID has no rule

Requirements: task H14; the proposed text of the container work types, Sections 6.4.2, 6.4.4, 6.4.6. Severity: Medium.

What it is: The example UUID (`0192f6b0-…`) is of version 7. Its first 12 characters are 8 hexadecimal digits, a hyphen and 3 digits: only time. Two applications that the hub makes in the same 65 seconds have the same project name; with 12 hexadecimal digits, in the same millisecond. A person who controls the hub can also choose two UUIDs with one prefix. The folder is named by the full UUID, so the two applications have two folders and one project. The text does not say that the daemon checks the form of `application` before it makes a path from it.

Where: Section 6.4.2, first item; Section 6.4.4.

Effect, and who can cause it: With an honest hub: `application_apply` of the second application removes or replaces the containers of the first (Compose removes containers that the file no longer names, if the daemon uses that option; undefined), and `application_remove` of one removes the volumes of the two. With a hub that sends `"application": "../../x"` and a daemon that does not check: a path outside the folder of the applications.

Mitigation now: Section 5 `member_unknown` refuses "a value that breaks a rule of this contract", but no rule is written for this member.

Proposed change: "`application` is a UUID in the form of 36 characters, lowercase; the daemon refuses each other value. The project name is `anima-` and the 32 hexadecimal digits of the UUID. The daemon refuses an `application_apply` whose project name exists with a different folder."

Confirmed from the text.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): The form of the UUID and a project name of all 32 digits (Section 4.8). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-029: The limits of an item do not apply to the containers that it starts, and one item holds the one slot of the machine

Requirements: task H14; the proposed text of the container work types, Sections 6.4.2, 6.4.9; Section 3 ("The limits of an item"), Section 4 (one slot). Severity: Medium.

What it is: `limits.memoryBytes` and `limits.diskBytes` are for the item. The containers stay after the item and have no limit: no memory limit, no process limit, no limit on the size of the pulled images. A `container_follow` holds the slot for up to 900 seconds, and an `application_apply` for `limits.seconds`.

Where: Section 6.4.2 (`limits.seconds`), Section 6.4.9.

Effect, and who can cause it: A person who controls the hub, an API key, or the author of an image: the disk of the machine is full, or its memory, and the machine of a person stops to be usable. An API key with one `container_follow` after the other holds the slot, so no `build`, no `runner` and no `container_action` (a `stop` that the operator needs now) runs on that machine. The text does not say if the device policy (USE-009: quiet hours, mains power) and the state `unclean` refuse a `container_action`.

Mitigation now: None in the text.

Proposed change: "An item of a container type does not use the slot of jobs. A machine runs one item that changes Docker at a time and, apart from it, at most two `container_follow` items. `container_action` with `stop` is never refused for `policy` or `unclean`. Before a pull the daemon refuses the item when the free disk is below its own limit (`limit_disk`). With `contained`, each service must have `mem_limit` and `pids_limit`, or the daemon sets its own values."

Confirmed from the text.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): No job slot; limits of memory and processes; the free disk; `stop` is never refused for the policy (Sections 4.3 and 4.5). The change of the slot is a change of Section 4 of K10, which the owner of that contract must take. The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: corrected in part: SF-044, SF-047.

### SF-030: To set the switch off, or the profile back to `contained`, does not change what runs

Requirements: task H14; the proposed text of the container work types, Section 3 (two new rows); Section 9. Severity: Medium.

What it is: The text says what the daemon refuses when the switch is off. It does not say what happens to the containers that items started. With `restart: always` they start again at each start of the machine. A service that was started under `full` stays privileged after the owner sets `contained`, and `container_action` still starts it.

Where: Section 3, the two new rows; Section 9, "A container that the item started is not deleted".

Effect, and who can cause it: A person who controls the hub, before the owner sets the switch off: code of their choice continues on the machine. The owner believes that "off" ends it.

Mitigation now: None in the text.

Proposed change: "When the owner sets the switch off, or the profile from `full` to `contained`, the machine shows each application that Anima installed, with the profile of its last apply, and asks if it stops them. `container_action` refuses `start` and `restart` of a container of an application whose last apply was under `full` while the profile is `contained`." Say in the text that a container continues after the switch goes off unless the owner stops it.

Confirmed from the text.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): The text says that a container continues, and the machine asks (Section 4.2). The part about `full` no longer applies (R-228). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-031: An image is named by a tag, and a file can start each image that the machine has or can pull

Requirements: task H14; the proposed text of the container work types, Section 6.4.2 (`pull`), Section 6.4.3. Severity: Medium.

What it is: The SHA-256 fixes the Compose file, not the images. `image: name:tag` is what the registry gives at the time of the pull. The pull uses the registry logins of the user of the daemon. A file can name any image and give it a `command` or an `entrypoint` of the hub's choice.

Where: Section 6.4.2, fourth item; Section 6.4 ("No container type runs a command inside a container").

Effect, and who can cause it: (a) The author of an image, or a person who takes over its tag or its registry: new code on each machine at the next `pull: true`, with what the file permits. (b) A person who controls the hub: a service with a private image of the owner (one that is on the machine, or that the logins of the machine can pull) and a command that sends its files to an address. (c) The sentence "No container type runs a command inside a container" is true only for `exec`: `command`, `entrypoint`, `healthcheck.test` and `post_start` are commands of the hub in a container, and a health check is a scheduled command, which Section 4.3 says the route forbids.

Mitigation now: None in the text.

Proposed change: "A recipe of the catalogue names each image with a digest. The log of the machine records the digest of each image that an item started. With `contained`, the daemon pulls with no login of the machine, unless the owner named the registry at the machine." Correct the sentence of Section 6.4 to say what is true: the hub names the image, the command and the environment of each container through the Compose file.

Confirmed from the text.

State: Open. The text is a proposal and no code exists. It needs a decision of the operator: OD-HOST-20 of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Update, 2026-11-19, after the answers of the operator (R-226 to R-233): R-233: a digest for each recipe of the catalogue. The digest of each image in the log of the machine; a pull with no login unless the owner named the registry; the sentence of K10 Section 3 is corrected (Sections 4.3 and 4.8). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: way (b), an image that is already on the machine, is not corrected; the text change of SF-041 corrects it.

### SF-032: The log of the machine has no members for the container types

Requirements: task H14; the proposed text of the container work types, Section 9 (SF-012); Section 6.4.3. Severity: Low.

What it is: Section 9 lists the members of the entry for `build` and `runner`. The proposed text adds only "the profile with which each file was applied".

Where: Section 9; Section 6.4.3.

Effect, and who can cause it: A person who controls the hub. The owner cannot see afterwards which container was stopped, which file was applied, what was removed. This reopens SF-012 for the new types.

Mitigation now: The profile is recorded.

Proposed change: "For a container type the entry has: the type; the container identifier and the action; the application or the project; `fileSha256`, `environmentSha256` and the SHA-256 of the final form; `pull`, `keep`, `volumes`, `images`, `what`; the profile; the rule code of a refusal; the digest of each image started; the counts of what was removed. For `container_follow`: the container and the time, never a line."

Confirmed from the text.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): The members of the entry are listed (Section 4.3). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it.

### SF-033: Points that an implementer must guess

Requirements: task H14; the proposed text of the container work types, Sections 3, 4, 5, 6.4, 7. Severity: Low (each can become a fault of an implementation).

What it is, and where:

- The two switches. `Claim.switch` has one value, and the hub "always answers 204" to `off`. The text does not say if a machine with work off and "Manage applications" on takes container items, or the reverse.
- `kinds` of the claim: is `host` a member, and when.
- "The Docker of that machine" and "a remote Docker address is refused": no rule says how. `DOCKER_HOST`, `DOCKER_CONTEXT` and the current context of the configuration file of the user select the engine. The daemon must name one fixed socket path as an argument and say which engine it is when a machine has two (the system Docker and Docker Desktop, or rootless). On a Mac and on Windows the engine is in a virtual machine: "the rights of the machine" then has a different meaning, and the bind paths are shares of the home folder.
- A refusal "is not an attempt: the hub gives the item to a different machine". An application has one machine, and a container identifier has meaning on one machine.
- The lease and the lost hub (Section 7, SF-005): what an `application_apply` does when the 90 seconds pass in the middle of `up`; if a second attempt of `container_action` `restart` restarts a second time.
- If `application_apply` removes the containers that the new file no longer names.
- Which file `application_remove` uses to remove the project if the folder is gone, and what it does with files in a bind mount that root owns. What "the images that only this application used" means.
- `adopted_apply` with `pull: true` and `action: stop`: a combination with no meaning; refuse it.
- If the rules of 6.4.3 are applied when `pull` is false and the file is the same.
- The size of the `Secret` answer: Section 2 has limits for requests only; `compose_file` is 256 KiB in a JSON string.
- If the YAML reader has a limit for aliases (a file of 256 KiB can grow in memory).
- Which actor kinds may make each container type. The text has a rule only for `volumes`.

Mitigation now: None.

Proposed change: One sentence for each point in the section named. For the first: "`Claim` has a second member `applications`: `on` or `off`. The hub gives a container item only when it is `on`; the work switch does not apply to container types."

Confirmed from the text.

State: Open. The text is a proposal and no code exists. The proposed change is a change of the text, for the session that writes version 0.4; it needs no decision of the operator unless that session cannot make it. Update, 2026-11-19, after the answers of the operator (R-226 to R-233): Each point has its sentence (Sections 4.1, 4.3, 4.8 to 4.14). The corrected text is version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4. No code exists; the entry stays Open until its code exists and only the operator closes it. The second read of 2026-11-19 says: the actor table is not decided (OD-HOST-22) and the engine on a Mac is left open (SF-035, OD-HOST-25).

## The second read of the container work types (task H14, 2026-11-19)

After R-226 to R-233 the text was written again (version 3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4). A second separate reviewer agent read the new text against the entries SF-015 to SF-033 and the rulings. It got Sections 4.1 to 4.3 and 4.5 to 4.15 as one file, and not Section 4.4, which is the claim of the writer of where each finding is corrected. No code exists. The behaviour of Docker and Compose in these entries is from the knowledge of the reviewer and was not run; each such point is marked "not verified" by the reviewer.

The judgement of the reviewer, in its words: "Yes: SF-019 (ways a and d), SF-020 with the last point of SF-033 (which actor may ask for each type, Section 4.14), and SF-031 (way b, an image already on the machine). SF-018 has the consequence of SF-039 that no ruling states. SF-015, SF-016, SF-017, SF-024 and SF-029 are corrected only in part, but they need changes of the text (SF-034, SF-036, SF-037, SF-038, SF-042, SF-044, SF-047), not a decision."

The operator answered the five points on 2026-11-19 (R-234 to R-238). By R-237 the text does not become version 0.4 until the design of task H30 for a Mac exists and he has approved it. Before his answers this paragraph said: thus the condition of R-209 is not met: the text is not version 0.4 of the contract. Five points need the operator; they were the open decisions OD-HOST-22 to OD-HOST-26 of [hosted-applications-plan.md](plans/hosted-applications-plan.md). Two points that the reviewer put to the owner (an image that is already on the machine, SF-041; the labels of a file, SF-043) are taken as changes of the text, as the reviewer proposes, and need no decision unless he wants the wider form.

How the reviewer judged each first finding:

| Finding | Result | The sentence that corrects it, or what is missing |
| --- | --- | --- |
| SF-015 | In part (R-228 removes `full`) | "The applications program refuses a file whose final form has a key, at any level, that is not in this list, or a value that breaks its rule." Missing: the list has two levels only, so the keys below a permitted key are a guess (SF-036). The top-level `volumes` and `networks` rows are again written as "no X" (SF-037). Service keys `secrets` and `configs` are not in the service row, yet the top level permits them (SF-038). |
| SF-016 | In part | "A bind mount names exactly `binds/<name>` … Directly before the start it checks, without following a link, that it is a real folder below a real `binds/`." and "`files/` … No mount can name it." Missing: the top-level row permits `secrets`/`configs` with "`file` below `files/`", which is a mount that names `files/` (SF-038). |
| SF-017 | In part | "makes the final form one time … starts the project from that final form only … Thus the check and the start read one input." Missing: `include`, `extends` with a file and `env_file` cannot be refused on a final form, and a variable can carry a path past the check before the reader (SF-034). Compose reads `.env` of the folder at the start by default (SF-042). |
| SF-018 | In part (R-226) | "It has no right to use Docker, and is in no group that has it." and "Only the administrator of the machine can set them." Missing: the binding to the origin and the device has no way to be true (SF-039); the programs that the administrator program runs have no rule (SF-035). |
| SF-019 | In part; `pull` accepted (R-232) | "`adopted_apply` uses the recorded paths, never the labels at the time of the item." and "`up` never builds an image." Not corrected: way (a), because the text permits "the user that owned it at the adoption" to write the file where the reviewer wrote "the user that adopted it" (SF-040). Not corrected: way (d), `up` still applies a file that the owner changed. R-232 does not speak of (a) or (d). |
| SF-020 | Corrected in the text (R-227); the actor rule is not decided | "Each other container is refused (`not_adopted`)." and "`start` is permitted only for a container of an application that Anima installed, or whose restart policy is not `no`." The table of Section 4.14 gives each type to an API key and an MCP tool; no ruling decides that (Needs the owner, 1). |
| SF-021 | Corrected (R-227, R-230) | "`containers`: the stopped containers that have the project label of an application that Anima installed." and "The applications program refuses it unless 'The hub may delete volumes' is on." New contradiction: SF-045. |
| SF-022 | Corrected (R-227) | "`tail` is 0 to 1,000." and "The hub makes the item only for an act with a login or a browser session." New contradiction in Section 4.14: SF-046. |
| SF-023 | Corrected | "The hub checks the text of the file only: it opens no file and no address … and it shows no text of an error of a reader." |
| SF-024 | In part | "It holds no output of the Docker program and no text of a file." Missing: the check "before the reader opens anything" passes a path that a variable supplies (SF-034). The reader now runs as the administrator, so it can open more files than before. |
| SF-025 | Corrected | "applies the rules of Section 6.4.5 of today to the kept file" and "It sets no tag on an image." and "A second `application_back` is refused until the next `application_apply`." Kept images with "All containers" on: SF-045. |
| SF-026 | Corrected in the text; the part before W7 accepted (R-231) | "the machine keeps the files for the life of the application" and "The values of an environment file can also be read by each user of the machine who can use Docker." Wrong reference: Section 8 names "Section 6.4.4"; the files are in 6.4.6. |
| SF-027 | Corrected (R-229) | "With 'Open to the network' off, the address of the machine is `127.0.0.1`; a file that names a different address, or none, is refused." and "adds to each service `cap_drop: [NET_RAW]`". |
| SF-028 | Corrected | "The project name is `anima-` and the 32 hexadecimal digits of that UUID. The applications program refuses the item when a project of that name exists with a different folder." |
| SF-029 | In part | "An item of a container type does not use the slot of jobs." Missing: `mem_limit` and `pids_limit` are set only "when the service has none", so a file sets its own high value. `logging` has no size limit. An `application_apply` that waits for health for `limits.seconds` holds the one place for an item that changes Docker, so a `stop` waits. Contradictions with K10 0.3: SF-047. |
| SF-030 | Corrected | "To set 'Manage applications' off does not stop a container. … the applications program shows each application that Anima installed and asks if it stops them." The automatic reset at a new enrolment has no such question (Low). |
| SF-031 | In part (R-233) | "A recipe of the catalogue of Anima names each image by a digest" and "The pull uses no login of the machine, unless the owner named the registry at the machine." Missing: no way is named for "no login" (SF-041). Way (b) stays: a file can start an image that is already on the machine (SF-041). |
| SF-032 | Corrected | "For a container type the entry of the log of the machine has: the type; the container identifier and the action; … The applications program writes this log; the daemon and the hub cannot change it." |
| SF-033 | In part | Each point has a sentence, apart from two. The engine on a Mac is left open: "Task H30 says what the applications program is there." The actor table exists and is not decided (Needs the owner, 1). |

What the reviewer says needs the owner:

1. **The column "An API key or an MCP tool" of Section 4.14.** No ruling R-226 to R-233 decides it. It lets an agent, which can be led by text that is not trusted (SF-020 e), send a Compose file of its choice (`application_apply`), stop containers, prune, and make an adopted stack get new images. For the last, the table names R-232. R-232 speaks of "the hub" and has the condition that "the screen says" the sentence at each update; an API key has no screen.
2. **SF-019 way (d), and way (a) if SF-040 is not taken.** `up` applies a changed file of an adopted project with no rule. R-232 accepts `pull` and "no profile", not this.
3. **SF-039.** With R-226 B, each program of the user of the daemon can do what the rules permit with no hub and outside the rules for actors. The reviewer's text for option B said "the daemon that speaks to the hub has no right to Docker". That sentence is still true, but the effect is not stated in a ruling.
4. **SF-041, if the text is not changed.** The hub can start an image that is on the machine.
5. **SF-043, if the text is not changed.** A label of a file from the hub can give orders to a reverse proxy or an updater of the owner.
6. **A Mac with Docker Desktop (SF-035).** The contract would become version 0.4 while the limit on that platform is left to task H30.
7. **"The hub may delete volumes" off does not protect the data.** A file from the hub runs a command of its choice with the volume of its own application mounted, and can empty it. R-230 decides the removal of a volume, not this. One sentence in Section 3 of K10 and his acceptance are needed.

### SF-034: Section 4.5: three rules are on the final form, where they cannot apply, and a variable passes the check before the reader

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: High.

- Way: `env_file: ${P}`, with `P=/path/of/a/file` in the environment file. The text of the file has no absolute path and no `..`. The reader, which now runs as the administrator, opens the file and puts its `KEY=VALUE` lines into `environment` of the final form. The final form then has only permitted keys (not verified: that Compose drops `env_file` from its output). The container sends the values out. Targets: the environment file of a different application, `/etc/environment`, files in `/etc/default`.
- `include` and `extends` with a file are resolved before the final form in the same way. Only the hub refuses them by text, and the hub is not the control.
- Who: a person who controls the hub; an API key or MCP tool (Section 4.14).
- Change: "The applications program applies the list of keys two times: to the file as it came, before a variable is filled, and to the final form. In the file as it came it refuses `env_file`, `include` and `extends` at any level. It fills the variables itself, and after that, before a reader opens anything, it refuses a value of `file` or of a `volumes` source that is absolute or has `..`."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-035: Section 4.1: an administrator program runs `docker` and the Compose plug-in, and no rule says who can write them

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: High on a Mac and with a rootless engine; Low on Linux with the system engine.

- Way: with Docker Desktop the command line, the plug-in folder `~/.docker/cli-plugins` and the socket belong to the user. A program of that user replaces the plug-in, sends one request on the Unix socket, and its code runs as the administrator.
- The text gives this to task H30; the contract would be accepted with this limit not written.
- Who: each program of the user of the daemon.
- Change: "The applications program runs `docker` and its Compose plug-in only at paths that are fixed in the program. It refuses to start when one of them, or a folder above, can be written by a user other than the administrator. Where the engine or its command line belongs to a user (Docker Desktop, rootless), the applications program runs as that user and not as the administrator, and this version gives such a machine no container work until task H30 is accepted by a ruling."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19. R-237 (2026-11-19): not accepted. Version 0.4 waits for the design of task H30 for a Mac and for a rootless Docker. R-246 (2026-11-19): on a machine whose Docker belongs to a user the applications program runs as that user and never as the administrator, and it refuses to start when a Docker program can be written by a user other than the one it runs as. The third form of the text has this (Section 4.1).

### SF-036: Section 4.5: "at any level" with a list of two levels

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Medium.

- The members below a permitted key have no rule: `healthcheck`, `logging.options`, the long forms of `ports`, `volumes` (`bind.propagation`, `bind.selinux`, `volume.subpath`), `networks` of a service (`ipv4_address`, `mac_address`, `aliases`, `driver_opts`) and `depends_on`.
- A final form that Compose writes always has a top-level `name`, a `name` on each network, absolute bind paths and long forms (not verified). Read exactly, the list refuses each file; an implementer will then permit by guess.
- The text does not say if the final form is made by `docker compose config` or by code of the program.
- Who: the implementer; then a person who controls the hub.
- Change: name the reader. List the permitted members below each key. Add: "the members that the reader adds are permitted only with these exact values: top-level `name` equal to the project name; `name` of a network equal to `<project>_<key>`; a bind source equal to the real path of `binds/<name>`."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-037: Section 4.5, top level: `networks` and `volumes` are "no X" lists again

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Medium.

- Way: `ipam` with a subnet of the local network, of the network of Anima or of the address of the hub. The machine then sends that range to the bridge: it loses the hub until a person is at the machine, or a container answers for a local address.
- Who: a person who controls the hub; an API key.
- Change: "A top-level volume has no member. A top-level network has only `driver: bridge` and `internal`. `ipam`, `enable_ipv6`, `attachable`, `labels` and each other member are refused."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-038: `secrets` and `configs`: three sentences that do not agree

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Medium.

- The service row does not permit `secrets` or `configs`, so the top-level permission has no use, or the implementer adds the service key with no rule.
- "`file` below `files/`" can name only the final form, the environment file and the kept files. It contradicts "No mount can name it" in Section 4.6. If Compose mounts the file writable (not verified), SF-016 (b) is open again.
- Change: "`secrets` and `configs` at the top level have `content` only; `file`, `environment`, `external` and `name` are refused. A service may have `secrets` and `configs` with `source`, `target` and `mode` only."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-039: Section 4.2: the binding to the origin and the device has no mechanism; Section 4.1 does not say what the socket gives

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Medium.

- The applications program "never talks to the hub" and "does not trust the daemon". It can learn the origin only from the daemon or from a file of the user of the daemon.
- Way: a local user who runs the daemon (SF-018 c), or each program of that user, sends requests on the socket with no hub. The actor table, the audit log of the hub, the rule "User only" for `container_follow` and for `volumes` true, and the sentence of R-232 do not apply to such a request.
- With "All containers" on, that program stops each container and reads each log. With "The hub may delete volumes" on, it deletes the data.
- A different local user can make a socket at the path if the folder permits, and the daemon then gives it the environment file.
- Changes:
- Section 3 of K10: "On a machine whose setting is on, each program of the user of the daemon can do, with no hub, each thing that this paragraph gives to a person who controls the hub; the rules for actors are rules of the hub and do not limit it."
- Section 4.2: "The binding protects against a change of the hub by the owner; it does not limit a program of the user of the daemon."
- Section 4.1: "The socket is in a folder that only the administrator can write. The daemon checks that the peer is the administrator. No request on the socket changes a setting."
- Section 4.10: "The applications program checks the signature of the operator (task W7)."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19. R-236 (2026-11-19): Accepted until task W7; the contract says it.

### SF-040: Section 4.9: "or the user that owned it at the adoption"

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: High.

- Way: the administrator started one time a stack whose file is in the home folder of a user who has no right to Docker, and adopted it. That user adds `privileged` or a mount of `/`, then waits for the next `up`. This is way (a) of SF-019.
- The check also covers only the Compose files and the folders above them. It does not cover `.env`, an `env_file`, or a file that `include` or `extends` names.
- `adopted_apply` also does not say with which environment and which login Compose runs. With an empty environment, a file with `${X:-default}` gives a different stack than the owner started.
- Who: a local user who is not the administrator.
- Change: "… can be written by a user other than the administrator. At the adoption the applications program records the SHA-256 of each file that the reader opens for the project. `adopted_apply` with `up` refuses the item when one is different (`not_adopted`), until the owner adopts the project again at the machine." This also corrects way (d).

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19. R-235 (2026-11-19): Accepted. Anima does not check the file and starts it as it is; no fingerprint is built. The text must say that Anima does not check, not that the owner of the file may change it.

### SF-041: Images: "no login" has no way, and an image that is on the machine can be started

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Medium.

- With an empty environment the `docker` program reads the configuration of the home folder of the administrator, with its logins and helper programs (not verified).
- A file from the hub with `pull` false, or with a name that the engine has, starts a private image of the owner or of an adopted project, with an `entrypoint` of the hub and a network. This is way (b) of SF-031.
- Who: a person who controls the hub; an API key.
- Change: "The applications program gives `docker` a configuration folder of its own (`--config`) that holds no login. A login of a registry that the owner named is put there by the owner at the machine. `application_apply` starts only an image that the applications program pulled for this application, by the digest of that pull; it never starts an image that was on the machine for a different reason."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-042: The environment: the prefix rule is a list of refused names

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Low to Medium.

- "It refuses an environment file that sets a name that starts with `COMPOSE_` or `DOCKER_`" leaves `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY`, `SSL_CERT_FILE`, `HOME`, `PATH`, `BUILDKIT_*`. Not verified: whether a Compose version puts the variables of the file into its own process.
- The environment file is in `files/`. If its name is `.env`, Compose reads it again at the start.
- A value of the final form that holds `${…}` is filled a second time at the start.
- An empty environment has no `PATH` and no `HOME`; the text does not say that the program gives each path as an argument.
- Change: "The applications program fills the variables itself. The environment file is never given to Compose and has a name that Compose does not read. The final form holds no `$` that a reader fills (each is written `$$`). Each path that `docker` needs is an argument."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-043: `labels`

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Medium, when the machine has a program that reads labels.

- Only `com.docker.` is refused. Traefik, caddy-docker-proxy, Watchtower and similar programs take orders from the labels of each container.
- Way: a label makes a route in the reverse proxy of the owner for a name of the owner, or opens the service to the internet with "Open to the network" off.
- Who: a person who controls the hub; an API key.
- Change: "`labels` is permitted only for a key whose prefix the owner named at the machine; after the install no prefix is named." Or say the power in Section 3 and let the owner accept it.

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-044: Values with no upper limit

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Low.

- `mem_limit` and `pids_limit` of a file (a very high number, `-1`); `stop_grace_period`, which holds the one place for an item that changes Docker; the `interval` of a `healthcheck`; the size of a `tmpfs`; `logging` with no `max-size`; the count of services.
- Change: "The applications program uses the lower of the value of the file and its own limit for `mem_limit`, `pids_limit` and `stop_grace_period`, sets `max-size` and `max-file` of the log, and refuses a file with more services than its limit."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-045: Section 4.12, "All containers" on

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Low.

- `docker image prune` removes images with no tag. An image that `keep` holds by identifier can have no tag, so it is removed. This contradicts "never an image that `keep` holds".
- Change: put "never an image that `keep` holds" in a sentence that applies to both cases.

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-046: Section 4.14: "where the table says 'User only', the settings at the machine are the second control"

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Low.

- This is false for `container_follow`: no setting of Section 4.2 is for logs.
- Change: "… for `application_remove` with `volumes` true, the setting at the machine is the second control. `container_follow` has no second control: a person who controls the hub, and a program of the user of the daemon, read the logs that Section 6.4.3 permits."

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-047: Contradictions with K10 0.3 that Section 4.3 does not change

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Low.

- Section 3, the row of the switch: "If the hub answers such a claim with an `Item`, the daemon drops the answer and starts nothing." The new text gives container items to a machine with `switch` `off`.
- Section 4: a claim each 10 seconds only "while its switch is on", and one in each hour when off. A machine with `switch` `off` and `applications` `on` then gets a `stop` after as much as one hour.
- Section 4: "`unclean` … The hub gives no item to such a machine." The sentence "`stop` is never refused for `policy` or `unclean`" then has no effect.
- Section 11, `WORK_OFF` after 5 refused items: 5 refusals of a file take the machine out of each work, also a `stop`.
- Section 6, first lines: "There is no type that runs a command which the hub names", and "The list is fixed in the daemon program."
- Section 7: `NOT_HOLDER`, `TOKEN_REFUSED`, a stop and `expired` "end the job at once, for each type". The new text does not say what that is in the middle of an `up`.
- `types` and `free.slots` of the claim for container types are not said.
- Change: one sentence in each of these places.

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

### SF-048: Points that an implementer must guess

Requirements: task H14; the text of the container work types, version 3 of the proposal, Section 4. Severity: Low.

- What "an address" is in "a file that names … an address": an image name holds a registry address.
- What "a path that is absolute" covers: `working_dir`, `tmpfs` and the target of a volume are absolute paths in the container.
- How a protected container is named (an identifier changes at each new make), and if `adopted_apply` and `application_apply` respect the list. Section 4.2 says "no item"; Section 4.7 names two types.
- If the adoption of a project whose name starts with `anima-` is refused.
- The limit of the YAML reader has no numbers.
- 256 KiB in a JSON string can be more than 512 KiB.
- "With all profiles on" while `profiles` is not a permitted key.
- The final form holds the values of the environment file; Section 4.6 says "The owner can read it" and gives the rule of access only for the environment file.
- The numbers 6.4.7 and 6.4.8 do not exist.

State: Open. The text is a proposal and no code exists. Found by the second read of 2026-11-19.

## The third read of the container work types (task H14, 2026-11-19)

After R-234 to R-238 and R-246 the text was written a third time (version 4 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), Section 4). A third separate reviewer agent read it against SF-015 to SF-048, the rulings R-209 to R-246 and the record of task H30. It did not read the proposal. Nothing was run; the behaviour of Docker and Compose in these entries is from the knowledge of the reviewer, marked "not verified" where it carries a finding.

The last line of the reviewer, in its words: "No finding remains that the owner has not decided; the open points are changes of the text." It gave one condition, in its words:

None, on the condition that the changes of SF-051, SF-066 and SF-067 are taken. If the writer keeps the text of one of them, that point needs him:
- SF-051: accept that settings made for one hub serve a different hub (I recommend the change).
- SF-066: give the stop and restart of an adopted project to an API key (I recommend "No").
- SF-067: give the update of a catalogue application to an API key (I recommend "No" until he says yes).

No finding remains that the owner has not decided; the open points are changes of the text.

The writer took the three changes (SF-051, SF-066, SF-067), so no point goes to the operator from this read. The open points are 17 weaknesses of the text (SF-049 to SF-065) and four places where the text was wider or softer than a ruling (SF-066 to SF-069). The fourth form of the text (version 5 of the proposal) has the change that each entry proposes. No reviewer has read the fourth form; the owner of `contracts/work-route.md` reviews the text when it is put in that file.

How the reviewer judged the 34 earlier findings:

| Finding | Result | Sentence of the third form, or what is missing |
| --- | --- | --- |
| SF-015 | Corrected (R-228 removes `full`) | "A key, at any level, that is not here is refused (`file_not_permitted`)." Value rules that are still missing are SF-053 to SF-057. |
| SF-016 | Corrected | "No mount can name `files/`." and "A bind mount names exactly `binds/<name>` … it checks, without following a link, that it is a real folder below a real `binds/`." |
| SF-017 | Corrected | "It starts the project from the final form only, with the project name and the path of the file as arguments. It never gives the environment file to Compose". Residue: SF-052, SF-055. |
| SF-018 | Decided by R-226, R-241, R-236 | The reset of the settings at a new enrolment, which the finding proposed, is replaced by a duty of the owner (SF-051). |
| SF-019 | Decided by R-232 (`pull`) and R-235 (ways a, d); way (b) corrected | "`adopted_apply` uses the recorded paths, never the labels at the time of the item." and "`up` never builds an image." |
| SF-020 | Corrected (R-227); actors decided by R-234 | "Each other container is refused (`not_adopted`)." The table of 4.13 is wider than R-234 in two cells (SF-066, SF-067). |
| SF-021 | Corrected (R-227, R-230) | "`containers`: the stopped containers that have the project label of an application that Anima installed." and "refuses it unless 'The hub may delete volumes' is on". |
| SF-022 | Corrected (R-227, R-234) | "`tail` is 0 to 1,000." and, in the table, "No. No MCP tool returns a log". |
| SF-023 | Corrected | "It opens no file and no address, and shows no text of an error of a reader". |
| SF-024 | Corrected | "It holds no output of the Docker program and no text of a file." and "No file of the machine other than the two files of the item is opened for this." |
| SF-025 | Corrected in part | Present: "It sets no tag on an image." and the one step back. Missing: "applies the rules of Section 4.5 of today to the kept file", but the kept file is the final form, which has `name`, real bind paths and added members that the list refuses (SF-058). |
| SF-026 | Corrected in the text; the part before W7 decided by R-231 | "the applications program keeps the two files in the folder of the application (Section 4.6) for the life of the application, and `application_remove` deletes them." Not changed: the K10 Section 8 rule "asks for a secret only after the isolation exists" (SF-061). |
| SF-027 | Corrected (R-229) | "With 'Open to the network' off, `host_ip` is `127.0.0.1`; a different address, or none, is refused". |
| SF-028 | Corrected | "The project name is `anima-` and the 32 hexadecimal digits of that UUID. The item is refused when a project of that name exists with a different folder". |
| SF-029 | Corrected in part | Present: "`free.slots` counts jobs only." and the disk check. Missing: zero and negative limits (SF-056); the place of the health wait has no mechanism (SF-060); the machine still "claims no item" when `unclean` (SF-061). |
| SF-030 | Corrected | "To set 'Manage applications' off does not stop a container. The applications program then shows each application that Anima installed and asks if it stops them". |
| SF-031 | Corrected (R-233) | "The applications program starts only an image that it pulled for this application, by the digest of that pull." |
| SF-032 | Corrected in part | The members are listed. Missing: "writes this log where the daemon and the hub cannot change it" is false on an engine of a user, where the daemon is the same user (SF-063). |
| SF-033 | Corrected in part | Each point has a sentence except one: what the machine does with a container item when it cannot reach the hub (K10 Section 7, the SF-005 paragraph, has `build` and `runner` only; `limits.orphanSeconds` has no meaning for the kind `host`). |
| SF-034 | Corrected | "A key that is not in the list is refused at any level: thus `include`, `extends`, `env_file`, `profiles`, `build` and `name` are refused before a variable is filled." |
| SF-035 | Decided by R-241 | The text has both rules. The way the kind is decided is open (SF-049). |
| SF-036 | Corrected in part | The reader is named and the members below each key are listed. Missing: the short forms, the kept final form (SF-058), and the YAML rules of the reader and the writer (SF-052, SF-053). |
| SF-037 | Corrected | "A top-level volume: No member" and "A top-level network: `driver` with the value `bridge`; `internal`". |
| SF-038 | Corrected | "A top-level secret or config: `content` only" and "`source`, `target`, `mode`, with a source of this file". See SF-057 for `content` of a secret. |
| SF-039 | Decided by R-236 | "No request on the socket changes a setting of Section 4.2." The binding is dropped (SF-051). |
| SF-040 | Decided by R-235 | The third point of the finding (which environment and login Compose gets) is not corrected (SF-059). |
| SF-041 | Corrected | "a configuration folder of its own that holds no login of a registry". |
| SF-042 | Corrected | "each `$` written `$$`" and "the file has a name that Compose does not read" and "Each path that `docker` needs is an argument." |
| SF-043 | Corrected | "After the install no prefix is named, so no label is permitted". |
| SF-044 | Corrected in part | Missing: a value of zero or below is "the lower" and means no limit (SF-056); `cpus` and `healthcheck.interval` have no limit; no count limit for networks and volumes. |
| SF-045 | Corrected | "In each case it never removes an image that `keep` holds, and nothing of the list 'Protected'." |
| SF-046 | Corrected | "No setting of the machine is for logs: a person who controls the hub, and a program of the user of the daemon, can read the logs". |
| SF-047 | Corrected in part | Corrected: the switch row, the Section 6 lines, `types`, `free.slots`, the end in the middle of an `up`. Missing: three contradictions with K10 0.3 (SF-061). |
| SF-048 | Corrected | "The list holds names of containers and names of projects." and "A project whose name starts with `anima-` cannot be adopted." and "a depth of more than 32, and more than 32 services". Residue: a 256 KiB file in a JSON string can exceed the 1 MiB answer when it has many escaped characters (Low). |

### SF-049: Section 4.1, how the kind of engine is decided. High on a Mac, Low elsewhere

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Way: "The socket of the engine belongs to the administrator" has no rule for a link. On the measured Mac `/var/run/docker.sock` and `/usr/local/bin/docker` are links that root owns, to a socket and a program that the user owns.
- An implementation that reads the owner of the path itself decides "system engine" and runs as the administrator. If the write check is also made on the link, it starts a program that the user can replace. That is SF-035 again and breaks R-241 point 2.
- Who: each program of the user of the Mac.
- The text also does not say when the kind is decided, or what happens when the owner of the socket changes later.
- Change: "The administrator records the kind when he sets 'Manage applications' on. The kind is that of the owner of the real socket, after each link is resolved. At each start the applications program resolves each link of the socket path and of the two program paths. It refuses to start when the owner of the real socket is not the user that it runs as, or when the kind is different from the recorded one. When it runs as the administrator it also refuses when a link, the real file, or a folder above one of them can be written by a user who is not an administrator."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-050: Section 4.1, engine of a user: the accepted user need not be the owner of the engine. Medium

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Way: a computer has daemons for two accounts (R-206, R-208). The socket belongs to A; the administrator names B. The program runs as A and takes requests of B, so B gets A's engine through Anima. The sentence of R-241, "to which Anima gives nothing that it did not have", is then false for B.
- Who: a program of account B.
- Change: "On an engine of a user the accepted user is the owner of the socket of the engine. The applications program refuses to start when the two are different."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-051: Section 4.2, "The owner sets the settings off when he moves a machine to a different hub". Medium

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Way: the owner moves a machine and does not set them off. "All containers", "The hub may delete volumes", the adopted projects and the label prefixes then serve the new hub.
- R-236 accepts requests with no hub; no ruling says that settings made for one hub serve a different one.
- Who: a person who controls the new hub.
- Change: "The daemon sends the origin of its hub and its device identifier with each request. The applications program records the first pair in a file of its own. When a request has a different pair, it refuses each container item (`applications_off`) until the administrator sets 'Manage applications' on again. This protects an owner who forgets. It does not limit a program of the user of the daemon, which can send the old pair (R-236)."
- With this change the rest of the risk is the one R-236 accepts.

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-052: Section 4.5 steps 1 and 5, the reader and the writer of YAML have no rules. Medium (not verified)

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Way: the program's writer and the reader of Compose can read one scalar differently: `no`, `yes`, `on`, `0444`, `1e3`, `~`, a string that starts with `!`, `&`, `*`, `{` or `[`, or a value with a line end (`content` of a config always has them). A writer that does not quote every string lets a value become structure in what Compose reads, after the check.
- Who: a person who controls the hub; an operator file.
- Change, step 1: "It also refuses a second document, a tag, a key that is not a string, a key that is there two times, and the merge key."
- Change, step 5: "It writes the final form as JSON: each string in quotes with each control character escaped, each number and each truth value from its own typed value. `mode` is written as a string of octal digits."
- Add to 4.1: "It refuses to start when the Compose program is older than the lowest version that it knows."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-053: Section 4.5 step 3, the filling of variables is not fully said. Medium to Low

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Not said: whether the filling is on the text or on a scalar after the read; what `$NAME`, `$$`, `${NAME-x}`, `${NAME:?x}` and a nested variable in the file are; what a name that the environment file does not have gives; whether a filled value is filled again; whether quotes in `NAME="a b"` are part of the value; a name that is there two times.
- Step 4 checks the result again, so the effect is a difference between the hub and the machine, or structure through a filled value if the filling is on the text.
- Change: "The variables are filled in a scalar value after the YAML is read. The result is one scalar of text; it is never read again as YAML, and it is not filled a second time. `$$` is one `$`. Each other `$` that is not one of the two forms is refused. A name that the environment file does not have and that has no `:-text` is refused. In the environment file the value is the text after the first `=`, with no quote rule; a name that is there two times is refused."
- Add: "A name of a service, a volume, a network, a secret or a config has 1 to 63 characters of `a-z`, `0-9`, `-`, `_`, and starts with a letter or a digit."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-054: Section 4.5, `image`: "the characters that a registry permits". Low

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Way (a): a value that starts with `-` is an option to `docker pull` (not verified what it can do there).
- Way (b): the registry host can be `localhost:5000`, an address of the local network or of the network of Anima. The engine then makes requests there. This is not in the paragraph of K10 Section 3.
- Who: a person who controls the hub; an operator file.
- Change: "`image` starts with `a-z` or `0-9` and has the form of a reference; the program gives it after `--`." Add to the Section 3 paragraph: "The engine gets an image from each address that the file names, also an address of the local network."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-055: Section 4.5, value rules that are missing for permitted keys

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- `environment`, Low (not verified): an entry with a name and no value is filled by Compose from its own process. Change: "Each entry of `environment` has a value; the form with a name only is refused."
- `tmpfs`, Low: the short form takes options (`/run:exec,suid,dev,size=…`). Change: "`tmpfs` is an absolute path with no `:` and no `,`; the program sets each option."
- `ports`, `volumes`, `secrets`, `configs`, Low: the short forms (`"8080:80"`, `"data:/data"`, a name only) are not said. Change: "Only the long form is permitted" for these four keys. For `ports`: "`published` and `target` are one whole number, not a range; `protocol` is `tcp` or `udp`."
- Volume `target`, secret and config `target`, Low: `/`, `/proc`, `/sys`, `/dev`, or a path over a different mount only harm the same container (not verified that the engine refuses `/`). Change: "A `target` is an absolute path with no `..`; it is not `/`; two mounts of one service have different targets."
- A volume mount with no `source` makes a volume with no name, which `application_remove` does not count. Change: "`source` is always present."
- `user`, `entrypoint`, `command`, `hostname`, `expose`, `restart`, `stop_signal`, `aliases`, and a named volume in two services of one file: I found nothing that reaches outside the application. One sentence with the form of each value is enough.
- `labels`, Low: the administrator can name a prefix that covers the labels of Compose. Change: "A prefix that starts with `com.docker.` cannot be named."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-056: Section 4.5, "the lower of the value of the file and its own limit". Medium (not verified)

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Way: `mem_limit: 0`, `pids_limit: 0` or `-1` is the lower number and means no limit in the engine. `cpus` has no limit of the program. Thousands of top-level networks use all the address ranges of the engine, and no other project can then make a network.
- Who: a person who controls the hub; the author of a recipe.
- Change: "A value of `mem_limit`, `pids_limit`, `cpus` or `stop_grace_period` that is zero or below is refused. `cpus` has the same rule as `mem_limit`. A file has at most 16 networks and 64 volumes. `healthcheck.interval` is at least 5 seconds."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-057: Section 4.5, `content` of a top-level secret. Low (not verified)

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- As far as I know Compose has `content` for a config and not for a secret. An implementer who finds that it fails will write the value to `files/` and use `file`, which is a mount that names `files/` (SF-038, SF-016 b).
- Change: remove `secrets` from the top level and from the service row, or add: "If Compose does not take `content` for a secret, the program refuses the file; it never writes a `file` member."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-058: Sections 4.6, 4.7, 4.10: `application_back` checks the final form with a list that refuses a final form. Medium

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- The kept things are "the final form, the environment file and the image digests". The file as it came is not kept. The final form has `name`, real bind paths, `cap_drop`, the limits and the log options.
- Read exactly, each `application_back` is refused; else the implementer writes a second list by guess. A rule of today on a variable also cannot be applied to a form in which the variables are filled.
- Change in 4.6 and 4.7: "With `keep` 1 the machine keeps the Compose file as it came, the environment file and the image digests of the version before." Change in 4.10: "It makes the final form again from the kept Compose file and the kept environment file by the six steps of Section 4.5 of today, with the kept digests and no pull."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-059: Section 4.8, "It runs Compose in the recorded folder, as the owner would". Medium

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- It contradicts Section 4.1 ("an environment that holds only what the program sets", "a configuration folder … that holds no login").
- With the environment of 4.1 a file with `${BIND:-0.0.0.0}` or `${TAG:-latest}` gives a different stack than the owner started: a port open to the network, a different image. A private image fails at `pull`. No ruling accepts this; R-235 is about a changed file.
- Not said: that each recorded file is given with `-f`, the project folder and the project name as arguments; that `.env` of the folder is read; the flags of `up`.
- On a system engine Compose runs as the administrator and reads `.env`, `env_file`, `include` and `extends` files with that right; the sentence of R-235 in the text names only "such a file" (see SF-068).
- Change: "It gives each recorded file, the recorded folder as the project folder, and the project name as arguments, with the environment and the configuration folder of Section 4.1. Compose reads the `.env` file of the recorded folder. A variable that the owner had in his shell is not there. At the adoption the applications program makes the form of the project in this way and refuses the adoption when its services have a different image, port or mount than the containers that run. The adoption screen says: 'Anima starts this stack with no variable of your shell and with no registry login of yours.' `up` is `up -d --no-build`, with `--pull always` when `pull` is true. It runs as the user that the applications program runs as."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-060: Sections 4.3 and 4.7, the queue. Medium to Low

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Order of choice: only "the container item first" is said. A `stop` waits behind an `application_apply` in its pull or its `up` (up to 1,800 seconds), and behind each older container item. An API key may make `container_action`, so it can keep each job of a machine waiting.
- "The wait for health does not hold the place" has no mechanism: the hub counts leases, and no state of K10 means "waits for health". If the place is free, a second `application_apply`, `application_back` or `application_remove` of the same application runs while the first waits, and the first reports the health of containers that the second made.
- Change: "The hub gives, in this order: `container_action` with `stop`; each other container item, the oldest first; a job. The state `finishing` of a container item is the wait for health; the hub counts an item that changes Docker only in `claimed`, `preparing` and `running`. While an item of an application or of a project is not final, the hub gives no other item of it, apart from `container_action` with `stop`. The hub gives one machine at most 6 `container_action` items in a minute for one API key."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-061: Section 4.3, contradictions with K10 0.3 that remain. Medium for the first, Low for the others

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- `refused` after `preparing`. K10 permits `refused` only from `claimed`, and gives a file of Section 8 only in `preparing` or `running`. `file_not_permitted`, `program_mismatch` and `limit_disk` are found after the files are got. A report `refused` then gets `409 NOT_HOLDER`, the code is lost and the item shows "Waiting for the machine" until it expires. Change: "A cause that the machine finds after `preparing` is reported with the state `failed` and that cause; the diagram does not change."
- K10 Section 4: "while its switch is on and it has a free slot". A machine whose one slot holds a job (a `runner`, up to 6 hours) sends no claim, so no `stop` reaches it. Change: "The daemon also asks when it has no free slot and `applications` is `on`; the hub gives no job to a claim whose `free.slots` is 0."
- K10 Section 9: an unclean machine "claims no item". Change: "A machine that is `unclean` still claims while `applications` is `on`, and no container item is refused for `unclean`."
- K10 Section 11: `403 WORK_OFF` is the answer to a claim, and the daemon then "ends each item that it holds; claims again in 1 hour". The hub cannot then give a `stop`. `WORK_OFF` to a report of a container item is not in the new list. Change: "To a claim whose `applications` is `on` the hub does not answer `WORK_OFF`: it answers 204, or the one item that this rule permits. `403 WORK_OFF` to a report of a container item is as `409 NOT_HOLDER`."
- K10 Section 7, `result`: `health`, the rule code, the position of the service, the counts and `data_not_restored` have no member. Change: name them as members of `result` for the kind `host`, each a fixed code or a number, and say that `cleanup` is `none`.
- K10 Section 8: "asks for a secret only after the isolation exists" and "An MCP tool, a command and a query never return a value of this route". The second forbids showing the Compose file in the editor. Change: "For the kind `host` the first rule does not apply. The second applies to `environment_file` only."
- A stop and `expired`: the text does not say that the machine reports `stopped` after the one command ends.

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-062: Section 4.13, what the key gives to a catalogue install. Medium to Low

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- "the key or the tool gives no file" does not say that it gives no environment file and no value of a variable. A recipe with a variable in `command`, a port or a volume then takes a value of the agent.
- Who: an API key; an AI agent led by text that is not trusted.
- Change: "The key or the tool gives no Compose file, no environment file and no value of a variable, apart from a value that the recipe names as a choice with a fixed list."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-063: Sections 4.1, 4.2 and 4.3 (Section 9), sentences that are false on an engine of a user. Low

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- "writes this log where the daemon and the hub cannot change it": the daemon is the same user.
- "The hub cannot set one, the daemon cannot": true for the file; but a fault of the daemon that the hub can reach uses the engine with no setting. The record of H30 names this under option A; the text does not.
- The folder of the socket and the program file have no rule for who installs them.
- Change: "On an engine of a user the log is in a file of that user; a program of that user, also the daemon, can change it. A fault of the daemon that the hub can reach is not limited there by the settings. On each kind of engine the administrator installs the program file and the unit of the applications program, and the user cannot write them."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-064: Section 4.1, the path-write rule and the plug-in. Low (not verified)

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- "can be written by a user other than the user that it runs as": on a Mac `/Applications` can be written by the group `admin` (not measured in the record), and root can write each path. Read exactly, the program refuses to start on each Mac. Change: "… by a user who is neither an administrator nor the user that it runs as."
- With a configuration folder of its own, `docker` does not find the plug-in in `~/.docker/cli-plugins`; the measured Mac has no system plug-in folder. Change: "It starts the Compose program directly at its recorded path, not through `docker`."
- The applications program has no update rule. Change: "An update through the hub (K8 Section 8) replaces `anima-daemon` only. It does not replace the applications program and changes no setting."

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-065: Section 4.3, the paragraph of K10 Section 3 does not name each power. Low

Requirements: task H14; the text of the container work types, third form (version 4 of the proposal, Section 4).

- Missing: remove an application and its kept files; bring an application back; remove stopped containers and images; fill the disk with the volumes of an application; and what each setting adds when on.
- Change: add these to the list in one sentence.

State: Open. The text is a proposal and no code exists. Found by the third read of 2026-11-19. The fourth form of the text (version 5 of the proposal) has the change that this entry proposes.

### SF-066: The table of actors gave an API key the stop and the restart of an adopted project, which R-234 does not list

Requirements: task H14; the text of the container work types, third form.

What it is, in the words of the reviewer: R-234, Section 4.13, `adopted_apply`.** The table gives an API key or an MCP tool "`stop` and `restart` only". R-234 lists the start, stop and restart "of a container", the way back and the install of a catalogue entry. A stop or restart of a whole adopted project is not in the set. The effect equals `container_action` on each container, but it is wider than the ruling. Change: "No" in that cell, or a ruling.

State: Open. A contradiction of the text with a ruling, found by the third read of 2026-11-19. The fourth form of the text has the change that the reviewer proposes; the ruling is not changed.

### SF-067: The table of actors gave an API key the update of a catalogue application, which R-234 does not list

Requirements: task H14; the text of the container work types, third form.

What it is, in the words of the reviewer: R-234, Section 4.13, `application_apply`.** "Only for an entry of the tested catalogue" covers an update of a catalogue application (a new recipe, `pull` true). R-234 gives "the install of an entry". Change: "Only the first install of an entry of the tested catalogue … Not an update."

State: Open. A contradiction of the text with a ruling, found by the third read of 2026-11-19. The fourth form of the text has the change that the reviewer proposes; the ruling is not changed.

### SF-068: The text said the risk of R-235 more softly and more narrowly than the ruling

Requirements: task H14; the text of the container work types, third form.

What it is, in the words of the reviewer: R-235, Section 4.8, narrower and softer than the ruling.** The text: "A user of the machine who can write such a file … can thus get the rights that the file asks for." The card of R-235: such a user "can become administrator through Anima". The text also names only the recorded Compose files; the same holds for `.env`, an `env_file`, and a file that `include` or `extends` names. Change: "A user who is not the administrator and who can write a file of the project, a file that it names or its folder, can thus become the administrator of the machine on a system engine, and get the rights of the owner of the engine on an engine of a user."

State: Open. A contradiction of the text with a ruling, found by the third read of 2026-11-19. The fourth form of the text has the change that the reviewer proposes; the ruling is not changed.

### SF-069: The text said the risk of R-231 without the words "on each machine"

Requirements: task H14; the text of the container work types, third form.

What it is, in the words of the reviewer: R-231, Section 4.3 (Section 8), slightly narrower.** The ruling says "on each machine, also on one that he does not own alone". Change: add those words.

State: Open. A contradiction of the text with a ruling, found by the third read of 2026-11-19. The fourth form of the text has the change that the reviewer proposes; the ruling is not changed.

## The security review of a command line or a session for an AI agent (2026-11-19)

R-258 asks for a security review of [routed-command-lines.md](proposals/routed-command-lines.md) before any code. A separate reviewer agent read version 1 of that text; it got the text and the rules of the project, and no opinion of the session that wrote the text. No code exists for the function, so each finding is about the text. The report, with the effect of each finding, who can cause it, what mitigates it now and what would correct it, is the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md); each entry below names its finding there. 5 findings are of severity High, 12 Medium, 5 Low, and 2 are notes. Nothing that gives an agent a shell is merged before the operator has decided each finding that needs him (R-258).

### SF-090: A routed session is a full login of the operator for each agent key, and it defeats each setting at the machine

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F1 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-091: The isolation that the command line depends on is a proposal: not accepted, not built, not measured on Linux

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F2 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-092: The option "as the user of the daemon" of OD-RCL2 gives the daemon token and the applications socket

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F3 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-093: No permission at the hub for a key: each write key gets the function, and the MCP state is not a control

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F4 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-094: The setting of RCL-006: one switch for two mechanisms, with the weaker protection, and for a session it is not at the machine

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F5 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-095: A hub that the owner of the machine does not control: the list of R-185 is lost, and RCL-007 names the wrong control

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F6 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-096: A command shares its isolation with `build` and `runner`: what it leaves can reach a later job that has a secret

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F7 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-097: The network of a command: the public internet is open, the limits are not measured, and "unless the owner set otherwise" is a setting with no text

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F8 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-098: Section 8 states as fact two things that the W2 record says are not checked

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F9 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-099: The text does not say what file system a container command has; the inventory is of the tools of the host

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F10 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-100: The audit entry: 4 KiB of a command line of up to 1 MiB, a secret that stays one year, and no entry in the log of the machine

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F11 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-101: The limit of 30 starts does not limit: 30 commands of one hour hold each slot, "caller" has no definition, queued work counts later

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F12 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-102: The queue: a command starts when the owner sets the switch on later; a refusal takes the machine out of work; two names for one cause

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F13 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-103: The output of a command instructs the agent that has a shell; a stolen daemon token can take commands and give false results

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F14 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-104: The working tree: the text says a command has no repository and then gives it one; a private checkout with no secret; source of a private repository can leave

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F15 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-105: A session needs no tool of Anima to be used by a key; the start command of an SSH session; the idle limit does not bind an agent

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F16 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-106: A command line removes the click rules that R-196 made absolute (install of Hermes, AXT-021)

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F17 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-107: A command can run two times or continue with no hub: the lease rules for `command` are not written

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F18 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-108: The hub selects the kind, and `native` is the weaker isolation; `actor` has the value `hub`; PRO-024 is not named

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F19 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-109: The arguments are visible on the machine and in the lists of the hub; two daemons on one Mac share one build user

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F20 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-110: The environment, the search path and the input of the command are not written

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F21 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-111: The texts that Section 2 missed

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F22 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.

### SF-112: The gate of Section 9 is weaker than ROU-014

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Note.

What it is, where, the effect and who can cause it, and the mitigation now: finding F23 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It needs the operator.

### SF-113: "No shell" and "`startSession` stays closed" are true and protect nothing

Requirements: [routed-command-lines.md](proposals/routed-command-lines.md). Severity: Note.

What it is, where, the effect and who can cause it, and the mitigation now: finding F24 of the record [command-lines-review-2026-11-19.md](research/work-route/command-lines-review-2026-11-19.md).

State: Open. It is a correction of the text.
### SF-114: A kept session on a hub of Anima.ing can be reached only if that hub gets a login, and then it is a shell of the vendor

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-026, OD-AGL7). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F1 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-115: Nothing at the machine proves that a start comes from the operator

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-025, AGL-028). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F2 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-116: The interface from the daemon to the unit with no sandbox is not written

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-023). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F3 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-117: "No AI agent starts, stops or types into a kept session" has no mechanism

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-027, AGL-003). Severity: High.

What it is, where, the effect and who can cause it, and the mitigation now: finding F4 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-118: "By its name" is a lookup in the search path, and the configuration of a repository runs at the start

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-024). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F5 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-119: A setting "that the hub cannot set" is kept by a daemon of the user, so each program of that user can write it

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-011, AGL-025). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F6 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-120: A signal does more than change a state: it makes rows, causes a push and sends an alert

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-010, AGL-018, AGL-020). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F7 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It is a correction of the text; version 2 of the proposal says what it changed.

### SF-121: The signal drops the folder, so the exclusion of a repository is known too late

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-008 against AGL-015, AGL-019). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F8 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It is a correction of the text; version 2 of the proposal says what it changed.

### SF-122: A hub of Anima.ing gets a timeline of the work of a person, joined to the usage counts

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-015 to AGL-018, OD-AGL9). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F9 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-123: The installer: one `notify` program of Codex, the path of the entry, a link, the mode of the copy

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-012, AGL-013). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F10 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It is a correction of the text; version 2 of the proposal says what it changed.

### SF-124: No rule that the hook prints nothing, logs nothing and leaves no crash report

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-008, AGL-009). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F11 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It is a correction of the text; version 2 of the proposal says what it changed.

### SF-125: The alert gives a third party the name of the machine, the address of the hub and the times of work; it conflicts with NOT-003, NOT-005 and NOT-007

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-020, AGL-021). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F12 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-126: The alphabet of a branch name stops an injection, not a disclosure

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-017). Severity: Medium.

What it is, where, the effect and who can cause it, and the mitigation now: finding F13 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-127: The signal file has no size limit and no rule for a link, a pipe or a truncation

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-009). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F14 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It is a correction of the text; version 2 of the proposal says what it changed.

### SF-128: `Notification` is not only "waiting", nothing ends Waiting, and "Unknown, active" is a seventh state

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-005 to AGL-007). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F15 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It is a correction of the text; version 2 of the proposal says what it changed.

### SF-129: The version of a program and "hooks installed" leave the device but are not in the list of fields

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-014 against AGL-015). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F16 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It is a correction of the text; version 2 of the proposal says what it changed.

### SF-130: The gate covers the kept sessions and High findings only

Requirements: [agent-layer.md](proposals/agent-layer.md) (Section 7, Section 10). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F17 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It needs the operator.

### SF-131: A unit of a user ends at logout unless linger is set

Requirements: [agent-layer.md](proposals/agent-layer.md) (AGL-023). Severity: Low.

What it is, where, the effect and who can cause it, and the mitigation now: finding F18 of the record [agent-layer-review-2026-11-20.md](research/work-route/agent-layer-review-2026-11-20.md).

State: Open. It is a correction of the text; version 2 of the proposal says what it changed.

## The fourth read of the container work types (task H14, 2026-11-19)

The third read was of the form before its own 21 changes and before nine changes that the owner of the contract file asked for. Thus no security reviewer had read the text of version 0.4 as it is in `contracts/work-route.md`. A fourth separate reviewer agent read it on `dev`: Section 6.4 and each sentence that version 0.4 added elsewhere. It did not read the proposal. Nothing was run; the behaviour of Docker and Compose in these entries is from the knowledge of the reviewer, marked "not verified" where it carries a finding.

The last line of the reviewer, in its words: "No finding remains that the owner has not decided; the open points are changes of the text." On what needs the owner, in its words:

None. SF-074, SF-075, SF-076 and SF-084 add rules with numbers (10 minutes, 6 and 12, 600 seconds); the owner of the contract file may choose different values, but each is a change of the text and not an accepted risk.

No finding remains that the owner has not decided; the open points are changes of the text.

The reviewer found 18 weaknesses, none of severity High (SF-070 to SF-087), eleven sentences of the file that contradict each other (SF-088), and one contradiction with a ruling (SF-089). Each is a change of the text. Version 0.5 of the contract has them; the owner of the contract file reviews that change. Until this read was recorded, no code that gives a container type to a real machine was to be merged; none exists.

How the reviewer judged the 21 entries of the third read:

| Entry | In the text? | Sentence, or what is missing |
| --- | --- | --- |
| SF-049 | Yes | 6.4.1: "It refuses to start when the owner of the real socket is not the user that it runs as, or when the kind is different from the recorded one." The word "administrator" has no definition (SF-070). |
| SF-050 | Yes | 6.4.1: "On an engine of a user the accepted user is the owner of the socket of the engine; the applications program refuses to start when the two are different". |
| SF-051 | Yes | 6.4.2: "When a request has a different pair, it refuses each container item (`applications_off`) until the administrator sets 'Manage applications' on again." |
| SF-052 | Yes | 6.4.4 step 5: "It writes the final form itself, as JSON … each string in quotes with each control character escaped"; step 1 has the five refusals; 6.4.1 has the lowest Compose version. |
| SF-053 | Yes, in part | Step 3: "The result is one scalar of text: it is never read again as YAML, and it is not filled a second time." Missing: what `text` of `${NAME:-text}` may hold (SF-082). |
| SF-054 | Yes | `image` row: "A reference that starts with `a-z` or `0-9` … The program gives it to a command after `--`"; Section 3: "also an address of the local network". |
| SF-055 | Yes, in part | "the form with a name only is refused"; "Only the long form"; "`source` is always present"; "A prefix that starts with `com.docker.` cannot be named". Missing: a value rule for `working_dir`, `aliases`, `cap_drop`, and the members of `healthcheck` other than `interval`. |
| SF-056 | Yes | "A value of one of them that is zero or below is refused. `healthcheck.interval` is at least 5 seconds."; step 1: "more than 16 networks and more than 64 volumes". |
| SF-057 | Yes | Top level: "There is no `secrets`: a secret of an application is a variable of the environment file". Residue: step 1 still names "a secret or a config". |
| SF-058 | Yes | 6.4.9: "makes the final form again from the kept Compose file and the kept environment file, by the six steps of Section 6.4.4 of today, with the kept image digests and no pull." 6.4.5 disagrees on what is kept (SF-088, point 5). |
| SF-059 | Yes | 6.4.7: "It gives each recorded file, the recorded folder as the project folder and the project name as arguments, with the environment and the configuration folder of Section 6.4.1." |
| SF-060 | Yes | Section 4: "The hub gives, in this order: `container_action` with `stop`; each other container item, the oldest first; a job." A `stop` still waits behind a running item (SF-074). |
| SF-061 | Yes, in part | Six of seven points are present (for example "reported with the state `failed` and that cause; the diagram of Section 7 does not change"). Missing: "no container item is refused for `unclean`"; the text has only "`container_action` with `stop` is never refused for `policy` or for `unclean`" (SF-088, point 2). |
| SF-062 | Yes | 6.4.12: "gives no Compose file, no environment file and no value of a variable, apart from a value that the recipe names as a choice with a fixed list." |
| SF-063 | Yes | Section 9: "On an engine of a user the log is a file of that user"; 6.4.1: "A fault of the daemon that the hub can reach is not limited there by the settings." |
| SF-064 | Yes | "neither an administrator nor the user that it runs as"; "It starts the Compose program directly at its recorded path, not through `docker`"; "replaces `anima-daemon` only". |
| SF-065 | Yes | Section 3: "bring an application back to its earlier version; remove an application with its kept files; remove stopped containers and images … Each setting of the machine that is on adds what its row says." |
| SF-066 | Yes | 6.4.12, `adopted_apply`: "No. A key or a tool starts, stops and restarts one container with `container_action`". |
| SF-067 | Yes | 6.4.12: "Only the first install of an entry of the tested catalogue of Anima … Not an update". |
| SF-068 | Yes | 6.4.7: "can thus become the administrator of the machine through Anima on a system engine, and get the rights of the owner of the engine on an engine of a user." |
| SF-069 | Yes | Section 8: "on each machine, also on one that the operator does not own alone; the operator accepts this (R-231)". |

### SF-070: Sections 6.4.1 and 6.4.2: "the administrator" has two meanings. Medium

Requirements: task H14; contract K10 version 0.4.

- Way: on the measured Mac the one account is an administrator account and owns the socket. Read with "administrator = member of `admin`", the kind is "system engine", and a settings file "that only the administrator can write" can be written by the daemon, which runs as that account. Read with "administrator = identifier 0", the write check "neither an administrator nor the user" refuses `/Applications` (group `admin`).
- Who: the hub, through a fault of the daemon, if the settings file is built group-writable; an honest implementer in either reading.
- Change, Section 1: "The administrator: the user with the identifier 0. An administrator account: a member of the group `admin` on a Mac, of no group elsewhere." In the kind table: "belongs to the identifier 0" and "belongs to a different identifier". In 6.4.2: "one file that the identifier 0 owns, with no write right for a group or for others". In the write check: "a user who is neither the identifier 0, nor an administrator account, nor the user that it runs as".

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-071: Section 6.4.1: the write check names "a real file", and the socket is one. Medium

Requirements: task H14; contract K10 version 0.4.

- Way: on a Linux system engine the socket is `root:docker`, mode 660. Read exactly, the program refuses to start on each such machine; an implementer then makes the rule weaker by guess. The text also does not say how "can be written" is decided (mode bits, group members, access lists).
- Change: "For the socket the rule is for each link and each folder above it, not for the right to connect to the socket. 'Can be written' is decided from the owner, the mode bits and the access list of each one; a group write bit counts unless each member of the group is permitted."
- Add: "It refuses to start on a system engine when the accepted user of the daemon can connect to the socket of the engine."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-072: Sections 6.4.2 and 6.4.7: who writes the adoption record on an engine of a user. Medium

Requirements: task H14; contract K10 version 0.4.

- Way: the settings file holds "Adopted projects … with its recorded paths", only the administrator writes it, and the applications program "reads it". But 6.4.7 says "the applications program records the real path" and "makes the form of the project", which starts Compose. On an engine of a user the applications program cannot write that file. One implementer moves the list to a file of the user; another runs the adoption as the administrator, who then starts a Compose program that the user can write (SF-035 again). The same holds for the step that records the paths and checks the Compose version.
- Who: each program of the user of a Mac, in the second build.
- Change: "The program that writes the settings file runs as the administrator; it starts no program of Docker and opens no socket of an engine. For an adoption, the applications program, as the user that it runs as, makes the form and the comparison and shows the result; the administrator then writes the record."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-073: Section 7 paragraph: "A hub keeps a member of `result` as the machine sent it." Medium

Requirements: task H14; contract K10 version 0.4.

- Way: a machine, or a person with its daemon token (R-231 names machines not owned alone), sends `"rule"`, `"health"` or an unknown member as free text. The hub keeps it, and a screen or an MCP tool gives it to the operator or an AI agent. This breaks "fixed codes and numbers, never text" of version 0.3 and Section 2 ("The hub ignores a member that it does not know").
- Change: replace the sentence with: "The hub checks each member of `result` of the kind `host`: a code that is not in the list of its member is stored as `unknown`; a member that this section does not name is dropped; `service` is null or a whole number from 0 to 31; each count and each number of bytes is a whole number from 0 to 2^53, else `400 MALFORMED`."
- With that change neither a code nor a number carries text from a file. Counts and bytes are numbers of the engine only.

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-074: Section 4 paragraph: a `stop` waits behind a running item, and a key has no limit on installs. Medium

Requirements: task H14; contract K10 version 0.4.

- Way: `stop` is "an item that changes Docker", and the hub gives one at a time. A `stop` waits while an `application_apply` is in `claimed`, `preparing` or `running`, up to 1,800 seconds. An API key may start a first install of a catalogue entry, and only `container_action` has a rate limit. The items of the operator ("the oldest first") also wait behind all installs of a key.
- Who: an API key; an AI agent.
- Change: "`container_action` with `stop` is not counted and does not wait for the place of the item that changes Docker. The hub makes at most 6 container items in a minute, and holds at most 12 that are not final, for one API key and one machine. In one class of the order, an item of a login is before an item of an API key."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-075: Sections 4 and 7 paragraphs: an item that no machine claims has no end. Medium

Requirements: task H14; contract K10 version 0.4.

- Way: the end "`limits.seconds` and 5 minutes … since the claim" needs a claim. Items for a machine that is off stay in the queue; the limit of 6 in a minute is on giving, not on making. When the machine returns after days, it runs each old `restart`, `application_remove` or `application_apply`, and the per-application rule holds back the new items of the operator.
- Who: an API key (`container_action`, `application_back`, a catalogue install); an operator who forgot.
- Change: "A container item that no machine claimed 10 minutes after it was made is final, `failed`, with the cause `orphan`. The hub makes no second item that is equal to one that waits."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-076: Section 7 paragraph and 6.4.1: the machine has no exclusion and no time limit of its own. Medium

Requirements: task H14; contract K10 version 0.4.

- Way (a): the hub ends an attempt (`holds` after a restart of the daemon, `expired`, no answer), and the applications program "finishes the one command". The operator asks again, and the hub gives a second item for the same application while the first command runs. A request on the socket with no hub (R-236) has no order at all.
- Way (b): nothing ends a command on the machine. A registry that never answers (the hub names the address) holds a pull with no end.
- Change: "The applications program runs one item that changes Docker at a time, apart from `container_action` with `stop`, and refuses a second one (`busy`) until the first command has ended. It ends a command when `limits.seconds` have passed since it took the item, and reports `failed` with `limit_seconds`." Add `busy` to the causes of Section 5.

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-077: Sections 6.4.1 and 6.4.4, `ports`: no lowest version of the engine. Medium (not verified)

Requirements: task H14; contract K10 version 0.4.

- Way: on older engines a port published on `127.0.0.1` could be reached from a different host of the same local network. R-229 ("only on the machine itself") then does not hold. I recall the hardening in engine 28.0; I did not check it.
- Who: a host on the local network.
- Change: "It refuses to start when the engine is older than the lowest version that it knows." The check plan must measure that a port on `127.0.0.1` is closed from a second host.

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-078: Section 6.4.7: the comparison at adoption reads three fields. Low to Medium (not verified)

Requirements: task H14; contract K10 version 0.4.

- Way: a variable of the shell of the owner can also set `privileged`, `network_mode`, `cap_add`, `pid`, `user`, `command` or a value of `environment` (for example one that sets a login off). The first `up` from the hub then makes a different stack, and the check does not see it.
- Change: "… refuses the adoption when the configuration hash that Compose computes for a service is different from the label `com.docker.compose.config-hash` of its container; where that cannot be compared, when the image, a port, a mount, the network mode, `privileged`, a capability, a device, the user, the command or the environment is different. A service with no container is shown and is not compared."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-079: Section 12: a `container_action` item makes a machine busy. Low (not verified against K8)

Requirements: task H14; contract K10 version 0.4.

- Way: during a rollout the hub still gives `stop`. A key sends 6 in a minute and the machine reports `busy: true` each time, so an update of the daemon can wait with no end.
- Change: "A `container_action` item does not make a machine busy."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-080: Section 6.4.4 steps 1, 3 and 5: rules that two honest implementers build differently. Low each

Requirements: task H14; contract K10 version 0.4.

- The YAML schema is not named: `restart: no`, `user: 1000:1000`, `mode: 0444` and `published: "8080"` have a different type by implementer. Change: "A scalar is read by the core schema of YAML 1.2. Where a rule asks for a text, a plain scalar is taken as written."
- A filled value is "one scalar of text", but `published`, `target`, `mem_limit`, `pids_limit`, `cpus`, `read_only`, `init` and `retries` need a number or a truth value. Change: "A key whose rule asks for a number or a truth value takes no variable."
- No form for `mem_limit` (unit letters), `cpus` (a decimal number), `stop_grace_period` and the times of `healthcheck`; "the lower of" cannot be computed without one. Change: "`mem_limit` is a whole number of bytes; `cpus` is a decimal number; each time is whole seconds, written as `<n>s`."
- `healthcheck.start_interval` has no minimum, so `interval` "at least 5 seconds" is passed. Change: "`start_interval` is at least 5 seconds; `timeout` and `start_period` are at most `limits.seconds`."
- `mode` has no input rule. Change: "`mode` is a text of 3 or 4 octal digits."
- "A key, at any level, that is not here is refused" also reads on the names below `services`, `volumes`, `networks`, `configs`, `environment`, `labels` and `depends_on`. Change: "These are names, not keys of this list. A name of `environment` has no `=`; a value that is null is refused."
- `published` has no rule for "absent". Change: "`published` is always present."
- "its own limit" (memory, processes, processors, grace time, free disk) has no value and no place. Change: say that each is a constant of the program, with its value, or a setting of 6.4.2.
- The flags of `up` for `application_apply` are not said, though 6.4.7 says them for an adopted project. Change: "`up -d --remove-orphans --pull never --no-build`."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-081: Section 6.4.4 step 3: the variable form and the environment file. Low

Requirements: task H14; contract K10 version 0.4.

- Not said: whether `text` may hold `}` or `$` (`${A:-${B}}`); an empty line, a line that starts with `#`, a line with no `=`, a carriage return, a NUL.
- Effect: a difference between the check of the hub and the machine; step 4 still checks the result.
- Change: "`text` has no `$` and no `}`. In the environment file an empty line is ignored; each other line with no `=`, with a name that breaks the rule, or with a carriage return or a NUL is refused; `#` has no meaning."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-082: Section 6.4.4 step 5: characters that the reader of Compose can take as a line end or refuse. Low (not verified)

Requirements: task H14; contract K10 version 0.4.

- Way: U+0085, U+2028, U+2029, U+007F and U+0080 to U+009F inside a JSON string. A YAML reader can fold them, so the value that Compose reads differs from the checked one. It stays one scalar; I found no way to structure.
- Change: "The writer escapes each character below U+0020, U+007F to U+009F, U+2028, U+2029 and U+FEFF as `\uXXXX`, and writes no pair of surrogates; a NUL in a value is refused."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-083: Section 6.4.1: the environment and configuration rules are said for `docker` only. Low

Requirements: task H14; contract K10 version 0.4.

- Way: step 6 starts the Compose program for an application with no sentence on its environment. `DOCKER_HOST`, `DOCKER_CONTEXT`, `COMPOSE_FILE` and a `.env` in the project folder change what Compose does. A `config.json` with `credsStore`, `credHelpers` or plug-in entries starts other programs, as the administrator on a system engine.
- Change: "The same rules apply to the Compose program. The configuration folder can be written only by the user that the program runs as; its `config.json` has the member `auths` only, else the program refuses to start. The working folder of Compose is `files/`, which holds no file named `.env`."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-084: Section 7 paragraph: `limits.seconds` has no maximum for three types, and some refusals have no cause. Low

Requirements: task H14; contract K10 version 0.4.

- `application_remove`, `application_back` and `docker_prune` have no maximum; the per-application rule and "Waiting for the machine" then last as long as the hub writes. Change: "at most 600 for `application_remove`, `application_back` and `docker_prune`."
- No cause is named for: a second `application_back`, or one with nothing kept; `pull` false with no digest; a project of the same name in a different folder; a name in "Protected"; a `start` that is not permitted; an identifier that the engine does not have. The hub reads an unknown cause as `failed`, so a code made by guess is lost. Change: name the cause of each in the table of Section 5.

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-085: Section 6.4.2: the pair of origin and device. Low

Requirements: task H14; contract K10 version 0.4.

- The form of the origin is not said (letter case, default port, last `/`); a difference gives a false refusal. Change: "The origin is the scheme, the host in lower case and the port, always written."
- It is not said that the record is deleted when the administrator sets "Manage applications" on again. Change: add that sentence.
- A program of the user of the daemon can send a false first pair, and the real daemon is then refused until the administrator acts. This is inside R-236 as loss of service only. Change, optional: "The administrator can name the pair when he sets the setting on."
- It is not said how the daemon knows what to send in `applications`. Change: "The daemon sends `on` only when the applications program answered on the socket that the setting is on and the pair is the recorded one."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-086: Section 6.4.1: the paths are checked "at each start" only. Low

Requirements: task H14; contract K10 version 0.4.

- Way: on a Mac a helper of Docker that runs as root makes the link `/var/run/docker.sock` again for the user who starts Docker Desktop. A program that uses the recorded path later talks to a different engine than the one it checked.
- Change: "It gives each command the real paths that it resolved at the start, and reads the owner of the real socket again before each item; a different owner ends the program."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-087: Section 6.4.2, row "Registries with a login". Low

Requirements: task H14; contract K10 version 0.4.

- Way: with a login named, a file from the hub can pull each image that the login can read and run it with a command of its choice. Thus a person who controls the hub reads the private images of the owner. The row does not say so, though Section 3 says "adds what its row says".
- Change, in the row: "A person who controls the hub can then get and read each image that this login can read."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-088: Eleven sentences of contract K10 version 0.4 contradict each other

Requirements: task H14; contract K10 version 0.4.

What it is, in the words of the reviewer (its points C1 to C11):

- C1. 6.4.9 says "`data_not_restored`"; the Section 7 paragraph says the member is "`dataNotRestored`, a truth value".
- C2. Whether a container item other than `stop` is refused for `unclean`:
- Section 4 paragraph: "the hub gives a container item to a machine that is `unclean`".
- Section 5 paragraph: only "`stop` is never refused for `policy` or for `unclean`"; the Section 5 table has `unclean` with no pointer.
- Section 9 third point (version 0.3, no pointer): "sets itself `unclean`, claims no item".
- Change: "No container item is refused for `unclean`", and a pointer in Section 9.
- C3. Section 4 first paragraph (version 0.3, no pointer): "asks for work each 10 seconds while its switch is on and it has a free slot" and "While its switch is off … one in each hour". The paragraph at the end says the opposite when `applications` is `on`.
- C4. `WORK_OFF`:
- Section 7 (version 0.3, no pointer): "`403 WORK_OFF` to a report end the job at once, for each type".
- Section 11: "Ends each item that it holds".
- Section 7 paragraph: a container item is not ended by `WORK_OFF`. It is not said what a `WORK_OFF` to a report of a job does to a container item that the same machine holds.
- Change: "`WORK_OFF` ends jobs only."
- C5. 6.4.5 says `files/` holds "the same three of the earlier version" (with the final form); 6.4.6 says `keep` holds "the Compose file as it came, the environment file and the image digests" (no final form; the digests are not in 6.4.5).
- C6. Section 11, column "Daemon does", rows `TOKEN_REFUSED`, `WRONG_DEVICE` and `NOT_HOLDER` ("ends the job at once", "deletes each thing"): no pointer to the Section 7 paragraph, where the applications program "finishes the one command" and "does not undo a start".
- C7. Section 7 (version 0.3, no pointer): "`finishing`: the job ended and the machine deletes each thing"; Section 4 paragraph: `finishing` is the wait for health. The diagram has no change `running` to `done`, and it is not said that a `container_action` or a `docker_prune` goes through `finishing`.
- C8. Section 12, second point: "gives that machine no item until its update ends"; first point: the hub still gives `container_action` with `stop`.
- C9. 6.4.4 step 1 names "a secret", and the top level has "no `secrets`".
- C10. Section 6 first line (version 0.3, no pointer): "There is no type that runs a command which the hub names"; its replacement is after Section 6.3.
- C11. The status line names the paragraphs "in Sections 1 to 9 and 13"; Sections 11 and 12 also have version 0.4 sentences.

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-089: The clean-up with "All containers" on can remove an adopted project, against R-211

Requirements: task H14; contract K10 version 0.4, Section 6.4.10; R-211, R-227.

What it is, in the words of the reviewer:

- SF-089. R-211 point (2) ("does not remove the project") and 6.4.7 ("There is no `down`") against 6.4.10.
- With "All containers" on, `docker_prune` removes "what `docker container prune`, `docker network prune` … remove". After an `adopted_apply` with `stop`, that is each container and network of the adopted project.
- R-227 opens "the other containers", not the adopted ones.
- Change in 6.4.10: "In each case it removes no container and no network of an adopted project."
- K2. R-246: "Each program of that user holds it with no Anima" is true for the engine. It is not said for the settings file under SF-070; with the definition of SF-070 the text agrees with R-246 point (3).
- I found no other contradiction. R-228, R-229, R-230, R-231, R-232, R-233, R-235, R-236 and R-238 are stated in the sense of each ruling, neither softer nor wider. Section 6.4.12 agrees with R-234 row by row; "a choice with a fixed list" is inside "the install of an entry".
- One sentence to add in 6.4.13 (HOST-018), so that R-226 holds on a system engine: "The daemon gets these values from the applications program, not from the engine."

State: Open. The text is the contract (version 0.4) and no code exists. Found by the fourth read of 2026-11-19. Version 0.5 of the contract has the change that this entry proposes.

### SF-139: A failed stop or a refused image removal left `files/` with its secret values. High

Requirements: task H31; contract K10 Section 6.4.8 ("It deletes `files/` of the application in each case").

What it is: the plan of `application_remove` had the steps: no `.env`, `compose down`, one `image rm` for each pulled image, then the deletion of `files/`. The caller stops a plan at the first step that fails. Thus a failed `down`, or an `image rm` that the engine refuses because a different application uses the image, left `files/` with the environment file and the final form.

Where: `crates/anima-applications/src/work/removal.rs`, `crates/anima-applications/src/plan.rs`.

Effect, and who can cause it: the hub, with a removal of an application whose image a different application uses. Effect: the secret values of the application stay on the machine after its removal.

Mitigation now: two new step kinds. `Step::DeleteFolderInEachCase` deletes `files/` directly after the stop and runs also when an earlier step failed. `Step::Attempt` removes an image; its failure does not stop the plan. `binds/` is deleted only after a stop that did not fail. A test shows the order.

State: Open. The correction is built on the branch `hosted/apps-h31`, commit `d2455995`. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.

### SF-137: The clean-up compared names of images, not digests, and could remove a kept image. Medium

Requirements: task H31; contract K10 Section 6.4.10 ("it never removes an image that `keep` holds").

What it is: `docker_prune` held an image when the text `name@digest`, made from the name in the file, was in the `RepoDigests` of the engine. The engine writes the short name (`nginx@sha256:…`); the file can name `docker.io/library/nginx:1`. With "All containers" on, an image of a kept version with no tag and no container was removed.

Where: `crates/anima-applications/src/work/prune.rs`.

Effect, and who can cause it: the hub, with `docker_prune` and `images`. Effect: `application_back` has no image to start.

Mitigation now: an image is held when the digest of one of its names is a digest of the version that runs or of the kept version of an application. The name part is not compared. `application_remove` with `images` true also leaves out an image whose digest a different application holds. Tests show both.

State: Open. The correction is built on the branch `hosted/apps-h31`, commit `d2455995`. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.

### SF-132: It is not proven that each Compose version obeys `--host` and `--config`. Medium

Requirements: task H31; contract K10 Section 6.4.1.

What it is: the program starts the Compose program with `--host unix://<socket> --config <folder>` before the verb, and gave only `DOCKER_CONFIG` in the environment. No test with a real Compose program shows that each version from the lowest that the program knows takes `--config` and obeys `--host`. If a version does not obey `--host`, it uses the engine of its default socket, which the program did not check.

Where: `crates/anima-applications/src/plan.rs`.

Effect, and who can cause it: no attacker; a fault of the program. Effect: a command goes to an engine that the start checks did not check.

Mitigation now: each command also gets `DOCKER_HOST` with the checked socket in the environment that the program sets. The arguments stay. A comment in the code and the row of task H31 say that part 2 proves the exact list of arguments with a real Compose program, the lowest and the current version, before it does a plan.

State: Open until a real Compose program proves the list. The part in the environment is built on the branch `hosted/apps-h31`, commit `2663858d`. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.

### SF-138: The records said that a new version runs before its start. Medium

Requirements: task H31; contract K10 Sections 6.4.6 and 6.4.9.

What it is: the plan of an apply moved the current version to the kept names and wrote the new Compose file, environment file and digests in place before `up`. A failed start thus left records that said that the new version runs, and a `keep` 1 replaced the last good kept version with a version that did not start.

Where: `crates/anima-applications/src/work/apply.rs`, `crates/anima-applications/src/work/back.rs`, `crates/anima-applications/src/plan.rs`.

Effect, and who can cause it: no attacker; a failed start. Effect: `application_back` goes to a wrong version, and `pull` false uses digests that never started.

Mitigation now: an apply and a back write the three records of the new version under staged names before the start, and move them in place only after the start; the kept version is replaced or deleted only after the start. The final form is written in place before the start, because Compose reads it. Tests show the order.

State: Open. The correction is built on the branch `hosted/apps-h31`, commit `2663858d`. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.

### SF-134: The debug text of a plan showed values of the environment file. Low

Requirements: task H31; `LOG-007`.

What it is: `Prepared`, `Files`, `Kept`, `Step::Write`, `Plan`, `FinalForm` and `Checked` of compose-rules had a derived `Debug`. Their debug text holds the bytes of the environment file or the final form, which hold secret values.

Where: `crates/anima-applications/src/work/apply.rs`, `work/back.rs`, `plan.rs`, `final_form.rs`; `crates/compose-rules/src/lib.rs`.

Effect, and who can cause it: no attacker; a log line or a panic message that a later part writes. Effect: a secret value in a log.

Mitigation now: a hand-written `Debug` for each that shows only the length of the bytes. `Plan`, `Planned` and `Accepted` hold only such steps. A test shows that the debug text of each holds no value.

State: Open. The correction is built on the branch `hosted/apps-h31`, commit `2663858d`. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.

### SF-136: A record of the pair that cannot be read looked like no record. Low

Requirements: task H31; contract K10 Section 6.4.2.

What it is: the checks took the record of the pair as `Option`. A file that the caller cannot read was thus the same as no file: the next request became the first pair, and a different hub was accepted.

Where: `crates/anima-applications/src/pair.rs`, `crates/anima-applications/src/work.rs`.

Effect, and who can cause it: a program of the user of the daemon that damages the file, if it can write it; a fault of the disk. Effect: the protection of a machine that moved to a different hub is lost.

Mitigation now: the file has three states: none, cannot be read, a record. "Cannot be read" refuses each container item with `applications_off`. The file must be deleted when the administrator sets "Manage applications" on again; that is a duty of part 2 and of task H32.

State: Open. The correction is built on the branch `hosted/apps-h31`, commit `2663858d`. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.

### SF-140: The settings file is checked for its owner and mode only. Low

Requirements: task H31; contract K10 Sections 6.4.1 and 6.4.2.

What it is: the program checks that the settings file belongs to the identifier 0 and has no write right for a group or for others. Contract Section 6.4.2 asks no more. A link in the path of the file, a folder above it that a different user can write, or an access list, is not checked.

Where: `crates/anima-applications/src/settings/guard.rs`.

Effect, and who can cause it: a user who can write a folder above the settings file. Effect: he can put a settings file of his own in its place.

Mitigation now: none in the code; the code does what the contract says.

Proposed change of the contract text, for the owner of contract K10: in Section 6.4.2, the rule of Section 6.4.1 applies to the settings file and to each folder above it: each link is resolved, and no link, no real file and no folder above it can be written by a user who is neither the identifier 0, nor an administrator account, by the owner, the mode bits and the access list. The contract file is not changed in this branch.

State: Open, for the owner of contract K10. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.

### SF-133: Forms that compose-rules accepted: carriage returns, `=` in a name, two texts for one target. Low

Requirements: task H28, task H31; contract K10 Section 6.4.4.

What it is: the reader of the environment file cut lines with `lines()`, which takes a carriage return before a line feed as part of the line end, and skipped a line of only spaces. The map form of `environment` accepted a name with `=`. A mount target, a config target and a `tmpfs` path accepted `/.`, `//`, an empty part, a `.` part and a `/` at the end, so that two different texts named one path and "different targets" was not exact.

Where: `crates/compose-rules/src/variables.rs`, `declared.rs`, `forms.rs`.

Effect, and who can cause it: the hub, with a file or an environment file. Effect: Compose reads a different value than the check read, or two mounts of one service name one path.

Mitigation now: the lines are cut at the line feed only, and a line with a carriage return is refused. A line of only spaces is not empty and has no `=`, so it is refused (step 3 of Section 6.4.4). A name of `environment` has no `=`. A target and a `tmpfs` path have one form: absolute, not `/`, and no empty part, no `.` part and no `..` part. Tests show each refused case.

State: Open. The correction is built on the branch `hosted/apps-h31`, commit `dccda56b`. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.

### SF-135: One origin of a hub could have two texts. Low

Requirements: task H31; contract K10 Section 6.4.2.

What it is: the origin accepted an IPv6 address in each form that parses (`fd7a:0::1` and `fd7a::1`), an IPv4 address written as IPv6, and a host with an empty label (`http://a..b:1`). One hub could thus send two texts, and the record of the pair would refuse a hub that did not move.

Where: `crates/anima-applications/src/forms.rs`.

Effect, and who can cause it: no attacker; a daemon that writes the origin in a different form. Effect: a false refusal (`applications_off`).

Mitigation now: one text for each address: an IPv6 address only in its canonical short form (RFC 5952), no IPv4 address written as IPv6, an IPv4 address only in its usual form, and a name with no empty label and a last label that is not all digits. `unix:<path>`, the origin of a hosted hub, stays refused; an open decision of the hosted applications plan asks for it.

State: Open. The correction is built on the branch `hosted/apps-h31`, commit `2663858d`. Found by a separate reviewer of part 1 of task H31 on 2026-11-20.
### SF-144: The converter writes each network alias for each network, so a small command makes a very large file. High

Requirements: HOST-022, R-150; task H29 of [hosted-applications-plan.md](plans/hosted-applications-plan.md).

What it is: `networks()` in `crates/hub/src/work/containers/compose_file/draft.rs` gave each network the whole list of the network aliases, so the size of the file was the number of networks times the number of aliases. A command of 65,515 bytes (about 2,800 `--net` options and aliases) made a `composeFile` of 92.6 MB, with 572 MB of memory in the hub. With aliases of GraphQL, one request could ask for tens of GB.

Who can cause it: each signed-in caller and each API key, also a read key.

The correction: a command has at most 32 networks and at most 32 network aliases; more is the refusal `TOO_MANY_NETWORKS`. A file larger than 256 KiB, the most that the check reads, is the refusal `FILE_TOO_LARGE`, so the converter never makes a file that its own check refuses. No other option is written to more than one place more than a fixed number of times. Tests: `tests/refused.rs` (`host_022_more_than_32_networks_or_aliases_is_refused`, `host_022_a_file_larger_than_the_check_reads_is_refused`).

State: Open. Found by a separate reviewer on 2026-11-20 in the first commit of task H29 (`2773ddf1`). The correction is built on the branch `hosted/apps-h29` (commit `0f4bbdb7`), with a test. The entry stays Open until the operator closes it.

### SF-141: One request can hold about 250 checks of the largest file. Medium

Requirements: HOST-022, API-004; task H29.

What it is: `composeFileCheck` and `composeFromDockerRun` had the complexity 1. One request of 1 MiB could ask for about 250 checks of a file of 256 KiB through one variable, about 4 seconds of a worker of the runtime.

Who can cause it: each signed-in caller and each API key.

The correction: each of the two fields has the complexity 100 with the limit of 500 of the schema, so one request holds at most four. Each check and each conversion runs on a thread for blocking work (`spawn_blocking`), under the log and the span of the request, so the test of the log still reads its lines. Test: `crates/hub/tests/it/containers/compose_file.rs` (`host_022_one_request_holds_at_most_four_checks_or_conversions`).

State: Open. Found by a separate reviewer on 2026-11-20 in the first commit of task H29 (`2773ddf1`). The correction is built on the branch `hosted/apps-h29` (commit `0f4bbdb7`), with a test. The entry stays Open until the operator closes it.

### SF-146: The writer of the converter leaves characters that YAML does not print. Low

Requirements: HOST-022; task H29.

What it is: `quoted` in `compose_file/writer.rs` escaped the control characters and three more, but wrote U+FFFE, U+FFFF and other characters outside the printable set of YAML as they are. The reader of Compose refuses such a file.

The correction: the writer escapes each character outside the printable set of YAML 1.2, and also U+0085, U+2028, U+2029 and U+FEFF. Test: `tests/written.rs` (`host_022_each_character_that_yaml_does_not_print_is_an_escape`).

State: Open. Found by a separate reviewer on 2026-11-20 in the first commit of task H29 (`2773ddf1`). The correction is built on the branch `hosted/apps-h29` (commit `0f4bbdb7`), with a test. The entry stays Open until the operator closes it.

### SF-145: The reader of shell words keeps as text an expansion that a shell does. Low

Requirements: HOST-022; task H29.

What it is: the reader of shell words (`compose_file/words.rs`) kept as text a brace expansion (`{80,443}`), a `~` at the start of a word, `*`, `?` and `[` out of quotes, `$[1+2]` and a quote in `${A:-'x'}`, and read a carriage return alone as a space. A shell changes each of these, so the file did not hold what the command does.

The correction: each is refused with a fixed code: `BRACE_EXPANSION`, `TILDE_EXPANSION` (also after `=` or `:`), `PATTERN`, `ARITHMETIC_EXPANSION`, `VARIABLE_NOT_KEPT` for a quote in a kept variable, and `CONTROL_CHARACTER` for a carriage return that is not part of a line end. In quotes, each stays as text. Test: `tests/refused.rs` (`host_022_each_expansion_of_a_shell_with_no_dollar_is_refused`).

State: Open. Found by a separate reviewer on 2026-11-20 in the first commit of task H29 (`2773ddf1`). The correction is built on the branch `hosted/apps-h29` (commit `0f4bbdb7`), with a test. The entry stays Open until the operator closes it.

### SF-142: A problem of the check shows a secret that the operator wrote in the place of a key. Low

Requirements: HOST-022, LOG-007; task H29.

What it is: a problem of the check showed a name of a key or of a service when it was made of safe characters. A secret written in the place of a key (`hunter2: 1`) or as the name of a service (a token of GitHub) was shown in the problem, in the output of the command and in the result of the MCP tool. The text of the first commit said that a problem holds "never a value of the file"; that was not true for such a name.

The correction: a problem gives a key by its name only when Compose defines that name, and a service by its number in `services` (`serviceNumber` in K1 in place of `service`). An unknown key, an extension and the name of a service are not shown. The list of the options that are not converted names an option that Docker does not have as `(an unknown option)`. Test: `tests/secrecy.rs` (`host_022_a_problem_names_only_a_key_that_compose_defines_and_a_service_by_its_number`) and the hub test with a secret as a key and as the name of a service.

State: Open. Found by a separate reviewer on 2026-11-20 in the first commit of task H29 (`2773ddf1`). The correction is built on the branch `hosted/apps-h29` (commit `0f4bbdb7`), with a test. The entry stays Open until the operator closes it.

### SF-143: The MCP cleaning can change the Compose file that an agent gets. Low

Requirements: HOST-022, MCP-008; task H29.

What it is: `mcp/untrusted.rs` gave the cap of 4,000 characters with kept lines to each field named `composeFile` in each result of each tool. The cleaning also removes invisible characters, so an agent could get a Compose file that is different from the file of the hub, with no sign of it.

The correction: only the top-level field `composeFile` of `anima_compose_from_run` keeps its lines (`cleaned_result`). The tool gives the file only when the cleaning does not change it; else `composeFile` is null, `withheld` says why, and `fileLength` gives the length of the whole file. The description of the tool says that an agent must not install a file from the result without a person reading it. Tests: `mcp_008_only_the_file_of_the_compose_tool_keeps_its_lines` and `mcp_008_a_file_that_the_cleaning_would_change_is_withheld`.

State: Open. Found by a separate reviewer on 2026-11-20 in the first commit of task H29 (`2773ddf1`). The correction is built on the branch `hosted/apps-h29` (commit `0f4bbdb7`), with a test. The entry stays Open until the operator closes it.

## The security review of the routing on the hub (task H21, 2026-11-20)

A separate reviewer read Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md) on 2026-11-20. No code existed. The text is corrected in the same branch; the build of task H21 builds the rules.

### SF-231: The proxy of the hub could reach the dial socket of the link, and so port 22 of each machine. High

Requirements: HOST-046, task H21; R-302.

What it is: A parser fault in the proxy, which reads each request from the internet, gives its process. If that process can open the dial socket of the link, the control socket of the link, the listener of the hub or the network of the pool, an attacker on the internet gets SSH on each machine whose port 22 is on. The text said that the proxy takes an identifier of an application, but nothing enforced it.

Where: Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); the code of task H21.

Effect, and who can cause it: Anyone on the internet who finds a fault in the proxy. Effect: the sessions and the machines of each customer of that hub.

Mitigation now: Section 12.3 now says that the user of the proxy cannot open those sockets or the database, has no network route but its one interface to the hub and the outbound ACME and DNS, and that a test shows it.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; the code of task H21 is not merged. Found by a separate reviewer on 2026-11-20.

### SF-232: Who may make an application public was not stated. High

Requirements: HOST-046, task H21; R-302.

What it is: An API key, an MCP agent or a person who took over the hub could add a public name to an application whose port is open only for a look in the hub: an administration page, or an application that holds the socket of the engine, is then on the internet. The consent of the machine (OD-HOST-29) covers "the hub may reach this port", not "the internet may reach it".

Where: Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); the code of task H21.

Effect, and who can cause it: A holder of an API key or a taken-over hub. Effect: a page that must stay private is public.

Mitigation now: Section 12.3: only a person with a login or a browser session, after a second factor; no API key and no MCP tool; no application that holds the socket of the engine. OD-HOST-43 asks him for a second consent at the machine.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; the code of task H21 is not merged. Found by a separate reviewer on 2026-11-20.

### SF-234: The token of the proof of a name, and the names that Anima gives, could be taken by a different hub. Medium

Requirements: HOST-046, task H21; R-302.

What it is: The text did not say who makes the token, so a hub could give a token that it copied from a different hub. A name that Anima gives could be given again to a new customer, who then gets the cookies, saved passwords and callbacks of the old one. One failed DNS read could remove a name.

Where: Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); the code of task H21.

Effect, and who can cause it: A customer with a hub of the pool. Effect: the traffic of a different customer's name.

Mitigation now: Section 12.4: the cloud service makes a random token of at least 128 bits bound to the hub and the name; hub identifiers are never used again; no wildcard names; a name is removed only after several failed reads; a name that Anima gives is proven by allocation, never given again, and leaves the door with the hub.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; the code of task H21 is not merged. Found by a separate reviewer on 2026-11-20.

### SF-229: Forwarded headers of the client were kept, and the log could hold tokens of an application. Medium

Requirements: HOST-046, task H21; R-302.

What it is: Adding to an `X-Forwarded-For` that the client sent keeps a false address that an application can trust. A `Host` that is not the SNI name, or content on port 80, makes a second path. A log of the request line keeps reset tokens and OAuth codes.

Where: Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); the code of task H21.

Effect, and who can cause it: Anyone on the internet. Effect: an application trusts a false address; secrets of an application in the log of the hub (LOG-007).

Mitigation now: Section 12.2 and 12.3: each `Forwarded`, `X-Forwarded-*` and `X-Real-IP` is removed and set again; the PROXY protocol only from the door; 421 when `Host` differs from SNI; port 80 gives only ACME and a redirect; the log has only the name, the bytes, the status and the time.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; the code of task H21 is not merged. Found by a separate reviewer on 2026-11-20.

### SF-233: The target of a route could change after it was made public, or be a port of a session. Medium

Requirements: HOST-046, task H21; R-302.

What it is: On a hub that a person hosts, a changed host of a device (an API key, or a name that a DNS rebinding changes) points a public name at a different host of the network, a metadata address or the hub itself. A record of an application that names port 22 would pass the rule "a port that the record names".

Where: Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); the code of task H21.

Effect, and who can cause it: A holder of an API key, or a DNS rebinding. Effect: a public name reaches a host or a port that must stay private.

Mitigation now: Section 12.3: the target is fixed when the name is made public; loopback addresses and ports of the hub, link-local addresses and `169.254.169.254` are refused; a change needs the rights of a publish; the port of an application is never 22, 5900, 3389 or a port of the link or the daemon.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; the code of task H21 is not merged. Found by a separate reviewer on 2026-11-20.

### SF-228: Certificates under the shared address of the pool, and the owner of the ACME key. Medium

Requirements: HOST-046, task H21; R-302.

What it is: Let's Encrypt limits new accounts for each address, and all hubs of the pool share one. A domain of the names that Anima gives that is not on the Public Suffix List shares one weekly limit. A wildcard certificate would put one key in each hub. The text gave the ACME work to both the hub and the proxy.

Where: Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); the code of task H21.

Effect, and who can cause it: Many new hubs at one time, or one customer with many names. Effect: no certificate for a time, for each customer.

Mitigation now: Section 12.5: the hub holds the account and its key; no wildcard certificate; no name that Anima gives before its domain is on the Public Suffix List; the old hub deletes the key when a name moves. R-798 decides OD-HOST-44: one account for each hub, held by that hub, with a limit of new hubs each hour, and the challenge `DNS-01` through the API of Cloudflare. The door then routes no ACME challenge (item 7 of Section 12.4), so the sentence "the door routes the ACME challenges by its table only" no longer applies.

The review of the DNS-01 issuer (2026-12-10, branch `hosted/h22-dns01-cloudflare`, commit 2c8f8b6e9) reads the built part: the key of the account is made at the first order and kept sealed in the data of the hub, bound to its directory; the hub registers at most once each hour with one atomic `UPDATE`, also after a failure, and keeps the same key, so a second registration finds the same account and adds none. Two parts of this entry are not built. The limit of new hubs each hour is a rule of the cloud service, and its plan must set it below the limit of new accounts for each address of Let's Encrypt (read its current page). And the new credential, a token that can change the DNS of a whole zone, brings SF-463 (High, the pool) and SF-465 (Medium).

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; the code of task H21 is not merged. The account of each hub is built on the branch `hosted/h22-dns01-cloudflare` (commit 2c8f8b6e9) and is not merged; the limit of new hubs each hour is not built. Found by a separate reviewer on 2026-11-20.

### SF-230: Public traffic can slow the sessions on the same link. Medium

Requirements: HOST-046, task H21; R-302.

What it is: A flood to one name fills the tunnel of the link to a machine, and SSH and VNC on the same tunnel stall. The text said that the door never cuts the sessions, which is true and does not help.

Where: Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); the code of task H21.

Effect, and who can cause it: Anyone on the internet. Effect: the operator loses his sessions to that machine during the flood.

Mitigation now: Section 12.7: the hub limits the streams and the bandwidth of public routes for each link and gives the sessions priority; the absolute sentence is gone.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; the code of task H21 is not merged. Found by a separate reviewer on 2026-11-20.

### SF-227: Smaller points: claims about the door, wake, abuse and a hub on the same site. Low

Requirements: HOST-046, task H21; R-302.

What it is: The text wrote what the door does as a fact, but the door is in the private cloud plan. The door cannot answer a page inside TLS with option R1. Requests from the internet could wake a failing hub again and again. The switch for abuse had no message to the customer. A hub that a person hosts on the same registered domain as an application is same-site for cookies. The seal of keys protects nothing if its key is in the same backup.

Where: Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); the code of task H21.

Effect, and who can cause it: Various. Effect: claims that are not true, and smaller denial of service.

Mitigation now: Section 12: each sentence about the door is a request to the cloud plan; the proxy is installed only when the operator asks; a wake only when a machine is online and a limited number of times each hour; a record, a message and a review for each removal; a warning for the same site; the place of the key of the seal is a question for the cloud plan.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; the code of task H21 is not merged. Found by a separate reviewer on 2026-11-20.

## The code review of the routes (2026-11-21)

A separate reviewer read the code of task H21 on the branch `hosted/apps-h21` on 2026-11-21: `crates/hub/src/work/routes.rs`, `crates/hub/src/work/routes/` and `crates/route-proxy/`. The design is Section 12 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md). Four findings of severity Medium and four of severity Low; two of the Low ones stay open.

### SF-331: The target of a route came from the person, not from the record of the application. Medium

Requirements: HOST-046, task H21; R-302; SF-233.

What it is: `addApplicationRoute` took the port, the application identifier and the mark "holds the socket of the engine" from its input and trusted them. A link address passed the address check with no port check, so each port of a device was reachable, and the refused ports were only 22, 5900, 3389, 8443 and 4822: the Docker API, the kubelet, databases and Prometheus could be made public.

Where: `crates/hub/src/work/routes.rs` (`add`), `crates/hub/src/work/routes/graphql.rs`, `crates/hub/src/work/routes/target.rs`.

Effect, and who can cause it: A person with a login and a second factor, or a person who took over such a session. Effect: a port that controls the machine is on the internet.

Mitigation now: The input has no `holdsEngineSocket`. The hub keeps no record of an application with its ports before task H6, so a route has the new state `APPLICATION_RECORD` (`application_recorded`, false) and never serves until that record names its device and port and no socket of the engine. `check_port` also refuses 2375, 2376, 10250, 41641, 3478, 5432, 3306, 6379, 27017 and 9090, and `check_address` applies it to a link address too. Tests: `the_ports_of_the_engine_the_link_databases_and_metrics_are_refused`, `a_link_address_passes_only_with_the_port_of_an_application`, and the stored route that waits for the record.

State: Open (built in `274463241`). Found by a separate reviewer on 2026-11-21.

### SF-332: The proxy opened a tunnel for each `Upgrade: websocket` without the answer 101. Medium

Requirements: HOST-046, task H21; SF-229.

What it is: After a request with `Upgrade: websocket` the relay copied both ways at once. A client could then send a second request that the proxy never read, past the rewrite of the headers and the check of `Host`.

Where: `crates/route-proxy/src/relay.rs`, `crates/route-proxy/src/head.rs`.

Effect, and who can cause it: Anyone on the internet. Effect: a request with forged forwarded headers or a cookie of a hub reaches the application.

Mitigation now: The relay sends the status line of the application to the client first. It copies both ways only when the application answers 101 and the request had a `Sec-WebSocket-Key`; each other answer goes back as a plain one and the connection ends. A request with no key is a plain request (`connection: close`). Tests: `an_upgrade_goes_both_ways_only_after_a_101`, `an_upgrade_that_the_application_refuses_is_a_plain_answer`, `an_upgrade_without_its_key_is_a_plain_request`.

State: Open (built in `274463241`). Found by a separate reviewer on 2026-11-21.

### SF-327: No time limit and no cap before the name of a connection was known. Medium

Requirements: HOST-046, task H21; Section 12.7.

What it is: The limits of a name applied only after the TLS handshake. A client could open many connections and send no byte, or one byte at a time, to the PROXY header, the handshake, the head or a relay, on port 443 and on port 80. The stream of the hub to an application had no time limit either.

Where: `crates/route-proxy/src/serve.rs`, `crates/route-proxy/src/relay.rs`, `crates/hub/src/work/routes/door.rs`.

Effect, and who can cause it: Anyone on the internet. Effect: the proxy runs out of connections or memory, and each name stops.

Mitigation now: Settings with defaults: 10 s for the handshake with the PROXY header (`ANIMA_ROUTE_PROXY_HANDSHAKE_SECONDS`), 10 s for the head (`ANIMA_ROUTE_PROXY_HEAD_SECONDS`, answer 408), 60 s for the head and the body of one request together (`ANIMA_ROUTE_PROXY_REQUEST_SECONDS`), 300 s with no byte on a stream (`ANIMA_ROUTE_PROXY_IDLE_SECONDS`); 1024 connections in all and 8 for each client before the handshake and for the life of the connection (`ANIMA_ROUTE_PROXY_OPEN_TOTAL`, `ANIMA_ROUTE_PROXY_OPEN_PER_CLIENT`), and 256 on port 80 (`ANIMA_ROUTE_PROXY_OPEN_PLAIN`). The cap of a client is below the 32 streams of one link (`ANIMA_ROUTES_STREAMS_PER_LINK`), so one client cannot hold each stream of a device. A client is the /64 of an IPv6 address and the whole address of IPv4, so a host cannot take more places with more addresses of its own network. In door mode the proxy reads a PROXY header only from a peer in `ANIMA_ROUTE_PROXY_DOOR_ADDRESSES`; with no address, each connection is closed before a byte is read. The hub waits 10 s for a request line of the proxy and ends a stream after 300 s with no byte. Tests: `a_listener_caps_its_connections_in_all_and_for_each_client`, `the_addresses_of_one_64_share_the_cap_of_one_client`, `a_client_is_its_64_of_ipv6_and_its_address_of_ipv4`, `a_stream_with_no_byte_for_its_idle_time_ends`, `each_byte_starts_the_idle_time_again`, `a_body_that_comes_one_byte_at_a_time_ends_at_the_deadline_of_its_request`, `only_an_address_of_the_door_may_send_a_proxy_header`, and the defaults of the settings.

A re-read of `19e7fd03a` on 2026-11-21 found three more points, decided overnight on the recommendation of the orchestrator (R-365): (Medium) slow clients of several networks could hold each stream of the link of one device; (Medium) the answer to a client that reads it one byte at a time had only the idle time; (Low) false UDP sources could fill the flows of a stream. Built in `bb0bce295`: one route keeps at most 16 connections open (`ANIMA_ROUTE_PROXY_CONNECTIONS`, below the 32 streams of a link), and a TCP stream and a WebSocket after its `101` hold their place until they end; each write to a client must finish within 30 s (`ANIMA_ROUTE_PROXY_WRITE_SECONDS`), or the connection ends; a UDP stream opens at most 8 new flows each second with a burst of 16 (`ANIMA_ROUTE_PROXY_UDP_NEW_PER_SECOND`). Tests: `a_tcp_stream_holds_a_place_of_its_route_until_it_ends`, `a_websocket_after_its_101_holds_a_place_of_its_route`, `a_write_to_a_client_that_does_not_read_ends_at_its_time`, `a_udp_stream_opens_only_its_new_flows_each_second`, `a_bucket_takes_its_burst_at_once_and_then_its_rate`, and the defaults of the settings.

A re-read of `33e4fb787` on 2026-11-21 found two more points, decided overnight on the recommendation of the orchestrator (R-365): (Medium) the cap of each route let several routes of one device hold each stream of its link; (Low) the bucket of new UDP flows is one for each stream, so one sender of false sources could take each new flow. Built in `68c9a7ab5`: the hub limits the streams of the routes of one device together (`ANIMA_ROUTES_STREAMS_PER_DEVICE`, 16), and refuses a value at or above the streams of the link (`ANIMA_ROUTES_STREAMS_PER_LINK`, 32); a UDP stream keeps at most 4 flows from one source network, the /24 of IPv4 and the /64 of IPv6 (`ANIMA_ROUTE_PROXY_UDP_FLOWS_PER_NETWORK`). Tests: `two_routes_of_one_device_share_the_limit_of_the_device`, `the_streams_of_one_device_stay_below_the_streams_of_its_link`, `a_udp_stream_opens_only_its_flows_of_one_source_network`, `a_source_of_udp_is_its_24_of_ipv4_and_its_64_of_ipv6`. A re-read of `d00de9969` on 2026-11-21 found the Low of the bucket only partly closed: false sources in many networks still take the shared tokens of the stream. It does not block the merge; task H41 of the plan holds it. Built on the branch `hosted/udp-buckets` (task H41): a new flow takes the place of the oldest waiting flow, never of a flow whose source sent again after the application answered it, so false sources of many networks replace only each other. Waiting flows hold at most half of the connections of the route, set-up flows fewer than the rest, so one connection stays for a new client; a replaced flow ends at once, and set-up flows leave the waiting places free. Still open (Low): a sender that sends again to each false source can set up flows without seeing an answer; the first datagram of a new real client still competes for the tokens of the bucket. Tests: `false_sources_of_many_networks_replace_only_waiting_flows`, `set_up_flows_leave_the_waiting_places_free`, `waiting_and_set_up_flows_leave_one_connection_of_the_route`, `set_up_flows_stop_at_their_own_cap`. Merged into dev in `bc513403a`. A separate reviewer read `08159dcfe`, `2969f5b69` and `1b41cf1f0`; at `1b41cf1f0` no finding of severity High or Medium is open. These Lows stay open:

- A sender of false sources that sends again to each of them sets up flows without seeing an answer, at most 7 of them by default. While those places are full, a real client stays waiting and a new source can replace it.
- The first datagram of a new real client competes with false sources for the tokens of the bucket (8 each second).
- One connection of the route stays free for one replacement at a time. In a burst, a new flow can race a replaced flow for its connection, so a real client can be refused once and must send again.
- When the listener of a stream starts again, the old flows keep their connections until they are idle (60 seconds). The correction: end the flows of a listener when it is stopped, and check that one name has one listener. Built on the branch `hosted/udp-flow-ends`: when the listener of a UDP stream stops, its table drops each flow, which ends it (test `clearing_the_table_drops_each_handle`). One name has one listener: the name of a route is unique (migration 1060) and a route has one kind.
- When `carry` panics, the connection of the name is not given back (`proxy.release`). The correction: a guard that gives it back on drop. Built on the branch `hosted/udp-flow-ends`.
- Each replaced flow is a new dial through the hub, up to 8 each second for each stream, each with one query of the hub and one UDP socket.
- The hub records an error of the door for a frame that a replaced flow cut off; it is a normal end.
- No test runs a whole flow: the handover of a connection while a flow dials, and the admission of a new client while set-up flows are at their cap.

What stays: a client that takes one segment in each 30 s keeps its connection. Many source networks together can still take the new flows of a stream; the flows answer each source with no more bytes than it sent (SF-248).

State: Open (built in `68c9a7ab5`). A re-read on 2026-11-21 found the first build only partly closed it (an idle time that each byte starts again, a cap of a client equal to the limit of a link, a PROXY header from any peer, a cap for each IPv6 address). Found by a separate reviewer on 2026-11-21.

### SF-329: The socket of the interface of the proxy checked no peer and had no set mode. Medium

Requirements: HOST-046, task H21; SF-231.

What it is: The hub served the interface to each process that could open the socket, and the mode of the socket was what the umask gave. A different local process could read the table, with the private key of each name, and connect to applications.

Where: `crates/hub/src/work/routes/door.rs`, `crates/hub/src/config/routes.rs`.

Effect, and who can cause it: A local user or process of the hub host. Effect: the keys of the certificates and a path to the applications.

Mitigation now: `door::bind` makes the socket with mode `0660`, and `serve` closes each connection whose peer user ID (`SO_PEERCRED` or `getpeereid`) is not `ANIMA_ROUTES_PROXY_UID`. The hub refuses `ANIMA_ROUTES_SOCKET` without that setting. Test: `the_socket_answers_only_the_user_of_the_proxy`.

State: Open (built in `274463241`). Found by a separate reviewer on 2026-11-21.

### SF-326: The head accepted two lengths, a length that is not digits, and `_` in a header name. Low

Requirements: HOST-046, task H21; SF-229.

What it is: A second `Content-Length` replaced the first; a value such as `+5` passed; `Transfer-Encoding` with `Content-Length` was refused only by the order of the lines. A name such as `X_Forwarded_For` passed the removal of the forwarded headers, and some servers read `_` as `-`.

Where: `crates/route-proxy/src/head.rs`.

Effect, and who can cause it: Anyone on the internet. Effect: request smuggling to an application that reads the length in a different way, or a forged forwarded address.

Mitigation now: The head refuses (400) a second `Content-Length`, a value that is not digits only, `Transfer-Encoding` with `Content-Length`, and a header name with `_`. Tests: `a_body_has_one_length_of_digits_and_never_with_a_transfer_encoding`, `a_header_name_with_an_underscore_is_refused`.

State: Open (built in `274463241`). Found by a separate reviewer on 2026-11-21.

### SF-325: The proof of a name is read again only when a person asks. Low

Requirements: HOST-046, task H21; Section 12.4 point 4; SF-234.

What it is: `checkApplicationRoute` reads the TXT record once. Nothing reads it again at intervals, so a name whose owner removed the record, or gave the name to a different hub, stays proven on this hub.

Where: `crates/hub/src/work/routes.rs` (`check`); the upkeep of the hub.

Effect, and who can cause it: The owner of a name who moved it. Effect: the hub keeps a name that it no longer owns, until a person checks it.

Mitigation now: None in the code. No route serves yet (the consent of the machine and the record of the application are not given).

The fix to make: a job of the upkeep of the hub runs `check` for each route at an interval, with the rule of several failed reads in a row, and writes the audit entry of a lost name.

State: Open. Found by a separate reviewer on 2026-11-21.

### SF-330: A change of a route asks for no new second factor. Low

Requirements: HOST-046, task H21; HM-D14; SF-232.

What it is: The mutations of the routes check that the account has a second factor, but not that the person gave it recently. A browser session that a different person took over can make an application public.

Where: `crates/hub/src/work/routes/graphql.rs` (`person_with_second_factor`).

Effect, and who can cause it: A person who took over a browser session of the operator. Effect: an application is made public.

Mitigation now: Only a person with a login or a browser token, on an account with a second factor; no API key and no MCP tool. A re-read of `19e7fd03a` on 2026-11-21 found that a login token, which the `anima` command and an agent hold, could make an application public (Medium). Decided overnight on the recommendation of the orchestrator (R-365), and built in `bb0bce295`: a public route of each kind is added only by a browser token with no agent declared (`Identity::is_person_in_browser`, the rule of the shell gate of the catalogue); a login token, the same token declared as an agent (MCP) and an API key get the refusal `PublicNeedsPerson` (`FORBIDDEN`). A private route keeps the rule above. Tests: `sf_revroutestepup_only_a_person_in_the_browser_adds_a_public_route`, `sf_newhostedroutes_a_builder_token_and_an_api_key_change_no_route`.

The fix to make: `addApplicationRoute` and `removeApplicationRoute` ask for a code of the second factor given in the last minutes (a step-up), and refuse otherwise.

Ruling (2026-11-22, R-384): the operator chose that a Full access agent adds a route with no approval, and one rule for each caller: no step-up and no device approval for adding or removing a route; a thread in a restricted mode asks in the thread (Section 3b of [vault.md](../contracts/extensions/vault.md)). The rule of `bb0bce295` (only a browser token adds a public route, `PublicNeedsPerson`) and the refusal of an agent at a removal go; task H21 removes them. What stays: no API key and no builder token change a route, the second factor of the account (HM-D14) as the Routes session keeps it, and the consent at the machine before a public route serves (OD-HOST-43). The cost, told to him: an agent can make an application public with no question; the consent at the machine is the one guard left.

State: Accepted by the operator (R-384). Found by a separate reviewer on 2026-11-21.

### SF-391: The consent at the machine is the one guard left for a public route, and nothing sets it yet. Low

Requirements: HOST-046, task H21; OD-HOST-43; R-384.

What it is: After R-384 a login token, also one that an agent holds, adds a public route with no approval. The one guard left before the route serves is the consent at the machine (`routes.route.machine_consent`). Each route is stored with it false, and no code outside the tests sets it.

Where: `crates/hub/src/work/routes.rs` (`add`), `crates/hub/src/work/routes/model.rs` (`Route::waits`), and the setter that is not written.

Effect, and who can cause it: Whoever can reach the setter, when it is written. Effect: an application is public on the internet with no question to a person.

Mitigation now: Nothing sets the consent, so no route serves (the three serving reads filter on `waits`).

The fix to make: The setter gets its own security review by a separate reviewer before it is merged. It is not reachable by an API key, a builder token or a tool of `anima mcp`, and the consent is given at the machine, not at the hub.

State: Open. Found by a separate reviewer on 2026-11-22. The setter is built on the branch `hosted/routes-machine-consent` (K10 0.8, R-828): only the administrator sets "Public ports" with the settings writer, and only a claim of the device sets the consent of its own routes. A separate reviewer read it on 2026-12-05 and found no High finding (SF-466 to SF-469). It stays Open until the branch is merged.

### SF-392: On a hosted hub a route is added with no second factor. Medium

Requirements: HM-D14; R-129; task H21.

What it is: A hosted hub has no TOTP of the hub (R-129), so `addApplicationRoute` and `checkApplicationRoute` ask for no second factor there.

Where: `crates/hub/src/work/routes/graphql.rs` (`signed_in_for_routes`).

Effect, and who can cause it: A person or an agent with the login or browser token of a hosted account. Effect: a route is added with the sign-in alone. A public route still waits for the consent at the machine, which nothing sets (SF-391). Since R-390 (branch `hosted/routes-private-consent`) a private route waits for no consent and reaches a port of a machine, also of a database (R-391), for each node of the network of Anima, guarded by the sign-in alone (SF-245).

Severity: raised from Low to Medium by the review of R-390 and R-391 (2026-11-22): with them, the sign-in alone makes a database reachable from each node, containers included. The acceptance of R-430 named a private route guarded by the sign-in alone, not a database, so the operator was asked again.

The ruling of the operator (2026-11-23): option B, accept as is. He did not choose option A (ask at the machine for a database port also on a private route) or option C (a private route answers only the devices of the account). The cost that he accepted: "on a hosted hub, the sign-in alone, including an agent's login token, makes a database reachable from every node of the Anima network, containers included, with no question at the machine". SF-245 stays Open.

Mitigation now: The hub knows that it is hosted only from how it was started (`ANIMA_HOSTED_CLOUD_KEY_FILE`), never from a request. API keys and builder tokens stay refused. A public route still waits for the consent at the machine.

State: Accepted by the operator on 2026-11-23 (R-430, and option B for the database ports of R-390 and R-391). Severity stays Medium.

### SF-328: The protocol of a public stream was only a label that the person picked. Medium

Requirements: HOST-050, task H40; SF-248; OD-HOST-54.

What it is: A public `tcp_stream` or `udp_stream` needed a protocol from the fixed list of the hub, but nothing checked that the application on that port speaks it. A person could open a database or a shell to the internet with the label `imaps`.

Where: `crates/hub/src/work/routes/model.rs` (`Route::waits`), `crates/hub/migrations/1061_routes_kinds.sql`.

Effect, and who can cause it: A person who adds a route, or an agent with a login token. Effect: a service that trusts its network is public.

Mitigation now: Decided overnight on the recommendation of the orchestrator (R-365), and built in `bb0bce295`: a public stream also waits for the mark `stream-public` on the port in the record of the application (`routes.route.stream_public`), as part of the wait `APPLICATION_RECORD`. Nothing sets it before task H6, so no public stream serves; a private stream is as before. Test: `a_public_stream_waits_for_the_mark_stream_public_of_the_record`.

State: Open (built in `bb0bce295`). Found by a separate reviewer on 2026-11-21.

## The code review of the catalogue and the routes (2026-11-21)

A separate reviewer read the code of the recipe format and its static test (`crates/catalogue`, `crates/compose-rules`) and the PostgreSQL functions of the catalogue (`crates/catalogue/src/postgresql*`) on the branch `hosted/apps-h38`. The design is in Sections 13 and 14 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md). The corrections are built in the same branch. No entry of the catalogue was tested on a machine (task H37).

### SF-224: The static test of a recipe let a service run as root with each capability, and change its code at the start. High

Requirements: HOST-047, tasks H36 and H38; R-300.

What it is: The static test let through the variables `DOCKER_MODS`, `INSTALL_PACKAGES` and `INSTALL_PIP_PACKAGES`, a `VERSION` that makes the image get a different version at the start, `PUID` or `PGID` of 0 and `user` of `0` or `root`. `no-new-privileges` and the drop of capabilities were optional. Thus a listed recipe could run code that no digest names, as root with each default capability.

Where: `crates/catalogue/src/file.rs`; `crates/compose-rules/src/declared.rs`.

Effect, and who can cause it: The author of a recipe, or the owner of an image that a recipe names. Effect: code that the static test did not see runs on the machine with the rights of root in the container.

Mitigation now: `crates/catalogue/src/privileges.rs` refuses each of these with `privilege_not_permitted` and one fixed reason (`image_mods`, `install_packages`, `install_pip_packages`, `version_not_fixed`, `root_identity`, `root_user`, `new_privileges`, `capabilities_kept`, `exception_not_needed`). Each service must have `security_opt: [no-new-privileges:true]` and `cap_drop: [ALL]`. The one exception of the fixed list, `init-capabilities` in the entry, keeps exactly `CHOWN`, `DAC_OVERRIDE`, `FOWNER`, `SETGID` and `SETUID` for an init as root (s6 of the LinuxServer images, `gosu`, `su-exec`); contract K10 has no `cap_add`, so the service drops each other default capability by name. The rules read the file before its variables are filled (`compose_rules::Checked::unfilled`). The seven shipped recipes have the new values; five name the exception. Tests: `crates/catalogue/src/tests/privileges.rs`.

State: Open. Built in `a7855335`; no test on a machine has shown that each image starts with these rights (task H37). Found by a separate reviewer on 2026-11-21.

### SF-226: A variable could give the image, a published port or its address after the static test. Medium

Requirements: HOST-047, task H36; R-233.

What it is: The static test checked the image, the published ports and their `host_ip` only after it filled the variables with the values of the example environment file. A value of the install could then give a different image, port or address from the one that the test saw.

Where: `crates/catalogue/src/file.rs`.

Effect, and who can cause it: The person who installs, or a program that writes the environment file. Effect: an image that is not pinned, or a port on the network, in a listed recipe.

Mitigation now: The static test refuses `$` in the text of `image`, of a published port and of `host_ip` as the author wrote it (`variable_not_permitted`). The shipped recipes write each published port; their variables of a port are gone. Tests: `crates/catalogue/src/tests/refused.rs`.

State: Open. Built in `a7855335`. Found by a separate reviewer on 2026-11-21.

### SF-225: The list of secret names was short, and a secret written in the Compose file was not refused. Low

Requirements: HOST-047, task H36.

What it is: The check of the example file did not know `PASSWD`, `APIKEY`, `API_KEY`, `CREDENTIAL` or `PRIVATE_KEY` in all forms, and a literal value in the `environment` of the Compose file was never checked.

Where: `crates/catalogue/src/example.rs`.

Effect, and who can cause it: The author of a recipe. Effect: a fixed secret that each install of the recipe shares.

Mitigation now: The name list is wider and case does not count. In the Compose file a variable whose name marks a secret has exactly `${NAME}` as its value, with no default (`secret_in_file`). Tests: `crates/catalogue/src/tests/refused.rs`.

State: Open. Built in `a7855335`. Found by a separate reviewer on 2026-11-21.

### SF-223: The password of a database user, the names of two applications and the extensions of PostgreSQL were too permissive. Low

Requirements: HOST-048, task H24; R-216.

What it is: The password could hold `$`, a backtick, `#` or `=`, which change it in an environment file that Compose fills, in a shell or in a connection address. The names `my-app` and `my_app` gave the same database and user, and a name such as `notes-back-1` was the name of the way back of `notes`. An extension was any name of a pattern, so also `plpython3u` or `dblink`.

Where: `crates/catalogue/src/postgresql/statements.rs`, `names.rs`, `copies.rs`.

Effect, and who can cause it: The author of a recipe or of an application name. Effect: a broken or changed password, the database of a different application, or an extension that reaches files or programs of the server.

Mitigation now: The password is 22 to 128 letters and digits (at least 128 bits). An application identifier with `_` or `--` is refused, so the names are different for different identifiers; the way back uses `__back_` and `__check`, which no application name has. An extension is one of a fixed list (`vector`, `pg_trgm`, `uuid-ossp`, `citext`, `hstore`, `postgis`, and the contributed extensions that the entry `postgresql` names). Tests: `crates/catalogue/src/postgresql/tests.rs`.

State: Open. Built in `a7855335`. Found by a separate reviewer on 2026-11-21.
## The security review of the daemon on a computer of a person (task HM-T23, 2026-11-20)

Task HM-T23 of [hosted-mode.md](proposals/hosted-mode.md) asks the security questions of its Section 7.1 before the installation with no question (HMD-053) is used on a computer where jobs of other people can run later. The review read the code on `dev` of 2026-11-20: the token store and the key store of `crates/daemon`, the enrolment, the units (`crates/daemon/src/units`, `crates/daemon/units`), the transport to the hub (`crates/daemon/src/hub.rs`, `hub/link_socket.rs`), the install of the desktop shell (`apps/desktop/src-tauri/src/daemon.rs`, `daemon/`), and the socket of the link (`link/cmd/anima-link/device.go`, `link/statedir`). It ran no program, and it did not read a token file or a key file. An agent did it; no second reviewer read it. The entries are about code that exists. "Severity" is the word of the reviewer.

### The model: what a program of the same user can do

The daemon on a computer of a person runs as that person (a `LaunchAgent`, or a systemd unit of the user). The design does not separate the daemon from the other programs of its user, and it cannot: a program of the same user can change the unit file (`~/Library/LaunchAgents`, `~/.config/systemd/user`), the copy in `~/.local/bin`, the folder of the daemon and the socket in it, and it can stop and start the daemon and the link. The entries below do not repeat this. The design accepts it, and it depends on one rule for the future: a job of another person must not run as the user of the daemon (task W2, SF-004). Until W2 is built, a computer with the daemon of its user is not a computer for the jobs of other people.

What a program of the same user can do now, with no entry, because the model accepts it:

- On Linux, read the token (`~/.config/anima-daemon/token`) and the key cache (`keys`) with no question: they are files of mode 0600 of that user (`crates/daemon/src/token_store/file.rs:29-32`, `config/private_file.rs:95-108`).
- On both systems, get each cached operational key with `anima-daemon key read <name>` (`crates/daemon/src/keys.rs:34-55`, `main.rs:52-71`). This is the design of K-E5 Section 2.1 (R-147): the reader is for the programs of the user, and the Keychain trusts the daemon program, not the program that starts it.
- On both systems, enrol the daemon again at a hub of its choice (`anima-daemon enrol`): the enrolment deletes the Keychain item and writes a new one (`token_store/keychain.rs:39-50`), and the running daemon then sends the metrics of the computer to that hub. That program can read the same metrics itself.
- Replace the copy of the daemon or the unit file, so that its own program starts at each login.
- On Linux, read the memory of the daemon with `ptrace` where the system permits it (the user unit does not prevent it: `crates/daemon/units/anima-daemon.user.unit`).

What the token gives to a person who has it, at the hub (`crates/hub/src/fleet/metrics/ingest/routes.rs`): pushes of metrics in the name of the device, the operational keys of the device (`daemon/v1/keys/fetch`), and a renewal. A renewal gives a new token for 365 days, and its first use ends the token of the real daemon (`ingest/credential.rs:31-34`, `ingest/renewal.rs:9-13`). Thus a stolen token can stay usable after the theft is found, and it shuts out the real daemon, until the operator switches the device away from the daemon or deletes it (`ingest/credential.rs:46-57`). When the work route is built, the token also claims jobs and gets project secrets (SF-004, SF-006).

### What is safe

- Another local user cannot read the token. On macOS it is one generic password in the login Keychain of the user (`token_store/keychain.rs:11-12`). On Linux it is the file `token`, mode 0600, in a folder of mode 0700 that the daemon refuses when it is a link, is not owned by its user, gives group or others any access, or is below a folder that others can write with no sticky bit (`config/home.rs:97-121`, `config/private_file.rs:19-64`). The file is written to a new temporary file of mode 0600 and renamed, so the token is never in a file that others can read (`private_file.rs:95-108`). A POSIX access list on Linux shows in the group bits of the mode, so it is refused too.
- Another local user cannot listen at the socket of the link: the daemon refuses a socket whose folder is not private to its user, or a thing at the path that is not a socket of its user (`hub/link_socket.rs:28-50`), and the link makes the socket only in such a folder (`link/statedir/statedir.go:242-266`). Exception: SF-177.
- Another local user cannot replace the copy in `~/.local/bin`: the shell checks each folder from the root to `~/.local/bin` (owner the user or root, no write for others, write for the group only in the private group of the user, no POSIX access list) and copies with `O_CREAT|O_EXCL` and a rename (`apps/desktop/src-tauri/src/daemon/placement.rs:57-116`, `daemon/trust.rs:100-114`). The `install` of the daemon checks the program and its folders again before it writes the unit (`crates/daemon/src/units/install.rs:119-124`, `units/trust.rs:108-130`). Exception: SF-177.
- The token is in no log, no argument and no environment. The daemon prints only fixed text (`crates/daemon/src/report.rs`); `DaemonToken` has no `Debug` (`crates/daemon-core/src/wire/secrets.rs`). The shell starts the daemon with fixed arguments (`enrol --hub <origin> -`, `install`), the enrolment code on standard input only, output thrown away, and an environment of `HOME`, `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` only (`daemon/run.rs:69-95`, `run.rs:140-175`). The origin in the arguments is not a secret.
- The hub of the token cannot be changed in a file on macOS: the origin is kept in the Keychain record with the token, and `run` refuses a configuration whose hub is a different one (`token_store.rs:29-35`, `runtime.rs:98-105`).
- On an `https` origin a changed environment cannot send the token to a different server: the client uses the fixed web PKI roots of `rustls`, no proxy and no redirect (`Cargo.toml` workspace `reqwest` with `rustls-tls`; `hub.rs:71-77`).
- On macOS the carried daemon has a Developer ID signature of the Team ID of the release, the hardened runtime and no entitlement (`apps/desktop/src-tauri/src/builder/carried/mach_o.rs:86-140`). Thus `DYLD_INSERT_LIBRARIES` in the unit does not put code into the daemon, and a program of the same user cannot attach to it as a debugger without the rights of an administrator.
- A backup on macOS: the login Keychain is encrypted with the password of the user, and the keyring crate (feature `apple-native`) writes to the login Keychain, which does not go to iCloud.

### SF-235: After an update of the daemon the old holder of the threads runs on, with its old code, until the computer starts again. Medium

Requirements: THR-113, THR-049; task TH17 of [agent-threads.md](proposals/agent-threads.md).

What it is: the holder (`anima-daemon holder <dir>`) keeps the programs of the threads alive when the daemon stops, also for an update (THR-113). An update replaces `~/.local/bin/anima-daemon` and starts the daemon again; the new daemon finds the old holder at `holder.sock` and keeps it (`crates/daemon/src/threads/link.rs`, `reach_patiently`). The holder is started again only when it ends: at the end of the session or a start of the computer. When the protocol version of the two differs (`wire::VERSION`), the holder only refuses new starts (`state.draining`, `commands.rs`), and it does not end when its last thread ends: no thread can start until the person ends it by hand. When the version is the same, the old holder runs its old code with no sign. Measured on this Mac on 2026-11-21: an install at 01:32:03 left the old holder, and the old daemon even started a fresh old holder in the second before its own replacement. No part of the application shows that the holder is older than the daemon.

Where: `crates/daemon/src/threads/link.rs`, `crates/daemon/src/threads/commands.rs` (`hello`), `crates/daemon/src/threads/holder.rs`.

Effect, and who can cause it: no attacker; each update. A correction in the holder does not reach the computer: for example the stop that ends processes by the mark of their thread (THR-049) and the safe reading of the input of a program. With a new protocol version, Threads stops working after an update until the person finds and ends the holder.

Mitigation now: none in the application. By hand: when no thread runs, `kill <pid of the holder>`, then `launchctl kickstart -k gui/$(id -u)/ing.anima.daemon`.

The fix (not built): the holder says its build in `Hello` (the version of the package and the identity of its program file); the runner compares it with its own. When they differ, the runner tells the client ("the holder is older than the daemon; it is replaced when no thread runs"), the holder starts nothing new, and it ends by itself when its last thread ends, so that the daemon starts the holder of the new build. The page and `anima agents running` show the line while the old holder runs.

State: Open. Found in the trial on the installed pair, 2026-11-21. The fix is built on the branch `threads/start-health` (task TH98; HT-108), not yet in `dev`.

### SF-179: A program of the same user can listen at the socket of the link and get the daemon token and an enrolment code; on macOS this goes around the Keychain. Medium

Requirements: SF-004, R-172 (task W0), HMD-054, MET-013; task HM-T23.

What it is: on a hosted hub the daemon reaches the hub through the socket of the link, `link.sock` in the folder of the daemon (`apps/desktop/src-tauri/src/link/kept.rs:233-256`, `crates/daemon/src/config/home.rs:84-89`). It sends plain HTTP to that socket, with the token as a bearer (`crates/daemon/src/hub.rs:38`, `hub.rs:88-113`, `hub.rs:202-203`), and the enrolment code in the body of `daemon/v1/enrol`. The daemon checks the folder and the owner of the socket when it makes its client (`hub/link_socket.rs:28-50`), and then connects again for each request. It does not check what program listens. A program of the same user can remove `link.sock` and listen at the same path at each time; the link keeps its old socket open but gets no new connection. It can also stop the unit of the link, or wait for it to stop. The link removes a socket of the same user at its start (`link/statedir/statedir.go:253-265`), but the program can do the same again.

Where: `crates/daemon/src/hub.rs`, `crates/daemon/src/hub/link_socket.rs`, `link/cmd/anima-link/device.go:70-79`.

Effect, and who can cause it: a program of the user of the daemon, for example a job, a build script or a package that runs as that user. Effect: the token, within the next push of 10 seconds, with no question to the person; with it the operational keys of the device and a renewal that shuts out the real daemon (see "The model"). At an enrolment, the code, which the program can spend first, so that its own token is the token of the device. On Linux the program can read the token file in any case, so this adds little there. On macOS it is the difference: the Keychain item gives the token only to the daemon program, and `security find-generic-password` from a different program shows a question to the person; the socket gives the token with no question. SF-004 says that a program of the same user "can open the socket"; this entry is the other direction, a program that listens there.

Mitigation now: none in the code. The model of this section: a job of another person must not run as the user of the daemon (W2).

The fix (not built): the daemon must not send a reusable secret to a socket that a program of its user can take. Possible forms: TLS from the daemon to the hub through the socket, with the name or the key of the hub checked, so that the link carries bytes that it cannot read; or a token bound to a key that the daemon keeps in the Keychain (on Linux in the file store), with a signature on each request, so that a listener gets nothing that it can use again. A short-term limit on macOS: the daemon reads the audit token of the peer of the socket (`LOCAL_PEERTOKEN`) and accepts only a peer program with the Developer ID signature of the release. The requirement goes in K8 Section 1 and in HMD-054.

State: Open. Found in the review HM-T23 on 2026-11-20.

### SF-178: On macOS, a daemon enrolled with an old link origin sends its token to a socket in the folder that the environment names. Low

Requirements: R-172 (task W0), MET-013; task HM-T23.

What it is: a record with an old link origin (`http://127.0.0.1:<port>`, made before task W0) reaches the hub through the socket in the folder of the daemon (`crates/daemon/src/config/origin.rs:121-128`, `runtime.rs:105`). That folder comes from `ANIMA_DAEMON_HOME` when it is set (`config/home.rs:51-53`). On macOS the token does not come from that folder: it comes from the Keychain, whose item trusts the daemon program (`token_store/keychain.rs:11-12`). `run` compares the hub of the token with the hub of the configuration in the named folder (`runtime.rs:98-104`); a program can write that configuration with the same old origin. Thus a program of the same user can start `~/.local/bin/anima-daemon run` with `ANIMA_DAEMON_HOME` set to a private folder of its own, with a `daemon.json` that names the old origin and a socket `link.sock` at which it listens, and the daemon reads the token from the Keychain with no question and sends it there.

Where: `crates/daemon/src/config/home.rs`, `crates/daemon/src/runtime.rs`, `crates/daemon/src/config/origin.rs`.

Effect, and who can cause it: a program of the user, on a Mac whose daemon was enrolled with an old link origin and not enrolled again. Effect: the token with no question to the person, as in SF-179. A record with an `https` origin or a `unix:` path is not affected: the path is in the Keychain record.

Mitigation now: a new enrolment cannot use an old link origin (`config/origin.rs:54-57`, `LinkPort`); only old records are affected.

The fix (not built): on macOS, take the socket of an old link origin from a fixed place that does not depend on the environment, or write the record again with its `unix:` path at the first run, or refuse an old link origin with an error that asks for a new enrolment. In general: when the token is in the Keychain, no value of the environment decides where it goes.

State: Open. Found in the review HM-T23 on 2026-11-20.

### SF-175: The copy of the daemon in `~/.local/bin` is not checked after the installation. Low

Requirements: MET-019, HMD-053, HMD-055; task HM-T23; Section 7.1 of [hosted-mode.md](proposals/hosted-mode.md).

What it is: the shell copies the daemon to `~/.local/bin/anima-daemon` and runs that path only during `daemon_install` (`apps/desktop/src-tauri/src/daemon.rs:77-109`; `placement::place` has no other caller for the daemon). The unit starts that path at each login (`crates/daemon/units/ing.anima.daemon.plist`, `anima-daemon.user.unit`). After the installation no part of the application compares the file with the program that the application carries, or checks its signature. A program of the same user can put a different file there, or an older signed version of the daemon. Between the rename and the start of `enrol` (`daemon.rs:85-98`), the same program can replace the file, and the enrolment code then goes to its file.

Where: `apps/desktop/src-tauri/src/daemon.rs`, `apps/desktop/src-tauri/src/daemon/placement.rs`.

Effect, and who can cause it: a program of the user. The model accepts that such a program can start its own program at each login. What this adds: its program runs with the name, the label and the place that the person and the application trust, and the application shows the device as one that the daemon serves. On macOS a file with a different signature does not get the Keychain item with no question; macOS asks the person, with the name `anima-daemon`, and a person who knows the daemon can say yes. An older signed version gets the item with no question if the Keychain trusts the signature, not the exact file (the code sets no access list, so macOS uses its default for the item: `token_store/keychain.rs:39-55`).

Mitigation now: none after the installation. The checks of the folders keep other users out (see "What is safe").

The fix (not built): at each start, the application compares the copy with the program that it carries (bytes or hash; on macOS also `codesign --verify` against the Developer ID requirement of the release), puts the carried program back when they differ, and writes a line to its log. On macOS, a different place: a `LaunchAgent` registered with `SMAppService` that starts the program inside the signed application, which macOS protects from changes by other programs (App Management) and shows in Login Items. The update and the removal of HMD-055 and HMD-056 need the same comparison.

State: Open. Found in the review HM-T23 on 2026-11-20.

### SF-177: On macOS the access lists of the folders of the copy and of the socket are not read. Low

Requirements: MET-019, R-172 (task W0); task HM-T23.

What it is: the checks of the folders read the mode bits, the owner and, on Linux, the POSIX access list. On macOS an access list (`chmod +a`) does not show in the mode, and the code does not read it: `has_acl` returns false on macOS (`apps/desktop/src-tauri/src/daemon/placement.rs:132-140`); the rule of the daemon says the same (`crates/daemon/src/units/trust.rs:6-8`); and `folder_private`, which guards the folder of the daemon and of `link.sock`, reads the mode only (`crates/daemon/src/config/private_file.rs:49-64`).

Where: the three files above.

Effect, and who can cause it: a different local user, when an entry of an access list gives that user the right to add or delete files in `~/.local`, `~/.local/bin`, or `~/Library/Application Support/anima-daemon`. The person or an administrator must make such an entry; macOS does not make one by default. Effect: that user can replace the copy of the daemon, or listen at `link.sock` and get the token (SF-179, by a different user).

Mitigation now: none in the code. The comments of the code say it.

The fix (not built): on macOS, read the access list of each folder (`acl_get_link_np`) and refuse each folder with an entry that allows `add_file`, `add_subdirectory`, `delete_child` or `write` to anyone but the user, in the three checks.

State: Open. Found in the review HM-T23 on 2026-11-20.

### SF-176: On Linux the token and the key cache are plain files that each program of the user and each backup of the home folder can read. Low

Requirements: MET-013, K8 Section 2, K-E5 Section 2.1; task HM-T23.

What it is: on Linux the token is the file `~/.config/anima-daemon/token` and the operational keys are the file `keys` beside it, as plain JSON (`crates/daemon/src/token_store/file.rs`, `crates/daemon/src/keys/store.rs:1-3`). This is what K8 Section 2 says. The model accepts that a program of the user can read them. A backup tool of the home folder (for example Déjà Dup, which backs up the home folder by default) copies them as plain text to its target. The backup keeps the token for up to 365 days and the values of the keys with no limit; the deletion of the cache after 7 days (`keys.rs:1-9`) does not reach a backup. The workspace already builds the keyring crate with `sync-secret-service` for the desktop shell (`Cargo.toml:74`).

Where: `crates/daemon/src/token_store/file.rs`, `crates/daemon/src/keys/store/file.rs`.

Effect, and who can cause it: a person who can read a backup of the home folder, also on a different computer or a disk. Effect: the token (with the renewal of "The model") and the operational keys of the device.

Mitigation now: the operator can end the token at the hub (switch the device away from the daemon, or delete it). The macOS store has no such copy: the Keychain is encrypted with the password of the user.

The fix (not built): on a Linux computer with a session of a person, keep the token and the key cache in the Secret Service (encrypted with the login password), as the shell keeps its keys, and keep the file store for a server with no session and for the system unit. Where the file store stays, write the token and the cache in a folder that backup tools leave out (for example below `$XDG_STATE_HOME` with a `CACHEDIR.TAG`, or a documented exclusion), and say in K8 Section 2 that a backup of the folder holds the token.

State: Open. Found in the review HM-T23 on 2026-11-20.
## The security read of the model work (task L1-3, 2026-11-20)

A separate reviewer read the draft contract [model-work.md](../contracts/compute/model-work.md), version 0.1, on 2026-11-20. No code exists for it, so each entry is about the text. Version 0.2 of the contract has the corrections of the 14 plain findings and, for the 4 findings that wait for the operator, the safer default. Each entry stays Open until code exists and the operator closes it. "Severity" is the word of the reviewer.

### SF-298: A model file can hold code: a pickle file, a `.py` file through `auto_map`, a chat template. High

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 2.2: a fixed list of files for each format (`file_type`); `auto_map` and `custom_pipelines` refused (`remote_code`); vLLM `--load-format safetensors`; the chat template only from the copy, at most 64 KiB, in the sandboxed renderer of the runtime.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-370: The check of a copy does not refuse a class that is not in the list of the runtime. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 30d09f830 (branch `compute/sf-298-model-files`).

The correction: a fixed list of classes for each runtime (`files/classes.rs`): for vLLM the 131 text-generation architectures of vLLM v0.34.0, and a list of tokenizer classes; each entry of `architectures` and `tokenizer_class` must be on it and has no `.`, `/`, `--` or `:`, else `remote_code`. `llama_server` loads only GGUF and reads no `config.json`; `mlx_lm` has no list yet.

State: Closed in 04f5684d8, read again by the separate reviewer on 2026-11-22. Found by a separate reviewer on 2026-11-22 in 30d09f830.

### SF-371: Only `config.json` and `tokenizer_config.json` are checked for remote-code members. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 30d09f830 (branch `compute/sf-298-model-files`).

The correction: `check_copy` walks each JSON file of the Section 2.2 list but `tokenizer.json`: also `generation_config.json`, `special_tokens_map.json`, `preprocessor_config.json` and each `*.safetensors.index.json`.

State: Closed in 04f5684d8, read again by the separate reviewer on 2026-11-22. Found by a separate reviewer on 2026-11-22 in 30d09f830.

### SF-372: An over-long chat template, an unparsable file and an oversized file are all reported as `remote_code`. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 30d09f830 (branch `compute/sf-298-model-files`).

The correction: Waits for the operator: a separate cause word, or the text of `remote_code` in Section 5 made wider. The cause words do not change in this branch.

State: Open; the decision goes to the operator. Found by a separate reviewer on 2026-11-22 in 30d09f830.

### SF-373: The read of the files of a copy is not bounded in the code that reads them. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 30d09f830 (branch `compute/sf-298-model-files`).

The correction: The caller of the checks (`model_load`, task L1-8) must read at most 2 MiB of each file (`MAX_CONFIG_BYTES`) and take the length of `chat_template.jinja` from its metadata before it reads it.

State: Open. The bounded read correction is built in `220bf2fd0100e0c7d5034d3b02e5aa0b9daddd86` (`crates/daemon/src/model/load/files.rs`, called before each `model_load`). The human check [HT-222](need-human-testing.md) is Open. Found by a separate reviewer on 2026-11-22 in 30d09f830.

### SF-374: Tests are missing for a duplicate key, a long `chat_template.jinja` through `check_copy` and a large real tokenizer configuration. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 30d09f830 (branch `compute/sf-298-model-files`).

The correction: Tests for each, with a fixture of about 1.2 MB of `added_tokens_decoder` (the size of Gemma 3).

State: Built on branch `compute/sf-298-model-files`. Found by a separate reviewer on 2026-11-22 in 30d09f830.

### SF-375: A vLLM copy without `config.json` is not refused. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 04f5684d8 (branch `compute/sf-298-model-files`).

The correction: `check_copy` refuses (`remote_code`) a copy for a runtime with a class list when it has no `config.json`.

State: Built on branch `compute/sf-298-model-files`. Found by a separate reviewer on 2026-11-22 in 04f5684d8.

### SF-376: The tokenizer list is a choice of the builder, and the list of architectures cites a vLLM version (v0.34.0) that was inferred. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 04f5684d8 (branch `compute/sf-298-model-files`).

The correction: When a vLLM release source pins a version, check both lists again against that version, for each vLLM release source (step in the L1-7 row).

State: Open. Found by a separate reviewer on 2026-11-22 in 04f5684d8.

### SF-377: Classes `*ForConditionalGeneration` (for example Gemma 3 4B and larger, Mistral-Small-3.1) are refused by the text-only list. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 04f5684d8 (branch `compute/sf-298-model-files`).

The correction: None for Level 1, whose scope is text. Image input (L1-14) must make the list wider.

State: Open; noted in the L1-14 row. Found by a separate reviewer on 2026-11-22 in 04f5684d8.

### SF-378: `mlx_lm` has no class list. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-008.

Where: `crates/daemon-core/src/model_work/files/`, commit 04f5684d8 (branch `compute/sf-298-model-files`).

The correction: None now: `mlx_lm` maps `model_type` to its own modules and does not use `auto_map`, and the walk for `auto_map` and `custom_pipelines` still covers its copies.

State: Open as a note. Found by a separate reviewer on 2026-11-22 in 04f5684d8.
State: Open. Fixed in the text of version 0.2 (branch `compute/l1-3`). Correction of 2026-11-22 (SEC-C-012): a fixed file list exists in code (`daemon-core`, `model_work/files.rs`), so "no code exists" is no longer true; a branch that builds the remaining parts is in progress, and the entry stays Open. The memory safety of the GGUF and safetensors parsers is outside the file list: that risk rests on SF-299 (accepted, R-346). R-342 point (3) records that the protections named on its card (the sandbox and the file checks) do not exist by default. Found by a separate reviewer on 2026-11-20.

### SF-299: A runtime runs with each right of the user of the daemon, so a fault of a parser reads the token and the configuration. High

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Waits for the operator (OD-C22, MW-P9). Until he decides, Section 9 requires an isolation that denies each thing by default, and a start with no isolation fails (`isolation_failed`).

State: Accepted by the operator (R-346). The stricter form stays a setting at the machine, off by default. Found by a separate reviewer on 2026-11-20.

### SF-300: A runtime can make outgoing connections and gets the environment of the daemon. High

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Sections 2.1 and 4: an empty environment with a fixed list of variables (offline, no usage report, no proxy, no `HF_TOKEN`, no `DYLD_*`, no `LD_PRELOAD`, no `PYTHONPATH`); media only as a `data:` URL; no download folder; a row "runtime: no outgoing connection". The isolation of finding b enforces it.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.
State: Accepted by the operator (R-379, 2026-11-22, relayed): no network block on a model server by default, as SF-299 under R-346. K11 Sections 4 and 9 no longer say "no outgoing connection". What stays required: loopback only, the offline and no-telemetry variables, the cleaned environment with no token, only GGUF and safetensors with the `remote_code` refusal; the isolation stays a setting at the machine, off by default. Code exists: the environment is cleared (`env_clear`, `crates/daemon/src/model/server.rs:263`) and the variables are a fixed list (`daemon-core`, `command.rs`). Found by a separate reviewer on 2026-11-20.

### SF-301: The hub gives the SHA-256, so the check proves nothing against a hub that is taken over. High

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Waits for the operator (OD-C23, MW-P7). Until he decides, Section 7 checks the hash that Hugging Face publishes at that commit (`hash_mismatch`) and a lowest age of a commit of 7 days (`revision_too_new`).

State: Accepted by the operator (R-339). The stricter form stays a setting at the machine, off by default. Found by a separate reviewer on 2026-11-20.

### SF-302: The default list of the machine has `mlx-community`, an open organisation. Medium

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Waits for the operator (OD-C24, MW-P8). Until he decides, the default list is `unsloth` only.

State: Accepted by the operator (R-342). The stricter form stays a setting at the machine, off by default. Found by a separate reviewer on 2026-11-20. Changed by R-751 (2026-12-05): the machine has no default list now and takes a pull from each organisation; a list that its owner writes is the stricter form. The hub adds a repository of an organisation off its trusted list only when a person confirms it (compute plan Section 4.1.2). The risk of SEC-C-009 (a model file from an owner that no one checked, loaded by a parser with faults, with no isolation by default, SF-299) is accepted by the operator with that ruling.

### SF-303: The loopback check ran only at the start, and missed children, later listeners, UDP and mapped IPv4. Medium

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 9: the check after each start, restart and `model_load` and each 15 seconds, over the process tree, TCP and UDP, IPv4 and IPv6; only `::ffff:127.0.0.1` counts as mapped loopback; the time of 15 seconds is stated.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-304: Prompts can reach a log through the output of a runtime and its slots. Medium

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 2.1: the output goes to a ring file of 1 MiB with mode 0600 that is never sent; owned flags `--log-disable`, `--no-slots`, no slot save path, `--disable-log-requests`.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-305: The memory and the disk of a runtime were not limited. Medium

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 9: a server above its share and 10 % is ended (`limit_memory`); `memory.max` or `RLIMIT_AS` on Linux; a temporary folder of 2 GiB, counted as `tempBytes`; the disk reserve checked for each write.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-306: A partial download that nobody continues stays on the disk. Low

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 7: `partial/` counts in the share and in `cacheBytes`; deleted after 7 days or at `copy_delete`; at most 4 partial copies.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-307: The unpack of a runtime archive accepted hard links, devices, setuid bits and very large archives. Medium

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 6: regular files and folders only; modes 0755 and 0644, no setuid, setgid or sticky bit; 8 GiB and 50,000 entries at most; no two names equal in lower case; unpack to a temporary folder, then rename; `sizeBytes` for each release source.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-308: A server that fails late is started again with no end. Medium

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 9: each end that no item asked for counts; 5 in one hour or 20 in 24 hours make it `failed`; an end in a load makes the copy `failed` (`load_crash`).

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-309: A different process can take the port and receive the API key of a probe. Low

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 9: port 0 where the runtime permits it; before each probe the listener must belong to the process tree of the server (`listener`).

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-310: The index of a GPU and the value of `gpuLayers` were not checked against the machine. Low

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 2.1: a GPU that is not in the inventory is refused (`gpu_unknown`); the only string of `gpuLayers` is `all`.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-311: The list of advisories gave no lowest version of a runtime. Low

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 6: a lowest version of each runtime in the daemon program (`runtime_too_old`), changed only by a signed release.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-312: An API key of an AI agent can start each model work. Medium

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Waits for the operator (OD-C25, MW-P6). Until he decides, an API key can ask only for `model_report`, `server_stop`, `model_unload` and `model_drain`.

State: Accepted by the operator (R-326). The stricter form stays a setting at the machine, off by default. Found by a separate reviewer on 2026-11-20.

### SF-313: The rules of TLS, of redirects and of the hosts of the fetch process were not given. Low

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 4: the roots of the system or of the program only; no proxy; no downgrade; no redirect to an IP address or a host outside the list; at most 5 redirects; at most `sizeBytes`; the fixed list of hosts of Hugging Face.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-314: The Hugging Face token can have more rights than a read of gated repositories. Note

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 7: the hub asks for a fine-grained token with read access to gated repositories only.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

### SF-315: The daemon can follow a link when it makes or deletes a file of model work. Note

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md), version 0.1.

The correction: Section 10: each change relative to an open folder handle with `O_NOFOLLOW`; `copy_delete` follows no link.

State: Open, pending the separate review. Fixed in the text of version 0.2 (branch `compute/l1-3`). Built on branch `compute/sf-298-model-files`, pending the separate review: the pure checks in `crates/daemon-core/src/model_work/files/code.rs` (`remote_code` for the member `auto_map` or `custom_pipelines` at each depth of `config.json` and `tokenizer_config.json`, for a file larger than 2 MiB and for a file that is not a JSON object; a chat template of more than 64 KiB, also refused with `remote_code`, because Section 5 has no other cause for it), and `vllm_arguments` in `command.rs` with `--load-format safetensors` and no `--trust-remote-code`. Not built: the call of the checks before a load (`model_load`, L1-8) and after a pull (L1-7), the read of GGUF metadata, the list of permitted classes of each runtime, and a start of vLLM. Found by a separate reviewer on 2026-11-20.

## The security review of the model work at the machine (task L1-6, 2026-11-20)

A separate reviewer read the first commit of task L1-6 (`95c1a1e8f`, branch `compute/l1-6`) against the contract [model-work.md](../contracts/compute/model-work.md), version 0.3, on 2026-11-20, by a static reading. "Severity" is the word of the reviewer. Entries q to t are the four departures of the build from the contract.

### SF-257: When the main process of a server ends, its children stay alive and are not checked. High

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/supervise.rs`.

What it is: The daemon dropped the record of a server whose main process ended and signalled no other process. A child could keep a listener on 0.0.0.0 with no check, and a restart made a second tree.

The correction: When the main process ends, the daemon ends the whole tree (the cgroup, or each process of the walk whose identity holds) before it starts the server again. Test: `the_children_of_a_server_end_when_its_main_process_ends`.

State: Open. Fixed on the branch `compute/l1-6` (not pushed), with a test. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-258: The tree of a server was its process group, which a child leaves with one call. High

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/sockets.rs`, `server.rs`.

What it is: A child that called `setsid` or `setpgid` was not in the loopback check and outlived `server_stop` and the stop of the daemon.

The correction: The operator ruled (R-331; his first answer "I like strong containment but check how unsloth handle it", his final words "Strong + Unsloth's four (Recommended)"). On Linux one cgroup v2 for each server, joined before the program runs through the launcher `__model-launch`, with the parent-death signal as a backstop; `containment_failed` when the cgroup cannot be made, with no fallback. On macOS the walk of the parent processes, with the descendants recorded at each poll (best effort without the sandbox). The identity (process id and start time) is checked before each signal, and the records and cgroups are swept at the start of the daemon. The contract says that without the sandbox the loopback check constrains an honest runtime only. Tests: `a_child_that_leaves_the_session_is_still_seen_and_ended`, `a_reused_process_id_is_never_signalled`, `the_sweep_ends_the_processes_of_each_record_whose_identity_holds`, `the_walk_keeps_a_child_that_was_seen_after_its_parent_left`, `the_walk_finds_a_live_child_on_this_mac`. The Linux tests skip, with a message, where no delegated cgroup v2 exists; HT-119 covers `pop-os`.

State: Open. Ruled by the operator (R-331); the correction is built on the branch `compute/l1-6` (not pushed). The Linux code was not compiled or run on this Mac (no Linux target is installed, and nothing may be installed): HT-119. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`.

### SF-259: No supervision loop runs, no server stops with the daemon, and nothing calls the model cycle. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/cycle.rs`, `supervise.rs`.

What it is: The 15-second loopback check, the restarts, the limit of the temporary folder and the stop of the servers at the stop of the daemon do not run, because the running daemon does not start the model loop. `kill_on_drop` ended the main process only.

The correction: A drop of a running server, and so a drop of the node or of the daemon, ends the whole tree. The loop is still not wired: the switch at the machine (USE-004) does not exist in the daemon, so no claim is made and no server can start in the running daemon. The second read (2026-11-20, commit `df8aca4fc`) confirmed that nothing outside `src/model/` builds a `Node`. The wiring task must: call `Node::sweep` when the daemon starts, before any claim; call `Servers::cycle` every 15 seconds; call `stop_all` when the daemon stops; refresh the unit: when the unit file on disk differs from the unit that this version renders, write it again and run `install` again (the decision of the orchestrating session, not a ruling of the operator; the wiring may take this code from task U6 of the update plan if U6 has it by then, or build the small check itself, and it does not ship without it; until then, HT-119 step 9 is the manual step); and start servers from a worker of the async runtime, never from `spawn_blocking` (SF-294). No server can start before that wiring: the branch is not runnable as a server host until then. The plan row of L1-6 records this. Test: `the_whole_group_ends_when_the_node_drops`.

State: Open. The drop is fixed on the branch `compute/l1-6`. The wiring with the switch of USE-004 is built on the branch `compute/l1-6d` (task L1-6d, 2026-11-23): the sweep, the check each 15 seconds, `stop_all` at the stop and the refresh of the unit; a separate read decides the state. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`.

### SF-260: The install blocks the async runtime and has no total time limit. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/install.rs`, `fetch.rs`.

What it is: The unpack of up to 8 GiB ran on a thread of the async runtime, and a release host could send one byte each 59 seconds with no end.

The correction: The unpack runs on a blocking thread (`spawn_blocking`). The download has a total time of 5 minutes and one second for each MiB of `sizeBytes`, at most 1 hour (`source_failed`). Test: the unit of `fetch_deadline` through the install tests.

State: Open. Fixed on the branch `compute/l1-6` (not pushed), with a test. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-261: The download and the unpack were not checked against the free disk and the reserve. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/install.rs`, `unpack.rs`.

What it is: An archive and its unpack could use 16 GiB with no check of the free disk.

The correction: Before the download the daemon checks that the state and runtime folders have `sizeBytes` free above the reserve (default 10 GiB); the unpack checks the reserve before each entry (`limit_disk`). Tests: `the_disk_reserve_stops_the_unpack`, `an_install_with_no_room_for_the_archive_downloads_nothing`.

State: Open. Fixed on the branch `compute/l1-6` (not pushed), with a test. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-262: The API key was not wiped and the daemon kept no copy of it. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/cycle.rs`, `server.rs`.

What it is: The key was in a plain string of the environment list.

The correction: The key is a `Zeroizing<String>`, held by the record of the running server; the values of the environment of a launch are wiped when the launch drops. A process of the same user can still read the environment of the runtime; the contract accepts that channel.

State: Open. Fixed on the branch `compute/l1-6` (not pushed), with a test. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-263: A local process can take the port first. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/server.rs`.

What it is: The free port is found by a bind and a drop, so another process can take it. The readiness needs a listener of the tree, so a squatter is not taken for the server; the effect is a restart loop.

The correction: None in this build: the HTTP probe, which would send the key, does not exist yet (R-329).

State: Open (a note). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-264: Details of the unpack: folder modes, case collisions of a part. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/unpack.rs`.

What it is: The mode of a new folder passed through the umask, and two names that differ only in case in a parent folder were not refused.

The correction: Each new folder gets `fchmod` 0755. Each part of each path is compared in lower case. Unicode forms (NFC and NFD) are not compared; `O_EXCL` still stops an overwrite. Tests: `a_whole_archive_is_installed_with_plain_modes`, `an_archive_that_breaks_a_rule_is_refused_and_leaves_nothing`, `a_hostile_zip_is_refused_and_leaves_nothing`.

State: Open. Fixed on the branch `compute/l1-6` (not pushed), with a test. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-265: The folders of model work followed a link in a parent. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/folders.rs`.

What it is: `DirBuilder::recursive` followed a link at a parent below the three folders.

The correction: Below each of the three folders, each part is made and opened relative to an open handle with `O_NOFOLLOW`, with mode 0700, and owned by this user (`private_below`). Test: `a_link_in_a_parent_folder_is_not_followed`.

State: Open. Fixed on the branch `compute/l1-6` (not pushed), with a test. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-266: The reading of `lsof` on macOS. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon-core/src/model_work/loopback.rs`, `crates/daemon/src/model/sockets.rs`.

What it is: `lsof` had no time limit; an exit status 1 with output killed the server; a UDP socket with no port counted as exposed.

The correction: A limit of 5 seconds that fails closed; status 1 reads its output; an unbound UDP socket (`*:*`) is not counted; a name that does not read (a zone) counts as exposed. Test: `the_edges_of_the_lsof_output_read`.

State: Open. Fixed on the branch `compute/l1-6` (not pushed), with a test. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-267: Linux reads the tables of the network of the first process only. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/sockets.rs`.

What it is: A socket of a child in another network namespace is not matched; it is not reachable from the network of the host.

The correction: None.

State: Open (a note). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-268: TLS, redirects and proxies of the download. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/fetch.rs`.

What it is: HTTPS only, no proxy, the roots of the program, at most 5 redirects to listed names only, the hash checked before the archive is opened. The first address is the operator's.

The correction: None.

State: Open (a note). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-269: The hub side and the wire. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/hub/src/work/jobs.rs`, `crates/daemon-core/src/model_work/order.rs`.

What it is: The hub makes no model item; the daemon checks the exact members of each item. `actor` binds an honest hub only.

The correction: None.

State: Open (a note). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-270: A runtime can rewrite `model-work.json` and `model-sources.json` when the sandbox is off. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/machine_files.rs`.

What it is: The files are in the daemon folder, which a runtime with the rights of the user can write. Within the risk that the operator accepted (R-346).

The correction: None.

State: Open (a note). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-271: The restart limits. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon-core/src/model_work/supervision.rs`.

What it is: The waits and counts follow the contract. An end during the start wait is not counted (minor).

The correction: None.

State: Open (a note). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-272: Parts of the contract that matter for security are not built. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon-core/src/model_work/command.rs`.

What it is: No `--no-webui` and no `--slot-save-path`; no check that the version has the flags of the logs; no memory limit; the limit of the temporary folder runs only in the cycle, which is not wired.

The correction: None in this build; HT-120 asks which flags the release takes.

State: Open (a note). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`. The entry stays Open until the operator closes it.

### SF-273: The download runs in the daemon, not in a child fetch process. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/fetch.rs`, `install.rs`.

What it is: The parsers of TLS, HTTP, gzip, tar and zip run in the process that holds the daemon token.

The correction: The operator ruled (R-336: "Separate process before L1-7 (Recommended)"). The download in the daemon is permitted for task L1-6 only (contract Section 4); task L1-6b builds the child fetch process, and task L1-7 does not start without it.

State: Open. Waits for task L1-6b. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`.

### SF-316: The first request of the fetch process could go to any HTTPS host. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon-core/src/model_work/releases/fetch.rs` (`FetchOrder::checked`).

What it is: The check of the order asked only for `https://`. The host list was applied to redirects only, so an order with an address of a different host was fetched.

The correction: `first_host_permitted`: the host of the address must be a name of the fixed list of the runtime, with no user, no port and no IP address. A runtime with an empty list refuses each address. Tests: `an_order_that_breaks_a_rule_is_refused_before_a_connection`, `the_child_refuses_a_first_host_off_the_list_before_a_connection`.

State: Closed in `04679df6a`; the same separate reviewer read it again and closed it on 2026-11-21 (the second read). Found by a separate reviewer on 2026-11-21 in commit `7a339859a`.

### SF-317: The child did not end with the daemon, and the unpack had no deadline. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon/src/model/fetch/child.rs`, `fetch/spawn.rs`.

What it is: When the daemon ended, the child went on until its own download deadline, and the unpack had no time limit inside the child.

The correction: The order carries the process id of the daemon. On Linux the child sets the parent-death signal to SIGKILL and then checks that its parent is that process; if not, it exits. On each system the daemon keeps the standard input of the child open while it runs, and a thread of the child exits when that input closes. The unpack runs on a thread with the deadline `UNPACK_DEADLINE` (25 minutes); past it the child gives back `archive_rejected`. The daemon waits the download, the unpack and 5 minutes. A child that is killed can leave a folder `.unpack-*` below `runtimes/<runtime>/`: the wiring task must remove such stale folders when the daemon starts (not wired in this task). Tests: `the_child_ends_when_its_parent_is_not_the_daemon_of_the_order` (Linux), `the_child_ends_when_its_input_closes_before_the_whole_order`, `the_deadlines_grow_with_the_size_and_stop_at_a_limit`. The thread that watches the input is not tested apart, because a test cannot hold the child after its order without a connection; HT-124 step 3 covers it.

State: Closed in `04679df6a`; the same separate reviewer read it again and closed it on 2026-11-21 (the second read). The sweep of `.unpack-*` is built on the branch `compute/l1-6d` (task L1-6d, `install::clear_unpacks`). Found by a separate reviewer on 2026-11-21 in commit `7a339859a`.

### SF-318: The unpack folder was opened by path only. Note

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon/src/model/unpack.rs` (`Writer::new`).

What it is: The child opened the folder that the daemon named with `O_NOFOLLOW` and `O_DIRECTORY`, but did not check that it was empty and belonged to this user.

The correction: After the open, the unpack checks with `fstat` that the folder belongs to the effective user and that it holds no entry, and refuses with `limit_disk` otherwise. Each entry is then made relative to that handle (`openat`), as before. Test: `the_unpack_folder_must_be_an_empty_folder_and_not_a_link`.

State: Closed in `04679df6a`; the same separate reviewer read it again and closed it on 2026-11-21 (the second read). Found by a separate reviewer on 2026-11-21 in commit `7a339859a`.

### SF-319: The daemon cannot check what a child that was taken over wrote. Note

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon/src/model/install.rs` (`settle`).

What it is: The child runs as the same user. If a parser fault gives code execution in the child, it can write any file in the unpack folder, and the daemon checks only that the program exists before the rename.

The correction: None in this task. Open options for a later task: (a) the child hands the verified archive back to the daemon by a file descriptor, and the daemon unpacks it in a second child with fewer rights; (b) the child gives back a manifest hash of the unpacked files, which the daemon checks against the release source entry. The sandbox of the runtime (Section 9) is the other limit.

State: Open (a note). Found by a separate reviewer on 2026-11-21 in commit `7a339859a`.

### SF-320: Descriptors opened by a C library could pass into the child. Note

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon/src/model/fetch/spawn.rs`.

What it is: Rust opens each descriptor with close-on-exec, so the descriptors of the daemon do not pass into the child. A C library in the daemon that opens a descriptor without that flag would pass it.

The correction: None. The daemon links no C library that opens such a descriptor today; a later change that adds one must set the flag.

State: Open (a note). Found by a separate reviewer on 2026-11-21 in commit `7a339859a`.

### SF-321: On Linux the child checked its parent before it set the parent-death signal. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon/src/model/fetch/child.rs` (`watch_parent`).

What it is: A daemon that ended between the check of the parent and the call of `prctl` left a child that no signal would end.

The correction: The child sets the parent-death signal first, then compares its parent with the process id of the order. A comment and the documentation of `spawn::start` say that on Linux the signal fires when the spawning thread exits, so the daemon spawns the child from a long-lived worker of its async runtime, never from `spawn_blocking`. Test: `the_child_ends_when_its_parent_is_not_the_daemon_of_the_order` (Linux; it runs on GitHub, not on the Mac of the build).

State: Closed in `8f5c4d73b`; the same separate reviewer read it again and closed it on 2026-11-21 (the third read). Found by a separate reviewer on 2026-11-21 in commit `04679df6a` (the second read).

### SF-322: A wrong unpack folder was reported as `limit_disk`. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon/src/model/unpack.rs` (`Writer::new`).

What it is: A folder that does not open, is a link, belongs to a different user or is not empty is a fault of the order, but the report named the disk.

The correction: These cases give `runtime_not_configured`. Test: `the_unpack_folder_must_be_an_empty_folder_and_not_a_link`.

State: Closed in `8f5c4d73b`; the same separate reviewer read it again and closed it on 2026-11-21 (the third read). Found by a separate reviewer on 2026-11-21 in commit `04679df6a` (the second read).

### SF-323: An interrupted read ended the watch of the input. Note

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon/src/model/fetch/child.rs` (`watch_parent`).

What it is: A read of the input that a signal interrupted (`EINTR`) was taken as the end of the daemon, so the child exited.

The correction: The watch reads again after `ErrorKind::Interrupted`, and exits only at the end of the input or at a different error.

State: Closed in `8f5c4d73b`; the same separate reviewer read it again and closed it on 2026-11-21 (the third read). Found by a separate reviewer on 2026-11-21 in commit `04679df6a` (the second read).

### SF-324: No test runs the redirect policy as the client wires it. Note

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); SEC-C-001, CAG-008; R-336.

Where: `crates/daemon/src/model/fetch.rs` (`client`).

What it is: The pure rule `follows` has tests, but no test sends a real redirect through the `reqwest` client. The client accepts HTTPS only, with the roots of the program, so a local test server needs a certificate that those roots trust. That needs TLS fixtures that the repository does not have, and a test seam that trusts a test root would widen the child.

The correction: None in this task; recorded as a gap. HT-124 step 1 runs the real redirect of GitHub (`github.com` to its file host).

State: Open (a note). Found by a separate reviewer on 2026-11-21 in commit `04679df6a` (the second read).

### SF-274: macOS reads the socket table with `lsof`, not `proc_pidinfo`. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/sockets.rs`.

What it is: `lsof` is slower and depends on its output form.

The correction: Accepted by the operator (R-329: "Accept, but add zip (Recommended)"): a limit of 5 seconds that fails closed, and the contract text of Section 9.

State: Accepted (R-329). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`.

### SF-276: Ready means a listener on loopback, with no HTTP probe. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/supervise.rs`.

What it is: A listener can exist before the server answers, so `ready` can come early. No key is sent to a squatter.

The correction: Accepted by the operator (R-329); the contract text of Section 9; the HTTP probe comes with task L1-9 or `model_measure`.

State: Accepted (R-329). Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`.

### SF-277: Only `.tar.gz` archives. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007, CAG-005, CAG-008; SEC-C-012.

Where: `crates/daemon/src/model/unpack.rs`.

What it is: The upstream releases of llama.cpp are mostly `.zip`.

The correction: The operator added `.zip` (R-329), with the same rules and limits: no link, no device, no encrypted entry, no absolute path or `..`, the case of each part, the declared size and the bytes read within the limit, the entry count, and the unpack into a temporary folder and one rename. Tests: `a_whole_zip_is_installed_with_plain_modes`, `a_hostile_zip_is_refused_and_leaves_nothing`, `a_zip_bomb_and_too_many_entries_stop_at_the_limits`.

State: Open. Built on the branch `compute/l1-6` (not pushed), with tests. Found by a separate reviewer on 2026-11-20 in commit `95c1a1e8f`.

### SF-279: On Linux the network tables of the first cgroup member only were read. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007; R-331.

Where: `crates/daemon/src/model/sockets.rs`.

What it is: The loopback check read `/proc/<pid>/net/*` of the first process of `cgroup.procs`. A member that moved into a network namespace of its own (unprivileged user namespaces) and sorted first hid the host listener of a different member.

The correction: The daemon reads the tables of each distinct network namespace (`/proc/<pid>/ns/net`) of the members and merges them. A member that still runs but whose `fd` or `ns` files do not read (it made itself not dumpable) fails the read, so the check fails closed. Linux code, not compiled on the Mac of the build; HT-119.

State: Open. Built on the branch `compute/l1-6` (not pushed). From task L1-6d (branch `compute/l1-6d`) the running daemon starts each server from a task of the async runtime, never from `spawn_blocking`. Found by a separate reviewer on 2026-11-20 in commit `df8aca4fc`.

### SF-283: An unreadable cgroup or an empty tree passed the loopback check. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001, SEC-C-007; R-331.

Where: `crates/daemon/src/model/tree/linux.rs`, `server.rs`, `sockets.rs`.

What it is: `members` read `cgroup.procs` with a default of nothing, and an empty table gave the verdict loopback.

The correction: `members` gives an I/O error, `poll` refuses an empty tree while the main process runs, and the socket table of an empty tree is an error. Each of these ends the server with `listener`. Test: `an_empty_tree_of_a_running_server_does_not_read_as_a_safe_table` (the Linux read is not compiled on the Mac).

State: Open. Built on the branch `compute/l1-6` (not pushed). From task L1-6d (branch `compute/l1-6d`) the running daemon starts each server from a task of the async runtime, never from `spawn_blocking`. Found by a separate reviewer on 2026-11-20 in commit `df8aca4fc`.

### SF-286: One large entry could write past the disk reserve. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001; the rest of SF-261.

Where: `crates/daemon/src/model/unpack.rs`.

What it is: The free disk was asked before each entry only, so one entry of up to 8 GiB could pass the reserve.

The correction: The copy of an entry asks the disk again after each 64 MiB. Test: `the_disk_is_asked_again_while_one_large_entry_is_written`.

State: Open. Built on the branch `compute/l1-6` (not pushed). From task L1-6d (branch `compute/l1-6d`) the running daemon starts each server from a task of the async runtime, never from `spawn_blocking`. Found by a separate reviewer on 2026-11-20 in commit `df8aca4fc`.

### SF-294: Races in the launcher of a server. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; R-331.

Where: `crates/daemon/src/model/tree/linux.rs`, `server.rs`.

What it is: If the daemon ended between the fork and the parent-death signal, the runtime ran on with no backstop. The signal also fires when the thread that started the launcher ends, so a start from `spawn_blocking` would kill each server about 10 seconds later.

The correction: The daemon gives its process id to the launcher, which exits with code 125 when its parent is no longer the daemon after the signal is set. The documentation of `spawn` and `launch` says that a start must come from a thread that lives as long as the daemon. No test: Linux only, and a thread rule (HT-119).

State: Open. Built on the branch `compute/l1-6` (not pushed). From task L1-6d (branch `compute/l1-6d`) the running daemon starts each server from a task of the async runtime, never from `spawn_blocking`. Found by a separate reviewer on 2026-11-20 in commit `df8aca4fc`.

### SF-295: A cgroup that did not empty blocked the next start, with no log, and no process limit; blocking calls on async threads. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; R-331.

Where: `crates/daemon/src/model/tree/linux.rs`, `server.rs`.

What it is: The end of a cgroup gave up after 1 second with no log, and the next start of the same server then failed. No `pids.max` was set. The waits of the cgroup and the `ps` and `lsof` reads of macOS ran on the threads of the async runtime.

The correction: A cgroup that does not empty is logged and left; each start has a cgroup of its own name. `pids.max` is 512 when the controller is delegated (a placeholder value in the contract, Section 9). The end and the signals of `kill` and `stop`, and the read of `cgroup.procs`, run on a blocking thread; `lsof` was already a child process with a timeout. The drop of a running server still ends its tree on its own thread, because a drop cannot wait. No test on the Mac for the cgroup part (HT-119).

State: Open. Built on the branch `compute/l1-6` (not pushed). From task L1-6d (branch `compute/l1-6d`) the running daemon starts each server from a task of the async runtime, never from `spawn_blocking`. Found by a separate reviewer on 2026-11-20 in commit `df8aca4fc`.

### SF-296: The sweep trusted the cgroup path in a record that the runtime can write. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/src/model/tree.rs`, `tree/linux.rs`.

What it is: A forged `tree.json` could make the daemon write `cgroup.kill` in any path and remove any empty folder. The runtime is already that user, so it grants nothing new while the sandbox is off.

The correction: The daemon ends only a cgroup named `anima-model-` directly below its own cgroup. The identities in the record are still trusted (accepted risk while the sandbox is off; with the sandbox, keep the records out of reach of the runtime). Linux code, not compiled on the Mac (HT-119).

State: Open. Built on the branch `compute/l1-6` (not pushed). From task L1-6d (branch `compute/l1-6d`) the running daemon starts each server from a task of the async runtime, never from `spawn_blocking`. Found by a separate reviewer on 2026-11-20 in commit `df8aca4fc`.

### SF-278: With a delegated cgroup, a runtime can leave the cgroup of its server. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; R-331, R-334; OD-C22.

Where: `crates/daemon/src/model/server.rs`, `tree/linux.rs`.

What it is: With `Delegate=yes`, the user of the daemon may write to each `cgroup.procs` of the delegated tree. A runtime can write its own process id into the `cgroup.procs` of the cgroup of the daemon and leave the cgroup of its server. When the main process leaves and a child stays, the tree still reads as not empty, and the main process is no longer read or ended by the cgroup.

The correction: The operator ruled R-330: "Hide the daemon's cgroup (Recommended)". The launcher makes a new cgroup namespace (with a user namespace of its own, which a user that is not root needs) after it joins the cgroup of the server and before `exec`. The kernel then refuses a move of a process of the runtime to a cgroup outside the cgroup of its server, a child included. When the namespaces cannot be made, the start fails with `containment_failed`, with no fallback. The launcher now runs before the async runtime starts, because a new user namespace needs a process with one thread. Each poll also checks that the main process, while it runs, is a member of the `cgroup.procs` of its server; when it is not, the server ends with `listener`. Linux only, not compiled on the Mac; HT-119 steps 9a and 9b.

State: Open. Fixed by the ruling R-330 on the branch `compute/l1-6` (not pushed); waits for HT-119. Built on the branch `compute/l1-6` (not pushed). Found by a separate reviewer on 2026-11-20 in commit `65fc31ed7`.

### SF-280: A cgroup below the cgroup of a server hid its processes from the loopback check. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; R-331, R-330.

Where: `crates/daemon/src/model/tree/linux.rs`.

What it is: The runtime may make a cgroup below the cgroup of its server (its user owns that folder) and move a process into it, inside the root of its namespace. `members` read only the `cgroup.procs` of the server, so the loopback check and the check of the main process missed that process.

The correction: `members` reads the `cgroup.procs` of the cgroup of the server and of each cgroup below it, and a folder that does not read fails closed. `make` sets `cgroup.max.descendants` to 0, so no cgroup can be made below it; with `nsdelegate` the runtime cannot write that file of the root of its namespace. The end removes the cgroups below first. Linux only, not compiled on the Mac; HT-119 step 9c.

State: Open. Built on the branch `compute/l1-6` (not pushed). Found by a separate reviewer on 2026-11-20 in commit `acf0b853b`.

### SF-281: The cgroup namespace stops a move out only with `nsdelegate`. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; R-330.

Where: `crates/daemon/src/model/tree/linux.rs`, `tree/mounts.rs`.

What it is: The kernel refuses a move to a cgroup outside the root of a cgroup namespace only when cgroup v2 is mounted with `nsdelegate`. systemd mounts it so; a system without systemd, or a mount of its own, may not, and the start then succeeded with the escape of SF-278 open.

The correction: `make` reads `/proc/self/mountinfo` and refuses a start with `containment_failed` and the detail `no_nsdelegate` when the cgroup v2 mount at `/sys/fs/cgroup` has no `nsdelegate`. Test: `the_cgroup_mount_must_delegate_to_namespaces`.

State: Open. Built on the branch `compute/l1-6` (not pushed). Found by a separate reviewer on 2026-11-20 in commit `acf0b853b`.

### SF-282: Each failure of the launcher, and an exit 125 of a runtime, read as one `containment_failed`. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; R-330.

Where: `crates/daemon/src/model/tree/linux.rs`, `server.rs`, `supervise.rs`, `cycle.rs`; `crates/daemon-core/src/model_work/cause.rs`.

What it is: The launcher exited 125 at each step, and the daemon took each exit 125 as a failure of containment. A refusal of the user namespace (AppArmor on Ubuntu 24.04 and later, or a sysctl) could not be told from a missing delegation or a missing program, and a runtime that exits 125 was reported as a failure of containment.

The correction: `containment_failed` carries a detail (`no_delegation`, `no_nsdelegate`, `cgroup_join_failed`, `backstop_failed`, `parent_gone`, `userns_denied`, `exec_failed`), which the report gives in the member `detail` of the result. Each launcher step has its own exit code (120 to 124), and the launcher writes it to a failure file in the folder of the server before it exits; an exit code counts as the launcher's only when that file holds it. Tests: `each_failed_step_of_containment_has_its_own_detail_and_launcher_code`, `an_exit_code_of_a_launcher_step_counts_only_with_the_failure_file_of_the_launcher`.

State: Open. Built on the branch `compute/l1-6` (not pushed). Found by a separate reviewer on 2026-11-20 in commit `acf0b853b`.

### SF-284: The failure file of the launcher and the record of a tree were read through links, with no size limit. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/src/model/tree.rs`, `server.rs`.

What it is: The daemon read `launch-failure` with `read_to_string` and `tree.json` after a `symlink_metadata` check. A runtime could replace either with a link to a FIFO (the supervision loop waits for ever) or to `/dev/zero` (no end to the read). No new power while the runtime is the user of the daemon, but an escape route once the sandbox exists.

The correction: `read_capped` opens the folder and the file with `O_NOFOLLOW`, the file also with `O_NONBLOCK` and `O_CLOEXEC`, requires a regular file (`fstat`), and reads at most 4 KiB for the failure file and 64 KiB for the record. Tests: `a_file_that_the_runtime_can_replace_is_read_only_when_plain_and_small`, `a_record_that_is_a_link_is_not_swept`.

State: Open. Built on the branch `compute/l1-6`. Found by a separate reviewer on 2026-11-20 in commit `dd8ca6c79`.

### SF-285: The interface files of a sibling server cgroup are writable by the runtime. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/src/model/tree/linux.rs`.

What it is: The daemon makes each server cgroup, so its files belong to the user of the daemon. The cgroup namespace stops moves, but a runtime can write `cgroup.kill` or `pids.max` of a different server cgroup through the full `/sys/fs/cgroup` mount. That ends or limits another server, which a `kill` by the same user already can.

The correction: None now (no new power). The sandbox design must hide `/sys/fs/cgroup` with a mount namespace.

State: Open (Note). Found by a separate reviewer on 2026-11-20 in commit `dd8ca6c79`.

### SF-287: Writing the record of a tree could wait on a FIFO or truncate a hard-linked file. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/src/model/tree.rs`.

What it is: `Record::save` opened `tree.json` without `O_NONBLOCK`, so a FIFO stalled the supervising thread, and with truncate, so a hard link at that name truncated a different file.

The correction: The record is written to a new temporary name (`O_CREAT|O_EXCL|O_NOFOLLOW|O_NONBLOCK`, mode 0600) and renamed over `tree.json`. Test: `a_record_is_written_in_place_of_a_link_or_a_fifo_and_never_through_one`.

State: Open. Built on the branch `compute/l1-stack`. Found by a separate reviewer on 2026-11-21 in commit `6697d2d0b`.

### SF-288: The sweep removed a record through a server folder that is a link. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/src/model/tree.rs`.

What it is: The sweep called `remove_file` on `servers/<entry>/tree.json`, which follows `<entry>` when it is a link.

The correction: The sweep opens each entry with `O_NOFOLLOW|O_DIRECTORY` and reads and removes the record through that one handle (`unlinkat`). Test: `a_server_folder_that_is_a_link_is_neither_read_nor_emptied`.

State: Open. Built on the branch `compute/l1-stack`. Found by a separate reviewer on 2026-11-21 in commit `6697d2d0b`.

### SF-289: The test of a linked record did not check that the named file survives. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/tests/it/model_work/tree.rs`.

What it is: `a_record_that_is_a_link_is_not_swept` did not assert that the file the link names still exists, and no case covered a linked server folder.

The correction: The test asserts that the file survives, and a new test covers a server folder that is a link to a folder with a record.

State: Open. Built on the branch `compute/l1-stack`. Found by a separate reviewer on 2026-11-21 in commit `6697d2d0b`.

### SF-290: The tests of the size caps did not reach the read limit or the real caps. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/tests/it/model_work/tree.rs`.

What it is: No case read exactly the cap, a linked folder, or one byte over the real 4 KiB and 64 KiB caps, and the FIFO case had no time limit.

The correction: Cases at exactly the cap and with a linked folder; the real caps through `launch_failure` (4096 and 4097 bytes) and through the sweep (65536 and 65537 bytes); the FIFO cases wait at most 5 seconds. Tests: `a_file_that_the_runtime_can_replace_is_read_only_when_plain_and_small`, `records_and_failure_files_over_their_real_caps_are_refused`, `an_exit_code_of_a_launcher_step_counts_only_with_the_failure_file_of_the_launcher`.

State: Open. Built on the branch `compute/l1-stack`. Found by a separate reviewer on 2026-11-21 in commit `6697d2d0b`.

### SF-291: The documentation of `read_capped` claimed more than `O_NOFOLLOW` gives. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/src/model/tree.rs`.

What it is: `O_NOFOLLOW` checks the last part of a path only.

The correction: The comment says so: the parent folders are trusted because the daemon made them with `folders::private_below`.

State: Open. Built on the branch `compute/l1-stack`. Found by a separate reviewer on 2026-11-21 in commit `6697d2d0b`.

### SF-292: A device node is opened before `fstat` refuses it. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/src/model/tree.rs`.

What it is: `read_capped` opens the file (with `O_NONBLOCK`) before it can see that it is a device; the open of some devices has effects.

The correction: None now; the comment records it. With the sandbox the runtime cannot place a device node in the state folder.

State: Open (Note). Found by a separate reviewer on 2026-11-21 in commit `6697d2d0b`.

### SF-293: The launcher wrote its failure file through a link. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-007; OD-C22.

Where: `crates/daemon/src/model/tree/linux.rs`.

What it is: The launcher wrote `launch-failure` with `std::fs::write`, which follows a link and truncates an existing file.

The correction: The launcher creates it as a new file only (`O_CREAT|O_EXCL`, `O_NOFOLLOW`, `O_NONBLOCK`, mode 0600); the daemon removes it before each start. Linux code, not compiled on the Mac.

State: Open. Built on the branch `compute/l1-stack`. Found by a separate reviewer on 2026-11-21 in commit `6697d2d0b`.

### SF-256: With KillMode=process, a model runtime's own children can outlive a daemon that systemd killed. Medium

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); R-331; R-334; THR-113.

Where: `crates/daemon/units/anima-daemon.user.unit` and `anima-daemon.system.unit` (`KillMode=process`, from hosted/hm-t20-daemon-update), against `Delegate=yes` and the cgroup of each model server.

What it is: systemd now stops only the main process. On a clean stop the daemon ends each model server itself (`Servers::stop_all`), and nothing changes. When the daemon does not end its servers (it is killed with SIGKILL after the stop timeout, or it crashes), systemd leaves the delegated child cgroups alone. The launcher's parent-death signal ends only the runtime it became, not the children that runtime started; those stay alive in the server's cgroup until the sweep at the next start of the daemon. A stopped or disabled daemon has no next start.

The correction: Not made. Both lines stay as they are (KillMode is held by THR-113 for the thread holder). Options for the operator: kill each server cgroup on a stop with an `ExecStopPost=` that writes `cgroup.kill` under the unit's cgroup, excluding the holder; or move the holder out of the unit's cgroup and go back to the control-group mode. Linux code, not compiled on the Mac. Made overnight, not yet confirmed.

State: Open. Found on 2026-11-21 at the merge of dev `b623ae977` into `compute/l1-stack`.

Note: hm-t20 sets `KillMode=process` in both units, so at a stop systemd ends only the main process of the daemon; the model servers in the `anima-model-*` cgroups survive unless the daemon ends them. Today `stop_all` at the stop and the sweep at the start are not wired, but nothing starts a server either. The rule is R-340.

### SF-297: A read error of a zip entry was reported as a full disk. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001; R-328.

Where: `crates/daemon/src/model/unpack.rs`.

What it is: A CRC that does not match, or a cut stream, came through `io::copy` as `limit_disk`.

The correction: The copy tells a read error (`archive_rejected`) from a write error (`limit_disk`). Test: `an_entry_whose_bytes_break_their_check_is_a_rejected_archive`.

State: Open. Built on the branch `compute/l1-6` (not pushed). From task L1-6d (branch `compute/l1-6d`) the running daemon starts each server from a task of the async runtime, never from `spawn_blocking`. Found by a separate reviewer on 2026-11-20 in commit `df8aca4fc`.

### SF-275: The three root folders were made with a recursive create. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001; the rest of SF-266.

Where: `crates/daemon/src/model/folders.rs`.

What it is: `private_folder` made the roots and their missing parents in one recursive call and checked the last folder only.

The correction: It makes each missing part on its own with mode 0700 and checks each part that it made, and the root: a plain folder of this user, not a link. A parent that was already there is used as it is. Test: `the_missing_parents_of_a_folder_of_model_work_are_made_private`.

State: Open. Built on the branch `compute/l1-6` (not pushed). From task L1-6d (branch `compute/l1-6d`) the running daemon starts each server from a task of the async runtime, never from `spawn_blocking`. Found by a separate reviewer on 2026-11-20 in commit `df8aca4fc`.
## The security review of the model work contract K11 (SEC-C-012, 2026-11-22)

A separate reviewer reviewed contract K11, [model-work.md](../contracts/compute/model-work.md), version 0.3, against `origin/dev` on 2026-11-22. This is the review SEC-C-012 that R-344 put after the acceptance. "Severity" is the word of the reviewer. By the operator's relayed direction, the Medium findings are tightening inside the contract that R-344 permits, with no new ruling; the text of K11 now states each correction as its rule, and the pull (task L1-7) is built to the tightened text. Each entry stays Open until code exists and the operator closes it.

### SF-357: A resumed pull can pass the hash check with changed bytes. Medium

Requirements: task L1-7 of [compute-plan.md](plans/compute-plan.md); PULL-005, PULL-006; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 7, "Resume".

What it is: The SHA-256 state is kept with each complete part, so the daemon does not read the file again. The files of `partial/` belong to the user of the daemon, and runtimes run with no isolation (R-346). A process of that user can change the bytes of a part that was already hashed; the resumed pull then passes the check with bytes that are not those of the hash.

The correction: Section 7: before the move to `copies/`, the daemon reads the whole file again and hashes it from byte 0; or it holds each partial file through one descriptor for the whole life of the pull.

State: Open. Fixed in the text of K11 (2026-11-22); no code. Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-358: "No outgoing connection" of a runtime is not enforced by default. Medium

Requirements: task L1-3 of [compute-plan.md](plans/compute-plan.md); MET-020; SEC-C-012; SF-300.

Where: [model-work.md](../contracts/compute/model-work.md) Section 4, row "Each other address", and Section 9.

What it is: The text said that a runtime makes no outgoing connection. R-346 left the isolation off, and the offline variables of `daemon-core` `command.rs` only advise a runtime. The text claimed a control that does not exist by default.

The correction: Sections 4 and 9 state the real default: no block (R-379), and list what stays required.

State: Open. Fixed in the text of K11 (2026-11-22). Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-359: The revision and the file paths of a pull are not pinned. Medium

Requirements: task L1-7 of [compute-plan.md](plans/compute-plan.md); PULL-004; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 2 and Section 7, "The source".

What it is: `revision` had no exact form, and a file name could hold `/`, so a hub that is taken over could choose a branch name or a path that leaves the folder of the copy or meets a link.

The correction: `revision` is exactly 40 lower-case hexadecimal characters. A file name is a flat name, or one sub-folder and a flat name joined by one `/` (R-408); each of the two parts is checked as a flat name, with no `/`, `..`, `%`, control character or character outside ASCII (SF-362), and the file part is from the list of Section 2.2. The daemon opens each part with `openat` and `O_NOFOLLOW`, flattens the file on write into `copies/<copy>/` with `O_EXCL` under a folder of mode 0700, and refuses two files whose flattened names are equal in lower case, as the unpack does; it never overwrites one.

State: Open. Fixed in the text of K11 (2026-11-22); no code. Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-360: The Hugging Face token is not held by a type of its own and can leave through a dump or a redirect. Medium

Requirements: task L1-7 of [compute-plan.md](plans/compute-plan.md); PULL-010, SEC-C-003; SEC-C-012; SF-303.

Where: [model-work.md](../contracts/compute/model-work.md) Section 7, "The token of a gated repository".

What it is: The text did not make `hf_token` a type of the order, did not stop a core dump of the fetch process, and left the drop of the header at a redirect to the default of a library.

The correction: `hf_token` is its own type in the order: it wipes on drop, has no `Debug` and no `Clone`, and is never serialised back. The fetch process sets `PR_SET_DUMPABLE` 0 and `RLIMIT_CORE` 0. The token goes only to `huggingface.co`, only on `/resolve/` requests, only when `gated` is true. A test shows that the `Authorization` header is stripped on the redirect from `huggingface.co` to `cas-bridge.xethub.hf.co`, by the code and not by a library default.

State: Open. Fixed in the text of K11 (2026-11-22); no code. Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-361: "Holds no token" overstates the separation of the fetch process. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); MET-020; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 4.

What it is: The fetch child runs with each file right of the user of the daemon, so a fault in it can read the token from the daemon folder.

The correction: Section 4 states the limit: the separation keeps the token out of the memory and the environment of the child, not out of its reach.

State: Open. Fixed in the text of K11 (2026-11-22). Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-362: The case check of the unpack misses names that are equal after Unicode normalisation. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); CAG-008; SEC-C-012; SF-307.

Where: [model-work.md](../contracts/compute/model-work.md) Section 6; `crates/daemon/src/model/unpack.rs:129-138`.

What it is: On APFS two names that differ in bytes can be the same file after normalisation; the lower-case check does not see it.

The correction: Section 6: the unpack refuses an entry name with a character outside ASCII (the stricter of the two choices; the other was a compare after NFC and case folding). The change of the code is a later task.

State: Open. Fixed in the text of K11 (2026-11-22); the code is not changed. Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-363: The pinned SHA-256 of a release source, not its broad host list, is the control. Low

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); CAG-008; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 6; `releases/fetch.rs:48`.

What it is: The list of GitHub hosts for a release source is broad; an entry with no SHA-256 would rest on it.

The correction: Section 6: an entry with no SHA-256 is refused (`runtime_not_configured`).

State: Open. Fixed in the text of K11 (2026-11-22). Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-364: The exception of R-336 for task L1-6 is out of date. Note

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); MET-020; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 4; MET-020 of [design-spec.md](spec/design-spec.md).

What it is: The child fetch process is built (task L1-6b), so the exception that let the daemon process download a runtime archive is no longer needed.

The correction: The exception is removed from Section 4 and from MET-020.

State: Open. Fixed in the text (2026-11-22). Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-365: The API key of a model server does not protect against a process of the same user. Note

Requirements: task L1-6 of [compute-plan.md](plans/compute-plan.md); SEC-C-001; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 2.1.

What it is: The key is in the environment of the runtime, which a process of the same user can read.

The correction: Section 2.1 states that the key protects only against other users and browser pages.

State: Open. Fixed in the text of K11 (2026-11-22). Found by a separate reviewer on 2026-11-22 (SEC-C-012).

### SF-379: The child reports two of its own faults as `source_failed`. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); R-406, R-407, R-408; SEC-C-012.

Where: `crates/daemon/src/model/fetch/child.rs`.

What it is: A child that refused a non-empty environment, or could not build its Tokio runtime, wrote `source_failed`, so a fault of the child read as a fault of the source.

The correction: Both return `fetch_failed`. Tests: `the_child_refuses_to_work_with_any_environment_variable`, `the_reply_of_the_child_reads_back_as_its_cause`.

State: Corrected on the branch `compute/model-causes`. Found by a separate reviewer on 2026-11-22 in `756d64aa6`.

### SF-380: The form of a name with a sub-folder is loose. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); R-406, R-407, R-408; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 2, `files[].name`.

What it is: The text did not say how many `/` a name may hold, that a part may not be empty, `.` or `..`, or whether the limit of 256 characters counts both parts.

The correction: Exactly 0 or 1 `/`; each part has 1 or more characters and is neither `.` nor `..`; at most 256 characters in all.

State: Fixed in the text of K11; no code (task L1-7). Found by a separate reviewer on 2026-11-22 in `756d64aa6`.

### SF-381: The address of a file in a sub-folder could encode the `/`. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); R-406, R-407, R-408; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 7, "The source".

What it is: "Each part is encoded as a path segment" read on the whole name gives `%2F`, which a server may read in a different way.

The correction: The folder and the file are each encoded as a path segment, with a literal `/` between them, never `%2F`.

State: Fixed in the text of K11; no code (task L1-7). Found by a separate reviewer on 2026-11-22 in `756d64aa6`.

### SF-382: Names that Windows reserves are not refused. Low

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); R-406, R-407, R-408; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 2.2.

What it is: A part such as `nul.gguf`, `COM1`, a name that ends in a dot or a space, or a name with `:` opens a device or a stream on Windows.

The correction: Either part is refused (`file_type`) when it is `CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9` or `LPT1` to `LPT9` in any case, with or without an extension, ends in a dot or a space, or holds `:`.

State: Fixed in the text of K11; no code (task L1-7). Found by a separate reviewer on 2026-11-22 in `756d64aa6`.

### SF-383: Two causes could fire for a file over its size. Note

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); R-406, R-407, R-408; SEC-C-012.

Where: [model-work.md](../contracts/compute/model-work.md) Section 5.

What it is: `size` and `file_rejected` both spoke of a file that is too large.

The correction: `size` fires when the downloaded size differs from the `sizeBytes` given; `file_rejected` fires when a content check of a file finds it too large.

State: Corrected on the branch `compute/model-causes` (text of K11). Found by a separate reviewer on 2026-11-22 in `756d64aa6`.

### SF-384: A child that exits with code 0 chooses between `source_failed` and the other words. Note

Requirements: task L1-6b of [compute-plan.md](plans/compute-plan.md); R-406, R-407, R-408; SEC-C-012.

Where: `crates/daemon-core/src/model_work/releases/fetch.rs`, `verdict`.

What it is: Only the word of a child that exited with code 0 gives `source_failed`; a child under the control of a hostile archive could write that word in place of `fetch_failed`.

The correction: None needed: the child could already write each word of its fixed list, so the exit-0 path adds no new power, and the cause carries no text of the child.

State: Accepted as reviewed. Found by a separate reviewer on 2026-11-22 in `756d64aa6`.

## The security review of the model key (task L1-9, 2026-11-29)

### SF-394: The general operational-key API can change the hub-managed model key. Medium

Requirements: task L1-9 of [compute-plan.md](plans/compute-plan.md), RTR-004, SEC-C-003 and SEC-C-012.

Where: `crates/hub/src/fleet/credentials/graphql.rs`, the operational-key store and the model-key domain.

What it is: The general K1 operations take the name of the model key. A signed-in operator can use those operations instead of the hub generation, rotation and revoke rules of L1-9. A general grant can give a daemon access to the model key through K8.

Built correction: The hub gives the managed row its own identity. The general create refuses the reserved name. General changes identify the row under the write lock and refuse the managed key. A legacy ordinary key with the same name stays under K-E5 and cannot become the model key. K8 fetch and current-version reports exclude the managed key.

State: Open. Built in `cc2ef3e397a5b98bb0652e397a24209d8c40f57e`. Found by a separate security reviewer on 2026-11-29. Acceptance remains with the operator.

## The security review of the browser session of a hosted hub and of the trust in the gateway (task HM-T32, 2026-11-21)

Task HM-T32 of [hosted-mode.md](proposals/hosted-mode.md) is the review that HMD-067 asks for before a person other than the operator uses `hub.anima.ing`. This part of it is the side of this repository: the browser session of a hosted hub (`hostedBrowserTicket`, `hostedBrowserSignIn`, the cookie, its life, the sign-out), the web client behind the gateway (HM-T27, HM-T30, HM-T31), Connect GitHub on a hosted hub (HM-T29), and what the hub trusts from the gateway: the public origin, the guard of the host name, the check of `Origin`, the cookies, CORS, the security headers and the paths below `/_door/`. It also looks at the move to one address for each hub (`https://<hub id>.hub.anima.ing`, HMD-068, HMD-069). The review read the code on `dev` of 2026-11-21 (`crates/hub/src/fleet/link/graphql/hosted.rs`, `crates/hub/src/fleet/access/`, `crates/hub/src/lib.rs`, `crates/hub/src/config.rs`, `crates/hub/src/web_client/`, `crates/hub/src/engine/sources/registration*`, `crates/hub/src/fleet/sessions/`, `apps/client/src/lib/hub/gateway/`, `apps/client/src/lib/hosted/`). It read the gateway of the private repository to know what the hub may assume; the findings of the gateway are recorded there, not here. It ran the hub tests of `crates/hub/tests/it/link/hosted_origin.rs`; it contacted no server. An agent did it, and a second agent read the same code with only the list of the flows; this list holds the findings of both. "Severity" is the word of the reviewers.

### The model: who can send what to a hosted hub

A hosted hub listens on the loopback address of its container and on the socket of its link only (`crates/hub/src/config/link.rs`). Three senders reach it: the gateway, through a socket that the pool connects to that loopback address; the devices of the account, through the link; and the programs in the container, where the customer is root. The second and the third belong to the account of the hub, so a request that goes around the gateway gives them nothing that they do not have. The cloud key is new for each hub (anima-cloud ACL-019), so the key of one hub opens no other hub.

Each other address below `hub.anima.ing` is the hub of a different account, and its customer is root there, so its pages can hold any script. For a browser it is the same site as this hub, because `hub.anima.ing` is not a public suffix: `SameSite=Strict` does not keep its requests out. The hub must keep them out by the name and the origin of each request.

### What is safe

- The ticket: 256 random bits, only its SHA-256 hash in memory, one use, 60 seconds, at most 1024 open (`crates/hub/src/fleet/access/login/browser_ticket.rs`). Only the key of the cloud makes one; the key is compared by hash in constant time, and an empty key never matches (`fleet/link/graphql/hosted.rs:214-226`). The ticket is never in an address or in a browser: the gateway trades it in a request of its own.
- No session fixation: the cookie is made by the hub in the trade, and its value is a new token. A cookie of another hub holds a token that this hub does not know.
- The cookie: `__Host-anima`, `Path=/`, `Secure`, `HttpOnly`, `SameSite=Strict`, no `Domain` (`fleet/access/browser.rs:16-22`). So no other host can set it, and it goes to no other host. Two cookies of that name, or a `Cookie` header that is not text, give no identity (`browser/cookie.rs`). With an `Authorization` header the cookie does not count.
- CSRF and a WebSocket of another origin: the cookie is read only for a request whose one `Origin` header is the public origin of the hub, byte for byte, for `POST /graphql` and for the upgrade of `GET /graphql` (`browser.rs:36-55`, `connection/sign_in.rs:24-28`). `POST /graphql` takes only `application/json`, a query is never read from a URL, and CORS admits only the two origins of the desktop application, with no credentials (`crates/hub/src/lib.rs:62-75`). The test `hmd_061_a_sibling_hub_or_the_old_address_cannot_use_the_cookie_of_this_hub` shows it for the origin of a different hub, the old shared address, `null` and `http`.
- The name of the host: a hosted hub answers a loopback name, or exactly the host of its public origin (with no port or with 443); each other name gets a bare 403 before a route runs (`fleet/access/rebinding.rs:34-91`). The test `hmd_069_a_hub_at_its_own_address_answers_only_its_own_name` shows it for the old shared address, a different hub, a name below this one, a name that starts with this one, a name with a final dot and a different port.
- The headers that the gateway adds: the hub trusts none. It takes no client address from `X-Forwarded-For`, `Forwarded` or `X-Real-IP` (`fleet/access/identity.rs:343-349`), and the gateway removes them.
- The life of the session: 12 hours at most and 30 minutes with no request (`fleet/access/tokens.rs:31-36`, `identity.rs:271-300`). The tests `hmd_062_a_browser_session_ends_after_30_minutes_with_no_request` and `hmd_062_a_browser_session_ends_12_hours_after_its_sign_in_however_it_is_used` show both through the whole router. Exception: an open page (see the first Medium entry below).
- The sign-out: `logout` deletes the token and clears the cookie (`fleet/access/graphql.rs:142-156`); the test `hmd_062_a_sign_out_ends_the_browser_session_and_clears_its_cookie` shows it. The web client then ends the session of the gateway with one `POST` (`apps/client/src/lib/hub/gateway/gateway.ts:73-81`).
- The signed-out calls: one sign-in mutation for each operation (`fleet/access/guard.rs:658-684`). A hosted hub refuses each sign-in with a password. `claimDeviceToken` admits only an address of the link, so a browser behind the gateway cannot get the token of a device.
- The web client: no `postMessage` and no listener of messages; the tab of Connect GitHub has no `opener`; the policy has `script-src 'self'` with hashes, `form-action 'none'`, `frame-ancestors 'none'`, `base-uri 'none'`, and the answers have `Referrer-Policy: no-referrer`, `nosniff` and COOP `same-origin` (`crates/hub/src/web_client/headers.rs`). The paths below `/_door/` are only read by the client (`/_door/client`, `/_door/enter`, `/_door/sign-out`, `/_door/usage`); a hub with no gateway answers them with the web client, which the client reads as "no gateway".
- Connect GitHub: the page of the flow follows the public origin of the hub (`engine/sources/registration.rs:31-41`); `POST /connect/github/open` checks `Origin` and needs a browser token; the cookie `__Host-anima-connect` and the states bind one browser; a hub in the link mode with no address of its own refuses the flow (HMD-070). An attempt that is open when the hub moves to its own address is lost (HM-T29 says so).
- Across the move: the cookie of a hub at `https://hub.anima.ing` belongs to that host and never goes to `https://<hub id>.hub.anima.ing`. A hub at its own address refuses the name `hub.anima.ing` and the origin `https://hub.anima.ing` (the two tests above), so an old cookie cannot reach it through a fault of the gateway either. The person signs in again.

### SF-238: A hosted hub that the pool gave no public origin took browsers at the old shared address. Medium

Requirements: HMD-061, HMD-069, HMD-070; task HM-T32.

What it is: with no `ANIMA_PUBLIC_ORIGIN`, the public origin of a hub is `https://hub.anima.ing` (`crates/hub/src/config.rs:305-309`). A hosted hub made that origin its gateway in each case (`crates/hub/src/lib.rs:162-165`): it answered the name `hub.anima.ing`, marked a request from `https://hub.anima.ing` as one of its own origin, and traded a ticket for its cookie there. Only Connect GitHub looked at whether the pool gave the origin (`engine/sources/registration.rs:39`).

Where: `crates/hub/src/lib.rs`, `all_routes`.

Effect, and who can cause it: a fault of the pool (a hub made before ACL-049 of anima-cloud, or an old image). Such a hub takes a browser at the one origin where the pages of each hub were before the move: where a hostile hub could leave a service worker, a page in the cache or a cookie that script can read (anima-cloud AC-D45, R1). A gateway that sends a request of `hub.anima.ing` to a hub would then give that hub the old cookies of the shared origin.

Mitigation before: the gateway after the move sends no request of `hub.anima.ing` to a hub (HMD-068).

The fix (built on the branch `hosted/hm-t32-gateway-review`): a hosted hub takes the name and the origin of its public origin only when the pool gave it (`public_origin_given`). With no origin given, it answers a loopback name with no origin, as the cloud calls it, and takes no browser. The test `hmd_069_a_hosted_hub_that_was_given_no_address_takes_no_browser` failed before the fix. Not built: a refusal to start; it would also stop the devices of such a hub.

State: Open (built). Found in the review HM-T32 on 2026-11-21.

### SF-239: An open page keeps the browser session from its end after 30 minutes with no request. Medium

Requirements: HMD-062; tasks HM-T26, HM-T32.

What it is: the web client keeps a subscription open while a page is open. The hub checks the token of an open socket again at each interval and writes that check as a use of the token (`crates/hub/src/fleet/access/connection.rs:322-340`). HM-T26 chose this, so that a person who watches a terminal is not signed out. The effect is that the rule "30 minutes with no request" applies only to a browser with no open page of the hub. The gateway does the same for its own session (an open connection counts as use; anima-cloud R3).

Where: `crates/hub/src/fleet/access/connection.rs`, `lapse`.

Effect, and who can cause it: a person who finds an open page on a computer that someone left. The session stays usable until its 12 hours end. A person who did not close the page cannot be sure that the session ended after 30 minutes, which is what HMD-062 says.

Mitigation now: the 12 hours; "Sign out"; the end of the session of the gateway at the account page.

The fix (built on the branch `fix/hosted-session-end`; the operator confirmed this reading of HMD-062 on 2027-01-01, in answer to "should only touching the page keep someone signed in?"; the answer decides the rule only, not the change of the contracts, the words of the page or a release): only an act of a person is use. A page that is open, or a terminal or a remote desktop that a person only looks at, is no use.

- The web client in a browser hears a key, a click, a touch, a scroll and a pointer that moves (`apps/client/src/lib/hosted/gateway/attendance.ts`; one function decides what is an act). Each request carries the header `Anima-Attended`: `yes` for one minute after an act, and `no` after that. When a person works where the page sends no request, as in a terminal, the page sends one request in a minute.
- The hub answers a request that says `no`, but does not write it as a use of a token with an idle rule. The check of an open socket and a new socket are no use of such a token. The hub closes the socket when the token had no use for 30 minutes. A login token, an API key and the browser token of a hub that is not hosted do not change.
- The gateway reads the same header for its own session, and counts a page that a person opens.
- The web client does not go to the entry of the gateway by itself when no person used the page for 5 minutes. Without this rule, the account site, which can still know the browser, signs the open page in again. The page then says "Signed out" and has the button "Sign in".

A client of before sends no header, and all that it does is use, as before. Thus the finding is closed for a hub only when the image of the hub (with its web client) and the gateway are both new. The tests with `sf_239` and `hmd_062` in their names failed before the fix (`crates/hub/tests/it/link/hosted_end.rs`, `apps/client/src/lib/hosted/gateway/`).

What stays: a person at the computer can press "Sign in". If the session of the account site is still open in that browser, the account site does not ask for the password. That session is a matter of the account site. The remote session that a page opened is SF-241; the gateway ends its connection within 60 seconds after its own session ends.

State: Open (built). Found in the review HM-T32 on 2026-11-21. The check with a real gateway is HT-NEW-hostedend.

### SF-236: A browser session of a hosted hub cannot be ended from outside the browser, and each entry leaves the token of before usable. Medium

Requirements: HMD-061, HMD-062; tasks HM-T25, HM-T26, HM-T32.

What it is: HMD-062 says that the account page lists the open browser sessions and ends each one. HM-T25 put that list in the gateway, and the hub has no call of the cloud that lists or ends its browser tokens (`crates/hub/src/fleet/link/graphql/hosted.rs`). The sign-out of the gateway ends the session of the gateway only. `signInBrowser` deletes the token that the cookie of the request held (SEC-002), but the trade of `hostedBrowserSignIn` is a request of the gateway that carries no cookie of the browser, so each entry (`/_door/enter`) leaves the token of before alive until its 30 minutes end.

Where: `crates/hub/src/fleet/link/graphql/hosted.rs:145-170`, `crates/hub/src/fleet/access/login/hosted.rs:291-316`.

Effect, and who can cause it: a person who has a copy of the cookie (a backup of the profile of the browser, a computer that was lost). The account page ends the session of the gateway, which then passes no request; the token stays good at the hub until its idle time or its 12 hours. A gateway with a fault, or a later route that passes requests by the cookie of the hub, would let it in. The tokens of entries that nobody holds make the list of the hub longer for 30 minutes each.

Mitigation now: the gateway passes a request to a hub only with an open session of its own; the token is `HttpOnly`.

The fix that this entry proposed first: a call of the cloud, `endHostedBrowserSessions(cloudKey)`, that deletes each browser token of the hub. It was not built, for two reasons: the gateway does not hold the cloud key, and the call would sign out each other browser of the account too.

The fix (built on the branch `fix/hosted-session-end`; a change of contract K1 and of the gateway):

- The new mutation `endHostedBrowserSession(ticket)` ends the one browser token that the hub gave for that ticket. The hub keeps the SHA-256 of the spent ticket with the token (migration 0046), never the ticket. The ticket opens nothing after its one trade; it can only end that session. The hub takes the call only from its own public origin.
- The gateway keeps the spent ticket in memory with its own session. It sends the call when a person signs out, when a new entry takes the place of an entry of before, and when it ends the oldest session of an account to make room.
- The trade carries the hub cookie that the browser has, and `hostedBrowserSignIn` ends that session, as `signInBrowser` does (SEC-002).

Each order of release works. A hub of before refuses the new call and does not look at the cookie; the gateway writes that in its log and ends its own session as before. A gateway of before never sends the call, and the hub then does what it did. The tests are `crates/hub/tests/it/link/hosted_end.rs`; they failed before the fix.

What stays: the account page cannot end a session of the gateway yet (the gateway has no such call; HMD-062 asks for it). When it can, that end must send the same call. A session of the gateway that ends by its own limits, or by a restart of the gateway, sends no call. The token of the hub then ends by its 30 minutes with no use, or by its 12 hours. The gateway passes no request for it in that time.

State: Open (built). Found in the review HM-T32 on 2026-11-21. The check with a real gateway is HT-NEW-hostedend.

### SF-237: A browser session can make an API key that lasts longer than the session. Low

Requirements: HMD-062, INT-003, D-23; task HM-T32.

What it is: a browser token may call `createApiKey` (`crates/hub/src/fleet/access/graphql.rs:158-166`), and the key lasts as long as its rules say, longer than the 12 hours of the session. The key is a bearer for the link and for each request that the gateway passes for the account.

Where: `crates/hub/src/fleet/access/graphql.rs`, `crates/hub/src/fleet/access/keys/`.

Effect, and who can cause it: a person with a moment at an open page, or script that runs in the page of the hub. The key outlives the sign-out and the end of the session at the account page. It is shown in the list of keys of the hub, and the operator can delete it there.

Mitigation now: the policy of the web client blocks script that the hub did not serve; the key is in the list of keys.

The fix (not built; a choice of the operator): on a hosted hub, a key that a browser session makes ends with that session, or such a key needs a new sign-in at the account site.

State: Open. Found in the review HM-T32 on 2026-11-21.

### SF-241: A remote session that a browser opened stays open after the browser session of the hub ends. Low

Requirements: HMD-062, D-10; task HM-T32.

What it is: a terminal, a desktop or a file session ends when the person ends it, when the client leaves, or when the hub stops (`crates/hub/src/fleet/sessions/end.rs`). Nothing ends it when the token that opened it expires or is deleted. The subscription socket of the same browser does end then (`fleet/access/connection.rs:319-345`).

Where: `crates/hub/src/fleet/sessions/`.

Effect, and who can cause it: a person at a page where a session is open, after a sign-out in a different tab or after the 12 hours. The gateway ends the carried connection within 60 seconds when its own session ends, but not when only the session of the hub ends.

Mitigation now: the end of the session of the gateway.

The fix (not built): keep the token that opened a session with it, and end the session when that token is gone or expired, as `lapse` does for a subscription.

State: Open. Found in the review HM-T32 on 2026-11-21.

### SF-240: Behind the gateway each browser has the loopback address of the container. Low

Requirements: LOG-005, D-2, D-8; task HM-T32.

What it is: the hub takes the client address from the peer of the connection (`crates/hub/src/fleet/access/identity.rs:343-349`). Behind the gateway that peer is the proxy of the container, so each browser of the account, each program of the container and each call of the pool has the same loopback address.

Where: `crates/hub/src/fleet/access/identity.rs`; the tickets of sessions compare that address (`fleet/sessions/files/opening.rs:47`, `fleet/sessions/live.rs:264`).

Effect, and who can cause it: no one gets in by it. The audit trail of a hosted hub names no browser, and the binding of the ticket of a session to the address of its client adds nothing behind the gateway: a ticket can be used from a different browser of the same account in its 30 seconds. The ticket stays one use and short.

Mitigation now: the gateway removes each header that names an address, so no browser can write one.

The fix (not built): the pool turns on the PROXY protocol on the proxy of the gateway, and the hub reads the address from it on that listener only; or the design says that the binding is void behind the gateway.

State: Open. Found in the review HM-T32 on 2026-11-21.

### What gates the opening to other people (HMD-067)

On the side of this repository, no entry of this review is of the class "must correct" on its own. Before a person other than the operator uses `hub.anima.ing`: SF-238 must be merged and in the image of the hub; the operator decides SF-239 (it is the reading of "30 minutes with no request" in HMD-062) and SF-236 (HMD-062 asks that the account page ends a session; today the hub token outlives that end). Both are built on the branch `fix/hosted-session-end` and are not released. The findings of the gateway, which are recorded in the private repository, gate the opening too.
### SF-251: A command, an entrypoint or a health check could run a shell, a download or a variable, and an exception applied to each service. Low

Requirements: HOST-047, HOST-049, tasks H36 and H39; R-300.

What it is: (1) The static test did not read `command`, `entrypoint` or the test of `healthcheck`. A recipe could set `DOCKER_MODS` there, or run `sh -c "curl … | sh"`, and `${VAR}` was permitted in `command`, `entrypoint` and `hostname`, so a value of the install changed what runs. A secret written in a word of a command was not refused. (2) Once an entry named `init-capabilities`, each service of the file could keep the five capabilities of the init.

Where: `crates/catalogue/src/privileges.rs`, `crates/catalogue/src/file.rs`, `crates/catalogue/src/example.rs`.

Effect, and who can cause it: The author of a recipe, or the data of a publisher that the generator copies. Effect: code that no digest names runs at the start, or a service that needs no init keeps the capabilities of one.

Mitigation now: `$` in `command`, `entrypoint` and `hostname` is `variable_not_permitted`. An `entrypoint` is refused (`entrypoint`), and a `command` or a health check that runs a shell (`sh`, `bash`, `ash`, `dash`, `zsh`, `busybox`, `env`, `-c`, the forms `CMD-SHELL` and one text) is refused (`shell_command`), unless the entry names the exception `reviewed-command` for that service; a generated entry (with `origin`) that names it is refused (`generated_exception`). `DOCKER_MODS`, `INSTALL_PACKAGES` and `INSTALL_PIP_PACKAGES` in a word of a command are `image_mods` in each case. A word that gives a value to a secret name (`--password=x`, `--token x`, `API_KEY=x`) is `secret_in_file`. Each exception is now `{"exception": …, "services": […]}` and applies only to the services that it names; a named service that does not use it is `exception_not_needed`. The health checks of PostgreSQL and of the database of Dawarich are now of the form `CMD`; Dawarich names `reviewed-command` for its services `app` and `sidekiq`. Tests: `crates/catalogue/src/tests/commands.rs`, `crates/catalogue/src/tests/privileges.rs`.

State: Open (built in `cb5098bb`). The words of a command are read as words: a program that a recipe starts can still run a shell of its own, which only the test on a machine shows (task H37). Found by a separate reviewer on 2026-11-21.

### SF-252: The hub read none of the class, the origin and the optional parts of an entry; the form took any image name; a recipe could publish a port of Anima; an interpreter with inline code passed the shell check. Medium

Requirements: HOST-047, HOST-049, tasks H38 and H39; OD-HOST-50, OD-HOST-54; R-234, R-247.

What it is: A separate review of the form of LinuxServer.io on the branch `hosted/catalogue-linuxserver` (2026-11-21) found four points. (M1) The hub (`crates/hub/src/work/catalogue/`) read none of the fields `class`, `origin` and `optional`: an API key or an agent could ask for the install of a shell, and a generated entry needed no more than a tested one. (L1) The form (`crates/catalogue/src/linuxserver/plan.rs`) took the raw name of an image of the fleet list, which reaches the `image:` line and a comment of the Compose file. (L2) code-server published 8443 on the machine, the port of the hub of Anima; the rule "below 1024, add 8000" also makes 443 into 8443 (heimdall, nextcloud). (L3) The shell check (`crates/catalogue/src/privileges/commands.rs`) let `perl -e`, `node -e`, `ruby -e` and `php -r` through.

Effect, and who can cause it: (M1) an API key or an agent installs an entry whose user is root in a container, or a generated entry that no person confirmed, when task H6 exists. (L1) the data of the publisher writes keys into the Compose file. (L2) the application takes the port of the hub, or the hub takes its port. (L3) a recipe runs any text with no `reviewed-command` exception.

Mitigation now: (M1) `install()` gives, before the refusal of task H6, `SHELL_NEEDS_PERSON` for an entry of the class shell unless the request is a person signed in to the client (a login or a browser token whose request is not an agent), and `GENERATED_NEEDS_DIGEST` for an entry with `origin` unless the request names the digest of each of its images (`installCatalogueEntry(digest:)`, `anima catalogue install --digest`, the MCP argument `digest`). The entry gives `class`, `tier`, `origin`, `streams`, `optionalParts` and `digests` in K1, `anima catalogue list` and `show` and the MCP tools. The hub does not record on a token that its sign-in used a second factor; the sign-in asks for it when one is enrolled. (L1) the form refuses an image name that is not `[a-z0-9-]+` (`name_not_permitted`). (L2) `catalogue::ANIMA_PORTS` (4822, 8443): the form moves such a port of the machine to the next port (8444), and the static test refuses a published port of Anima (`anima_port_published`); code-server, heimdall and nextcloud publish 8444. (L3) an interpreter (`perl`, `node`, `python`, `ruby`, `php`, with a version suffix) followed by its inline-code option (a short cluster with `e`, `E`, `p`, `c` or `r`, `--eval`, `--print`) is a shell (`shell_command`). Tests: `crates/hub/src/work/catalogue/tests.rs`, `crates/hub/tests/it/catalogue.rs`, `crates/catalogue/src/tests/linuxserver.rs`, `crates/catalogue/src/tests/commands.rs`, `crates/anima-cli/tests/it/catalogue.rs`.

State: Open (built in `30019f90`). The install is still refused for each entry until task H6. Found by a separate reviewer on 2026-11-21. A second read of `30019f90` found the gaps SF-253 (M1) and SF-254 (L2, L3); the mitigation of M1 above is changed by SF-253.

### SF-255: A new or changed generated entry is merged with no named person who read it. Medium

Requirements: HOST-049, task H39; SF-244.

What it is: A process point. The generator writes new entries in `crates/catalogue/entries/`, and a branch with them can merge with no named person who read each entry. The rule of SF-244 (a named reviewer reads each change of the generator before the merge) is not enforced by a gate.

Effect, and who can cause it: The data of the publisher, or a fault of the generator, puts an entry into the catalogue that no person read.

Correction (2026-11-21): the first build of this mitigation (`1538959f`) wrote in all ten generated entries that the security reviewer agent of the overnight session read them on 2026-11-21. That record was false: the reviewer read code-server in full and only looked at the ports of qbittorrent and searched jellyfin. The record is removed, and no agent is named as a reviewer.

Mitigation now (OD-HOST-55, made overnight, not yet confirmed by the operator): each generated entry gives its review state in `reviewed`: `{"state": "not-reviewed"}`, or `{"state": "reviewed", "by": <the name of a person>, "on": <the day>}`. The generator writes `not-reviewed` for a new entry and keeps the state when it changes only the digest or the version. The static test refuses a generated entry with no state (`not_reviewed`), and a review with a day that is not a date (`date_not_permitted`) or whose `by` is empty or names an agent, a session or a program (`reviewer_not_permitted`: the words agent, claude, bot, automated, session, orchestrator and subagent in any case, a run of 12 or more hexadecimal digits, and `local_`). The hub gives `reviewedBy` and `reviewedOn`, null for `not-reviewed` (K1, `anima catalogue show`, the MCP tool). The client shows the mark "Not reviewed" in the row and in the head of the description, and the line "No person has read the settings of this entry. Read them before you install it." All ten entries are `not-reviewed`: a person still has to read them ([HT-115](need-human-testing.md)). Not built: a merge rule that needs a named person who reviewed each new or changed entry. That is a setting of the repository on GitHub, which this session cannot change; it stays open for the operator. Tests: `crates/catalogue/src/tests/reviewed.rs`, `crates/catalogue/src/tests/generator.rs`, `crates/hub/tests/it/catalogue.rs`, `apps/client/src/lib/catalogue/entry.test.ts`, `apps/client/src/lib/catalogue/view.svelte.test.ts`.

State: Open (built in `d8efdad0`). Found by a separate reviewer on 2026-11-21.

### SF-253: The shell gate trusted the header that names an agent, and the digest gate was friction only. Medium

Requirements: HOST-047, task H39; OD-HOST-50, OD-HOST-54, OD-HOST-56, OD-HOST-57; SF-252.

What it is: A second read of `30019f90` (2026-11-21) found two gaps in M1 of SF-252. (1) The shell gate took a login token whose request did not send the header `Anima-Actor: agent` as a person; the header is the claim of the client, so an agent that holds the stored login token of the `anima` command passes it. (2) The digest gate asks for the digest of the image, which is public: it adds friction, not a check.

Effect, and who can cause it: An agent with the login token of the command installs a shell, or a generated entry that no test on a machine ran, when task H6 exists.

Mitigation now (OD-HOST-56 and OD-HOST-57, made overnight, not yet confirmed by the operator): a shell is installed only with a browser token of a person (`Identity::is_person_in_browser`: the Anima app in a web browser, with no header that names an agent). A login token, an API key and an agent get `SHELL_NEEDS_PERSON`, whose text says to install from the Anima app in a web browser. A generated entry from anything but a browser token needs a passed test on a machine with the digests of its images (`last_test` gives the digests; a pass with other digests does not count), else `GENERATED_NOT_TESTED` (K1, the CLI and the MCP tool). Each request still names the digest (`GENERATED_NEEDS_DIGEST`). The desktop app signs in with a login token, so it is refused too until it has a token of its own. Tests: `crates/hub/src/work/catalogue/tests.rs`, `crates/hub/tests/it/catalogue.rs` (a login token and an API key), `crates/hub/tests/it/browser/catalogue.rs` (a browser token, and a browser token with the header of an agent).

State: Open (built in `1538959f`). The install is still refused for each entry until task H6. Found by a separate reviewer on 2026-11-21.

### SF-254: The ports of Anima missed the link, two entries published one port, more interpreters ran inline code, and a new digest could keep a passed test. Low

Requirements: HOST-047, HOST-049, task H39; OD-HOST-58; SF-252.

What it is: A second read of `30019f90` (2026-11-21). (L2) `catalogue::ANIMA_PORTS` had 4822 and 8443, not the ports of the link (41641, 3478) that the routes of task H21 refuse; heimdall and nextcloud both published 8444, and other entries shared 8080 and 8083. (L3) the shell check let `nodejs`, `pypy`, `lua -e`, `deno eval`, `bun -e` and awk with a program that calls `system` through.

Effect, and who can cause it: (L2) an application takes a port of the link, or two entries cannot run on one machine. (L3) a recipe runs any text with no `reviewed-command` exception.

Mitigation now (OD-HOST-58, made overnight, not yet confirmed by the operator): (L2) `ANIMA_PORTS` is 4822, 8443, 41641 and 3478, the same list as the routes of task H21 on the branch `hosted/apps-h21`; the form moves a port of the machine that a different recipe takes to the next free port (the generator gives each recipe the ports of the others); calibre-web publishes 8084, heimdall 8081 and 8445, nextcloud 8446 and qbittorrent 8082; a test refuses two shipped recipes that publish the same port. (L3) the interpreters `nodejs`, `bun` (`-e`, `-p`, `--eval`, `--print`), `pypy` (`-c`) and `lua` (`-e`), `deno eval`, and `awk`, `gawk`, `mawk` and `nawk` with a program that holds `system`, `getline` or a pipe `|` are a shell (`shell_command`). (Pin) a passed test on a machine stays only for the digest that it ran with: when the generator pins a new digest, the entry is `not-tested` again, and a pin update may change the last test only to `not-tested`. Not built: one list in one crate for the hub routes and the catalogue, because the routes are not on this branch; when both are on one branch, the routes use `catalogue::ANIMA_PORTS`. Tests: `crates/catalogue/src/tests/ports.rs`, `crates/catalogue/src/tests/commands.rs`, `crates/catalogue/src/tests/linuxserver.rs`, `crates/catalogue/src/tests/generator.rs`.

State: Open (built in `d8efdad0`). Found by a separate reviewer on 2026-11-21.

## The security read of the catalogue of LinuxServer.io and the streams of the hub (2026-11-20)

A separate reviewer read Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md) on 2026-11-20. No code exists for them. The text is corrected in the same branch.

### SF-243: A pinned image still downloads code at its start. High

Requirements: HOST-049, HOST-050; R-319.

What it is: The init of LinuxServer.io reads `DOCKER_MODS` and downloads and runs other images; `INSTALL_PACKAGES` and `INSTALL_PIP_PACKAGES` install packages; some images download the application (Plex with `VERSION=latest`). This code is outside the pin and the test.

Where: Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: A user variable, or data of the publisher that the generator copies, that names an image of an attacker. Effect: code of the attacker runs as root in the container.

Mitigation now: Section 15.1 and 15.9: the text says that only the image is pinned; the generator and the applications program refuse those variables and each `VERSION` but `docker` or a fixed version; the machine test fails on an outbound connection not on its list.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; no code exists. Found by a separate reviewer on 2026-11-20.

### SF-244: No person reads the changes of the generator before the merge. High

Requirements: HOST-049, HOST-050; R-319.

What it is: The merge train lands each branch whose gates passed, with no approval of a person, and about 200 changed digests cannot be judged by reading them.

Where: Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: A publisher that is taken over, or a change of the metadata at `api.linuxserver.io`, adds a port, a variable or a volume. Effect: the change lands on `dev` with nobody reading it.

Mitigation now: Section 15.4 and 15.9: the generator fails for each change that is not a digest or a version; such a change needs a named reviewer and the merge rule refuses the branch without one; the digest comes from the registry; a safe reader; a token that pushes only its own branch.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; no code exists. Found by a separate reviewer on 2026-11-20.

### SF-250: Tier 2 goes beyond the rulings, and the tier is checked only at the hub. High

Requirements: HOST-049, HOST-050; R-319.

What it is: R-300 keeps "each entry is tested"; tier 2 ships entries that are not tested. The applications program cannot tell a tier, and a new pin puts an entry back in tier 2. "Tested" says nothing of default credentials.

Where: Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: An agent builds tier 2 as if allowed; an agent installs a tier-1 entry that is a shell. Effect: an entry that is not tested, or a shell, installed with no person.

Mitigation now: Section 15.1, 15.4 and OD-HOST-50: tier 2 needs a ruling of its own; an install by an API key or an agent names the digest, and the hub refuses unless that digest passed; the screen says that tested is not a security review.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; no code exists. Found by a separate reviewer on 2026-11-20.

### SF-247: Entries that are a shell: desktops, code editors, SSH, with no password. High

Requirements: HOST-049, HOST-050; R-319.

What it is: 94 desktop images give the user `abc` `sudo` with no password; `code-server`, `openssh-server` (port 2222), `rdesktop` and pages with no sign-in are the same class. The mark came from data of the publisher.

Where: Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: Each node of the network of Anima, or of the local network with "Open to the network", reaches a root shell in a container. Effect: a foothold on the machine's networks.

Mitigation now: Section 15.7: the class `shell` from a fixed list of the repository; a credential that the machine makes is required; no public route or stream; a person installs it; OD-HOST-54 asks whether a private route is permitted.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; no code exists. Found by a separate reviewer on 2026-11-20.

### SF-245: How a private route is limited was not stated. High

Requirements: HOST-049, HOST-050; R-319.

What it is: The text said "private (only his devices)" with no rule of the listener, and the network of Anima also holds each machine and its containers.

Where: Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: A container on a machine of the network reaches a private route. Effect: a route that he thought private is open to each container.

Mitigation now: Section 16.7: a private route listens only on the address of the hub on the network of Anima and the proxy checks the interface; never in the table of the door; private means each node, containers included; the same rights as a public route.

Change (2026-11-22, R-390 and R-391, branch `hosted/routes-private-consent`): a private route no longer waits for the consent at the machine, and it may point at the port of a database or of metrics. So a person or an agent with a login token makes a database of one machine reachable to each node of the network of Anima, also each container of each machine, with no question at the machine. The proxy answers a private route only on its private listener, to a client address in the networks of the nodes (`Proxy::reaches`); the plain HTTP listener lists public names only, and the HTTPS listener refuses a private name on the public listener after the TLS handshake, so the name and its certificate are seen there before the refusal. A private stream listens only on the private address. Since the same branch the proxy refuses a private network wider than /8 of IPv4 or /16 of IPv6, and a private address that is unspecified or the public listen address. What stays open: "private" is each node of the network, not only the signed-in devices of the account.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; no code exists. Found by a separate reviewer on 2026-11-20.

### SF-248: Streams: a false UDP rule, public TCP of services that trust localhost, an open list of ports, open redirects. Medium

Requirements: HOST-049, HOST-050; R-319.

What it is: The UDP rule never fired for a false source. A public stream to a database or Redis that expects localhost trust; the application sees the address of the hub. The list of ports that a stream may not use was open. A redirect on a name that Anima gives is an open redirect.

Where: Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: An attacker reflects UDP at a victim, reaches a database, or uses a redirect for phishing.

Mitigation now: Section 16.2 and 16.4: answers bounded by received bytes until a source proves it gets them, a flow limit and idle time, no public syslog; a public stream only for a port marked `stream-public`; a range set by the operator, a fixed list of refused ports, a bind test; a redirect only to `https://` on a proven name.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; no code exists. Found by a separate reviewer on 2026-11-20.

### SF-246: Images start as root with nothing added to contain them; the rule of `shm_size`. Medium

Requirements: HOST-049, HOST-050; R-319.

What it is: `PUID=0` runs the application as root; `no-new-privileges` is optional; the default capabilities stay. `shm_size` gives no right only while `ipc` stays refused.

Where: Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: A recipe or a variable with `PUID=0`. Effect: an application that runs as root.

Mitigation now: Section 15.8 and 15.9: `PUID` or `PGID` 0 is refused; `no-new-privileges:true` and four capabilities dropped, with exceptions by name; `shm_size` in the form of Section 4.5 with `ipc` refused.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; no code exists. Found by a separate reviewer on 2026-11-20.

### SF-249: The machine tests run images that are not trusted. Medium

Requirements: HOST-049, HOST-050; R-319.

What it is: The machine tests of task H37 start about 200 images of a different publisher.

Where: Sections 15 and 16 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: An image that a publisher lost control of. Effect: a foothold on the test machine and its networks.

Mitigation now: OD-HOST-53: the test machine is not on the network of Anima or his local network, its outbound traffic is recorded, and it is wiped after each run.

State: Open. The text is corrected on the branch `hosted/stage3-rulings`; no code exists. Found by a separate reviewer on 2026-11-20.

### SF-335: A fetch of an operational key during the removal of its device gives the value, and the removal does not name the key. Low

Requirements: R-147; K-E5 Section 2.1 ("After removal").

What it is: The fetch checked the consumer row of the device with `EXISTS` and did not lock it. A removal of the device that ran during the fetch deleted the row before the fetch recorded it, so the list of the keys that the server had did not name the key, and the fetch still gave the value.

Where: `crates/hub/src/fleet/credentials/operational/store.rs` (`fetchable`), `operational/store/consumers.rs` (`mark_fetched`, `delete_of_device`).

Effect, and who can cause it: A device that fetches a key for the first time while the operator removes it. Effect: the server holds the key, and the removal does not tell the operator to revoke it at the provider. The audit entry of the fetch exists.

Mitigation now: `fetchable` holds the consumer rows of the device shared (`FOR SHARE OF k, c`), so the removal waits for the fetch to commit and then names the key.

State: Open. The correction is built on the branch `engine/e0-6-security-review`; no test makes the race. Found by the security review of the vault (E0-6 T4, ENG-011), a separate reviewer, on 2026-11-21. The review accepts the vault: no finding blocks it.

### SF-338: `anima-daemon uninstall` keeps the key cache when the delete of the token fails. Low

Requirements: R-147; K-E5 Section 2.1.

What it is: `uninstall` deleted the token first and stopped at its error, so the key cache stayed. On macOS a delete in the Keychain can wait for the person (R-322).

Where: `crates/daemon/src/main.rs` (`uninstall`).

Effect, and who can cause it: A failed or waiting delete of the token during `anima-daemon uninstall`. Effect: `anima-daemon key read` gives the values for up to 7 days, and no daemon runs to delete them.

Mitigation now: `uninstall` deletes the key cache first, and also when the delete of the token fails.

State: Open. The correction is built on the branch `engine/e0-6-security-review`. Found by the security review of the vault (E0-6 T4, ENG-011), a separate reviewer, on 2026-11-21. The review accepts the vault: no finding blocks it.

### SF-336: `anima-daemon key read` can give a dropped version while a save or a delete in the Keychain waits for the person. Low

Requirements: R-147; K-E5 Section 2.1.

What it is: The daemon drops a revoked or replaced version in memory, but the stored record stays until a save or a delete in the Keychain succeeds. `key read` is a different process and reads the stored record.

Where: `crates/daemon/src/keys/keeper.rs` (`follow`, `save`, `forget`), `crates/daemon/src/keys.rs` (`key read`).

Effect, and who can cause it: On macOS, before the person allows the Keychain access, the hub revokes or rotates a key. Effect: a workload that runs `anima-daemon key read` gets the old value. The 7-day rule ends it. Linux is not affected.

Mitigation now: none apart from the 7-day rule. The live check HT-035 covers the Keychain.

State: Open. Found by the security review of the vault (E0-6 T4, ENG-011), a separate reviewer, on 2026-11-21. The review accepts the vault: no finding blocks it.

### SF-334: An API key can read a vault key offer and can replace or delete a sealed record. Medium

Requirements: VLT-001, VLT-002; K-E5 Section 3.

What it is: `offerVaultKey`, `vaultKeyOffer`, `storeSealedRecord` and `deleteSealedRecord` take each signed-in token. Only `recordReveal` asks for a person (a login or a browser token, and no declared AI agent).

Where: `crates/hub/src/engine/sealed_records/graphql.rs`; `crates/hub/src/fleet/access/guard/refused.rs` (`API_KEY_REFUSED_ROOTS`).

Effect, and who can cause it: A holder of an API key, also a key made for an AI agent. Effect: it can read an offer and so stop the addition of a client (the bytes stay sealed), or replace or delete the one sealed copy of a record on the hub.

Mitigation now: each change writes an audit entry that names the key.

State: Open. The correction (a person only, on the four fields) waits until `recordReveal` is on `dev`, because it changes the same file. Found by the security review of the vault (E0-6 T4, ENG-011), a separate reviewer, on 2026-11-21. The review accepts the vault: no finding blocks it.

### SF-337: A reveal with a valid new code passes for a login token that was deleted during the request. Low

Requirements: VLT-005; K-E5 Section 3.

What it is: The check of the second factor reads no row for a deleted token, and then records the code on no row and passes.

Where: `crates/hub/src/fleet/access/recheck.rs`, `access/store/tokens.rs` (`lock_token_totp`).

Effect, and who can cause it: A sign-out of the login while its reveal runs. Effect: the reveal passes, but only with a valid new TOTP code.

Mitigation now: the reveal needs the code.

State: Open. Found by the security review of the vault (E0-6 T4, ENG-011), a separate reviewer, on 2026-11-21. The review accepts the vault: no finding blocks it.

### SF-333: A login token with the declaration of an AI agent can change and grant operational keys. Low

Requirements: R-147; K-E5 Section 2.2.

What it is: The changes of the operational keys refuse an API key but not a request that declares an AI agent. `recordReveal` refuses such a request.

Where: `crates/hub/src/fleet/credentials/graphql.rs`; `crates/hub/src/fleet/access/guard.rs` (`operator_only`).

Effect, and who can cause it: An AI agent that holds the login token of the operator and declares itself. Effect: it can grant a key to a server. The declaration is voluntary, so this is a second defence only; the contract does not ask for it.

Mitigation now: a grant writes an audit entry that names the agent.

State: Open. Found by the security review of the vault (E0-6 T4, ENG-011), a separate reviewer, on 2026-11-21. The review accepts the vault: no finding blocks it.
### The read of the proposed exception for Arcane (R-247), 2026-11-19

A separate reviewer read the first form of the proposed text "Excepted entries" (Section 10.1 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), as it was at commit `2cf0d35c`) against contract K10 version 0.4, the rulings R-226 to R-238, R-246 and R-247, and Section 4.18 of [extensions-plan.md](plans/extensions-plan.md). The reviewer did not read the proposal, which holds the view of the writer. The reviewer ran no container and no Arcane: each point about the behaviour of Arcane or of Docker is marked "not verified".

The last line of the reviewer: "The text gives more than R-247: any Compose file of the hub's choice (command, entrypoint, environment, configs, a second service, a prepared volume) that names the listed image gets the socket, so a person who controls the hub, and each program of the user of the daemon, becomes the administrator directly with no Arcane; it also lets the port be published to the network, and keeps the program startable after the setting is withdrawn."

Twelve findings are changes of the text (SF-339 to SF-350); the second form of the text (version 7 of the proposal) has each change, and no reviewer has read the second form. Three findings need the operator (SF-351 to SF-353), and the reviewer gave a view on the open question OD-HOST-28: option B, and the same for `application_back` of such an entry. What the reviewer found sound: a list fixed in the program that the hub cannot write; a digest and no tag; the setting in the file that only the administrator can write, empty after the install; the refusal `not_at_machine`; the fixed target of the mount; and that on an engine of a user the exception gives the right of that user, not of the administrator.

### SF-339: The exception is tied to the image, and the hub still writes the file. High

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F1 of the reviewer.

- What it is: An `application_apply` with a file of the choice of the hub whose service has the listed digest gets the socket. With an `entrypoint` or `command` of its choice, a `configs` entry over a file of the image, an `environment` of its choice (a known key, authentication off, a different Docker host; names of variables not verified), a second service that shares the volume or the network, or one more mount over a folder of the image, "install Arcane" is "run anything as administrator". Who: a person who controls the hub, a login session, and each program of the user of the daemon (R-236). R-247 gives an entry of the tested catalogue, not the image of Arcane in any file.
- Change: An entry of the list is one whole Compose file by its SHA-256, the digest of each image, and a list of variables with the form of each value; a file with a different SHA-256 gets no exception; the file has one service, no `command`, `entrypoint`, `user`, `configs`, `tmpfs` or `labels`, and no mount apart from one volume and the socket.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-340: A prepared volume, or a later ordinary file on the same application. High

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F2 of the reviewer.

- What it is: An ordinary file is installed first under the same application with a volume of the name that the entry uses, and a database with an administrator of the attacker is written to it; then the excepted file is applied. Or, after the program runs, an ordinary file on the same application mounts the volume and reads or changes keys and users. Who: as SF-339.
- Change: An excepted entry is installed only as the first apply of an application with no volume, no `binds/` and no kept version; such an application takes no other file; a machine has at most one application for each entry.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-341: An account with a known password at the first start, on a port that each local user reaches. High (not verified)

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F3 of the reviewer.

- What it is: The port is on `127.0.0.1`, which each user and program of the machine can open. If the program starts with a default administrator and a known password (ARC-005 marks the switch-off as not verified), any local user, and the user of the daemon who started the install, signs in first and is the administrator of the machine. No hub is needed.
- Change: An entry is in the list only when the test by hand (task AR0) shows that its fixed file leaves no account with a known password and no open first-run page at any time after the start; the applications program makes each secret of the entry at the machine, at random, and the hub does not send it and cannot read it.

State: Open, narrowed. R-371 (2026-11-22) withdraws the exception, so this is no longer a way to the administrator of the machine. What stays applies to each ordinary entry of the catalogue: the default account of an ordinary entry gives that application, not the machine. The severity above is that of the excepted entry and is not rated again for an ordinary one. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-342: "Open to the network" would publish the administrator of the machine. High

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F4 of the reviewer.

- What it is: With the setting on for a different application, "each other rule applies with no change" lets the port of the excepted program be published on each address. ARC-003 says `127.0.0.1`.
- Change: The port of an excepted entry is always on `127.0.0.1`; "Open to the network" does not apply to it.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-343: The setting withdrawn or the list changed, and the program can be started again. Medium

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F5 of the reviewer.

- What it is: The text refuses only the mount at an apply. After the administrator removes the name, `container_action` with `start` or `restart`, which an API key may ask for, still starts the container with the socket.
- Change: When the setting does not name the entry, or the list of today does not hold the file and digest of the running version, the applications program refuses `application_apply`, `application_back` and the `start` and `restart` of `container_action` for it, and asks the administrator at the machine if it stops the container; when the hub and device pair of Section 6.4.2 changes, the setting is empty again.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-344: `container_follow` on the excepted program. Medium

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F6 of the reviewer.

- What it is: A login at the hub, or a program of the user of the daemon, reads the log. If the program prints a first password, a token of an agent or a session link (not verified), that is a way to the administrator for a person who is not one.
- Change: `container_follow` refuses a container of an excepted entry; its log is read at the machine.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-345: The text does not say whom the exception makes administrator, nor which rules stop holding. Medium

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F7 of the reviewer.

- What it is: Not said, and true also after the other changes: on a system engine a program with the socket can write the settings file of Section 6.4.2 and replace the applications program, so "only the administrator of the machine can set them" is no longer true there; "Protected", "All containers", "The hub may delete volumes", the limits, the rule of adoption and the project label do not hold against it; it can get and start any image, also a new version of itself; `application_remove` does not remove what it started or changed; and on a system engine the user of the daemon can start it with no hub (R-236), so R-226 no longer limits a fault of the daemon on that machine.
- Change: The longer sentence of the screen, the longer sentence of Section 3, and a row for the setting in Section 6.4.2, as Section 10.1 of the proposal now has them.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-346: The source of the mount on an engine in a virtual machine. Medium (not verified)

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F8 of the reviewer.

- What it is: "The real path of the socket of the engine" is a path of the host. An engine in a virtual machine (Docker Desktop) resolves the source of a bind mount in its own machine: the path of the socket of the user may not mount, or may mount a different thing. A `read_only` mount of a socket stops no request on it.
- Change: The applications program writes the path that the administrator recorded for this purpose: on a system engine and a rootless engine the real path after each link is resolved, on an engine in a virtual machine the path in that machine; it refuses the mount when none is recorded; the text makes no claim for `read_only`.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-347: The list goes old, and the applications program is not updated through the hub. Medium

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F9 of the reviewer.

- What it is: A listed version with a known fault stays the only one that installs, on each machine, until the administrator installs a new applications program by hand. The text has no way to withdraw an entry.
- Change: A release can mark an entry as withdrawn, and the program then refuses it as SF-343 says; the settings screen shows the version and the date of each entry; the hub shows a machine whose list is older than the list that the hub knows and offers no install of the entry there.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-348: "One digest" does not say of what. Low

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F10 of the reviewer.

- What it is: An image has a digest of its index, which holds each architecture, and one for each architecture.
- Change: The list holds the digest of the image index, or one digest for each architecture; the reference is `repository@sha256:…` with the registry host and no tag, compared after the filling of variables and again in the final form; after the pull the program checks the identifier of the image.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-349: "Unless the owner named the entry" does not say who. Low

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F11 of the reviewer.

- What it is: The contract defines "the administrator of the machine"; "the owner" is a different word.
- Change: "The administrator of the machine, in the settings file of Section 6.4.2". The hub learns the state from the refusal only.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-350: The agent of Arcane is not the manager with a different image. Medium

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point F12 of the reviewer.

- What it is: The agent has no web port. Its manager address and token come from the hub, and whoever names the manager is the administrator of the machine with no login at all; the applications program can check only the form. Whoever is an administrator in the manager is the administrator of each machine with an agent. ARC-012 says: no agent before the review of task AR6.
- Change: The agent is a second entry with its own name in the setting, not in the list before the review of task AR6 has no open finding of severity high; its file publishes no port; the address of its manager has the form `127.0.0.1` with a port or an address of the network of Anima; the screen says who then controls the machine.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19. The second form of the text (version 7 of the proposal) has the change that this entry proposes.

### SF-351: With the entry named, a person who controls the hub is the administrator of the machine. High; needs the operator (OD-HOST-31)

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point N2 of the reviewer.

- What it is: R-247 told him that such a person "can install a program that is the administrator". It did not say that the hub is also the sign-in of that program (ARC-005, ARC-010), the tunnel to it (ARC-004), and the source of the manager address of an agent. So a hub that is taken over is root on those machines, where Section 3 of K10 until now gave it containers under `contained` only. No change of the text removes this while the hub is the sign-in.
- Change: None; a decision. Options and recommendation are in OD-HOST-31.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19.

### SF-352: On a system engine, the user of the daemon reaches the administrator through the entry. High; needs the operator (OD-HOST-32)

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point N3 of the reviewer.

- What it is: R-236 accepted that a program of the user of the daemon gets "what the rules of the machine permit". When he accepted it, no rule of the machine permitted the socket. With the setting on, a program of that user, or a fault of the daemon, can install the entry with no hub.
- Change: None; a decision. Options and recommendation are in OD-HOST-32.

State: Withdrawn (R-371, 2026-11-22): no entry of the catalogue may hold the socket of the engine, and no code of the exception exists. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19.

### SF-353: Each local user of the machine reaches the port of the program on `127.0.0.1`. Medium; needs the operator (OD-HOST-33)

Requirements: task H34; the proposed text "Excepted entries", first form (Section 10.1 of the proposal as it was at commit `2cf0d35c`). Point N4 of the reviewer.

- What it is: After SF-341 this is the login page only, but each fault of the program before a sign-in is then a way to the administrator for a local user.
- Change: None; a decision. Options and recommendation are in OD-HOST-33.

State: Open, narrowed. R-371 (2026-11-22) withdraws the exception, so this is no longer a way to the administrator of the machine. What stays applies to each ordinary entry of the catalogue: a fault before the sign-in of an ordinary entry gives that application, not the machine. The severity above is that of the excepted entry and is not rated again for an ordinary one. Before: The text is a proposal and no code exists. Found by the read of the proposed exception, 2026-11-19.

### SF-354: A connection that is open when its route is removed stays up. Medium

Requirements: HOST-046, HOST-050; Section 12 of hosted-applications-stage-2.md.

What it is: A removal refuses each new connection at once, because the door reads the route again for each connection. A TCP stream or a WebSocket that is already open is a task of its own. The proxy stops only the listener, not the connections that it started, and the door never checks the route of an open relay again. A UDP flow ends when its listener stops, at the next read of the table (each second, less often for a long table).

Where: `crates/route-proxy/src/streams/tcp.rs` (`copy_bidirectional`), `streams/listeners.rs` (`keep`), `serve/https.rs` (the upgrade relay), `crates/hub/src/work/routes/door.rs` (`connect`).

Effect, and who can cause it: A client that is connected when the person removes a route, for example because the route is abused. Effect: it keeps its connection until it is idle or closes.

Mitigation now: none in the code. A new connection is refused at once.

State: Open. It existed before Remove came back. Found on 2026-11-22 by the security review of the branch `hosted/routes-remove-signed-in`, a separate reviewer, which found no High.

### SF-355: A removed redirect keeps answering until the proxy reads its table again, or while it cannot. Low

Requirements: HOST-050.

What it is: The proxy answers a redirect from its own table and does not ask the hub. It reads the table each second, less often when the table is long, and 10 s after a read that failed. When a read fails, it keeps the old table, and with it the certificate of the removed name.

Where: `crates/route-proxy/src/serve/https.rs` (`redirect`), `crates/route-proxy/src/main.rs` and `serve.rs` (`refresh`).

Effect, and who can cause it: Nobody causes it. A removed redirect answers until the next read, or for as long as the hub cannot be read.

Mitigation now: a redirect goes only to the one fixed address that the person gave (SF-248).

State: Open. It existed before Remove came back. Found on 2026-11-22 by the same review.

## The security review of the daemon side of the drain (task L1-5, 2026-11-22)

A separate reviewer read commits `1440a9ddb` and `9038ff2a2` (branch `compute/l1-5-drain`) against the contract [model-work.md](../contracts/compute/model-work.md), Section 2 (`model_drain`) and Section 3, on 2026-11-22. The review found no High and no Medium. Task L1-10 of [compute-plan.md](plans/compute-plan.md) owns SF-366, SF-367 and SF-369.

### SF-366: Drains one after the other can starve other model work. Low

Requirements: task L1-5 of [compute-plan.md](plans/compute-plan.md); CAP-013.

Where: `crates/daemon/src/model/cycle.rs`, `crates/daemon/src/model/drain.rs`.

What it is: The drain runs inline in the claim loop. While it waits, the daemon claims no other item. When task L1-10 counts real requests, a hub that sends one 60-second drain after the other can keep the machine from other work.

Effect, and who can cause it: The hub, or an actor that can make `model_drain` items. Effect: the model work of the machine stops. Today the count is zero, so each drain ends at once.

The correction: In task L1-10, run the drain off the claim path, or refuse a new drain while one is in progress.

State: Open. Found by a separate reviewer on 2026-11-22 in commit `1440a9ddb`.

### SF-367: A long drain sends no report and can pass its lease. Low

Requirements: task L1-5 of [compute-plan.md](plans/compute-plan.md); CAP-013; K10 Section 7.

Where: `crates/daemon/src/model/drain.rs`.

What it is: The daemon sends no report during a drain. A drain of up to 60 seconds can pass a lease or a report deadline of K10.

Effect, and who can cause it: No attacker. Effect: the hub can end the item as lost while the drain still runs.

The correction: In task L1-10, report during the drain, or keep the drain shorter than the lease.

State: Open. Found by a separate reviewer on 2026-11-22 in commit `1440a9ddb`.

### SF-368: The tests of the drain did not check its limits. Note

Requirements: task L1-5 of [compute-plan.md](plans/compute-plan.md); CAP-013.

Where: `crates/daemon-core/src/model_work/tests/`, `crates/daemon/src/model/drain.rs`.

What it is: The first tests did not check the refusal of bad `seconds`, the drain with the switch off or the policy against work, the actor check, or the deadline of the I/O drain with requests left.

The correction: Tests `seconds_outside_1_to_60_or_not_an_integer_are_refused`, `a_drain_runs_with_the_switch_off_or_the_policy_against_work`, `an_agent_types_list_without_model_drain_refuses_an_agent_drain` and `a_drain_with_requests_left_ends_at_its_deadline_with_the_count` (paused tokio time). Built on the branch `compute/l1-5-drain`.

State: Open. Found by a separate reviewer on 2026-11-22 in commit `1440a9ddb`. Built; the entry stays Open until the operator closes it.

### SF-369: The count of requests in progress is always zero. Note

Requirements: task L1-5 of [compute-plan.md](plans/compute-plan.md); CAP-013.

Where: `crates/daemon/src/model/cycle.rs` (`TODO(L1-10)`).

What it is: The daemon sends no request to a server yet, so the drain counts zero and ends at once. That is safe now. When task L1-10 adds the model address, a zero count would end a drain while requests are still in progress.

The correction: Task L1-10 must bind the counter to the real requests in progress.

State: Open. Found by a separate reviewer on 2026-11-22 in commit `1440a9ddb`.

## The security reviews of the Git stage (task TC7, 2026-11-22 and 2026-11-23)

Separate reviewers read the Git engine of the runner (`crates/daemon/src/threads/git/`) in more than ten passes; [tc7-git-security-reviews.md](research/agent-threads/tc7-git-security-reviews.md) has each pass, each High and each Medium with its correction. No High is open. These Lows stay. The engine is not connected to the runner, the command or the page, so no person can reach them yet.

### SF-388: A push through Anima sends no large-file (LFS) contents. Low

Requirements: task TC7 of [agent-threads.md](proposals/agent-threads.md), Section 6.0.2; THR-050, THR-097.

Where: `crates/daemon/src/threads/git/push.rs`.

What it is: With Git LFS set for all repositories of the person, a snapshot and a commit of the runner hold pointers. A push through Anima sends the pointers and not the contents.

Effect, and who can cause it: No attacker. A person who pushes through Anima gets a branch on the remote whose large files are missing, with no word.

Mitigation now: None. The design record of the question to the remote plans a line that says so.

State: Open. Found by a separate reviewer on 2026-11-22 or 2026-11-23 in the branch `threads/git-copy-limit`; the record is [tc7-git-security-reviews.md](research/agent-threads/tc7-git-security-reviews.md).

### SF-386: Large-file (LFS) contents are outside the budget of a thread. Low

Requirements: task TC7 of [agent-threads.md](proposals/agent-threads.md), Section 6.0.2; THR-050, THR-097.

Where: `crates/daemon/src/threads/git/place/own.rs`.

What it is: The budget of the folder of a thread counts the objects of Git. The contents that Git LFS keeps beside them are not counted.

Effect, and who can cause it: An agent with LFS set for the person can fill the disk of the records with large files. The limit of the free disk (1 GiB kept free) still holds.

Mitigation now: The check of the free disk.

State: Open. Found by a separate reviewer on 2026-11-22 or 2026-11-23 in the branch `threads/git-copy-limit`; the record is [tc7-git-security-reviews.md](research/agent-threads/tc7-git-security-reviews.md).

### SF-389: The locks of the engine are in one process only. Low

Requirements: task TC7 of [agent-threads.md](proposals/agent-threads.md), Section 6.0.2; THR-050, THR-097.

Where: `crates/daemon/src/threads/git.rs`; also `worktree::make`, which does not hold the lock of the worktree.

What it is: The engine keeps its locks in memory. Two processes that run an engine on the same records (two daemons of one user) do not see the lock of the other.

Effect, and who can cause it: No attacker. Two daemons of one user at the same time can damage a checkpoint or refuse an action.

Mitigation now: One daemon for each user is the rule of the runner.

State: Open. Found by a separate reviewer on 2026-11-22 or 2026-11-23 in the branch `threads/git-copy-limit`; the record is [tc7-git-security-reviews.md](research/agent-threads/tc7-git-security-reviews.md).

### SF-390: The history of a repository inside a worktree is not saved. Low

Requirements: task TC7 of [agent-threads.md](proposals/agent-threads.md), Section 6.0.2; THR-050, THR-097.

Where: `crates/daemon/src/threads/git/checkpoint/staged.rs`, `checkpoint.rs`.

What it is: A removal saves the files of a repository that an agent made inside the worktree, as plain files. Its own commits (its Git folder) are not saved. A repository whose name is not text, or more than 512 of them, stops each snapshot until the person commits its removal.

Effect, and who can cause it: The agent of the thread. Effect: commits made only in such a repository are lost at the removal of the worktree; the files are kept.

Mitigation now: The files are saved, and the refusal names the way out.

State: Open. Found by a separate reviewer on 2026-11-22 or 2026-11-23 in the branch `threads/git-copy-limit`; the record is [tc7-git-security-reviews.md](research/agent-threads/tc7-git-security-reviews.md).

### SF-387: A planted entry in the large-file store of the person stops a removal with an error that names nothing. Low

Requirements: task TC7 of [agent-threads.md](proposals/agent-threads.md), Section 6.0.2; THR-050, THR-097.

Where: `crates/daemon/src/threads/git/place/own.rs`, `worktree/files.rs`.

What it is: A removal copies large-file contents into `.git/lfs/objects` of the person. A folder or a file that cannot be read at the name of a content makes the removal fail, and the error names no path. Also: two different files with the same content whose names differ only in the case of a letter are saved under one name on a disk that does not tell the case apart.

Effect, and who can cause it: A Full access agent, which can write the `.git` of the person. Effect: the removal of the worktree fails until the person removes the entry; no work is lost.

Mitigation now: No link is followed and a good content is never changed.

State: Open. Found by a separate reviewer on 2026-11-22 or 2026-11-23 in the branch `threads/git-copy-limit`; the record is [tc7-git-security-reviews.md](research/agent-threads/tc7-git-security-reviews.md).

### SF-385: Some failures of a snapshot or a removal name the wrong cause, or no file. Low

Requirements: task TC7 of [agent-threads.md](proposals/agent-threads.md), Section 6.0.2; THR-050, THR-097.

Where: `crates/daemon/src/threads/git/checkpoint/staged.rs`, `place/walk.rs`, `project/linked.rs`.

What it is: Seven cases that the last reviews left, each in [tc7-git-security-reviews.md](research/agent-threads/tc7-git-security-reviews.md), "Lows open after the twelfth review". Examples: a full disk of the records is said as a failure of a file of the worktree, with "delete or move it"; a folder that cannot be read is not removed by the runner; on Linux a network disk that answers "not supported" for a real file has that file staged as gone (not reproduced).

Effect, and who can cause it: The agent of the thread for most cases; the disk for the others. Effect: a checkpoint or a removal fails until the person acts, and the text does not always say what to do. No case was found that loses saved work.

Mitigation now: The words of the system are in each text.

Three more from the reviews of step W1 (branch `threads/git-wired`): the copy of the packs of a thread looks at only the first 16 names, so an agent can push its own pack out; a pack run that fails early can leave its folder in the worktree; a repository whose path has `:` cannot make a pack (the refusal says so).

State: Open. Found by separate reviewers on 2026-11-23 in the branch `threads/git-copy-limit` (commits `d44e975e4` to `13bd13b09`) and `threads/git-wired` (`188a196e0`).

## The hubs of the hosted pool (2026-11-23)

### SF-393: A hosted hub reaches the hubs of other accounts and the host of the pool. High

Requirements: R-030; R-129; P3-003.

What it is: The hubs of the pool start with no `ANIMA_PROBE_DENY`; their log says "ANIMA_PROBE_DENY is empty". The address policy of the hub (`AddressPolicy`) then permits each private range. On `pool-hil-1`, the hub containers are on the Incus bridge `incusbr0`: 10.130.6.0/24 and fd42:4b84:1ad:7923::/64, with the host at 10.130.6.1. A variable set in the unit of the hub does not help: `anima-local-hub` starts the hub with an empty environment of its own (`members::hosted`) and did not pass `ANIMA_PROBE_DENY`.

Where: `crates/anima-local-hub/src/members.rs` (`hosted`), `crates/anima-local-hub/src/arguments.rs`; `crates/hub/src/fleet/targets.rs` (`AddressPolicy`); the unit `deploy/hub-image/anima-hub.service` of the repository of the cloud service.

Effect, and who can cause it: Each signed-in account of a hosted hub, a person or an agent with its login token. Effect: a session tunnel gives raw TCP from the hub to the hubs of other accounts and to the host (its SSH, DNS and HTTPS on the bridge); a check, a webhook, a source or the target of a route sends requests there. Through the DNS of the bridge, a check learns the names and the addresses of the hubs of other accounts. The HTTP of each hub listens on its loopback only, so a hub does not reach the API of another hub, and the other hubs still ask for their own sign-in. Not tried on the live server.

Severity: High. There is no wall between the accounts on the bridge, and R-030 names this case.

The fix to make: Two parts, both needed.
- Public repository, branch `hosted/local-hub-probe-deny`: `anima-local-hub run --probe-deny <networks>` passes the list to the hub as `ANIMA_PROBE_DENY`, and it refuses a blank list. A separate reviewer read it and found no finding of High or above.
- Repository of the cloud service, pull request `probe-deny` (TheArctesian/anima-cloud#5): the script `probe-deny.sh` reads the networks of the bridge at each start and adds the addresses of the host from the profile key `environment.ANIMA_HOST_ADDRESSES`. The unit passes them with `--probe-deny`.
- Existing hubs keep the unit and the programs of their image, so each one gets the new programs, the script and the unit, and a restart of the instance.

- The server, in the same pull request (`deploy/bridge-wall/`): a program in the hub container that is not the hub (a Docker application of the account, `guacd`, the link) does not use the address policy. Port isolation on the network device of each hub stops traffic between containers. A table of nftables on the host takes only DNS, DHCP, DHCPv6 and ICMPv6 from the bridge. No hub runs Docker on 2026-11-23, so this part is not a live risk yet. The operator approves both parts in one deploy.
- After the deploy, branch `hosted/hosted-hub-needs-probe-deny`: a hosted hub refuses to start with no networks to refuse (Low of the review of 2026-11-23). It merges only after the new unit is on each hub.

A note from the review, not a change: a network written in the IPv6 form of an IPv4 address (`::ffff:10.130.6.0/120`) in `ANIMA_PROBE_DENY` does not refuse the IPv4 address. `AddressPolicy::permits` makes the target canonical but not the networks of the list. `probe-deny.sh` writes IPv4 networks in their IPv4 form. Write them so by hand too.

The deploy (2026-11-23, by the orchestrating session with the approval of the operator, relayed): both hubs of `pool-hil-1` have the deny list and pass the checks of the deploy steps. One fault was found and corrected at the deploy. `probe-deny.sh` passed the route of the DHCP gateway, `10.130.6.1` with no prefix (`ip -o -4 route show dev eth0 scope link` lists it). The hub refused the whole list ("invalid configuration"), so the first hub was down about 2 minutes. Corrected on the server and in the repository of the cloud service: a bare address gets /32 or /128 (branch `probe-deny-bare-address`, `b524aa0`). The script now also names an entry that is not a network and stops, and a test runs it with the answers of `ip` on `pool-hil-1` (branch `probe-deny-checked`, `945111c`). Neither branch is merged; the operator decides.

Mitigation now: the deny list of the hub on each hub of `pool-hil-1` since 2026-11-23. The ruling of the operator on 2026-11-23, relayed: "B: full fix only". There is no interim block on the server, by his choice; nothing on the server changes until the full fix is ready and he approves the deploy.

State: Open. Found by the orchestrating session on 2026-11-23 from the start warning of the hubs; confirmed from the code on 2026-11-23.

## The security review of model routing and load checks (2026-11-29)

### SF-396: Router control calls depend on previous listener checks

This finding applies to RTC-005 and the router carried by L1-20 of [compute-plan.md](plans/compute-plan.md).
The client is in `crates/daemon/src/model/load/router.rs`. The selection of ready routers is in
`crates/daemon/src/model/load.rs`, and periodic listener checks are in `crates/daemon/src/model/supervise.rs`.

The client follows redirects, reads status and metrics response bodies without a byte cap, and does not recheck
the listener's owner immediately before a control call. If a response comes from an unexpected listener, the
client can exceed its intended network or memory bounds.

The client starts on loopback, disables proxies, and has connection and request timeouts. The daemon selects
only a ready `llama_server` router and checks its listener in the supervisor. The separate validation probe checks
the listener before it sends the request, refuses redirects, and limits the response body
(`crates/daemon/src/model/load/measure.rs` and `crates/daemon/src/model/load/probe.rs`).

The shared status decoder in `crates/daemon-core/src/model_work/router.rs` can omit a malformed model entry
from a well-formed list. Load cleanup in `crates/daemon/src/model/load/steps.rs` can then read that copy as
absent. The FIT-024 repair's evidence covers valid responses from the current router protocol. The wider
transport review also needs strict status decoding before it uses absence as evidence that a reservation
can be released.

The review identified redirect refusal, a response byte cap, a listener ownership check before a control
call, and strict status decoding as follow-up before the sandbox and L1-11 model-address work build on
this transport.

State: Open. Found by separate review of the L1-20 and L1-8 integration on 2026-11-29.

### SF-395: The pull and the load check use different case rules for file names

This finding applies to SEC-C-008 and L1-8 of [compute-plan.md](plans/compute-plan.md). The pull allowlist in
`crates/daemon-core/src/model_work/files.rs` compares name spelling without regard to ASCII case. The load check
in `crates/daemon/src/model/load/files.rs` recognizes the checked JSON and template names by case-sensitive
comparison. A future runtime that treats the names without regard to case could read content that missed its
corresponding check.

The current load path selects only the `llama_server` router with GGUF copies
(`crates/daemon/src/model/load.rs` and `crates/daemon/src/model/load/steps.rs`). The load check bounds reads of the
files it recognizes. The review identified consistent file name checks as follow-up before routing copies to
other runtimes.

State: Open. Found by separate review of the L1-8 integration on 2026-11-29.

## The security review of the relay path of a paid hosted hub (task HM-T44, 2026-12-03)

Scope: [hosted-mode.md](proposals/hosted-mode.md) Section 6.13.2 and HMD-075 to HMD-087 (R-454). Read from the
code at `dev` `f80a9db3f` and from the two pinned modules of `link/go.mod`: `tailscale.com`
`v1.105.0-pre.0.20261013225543-fb79793d99f5` (the programs `derper`, `derpserver`, `derphttp`) and
`github.com/tailscale/tailcat` `e00cdde6ff78`. Three tries ran on one computer, on loopback, with the test relay of
that module; their code is not in the repository. No live host was read or changed. The relay of the pool is not
deployed (tasks T40 to T44 of the private pool service), so each "Mitigation now" is about the code.

| Question of task HM-T44 | Answer |
| --- | --- |
| 1. What does a relay see? | **No finding** for the content of the traffic. It sees metadata (below). One gap of the log: SF-399. |
| 2. Does the relay admit only known keys? | No. SF-401. |
| 3. Which limits for each client does `derper` have at the pinned version? | A limit of the bytes that each connection sends. No limit of the connections of one client. SF-398. |
| 4. What can a hub that floods do? | It can use the capacity of the relay nodes and of the uplink of the pool host. SF-397. |
| Found with these: two nodes of one relay (HMD-077). | SF-400. |

### Question 1: what a relay sees (no finding for the content)

Evidence: `derpserver` sends a frame on to its destination by the public key in the frame
(`derpserver.go`, `handleFrameSendPacket`) and does not decode the content. The content is WireGuard traffic with
the pre-shared key of the hub (`link/tunnel/hub.go`, `HubConfig.PresharedKey`) or a path message that the two ends
seal. The relay does not get the hub address, the pre-shared key or an invite: a device that joins sends its invite
data inside the tunnel.

A relay sees: the public key of the hub and of each device; the second public key that each client uses to find a
direct path (Tailcat sends its first announce as a plain relay packet, `disco.go` of Tailcat; it holds public keys
only); the source IP address and port of each; the time of each connection and its end; the number and the size of
the packets; which key sends to which key; and the version and application name that the client gives. Section 6.13.2
names the same list but for the second key and the pairs of keys. One relay sees this for each hub that uses it.

### SF-401: The relay of a paid hosted hub admits each client, and a relay that verifies keys refuses the hub itself. Medium

Requirements: HMD-075; the open decision HM-D30.

What it is: With no `-verify-client-url`, `derper` admits each client (`derpserver.go`, `verifyClient`). A person on the
internet can connect two clients of their own and move their own traffic through the relay of the pool, or send
packets to each key that is connected. With `-verify-client-url`, `-verify-client-url-fail-open` is **true by
default** (`cmd/derper/derper.go`), so a controller that does not answer lets each client in. The check runs one time,
at the connection, with the key and the source address. It does not end an open connection when a device is revoked.

The link of today does not pass a relay that verifies:

- At each start the hub sends a message to itself through its relay with a **new random key**
  (`link/tunnel/hub.go`, `checkRelay`). A relay that admits only the keys of the hubs refuses it, and the link does
  not start (`ErrRelay`). A try with a test relay that admitted only the key of the hub saw two keys ask, the key of
  the hub and a second one, and the start of the hub gave `ErrRelay`.
- A device that joins connects first with the temporary key of its invite (`link/devicelink/join.go`), which only the
  hub knows (`link/hublink/enrol.go`, `admitted`).
- A device that renews its key (LNK-005) gives the next key to the hub and then connects with it. A list that the
  relay uses must follow in seconds.
- The keys of the devices are only on the hubs (`devices.json`). The pool service has none.

Where: `link/tunnel/hub.go`, `link/devicelink/join.go`, `link/hublink/enrol.go`; `cmd/derper/derper.go` and
`derp/derpserver/derpserver.go` of the pinned module.

Effect, and who can cause it: Each person who knows the name of a node. The name is not a secret: it is in the address
of each hub, and the log of a certificate authority shows it. Effect: use of the capacity of the pool host and of
its uplink, and packets that no one asked for, to hubs and devices. No session can open: the hub admits only its
permitted keys (LNK-002).

Mitigation now: None, no relay is deployed. LNK-002 keeps each hub closed.

Recommendation of HM-T44 for HM-D30 (the operator decided otherwise, R-671): do not turn the verification on for the
first move. Start the relay
open, with the limits of SF-398 and the monitoring of HMD-085. Verification needs first: (1) the hub
gives the permitted keys, the keys of its open invites and the key of its start check to the relay controller; (2)
the start check uses a key that follows from the key of the hub, so that the controller can know it; (3) a renewed key
reaches the controller before the device connects with it. This sends the public keys of devices from the hub to the
pool service, which is a new flow of data: it needs its own requirement and a ruling (CON-001). When it is built, set
`-verify-client-url-fail-open=false`, and monitor the controller, because with it a controller that does not answer
stops each new connection, also the start of a hub.

Decision (R-671, 2026-12-03): the relay checks keys, admits none when the controller does not answer, and no hub uses
it before the check works. What will fix this finding: HMD-093 to HMD-096 of
[hosted-mode.md](proposals/hosted-mode.md) Section 6.13.6 (approved, HM-D39) and tasks HM-T59 to HM-T64. The limits
for each source address (SF-398) are part of it.

Built so far (HM-T59, 2026-12-03): the start check uses a key that follows from the private key of the hub (HMD-095), so a controller can know it. The other parts are open.

State: Open until the check is built and passes on the pool host. Found by the review of task HM-T44 (2026-12-03).

### SF-398: `derper` at the pinned version has no limit of connections for each client. Medium

Requirements: HMD-085.

What it is: The flags of `cmd/derper/derper.go` at the pinned version:

- `-accept-connection-limit` and `-accept-connection-burst` are **one** limit for the whole listener, only with TLS
  (`newRateLimitedListener`). A client that opens many connections uses all of it, so that hubs that connect again are
  refused.
- `-rate-config FILE` takes `PerClientRateLimitBytesPerSec` and `PerClientRateBurstBytes` (the burst is at least
  64 KiB and 32 bytes). It limits the bytes that **each connection sends** into the relay
  (`derpserver.go`, `setRateLimit`). There is one budget for each connection, not for each key or address. Peers of a
  mesh are exempt. Its help text says that it is experimental. `derper` reads the file again on SIGHUP. No flag limits
  what a client receives.
- Each destination has a queue of 32 packets, the oldest are dropped; `-tcp-write-timeout` (2 s) drops a slow client.
- No flag limits the number of connections of one client or of one source address.

Where: `cmd/derper/derper.go` and `derp/derpserver/derpserver.go` of the pinned module.

Effect, and who can cause it: Each client of the relay. HMD-085 asks for a limit of connections and of bytes for each
client. `derper` gives the bytes for each connection, and no limit of connections. A client with many keys gets a new
byte budget for each one.

Mitigation now: None, no relay is deployed.

Recommendation for the pool service: set `-rate-config`; limit the TCP connections from one source address with the
host firewall (permit several, because devices behind one NAT share an address); keep `-accept-connection-limit` high,
as a guard of the host only; count the connections and bytes of each node (HMD-085).

State: Open. Found by the review of task HM-T44 (2026-12-03).

### SF-397: One hub or one client can use the capacity of both relay nodes and of the pool host. Medium

Requirements: HMD-085; Section 6.13.2, the failure case "A hub sends a flood".

What it is: The relay has no rule for who may send to whom: it sends to each connected key. A client can send as fast
as its TCP connection permits. Without `-rate-config` there is no limit. With it, the limit is for each connection, so
that a broken or hostile hub that opens many connections with many keys gets many times the limit. Both nodes run on
the pool host (HM-D23), so the traffic of the relay uses the processor and the uplink that the hubs use, and relayed
traffic from a hub to a device outside leaves the host on that uplink. A slow receiver does not block the sender: the
queue of the destination drops packets. A hub can also send packets to the key of a different hub if it knows the key;
that hub drops them (LNK-002), so no data passes.

Where: `derp/derpserver/derpserver.go` of the pinned module.

Effect, and who can cause it: An account that controls a hub, or each client of the relay (SF-401). Effect:
the relayed paths of the other hubs get slow or stop, and the uplink of the host fills. Direct paths are not affected
in the relay.

Mitigation now: None, no relay is deployed. A measurement of 4 to 9 Mbit/s on a relayed path at 40 ms
([spike-link.md](plans/one-click/spike-link.md) Section 8, item 9) is not a limit.

Recommendation: the byte limit **and** the connection limit for each source address of SF-398 (without the
second, the first limits no attacker); an alarm on the connections and bytes of each node (HMD-085); a way for the
pool service to stop the hub of one account.

State: Open. Found by the review of task HM-T44 (2026-12-03).

### SF-400: Two relay nodes that are not meshed split a hub from its device. Medium

Requirements: HMD-077, HMD-078; HM-D22, HM-D23; the open decision HM-D31.

What it is: A client of the relay tries the nodes of a region in their order and takes the first that accepts a TCP
connection (`derp/derphttp/derphttp_client.go`, `dialRegion`). A `derper` sends only to clients that are connected to
it, unless the nodes are a mesh (`-mesh-with` with `-mesh-psk-file`; `cmd/derper/mesh.go`). A hub and a device can be
on different nodes: one node fails for one side only, or a node comes back and the hub keeps its connection to the
second. Upstream says that nodes of one region need to be meshed and monitored (`cmd/derper/README.md`). A try on
loopback with two test relays: a client on the first sent to a client on the second. Not meshed, nothing arrived in
3 s. Meshed, it arrived.

A second limit of the same client: it takes the next node only when the TCP connection fails. A node that accepts TCP
and then does not answer as a relay (a program that hangs, a certificate that expired) is **not** skipped. A try on
loopback with a first node that closed each connection and a good second node: the hub link did not start
(`ErrRelay`).

A mesh needs a shared mesh key. A client that has it passes the verification and the byte limit, and learns each
connection of the node (`derpserver.go`, `verifyClient` and the watch of connections).

Where: `derp/derphttp/derphttp_client.go`, `derp/derpserver/derpserver.go`, `cmd/derper/mesh.go` of the pinned module.

Effect, and who can cause it: Availability: relayed devices lose their hub while the two sides are on different
nodes, also when HMD-077 is built. Whoever reads the mesh key sees all metadata of the relay and sends past the limits.

Mitigation now: None, no relay is deployed. Task HM-T45 gives the link its list of nodes; it cannot mesh them.

Recommendation for the pool service: mesh the two nodes (the mesh key readable only by `derper`); monitor each node
as a relay (a DERP probe, not only HTTPS); take a node out of its DNS name when it accepts TCP but does not relay.
HM-D31 stays open: the try ran on one computer, not on the pool host.

State: Open. Found by the review of task HM-T44 (2026-12-03).

### SF-399: The pinned `derper` writes no log of connection events. Low

Requirements: HMD-084 (a log of connection events: time, node key, client address and port, bytes, reason of the
end; kept 30 days).

What it is: `derper` writes a line only when a connection ends with an error, with the remote address and the error
(`derpserver.go`, `Accept`). A connection and a normal end write nothing. No flag gives such a log. The debug page
`/debug/clients/` gives the key, the address, the connected time and the bytes, for a connection that is open only
(`derp/derpserver/debugclients.go`). The controller of `-verify-client-url` sees the key and the address at the
connection, not the bytes or the end.

Where: `derp/derpserver/` of the pinned module.

Effect, and who can cause it: An abuse report or an incident cannot be answered from the relay, and `derper` alone
does not meet HMD-084.

Mitigation now: None, no relay is deployed.

Recommendation for the pool service: write the log from a reader of the debug page, or from a small change of
`derper`, and say in the retention list what it holds.

State: Open. Found by the review of task HM-T44 (2026-12-03).

### For the pool service: three facts for the deployment

These are notes for tasks T40 to T44 of the private pool service. They are not findings.

- A hub reaches a relay on its own host through the bridge of the hubs. A host firewall that permits only DNS, DHCP
  and ICMPv6 from the bridge (the fix of SF-393) would stop it, if that wall is deployed (not verified). Permit the TCP
  ports of the relay and UDP 3478 from the bridge.
- Two nodes on one host need two pairs of address and port. `derper` gets its own certificate only on port 443; another
  port needs `-certmode manual`. Each node serves STUN on UDP 3478 by default; one of them needs `-stun=false` on a
  shared address.
- Upstream says that a DERP server should not share an IP address with a second one (`cmd/derper/README.md`).

## The security review of the terminal in a running container (task H12, HOST-024, 2026-12-04)

Scope: HOST-024 of [hosted-applications-plan.md](plans/hosted-applications-plan.md); Section 6.3 of the design
specification (RA-001 to RA-041); Section 4 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md)
(the applications program, its socket and its settings); Sections 6.4 and 7 of contract K10
([work-route.md](../contracts/work-route.md)); MCP-004 and MCP-006 of [cli-mcp-plan.md](plans/cli-mcp-plan.md); LOG-007.
Read from the code at `dev` `14aaa91e0`: the terminal tunnel of the hub (`crates/hub/src/fleet/sessions/`), the guard of
the hub (`crates/hub/src/fleet/access/`), the `anima` session command (`crates/anima-cli/src/sessions/`), the applications
program (`crates/anima-applications/`) and the terminal of the client (`apps/client/src/lib/sessions/screen/`). Nothing
is built for HOST-024: the applications program refuses the kind `container_exec` today
(`crates/anima-applications/src/tests/requests.rs:75`). No machine was read or changed. Each "Mitigation now" is about
the code and the text.

HOST-024 says that the terminal is "a session of the hub, with the same access rules and the same record as an SSH
session". This review finds that the rules of the SSH session are not sufficient for a container: the path to the
container does not exist (SF-402), and a shell in a container can be more than the container (SF-407,
SF-408). The build waits until each finding below is corrected in the text, or the operator rules on it.

| Subject of the task | Finding |
| --- | --- |
| Who may open a session, and how | SF-407, SF-412, SF-405 |
| Command injection | SF-402, SF-409 |
| Escape from the container | SF-408 |
| The user and the TTY in the container | SF-409, SF-410 |
| Scroll-back that can hold secrets (LOG-007) | SF-411 |
| API keys and MCP (MCP-004, MCP-006) | SF-412 |
| Idle limits and audit | SF-413, SF-414 |
| Rate limits | SF-403 |
| The WebSocket and the relay path | SF-404, SF-406 |
| Hosted mode | SF-405 |

### SF-402: No path carries a terminal to a container and keeps the rules of K10. High

Requirements: HOST-024; K10 Sections 6.4.1, 6.4.3 and 6.4.13; K4 Section 8; CON-001.

What it is: The two paths that exist each break a rule.

- The SSH path of the hub (K4 Section 8, `terminal/opening.rs`, `terminal/shell.rs`): the hub signs in with SSH and
  could run `docker exec` as the command. The SSH user then needs the right to use Docker, which is the right of the
  administrator of the machine. K10 Section 6.4.13 says that a raw Docker interface through the hub is "Never". The
  path also goes around the applications program, so the rules of Section 6.4.3 (which containers a type reaches,
  "Protected", "All containers") do not apply. The command is a text that a shell of the device reads, so each value
  in it (a container name, a shell, a user) is a place for command injection.
- The work route (K10 Section 7): an item reports each 15 seconds and sends its log in parts of at most 64 KiB. The
  hub sends nothing into a running item but `stop`. A container item cannot carry keystrokes.

Where: `crates/hub/src/fleet/sessions/terminal/`; `contracts/work-route.md` Sections 6.4.13 and 7;
`contracts/tunnel.md` Section 8.

Effect, and who can cause it: No attacker now. The risk is in the build: a builder who takes the SSH path gives the
hub the Docker right of the machine and loses each rule of the applications program.

Mitigation now: Nothing is built. The applications program refuses `container_exec`.

Needs before the build: a ruling on the path (decision D1 below). The recommended path: a new stream from the hub to
the daemon on the link, and from the daemon to the applications program on its socket, which starts `docker exec`
with a list of arguments. That is new text in K4 (a new tunnel or a new protocol of the terminal tunnel) and in K10
(a new request on the socket, Section 6.4.1, and a new setting, Section 6.4.2). Both need a ruling (CON-001). The text
must also say that the SSH path is never used for a container terminal.

State: Open: closed by text (read of 2026-12-10); code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-407: A terminal request on the socket of the applications program gives each program of the daemon user a shell in each container that it reaches. High

Requirements: K10 Sections 6.4.1 and 6.4.2; R-226, R-236, R-246; task W7.

What it is: Each program that runs as the user of the daemon can send a request on the socket of the applications
program with no hub, and it gets what the settings of the machine permit (R-236). Today the requests are a fixed list
of actions. A terminal request is a general command in each container that Section 6.4.3 reaches. On a machine with a
system engine the daemon has no Docker right by design (R-226); a terminal request gives a program of that user a
shell as the user of the container, often root, and through SF-408 the administrator of the machine. The agent
threads run as the user of the daemon (the holder is `anima-daemon holder`), so an agent thread on the machine can
open such a shell with no hub and no actor rule.

Where: `contracts/work-route.md` Sections 6.4.1 and 6.4.2; the requests of `crates/anima-applications/src/request.rs`.

Effect, and who can cause it: Each program of the user of the daemon on that machine, also an agent thread and a
fault of the daemon that the hub can reach. Effect: a shell in each reached container.

Mitigation now: Nothing is built. "Manage applications" is off after the install.

Needs before the build: (1) a new setting at the machine, "Container terminal", off after the install, that only the
administrator sets (Section 6.4.2), with its own list of containers, or "All reached containers"; (2) a ruling on
whether the terminal waits for the key of the device (task W7), so that the applications program accepts a terminal
request only with a signature of the hub or of the operator (decision D2); (3) on an engine of a user, the text of
R-246 on the screen of the setting.

State: Open: closed by text (read of 2026-12-10); code still to prove; residual SF-482. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-408: A shell in some containers is a shell on the machine as its administrator. High

Requirements: K10 Sections 6.4.3 and 6.4.4 (profile `contained`); R-211, R-227, R-228.

What it is: The profile `contained` refuses a file from the hub that is privileged, mounts the socket of the engine,
shares a namespace of the host or adds capabilities. Adopted projects (R-211) and the setting "All containers" (R-227)
reach containers that no file from the hub made, and the profile does not apply to them. A shell in a container that
is privileged, that mounts the socket of the engine or a folder of the host that can be written, that shares the
process or network namespace of the host, or that has `CAP_SYS_ADMIN`, can control the machine. Also,
`docker exec --privileged` gives each capability to the process of the exec, also in a container of the profile
`contained`.

Where: `contracts/work-route.md` Sections 6.4.3 and 6.4.4.

Effect, and who can cause it: The person or program that opens the terminal (SF-407, SF-412). Effect:
control of the machine, out of the container.

Mitigation now: Nothing is built.

Needs before the build: the applications program never gives `--privileged`, `--user` from a request or `--env`
(SF-409). At each open it reads the container and refuses one that a file from the hub could not have under
`contained`, unless the administrator named that container in the setting of SF-407. The screen says why it
refused.

State: Open: closed by text (second re-read, 2026-12-10): K10 Section 6.4.14 now requires the masked and read-only paths, and the lists are the same as `inspection.rs` at `54a5298c5`. The volume row can be checked only with a call that the text does not list (SF-490, Medium). Code still to prove. The re-read of the corrections (2026-12-10) found that the list of K10 Section 6.4.14 let a container with `systempaths=unconfined` pass (SF-489); the list now requires the masked and read-only paths, and a re-read of that one correction comes before the build. Code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-409: The text does not say which user, which command and which values of the request reach `docker exec`. Medium

Requirements: HOST-024; GW-013; K10 Section 6.4.1.

What it is: The SSH terminal takes only the size of the PTY from the client; the hub sets the terminal type, the
command and the environment (GW-013, `terminal/shell.rs`). HOST-024 gives no such rule. `docker exec` runs as the
`USER` of the image when no `--user` is given, and that is often root. With no user namespace on the engine, root in
the container is root for each folder of the host that the container mounts. A value of the request that reaches an
argument (a user, a command, a working folder, a variable) changes what runs. `docker exec -it` also reads
`Ctrl+P Ctrl+Q` as "detach" by default, so a typed key can leave the process with no attached terminal.

Where: no code yet.

Effect, and who can cause it: The client or a fault of the daemon. Effect: a command or a user that the operator did
not choose.

Mitigation now: Nothing is built. The applications program starts `docker` with a list of arguments and no shell
(K10 Section 6.4.1).

Needs before the build: the text says that the request holds only the identifier of the container (64 hexadecimal
characters, as `container_follow`) and the size of the PTY; that the applications program chooses the shell from a
fixed list that it finds in the container (for example `/bin/bash`, then `/bin/sh`); that `TERM` is fixed; that no
`--env`, `--workdir` or `--privileged` is given; and which user runs the shell (decision D3: the user of the image, or
a fixed choice of the user of the image or root). It sets `--detach-keys` to a sequence that the client cannot send,
or uses the interface of the engine through its own code with no detach key.

State: Open: closed by text (read of 2026-12-10); code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-410: The end of a session does not end the processes that it started in the container. Low

Requirements: RA-034, RA-037, RA-008.

What it is: When the client of an exec goes, the engine closes the stream but does not end the process of the exec in
the container (moby issue 9098; not checked again on a pinned engine). A shell that the operator stops in the client,
or that the idle limit ends, can stay in the container, with each process that it started.

Where: no code yet.

Effect, and who can cause it: No attacker is necessary. Effect: "Stop" (RA-034) does not stop; processes collect in
the container; a later reader of the process list sees a shell that no session holds.

Mitigation now: Nothing is built.

Needs before the build: the applications program records the process of each exec and, at the end of the session,
sends it the hang-up signal and, after a short wait, the kill signal. A test shows that no process of the session
stays after the end.

State: Open: closed by text (read of 2026-12-10); code still to prove; residual SF-486. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-411: A container terminal shows the sealed values of the environment file, and the text does not say where its output may not go. Medium

Requirements: LOG-007, RA-008, RA-040, HOST-022, MCP-004; THR-160.

What it is: The environment of the exec is the environment of the container. It holds the values of the environment
file, which the hub keeps sealed and writes to no log (HOST-022). `env`, `/proc/1/environ` and the configuration files
of the application show them. The output goes to the client, into the scroll-back of xterm.js (5,000 lines, in memory,
`screen/options.ts:18`), to the clipboard when copy is on, and, with the `anima` session command, to the standard
output of the process that runs it, which can be the context of an AI agent. The hub keeps no byte of the SSH terminal
(`terminal/link.rs`, RA-008). The new path adds two programs, the daemon and the applications program, and the text
does not say that they keep no byte either. The log of a work item (K10 Section 7) is kept by the hub while the item
runs; output that goes as a log would be kept. The holder can return "the current screen" of a held program
(THR-160), and a kept scroll-back is planned for threads (TH68).

Where: `apps/client/src/lib/sessions/screen/options.ts`; `crates/hub/src/fleet/sessions/terminal/link.rs`;
`contracts/work-route.md` Section 7.

Effect, and who can cause it: A person or a program that reads a log of the daemon or of the applications program, a
log of the work route, or the output of the command. Effect: the secrets of an application leave the hub sealed and
arrive in text.

Mitigation now: The hub path keeps nothing. The client keeps the scroll-back in memory only and drops it with the tab.

Needs before the build: the text says that the stream is not a work item and not a log of K10 Section 7; that the
daemon and the applications program log no byte of it and no text of the standard error of `docker`; that a container
terminal is never held by the holder and that no read of a screen and no kept scroll-back applies to it; that copy
and paste off (RA-033) apply to it as to an SSH session; and that the screen tells the operator that the terminal
shows the secrets of the application. A test sends a known value through the terminal and finds it in no log.

State: Open: closed by text (read of 2026-12-10); code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-412: "No MCP tool opens it" is a rule of the tool list; the hub cannot refuse an agent that uses the command line. Medium

Requirements: HOST-024; MCP-004, MCP-006; D-23; LOG-014, LOG-017; R-383; CMD-030.

What it is: `startSession` refuses an API key (`fleet/access/guard/refused.rs:40`), and no MCP tool opens a session.
The `anima` program opens a terminal session (`crates/anima-cli/src/sessions/terminal.rs`) with the token of the
command line, which the guard admits for each root (`fleet/access/guard.rs:229`). The hub records an actor as Agent
only when its key is made for an agent or the request declares an agent (`fleet/access/actor.rs:103-117`). An AI agent
that runs `anima` with the token of the command line, and does not declare itself, is a person for the hub. CMD-030
asks for an `anima` command for each function unless the plan gives the reason.

Where: `crates/hub/src/fleet/access/guard.rs`, `guard/refused.rs`, `actor.rs`; `crates/anima-cli/src/sessions/`.

Effect, and who can cause it: An AI agent on a computer where the `anima` program is signed in. Effect: a shell in a
container, with the output of SF-411 in the context of the agent, recorded as the act of a person.

Mitigation now: The API key and the MCP tools cannot open a session. The SSH terminal has the same gap today.

Needs before the build: a ruling on which tokens may open a container terminal (decision D4). The recommendation:
only the login token and the browser token; the hub refuses the token of the command line and each request whose
actor is Agent; there is no `anima` command for it, and Section 7 of cli-mcp-plan.md gives the reason (CMD-030).

State: Open: closed by text (read of 2026-12-10); code still to prove; the row of Section 7 of cli-mcp-plan.md comes with the build. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-413: The idle limit of RA-037 is not built, so an open tab keeps a shell in a container with no end. Low

Requirements: RA-037, R-115, R-432.

What it is: RA-037 ends an SSH session after 60 minutes with no input. The code has no such limit: the hub ends a
terminal only after 15 seconds with no message from the client (`end/cause.rs:9`, `CLIENT_IDLE`), and the client sends
a ping. R-432 takes held sessions out of RA-037.

Where: `crates/hub/src/fleet/sessions/end/cause.rs`; `crates/hub/src/fleet/sessions/terminal/`.

Effect, and who can cause it: A person at a client that the operator left open. Effect: a shell in a container with
no end.

Mitigation now: "Stop" in the list of live sessions (RA-034).

Needs before the build: RA-037 applies to the container terminal, with no exception of R-432, and its end runs the end
of SF-410. The applications program has its own longest time for a terminal, so that a fault of the hub does not
keep a shell for ever.

State: Open: closed by text (read of 2026-12-10; the sentence of SF-485 is in K4 Section 14.6); code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-414: The record of a session does not say which container, which user or which token. Low

Requirements: RA-008, LOG-012, LOG-018; HOST-024 ("the same record as an SSH session").

What it is: At the start the hub records the device, its name, the protocol, the operator and the client address
(`fleet/sessions/start.rs:280-314`). For a container terminal this does not say which container, which project, which
user in the container or which kind of token. A request on the socket with no hub (SF-407) leaves no record on
the hub.

Where: `crates/hub/src/fleet/sessions/start.rs`, `store.rs`.

Effect, and who can cause it: No attacker. Effect: the operator cannot find later who had a shell in which container.

Mitigation now: The audit log has the actor and the token kind of each request.

Needs before the build: the record and its audit entry hold the identifier and the name of the container, its
project, the user in the container, the token kind and the actor kind, and no content (RA-008). The applications
program writes the same facts, with no content, to a log of its own on the machine.

State: Open: closed by text (read of 2026-12-10; the record of the hub is in K4 Section 14.0 after SF-476); code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-403: No limit of rate for the start of a session, and none at the machine. Low

Requirements: RA-036.

What it is: `startSession` has no limit of rate. RA-036 is a count of live sessions for each device, and its value can
be "no limit" (`fleet/devices/model.rs:183`). Each start of a container terminal will make a process in the
container and a stream through the daemon; with SF-410, the processes stay.

Where: `crates/hub/src/fleet/sessions/start.rs`, `start/limit.rs`.

Effect, and who can cause it: A signed-in client with a fault, or a script with the token of the command line.
Effect: the process table of a container fills; the daemon and the link get slow.

Mitigation now: The ticket lives 30 seconds and is used once (`tickets.rs`).

Needs before the build: a limit of live container terminals for each machine and for each container, and a limit of
starts for each minute, at the hub and also in the applications program, which does not trust the daemon.

State: Open: closed by text (read of 2026-12-10; the limits of the hub are in K4 Section 14.0 after SF-476); code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-404: The new leg from the hub to the daemon has no stated limits, and on a hosted hub the ticket is not bound to a browser. Low

Requirements: K4 Sections 1 and 8; API-009; SF-240.

What it is: The terminal tunnel spends the ticket before the upgrade, binds it to the address of the client, caps a
message at 64 KiB and keeps the token out of each log (`admission.rs`, `route.rs`, `tickets.rs`). Behind the gateway of
a hosted hub each browser has the loopback address of the container (SF-240), so the binding to the address limits
nothing there. The new leg from the hub to the daemon, and from the daemon to the applications program, has no text:
no size of a message, no back-pressure, no rule that the daemon accepts the stream only from its hub.

Where: `crates/hub/src/fleet/sessions/admission.rs`, `terminal/route.rs`.

Effect, and who can cause it: A person who gets a ticket in its 30 seconds on a hosted hub; a fault of the hub or of the
daemon for the new leg. Effect: a stolen ticket opens the terminal; a large or fast stream fills the memory of the
daemon.

Mitigation now: The ticket is random, single use and lives 30 seconds. The link is sealed.

Needs before the build: the text of the new leg gives the same size caps, a bounded queue in each direction, and the
rule that the daemon accepts it only on its link from its hub. SF-240 is corrected, or the ticket is bound to the
browser session that asked for it.

State: Open: closed by text (read of 2026-12-10); code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-405: On a hosted hub the sign-in alone opens a shell in the containers of each machine of the account. Medium

Requirements: HOST-024; SF-232, SF-236, SF-239, SF-241, SF-392, SF-393.

What it is: On a hosted hub, `startSession` needs only a signed-in token. A browser session can outlive its use
(SF-236, SF-239), and a remote session stays open after the browser session ends (SF-241). A route of a hosted hub has
no second factor (SF-392). A person who controls the pool host or a hub that reaches a different hub (SF-393) controls
the hubs of other accounts. For a container terminal each of these gives a shell in the containers of each machine of
the account where the setting of SF-407 is on.

Where: `crates/hub/src/fleet/sessions/graphql.rs:103`; the hosted gateway.

Effect, and who can cause it: A person with a stolen browser session of a hosted account, or with control of the pool.
Effect: shells in the containers of the machines of the account.

Mitigation now: Nothing is built. The setting at the machine (SF-407), when it exists, is the last guard.

Needs before the build: a ruling (decision D5). The recommendation: on a hosted hub, a second factor at each open of a
container terminal, as H21 asks for a public route (SF-232); the session ends when the browser session ends (SF-241 for
this kind); the setting at the machine stays off after the install.

State: Open: closed by text (2026-12-10, after SF-472 and SF-476); code still to prove; residual of R-821. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-406: The output of a container is less trusted than the output of the operator's own device. Note

Requirements: RA-011; RA-033.

What it is: The images of a container come from a catalogue or from a different person. Their output can hold escape
sequences of the terminal. The client already refuses the clipboard sequence (OSC 52), cleans the title and sends each
link to a hook (`screen/remote/escapes.ts:23-33`, `screen.ts:116-126`).

Where: `apps/client/src/lib/sessions/screen/`.

Effect, and who can cause it: The author of an image. Effect: none found with the guards of today.

Mitigation now: `guardEscapes` and `guardClipboard`.

Needs before the build: the container terminal uses the same screen with the same guards, and adds no addon that reads
a different escape sequence. The title of the tab names the container, not a title that the container sends.

State: Open: closed by text (read of 2026-12-10); code still to prove. Found by the review of task H12 (2026-12-04). See "Read of the contract text (2026-12-10)" below.

### SF-497: One rejected or oversized list stops all work on the machine. High

Requirements: HOST-031, R-211, R-823; [work-route.md](../contracts/work-route.md) Section 7, "The adopted list". Found by the separate reviewer of version 0.6 (R-251), 2026-12-04.

What it is: The applications program did not apply the checks of the hub, and the daemon sent the list again in each claim until the hub accepted it. One project with a name of more than 63 characters, or a path with a control or direction character, made each claim `400 MALFORMED`: no job, no container item, no stop with `container_action`, no reconciliation of `holds`. An older hub answers `413` to a claim of more than 8 KiB.

Where: [work-route.md](../contracts/work-route.md), Sections 2, 4 and 7.

Effect, and who can cause it: No attacker; the owner of the machine adopts such a project. Effect: the machine takes no work, with no end.

Mitigation now: The program gives only the projects that pass each check of the hub, and leaves out the others with `complete` false. After `400` or `413` to a claim with `adopted`, the daemon sends its next claims without the member until the list changed or an hour passed.

State: Open. The text of version 0.6 has the change; the code is on the branch `hosted/h16-adopted`.

### SF-496: "64 KiB" and "1,024 bytes" are not defined exactly. Medium

Requirements: HOST-031, R-211, R-823; [work-route.md](../contracts/work-route.md) Section 7, "The adopted list". Found by the separate reviewer of version 0.6 (R-251), 2026-12-04.

What it is: JSON escaping makes the sent member larger than the raw paths, and a Linux path need not be UTF-8.

Where: [work-route.md](../contracts/work-route.md), Sections 2, 4 and 7.

Effect, and who can cause it: No attacker. Effect: a daemon and a hub that count in different ways disagree, and the claim is refused (SF-497).

Mitigation now: The text counts 64 KiB of the member as UTF-8 JSON as sent, and 1,024 bytes of UTF-8; a path that is not UTF-8 fails the check of the hub, so the program leaves it out.

State: Open. The text of version 0.6 has the change; the code is on the branch `hosted/h16-adopted`.

### SF-495: The ruling is a placeholder and its words are not quoted. Medium

Requirements: HOST-031, R-211, R-823; [work-route.md](../contracts/work-route.md) Section 7, "The adopted list". Found by the separate reviewer of version 0.6 (R-251), 2026-12-04.

What it is: The reviewer asked for the number of the ruling and the words of the operator in Section 14.

Where: [work-route.md](../contracts/work-route.md), Sections 2, 4 and 7.

Effect, and who can cause it: No attacker. Effect: a reader cannot find the ruling.

Mitigation now: The operator decided OD-NEW-h16adopt of [hosted-applications-plan.md](plans/hosted-applications-plan.md) on 2026-12-10 ("A: approve as written"). The ruling is R-823 in [rulings.md](rulings.md), with his words; the rule of numbers (PLN-021) gives its number at the merge into `dev`, and K10 Section 14 names it.

State: Open. The text of version 0.6 has the change; the code is on the branch `hosted/h16-adopted`.

### SF-498: The state of a project on the screen is not clear when `complete` is false. Low

Requirements: HOST-031, R-211, R-823; [work-route.md](../contracts/work-route.md) Section 7, "The adopted list". Found by the separate reviewer of version 0.6 (R-251), 2026-12-04.

What it is: The text said "not known" for each project when `complete` is false, also for a project that is in the list.

Where: [work-route.md](../contracts/work-route.md), Sections 2, 4 and 7.

Effect, and who can cause it: No attacker. Effect: the screen hides a mark that it knows.

Mitigation now: A project in the list is "adopted"; a project not in the list is "not adopted" when `complete` is true and "not known" when it is false or when no list came.

State: Open. The text of version 0.6 has the change; the code is on the branch `hosted/h16-adopted`.

### SF-492: The text does not say when the daemon reads the list. Low

Requirements: HOST-031, R-211, R-823; [work-route.md](../contracts/work-route.md) Section 7, "The adopted list". Found by the separate reviewer of version 0.6 (R-251), 2026-12-04.

What it is: "In the first claim after the list changed" needs the daemon to read the list, and the text gave no rate.

Where: [work-route.md](../contracts/work-route.md), Sections 2, 4 and 7.

Effect, and who can cause it: No attacker. Effect: an implementation asks the program on each claim of 10 seconds, or never.

Mitigation now: The daemon asks the program at most once in each minute and compares with the list that it last sent.

State: Open. The text of version 0.6 has the change; the code is on the branch `hosted/h16-adopted`.

### SF-493: A path can carry text aimed at an AI agent, and "control character" leaves out format characters. Low

Requirements: HOST-031, R-211, R-823; [work-route.md](../contracts/work-route.md) Section 7, "The adopted list". Found by the separate reviewer of version 0.6 (R-251), 2026-12-04.

What it is: A path is free text of up to 1,024 bytes. Zero-width and other format characters pass a check of control characters.

Where: [work-route.md](../contracts/work-route.md), Sections 2, 4 and 7.

Effect, and who can cause it: The owner of a folder on the machine, or a program with the daemon token. Effect: an agent that reads K1 can read an instruction.

Mitigation now: The hub refuses each character of the classes Cc, Cf, Zl and Zp. An MCP tool gives a path only with the mark of text that is not trusted (SF-010).

State: Open. The text of version 0.6 has the change; the code is on the branch `hosted/h16-adopted`.

### SF-494: Write load on the hub, and the paths show account names. Low

Requirements: HOST-031, R-211, R-823; [work-route.md](../contracts/work-route.md) Section 7, "The adopted list". Found by the separate reviewer of version 0.6 (R-251), 2026-12-04.

What it is: A program with the daemon token can send a claim of 72 KiB each 10 seconds. A path such as `/home/<user>/…` shows an account name of the machine to each read credential of K1.

Where: [work-route.md](../contracts/work-route.md), Sections 2, 4 and 7.

Effect, and who can cause it: A program with the daemon token (R-236); each reader of K1. Effect: writes to the database; the name of an account.

Mitigation now: The hub writes the list only when it differs from the stored list. The screen shows the paths only on the page of the project. The ruling permits the paths in K1.

State: Open. The text of version 0.6 has the change; the code is on the branch `hosted/h16-adopted`.

### Decisions for the operator

| Decision | Question | Recommendation |
| --- | --- | --- |
| D1 (SF-402) | Which path carries the terminal to the container? | A new stream from the hub to the daemon and to the applications program, never SSH with `docker exec`. Text in K4 and K10, with a ruling (CON-001). **Decided (R-795, operator, 2026-12-10):** as recommended. |
| D2 (SF-407) | Does the terminal wait for the key of the device (task W7)? | Yes: a new setting at the machine, off after the install, and a signed request. If the operator says no, accept SF-407 in a ruling with the reason. **Decided (R-795, operator, 2026-12-10):** as recommended. |
| D3 (SF-409) | Which user runs the shell in the container? | The user of the image, with no choice of root from the hub in this version. **Decided (R-795, operator, 2026-12-10):** as recommended. |
| D4 (SF-412) | Which tokens may open a container terminal? | Only the login token and the browser token; no actor Agent; no `anima` command. **Decided (R-795, operator, 2026-12-10):** as recommended. |
| D5 (SF-405) | On a hosted hub, is a second factor needed at each open? | Yes, and the session ends with the browser session. **Decided (R-795, operator, 2026-12-10):** as recommended. |

### Read of the contract text (2026-12-10)

Scope: the text that R-822 put into K4 Section 14 and Section 1 ([tunnel.md](../contracts/tunnel.md)) and
into K10 version 0.10 ([work-route.md](../contracts/work-route.md): Sections 2, 3, 6.4.2, 6.4.13, 6.4.14, 11, 12 and
15.9), read against Section 20 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), R-795
(D1 to D5), R-750 (K10 Section 15), K10 Sections 4 and 6.4.1 to 6.4.5, K4 Sections 1, 5 and 8, RA-033 to RA-037,
RA-054, and K-E5 Section 3a ([vault.md](../contracts/extensions/vault.md)). Read at `f96d88ddd` of the branch
`hosted/h12-contract-text` by a reviewer agent that did not write the text. The code of
`crates/anima-applications/src/control/terminal/` (the local terminal of an administrator, which exists) was read to
compare the check of the rights. No machine was read or changed. Nothing of HOST-024 is built.

Result: 1 High, 3 Medium, 5 Low, 1 Note. The text carries D1 to D4 faithfully. The check of the rights (SF-408) is
narrower than the profile that it names, and the High finding below reopens SF-408. D5 depends on text that is only in
Section 20.4 of the proposal and that conflicts with K-E5 Section 3a. **The build must not start** until
SF-483 has its correction in K10. The Medium findings are corrections of text that the writer can make
in the same change.

| Finding | State after this read |
| --- | --- |
| SF-402 | Closed by text: K4 Section 14 and K10 Section 6.4.14 (never SSH, the hub never runs `docker`). Code still to prove |
| SF-403 | Closed by text: K10 Section 6.4.14 (`terminal_limit`) and K4 Section 14.0 (the limits of the hub, after SF-476) |
| SF-404 | Closed by text: K4 Sections 14.1 and 14.4; K10 Section 6.4.14 (caps, queues of 4, the leg only to the hub) |
| SF-405 | Closed by text after the corrections: K4 Section 14.0, K-E5 Section 3a (R-821). Residual: the first approval key of an account (R-821) |
| SF-406 | Closed by text: K4 Section 14.7 |
| SF-407 | Closed by text: the setting "Container terminal" (K10 Section 6.4.2) and the signature of the hub (K10 Section 15.9). Residual: SF-482 |
| SF-408 | Closed by text after the correction of SF-483: K10 Section 6.4.14, "The rights of the container". The re-read of the corrections (2026-12-10) finds it not closed: SF-489 |
| SF-409 | Closed by text: K10 Section 6.4.14, "The exec" (D3; no user, command, folder or variable from the opening; detach keys) |
| SF-410 | Closed by text: K10 Section 6.4.14, "The end". Residual: SF-486 |
| SF-411 | Closed by text: K10 Section 6.4.14 ("The log of the machine", "What it is not"); K4 Sections 14.7 and 14.8 |
| SF-412 | Closed by text: Sections 20.4 and 20.10 of the proposal, approved for K1 with the code. The row of Section 7 of cli-mcp-plan.md comes with the build |
| SF-413 | Closed by text: K4 Section 14.6; the 12 hours of K10 Section 6.4.14. One sentence is missing (SF-485) |
| SF-414 | Closed by text: K10 Section 6.4.14 and K4 Section 14.0 (the record of the hub, after SF-476) |

"Closed by text" is not a state of this list: each entry stays Open until the code exists, its tests pass and a
reviewer reads it (R-822, point "It does not decide").

Exactness that the read found correct: the ticket (K4 Section 1: 30 seconds, single use, the path
`/container-terminal`; Section 14.1: bound to the browser session by the identity of its token); the frame on the
socket after `ready` (32-bit big-endian length of 1 to 65,537 that counts the byte of kind; kind `0` at most 64 KiB,
kind `1` at most 256 bytes); the caps of 64 KiB and 256 bytes and the queues of 4 on each leg; the signed text of the
opening, which starts with its own first line (`anima-terminal-signature-v1`) and thus cannot be taken for the
signature of an item (`anima-item-signature-v1`) or of a request (`anima-work-signature-v1`); each of its values has a
fixed form with no line feed; the replay rule (each `terminal` kept until its `notAfter`, across a restart); and the
two routes, which K10 Section 15.5 signs as each route of Section 2. The key of the hub is encrypted with the key of
SEC-004, so a person who reads the database and not the key file cannot sign an opening.

#### SF-483: The check "more rights" of K10 Section 6.4.14 is narrower than the profile `contained`: a read-only bind of a folder that holds the socket of the engine passes. High

The sentence (K10 Section 6.4.14, "The rights of the container"): "a mount has the socket of the engine as its source;
it has a bind mount that can be written and whose source is not `binds/<name>` … These are the things that a file
from the hub may not give under `contained` (Section 6.4.4)."

What it is: The profile `contained` (K10 Section 6.4.4, row "`volumes` of a service") permits only a volume of the
same file, or a bind whose source is exactly `binds/<name>`. It refuses each other bind, read-only or not. The check of
Section 6.4.14 refuses only a bind that can be written, and a mount whose source is the socket itself. A container
with `/:/host:ro`, `/run:/run:ro` or `/var/run:/x:ro` passes. A Unix socket accepts a connection through a read-only
mount, so a shell in such a container reaches the socket of the engine and starts a privileged container: control of
the machine as its administrator. The same list also lets these pass, which `contained` cannot give: a named volume
of a different project, or with driver options (`o=bind`, `device=/`); `--volumes-from`; a namespace shared with a
different container (`network_mode`, `pid` or `ipc` `container:<x>`, where `<x>` can share the namespace of the host);
`DeviceRequests` (a GPU) and `DeviceCgroupRules`, if "it has a device" means only `Devices`; a different runtime;
`cgroupns` of the host where the list says only "cgroups"; and `sysctls`. The local terminal of the administrator that
exists (`crates/anima-applications/src/control/terminal/inspection.rs:21-25`, `:70-120`) already refuses each bind
outside the folder of the application, each volume of a different project or with options, `VolumesFrom`,
`DeviceRequests`, `DeviceCgroupRules` and a network `container:`. The contract is weaker than code that Anima has.

Proof (reproduction, Linux, no root): in a user and mount namespace (`unshare -rm`), a process listens on
`src/engine.sock`, binds `src` to `dst` and remounts `dst` read-only. A write to `dst/x` fails with "Read-only file
system". A `connect` to `dst/engine.sock` succeeds, and the listener receives `GET /version HTTP/1.1`. The kernel checks
a read-only mount only for regular files, folders and links, not for a socket.

Effect, and who can cause it: a person who controls the hub, or a stolen session that opens a terminal (D4, D5), in a
container that the administrator permits (or with "All reached containers"). The screen of the setting shows no
reason for such a container, so the administrator does not know that it is outside the guard. Effect: SF-408.

The fix: write the check as a list of what is permitted, not of what is refused, and make it the same as Section
6.4.4: each mount is a `tmpfs`, a volume of the same project with the driver `local` and no options, or a bind whose
source is exactly `binds/<name>` of an application that Anima installed; no `VolumesFrom`; `NetworkMode`, `PidMode`,
`IpcMode`, `UTSMode`, `UsernsMode` and `CgroupnsMode` are each empty, the default, or private, and never `host` or
`container:`; no `Privileged`, `CapAdd`, `Devices`, `DeviceRequests`, `DeviceCgroupRules` or `Sysctls`; the default
runtime; `SecurityOpt` only `no-new-privileges:true`. The program refuses each field of the inspection that it does
not know. A test inspects a container with `/run:/run:ro` and gets `more_rights`. This is a change of K10 (CON-001).

State: Open: closed by text (second re-read, 2026-12-10), with the volume row subject to SF-490. Code still to prove. Before: Open: closed by text (2026-12-10) with the corrections of SF-489 and SF-477, waiting for a re-read of the first. The re-read of the corrections (2026-12-10) found the list not closed. The writer wrote: closed by text (2026-12-10): K10 Section 6.4.14, "The rights of the container", is now a list of what is permitted (tmpfs, own `local` volumes with no options, `binds/<name>` only; no `VolumesFrom`, no `host` or `container:` namespace, no added capability, device, device request, device rule or sysctl; the default runtime). Code still to prove, with the test of `/run:/run:ro`. Found by the read of the contract text (2026-12-10).

#### SF-476: The checks of the hub for `startContainerTerminal` (D4, D5, the limits, the record) and the check of the token each 15 seconds are in no contract file. Medium

The sentence (K4 Section 1): "`startContainerTerminal` (Section 14) does its own checks; it gives a ticket with the
same token, storage, lifetime and single use."

What it is: The checks are in Section 20.4 of the proposal: the refusal of each token but a login or browser token, and
of each actor Agent (D4); the device approval on a hosted hub (D5); `NEEDS_DEVICE_KEY`; the limits of the hub (RA-036,
2 for each container, 4 for each machine, 6 starts in each minute for each operator and each machine, counted under the
advisory lock); and the fields of the session row and of the audit entry (SF-414). Section 20.8 says that the hub
checks the token "at least each 15 seconds". K4 Section 14.5 has the row `SIGNED_OUT` with no time. R-822
puts into K1 only the additions of Section 20.10, with the code. Thus no contract file has the D5 approval, the limits of
the hub or the time of the token check, and a builder who reads K4 and K10 builds `SIGNED_OUT` when the next message
comes, or later.

The fix: add to K4 Section 14 a "14.0 Start" with the list of Section 20.4, in its order, and add to the row
`SIGNED_OUT` of Section 14.5: "The hub checks the token at least each 15 seconds and at each message." K1 then takes
the schema only.

State: Open: closed by text (2026-12-10): K4 Section 14.0 (the checks, the limits and the record of the hub) and the row `SIGNED_OUT` of Section 14.5 (at each message and at least each 15 seconds). K1 takes the schema with the code. Found by the read of the contract text (2026-12-10).

#### SF-472: The device approval of D5 conflicts with K-E5 Section 3a: only the login token that asked can use an approval, and a browser token is not one. Medium

The sentences: Section 20.4 point 2 of the proposal: "On a hosted hub: the request carries `approval` … An approval is
used one time, so each open needs a new one." K-E5 Section 3a, APR-NEW-consume: "The mutation called again with
`approval: <id>` succeeds only from the login token that asked". K4 Section 14.1 and Section 20.10 give tickets to a
browser token.

What it is: On a hosted hub the person uses a browser. By K-E5 a browser token cannot use an approval, so a browser
cannot open a container terminal on a hosted hub, though K4 Section 14.1 is written for it. A builder can read it two
ways: no browser terminal on a hosted hub, or a change of APR-NEW-consume to each token, which loses the binding of the
approval to the token that asked. Also, K-E5 Section 3a says that the approval does not protect against a stolen
application session on an account with no approval key: that session can enrol the first key and approve itself. D5
asked for "a second factor at each open"; the text does not state this gap. The plan row of OD-NEW-h12contract says
that "the device approval of D5 covers a stolen session on a hosted hub".

The fix: K-E5 Section 3a, for the kind `container_terminal.open` only: the approval can be used by the token that
asked, a login token or a browser token, and for a browser token only with the `__Host-anima` cookie of the same
browser session. And one of: (A) on a hosted hub, refuse the open when the newest approval key of the account was added
after the asking token signed in; or (B) a ruling that accepts the gap, written in K4 Section 14. A decision of the
operator, because it changes what D5 gives.

State: Open: closed by text (2026-12-10): R-821 changes K-E5 Section 3a (the exact token that asked, also a browser session; the kind `container_terminal.open`); the residual of the first approval key is stated in K-E5 and in K4 Section 14.0. Found by the read of the contract text (2026-12-10).

#### SF-487: The protocol on the socket before `ready` is not defined: K10 Section 6.4.1 has no frame, and the form of `ready` on the socket is not given. Medium

The sentences (K10 Section 6.4.14, "The daemon"): "on a new connection of the socket, in the frame of Section 6.4.1, as
the command `{ "type": "terminal", "opening": "<the opening as JSON>" }`"; "The stream on the socket. After `ready`,
each frame …".

What it is: K10 Section 6.4.1 gives no frame (the code has a frame of a 32-bit length and JSON in
`crates/anima-applications/src/control/wire.rs`, but that is not contract). The text does not say whether `opening` is a
JSON object or a string that holds JSON; how the program sends `ready` on the socket and which members it has (the log
line names the shell, the leg message has only `user`); whether `refused` is `{"outcome":"refused",…}` or
`{"type":"refused",…}`; or at which byte the frames with a kind start. The program does not trust the daemon (Section
6.4.1), so this is a parser on a trust boundary, and the two programs can be built to two readings.

The fix: define in Section 6.4.1 the frame of each request and answer (length, cap, one JSON object), then in Section
6.4.14: `opening` is a JSON object with the members of the long request; the first answer is one such frame,
`{"outcome":"ready","user":…,"shell":…}` or `{"outcome":"refused","cause":…}`; the next byte after a `ready` frame is
the first frame with a kind.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14, "The frame on the socket" (the request as one JSON object, the `ready` and `refused` frames, the start of the stream). Found by the read of the contract text (2026-12-10).

#### SF-475: The causes of an end at the machine have no `endReason` in K4, and `IDLE` shares the close code 4002 with `TIMEOUT`. Low

The sentences: K10 Section 6.4.14: "`exited`, `container_stopped`, `terminal_off`, `limit_seconds` or
`protocol_error`"; K4 Section 14.5 rows `REMOTE_CLOSED`, `REFUSED_BY_MACHINE` ("ends the session for a setting") and
`IDLE` with 4002.

What it is: `limit_seconds` and the `protocol_error` of the socket have no row in K4. The cause of the daemon leg
`end` is not a closed set, and the daemon has no cause for a socket that closes. `machineRefusal` (Section 20.10) has
no value for an end. A client that gets no `end` message reads 4002 as `TIMEOUT` (K4 Section 8.4), and RA-054 then
connects again by itself after an idle end: a new shell, with no person at the client.

The fix: a table in K10 from each cause to the `endReason` of K4 (`limit_seconds` to `REMOTE_CLOSED` or a new reason;
`protocol_error` to `GATEWAY_ERROR`); the causes of the daemon leg as a closed set, with `socket_closed` for the
daemon; a close code of its own for `IDLE`; and in K4 Section 14.5: "The client never connects again by itself after
`IDLE`, `SIGNED_OUT` or `REFUSED_BY_MACHINE`."

State: Open: closed by text (2026-12-10): K10 Section 6.4.14 (a closed set of causes, with `socket_closed`, and their `endReason`); K4 Section 14.5 (close codes 4004, 4005 and 4006, and no reconnect after them). Found by the read of the contract text (2026-12-10).

#### SF-480: K10 and the proposal give two orders for the leg and the socket, and two different waits of 10 seconds. Low

The sentences: K10 Section 6.4.14: the daemon gives the opening to the applications program, "It then opens the daemon
leg"; Section 20.2 step 4: it opens the WebSocket, then sends the opening. K4 Section 14.3: the hub waits "at most 10
seconds for the daemon to take it and open its leg"; K10: "The daemon opens it at most 10 seconds after it got the
opening".

What it is: In the order of K10 the program starts an exec before the hub accepts the leg; when the hub refuses it
(`TERMINAL_REFUSED`), a shell runs for a short time with no session. A daemon that takes the opening late and opens the
leg in its own 10 seconds is after the end of the 10 seconds of the hub. The program checks `notAfter` by its clock with
no tolerance, so a machine whose clock is about 20 seconds ahead refuses each opening (`signature_refused`), and the
person sees no reason.

The fix: the daemon opens the leg first and gives the opening to the program only after the hub answers 101; the hub
counts its 10 seconds from the answer of the long request; the program accepts a clock difference of at most 120
seconds, as K10 Section 15.6, and keeps each `terminal` that long after its `notAfter`.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14 (the leg first, the opening to the program after the 101); K4 Section 14.3 (the 10 seconds count from the answer of the long request); K10 Section 15.9 (a tolerance of 120 seconds on `notAfter`). Found by the read of the contract text (2026-12-10).

#### SF-482: The last sentence of K10 Section 3 says that a terminal needs the hub; a program of the user of the daemon can still take an opening of the operator. Low

The sentence (K10 Section 3, version 0.10): "Each program of the user of the daemon can ask for the same with no hub
(R-236), apart from a container terminal, which needs the signature of the hub (Section 15.9)."

What it is: K10 Section 15.1 says that such a program can use the daemon token and the key of the device. It can hold
the long request, get an opening that the operator asked for, and give it to the applications program first. It then
has the shell, and the log of the machine names the operator. Section 20.1 of the proposal states this residual; the
contract does not.

The fix: add to the sentence: "Such a program can still take an opening that the hub signed for a person, in its 30
seconds (Section 15.1)."

State: Open: closed by text (2026-12-10): K10 Section 3 states the residual. Found by the read of the contract text (2026-12-10).

#### SF-485: Which rows of K4 Sections 1, 6 and 8 apply to the container terminal, and RA-037 set off, can be read two ways. Low

The sentences: K4, first lines: "Sections 1, 5 and 6 apply to both tunnels"; K4 Section 14.1: "The rules of Section 8.1
apply, with these changes to the refusals"; Section 14.5: "those of Section 5"; Section 14.6: "RA-037 applies with no
exception of R-432"; K10 Section 6.4.14: "The screen says when the user is `root` or `0`".

What it is: It is not clear whether the row 503 of Section 8.1 (SSH off, no accepted host key) applies, though Section
20.4 says that the SSH settings and the host key are not used; Section 6 (host keys) does not apply. Section 14.5 names
Section 5, not Section 8.6, so "the first cause wins", the `end` before the close and the waits of 2 seconds are not
named. RA-037 lets the operator set the idle limit off for a device; the text does not say if a container terminal
then has no idle limit, or if it keeps 60 minutes (SF-413). "`root` or `0`" does not name `0:0`, `root:root` or `0:1000`.

The fix: K4 Section 14.1: "The row 503 of Section 8.1 does not apply; Section 6 does not apply." Section 14.5: "and
those of Section 8.6". Section 14.6: one sentence for a device whose idle limit is off. K10: "the user is root when its
part before `:` is `root` or `0`".

State: Open: closed by text (2026-12-10): K4 Section 14 (scope; the row 503 of Section 8.1 does not apply; Section 8.6 applies; 60 minutes when the idle limit of the device is off); K10 Section 6.4.14 (the forms of root). Found by the read of the contract text (2026-12-10).

#### SF-486: The end ends only the processes of the session of the exec; a process that leaves that session stays. Low

The sentence (K10 Section 6.4.14, "The end"): "it sends the hang-up signal to each process of the session of the exec
process, waits 5 seconds, and sends the kill signal to each that is left."

What it is: A process that calls `setsid`, or a program that makes itself a daemon, leaves the session of the exec and
stays after the end, with "Stop" (RA-034) and at the start of the program. The user of the container could do that
also before this text; it gives no right that the shell did not have. SF-410 asks that "no process of the session
stays"; the residual is not stated.

The fix: state the residual in K10 Section 6.4.14, or also end each process of the container whose parent chain
starts at the exec process and that the program saw while the session was live. The test of Section 20.11 starts a
`setsid` child and records what stays.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14 states the residual; the program does not signal each process of the container. Found by the read of the contract text (2026-12-10).

#### SF-488: A stray word in K10 Section 15.9, and the status line of K10 that says that no separate reviewer read the text. Note

The sentences: K10 Section 15.9: "… needs the signature of the hub (version 0.10)." then a line with only "hub."; the
status line of version 0.10: "no reviewer separate from the writer has read it in this file".

The fix: remove the line "hub."; change the status line to name this read. The row of Section 7 of
[cli-mcp-plan.md](plans/cli-mcp-plan.md) for `startContainerTerminal` (Section 20.10) is not in the plan yet; it comes
with the build (CMD-031).

State: Open: closed by text (2026-12-10): the line is removed and the status line of K10 names this read. Found by the read of the contract text (2026-12-10).


### Re-read of the corrections (2026-12-10)

Scope: the corrections of the read above, as they are at `003e86044` of the branch `hosted/h12-contract-text` (the
commit `6dbe3dbe0` and a merge of `dev`), compared with `f96d88ddd`, the text that the first read read: K4 Section 14
and its new Section 14.0 ([tunnel.md](../contracts/tunnel.md)); K10 Sections 3, 6.4.14 (the list of what is
permitted, the frame on the socket, the causes of an end), 15.9 and the status line ([work-route.md](../contracts/work-route.md));
K-E5 Section 3a ([vault.md](../contracts/extensions/vault.md)); the addendum to R-822 and the ruling
R-821 in [rulings.md](rulings.md). The list of what is permitted was compared with K10 Section 6.4.4 and
with `crates/anima-applications/src/control/terminal/inspection.rs`. Read by a reviewer agent that did not write the
text and did not do the first read. Docker Engine 29.9.2 of the build computer was used for the proof below; no
Anima machine was read or changed, and no file of the host was written. Nothing of HOST-024 is built.

Result: 1 High, 3 Low, 2 Note. Nine of the ten findings of the first read are closed by the text. SF-483 is
not: the new list of what is permitted names only some fields of the inspection, and a container that turns off the
masked and read-only paths of `/proc` passes it and gives the root user of the container the root user of the host.
Thus SF-408 stays open in the text as well as in the code, and **the build must not start** until K10 Section 6.4.14
has the correction of SF-489. The other findings below are corrections of text, and none blocks the
build.

| Finding of the first read | State after this re-read |
| --- | --- |
| SF-483 | Not closed. The bind, volume, namespace, capability, device, runtime and sysctl rows are correct, but the list does not name `MaskedPaths` and `ReadonlyPaths` (SF-489, High). Two rows are wider than K10 Section 6.4.4 (SF-477, Low) |
| SF-476 | Closed by text: K4 Section 14.0 (the order, the refusals, the limits under the advisory lock, the record) and the row `SIGNED_OUT` of Section 14.5 (each message and at least each 15 seconds) |
| SF-472 | Closed by text: K-E5 Section 3a (APR-NEW-request, APR-NEW-consume, the kind `container_terminal.open`, the threat row) agrees with R-821; K4 Section 14.0 step 2 states the residual. See SF-474 (Note) |
| SF-487 | Closed by text: K10 Section 6.4.14, "The frame on the socket": one frame of a length and one JSON object until `ready`, `opening` is an object, the `ready` and `refused` frames, the caps, and the byte where the stream starts |
| SF-475 | Closed by text: the closed set of causes with `socket_closed`, the table to `endReason`, and the close codes 4004, 4005 and 4006. See SF-481 (Low) |
| SF-480 | Closed by text: the daemon opens the leg first and gives the opening to the program only after the 101; the 10 seconds of the hub count from its answer to the long request; the tolerance of 120 seconds. See SF-491 (Low) |
| SF-482 | Closed by text: K10 Section 3. The number of seconds in it is now wrong (SF-491) |
| SF-485 | Closed by text: the scope sentence of K4 Section 14; the row 503 of Section 8.1 does not apply; Section 8.6 applies; 60 minutes when the idle limit of the device is off; the forms of root in K10 |
| SF-486 | Closed by text: K10 Section 6.4.14 states the residual and the test of a `setsid` child |
| SF-488 | Closed by text: the line "hub." is removed and the status line names the read |

The checks of part (2) of this re-read that found no contradiction:

- Close codes. K4 uses 4001 (`HOST_KEY_MISMATCH`), 4002 (`TIMEOUT`) and 4003 (`SERVER_CERTIFICATE_MISMATCH`) in
  Sections 5 and 8.6; 4004 to 4006 are new and are used only in Section 14.5. The client reads close codes for each
  tunnel in `apps/client/src/lib/sessions/ending.ts`, which has no 4004 to 4006 yet; the build adds them with the three
  reasons of K1. The value 4005 is also the code with which the client closes its GraphQL socket
  (`apps/client/src/lib/hub/socket/socket.ts`); that is a different socket and a close in the other direction, so the
  two do not meet. RA-054 lets the client try again only after `TIMEOUT`, `HUB_SHUTDOWN`, `GATEWAY_ERROR` or a lost
  connection, so "never again after `IDLE`, `SIGNED_OUT` or `REFUSED_BY_MACHINE`" agrees with it.
- Times. The ticket of K4 Section 1 (30 seconds) is checked by the clock of the hub only, so the tolerance of 120
  seconds does not touch it. The machine accepts an opening while its clock is not later than `notAfter` plus 120
  seconds, and keeps each `terminal` until the same time by the same clock, so no opening can be used two times in a
  gap between the two rules. The legitimate path is held to 10 seconds by the hub (K4 Section 14.3), so the tolerance
  matters only to a program that takes an opening for itself (SF-491).
- The order of K4 Section 14.0: the hub refuses each token kind but a login or a browser token before it makes a
  device approval request, so an API key, a token of the command line or a declared agent cannot make a request that
  is sent to the devices of the operator.

#### SF-489: The list of what is permitted does not name the masked and read-only paths, so a container with `systempaths=unconfined` passes and its root user can write `/proc/sys`. High

The sentences (K10 Section 6.4.14, "The rights of the container"): "`SecurityOpt` is empty or holds only
`no-new-privileges` …"; "The program reads only the fields that it names here, and refuses the container when it
cannot read one of them."; "The local terminal of the administrator (`crates/anima-applications/src/control/terminal/inspection.rs`)
applies the same rules".

What it is: `docker run --security-opt systempaths=unconfined` (and the same request to the engine API with
`HostConfig.MaskedPaths` and `HostConfig.ReadonlyPaths` set to empty lists) does not set a security option. The client
of Docker removes the option from `SecurityOpt` and sends two empty lists, and the engine then masks no path and mounts
no path of `/proc` read-only. The list of Section 6.4.14 does not read these two fields, so such a container passes each
of its rows. A Compose file from the hub cannot give this: K10 Section 6.4.4 permits only `no-new-privileges:true` in
`security_opt`, and no key of the list sets the two paths. When the user of the container is root (permitted, and the
form of most images), the shell can write `/proc/sys/kernel/core_pattern` and `/proc/sysrq-trigger`. A `core_pattern`
that starts with `|` makes the kernel of the host run a program as root of the host at the next crash of a process: a
known escape from a container. `sysrq-trigger` can restart or stop the host. This is the effect of SF-408.

Proof (reproduction on Docker Engine 29.9.2, `runc`, no file of the host written): `docker create --security-opt
systempaths=unconfined --mount type=tmpfs,destination=/var/lib/postgresql/data --label com.docker.compose.project=demo
--entrypoint sh postgres:17 -c '…'`. The inspection gives `Privileged=false`, `CapAdd=null`, `Devices=[]`,
`DeviceRequests=null`, `DeviceCgroupRules=null`, `Sysctls=null`, `VolumesFrom=null`, `SecurityOpt=[]`,
`NetworkMode=bridge`, `PidMode=""`, `IpcMode=private`, `UTSMode=""`, `UsernsMode=""`, `CgroupnsMode=private`,
`Runtime=runc`, one `tmpfs` mount, and `MaskedPaths=[]` and `ReadonlyPaths=[]`: each row of the list passes. The format
of `inspection.rs` (`FORMAT`, lines 13 to 26), run with `docker container inspect` on the same container, gives
`"isolated":true`, `"network":"bridge"`, `"ipc":"private"`, `"security":[]` and one `tmpfs` mount, so `isolated()` and
`check_mounts` of the local terminal that exists accept it too. In the container, `id -u` is `0`, `/proc/sys` and
`/proc/sysrq-trigger` are not in `/proc/mounts` as `ro`, and `test -w /proc/sys/kernel/core_pattern` and
`test -w /proc/sysrq-trigger` succeed (`access(2)` only; nothing was written). A container made with no option gives the
two default lists, both paths `ro`, and neither test succeeds. The containers and their volumes were removed.

Effect, and who can cause it: a person who controls the hub, or a stolen session that passes D4 and D5, in a container
that the administrator permits or under "All reached containers". The container must exist with this option; each
program that reaches the engine, and each Compose file that is not from Anima, can make it. The screen of the setting
shows no broken rule for it, so the administrator does not know that it is outside the guard. The local terminal of the
administrator has the same gap today.

The fix: add to the list of K10 Section 6.4.14: "`MaskedPaths` and `ReadonlyPaths` are each absent, or each holds at
least each path of the default lists of the engine (the program keeps the two lists for the engine versions that it
accepts at its start)". Change "The program reads only the fields that it names here" to state that a field of
`HostConfig` that the list does not name is not checked, and that the program accepts only the engine API versions for
which the list was read (as the check of the detach keys does); add `Annotations` and `Cgroup` (each empty) to the list
while it is changed. A test inspects a container with `systempaths=unconfined` and gets `more_rights`, in the program
and in `inspection.rs`. This is a change of K10 (CON-001), within the intent of R-822 as the addendum
reads it.

State: Open: closed by text (second re-read, 2026-12-10): the two lists of K10 Section 6.4.14 are the same as `MASKED` and `READ_ONLY` of `inspection.rs` at `54a5298c5`, an empty or absent list is refused, and a container made with `systempaths=unconfined` fails the row. Code still to prove. Before: Open: closed by text (2026-12-10), waiting for a re-read of this one correction: K10 Section 6.4.14, "The rights of the container", requires `ReadonlyPaths` with at least `/proc/bus`, `/proc/fs`, `/proc/irq`, `/proc/sys` and `/proc/sysrq-trigger`, and `MaskedPaths` with at least `/proc/acpi`, `/proc/asound`, `/proc/kcore`, `/proc/keys`, `/proc/latency_stats`, `/proc/sched_debug`, `/proc/scsi`, `/proc/timer_list`, `/proc/timer_stats` and `/sys/firmware` (an empty list is refused), `Annotations` absent or empty and `Cgroup` empty, the same lists as the defect branch `fix/terminal-systempaths` (commit `54a5298c5`); a field that the list does not name is not checked, so the program accepts only the engine API versions for which the list was read (`terminal_not_possible`); the same lists for `inspection.rs`, with the test of `systempaths=unconfined`. Code still to prove; the defect branch `fix/terminal-systempaths` corrects `inspection.rs` today. Found by the re-read of the corrections (2026-12-10).

#### SF-477: Two rows of the list of what is permitted are wider than K10 Section 6.4.4: a bind of a different application, and each named network. Low

The sentences (K10 Section 6.4.14): "a bind whose source is exactly `binds/<name>` of an application that Anima
installed"; "`NetworkMode` is the default, `bridge`, `none` or a named network".

What it is: K10 Section 6.4.4 permits a bind of `binds/<name>` of *the* application, and networks of the same file with
the driver `bridge`. The list of Section 6.4.14 permits the binds of each application that Anima installed, and each
named network, also one of a different project, or one with the driver `macvlan` or `ipvlan`, which puts the
container on the network of the host with an address of its own. `inspection.rs:94` compares the source with the
`binds` folder of the application of the container only, so the code is narrower than the text that says that it
"applies the same rules". The effect is reach to the data and the services of a different application, not the rights
of the host.

The fix: "a bind whose source is exactly `binds/<name>` of the application of the container"; "a network of the same
Compose project with the driver `bridge`", or a sentence that accepts each named network and says why.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14, a bind only of `binds/<name>` of the application of the container, and a named network only of its own Compose project with the driver `bridge` (one read-only call more: the inspect of a network). Code still to prove. Found by the re-read of the corrections (2026-12-10).

#### SF-481: On a hosted hub, the automatic reconnect of RA-054 after `TIMEOUT` or `GATEWAY_ERROR` needs a new device approval for each try. Low

The sentences: K4 Section 14.0 step 2: "The approval is used one time, only by the token that asked …, so each open
needs a new one." K4 Section 14.5 names only `IDLE`, `SIGNED_OUT` and `REFUSED_BY_MACHINE` as ends after which the
client does not connect again; RA-054 tries again by itself after `TIMEOUT`, `HUB_SHUTDOWN` and `GATEWAY_ERROR`, up to 10
times.

What it is: Each try of RA-054 is a new `startContainerTerminal`. On a hosted hub each one makes a new approval request,
which goes as a notification to each device of the account (APR-NEW-notify). The person did not ask for it. Five
requests in 10 minutes is the limit of K-E5 Section 3a; the sixth answers `RATE_LIMITED` and writes an `ACCESS` warning.
A person who approves by habit approves an open that the person did not start in that moment. The text does not say
which of these the client does.

The fix: in K4 Section 14.5: "On a hosted hub the client does not connect a container terminal again by itself; it
shows the Reconnect button of RA-007", or a sentence that the client tries again only after the person acts.

State: Open: closed by text (2026-12-10): K4 Section 14.5, on a hosted hub the client never connects a container terminal again by itself and shows the Reconnect button of RA-007. Code still to prove. Found by the re-read of the corrections (2026-12-10).

#### SF-491: K10 Section 3 says that a program takes an opening "in its 30 seconds"; with the tolerance of Section 15.9 it is up to 150 seconds. Low

The sentences: K10 Section 3: "Such a program can still take an opening that the hub signed for a person, in its 30
seconds"; K10 Section 15.9: "checks that `notAfter` is not past by its clock with a tolerance of 120 seconds".

What it is: The applications program accepts an opening until its clock passes `notAfter` plus 120 seconds, and it
cannot know whether the hub accepted the leg (the order of SF-480 is a rule of the daemon, not of the
program). A program of the user of the daemon that takes an opening from the long request can use it for up to 150
seconds when the clocks agree, and longer when the clock of the machine is late. The residual is the same in kind; the
number in the text is wrong.

The fix: K10 Section 3: "in the 30 seconds of the opening and the 120 seconds of Section 15.9". Optional: a tolerance of
the clock only when the machine reports a difference with the hub (Section 15.6), else none.

State: Open: closed by text (2026-12-10): K10 Section 3 names the 30 seconds of the opening and the 120 seconds of tolerance of Section 15.9 (up to 150 seconds). The optional tolerance only on a reported clock difference is not taken. Found by the re-read of the corrections (2026-12-10).

#### SF-474: The change of APR-NEW-consume applies to each kind of approval, also to `sealed_record.reveal`. Note

The sentences: R-821, point 1, and K-E5 Section 3a, APR-NEW-consume: an approval is used by "the login
token that asked, or the token of the browser session that asked".

What it is: The question to the operator was about a container terminal in a browser. The ruling and the contract
change the rule for each kind. The text agrees with the ruling, so it is not wider than the ruling. It also removes a
conflict that was there before: K-E5 Section 3 already lets a browser token ask for a reveal, and only a login token
could use the approval. E0-6 T6 of [extensions-plan.md](plans/extensions-plan.md), which owns Section 3a, must build the
binding to the browser session for the reveal too.

The fix: none in the text. The owner of E0-6 T6 reads R-821 before the build of Section 3a.

State: Open: closed by text (2026-12-10): K-E5 Section 3a, APR-NEW-consume, says that the rule applies to each kind, also `sealed_record.reveal`; the row of task E0-6 T6 in extensions-plan.md tells its owner to read R-821 before the build. Found by the re-read of the corrections (2026-12-10).

#### SF-473: K4 Section 14.0 asks for the device approval before the checks of the device and the limits, and does not say if a later refusal uses the approval. Note

The sentence (K4 Section 14.0): step 2 is the approval; steps 3 to 6 are the key of the device, the daemon, the
container and the limits; "The first that fails gives its error".

What it is: On a hosted hub the person approves on a device, and then the open can fail with `NEEDS_DEVICE_KEY`,
`TERMINAL_OFF_AT_MACHINE`, `NOT_RUNNING` or `TERMINAL_LIMIT`, which the hub knew before it asked. The text does not say
whether the approval is used by such a refusal. Also the user of a root shell: K10 Section 6.4.14 says root for an empty
user or a part before `:` of `root` or `0`; a name that the container maps to the number 0 is not shown as root.

The fix: do steps 3 to 6 before step 2 when no `approval` is given, and do them again when it is; say that a refusal
after step 2 does not use the approval.

State: Open: closed by text (2026-12-10): K4 Section 14.0 checks the approval last (step 6), asks for it only when steps 1 to 5 pass, does them again when it is given, and uses it in the transaction that writes the session row, so a refusal of steps 1 to 5 does not use it; K-E5 Section 3a says the same. K10 Section 6.4.14 shows a user name other than `root` with the note that the shell can run as root (the program cannot map a name to its number with its calls). Code still to prove. Found by the re-read of the corrections (2026-12-10).

### Second re-read (2026-12-10)

Scope: the correction of SF-489 and of the other findings of the re-read above, as it is at `7def391fb`
of the branch `hosted/h12-contract-text`, compared with `7886fdf22`: K10 Section 6.4.14
([work-route.md](../contracts/work-route.md), "The rights of the container", "The exec"), K4 Section 14.0 and 14.5
([tunnel.md](../contracts/tunnel.md)) and K-E5 Section 3a ([vault.md](../contracts/extensions/vault.md)). The lists
of paths were compared with `crates/anima-applications/src/control/terminal/inspection.rs` at `54a5298c5` of the
branch `fix/terminal-systempaths`. Read by a reviewer agent that did not write the text and did not do the two reads
above. Docker Engine 29.9.2 (API 1.56, `runc`) of the build computer was used for the proofs below: each container,
volume and network was made with the prefix `h12r2` or the project `demo`, and removed after; no Anima machine was
read or changed. Nothing of HOST-024 is built.

Result: 0 High, 2 Medium, 2 Low, 1 Note. SF-489 is closed by the text. No container configuration
that was tried gives the shell the root user of the host and passes the list. Two Medium findings remain: the text
asks for a check of volume options that its list of engine calls cannot make, and it reads no limit of resources.
Neither blocks the start of the build, but SF-490 is one phrase of text and should be corrected first.

| Finding | State after this re-read |
| --- | --- |
| SF-489 | Closed by text. The `MaskedPaths` list (10 paths) and the `ReadonlyPaths` list (5 paths) are the same as `MASKED` and `READ_ONLY` of `inspection.rs` at `54a5298c5`, path for path. An absent, null or empty list is refused in both. `Annotations` and `Cgroup` are in both |
| SF-483 | Closed by text, with the volume row subject to SF-490 |
| SF-408 | Closed by text, with the same condition. Code still to prove |
| SF-477 | Closed by text: a bind only of the application of the container, and a network only of its own project with the driver `bridge`. See SF-479 for the driver options and the default `bridge` |
| SF-473 | Closed by text: K4 Section 14.0 step 6 and K-E5 Section 3a, APR-NEW-consume, agree that the approval is checked last and that a refusal of steps 1 to 5 does not use it. See SF-484 for the forms of root |
| SF-491, SF-481, SF-474 | Closed by text; not read again in depth |

What the list of what is permitted covers, tried against the text (each "covered" was checked against the row that
refuses it):

| Configuration | Covered by |
| --- | --- |
| `--privileged`, also with the default lists of paths present | `Privileged` is false |
| `--cap-add` (one or `ALL`) | `CapAdd` is empty |
| `--device`, `--gpus`, `--device-cgroup-rule` | `Devices`, `DeviceRequests`, `DeviceCgroupRules` |
| `--security-opt` `apparmor=unconfined`, `seccomp=unconfined` or a profile, `label=disable`, `no-new-privileges=false`, `writable-cgroups=true` | `SecurityOpt` holds only the three forms of `no-new-privileges` |
| `--security-opt systempaths=unconfined` | `MaskedPaths` and `ReadonlyPaths` (SF-489) |
| `--pid`, `--ipc`, `--uts`, `--userns`, `--cgroupns` `host`; `--network host`; `container:<x>` for each | The namespace rows; `IpcMode` permits `shareable` and `none`, which give nothing |
| `--cgroup container:<x>`, OCI annotations | `Cgroup`, `Annotations` |
| `--runtime` | The default runtime |
| `--sysctl` | `Sysctls` is empty (the engine permits only namespaced sysctls; the row refuses them all) |
| `--volumes-from` | `VolumesFrom` is empty |
| A bind, read-only or not, of each path but `binds/<name>` of the application; `--mount type=image` | The mount row (each type but `tmpfs`, `volume` and that bind is refused) |
| A `local` volume with `o=bind,device=/` | The mount row says so, but the program cannot read it (SF-490) |
| A `tmpfs` with `exec` or `suid`; `ShmSize` | Not checked, and not needed: only root in the container can make a set-user file, and both count to the memory of the container |
| `--ulimit`, `--oom-score-adj`, `--cgroup-parent`, no `--pids-limit` or `--memory` | Not covered (SF-478) |
| `NET_RAW` of the default set; the default `bridge`; network driver options | Not covered (SF-479) |
| `ExtraHosts`, `Dns`, `Links`, `PortBindings`, `LogConfig`, `ReadonlyRootfs`, `GroupAdd`, `Init` | Not checked, and not a right over the machine or another application |

The three choices of the writer:

- A seventh engine call, "inspect a network of the container". Accepted. R-795 names no number of calls; Section 20.7
  of the proposal lists six, and the proposal says that the contract holds where they differ. The call is read-only
  and is needed for the network row. The same reasoning needs one more call for volumes (SF-490).
- A user name other than `root` is shown with the note that the shell can run as root. Accepted: it fails safe, and
  the program has no call that reads `/etc/passwd` of the container without starting a process. The number forms are
  not yet safe (SF-484).
- The contract names the branch `fix/terminal-systempaths`, not `DEF-NEW-` with `systempaths`. Accepted: that
  placeholder is defined on the defect branch only, and two merges number a placeholder each on its own, so the
  contract and the defect could get two numbers. When the defect branch lands on `dev`, the next change of K10 should
  replace the name of the branch with the number of the defect.

New contradictions from the corrections of SF-477 and SF-473: none in the contracts.
Section 20.4 of the proposal still has the approval at step 2; the proposal says that the contracts hold, so this is
not a contradiction. K-E5 keeps one open request of each kind for each account, so a second open in a second tab ends
the request of the first; this is a limit, not a fault.

#### SF-490: K10 Section 6.4.14 asks for a named volume with no driver options, but its closed list of engine calls has no inspect of a volume, and the inspect of a container does not show the options. Medium

The sentences (K10 Section 6.4.14): "a named volume of the same Compose project, with the driver `local` and no driver
options"; "makes only these calls: inspect the container; inspect a network of the container (for the rights above);
ask the state of a path of the container; create an exec; start an exec; resize an exec; inspect an exec".

What it is: the options of a volume are in the inspect of the volume only. The inspect of the container gives the
name, the driver and the path of the data of a volume, not its options. Thus the program cannot do the row with the
calls that the text permits. A builder who keeps to the list of calls and checks only what the inspect of the
container shows accepts a `local` volume with `type=none,o=bind,device=/`: a mount of the root of the host that can
be written. That is SF-408 again. The sentence "The program refuses the container when it cannot read one of the
fields that the list names" gives a reading that fails safe, but it names fields of `HostConfig`, and the options are
not one. The local terminal reads the options with `docker volume inspect` (`inspection.rs`, `check_mounts`), which is
a call outside the list.

Proof (Docker Engine 29.9.2): `docker volume create --label com.docker.compose.project=demo -o type=none -o o=bind -o
device=<a scratch folder> demo_data`; `docker create --label com.docker.compose.project=demo -v
demo_data:/var/lib/postgresql/data postgres:17`. The inspect of the container gives `Mounts=[{"Type":"volume",
"Name":"demo_data","Source":"/var/lib/docker/volumes/demo_data/_data","Driver":"local",…}]`,
`HostConfig.Mounts=null` and `HostConfig.Binds=["demo_data:/var/lib/postgresql/data"]`: no option. Only `docker volume
inspect demo_data` gives `{"device":"…","o":"bind","type":"none"}`. The container, the volume and the folder were
removed.

Effect, and who can cause it: a person who controls the hub, or a stolen session that passes D4 and D5, in a
permitted container that a program or a person made with such a volume, if the build reads the text one way.

The fix: add "inspect a volume of the container (for the rights above)" to the list of calls of "The exec", and to the
volume row: "the program reads the driver and the options with the inspect of that volume". A test makes a `local`
volume with `o=bind` and gets `more_rights`.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14 adds the inspect of a volume to the calls and refuses a volume with a driver other than `local` or with any option, with the test of `o=bind`. Code still to prove. Found by the second re-read (2026-12-10).

#### SF-478: The list of what is permitted reads no limit of resources: a container with `--ulimit rtprio=99`, a negative `OomScoreAdj`, a `CgroupParent` or no limit of processes passes. Medium

The sentence (K10 Section 6.4.14): "A field of `HostConfig` that the list does not name is not checked."

What it is: K10 Section 6.4.4 ("What the program adds, and the limits") gives each contained service a limit of
memory, of processes and of processors, and permits no `ulimits`, `oom_score_adj` or `cgroup_parent`. The list of
Section 6.4.14 reads none of `Ulimits`, `OomScoreAdj`, `CgroupParent`, `PidsLimit`, `Memory`, `NanoCpus` or
`CpuQuota`. The shell runs in the cgroup of the container and with its limits, so a container with no limit, or with a
wider one, gives the shell rights over the machine that a contained application does not have: a real-time priority
that takes the processors of the host, a fork bomb with no limit of processes, and a score that makes the kernel stop
the processes of the host first when memory is low.

Proof (Docker Engine 29.9.2): `docker create --label com.docker.compose.project=demo --mount
type=tmpfs,destination=/var/lib/postgresql/data --ulimit rtprio=99 --oom-score-adj=-1000 postgres:17`. The inspect
gives `Privileged=false`, `CapAdd=null`, `Devices=[]`, `SecurityOpt=null`, `NetworkMode=bridge`, `PidMode=""`,
`IpcMode=private`, `UTSMode=""`, `UsernsMode=""`, `CgroupnsMode=private`, `Runtime=runc`, `Sysctls=null`, 12 masked
and 5 read-only paths, one `tmpfs`: each row passes. It also gives `PidsLimit=null`, `Memory=0`, `OomScoreAdj=-1000`
and `Ulimits=[{"Name":"rtprio","Hard":99,"Soft":99}]`. In a container with the same `--ulimit rtprio=99`, `chrt -f 99
true` succeeds as uid 0. In a container with no such option it fails with "Operation not permitted". The containers
were removed.

Effect, and who can cause it: a person who controls the hub, or a stolen session that passes D4 and D5. The effect is
the availability of the machine (the daemon, SSH and each other application), not its root user.

The fix: add to the list: `Ulimits` is empty; `OomScoreAdj` is 0 or more; `CgroupParent` is empty. For a container
with no limit of processes or of memory (most adopted containers), either refuse it, or state the residual in K10
Section 6.4.14 and let the screen of the setting show "no limit of processes" for it. A test inspects a container
with `--ulimit rtprio=99` and gets `more_rights`.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14 refuses a non-empty `Ulimits`, an `OomScoreAdj` below 0 and a non-empty `CgroupParent`, with the test of `--ulimit rtprio=99`; no limit of processes or of memory is a residual that the screen of the setting shows. Code still to prove. Found by the second re-read (2026-12-10).

#### SF-479: A shell in an adopted container keeps `NET_RAW`, can be on the default `bridge`, and can be on a project network with driver options, which `contained` does not give. Low

The sentences (K10 Section 6.4.14): "`CapAdd` … each empty"; "`NetworkMode` is the default, `bridge`, `none` or a
network of the same Compose project"; "the program reads the label and the driver with the inspect of that network".

What it is: K10 Section 6.4.4 adds `cap_drop: [NET_RAW]` to each contained service, puts it only on networks of its
file, and permits only `driver` and `internal` on a network. The list checks that no capability is added, but not that
`NET_RAW` of the default set is dropped. It permits the default `bridge`, which each container that `docker run` makes
with no network shares. It reads the driver of a project network, not its options. Thus a root shell in a permitted
container can send raw packets and answer ARP for the address of a different container on the same network, and a
project network with `com.docker.network.bridge.gateway_mode_ipv4=routed` makes the address of the container
reachable from the network of the host with no published port.

Proof (Docker Engine 29.9.2): in `docker run --label com.docker.compose.project=demo postgres:17`, `CapEff` is
`00000000a80425fb`, which has bit 13 (`CAP_NET_RAW`); the inspect gives `CapAdd=null`, `CapDrop=null`,
`NetworkMode=bridge`. `docker network create --label com.docker.compose.project=demo -o
com.docker.network.bridge.gateway_mode_ipv4=routed h12r2demo_routed` gives `driver=bridge`, the label of the project,
and `options={"com.docker.network.bridge.gateway_mode_ipv4":"routed"}`: the network row passes. The container and the
network were removed.

Effect, and who can cause it: a person who controls the hub, or a stolen session that passes D4 and D5. The effect is
reach to the traffic and the services of other containers, as SF-477, not the root user of the machine.

The fix: require `CapDrop` to hold `NET_RAW` or `ALL`, or state `NET_RAW` as a residual in K10 Section 6.4.14 (most
adopted containers keep it); permit the default `bridge` only for a container with no Compose project; and require
the options of a project network to be empty.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14 permits the default `bridge` only with no Compose project and a project network only with empty driver options; `NET_RAW` is a residual that the screen of the setting shows. Code still to prove. Found by the second re-read (2026-12-10).

#### SF-484: The users `00`, `-0` and `0000:0` run as root and are shown with no note that the shell runs as root. Low

The sentences: K10 Section 6.4.14: "The user is root when it is empty or when its part before `:` is `root` or `0` …
only a number other than `0` is shown with no such note." K4 Section 14.2: `user` is "1 to 64 characters of
`A-Za-z0-9._-` and `:`".

What it is: the engine reads a number of the user as a number, so `00`, `-0` and `0000` are uid 0. Each has the form
of K4 Section 14.2. A builder who compares the text with `0` shows them with no note.

Proof (Docker Engine 29.9.2): `docker run --rm --user <u> --entrypoint id postgres:17 -u` prints `0` for `00`, `-0` and
`0000:0`.

Effect: the screen does not say that the shell runs as root. The check of the rights is the control; this is the
honesty of the screen.

The fix: "Only a part before `:` that is one or more digits, with no sign, and whose value is not 0 is shown with no
note; each other form shows the note." A test has `00`, `-0` and `0000:0`.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14 shows no note only for digits with no sign and a value other than 0, with the test of `00`, `-0` and `0000:0`. Code still to prove. Found by the second re-read (2026-12-10).

#### SF-471: An anonymous volume of the image fails the volume row, so most adopted containers need "Terminal with more rights", which skips each row. Note

The sentence (K10 Section 6.4.14): "a named volume of the same Compose project".

What it is: when an image declares `VOLUME` and nothing is mounted at that path, the engine makes a volume with a name
of 64 hexadecimal characters, not of the project. The row refuses it. Many images do this (for example `postgres:17`
at `/var/lib/postgresql/data`). The administrator then puts the container in "Terminal with more rights", which skips
each row, also the rows that keep the root user of the host.

Proof (Docker Engine 29.9.2): `docker create --label com.docker.compose.project=demo postgres:17` gives one mount
`{"Type":"volume","Name":"341a5326…","Driver":"local",…}`. The container and its volume were removed.

The fix: also permit a volume that the engine made for the container (the label `com.docker.volume.anonymous`), with
the driver `local` and no options; or let "Terminal with more rights" skip only the rule that the screen shows.

State: Open: closed by text (2026-12-10): K10 Section 6.4.14 permits an anonymous volume that the engine made (`com.docker.volume.anonymous`), with the driver `local` and no option. Code still to prove. Found by the second re-read (2026-12-10).

## The security review of the setter of the consent at the machine (task H21, SF-391, 2026-12-05)

Scope: commit `1802d8e4c` on the branch `hosted/routes-machine-consent`: the setting "Public ports" of the applications program and its settings writer, the command `PublicPorts` of the socket, the claim member `publicPorts` of the daemon, the hub (`work/routes/consent.rs`, migration 1063) and the close of open connections in the route proxy. Read by a reviewer separate from the writer. Only two writers of `machine_consent` exist, both reached only from `jobs::claim_in` with an authenticated device, and each is filtered on that device. No High finding.

### SF-466: A claim with no member `publicPorts` keeps the consent, so a withdrawal can take 10 minutes. Medium

Requirements: K10 Section 4 (version 0.8); R-828.

What it is: K10 reads a missing member as an empty list. The code reads it as "no change", because the claims of models and threads do not carry it. The daemon sends the member only in a hosting claim, and it sends a hosting claim only when it offers work.

Where: `crates/daemon-core/src/wire/work/claim.rs`, `crates/daemon/src/runtime/source_work/claiming.rs`.

Effect, and who can cause it: The administrator runs `--not-public` or turns "Manage applications" off; the route serves until the consent is 10 minutes old. It fails closed after that (`Route::waits`).

The fix to make: The operator chooses: write "no member, no change; lost after 10 minutes" in K10, or the daemon sends a hosting claim at each poll when it is paired. The question is OD-NEW-routeabsent in [hosted-applications-plan.md](plans/hosted-applications-plan.md).

State: Corrected on the branch `hosted/routes-machine-consent`. R-827 (operator, 2026-12-05: A and B) writes "no member, no change" in K10 Section 4, and the daemon sends a claim with the member at each poll while the applications program is there (`claiming.rs`), so a withdrawal reaches the hub at the next poll. Found by a separate reviewer on 2026-12-05.

### SF-468: The audit entry of a lapse named the address of the device whose claim ran it. Low

What it is: `lapse` runs for all devices inside any claim. Its entries carried the address of the claiming device, also for a route of a different device.

Where: `crates/hub/src/work/routes/consent.rs`.

The fix: A lapse is written with the address of the hub and the message "lost: no claim renewed it".

State: Corrected on the branch `hosted/routes-machine-consent`. Found by a separate reviewer on 2026-12-05.

### SF-467: The check for the socket of the engine missed short mounts, other sockets and folders above the socket. Low

What it is: The report refused only a long mount whose source was the engine socket or ended with `docker.sock`. The hub's record of the application (SF-331) is a second barrier.

Where: `crates/anima-applications/src/control/public.rs` (`is_engine`).

The fix: A mount in the short form is read as holding the engine; a source that is the socket, a folder above it, or any `.sock` file holds it.

State: Corrected on the branch `hosted/routes-machine-consent`. Found by a separate reviewer on 2026-12-05.

### SF-470: Two runs of the settings writer at one time can lose one change. Low

What it is: `set_public` reads, changes and writes the settings file with no lock. The write is atomic and refuses links.

Where: `crates/anima-applications/src/settings/setup.rs`.

Effect, and who can cause it: Only the administrator runs the writer. A lost change is visible in the settings, and a lost `--not-public` leaves a port public that the administrator withdrew.

The fix to make: A lock on the settings folder around the read and the write.

State: Open. Found by a separate reviewer on 2026-12-05.

### SF-469: A table read between the check of a connection and its watch was missed. Low

What it is: The watch of a connection started after the route was checked, so a withdrawal in that time closed the connection one table read late. UDP flows end when their listener stops; no test covers that.

Where: `crates/route-proxy/src/withdrawal.rs`.

The fix: The watch checks the route once when it starts, after the first table read.

State: Corrected on the branch `hosted/routes-machine-consent`; the UDP test is not written. Found by a separate reviewer on 2026-12-05.
## The accepted risks of the GitHub provider for runners (task B2, 2026-12-06)

Scope: the section "The GitHub provider for runners (task B2; draft for a ruling, OD-W56)" of
[projects-and-builds-plan.md](plans/projects-and-builds-plan.md), as ruling R-757 of
[rulings.md](rulings.md) approved it. Nothing is built. The two entries record the risks that the operator
accepted against the recommendation of the draft, with the reason "Single operator".

### SF-424: A runner function uses an installation token with each permission of the App on each repository. Medium

Requirements: PRO-049; PRJ-017, PRJ-039; K-E1 Section 7; LOG-007; question a of OD-W56.

Where: the runner functions of task B2 (`register_runner`, `RemoveRunner` and the reads of runners), when they
are built in the hub and in `crates/providers/github/`.

What it is: GitHub has no permission for runners alone, so a registration needs Administration, write. The
runner functions use the installation token of K-E1 Section 7, which carries each permission of the App on each
repository of the installation: Administration, Contents, Workflows and the others, write (F3 and F4 of the plan).
A token narrowed to one repository and to the one permission of the function (option A) was not taken.

Effect: a person who gets the token from hub memory, for the rest of its hour, can remove each repository of the
installation, remove its branch protection and rule sets, add a collaborator or a deploy key, and change its code
and its workflows. With option A, the same leak reaches one repository and the Administration permission only.
Only a person who can read the memory of the hub, or a fault that writes the token out, can cause it.

Mitigation now: the token lives in hub memory only, at most 1 hour; it is never written to the database or to a
log, it has no `Debug`, and its header is marked sensitive (K-E1 Section 7). The hub sends it only to GitHub. The
JIT configuration that leaves the hub to a machine is not the token (Section B2.5 of the plan). The checkout token
of K10 stays narrowed. The same installation token is already used by each live read and change of today.

The correction: none. A later ruling can take option A: a scope argument for `ask`, `change` and
`register_runner`, and a narrowed mint in K-E1 Section 7.

State: Accepted (R-757). The operator, 2026-12-06, relayed: question a, option B, "Single operator".

### SF-423: On a private repository whose owner lets fork pull requests run workflows, the job of a fork runs on a machine of Anima. Medium

Requirements: PRO-049, PRO-070; K10 Section 6.2; question c of OD-W56.

Where: the check before each registration (Section B2.7 of the plan), when it is built in the hub.

What it is: the hub refuses a runner for a public repository only. For a private repository, it does not read
`run_workflows_from_fork_pull_requests` before a registration: the settings of the owner decide (option C). A
warm runner takes the next job that GitHub gives it, and the author of a fork controls the workflow file of the
pull request (F20 of the plan).

Effect: when the owner turns on the fork setting of a private repository, a person who can fork that repository
can make a pull request whose steps run on the machine of Anima, as the user of the runner. GitHub gives that job
a write token or the secrets of the repository only if the owner also turned those settings on (F21). GitHub warns
against a self-hosted runner on a private repository that persons can fork (F22). A JIT runner does one job, but
GitHub does not clean the machine.

Mitigation now: only persons with access to the private repository can fork it. The fork setting is off unless
the owner turns it on, and GitHub can also require approval for such a job (F21). The JIT runner is removed after
its one job (Section B2.6 of the plan). The screen of PRO-044 can show the setting.

The correction: none. Option A of question c (no runner while the setting is on) stays possible in a later
ruling; it adds the read of the setting before each registration and in each clean-up.

State: Accepted (R-757). The operator, 2026-12-06, relayed: question c, option C, "Single operator".
## The security review of a Compose file from a repository (task H23, HOST-039, 2026-12-04)

An independent reviewer read the diff of the branch `hosted/h23-repo-source` and the ruling R-760, not the reasoning of the session that
built it. It found two High, three Medium and three Low findings. It found sound: the refusal of each API key and each
agent request for the three mutations; the binding of an application to one device; the exception of the hub actor in
the admission, which covers only `ApplicationApply`; the path and the commits in each GitHub request; the apply of the
exact text that was checked, at the commit that was read; and the environment file, which is sealed and is in no
answer, entry of the audit trail, log or error.

### SF-427: A YAML escape makes a new variable that the hold for a new variable did not see. High

Requirements: HOST-039; R-760 (c).

What it is: The names that a file refers to were read from the raw text, but the rules fill the scalars after YAML
decoded them. A double-quoted `\x24{DB_PASSWORD}`, or `$` and an escaped line break before `{DB_PASSWORD}`, is no
reference in the raw text and is `${DB_PASSWORD}` after decoding.

Where: `crates/compose-rules/src/variables.rs` (`referenced`).

Effect, and who can cause it: A person who can push to a followed branch under AUTO. Effect: a value of the operator's
environment file goes into a command or a label with no hold.

Mitigation now: `referenced` also reads each scalar and each key as YAML decodes it. A test has both escapes.

State: Open (corrected on the branch `hosted/h23-repo-source`).

### SF-429: An application that the operator removed came back at the next commit of its branch. High

Requirements: HOST-014; HOST-039.

What it is: A removal that ended well unbinds the application from its machine, but its source stayed. The next check
of the branch queued an apply, and the apply bound the application again.

Where: `crates/hub/src/work/jobs/application_apply.rs` (`enqueue`); `compose_source/applying.rs` (`installed`).

Effect, and who can cause it: A person who can push to the branch. Effect: a removed application is installed again
with no action of the operator.

Mitigation now: An apply that the hub asks for is refused when the application is not bound to its machine. The check
of a branch, `setApplicationFollow`, `applyPendingSource` and a new install forget the source of an application that is
not bound. The source is forgotten at the next of these, not in the transaction of the removal, because the jobs domain
does not write the tables of projects.

State: Open (corrected on the branch `hosted/h23-repo-source`).

### SF-431: The check of a branch applied a commit from a source that the operator changed during the check. Medium

Requirements: R-760 (b), (d).

What it is: A round reads up to 200 sources, then reads GitHub for each in turn. The move to the new commit compared
only the commit. A source that the operator set to PINNED, or installed again with a different path or environment file,
during the round, was applied as it was read.

Where: `compose_source/store.rs` (`advance`).

Effect, and who can cause it: A person who can push to the branch, while the operator acts. Effect: an apply that the
operator had stopped.

Mitigation now: For the hub, the move also needs AUTO, no held change and the same `updated_at` as at the read.

State: Open (corrected on the branch `hosted/h23-repo-source`).

### SF-430: Under REVIEW, `applyPendingSource` applies the commit that waits at the call. Medium

Requirements: R-760 (b).

What it is: `applyPendingSource(applicationId)` names no commit. Between the read of the commit that waits and the call,
a check of the branch can put a newer commit in its place.

Where: `compose_source/graphql.rs` (`apply_pending_source`).

Effect, and who can cause it: A person who can push to the branch. Effect: a commit that nobody read is applied. The
rules and the holds still apply to it.

Mitigation now: None. The correction is an argument with the expected commit, which changes K1.

State: Accepted by the operator on 2026-12-05 (R-759, "No, accept risk"; reason: "Single operator"). K1
does not change.

### SF-428: The apply was queued before the source was recorded. Medium

Requirements: HOST-039.

What it is: The apply is queued in its own transaction and the source is written after it. A source of the same
application on a different machine refused the write after the apply was queued.

Where: `compose_source/graphql/install.rs` (`queued`).

Effect, and who can cause it: The operator, after a removal. Effect: an apply runs and its answer is an error.

Mitigation now: The install reads the source of the application first and refuses a source on a different machine
that is still installed; a source of a removed application is forgotten first. A race between two installs remains.

State: Open (corrected on the branch `hosted/h23-repo-source`).

### SF-432: A symbolic link in the repository leads the read of the Compose file to a different file. Low

Requirements: R-760 (g).

What it is: GitHub answers a request for a symbolic link to a file with that file. A `compose.yaml` that links to `.env`
was read as the Compose file.

Where: `compose_source/reading.rs` (`file_at`).

Effect, and who can cause it: A person who can push to the repository. Effect: the hub reads a `.env` file; the rules
most likely refuse it as Compose.

Mitigation now: A file whose name is not the name that was asked for, or whose path is an environment file, is refused.

State: Open (corrected on the branch `hosted/h23-repo-source`).

### SF-426: The check of each branch used too much of the GitHub allowance. Low

Requirements: HOST-039.

What it is: The read of the head asked for a page of 100 commits. 200 sources and up to three reads each every
5 minutes is up to 7,200 requests an hour, above the 5,000 of one account. Two sources of one branch are read twice.

Where: `compose_source/reading.rs` (`head`); `compose_source/follow.rs`.

Effect, and who can cause it: The operator, with many sources. Effect: other reads of GitHub wait for the allowance.

Mitigation now: The head is one commit. One read for each repository and branch is not built.

State: Open (the read of the head is corrected on the branch `hosted/h23-repo-source`).

### SF-425: An AI agent with the `anima` command and a login token can switch AUTO on. Low

Requirements: R-760 (e); D-23.

What it is: The hub refuses a request that says it comes from an agent, but an agent that uses the login of the `anima`
command and does not say so cannot be told apart.

Where: `compose_source/graphql.rs` (`signed_in`).

Effect, and who can cause it: An AI agent with a shell on the operator's computer. Effect: AUTO is switched on.

Mitigation now: The ruling allows a login token. The command shows the warning.

State: Accepted by the operator on 2026-12-05 (R-759, "Keep as ruled"; reason: "Single operator").
## The security review of the Linux jobs (task W4, 2026-12-05)

The task brief of W4 asks for a security review of the final diff of the branch `daemon/w4-linux-jobs`. A separate reviewer agent did it; it got the code, the design of Section 4 of the W2 isolation record and PRO-064 to PRO-070, and no opinion of the session that wrote the code. It found no defect of high severity that it could prove by reading. The branch corrects these findings before its merge, with tests: the jobs program lowers the limits that the daemon sends to the limits of its own settings, so a process of the user of the daemon cannot give a job a time with no end; the measure of the disk runs on a thread of its own; a failed accept of the socket does not end the program; `jobs on` stops when `/etc/subuid` or `/etc/subgid` cannot be read; `jobs off` removes `/var/lib/anima-jobs` with each folder and container that a killed program left; the daemon sets the flag `unclean` also when the hub takes no later report; a report that the hub refuses as not valid does not keep a `build` past its lease; the unit gives the jobs a low weight of processor and disk. The entries below are the findings that stay. Each is Open; only the operator closes one.

What the reviewer found sound: no secret on a command line or in a log, and the token and the JIT configuration are hidden in the lines of a job; the socket takes the user of the daemon only, and the daemon checks that the peer is the user `anima-jobs`; each value of the hub is checked before it reaches the script, an argument of podman or a path; each queue has a limit; the container drops each capability, has `no-new-privileges`, a root file system that cannot be written, the default seccomp profile and one bind mount; the removal follows no link; the switch, the list and the log of the machine are private files in the daemon folder, which the unit hides.

A second read of the corrections (2026-12-05), by a separate reviewer agent that got the corrections and the findings only, judged SF-420 closed and the four other corrections partly closed, and found nine gaps in them. Commit `2462148dd` corrects each, and commit `8c6e46b84` finishes three of them after a third read: `jobs on` refuses a link beside the daemon program and checks the real folder of the daemon program; the file system of the job folders reserves its whole size at the start of the unit, and `jobs on` says so; the steps of each job wait until the program has checked the cgroup of its container; the root step denies the network of each public interface too; the program asks both STUN servers and the rule denies each answer; the runtime keeps no log of the output of a container; `ready` checks the network rule before the cgroup; a `prepare` needs a `ready` of its own that was ready, less than one minute before; the unit and the step of the file system unmount lazily. A third read of commit `2462148dd`, by the same reviewer, judged F1 and F5 to F9 closed and found five more points; commit `8c6e46b84` corrects three, and a fourth read judged them closed: `mkfs.ext4` runs with `-E nodiscard`, which keeps it from punching holes in the reserved file, and the reserve uses `posix_fallocate`; the steps of each job wait at a gate until the program has checked the cgroup of the container, so no step of the job runs before the check; `jobs on` reverts the network rule of an earlier start, so that the root step sets it again with the networks. What stays: a name server that gives a wrong address for both STUN servers can hide the public address of the router, and a router with more than one public address shows the servers only one of them (the probe still proves each address that it has); the root step denies the network of each interface, not a wider network of the provider (a delegated IPv6 `/56`, or neighbours of a `/32`); a program of the user of the jobs could leave its own addresses out of a request, but the root step adds the addresses of the computer that it reads itself; a file system that copies on write (Btrfs) does not keep the reserve; after a lazy unmount, a process that outlives the unit and holds the old file system keeps its space until it ends; the tests run the check of the cgroup with the root cgroup as the unit, so the place of a container under the unit, a runtime with no log, `systemctl set-property` on systemd 249 and an unmount while a process holds the file system need a real machine (HT-312).

### SF-422: A job can reach the public address of its machine or of its router

Requirements: PRO-064; task W4. Severity: Medium (reviewer: medium-high).

What it is: `IPAddressDeny` of the unit denies the loopback, the private, link-local and carrier ranges, `fc00::/7` and the addresses of the hub. It does not deny a public address of the computer, or the public address of a router that forwards ports to the LAN.

Where: `crates/daemon/units/anima-jobs.system.unit`; `crates/daemon-core/src/work/container.rs` (the network options of the container).

Effect, and who can cause it: The author of a job. On a computer with a public address, a service that listens on each address answers the job; behind a router with hairpin NAT, a forwarded service of the LAN answers. That breaks the rule of PRO-064 that a job reaches nothing of the computer or the LAN.

Mitigation now: none in the code. Step 4 of HT-312 records what a job reaches. A correction needs a decision of design: deny the addresses of the computer at each `ready`, or allow only public ranges with the addresses of the computer and of the router left out.

Correction (R-748, the first option): at each `ready` the jobs program reads the public addresses of each interface of the computer and the public address of its router (one STUN request to a public server; no answer, no job), and proves with the probe that the rule denies each of them and each address of the hub. The second read: the program asks both STUN servers and the rule denies each answer; the root step denies the network of each public interface too (up to an IPv4 `/8` and an IPv6 `/16`); a `prepare` needs a `ready` of its own that was ready, less than one minute before; `ready` checks the network rule before the cgroup. The third read: `jobs on` reverts the rule of an earlier start, so that the root step sets it again whole. When it does not, the program writes the addresses to `/run/anima-jobs/deny`; the path unit `anima-jobs-deny.path` starts the root step `anima-jobs deny`, which reads only a plain file of at most 4 KiB, takes at most 16 public addresses from it, adds the addresses of the computer that it reads itself and the addresses of the hub in the settings, and sets `IPAddressDeny` of the unit for this boot (`systemctl set-property --runtime`), always with the fixed ranges first. The program can add to the rule, never remove from it. Tests: `crates/anima-jobs/tests/it/rules.rs` (the public addresses, the networks of the interfaces, the request, the rule, the STUN answer) and `crates/anima-jobs/tests/it/socket.rs` (no isolation with no `ready` of its own). Steps 3 and 4 of HT-312 check the rule of the unit.

State: Open. Built on the branch `daemon/w4-linux-jobs` in commits `5a5c1ee53`, `2462148dd` and `8c6e46b84`, pending HT-312.

### SF-420: The network rule denies the hub by the addresses of the day of `jobs on`

Requirements: PRO-064; task W4. Severity: Low (reviewer: medium-low).

What it is: `jobs on` resolves the name of the hub and writes its addresses in the drop-in `hub.conf`. A hub behind a CDN or with changing addresses has addresses that are not in the drop-in.

Where: `crates/daemon/src/units/jobs.rs` (`drop_in_text`), `crates/daemon/src/units/jobs/offer.rs` (`hub_addresses`), `crates/daemon/src/runtime/jobs.rs` (`hub_addresses`).

Effect, and who can cause it: The author of a job can reach a new address of the hub. A job holds no token of Anima (PRO-006), so it reaches only what an anonymous person reaches. When the addresses change, the probe of the jobs program fails and the machine takes no job until `jobs off` and `jobs on`: it fails closed.

Mitigation now: the probe at each `ready` refuses jobs when an address of the hub that the daemon resolves is not denied.

Correction: with R-748 the addresses of the hub that the daemon resolves before each job go into the request of the rule, and the root step adds them; the addresses of the day of `jobs on` stay in the settings as a floor. The drop-in `hub.conf` is gone.

State: Open. Built on the branch `daemon/w4-linux-jobs` in commits `5a5c1ee53`, `2462148dd` and `8c6e46b84`, pending HT-312.

### SF-419: The disk limit of a job is a watch, not a quota

Requirements: K10 Section 3; PRO-066; task W4. Severity: Medium.

What it is: The program measures the folder of the job each 10 seconds and stops the job above its limit. A file that the job deletes while it holds it open is not counted, and empty files and folders count no bytes, so a job can fill the file system of `/var/lib` or use each inode before a measure sees it.

Where: `crates/anima-jobs/src/folder.rs` (`bytes_under`), `crates/anima-jobs/src/attempt.rs`.

Effect, and who can cause it: The author of a job. Effect: a full file system for the computer until the job ends; the clean-up then frees it.

Mitigation now: the measure runs off the tasks of the program, so a deep folder does not hold back a stop or the limit of time. A quota needs a file system with a limit for the jobs (a project quota or a mount with a size).

Correction: at each start of the unit, root (`ExecStartPre=+`, `anima-jobs disk`) makes a new ext4 file system in a file of root in `/var/lib/anima-jobs-disk`, the size of the disk limit of the machine and at most three quarters of the free space, mounts it `nosuid,nodev` and gives its root to the user of the jobs; the job folders are on it, and the unit unmounts it after the program. A job that fills it, or uses each inode, fills only that file system; the measure of each 10 seconds still ends the job at its own lower limit. The second and third reads: the step reserves the whole size on the disk at the start (`posix_fallocate`, and `mkfs.ext4 -E nodiscard`, which keeps the reserve), so that the free space that it measured stays the jobs' while the unit runs, and `jobs on` says so in its question; the unit and the step unmount lazily, so that a process that holds the file system does not stop a restart. Tests: the size in `crates/anima-jobs/tests/it/rules.rs`. Steps 1, 5 and 6 of HT-312 check the mount.

State: Open. Built on the branch `daemon/w4-linux-jobs` in commits `5a5c1ee53`, `2462148dd` and `8c6e46b84`, pending HT-312.

### SF-416: `jobs on` copies files that the person can change while it waits for the answer

Requirements: PRO-065; R-327; task W4. Severity: Medium.

What it is: `jobs on` writes the unit, the drop-in, the settings and the resolver file to private temporary files of the person, and copies them and the program beside the daemon program with `sudo install` after the question in the terminal. A program of the person can change a temporary file or the program before the copy.

Where: `crates/daemon/src/units/jobs/offer.rs`, `crates/daemon/src/units/jobs.rs` (`on_steps`).

Effect, and who can cause it: A program that already runs as the person, with no sudo. Effect: root installs a unit or a program of that program's choice. Such a program can also wait for any later `sudo` of the person, so the step adds a path and not a new class of attacker. The admin step of the model launcher (R-327) has the same form.

Mitigation now: the temporary files are private to the person (mode 0600); the commands are fixed and shown before the question.

Correction: `jobs on` writes no file. It refuses when the jobs program beside the daemon program, or a folder above it, is not of root or can be written by others (the check of the system unit of the daemon, MET-019); root installs that program, and then runs the installed program with `setup <user ID of the daemon> <addresses of the hub>`, which writes the settings, the resolvers and the three units from the texts that it holds, each through a new file with no link and a rename. The second read: `jobs on` takes the program in the real folder of the daemon program, refuses a link there, and checks that folder and each folder above it. Tests: `sf_jobsadmin_on_makes_the_user_its_range_and_the_unit_with_fixed_commands_only` (`crates/daemon/src/units/jobs/tests.rs`) and `sf_jobsadmin_setup_writes_each_file_from_the_texts_of_the_program` (`crates/anima-jobs/tests/it/rules.rs`). Step 1 of HT-312 checks the refusal.

State: Open. Built on the branch `daemon/w4-linux-jobs` in commits `5a5c1ee53`, `2462148dd` and `8c6e46b84`, pending HT-312.

### SF-417: The limits of memory and processes may not hold in the cgroup of the unit, and a job has no limit of processor

Requirements: K10 Section 3; PRO-066; task W4. Severity: Medium (the first part needs a run on a real machine).

What it is: The unit has `Delegate=yes`, and podman makes the cgroup of each container with `cgroupfs` under the cgroup of the unit, where the program itself runs. With cgroup v2 a cgroup that holds a process cannot give the memory and pids controllers to its children, so `--memory` and `--pids-limit` may not hold, or each start may fail. The container has no limit of processor.

Where: `crates/daemon/units/anima-jobs.system.unit`, `crates/daemon-core/src/work/container.rs`.

Effect, and who can cause it: The author of a job. Effect: a job uses each byte of memory or each process of the computer, or each processor, and the daemon and the computer slow down.

Mitigation now: the unit gives the jobs a low weight of processor and disk (`CPUWeight=20`, `IOWeight=20`). Step 5 of HT-312 reads `memory.max` and `pids.max` in a running job. If they are `max`, the unit needs `DelegateSubgroup=supervisor`, tested on a real machine.

Correction: before its first thread, the program moves itself to the child `supervisor` of the cgroup of its unit and gives the `memory`, `pids` and `cpu` controllers to the children (the work of `DelegateSubgroup=`, which systemd before version 254 does not have); it does not start when it cannot, and `ready` checks the controllers before each job. Measured on `pop-os` (2026-12-05) before the change: without the move, the runtime puts each container outside the cgroup of the unit. Each container has `--cpus` of each processor of the computer but one. The second and third reads: the steps of each job start with a gate that waits for a file of the program; the program reads the cgroup of the process of the container, writes that file only when the cgroup is below the unit, is not the cgroup of the program, and has a limit of memory, processes and processor above it, and else ends the job with `isolation_failed`. Tests: the cgroup rules in `crates/anima-jobs/tests/it/rules.rs`, and the cgroup of a job in `crates/anima-jobs/tests/it/rules.rs`, and the real-container test reads `memory.max`, `pids.max` and `cpu.max` in a job and runs each job through the gate and the check of its cgroup, with the root cgroup as the unit (`crates/anima-jobs/tests/it/main.rs`). Steps 1 and 5 of HT-312 check it in the unit.

State: Open. Built on the branch `daemon/w4-linux-jobs` in commits `5a5c1ee53`, `2462148dd` and `8c6e46b84`, pending HT-312.

### SF-418: The configuration of podman of the computer reaches each job

Requirements: PRO-064 to PRO-066; task W4. Severity: Low.

What it is: The program runs podman with the configuration files of the computer (`/etc/containers/containers.conf`, `mounts.conf`). An administrator or a package can add mounts, variables or devices there, and podman then gives them to each job.

Where: `crates/anima-jobs/src/podman.rs`.

Effect, and who can cause it: Only root writes these files, so no job and no daemon can cause it. Effect: a default of the distribution (for example the mounts of a subscription) reaches each job.

Mitigation now: the arguments of each container are fixed and name one bind mount. A correction sets `CONTAINERS_CONF` to a fixed file of Anima in the unit.

State: Open.

### SF-421: Small gaps of the jobs program

Requirements: PRO-064 to PRO-067; task W4. Severity: Low.

What it is: (1) The bytes of a secret pass through the buffer of the reader of the socket, which is not set to zero. (2) A job chooses its exit code, so it can make its result say `program_mismatch` or `isolation_failed`. (3) A connection of the user of the daemon that sends nothing has no time limit, so a program of that user can hold many open files of the jobs program. (4) The unit does not have `ProtectProc=invisible`, `ProtectKernelTunables`, `ProtectKernelLogs`, `RestrictSUIDSGID`, `LockPersonality` and `SystemCallArchitectures=native`; each needs a test with rootless podman first. (5) If the user `anima-jobs` ever gets a user manager of systemd, podman can put a process in `user.slice`, outside the network rule; the probe tests only the cgroup of the program. (6) The JIT configuration is in the environment of the runner, as the runner program reads it; the code of the job can read it, and it gives that job only.

Where: `crates/anima-jobs/src/frame.rs`, `crates/anima-jobs/src/attempt.rs`, `crates/anima-jobs/src/server.rs`, `crates/daemon/units/anima-jobs.system.unit`, `crates/daemon-core/src/work/steps.rs`.

Effect, and who can cause it: (1) a person who can read the memory of the program; (2) the author of a job, who changes only the result of its own job; (3) a program of the user of the daemon; (4) and (5) defence in depth; (6) the author of the job, for that job.

Mitigation now: (3) one attempt runs at a time and a failed accept does not end the program; (5) the user has no login and the admin step does not turn on lingering, and the program ends a job whose container is not in a cgroup below the unit (SF-417).

State: Open.

### SF-433: A failed lookup of the name of the hub leaves the hub out of the network rule

Requirements: PRO-064; tasks W4 and W4-mac. Severity: Low.

What it is: `hub_addresses` gives an empty list when the lookup of the name of an HTTPS hub fails. The readiness of the jobs program then holds with no address of the hub in the rule.

Where: `crates/daemon/src/runtime/jobs.rs` (`hub_addresses`, `may_claim`). The code is shared by the branches of W4 and W4-mac.

Effect, and who can cause it: The author of a job, when the lookup of the daemon fails and the lookup of the job succeeds. A job holds no token of Anima (PRO-006), so it reaches only what an anonymous person reaches.

Mitigation now: none in the code. Correction: for an HTTPS hub, an empty list means not ready. It is left to the branch of W4, which owns the function, so that the two branches merge with no conflict.

State: Open.

### SF-436: A native job may start a job of launchd that runs outside the sandbox profile while the job runs

Requirements: PRO-022, PRO-066, PRO-068; task W4-mac. Severity: Medium (not proved; the reviewer could not run it).

What it is: The profile starts from `(allow default)`, so a job can talk to launchd. It can probably submit a job to the domain of the build user (`launchctl submit` or `bootstrap user/<uid>`). launchd starts that job with no sandbox profile and with the groups of `initgroups`.

Where: `crates/daemon-core/src/work/native.rs` (`profile`), `crates/anima-jobs/src/native/clean.rs` (`end_processes`), `crates/daemon/src/units/native_jobs.rs` (`off_steps`).

Effect, and who can cause it: The author of a job. While the job runs, that process is still the build user, under the rule of the firewall and the walls of the user, but not under the profile: it reads what the build user may read, and writes where the build user may write (for example `/private/tmp` or `/Users/Shared`), which no clean-up empties.

Mitigation now: at each end of a job, before each claim and at `jobs off`, the program runs `launchctl bootout user/<uid>` before it ends the processes, also when no process runs, so that no job of launchd outlives the job. Step 5 of HT-322 records what `launchctl submit` does in a job. A correction needs a decision of design: deny the lookup of launchd in the profile (`mach-lookup`), and measure what Xcode and the runner then need.

State: Accepted by the operator (2026-12-07, R-763). The bootout stays the guard; the gap while a job runs is accepted until step 5 of HT-322 shows what `launchctl submit` does.

### SF-434: The build user may be in the group `staff` through a nested group

Requirements: PRO-068; task W4-mac. Severity: Medium (depends on the Mac).

What it is: On macOS, `staff` can hold `localaccounts` as a nested group, which can make each local user a member. A process of the build user that `initgroups` starts (launchd, `sudo`) then passes the home folders of the people that are `drwxr-x---` with the group `staff`.

Where: `crates/daemon/src/units/native_jobs.rs` (`account_steps`), `crates/anima-jobs/src/native/user.rs`.

Effect, and who can cause it: The author of a job, together with SF-436. The processes that the jobs program starts have no extra group (`setgroups` with no group), so the probe does not see it.

Mitigation now: each job process has only the group of the build user. At each `ready`, the program asks Open Directory (`dseditgroup -o checkmember`, which also reads nested groups) whether the build user is a member of `wheel`, `staff` or `admin`. When it is, or when the check cannot run, the machine is not ready and takes no job. Step 1 of HT-322 runs `dsmemberutil checkmembership` on a Mac.

State: Open.

### SF-437: The memory limit of a native job does not count compressed and swapped memory

Requirements: K10 Section 3; PRO-065; task W4-mac. Severity: Medium.

What it is: The program adds the resident memory (`ps -o rss`) of the processes of the build user every 10 seconds. Compressed and swapped memory is not in that number. The disk limit is also a watch of 10 seconds.

Where: `crates/anima-jobs/src/native/limits.rs` (`memory_bytes`), `crates/anima-jobs/src/native/attempt.rs` (`over_limit`).

Effect, and who can cause it: The author of a job can fill the swap or the disk of the Mac before the job ends, so that the Mac becomes slow for the person.

Mitigation now: the limit of processes and of the size of one file of the start shell; the end of the job at the next measure. A correction needs a decision of design: measure the physical footprint (`proc_pid_rusage`, which needs a crate with no `unsafe` in this workspace, or the program `footprint`), or set a memory limit of the kernel for the processes of the build user.

State: Accepted by the operator (2026-12-07, R-763) until task W4-mac-mem of [projects-and-builds-plan.md](plans/projects-and-builds-plan.md), which measures the physical footprint with `/usr/bin/footprint`.

### SF-435: The ID of the build user can be the ID of a later role account of macOS or of a user of a network directory

Requirements: PRO-068; task W4-mac. Severity: Low.

What it is: `jobs on` takes the lowest free ID from 400 to 499 in the local directory (`dscl .`). Apple adds role accounts in that range with some updates, and a network directory can have a user with the same ID.

Where: `crates/daemon/src/units/native_jobs.rs` (`IDS`, `free_id`), `crates/daemon/src/units/native_jobs/offer.rs` (`on`).

Effect, and who can cause it: An update of macOS or the administrator of a network directory. Two names with one ID share the files, the processes and the rule of the firewall of the build user.

Mitigation now: none in the code. A correction needs a decision of design: check the ID through each directory (`dscacheutil -q user -a uid`) at `on` and at each start of the program, or take a range that Apple does not use.

State: Open.

### SF-438: Names, ICMP, datagrams in and Bonjour still pass the network rule of a native job

Requirements: PRO-064; task W4-mac. Severity: Low.

What it is: (1) The lookup of a name goes through mDNSResponder, a process of root, to the resolvers of the LAN or of the VPN (the open decision of the resolver in the plan). (2) The rule denies TCP and UDP only, so ICMP reaches the LAN. (3) The rule denies new TCP connections in, but not datagrams in. (4) Through mDNSResponder, a job can announce and browse Bonjour services.

Where: `crates/daemon-core/src/work/native.rs` (`anchor`, `profile`).

Effect, and who can cause it: The author of a job can map the LAN by names, ping and Bonjour, can send data out through the resolvers of the LAN, and can get datagrams from the LAN.

Mitigation now: the rule of the firewall denies each TCP and UDP connection of the build user to the LAN, the VPN and the Mac. A correction needs the decision of the resolver (deny the socket of mDNSResponder in the profile, which stops each lookup of a name, or accept the resolver of the system), and a test of `pf` on a Mac for ICMP and for datagrams in.

State: Open.

## The security read of the code of bots (task TH198, 2026-12-08)

A separate reviewer agent read the code of bots at commit e5ff795a3 of `bots/integration` (THR-285). The record of the read, with the threat model, the nine findings, what the reviewer found sound and the risks that the operator accepts, is [th198-security-read.md](research/bots/th198-security-read.md). The entries below are the five findings of severity Medium or more. The findings of severity Low (the process group and the download of the installer, the fixed lines of the fence) are built in the same branch and are in the record only. Each entry is Open; only the operator closes one.

### SF-442: An install or a run of an agent on the hub runs as the user of the hub, with its secrets. Critical

Requirements: THR-264, THR-290, R-766; finding 1 of TH198.

What it is: the executor of the install (`install`) and the sign-in file of a run (`write_sign_in`) run in the process and the container of the hub, as its user.

Where: `crates/hub/src/fleet/bots/runner/install.rs`, `crates/hub/src/fleet/bots/runner/home.rs`, `deploy/compose.yaml` (the secrets and the socket of the VPN broker that the container of the hub mounts).

Effect, and who can cause it: the server of an install script, or a prompt that turns an agent with full access. Effect: the agent reads the key of the hub, the URL of the database, the keys of the object store and of the updater, and uses the socket of the VPN broker.

Mitigation now: no code of the hub outside the runner module calls `install` or `write_sign_in`, and `copyAgentSignInToHub` has no resolver. The test `th198_the_hub_process_runs_no_install_and_writes_no_sign_in_for_a_run` fails when one does.

Correction: R-771, decision 1: a runner service of its own, with its own user and volume, no secret, no route to the database and no socket of the broker. A separate lane drafts its contract.

State: Open.

### SF-440: An edited comment passes the gate under its first author. Medium

Requirements: THR-267, THR-268; finding 2 of TH198.

What it is: the REST list of comments names the author, not the account that last edited the comment. An account with write access can edit the comment of an account that is on "Who may ask".

Where: `crates/hub/src/fleet/bots/events/found.rs`, `events/read.rs`.

Effect, and who can cause it: an account with write access to the repository that is not on the list. Effect: a run with a prompt of that account.

Correction: a comment or an issue whose `updated_at` is later than its `created_at` starts nothing (`found::unedited`). TH193 applies the same rule to the item that it reads before a run, so the runner uses the text that the gate saw; a hash of the text would be a new column of K2. Tests: `th198_a_comment_that_was_edited_after_it_was_made_starts_nothing`, `th198_an_issue_whose_text_changed_after_it_was_opened_starts_nothing`.

State: Open. Built on the branch `bots/th198-fixes` in commit a34cc44b0.

### SF-441: Refused events of strangers fill the tables of bots and the audit with no limit. Medium

Requirements: THR-268, THR-280; finding 3 of TH198.

What it is: each refused event wrote a key in `bots.events`, a Refused trigger and an audit entry, and nothing removed them.

Where: `crates/hub/src/fleet/bots/events/taking.rs`, `events/gate.rs`.

Effect, and who can cause it: each account on GitHub, with comments on a public repository or failed runs of a fork. Effect: the database and the audit grow with no limit.

Correction: past 20 refusals of strangers for one bot in one hour, an event keeps its key only, with no trigger and no audit entry. An event older than two days starts nothing. The daily retention job forgets the keys of used events after three days and Refused triggers after 90 days. Tests: `th198_the_refused_events_of_a_stranger_are_bounded`, `th198_old_event_keys_and_old_refusals_are_forgotten`, `th198_the_refusals_of_strangers_past_the_cap_are_not_recorded`.

State: Open. Built on the branch `bots/th198-fixes` in commit a34cc44b0.

### SF-439: An AI agent with the token of the `anima` command can change who may ask a bot and the sign-ins of the hub. Medium

Requirements: THR-262, THR-268, D-23, MCP-004; finding 4 of TH198.

What it is: `setBotAskers`, `hubAgentSignIns` and `removeHubAgentSignIn` refused an API key and the declaration of an AI agent, but took the token of the command line. The declaration is voluntary.

Where: `crates/hub/src/fleet/bots/graphql.rs`, `graphql/sign_ins.rs`.

Effect, and who can cause it: an AI agent with a shell on the computer of the person. Effect: it adds its own account to "Who may ask", or reads or removes the sign-ins of the hub.

Correction: R-771, decision 2: the three roots refuse the token of the command line (`graphql/person.rs`); the three `anima` commands send nothing and say why; the home of a run holds no sign-in of Anima. Tests: `r_codev6i_the_token_of_the_command_line_cannot_use_a_root_of_the_person_in_the_app`, `r_codev6i_askers_and_the_sign_ins_of_the_hub_refuse_on_the_command_line`, `th198_the_home_of_a_run_holds_no_sign_in_of_anima`.

The K1 descriptions of the three roots say "a login or browser token" (R-771, decision 5). `copyAgentSignInToHub` keeps the command-line token (decision 3). No run gets a token of Anima in its home or its environment (decision 4): on the hub, `clear_anima_sign_in`; on a node, the daemon leaves out each `ANIMA_` name and value (`crates/daemon/src/threads/runner/login.rs`, test `r_codev6i_no_token_of_the_command_line_reaches_an_agent`), also for a start of remote Code.

What stays, accepted by the operator (R-771, decision 4): an agent on a computer of the person runs as that person, so it can read the token of the desktop app or of the command line in the key store or the configuration folder of the person, and use it. A marker that makes an agent of a run declare itself needs a change of THR-040, which forbids each `ANIMA_` variable for an agent.

State: Open. Built on the branch `bots/th198-fixes` in commit ea50f300a.

### SF-443: A copied sign-in on the hub outlives its source and its run. Medium

Requirements: THR-264, Section 6.15.2 of agent-threads.md; finding 5 of TH198.

What it is: the plain sign-in file of a run stays after the run; a refresh of the token by the agent program is not sealed again; the removal at a sign-out on the node has no caller; the deletion or the revocation of the source node kept the copy.

Where: `crates/hub/src/fleet/bots/sign_ins.rs`, `runner/home.rs`, `crates/hub/src/schema/device_removal.rs`.

Effect, and who can cause it: a person who removes a node expects its sign-ins to go. A copy that stays lets the bots of the hub run under an account that the person thinks is gone.

Correction of a part: the deletion of a node removes the copies that came from it in the same transaction, each with its audit entry (`device_deleted`). Test: `th198_a_copy_of_a_sign_in_goes_with_the_node_that_it_came_from`. Built in commit ea50f300a.

State: Open. The revocation of a token of a node, the reseal after a refresh, the removal of the plain file and the sign-out report are for the runner container lane and TH205 to TH207.

## The security review of the start that continues a session (task TH209, 2026-12-08)

A separate reviewer agent read the branch `sessions/th209-daemon-resume` at commit e519d717e and proved this finding with a failing test.

### SF-444: A resumed Codex thread did not keep the folder of Anima read-only. High

Requirements: THR-041, THR-040 (5), TH209 of [agent-threads.md](proposals/agent-threads.md) Section 6.16.1.

What it is: a start of the hub that continues a Codex session sends `thread/resume`. `Codex::resuming` dropped the folder that the sandbox keeps, and `thread/resume` carried only `"sandbox": "workspace-write"` over the folder of the thread. The profile that keeps the folder of Anima read-only was measured on `thread/start` only. A turn of a resumed thread sent no policy until the mode changed, and the policy of a turn cannot keep a folder in the folder of the thread read-only. The warning of the folder (`crates/daemon/src/threads/notice.rs`) said that Codex in Ask or Accept edits cannot write that folder, which was false for a resumed thread.

Where: `crates/daemon/src/threads/runner/codex.rs` (`resuming`), `crates/daemon/src/threads/runner/remote_code/launch.rs` (`remote_order`), `crates/agent-threads/src/drive/codex_in.rs` (`thread_resume`, `turn_start`).

Effect, and who can cause it: a person or a key that may start a thread on the node continues a Codex session in a folder that holds the folder of the daemon, for example the home folder, in Ask or Accept edits. The agent, or a prompt that turns it, writes the records and the approvals of Anima with no question.

Correction: fix 1, refuse until measured. `Codex::resuming` returns `ResumeRefused` when the folder of the thread holds the folder of the daemon and the mode runs in the sandbox of the folder. `remote_order` refuses such a start before the program starts (`Codex::continuing`). The runner log gets the fixed line "hub start refused: resume would leave the folder of Anima writable", with no folder and no session. The hub gets `refused`, as for each refusal before dispatch (K10 limits of TH209). A folder that is kept after the resume ends the start before `thread/resume` goes. A resume in a folder that does not hold the folder of Anima, a resume in Full access (which never has this protection, as a start in Full access) and a resume of Claude Code are not changed. Tests: `thr_041_a_resume_in_a_mode_of_the_folder_sandbox_in_a_folder_that_holds_anima_is_refused`, `thr_041_a_start_of_the_hub_that_resumes_codex_where_anima_is_refused_and_claude_is_not`, `thr_041_a_folder_kept_after_the_resume_ends_the_start_before_thread_resume`, `th209_a_resume_in_a_folder_with_no_folder_of_anima_sends_the_policy_of_its_mode`.

Open follow-up: fix 2, send the profile of THR-041 (`config`) on `thread/resume`, can replace the refusal only if step 8 of HT-344 shows that Codex honours it on a resume.

State: Open. The refusal is built on the branch `sessions/th209-daemon-resume`, in the commit that adds this entry.

## The security read of a session on the hub (task TH210, 2026-12-09)

A separate reviewer agent read the branch `sessions/th210-hub` at commit f89cd20e2 and proved each finding with a failing test. The record of the read, with the threat model and the two findings of severity Info, is [th210-security-read.md](research/bots/th210-security-read.md). Each entry is Open; only the operator closes one.

### SF-445: `answerAgentThreadRequest` takes a login that declares an AI agent. Medium

Requirements: MCP-005, item 3 of R-780; finding 1 of the read of TH210.

What it is: the root refused an API key, but took a login with the declaration `Anima-Actor: agent`.

Where: `crates/hub/src/fleet/agent_threads/graphql/remote.rs`.

Effect, and who can cause it: an AI agent with the login of the person. Effect: it answers a request of a program, also a request for its own action, on a node or on the hub.

Correction: the root refuses an actor of the kind Agent with `FORBIDDEN`. Tests: `th210_a_declared_agent_cannot_answer_a_request_on_the_hub`, `th210_a_declared_agent_cannot_answer_a_request_on_a_node`. A login that does not declare the agent stays a person (R-771, decision 4).

State: Open. Built on the branch `sessions/th210-hub` in commit e8118a404.

### SF-448: The frame of a command on the hub leaves before its receipt commits. Low

Requirements: K12 Section 7.4; finding 2 of the read of TH210.

What it is: the hub queued the frame `command` before the transaction of the receipt committed.

Where: `crates/hub/src/fleet/bots/runs/sessions/command.rs`.

Effect, and who can cause it: a quick runner. Effect: the `commandResult` finds no row and is lost, so the person sees a prompt as not delivered.

Correction: the receipt commits first, then the frame goes; a refused send marks the receipt in a second statement. Test: `th210_a_result_soon_after_the_send_is_recorded`.

State: Open. Built on the branch `sessions/th210-hub` in commit e8118a404.

### SF-446: A command on the hub names no launch that the database checks. Low

Requirements: K2 (migration 1087); finding 3 of the read of TH210.

What it is: a command on the hub has no device, so no foreign key tied it to a launch.

Where: `crates/hub/migrations/1087_agent_thread_hub_launches.sql`, `contracts/database.md`.

Effect, and who can cause it: a defect of the code of the hub. Effect: a command row names a launch that does not exist or a launch of a different placement.

Correction: a foreign key on (account, launch, placement) to `agent_threads.launches`. Test: `th210_a_hub_command_must_name_a_launch`.

State: Open. Built on the branch `sessions/th210-hub` in commit e8118a404.

### SF-447: The hub ends its orphan sessions after the runner can take a new session. Low

Requirements: R-780; finding 4 of the read of TH210.

What it is: the hub served the place of the hub before it ended the sessions of the hub before it.

Where: `crates/hub/src/fleet/bots/runs.rs`.

Effect, and who can cause it: a start of a session in the first moments after a restart of the hub. Effect: the new session is ended as an orphan.

Correction: `Starter::take_sessions` ends the orphans, then serves the place of the hub. Test: `th210_the_hub_ends_its_orphans_before_it_takes_a_session`.

State: Open. Built on the branch `sessions/th210-hub` in commit e8118a404.

## The security read of the wall of the one-click hub (task TH220, 2026-12-09)

A separate reviewer read the branch `runner/th220-one-click` at commit 01fcc3901 and proved each finding with a test. The
correction is commit 589d25299. The wall runs as the same account as the person: it is defence in depth, not a boundary
against a determined program of that account (K12 Section 14 of [hub-runner.md](../contracts/hub-runner.md), OD-THR160 of
[agent-threads.md](proposals/agent-threads.md)). Each entry is Open; only the operator closes one.

The read also found three Low points that are not entries. The hub read `daemon.json` with a look at the link and then an
open that follows a link and waits on a pipe; it now opens with `O_NOFOLLOW` and `O_NONBLOCK` and checks the open file
(test `r782_a_link_a_pipe_or_a_long_file_in_the_place_of_the_configuration_is_not_read`). The path of `bwrap` was fixed;
it is now looked up only in `/usr/bin`, `/bin` and `/run/current-system/sw/bin`, never on the `PATH` of a run. A run can
change the device in `daemon.json`, as the file is the person's: the hub then takes only a device that it holds with an
enrolled daemon, so the run can at most send the work of the hub to a different node of the same account. That last
point is recorded, not corrected.

### SF-449: The socket of the database in the runtime folder was not walled. High

Requirements: R-782; finding C1 of the read of TH220.

What it is: on Linux the socket folder of the hub is `$XDG_RUNTIME_DIR/anima`. The wall took the runtime folder from the
environment of the run, which has no `XDG_RUNTIME_DIR`, so it did not cover the socket. The database lets the person in
through peer sign-in as its superuser.

Where: `crates/daemon/src/threads/program/hub_root.rs`, `crates/anima-local-hub/src/members/this_computer.rs`.

Effect, and who can cause it: a program of a run on the hub. Effect: it reads and changes each table of the hub, also
the sealed sign-ins and the accounts.

Correction: `anima-local-hub` writes its root and socket folder into `one-click-hub.json` in the folder of the daemon;
the holder walls the whole `anima` folder and the whole `/run/user/<uid>`. Test:
`review_the_database_socket_in_the_runtime_folder_is_walled`.

State: Open. Built on the branch `runner/th220-one-click` in commit 589d25299.

### SF-450: A run could start a program outside the wall through systemd or launchd. High

Requirements: R-782; finding C2 of the read of TH220.

What it is: `systemd-run --user` and `systemctl --user` talk to the manager of the person through the bus in
`/run/user/<uid>`, and that manager starts the program outside the wall. On macOS, `launchctl` asks launchd the same.

Where: `crates/daemon/src/threads/program/hub_root/wall.rs`, `crates/daemon/src/threads/program.rs`.

Effect, and who can cause it: a program of a run on the hub. Effect: it runs a command with no wall, which reads the hub
root.

Correction on Linux: `/run/user/<uid>` is an empty folder in the wall, `DBUS_SESSION_BUS_ADDRESS` is removed, and the
wall has its own IPC and ends with the holder (`--unshare-ipc`, `--die-with-parent`). Test:
`r782_a_run_cannot_start_a_unit_of_the_person_outside_the_wall`. The run then has no agent of SSH and no key ring on the
session bus. A bus with an abstract address stays reachable, as the wall keeps the network of the person. On macOS the
services of launchd are not denied: the programs need many of them, and no profile that denies only the start of a job
was tested on a Mac. This part stays open with OD-THR160.

State: Open. Built for Linux on the branch `runner/th220-one-click` in commit 589d25299; macOS not corrected.

### SF-451: The wall took its folders from the environment of the run. Medium

Requirements: R-782; findings H1 and M1 of the read of TH220.

What it is: the wall found the hub from `HOME`, `XDG_DATA_HOME` and `XDG_RUNTIME_DIR` in the environment of the run. A
run can write a start file of the shell (`.profile`) that changes them for the next run, and a hub with a custom
`--root` or `--socket-folder` was never walled.

Where: `crates/daemon/src/threads/program/hub_root.rs`.

Effect, and who can cause it: a program of an earlier run. Effect: a later run starts with the wall over the wrong
folders.

Correction: the holder reads the folders only from `one-click-hub.json`, which `anima-local-hub` writes with the folders
that it really uses; the wall keeps that file read only. Test:
`review_a_profile_written_by_a_run_does_not_remove_the_wall`.

State: Open. Built on the branch `runner/th220-one-click` in commit 589d25299.

### SF-452: A renamed hub folder was read as no hub. Medium

Requirements: R-782; finding H2 of the read of TH220.

What it is: the wall was on only when a folder of the hub existed, so a run that renamed the folder turned the wall off
for the next run.

Where: `crates/daemon/src/threads/program/hub_root.rs`.

Effect, and who can cause it: a program of a run on the hub. Effect: the next run reads the hub root by its new name.

Correction: while `one-click-hub.json` exists, or after the holder read it once, a missing folder of it refuses the
start. Test: `r782_a_folder_of_the_hub_that_a_run_moved_refuses_the_start`. A run that renames the folder of the daemon
before the holder first reads the file, or a new holder after that rename, is not covered.

State: Open. Built on the branch `runner/th220-one-click` in commit 589d25299.

## Review of the DNS-01 issuer of task H22 (R-798)

A separate reviewer read the branch `hosted/h22-dns01-cloudflare` at commit 2c8f8b6e9 on 2026-12-10, against its merge
base with `dev`: `crates/hub/src/work/routes/certificates/` (`acme.rs`, `account.rs`, `authority.rs`, `cloudflare.rs`,
`dns01.rs`, `egress.rs`, `jws.rs`, `wire.rs` and the tests), `crates/hub/src/work/routes/store/account.rs`, the migration
`1063_routes_acme_account.sql`, `crates/hub/src/config/routes/certificates.rs`, `crates/hub/src/upkeep/routes.rs`,
`deploy/compose.yaml`, `deploy/README.md` and Section 12.5 of
[hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md). R-798 (item 4) asks for this read
before the real `Authority` is built; the branch already holds it, so this read comes after the build. The reviewer
proved the findings with tests in a detached worktree and did not commit them. Each entry is Open; only the operator
closes one.

The read confirms these claims of the builder. The token is read once from `ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE`, kept in
a `Secret` (zeroized on drop), goes only into a sensitive `Authorization` header, and is in no `Debug`, no error and no
log line. Each request is `https` only, with no redirect, no proxy, one lookup that is checked and then pinned (so a
second answer of DNS cannot move the connection), a body limit of 64 KiB and one deadline of 30 seconds. Each address
that the authority gives must be `https` on the host and port of the directory. An order must have exactly one
authorization. The leaf of the chain must name the name. The record name is made from the route name, never from an
answer of the authority, and a route name cannot start with `_`, so a person cannot aim a record at `_acme-challenge`
or `_anima` of a different name. A name outside the zone is refused before an order, and the round orders only for a
proven name after its `CAA` check. The record is removed after each order, a failed removal is tried again before the
next order, and a full list of 8 stops new orders. The registration takes one atomic `UPDATE`, at most one each hour,
and the key stays the same, so a second registration finds the same account. The JWS is correct: `jwk` only for
`newAccount`, `kid` after it, ES256 as `r || s` of 64 bytes, a thumbprint of the members in the order of RFC 7638, a
nonce used once and one new try on `badNonce`. The account key is sealed with a context that names the directory, so a
reader of the database cannot use it.

The read also found points that are not security entries:

- **The request of a certificate names a second subject.** `finalise` in `authority.rs` makes the request with
  `rcgen::CertificateParams::new`, whose default subject is `CN=rcgen self signed cert`. A real authority reads the
  common name as one more identifier, which is not a DNS name and not in the order, and refuses the request. Thus no
  real order can end. Test (not committed): the request that the scripted authority receives at `/finalize/1` has the
  subject `CN=rcgen self signed cert`. Correction: clear the distinguished name, or set the common name to the route
  name, before `serialize_request`. Needs before real use: yes.
- **Two branches take the migration 1063.** `hosted/routes-machine-consent` adds `1063_routes_machine_consent.sql` and
  this branch adds `1063_routes_acme_account.sql`. The file names differ, so git merges them with no conflict, but the
  two have the same version. The branch that lands second must take 1064 before either reaches a hub.
- **The contract is old.** `contracts/hub-domains.md` still says that `NotConfigured` is the only issuer of the hub.
- **The builder's open points stay.** The hub reads the record with the resolver of the system, not the servers of
  the zone. A record that Cloudflare makes, when its answer does not arrive, is not in the list (SF-462).

### SF-463: A Cloudflare token for a zone that several hubs share lets each of those hubs change the names of the others. High

Requirements: R-798, Section 12.4 and 12.5 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), SF-228, AC-D45.

What it is: A Cloudflare API token can have the permission `Zone.DNS` edit on one zone, but not on one name or one
record. The issuer gets a certificate only for a name inside its configured zone (`in_zone` in `dns01.rs`). On the pool,
the names that Anima gives are below one domain of Anima (Section 12.3, OD-HOST-30). For these names, each hosted hub
needs a token for that one zone, and that token can write each record of the zone: the `A` and `CNAME` records and the
`_anima` proof records of each other hub, and `_acme-challenge` of each name. The names of a customer are in the zone of
the customer, so the issuer refuses them (`OutsideZone`); a hosted hub then has no path to a certificate for them, unless
the customer gives a token for his zone to the hub. The code has no rule that stops one zone in more than one hub.

Where: `crates/hub/src/work/routes/certificates/dns01.rs` (`in_zone`), `cloudflare.rs`, `crates/hub/src/upkeep/routes.rs`
(`acme`); the plan of the cloud service, which gives the settings of a hosted hub.

Effect, and who can cause it: A person who gets control of one hosted hub process (a fault of the hub, the proxy or a
dependency), or who reads its secrets folder. Effect: he points the name of a different customer at himself, writes its
`_anima` proof and gets a certificate for it from any authority. That is a takeover across customers. Section 12.5 says
that the cloud service holds no key that asks for a certificate of the name of a customer; a shared zone token is
such a key in each hub.

Mitigation now: The ruling and the README name one hub with its own zone. Nothing in the code or in the plan of the
pool says that the zone is not shared.

Needs before real use: on the pool, yes. Do not give a hosted hub a token for a zone that a different hub or the cloud
service uses. Use a zone for each hub, or delegation: the name `_acme-challenge.<name>` is a `CNAME` into a zone that
only this hub writes (Let's Encrypt follows the `CNAME`), and the issuer writes into that zone, not into the zone of
the name. Decide in the plan how a hosted hub gets a certificate for a name of a customer. For a hub that a person
hosts with his own zone, this entry does not apply; SF-465 does.

State: Open. Found by a separate reviewer on 2026-12-10. Decided by R-808 (operator, 2026-12-10: a CNAME to a challenge zone of each hub). The hub side is built on the branch `hosted/h22-dns01-cloudflare` (commit 720269d0b): the settings `ANIMA_ROUTES_ACME_CHALLENGE_ZONE` and `ANIMA_ROUTES_ACME_CHALLENGE_ZONE_ID`, the hub follows the CNAME of `_acme-challenge.<name>` and writes the TXT record only in its challenge zone, and it refuses a missing CNAME or one that points outside that zone. The entry stays open until the cloud service makes the zone of each hub, its token and the CNAMEs (Section 12.9 of the proposal of stage 2).

### SF-465: The token of the zone can change each record of the zone, also the name of the hub. Medium

Requirements: R-798, SEC-004, LOG-007, DNS-003, Section 12.5 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

What it is: The hub needs to write one `TXT` record for each name, but the token can write each record of the zone.
The usual zone of a hub that a person hosts is the zone of its own name, which the service `certs` (lego) already
proves with the token `cloudflare_dns_token` (DNS-003, `deploy/compose.yaml`). The README does not tell the operator
to use a token different from that one, and the hub does not refuse a zone that holds its own name. Before this
change only `certs`, as root with a file of mode 0400, held a DNS token. Now the hub process, which reads requests of
the network, holds one in memory for its whole life.

Where: `crates/hub/src/config/routes/certificates.rs`, `crates/hub/src/upkeep/routes.rs` (`acme`), `deploy/README.md`
(the steps of "Certificates of the routes").

Effect, and who can cause it: A person who gets control of the hub process, or a reader of `deploy/secrets/routes/`.
Effect: he changes the address of the name of the hub and of each other name in the zone (mail, other services), and
gets a certificate for each one. With the same token he can keep this after the hub is repaired, until the operator
revokes the token at Cloudflare.

Mitigation now: The token is read from a file, sent only to `api.cloudflare.com` over TLS, and is not in a log, an
error or the database. The README asks for a token with one permission on one zone.

Needs before real use: Before the first order against the real authority: the README tells the operator to make a new
token for the hub, never to use `cloudflare_dns_token` again, and to revoke it when the hub is lost. Better: delegate
`_acme-challenge` of the names of the routes with a `CNAME` into a zone that holds nothing else, and give the hub a
token for that zone only (the issuer then needs a challenge zone apart from the zone of the names). Also refuse, or
warn of, a zone that holds the public name of the hub.

State: Open. Found by a separate reviewer on 2026-12-10. Corrected on the branch `hosted/h22-dns01-cloudflare`: the hub refuses a zone that holds its own public name unless `ANIMA_ROUTES_DNS_ZONE_HOLDS_HUB=true` (commit 720269d0b), and deploy/README.md says to make a separate token, never the token of the certificates of the hub, and to revoke it when it is lost (commit d443e284e).

### SF-461: The hub keeps a certificate whose key is not the key of its request. Low

Requirements: Section 12.5 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md), task H22.

What it is: `download` in `authority.rs` and `not_after` in `wire.rs` check only that the first certificate names the
name. They do not check that its public key is the key that `finalise` made, that it is not a certificate authority,
that it is valid now, or that the chain goes to a root. The test
`host_038_the_flow_issues_through_the_real_authority_with_one_fresh_nonce_each` already passes with a self-signed leaf
of a different key. Test (not committed): an issue against the scripted authority, whose leaf has a key of its own,
returns `Ok`.

Where: `crates/hub/src/work/routes/certificates/authority.rs` (`download`), `wire.rs` (`not_after`).

Effect, and who can cause it: An authority that the operator configured and that is hostile or faulty. Effect: the hub
stores a pair that cannot serve, marks the name as served until the date in that leaf, and orders no new certificate
before then. No secret leaves the hub.

Mitigation now: The directory comes only from the configuration of the operator, over TLS.

Needs before real use: no. Correction: compare the public key of the leaf with the key of the request, and refuse a
leaf with `CA:TRUE` or with a time of validity that does not include now.

State: Open. Found by a separate reviewer on 2026-12-10. Corrected on the branch `hosted/h22-dns01-cloudflare` (commit 720269d0b): the hub refuses a leaf whose key is not the key of its request, a leaf that is a CA, and a leaf that is not valid now; the request has no subject.

### SF-460: The requests to Cloudflare and to the authority permit private and VPN addresses. Low

Requirements: R-030, R-032, Section 12.3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

What it is: `egress.rs` says that the host is checked with the address policy of the hub, and the builder calls that a
check of private addresses. The policy is the one of the checks of devices (`fleet/targets.rs`): it refuses loopback,
link-local, metadata and `100.100.100.0/24`, but it permits `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`,
`100.64.0.0/10` and `fd00::/8`. Test (not committed): `AddressPolicy::default().permits` is true for `10.0.0.1`,
`172.16.0.1`, `192.168.1.1`, `100.64.0.1` and `fd00::1`.

Where: `crates/hub/src/work/routes/certificates/egress.rs` (`exchange`), `crates/hub/src/upkeep/routes.rs` (`acme`, which
gives `dependencies.policy`).

Effect, and who can cause it: A person who controls the answer of the resolver of the hub for `api.cloudflare.com`.
Effect: the hub opens TLS to a host on the VPN or the local network. TLS with the public roots then fails, so the token
does not leave; the risk is only that the second wall is not there.

Mitigation now: TLS with the roots of `webpki-roots`, the name in SNI, one lookup that is pinned, no redirect.

Needs before real use: no. Correction: give the egress of the certificates a policy that permits only global unicast
addresses, as Cloudflare and Let's Encrypt are on the public internet, and change the comment.

State: Open. Found by a separate reviewer on 2026-12-10. Corrected on the branch `hosted/h22-dns01-cloudflare` (commit 720269d0b): each address of Cloudflare and of the authority must be a public unicast address.

### SF-464: Nothing checks the owner, the mode or a link of the token file of the zone. Low

Requirements: SEC-004, Section 12.5 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

What it is: The README asks for `deploy/secrets/routes/cloudflare_token` with `root:10001` and mode `0440`. `bin/preflight`
checks the folder `updater/` (no link, folder `root:10001 0750`, files `0440` in group 10001, a warning for each other
file), but it does not check `secrets/routes/`. `bin/make-secrets` does not make the folder. The hub reads the file
that `ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE` names and follows a symbolic link.

Where: `deploy/bin/preflight`, `deploy/compose.yaml` (the bind of `./secrets/routes`), `crates/hub/src/upkeep/routes.rs`
(`std::fs::read`).

Effect, and who can cause it: An operator who makes the file with the default mode of his shell (often `0644`). Effect:
each local user and each container that can read the folder reads a token that can change the whole zone.

Mitigation now: The folder is mounted read-only into the hub only.

Needs before real use: yes, a small one. Add `secrets/routes/` to `bin/preflight` with the rules of `updater/`.

State: Open. Found by a separate reviewer on 2026-12-10. Corrected on the branch `hosted/h22-dns01-cloudflare` (commit d443e284e): `make-secrets` makes the folder `routes` (root:10001, 0750), and `preflight` checks the owner, the mode and links of the folder and of the token file (root:10001, 0440).

### SF-462: A record of a challenge can stay in the zone with no try to remove it. Low

Requirements: Section 12.5 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

What it is: The list of records that wait for removal is only in memory (`left` in `acme.rs`). A restart or a stop of the
hub during the wait for DNS (up to three minutes) loses it. When Cloudflare makes the record but its answer does not
arrive in 30 seconds, the hub has no identifier and never removes it. Nothing reads the zone for old
`_acme-challenge` records of this hub.

Where: `crates/hub/src/work/routes/certificates/acme.rs` (`issue`, `remove_left`), `cloudflare.rs` (`put_txt`).

Effect, and who can cause it: A slow network or a restart. Effect: old `TXT` records stay in the zone. They hold a digest
of a used token, not a secret, and an authority accepts a challenge only for its own new token. The section says that
a record that the hub could not remove is removed before the next order, which is not true after a restart.

Mitigation now: The list holds up to 8 records, and new orders stop when it is full.

Needs before real use: no. Correction: keep the identifiers in the database, and before an order remove each
`_acme-challenge.<name>` `TXT` record of this name (list by name and type).

State: Open. Found by a separate reviewer on 2026-12-10. Corrected on the branch `hosted/h22-dns01-cloudflare` (commit 720269d0b): the list of records to remove is in the table `routes.acme_challenge_record` (migration 1064), and when the answer to a write does not arrive, the hub finds the record by its name and value and removes it.

## Review of task H19 (R-445)

A separate reviewer agent read the branch `hosted/h19-rollback` (the diff `9054bcd2c..590f9d560`; the code at
`696332595`) on 2026-12-10. H19 is install code: it can merge only when no finding of severity High is open (R-445).
The reviewer did not build H19 and did not change its code.

The reviewer examined these risks and found no weakness in them:

- Path traversal and symbolic links in the kept files. The application is a UUID at each layer. The program opens
  each kept file with `openat2` below the root of the application, refuses a symbolic link and a file that is not
  private, and reads at most the limit of an apply.
- A change between the check and `docker compose up`. The program checks the kept files again after the start, and
  writes the bytes that it checked. The final form pins the kept digests, and the command has `--pull never` and
  `--no-build`.
- `data` true. The hub always sets false and its check refuses true. The daemon (`deny_unknown_fields`) and the
  program also refuse true.
- A replay, and a way back while an apply runs. The way back deletes the kept version, so a second way back gets
  `nothing_kept`. The claim of the hub locks the machine and does not give an apply, a way back or a removal of an
  application while one of the three is active for it. The program lock answers `busy`.
- A reply of a hostile machine. The hub takes a cause only from its fixed lists, a health only from its enum and
  `dataNotRestored` only for a done `application_back`. A done way back with no health or no `dataNotRestored` is
  refused.
- Who can queue. A write credential is necessary; a read key gets `FORBIDDEN`. An API key and an MCP tool can ask
  (K10 Section 6.4.12, the accepted risk). The throttle of each API key applies. The actor `Hub` cannot queue a way
  back.
- Logs. The program writes the type, the item, the application, the SHA-256 of the final form and the reply (a code
  or a health). It writes no file text and no variable.
- The time limit. 600 seconds at the hub, the daemon and the program. The wait for health stops at that limit.

The approval of the K1 addition (`R-818`) is recorded second hand: its text says that the recording
session read the answer of the operator in a message of a different session. The reviewer cannot confirm it. This
is not a finding of the code.

### SF-501: The migration 0998 and the migration 0997 of TH133 remove the clauses of each other. Medium

Requirements: K2 (migrations 0997 and 0998); R-445.

What it is: `0998_jobs_application_back.sql` (H19) and `0997_jobs_device_work.sql` (TH133, for example on the
branch `code/device-workspace-screen-cleanup`, not on `dev`) each drop `jobs_work_shape` and add it again from 0996.
0998 has no clause for `device_prepare` and `device_reclaim`; 0997 has no clause for `application_back`. 0997 sorts
before 0998. sqlx applies a missing migration also when its number is lower than one that is applied. The comment of
0998 ("this one keeps its clauses when it lands first") is not true: the order on the database is not the order of
the merge.

Where: `crates/hub/migrations/0998_jobs_application_back.sql:14-42`.

Effect, and who can cause it: no attacker; the merge of the two branches. Proof (PostgreSQL 17, all migrations of the
H19 branch with the 0997 of TH133, applied in order with `psql -1`):

1. A new database (the test databases, a new installation): 0997 runs, then 0998. The constraint at the end has
   `application_back` but no `device_prepare`, so each insert of device work fails.
2. A hub that runs H19 before TH133 lands: 0998 is applied. With one queued `application_back` row, 0997 then fails
   with `check constraint "jobs_work_shape" of relation "jobs" is violated by some row`. The migration stops, so
   the hub does not start. A done row cannot pass either. The tests of the train use a new database, so they do not
   see this case.

Needs before merge: the two branches agree on one order. The branch that lands second puts its migration after the
migration of the other branch (a number above 0998 if H19 lands first), and its constraint is the union of the two.
Correct the comment of 0998. Add a test of the hub that inserts one row of each host work type and each device work
type, so that a constraint that loses a clause fails on the train.

State: Open (corrected on the branch `hosted/h19-rollback`: the comment of 0998 is true; the hub test `k2_the_work_shape_holds_a_row_of_each_work_type` inserts a row of each work type and fails when a later migration loses the clause of `application_back` (measured with the 0997 of TH133 as a later migration); the rule of the order of H16, H19 and TH133 is in the row of task H19).

### SF-532: An application can be replaced during rollback admission. Medium

Requirements: HOST-032, HOST-036. Review of H128 on 2026-12-14.

Where: `crates/hub/src/work/jobs/hosting/back.rs` and `crates/hub/src/work/jobs/store/history/binding.rs`.

An authorized rollback request reads the device before it waits for the device lock. A concurrent
removal and reinstall can reuse both the application ID and the device ID. A disposable PostgreSQL
test reproduced a queued rollback for the replacement. The old request can then affect a different
installation. No worker ran in the test.

The Hub now reads the original installation generation with the device ID. After it locks the device,
it locks the same application, device and generation before inserting a job. A change returns a conflict.
The dispatch check still rejects a job if its installation is replaced after admission. These checks
do not identify a retained image within one installation.

State: Open. Built in `bc3fcfb1d`. Check `h128_back_never_follows_a_reinstall_during_admission`
and [HT-391](need-human-testing.md#ht-391--bring-a-managed-compose-application-back-to-its-earlier-images).

### SF-502: After a way back, the hub still shows the newer version. Low

Requirements: HOST-032, HOST-008.

What it is: a done `application_back` changes nothing on the hub. `projects.application_sources.commit_sha` still
names the commit of the newer version. The checks and the web interface entries that the newer apply added stay.
History (task H20) does not list the way back (`OD-NEW-h19history`).

Where: `crates/hub/src/work/jobs/reporting.rs:81` (only `application_apply` adds its watch), and
`crates/hub/src/work/jobs/store.rs:237`.

Effect, and who can cause it: each person who reads the application. Effect: the screen and `anima` show a version
and a commit that the machine does not run, and a web interface entry can open a port that the earlier version does
not publish. An operator who goes back from a bad commit can think that the bad commit is not running.

Needs before merge: nothing. Record the gap in the plan, or show the last done way back with the application.

State: Open (recorded in the row of task H19; task H128 shows each way back in History; the hub does not record the commit of the kept version, so it cannot mark the source commit back now).

### SF-500: Each signed-in identity can read each way back. Low

Requirements: API-003; K10 Section 6.4.12.

What it is: `Query.applicationBack(id)` has only the guard `Authenticated`. A read API key reads the device ID, the
application ID, the state, the reason and the health of each way back whose ID it knows. There is no limit to a
device. `applicationApply` and `applicationRemove` have the same guard, so this is the pattern of the area. The
builder named it.

Where: `crates/hub/src/work/containers/graphql.rs:104-112`, `crates/hub/src/work/containers/graphql/back.rs`
(`status`).

Effect, and who can cause it: a holder of a read key. Effect: it learns which applications went back, and whether
they are healthy. It cannot change anything. The ID is a UUID v7, so it is difficult to guess.

Needs before merge: nothing. Correct it with the other status reads of hosting, or the operator accepts it.

State: Open.

### SF-499: A container action can run during the wait for health. Info

Requirements: HOST-033.

What it is: the program releases its lock before the wait for health. The hub does not count an item in the state
`finishing` as a change of the machine (`occupies_mutation`), and its rule of one item for each application covers
only apply, way back and removal. A `container_action` (`restart`, `stop`) on a container of the same application
can thus run during the wait.

Where: `crates/anima-applications/src/control/back.rs:77-87`, `crates/hub/src/work/jobs/hosting.rs:239`.

Effect, and who can cause it: a write credential, also an API key. Effect: the health in the result is not the
health of the version that went back. No secret and no data is affected. An apply has the same behaviour.

Needs before merge: nothing.

State: Open.

## The security review of the port of an application through the link (task H35, 2026-12-10)

A separate reviewer read Section 11 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md)
on 2026-12-10, after the operator decided OD-HOST-29 (A: only the administrator turns on the port of an application,
in the machine settings that the applications program reads) and OD-HOST-30 (B first, then A: no page of an
application in the hub in the first version). The reviewer also read contract K10 Sections 6.4.1, 6.4.2 and 6.4.4
([work-route.md](../contracts/work-route.md)), the link at `link/` (`dial`, `ports`, `workspacepreview`), the hub's
one connect function (`crates/hub/src/fleet/targets/`), the checks that use it, the routes domain
(`crates/hub/src/work/routes/`) and the route proxy (`crates/route-proxy/`), at `origin/dev` 79dfde6d1. No code of
HOST-045 exists. Two findings are proved by a failing Go test in `link/dial`, run in a detached worktree and not
committed; the others are proved by the code that they cite and by the steps that they give. The text of Section 11
is corrected in the same branch. Each entry is Open; only the operator closes one.

Checked, with no new finding: DNS rebinding (the link dials an address, never a name, and the target of a route is
fixed when it is added, SF-233); the origin of the hub (with OD-HOST-30 B no page of an application is served by a
hub); the limits of streams (the hub link holds at most 128 streams of one device and 1,024 in all,
`link/hublink/streams.go`, and the route door has a lower limit for each device; SF-230 stays open for the share of
the tunnel); the ports of Anima (the hub refuses 22, 5900, 3389 and `catalogue::ANIMA_PORTS` as the target of a
route, `crates/hub/src/work/routes/target.rs`).

### SF-454: The port of an application on the link names a port, not the program of the application, so the hub reaches each program that takes that port. High

Requirements: HOST-045, R-250, HMD-049; task H35; OD-HOST-29.

What it is: Section 11.2 point 1 let the link dial `127.0.0.1:<port>` when the record of the applications program
names the port. The link checks only the number (`link/ports/ports.go:55`, `IsOpen`) and then dials the loopback
port (`link/dial/local.go:98-103`), whatever program listens on it. On Linux each user can listen on a port from
1024, and a published port of a file from the hub is always 1024 or more (K10 Section 6.4.4). The container of the
application does not hold its port all the time: an update stops it, a crash stops it, at a start of the computer
a different program can start first, and a removed or stopped application keeps the number in old records. Port 22
has the pinned host key of SSH (SEC-007) against this; the port of an application has no certificate that the hub
checks (Section 11.1).

Where: Section 11.2 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md);
`link/dial/local.go:98-103`; `link/ports/ports.go:55`.

Effect, and who can cause it: (1) Each local user or program of the machine, also a program of an agent thread
that runs as a different user: it takes the port while the container is stopped and gets what the hub sends to the
application, and with a public route of Section 12 what each visitor from the internet sends, with the passwords
that they type in the sign-in page of the application. (2) A person who controls the hub: the hub writes the
published port in the Compose file, so it can name a port that a different program of the computer uses when
it runs (for example 8888 of Jupyter, 9222 of the debug port of a browser, 11434 of Ollama), stop its own
container, and reach that program when it starts. The consent of the administrator was for the application, not
for that program.

Proof: the test `TestH35AnEntryReachesOnlyTheListenerOfItsApplication` in `link/dial` (detached worktree, not
committed) closes the listener of the application, opens a second listener on the same port, gives the permit of
that port as the record would, and asks the link for a stream. It fails: "the hub reached a different program on the
port of the application". Steps on a Linux machine with Docker: `docker run -d --name app -p 127.0.0.1:18080:80
nginx`; `docker stop app`; as a different user, `python3 -m http.server 18080 --bind 127.0.0.1`; a connection to
`127.0.0.1:18080`, which the link makes, reaches Python.

Mitigation now: Nothing is built. The link permits only 22, 5900 and 3389 today.

Needs before the build: the link must reach only the container of the application. The operator chose
(R-801, B on every kind of engine): before each connection the link checks that the listener of the
port belongs to the engine and to that container, and refuses each other listener. A test shows that a listener of a
different program on the port is refused.

State: Open. Section 11.2 point 2 is corrected on the branch `hosted/h35-security-review`; the path is decided by
R-801. Found by a separate reviewer on 2026-12-10.

### SF-459: The request of the link names a port, so each hub function that dials reaches the port of an application. High

Requirements: HOST-045, R-250, HMD-048, HMD-049, API-003; task H35.

What it is: the hub asks the link with `dial <link address> <port>` (`crates/hub/src/fleet/targets/reached.rs:71`),
and the hub link asks the computer with `open <port> <id>` (`link/dial/line.go`). Neither names an application or
the hub function that asks. Section 11.2 point 4 put the limit "in the hub, not in the link", and Section 11.3 said
that the entry must not be built before the hub rule, but the design gave the rule no place: each caller of
`targets::connect` reaches each port in the list. These callers exist now: the TCP check
(`crates/hub/src/fleet/checks/probe/tcp.rs:24`), the TLS check, which reads the certificate of the port
(`probe/tls.rs:105`), the SSH probe and the terminal (`fleet/ssh.rs:106`, `fleet/ssh/link/connect.rs:71`), the loopback
port for guacd (`fleet/targets/link_port.rs:70`) and the route door (`work/routes/door.rs:81`).
`createCheck` has the guard `Authenticated` only (`crates/hub/src/fleet/checks/graphql.rs:77-80`) and is not in
`API_KEY_REFUSED_ROOTS`, and the MCP tool `anima_check_create` adds a check of the kind `tcp` with any port.

Where: Section 11.2 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md);
`crates/hub/src/fleet/targets/reached.rs`; `link/dial/line.go`.

Effect, and who can cause it: a holder of an API key with the write scope, or an AI agent with the MCP tool, adds a
TCP or TLS check on the link address of a machine and the port of an application. It learns whether the application
answers and reads its certificate. The next hub function that dials, for example an HTTP check of the health of an
application (HOST-008), gives such a caller a request with any method, header and body to the application, and the
keyword and JSON tests of the HTTP check (`probe/http.rs:222-232`) read its answer one test at a time. Point 4 says
that no API key gets a byte of an application.

Proof: the code cited above: the guard, the refused list, the MCP tool and the one `dial` line for each caller.

Mitigation now: the link permits only 22, 5900 and 3389. The HTTP check does not go through the link today.

Needs before the build: a request of its own on the wire for an application. It names the identifier of the
application and no port; the computer finds the port in the settings of the administrator. The link refuses a plain
`open <port>` for a port that only an application entry names. In the hub, one function makes that request, and its
callers are named in the text: the health of an application (it returns only "answers" or "does not answer") and the
route door of Section 12. The checks, SSH, the sessions and the loopback port for guacd never reach such a port.
Tests: a TCP check, a TLS check and an SSH probe to the port of an application are refused; an API key cannot make the
request of an application.

State: Open. Section 11.2 point 3 is corrected on the branch `hosted/h35-security-review`. Found by a separate
reviewer on 2026-12-10.

### SF-458: On an engine of a user the record of the applications program is written by the user of the daemon, so the daemon can point a consent at a different port. High

Requirements: HOST-045, R-246, R-236; K10 Sections 6.4.1, 6.4.2 and 6.4.5; OD-HOST-29.

What it is: Section 11.2 point 1 made the port "a port that the record of the applications program names at the
time of the request", and OD-HOST-29 A puts the switch in the settings of the administrator. On an engine of a user
(Docker Desktop on a Mac, a rootless Docker) the applications program runs as the user of the daemon (K10 Section
6.4.1), and its records are in a folder that only that user can reach (Section 6.4.5). The daemon takes requests
from the hub. If the consent names the application and the port comes from that record, the daemon, or a fault of it
that the hub reaches, writes a different port in the record: the consent of the administrator then opens a port that
he never saw, for example a different application or a program of the user. On a system engine the record is the
administrator's, but its port comes from the Compose file of the hub: an update of the application can move a consent
to a different port of the same application, for example its administration port.

Where: Section 11.2 and 11.4 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md); K10
Sections 6.4.1, 6.4.2 and 6.4.5 of [work-route.md](../contracts/work-route.md).

Effect, and who can cause it: a program of the user of the daemon, or a person who controls the hub through a fault of
the daemon, on a Mac with Docker Desktop, where the operator runs most of his machines. Effect: the protection that
OD-HOST-29 A was chosen for is lost on that kind of engine.

Proof: K10 Section 6.4.1 ("That user, as a second unit beside the daemon") and Section 6.4.5 ("below one folder that
only the user that it runs as can reach"), read with Section 11.2 point 1.

Mitigation now: Nothing is built.

Needs before the build: the entry in the settings of the administrator names the identifier of the application and
its port; the writer of the settings copies both when the administrator turns the switch on, and shows them. The link
reads only that file, and refuses it when the identifier 0 is not its owner or when a group or others can write it.
It never reads a record of the applications program, or its own file `open-ports`, for this. An entry whose port the
application no longer publishes is void; the screen of the machine says that the port changed, and the administrator
turns it on again. A request on the socket of the applications program never changes the entry (K10 Section 6.4.1).

State: Open. Section 11.2 point 1 is corrected on the branch `hosted/h35-security-review`. Found by a separate
reviewer on 2026-12-10.

### SF-456: An entry that leaves the list by a different writer does not end its live streams. Medium

Requirements: HOST-045, HMD-049; task H35.

What it is: the link ends the live streams of a port only when its own switch turns the port off
(`link/ports/selection.go:43-53`, `Selection.Turn`). A permit is read again only at the next request
(`selection.go:28`). With OD-HOST-29 A the entry is in the settings of the administrator and is removed by the writer
of the settings, by a removal of the application or by "Manage applications" off, never by `Selection.Turn`. Section
11.2 point 2 said "checked at each request", which does not end a stream that is open.

Where: `link/ports/selection.go`; `link/dial/local.go:46-61`; Section 11.2 of the proposal.

Effect, and who can cause it: a person or a visitor of a public route who has a stream open when the administrator
turns the port off: a WebSocket of the application, a download, a long upload. Effect: the hub, or the internet,
keeps the application after its consent ended, until the stream ends. The route door ends a stream only after 300
seconds with no byte (`IDLE_DEFAULT`).

Proof: the test `TestH35ALiveStreamEndsWhenItsEntryLeavesTheRecordByADifferentWriter` in `link/dial` (detached
worktree, not committed) opens a stream to a permitted port, removes the port from the file with a writer other
than `Selection.Turn`, and checks that a new request is refused (it is) and that the live stream ends. It fails:
"the live stream stayed open after its entry left the record".

Mitigation now: Nothing is built for applications. For 22, 5900 and 3389, `anima-link ports` turns a port off through
`Selection.Turn`, which ends its streams (`TestTurningOffOnePortClosesItsLiveStreamEvenAfterRapidReenable`).

Needs before the build: the link watches the settings file, or reads it again at a fixed short time (for example
each 5 seconds), and ends each live stream of an entry that left it or of an application that stopped. A test as the
one above passes.

State: Open. Section 11.2 point 6 is corrected on the branch `hosted/h35-security-review`. Found by a separate
reviewer on 2026-12-10.

### SF-455: The application sees each request of the hub as a request from its own computer or network. Medium

Requirements: HOST-045, HOST-046, R-302, R-319; Section 12.3 of the proposal; task H35, task H21.

What it is: the link connects from `127.0.0.1`. To the container, a connection to a published port on `127.0.0.1`
comes from the address of the gateway of its Docker network (a private address), or from `127.0.0.1`. Many
applications do not ask for a sign-in from a local or private address: the applications of LinuxServer.io of the
family of Sonarr, Radarr and Prowlarr have the setting "Authentication Required: Disabled for Local Addresses", and
others have a list of "local networks" or of trusted addresses. The proxy of the hub sets `X-Forwarded-For`
(SF-229), but such an application reads the address of the peer. Section 12.3 says "the application does its own
sign-in", which is then false.

Where: Section 11 and Section 12.3 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md);
the catalogue of R-319 (Section 15).

Effect, and who can cause it: with a public route to such an application through the link, each visitor from the
internet; with a private route, each person who reaches the route. Effect: the application with no sign-in, often its
settings and its keys of other services.

Proof: steps, not run in this review: install `lscr.io/linuxserver/sonarr` with a port on `127.0.0.1`; set
"Authentication Required" to "Disabled for Local Addresses"; open the port through a connection that starts on the
computer (as the link does): the page and the API key of the page come with no sign-in.

Mitigation now: a public route needs the consent at the machine (OD-HOST-43, R-390), and no route reaches the link yet.

Needs before the build: R-802 (A, chosen by the operator on 2026-12-10): the catalogue gets a mark for an entry whose
sign-in can be turned off for local or private addresses; its recipe sets the sign-in for each address; the test of
a machine (Section 13.5) shows that a request from the address of the gateway gets the sign-in; the hub refuses a
public route to an entry with the mark that has no such test, and the consent screen says why.

State: Open. Found by a separate reviewer on 2026-12-10.

### SF-457: The loopback port of the hub for guacd and the socket of the route proxy tell hubs apart only by the network namespace and the folder. Medium

Requirements: HOST-045, R-239, HMD-011; HM-T14; task H21.

What it is: for a session to a link address the hub opens a port on its own `127.0.0.1` and carries each connection
from a loopback address to the port of the device (`crates/hub/src/fleet/targets/link_port.rs:60`). Its comment says
that this is safe because "a hub with a link is its server's only user" (`link_port.rs:5`). On the pool many hubs run
on one host. The socket of the route door accepts each peer with the user ID of the proxy
(`crates/hub/src/work/routes/door.rs:168-170`), and the proxy of each hub has the same user ID, 10002
(`deploy/README.md`). Both are safe only when each hub has its own network namespace and its own socket folder. No
document of this repository says that the pool keeps them apart, and no test shows it.

Where: `crates/hub/src/fleet/targets/link_port.rs`; `crates/hub/src/work/routes/door.rs`; the pool of
[shared-pool-hosting.md](proposals/shared-pool-hosting.md).

Effect, and who can cause it: a different customer whose hub runs on the same host of the pool, if two hubs share a
network namespace or a socket folder. Effect: the sessions of the machines of a different customer, and after HOST-045
the ports of their applications.

Proof: the code cited above: the accept of each loopback peer and the check of the user ID alone.

Mitigation now: each hub of the pool has its own containers (shared-pool-hosting Section 2). Whether two of them can
share a network namespace was not checked.

Needs before the build: Section 11.3 states the condition; the plan of the pool states it as a rule with a test on a
pool host (a process of a second hub cannot connect to the loopback port or to the socket of the first). The port of
an application is never carried by `LinkPort` (SF-459).

State: Open. Section 11.3 is corrected on the branch `hosted/h35-security-review`. Found by a separate reviewer on
2026-12-10.

### SF-453: The design records no consent and no reach of the port of an application. Low

Requirements: HOST-045, LOG-005, LOG-007; task H35.

What it is: Section 11 did not say what is recorded when the administrator turns the port of an application on or
off, or when the hub reaches it. The link logs no identifier of a request (`link/dial/line.go`), and the hub records
no audit entry for a check that connects.

Where: Section 11.2 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md).

Effect, and who can cause it: after a misuse by a person who controls the hub, the operator cannot see when the port
of an application was opened or used.

Proof: Section 11 as written has no record.

Mitigation now: the route door counts the requests and bytes of each name.

Needs before the build: the writer of the settings writes a line in the log of the machine for each change (who, the
application, the port, on or off), with no secret; the hub writes an audit entry for each change of the entries that
it sees and for the first reach of an application by each named function after a change; no path, header or body
(LOG-007).

State: Open. Section 11.2 point 7 is corrected on the branch `hosted/h35-security-review`. Found by a separate
reviewer on 2026-12-10.

## The security read of the tree of threads (TH82S, TH83S and TH84S, 2026-12-12)

A separate reviewer agent read commit 025c460d0 of `threads/tree-messaging` (TH80, TH82, TH83 and TH84 as built) on
2026-12-12. The record of the read, with the threat model and what was checked and held, is
[research/threads/tree-security-read.md](research/threads/tree-security-read.md). Each test named here failed on the
code read. The corrections are in the working tree of the branch after 025c460d0; the session that owns the branch
commits them.

### SF-530: A parent that is not in Full access gets commands run with no question through the project files of its child. High

Requirements: THR-070, THR-046, OD-THR21 (R-290).

What it is: a start of a child with `place: folder` started Claude Code in the folder that the parent named, and Claude
Code runs the hooks of `.claude/settings.json` and `.claude/settings.local.json` and the servers of `.mcp.json` with
no question. For a start of an agent no person reads the notice of THR-046.

Where: `crates/daemon/src/threads/runner/tree_tools/children.rs` (`child_of`).

Effect, and who can cause it: a parent in Accept edits or Ask, steered by text it read. Codex in Accept edits writes
a hook in its folder in its sandbox, then starts a Claude Code child in the same folder; the hook runs outside the
sandbox, as the person. Proof: `th82s_a_child_does_not_get_project_hooks_that_its_parent_could_write`
(`crates/daemon/tests/it/threads/side_chat/tree_security.rs`): the child started.

Correction (built): a parent that is not in Full access cannot start a child in a folder whose project files give
the notice of THR-046; a new worktree, with the files of its commit, still can. What stays: a project
`.codex/config.toml` is not read by the notice.

State: Fixed by commit 0d16d6434.

### SF-528: A link inside the folder of the parent gives the child a folder outside it. Medium

Requirements: THR-070.

What it is: `within` compared the folders as text; the start then made the folder real, so the child ran in the
target of a link.

Where: `crates/agent-threads/src/tree/reach.rs` (`within`), `crates/daemon/src/threads/runner/tree_tools/children.rs`.

Effect, and who can cause it: a parent with a link in its folder (in the repository, or made by Codex in its sandbox).
A child in Accept edits in the home folder writes a shell profile with no question. Proof:
`th82s_a_child_in_a_link_to_a_folder_outside_its_parent_is_refused`: the child started.

Correction (built): both folders are made real before `within`, and the start uses the real folder.

State: Fixed by commit 0d16d6434.

### SF-529: One tree fills the mailbox of the runner. Medium

Requirements: THR-069, THR-110, THR-201.

What it is: the mailbox keeps 256 letters for the runner, and a held letter is never let go. A held tree kept each
further letter with no count, and a letter to a stopped thread is held too.

Where: `crates/daemon/src/threads/runner/tree_tools/letters.rs` (`post_letter`), `crates/agent-threads/src/tree/mail.rs`.

Effect, and who can cause it: one agent that sends about 256 letters. Each letter of each other tree is refused and
each report of each child is dropped, until the person lets that tree go on. Proof:
`th82s_one_tree_cannot_fill_the_mailbox_of_the_other_trees`: 48 letters, none refused.

Correction (built): at most 32 letters (`MOST_TREE_LETTERS`) wait for the threads of one tree; the next letter of an
agent is refused with words. Reports are not counted.

State: Fixed by commit 0d16d6434.

### SF-525: A copied credential works from each process of the user. Medium

Requirements: THR-069, R-315, OD-THR18 (R-292).

What it is: the broker checks the user ID of the caller and that the token is live, not that the caller is a
process of the thread of the credential. Each credential is a file in `<runner>/tree-credentials/`.

Where: `crates/daemon/src/threads/thread_mcp/broker.rs` (`accept`, `Broker::next`).

Effect, and who can cause it: an agent with a shell, for example Codex in Accept edits, whose sandbox reads each file
of the user. It runs `anima-daemon local-thread-mcp` with the credential of a different thread and starts a child
with the mode and the folder of that thread. A start is a call of the person on the runner socket (R-315), so this
gets around that guard. Precondition not measured on each system: the sandbox lets it connect to a Unix socket. The
integration tests call the adapter from the test process, not from below the program, and the broker answers them.

Correction: not built. A check of the ancestry of the peer (`SO_PEERCRED`, `LOCAL_PEERPID`, the process of the program
from the holder, the table of `ps` with start times) is feasible on Linux and macOS; the record of the read gives the
work. Decision: OD-THR162 of agent-threads.md.

State: Accepted by R-874 (OD-THR162, option C): an agent of the same user is trusted as the user (R-292).

### SF-527: The check of a file waits on a pipe and reads a second name. Low

Requirements: THR-202.

What it is: the check opened the file with a blocking `open` after a check of its real path. A pipe waits with no
end, and the timeout of 30 seconds does not end the thread of the blocking pool. A hard link to a file outside has a
real path inside. A link swapped in after the check led outside.

Where: `crates/daemon/src/threads/runner/tree_tools/checks.rs` (`file_holds`).

Effect, and who can cause it: a child, on a path that the brief names. One thread of the runner for each such check;
after 512 each blocking task of the runner waits. A file outside gives only whether it holds the text of the parent.
Proof: `th84s_a_pipe_in_the_folder_of_the_child_never_stops_the_check` (no end in 5 seconds) and
`th84s_a_second_name_of_a_file_outside_the_folder_is_not_read` (`Passed`).

Correction (built): `O_NONBLOCK` and `O_NOCTTY`; only a regular file with one name whose opened path is inside the
folder is read.

State: Fixed by commit 0d16d6434.

### SF-526: A check of a branch reads refs that the child can move. Low

Requirements: THR-202.

What it is: "merged into" and "after the base" read `refs/heads` and `refs/remotes` of the repository of the person,
which the worktree of the child shares. A child with a shell moves them (`git update-ref`), and the check passes.

Where: `crates/daemon/src/threads/git/status.rs` (`Engine::fact`).

Effect: "done (checked)" says what the refs of this computer said at the check, not what a forge merged. No
argument injection: the names pass `branch_ok`, and only commit IDs reach `git`, after `--end-of-options`.

Correction: not built; the runner does not read the forge.

State: Open.

## The security read of the import of bots (task TH224, 2026-12-11)

A separate reviewer agent read the import of bots of TH222 and the import side of TH225 at commit 0181eeb82 of `dev`, and proved each finding with a test or a probe. The record of the read, with the threat model and the two findings of severity Info, is [th224-security-read.md](research/bots/th224-security-read.md). The corrections are commits 976cb01ad and 6e3f44c38 (R-842) on the branch `bots/th224-import-security-read`. Each entry is Open; only the operator closes one.

### SF-504: A list of many empty jobs or schedules copied the soul of a profile into each one before the limit of drafts held. High

Requirements: THR-292; finding 1 of the read of TH224.

What it is: the reader of a Hermes profile or an OpenClaw workspace made one draft for each job of `cron/jobs.json` with the text of `SOUL.md` in it, and the reader of an Orca package one for each schedule, before the limit of 200 drafts held.

Where: `crates/hub/src/fleet/bots/import/readers/profile.rs`, `readers/orca.rs`, `import.rs`.

Effect, and who can cause it: any token of read scope, also an API key, with files; with a repository or a link, also an account that can push such a file to a repository that the hub reads. Effect: 85,000 jobs `{}` fit in 256 KiB, and with a soul of 256 KiB one request holds about 22 GB, so the hub runs out of memory.

Correction: a reader takes at most 200 jobs, schedules or suggested events of one file, and skips the rest with "more jobs than one import gives". Test: `th224_a_list_of_many_jobs_gives_at_most_the_drafts_of_one_import`.

State: Open. Built on the branch `bots/th224-import-security-read` in commit 976cb01ad.

### SF-505: An API key reads the Markdown of any repository of the hub through the import, which `codeFile` refuses to it. Medium

Requirements: PRJ-033, K-E1 Section 13.5, D-23; THR-292; finding 2 of the read of TH224.

What it is: `botImportPreview` takes any token of read scope (K1). With `link`, the hub reads the file that the link names, at any ref, and the reader of an agent file copies the body of a `.md` file into the instructions of the draft, up to 20,000 characters. `codeFile` refuses an API key, because a file of code can hold a secret that the hub does not look for.

Where: `crates/hub/src/fleet/bots/graphql/import.rs`, `crates/hub/src/fleet/bots/import/fetch.rs`, `contracts/schema.graphql` (`botImportPreview`).

Effect, and who can cause it: the holder of an API key of read scope, also an AI agent through MCP (which cuts the instructions to 500 characters). Effect: it reads each Markdown file of each repository that the GitHub App of the hub reads, also a private one. A probe test with a read key got FORBIDDEN from `codeFile` and the whole text of the same file from `botImportPreview`.

Correction: R-842 (OD-THR161, option "Agent folders only"). With `repositoryId` or `link`, an API key reads only the agent folder of the source and a file of the source directly in it, or a folder or a fixed file of a profile or a package, and no Anima bot file; else FORBIDDEN, before the repository is looked up or anything is fetched (`Source::key_may_read`). A login, browser or command-line token reads each path, as `codeFile` lets it. Tests: `r_importfolders_an_api_key_reads_only_the_agent_folder_of_its_source` (`tests/it/bots/import.rs`) and `r_importfolders_an_api_key_reads_only_the_folder_of_an_agent_or_a_workflow` and `r_importfolders_an_api_key_reads_only_the_fixed_files_of_a_profile_or_a_package` (`import/tests/link.rs`).

State: Open. Built on the branch `bots/th224-import-security-read` in commit 6e3f44c38.

### SF-503: The client sent files whose names may hold a secret to the hub in an import. Medium

Requirements: THR-292, LOG-007; finding 3 of the read of TH224.

What it is: the client left out only `.env*`, `*.pem` and `*.key` from a chosen folder; the hub and the `anima` command also leave out `auth*.json`, a name with `token` or `credential`, and each file under `credentials/`, `sessions/` or `vault/`. Hermes keeps its keys in `auth.json` beside `SOUL.md`.

Where: `apps/client/src/lib/code/bots/import/sources.ts` (`pickFiles`).

Effect, and who can cause it: the person, who chooses the folder of a profile as the review asks. Effect: the secret leaves the computer in the body of a request; the hub skips the file by name, so no value comes back.

Correction: the client uses the rule of the hub and of the command. Test: `TH224: a file that the hub never reads for a secret in its name never leaves this computer either` (`import.test.ts`).

State: Open. Built on the branch `bots/th224-import-security-read` in commit 976cb01ad.

### SF-506: The names that stay behind were deduplicated in quadratic time with no limit. Low

Requirements: THR-292; finding 4 of the read of TH224.

What it is: each name that stays behind was compared with each earlier name, and the list had no limit.

Where: `crates/hub/src/fleet/bots/import.rs` (`finish`), `readers/workflow.rs` (`secret_names`).

Effect, and who can cause it: any token of read scope. Effect: a file of 256 KiB with about 25,000 keys takes 0.3 seconds of the thread of the request in a release build and gives 25,000 names; three such files in one request take about 1 second.

Correction: a set keeps the deduplication linear, and a draft names at most 100 fields, then "more fields". Test: `th224_the_fields_that_stay_behind_are_capped`.

State: Open. Built on the branch `bots/th224-import-security-read` in commit 976cb01ad.

### SF-507: "Stays behind" could show a value: a key in the form of a UUID, or a token where a schedule goes. Low

Requirements: THR-292; finding 5 of the read of TH224.

What it is: a field name with separators and short runs, such as a UUID, passed the rule of a name; a schedule that does not fit was shown as text when it held only letters, digits and `*/,-:=;`.

Where: `crates/hub/src/fleet/bots/import/names.rs` (`field`), `import/timing.rs` (`left_out`).

Effect, and who can cause it: the author of a file, by mistake. Effect: the value goes back to the person who sent the file, in the review.

Correction: a field name with more than 8 digits is "a field with an unusual name"; a schedule with a run of more than 12 letters and digits is named only as `schedule`. Test: `th224_a_value_where_a_name_or_a_schedule_goes_is_not_shown`.

State: Open. Built on the branch `bots/th224-import-security-read` in commit 976cb01ad.

### SF-531: Application history can cross a session change. Medium

Requirements include HOST-036 and NET-004.

In `apps/client/src/lib/hosting/history/ApplicationHistory.svelte`, the previous rows or a late reply could
show names and job results after sign-out or a change of application. In `apps/client/src/lib/hub/request.ts`,
a browser could repeat a lost history request after a different operator signed in on another tab.
The Hub checks each request with its current credential. The first screen could show the second operator's history.

H142 clears the rows on session reset and ignores replies from an earlier read. A lost browser history request
now requires a manual retry. With a bearer token, the client can retry once with the same token.
The automatic retry change covers only the Hosting history query. Other browser queries need separate review.

State remains open. Built in f3f937541. See `history.svelte.test.ts`, `retry.test.ts` and HT-305.

## Closed

| Entry | Subject | Area | State |
| --- | --- | --- | --- |
| SF-339 | The exception is tied to the image, and the hub still writes the file | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-340 | A prepared volume, or a later ordinary file on the same application | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-342 | "Open to the network" would publish the administrator of the machine | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-343 | The setting withdrawn or the list changed, and the program can be started again | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-344 | `container_follow` on the excepted program | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-345 | The text does not say whom the exception makes administrator, nor which rules stop holding | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-346 | The source of the mount on an engine in a virtual machine | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-347 | The list goes old, and the applications program is not updated through the hub | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-348 | "One digest" does not say of what | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-349 | "Unless the owner named the entry" does not say who | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-350 | The agent of Arcane is not the manager with a different image | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-351 | With the entry named, a person who controls the hub is the administrator of the machine | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-352 | On a system engine, the user of the daemon reaches the administrator through the entry | Excepted entries (proposed text for contract K10 Section 6.4.4, R-247; not built) | Withdrawn (R-371) |
| SF-013 | A job can take its machine out of work | Work route (contract K10, not built) | Accepted (R-187) |

### SF-013: A job can take its machine out of work

Requirements: task W1; [work-route.md](../contracts/work-route.md). Severity: Low.

What it is: A job that makes the clean-up fail leaves the machine `unclean` until its owner acts. With warm runners on a public repository, one pull request from a fork for each machine does it.

Where: [work-route.md](../contracts/work-route.md), Section 9.

Effect, and who can cause it: The author of a job. Effect: no machine takes work.

Mitigation now: None in the contract: a machine that is not clean must not take the next job. The isolation of task W2 and the approval rule of GitHub (F18) are the controls. Version 0.2 says so.

State: Accepted (operator, 2026-11-18, R-187: "A: accept"; relayed by the orchestrating session). The reason: a machine that could not clean up must take no more work until its owner clears it, and the other choice, a machine that takes the next job when it is not clean, is worse. The controls stay the isolation of task W2 and the approval rule of GitHub (F18).
