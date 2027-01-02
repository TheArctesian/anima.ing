# Operator queue

| Item | Value |
| --- | --- |
| Document | What waits for the operator, in one place (PLN-023) |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Generated. Do not change the lists by hand |

This document is generated: `bun run quality:register` writes it from the documents that own each fact, and `bun run quality:documents` fails when it does not agree with them. It holds no fact of its own (PLN-016). To take an item off a list, change its owner: decide the decision in its plan, set the state in the header of the document, or write the result of the check in [need-human-testing.md](need-human-testing.md).

- List 1 is in the order of the priorities ([plan/priorities.md](plan/priorities.md)). Start at the top.
- List 2 has each row of a decision table that does not say "Decided". The work items in [work-items/README.md](work-items/README.md), section "Decisions", are in it.
- List 3 has each plan and proposal whose state is Draft, Direction decided or Not checked.
- List 4 has the open entries of [need-human-testing.md](need-human-testing.md). The older checks are in its section "Checks that other documents hold", grouped by machine.
- The business vault (a different, private repository) holds the deadlines of the company. They are not in this list.

<!-- generated from the planning documents: bun run quality:register -->

## 1. In the order of the priorities (18)

| Row | Work | Waits for |
| --- | --- | --- |
| 4.1 | Finish the device manager | Operator: the acceptance run WP-53 on the hosted hub, the nine checks P-7 to P-13, P-15 and P-17 (R-745; P-13 needs a daemon on the hosted hub; HM-D16 is decided, R-206); the check that an installed application updates (R7, HT-036 and REL-1: the macOS and Linux releases are published, see the release record in releases.md); the check of the rename to `anima-daemon` (HT-018, with new steps for a hosted hub; HT-019 is deferred, R-169); the Linux check of the defect GH-54 (HT-021; HT-020 of GH-52 is Passed, 2026-11-23). Agent: DS-00 of ui-site-language-plan.md for design coverage. GH-53 is corrected. |
| 4.16 | One-click install | Operator: the live checks (need-human-testing.md, "One-click") |
| 4.17 | The hosted mode and the shared pool | Operator: HT-027, HT-028, HT-029 and HT-031 in need-human-testing.md, which need a hub of the pool from a new hub image and an application with the new link program; the approved relay of a paid hosted hub (HMD-075 to HMD-087, Section 6.13, R-454); R-676 decides HM-D2, HM-D5, HM-D8, HM-D9, HM-D10, HM-D20, HM-D29 and HM-D32, R-136 decides HM-D11, and HT-022 answers HM-D13 (both closed by the operator on 2026-12-04); hosted-offering.md (the hosted offering of 2026-12-02): R-676 decides OD-OFR1 to OD-OFR48 except OD-OFR4 (OD-OFR29 in part), and approves OFR-001 to OFR-092 except OFR-031 to OFR-041, OFR-076 and OFR-077 (hosted AI), which wait for OD-OFR4. The plan exists in `plans/` (tasks OF1 to OF18). Agent: the tasks HM-T54, HM-T64 and HM-T65 in Section 8 of hosted-mode.md. HM-T10 and HM-T13 to HM-T15 are in `dev` (merges `3f78ce37e`, `6364bb038`, `c5ba68d24`, `2ed61ff5`). HM-T58 waits for a ruling that names it. A game-style meter of hosted limits (Section 6.14, HMD-088 to HMD-091, tasks HM-T55 to HM-T57) is parked (R-680); the documents stay; the tasks may not start; HM-D32 is closed as moot. |
| 4.18 | Update the daemon and the hub | Agent: the tasks U15-required, U17, U15-nightly and U16 in daemon-and-hub-update-plan.md (R-789, R-790; Not started; read the needs of each row first). U6 waits for its U3 prerequisite; U2 is merged. Operator: the sign-in check HT-153 of U14, the check HT-224 of U15, the remaining Mac and privileged Linux trials of U3, and the public release checks in HT-036 |
| 4.3 | Decisions and approvals for the foundation | Operator: each decision and approval in the row. Agent: PE-T1, PE-T2 and PE-T5 of planning-evidence-plan.md, then PE-T3 and the other tasks in their order (R-793); PE-C1 and PE-C2 are done (R-152) |
| 4.22 | User documentation and the docs site docs.anima.ing | Operator: UD18 (connect the Vercel project and the `docs` record) and the human check UD19 in user-documentation.md Section 10. Operator: the claims of UD0 to UD2 (2026-12-05, branch `docs/ud0-ud2`, which is not on `origin`): keep them or delete them. Agent: the tasks UD0 to UD15 and UD17 in user-documentation.md Section 10, in their order and waves, from UD0. UD16 is work in `anima-site` |
| 4.26 | Faster and smaller (speed bars, half the code, better shape) | Agent: the tasks W1 to W5 in faster-and-smaller.md Section 4, W1 first (its harness lands before each other task). Operator: the approval of the requirements FAS-001 to FAS-018 |
| 4.4 | The engine (E0) | Agent: E0-6 T8 (one sign-in and the thread tokens) of extensions-plan.md Section 5.1 ("Tasks of E0-5, E0-6 and E0-7"); T1 to T4 of E0-7, E0-6 T3 and E0-5 T7 are built. Operator: HT-034, HT-035, HT-040, HT-043, HT-063 and HT-200. OD-E16 is decided (R-704): task T10 of E0-4 in extensions-plan.md builds TML-013 and MET-036 when OD-E34 is decided. Operator: OD-E34 (MET-036 and TML-013 give a different limit and text for the clock warning). OD-E17 is decided (R-731). OD-E4 is decided (R-743: the extraction uses no model of a different provider). OD-E7 is decided (R-716: Health reads Garmin through the Garmin bridge). OD-E33 is decided (R-705: the hub keeps a route for cloud models only). The launch briefs of XP-01 to XP-14 wait for E0-7 (R-156) |
| 4.6 | Projects | Operator: HT-368 of PL3. Agent: nothing free now: PL4 has a claim, and PL5 of projects-and-builds-plan.md waits for PL4 and the address of a site. The parts that are not built wait for later plans: a hosting provider as a source (PRO-005, Q1), the Operations area of the project page (PRO-006, Q2) and a second forge (PRO-007, Q4); task W1 (PRO-006, Q3) is Done (R-209); see projects-and-builds-plan.md, "Results of task P0" |
| 4.7 | Jobs, builds and AI agent runs | Operator: an administrator step on a Mac, the check HT-037 of task W0, and the steps of task B1 on his GitHub account. Agent: A2ae, A5f and A2ah cover the R-906 reviews. RT0 and RT2 in jobs.md, "Tasks of routing"; RT3 follows RT2, because W3 is in `dev`. HT-065 is Passed (2026-11-23), so W4 does not wait for it. The work item C7 (fine-tuning) is Not started. |
| 4.9 | Hosted applications | Operator: retain HT-032, HT-038, HT-039, HT-042, HT-390–HT-392, HT-411 and HT-429 under human checks. Agent: start H171–H176 independently. H37 retains its machine requirements. H61 needs H175 first. For Projects take A2ae, A5f or A2ah under R-906. H122–H126 remain deferred beyond approved reviews and fixtures. |
| 4.10 | Standby copies of the coordinator database | Operator: the check HT-030 in need-human-testing.md. The standbys: the hosted launch. Nothing for an agent |
| 4.11 | Bulk data on the operator's machines | Agent: BDP1 in bulk-data-placement-plan.md. Operator: nothing. E0-5 does not wait for it (R-145) |
| 4.20 | The terminal screen (`anima tui`) | Operator: R8d, the first formula and the first crate version (HT-041), after R8a to R8c. OD-24 and OD-26 are decided (R-217, R-218), so no open decision blocks R8b and R8c. Agent: nothing until R8d is Done; then TU2 to TU10 of cli-mcp-plan.md Section 11.8 |
| 4.21 | Agent tools as extensions (a tool of another vendor in a pane; Code replaces Herdr and T3 Code; Hermes Agent later, R-766) | Operator: the approval of AXT-079 to AXT-088, the preview of a dev server (AX40), after the record AX39. Operator: the approval of wave 2 of the shared project folder (AXT-073 to AXT-078), after the review AX31. OD-AXT35 and OD-AXT36 are decided (R-718: the operator starts the thread of Code with one click; R-720 and R-738: each tool is a row of its own in the registry of extensions, and there is no switch "Agent tools"; the row of Hermes Agent waits for it as a later extension, R-766). Operator: the approval of the agent exception of AXT-096, after F1, F2, F4 and F6 of the review AX63 (a remote file drop; AXT-090 to AXT-102 approved for the operator, R-708; OD-AXT37 to OD-AXT43 decided, R-435; OD-AXT44 and OD-AXT45 decided, R-695 and R-696: a granted agent only uploads into the inbox of one named device, at most 100 MiB a file and 500 MiB a grant each day). Agent: AX2 (documents only) in agent-tools-as-extensions.md Section 10; the records AX0, AX20, AX51 and AX63 are done; AX3 to AX16 wait for row 4.7; AX22 (documents only) may start; AX23 to AX31 wait for AX3 and row 4.7; AX32 to AX38 wait for AX31 and the approval of wave 2; AX53 to AX62 wait for row 4.7; AX64 waits for the approval of the agent exception |
| 4.23 | The observability suite: status pages, error tracking, product analytics (PostHog) and short links | Operator: the acceptance run WP-53 of row 4.1, which R-144 waits for (OD-OBS13), and the rest of OD-OBS25 when the general rule of R-249 is written, in extensions-plan.md Section 4.17. OBS-001 to OBS-066 are approved (R-725); OD-OBS21 to OD-OBS24 are decided (R-248, R-249, R-250, R-709). Agent: nothing until WP-53 (R-144); then the tasks OB0 to OB19 of extensions-plan.md Section 4.17.9 |
| 4.13 | A hash chain for the audit log | Operator: HT-023 on the real hub. Agent: nothing |
| 4.14 | Mobile clients and site operations | Operator: the check in WorkOS that the Apple method is on for the production client (R-702, OD-M10 (a)); HT-055 (the account sign-in on a phone, task M3-4), HT-025 (the join through the link) HT-053 (the iOS archive with a signature) and HT-054 (the sign-in inside the iPhone application, with one address to add in WorkOS) in need-human-testing.md. OD-M9 and OD-M10 of mobile-plan.md Section 3 are decided (R-726: the link now, the gateway later as a second path; R-702: Apple on the account page; R-701: "Delete account" in Settings opens the delete page of the site, task M3-11). Agent: check claims and the owning rows in mobile-plan.md before taking work. M5-1 is In progress: it is built in `dev`, and its device acceptance is open. The claim of M5-7 (2026-11-18, branch `mobile/fdroid-plan`) is stale: the branch has 8 commits that are not in `dev` and no commit after 2026-11-18. The operator decides if the claim stays. M2-8 and the current Code fixes remain with the existing integration owner until their dev merge. M1-3 retains procedure/compile-gate acceptance; an unclaimed In progress row is not free work. Site operations wait for rows 4.4 to 4.8. The mobile launch also needs Code under row 4.24 (R-429). |

## 2. Open decisions (274)
## 2. Open decisions (275)

| Decision | Question | Recommendation or state | Document |
| --- | --- | --- | --- |
| OD-W29 | The runner conditions for `TheArctesian/anima.ing`, which is public (OD-W18, PRO-044): no runner before tasks W2 and S are accepted, and the fork rule "all exte… | Open. Recommendation: (A), no change. GitHub says that a public repository must almost never use a self-hosted runner (fact F22 of the plan). | [plan/decisions.md](plan/decisions.md) |
| OD-W35 | What does "C: my hosted hub" (R-174) mean now? R-174 said: his hosted hub holds the Anima project and its runners, and the release server only checks, signs and… | Open. Recommendation: (A), with (A) of OD-W33 and OD-W34. It is the smallest set of parts: one hub, his runners, and the secrets of one environment. | [plan/decisions.md](plan/decisions.md) |
| OD-W37 | The Builds path of today (the Builds view, the builder of the desktop application) still signs through a hub that holds the key (R-117, BLD-045), and the only s… | Not removed now (R-194, operator, 2026-11-18: "B: leave it for now"; the letter is that of the question card, and its meaning is "leave", not choice (B) of this… | [plan/decisions.md](plan/decisions.md) |
| OD-W51 | Can a branch that changes only documents land in `dev` with the document gates alone, with no run of the full list on GitHub? R-254 says that the full list of 2… | Open. Recommendation: yes, for a branch whose changed paths are all documents by the rule of the fast tier (`quality/src/gates/tier.ts`); the job `base` of `gat… | [plan/decisions.md](plan/decisions.md) |
| OD-W75 | May task A2af take the contract changes of Section 7 of the A2ae record (OD-W62, R-906, CON-001)? K1: `prepareMachineOwnerPairing`, `confirmMachineOwnerPairing`… | Open. Recommendation: accept, with the exact K1 names fixed in the code commit (CON-002). | [plan/decisions.md](plan/decisions.md) |
| OD-W76 | Which algorithm and which place does the owner key of a machine use (OD-W62, R-890)? The A2g and A2m checks use Ed25519 file keys. K10 Section 15.2 uses ES256 b… | Open. Recommendation: (A). The daemon user and each build user cannot open the key in each case. | [plan/decisions.md](plan/decisions.md) |
| OD-W79 | How do the offer, the challenge and the receipt move between the administrator program and the Hub (OD-W62)? (A) Three daemon routes of K8, each signed by the c… | Open. Recommendation: (A). A relay that changes a value fails the comparison of the fingerprints or the owner signature. | [plan/decisions.md](plan/decisions.md) |
| OD-W77 | What does the read after a lost reply return (OD-W62)? The A2g lab returns the generation only while the pairing is current, and nothing for a withdrawal. (A) T… | Open. Recommendation: (A). | [plan/decisions.md](plan/decisions.md) |
| OD-W78 | How does a machine owner pair again after a withdrawal, a fence or a known restore, and what does the removal of the approving operator do (OD-W62)? Proposed: t… | Open. Recommendation: accept the proposal; bind the full tuple and do not take the generation from the machine. | [plan/decisions.md](plan/decisions.md) |
| OD-W82 | May task A5g add the private store as the K2 change and the inert migration of the A5f record propose (Sections 4 and 5, OD-W63, R-906, CON-001)? The schema `pr… | Open. Recommendation: yes, as proposed. The migration gets the next free number in 2200–2299 at implementation. The fence is then necessary before a restore and… | [plan/decisions.md](plan/decisions.md) |
| OD-W81 | How is a database with the private store restored and opened again (OD-W63)? Three questions. a: each restore follows the guard G1 to G9 of the A5f record (Sect… | Open. Recommendation: A for a, b and c. Until a decision, the proposed follow-up tasks T1 to T4 of the record and each later reader of the store wait. | [plan/decisions.md](plan/decisions.md) |
| OD-W80 | May a database login and the backup manifest show the row counts of the private tables (OD-W63)? PostgreSQL shows approximate counts (`pg_class.reltuples`, `pg_… | Open. Recommendation: yes for these two. No hub code, API, log or client reads or shows them, and task A5g tests the hub side. | [plan/decisions.md](plan/decisions.md) |
| OD-W83 | Where does the staging continuity record of task A2ah live at run time, so that a restore of the hub database does not restore it too (R-907)? The choices: (A)… | Open. Recommendation: (A) for development, with the access-class generation and the binding generations. Each choice still cannot detect a restore of both store… | [plan/decisions.md](plan/decisions.md) |
| OD-W84 | When the continuity record names the exact registration that disagrees, may the hub hold only that project service and keep its siblings available? An epoch dis… | Open. Recommendation: yes. The Hosting plan has the same rule for one uncertain hostname. | [plan/decisions.md](plan/decisions.md) |
| OD-W88 | May any current same-origin browser session of the reviewing operator withdraw a staging review with no fresh code? The withdrawal is a compare and set on the e… | Open. Recommendation: yes. A withdrawal only removes authority, so it must not wait for a code. | [plan/decisions.md](plan/decisions.md) |
| OD-W85 | Do all staging writes take their locks in this order: (1) `access.operators`, the operator row, `FOR NO KEY UPDATE`; (2) `access.api_tokens`, the browser sessio… | Open. Recommendation: yes to both. Add a deadlock test with source synchronization and with daemon enrollment. | [plan/decisions.md](plan/decisions.md) |
| OD-W86 | Is the key of a staging authority the triple of project, service UUID and registration UUID, with the repository association in the review target only? Does a r… | Open. Recommendation: yes to both. A new registration never gets an earlier receipt. | [plan/decisions.md](plan/decisions.md) |
| OD-W87 | Which K1 names, K2 tables and K7 error codes does task A2ai use for staging? Section 9 of a2ah-staging-authority.md proposes the mutations, the six `projects` t… | Open. Recommendation: accept Section 9 as the draft for a ruling (CON-001). | [plan/decisions.md](plan/decisions.md) |
| OD-MI1 | Does "Set up all" also replace an entry `anima` that a person wrote and that starts a different program (state `different`)? | Open. | [plans/cli-mcp-plan.md](plans/cli-mcp-plan.md) |
| OD-MI2 | Which agents are in the first build: the eight of 12.2? | Open. | [plans/cli-mcp-plan.md](plans/cli-mcp-plan.md) |
| OD-MI3 | May the command run the own program of an agent (`claude`, `codex`, `gemini`) to set it up, or must it only write files? | Open. | [plans/cli-mcp-plan.md](plans/cli-mcp-plan.md) |
| OD-MI4 | Does the application set up the agents by itself at the first sign-in? | Open. | [plans/cli-mcp-plan.md](plans/cli-mcp-plan.md) |
| OD-CMD14 | How does the command of step 1 get its one-time code? LNK-008 and Section 8.1 of hosted-mode.md keep the code out of command lines and out of the history of the… | Open | [plans/cli-mcp-plan.md](plans/cli-mcp-plan.md) |
| OD-CMD15 | Must the bridge carry the forward from a port of the device to the computer of the person (`ssh -R`)? Codex opens one for its desktop tools, and CMD-050 refuses… | Open | [plans/cli-mcp-plan.md](plans/cli-mcp-plan.md) |
| OD-CMD13 | What keeps the list current when no Anima.ing program is open? (A) A small timer of the person (a `LaunchAgent` or a systemd user timer). (B) Only a run of `ani… | Open | [plans/cli-mcp-plan.md](plans/cli-mcp-plan.md) |
| OD-C3 | Level 2, parked: which tolerances does the conformance test use? | Set them from the C4 measurements (RNG-032). | [plans/compute-plan.md](plans/compute-plan.md) |
| OD-C4 | Level 2, parked: are the block adapters offered to the Shard project first? | Yes: offer them to the Shard project first. Keep them in `blocks/` only if Shard does not accept them. | [plans/compute-plan.md](plans/compute-plan.md) |
| OD-DRS6 | The patents of H.264. The gateway has an encoder that Anima.ing builds. The licence that Cisco pays covers only the file that Cisco itself gives out. The patent… | Open. The session proposes a question to a lawyer first, as this row is no legal advice. | [plans/direct-sessions-plan.md](plans/direct-sessions-plan.md) |
| OD-E3 | Later sync only. Aggregator for the US accounts (BofA, Chase, Robinhood, Acorns) | SimpleFIN Bridge. It is for private persons and it is paid, each year. Check each institution on bridge.simplefin.org before payment. HSBC HK and Revolut use st… | [plans/extensions-plan.md](plans/extensions-plan.md) |
| OD-E8 | Obsidian two-way sync | Read-only in this version (WRT-005). Decide after XP-03. | [plans/extensions-plan.md](plans/extensions-plan.md) |
| OD-E10 | Later holdings only. Price source for holdings that the source does not price | IBKR, Coinbase and Gemini give their own prices. For MetaMask tokens and the SimpleFIN holdings, select one free price API. | [plans/extensions-plan.md](plans/extensions-plan.md) |
| OD-E19 | More ways to deliver a reminder or a notification: the desktop and iOS applications subscribe to the channel, and message channels as plug-ins, such as those of… | Not decided. E0-7 builds the delivery to an open application and to ntfy (REM-008). Recommendation: record the channels and the licences of those projects first… | [plans/extensions-plan.md](plans/extensions-plan.md) |
| OD-E34 | Two approved rules give a different warning for the same clock offset. MET-036 of the design specification (R-602, 2026-12-02) says: above 5 seconds the device… | Open (added 2026-12-05 by the session of task E0-4 T10). Recommendation: A. The hub measures the offset as its time when the body arrives less the time of sendi… | [plans/extensions-plan.md](plans/extensions-plan.md) |
| OD-HOST-34 | The origin of a hosted hub is `unix:<path>`. Contract K10 Section 6.4.2 names only the scheme, the host and the port, so the applications program of a machine o… | A (R-693): a machine of a hosted hub does container work. Contract K10 Section 6.4.2 gives it by the pair `link:sha256:` and the fingerprint of the transport ke… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-55 | How does the catalogue know that a person or an agent read a generated entry (SF-255)? | Each generated entry gives its review state: `not-reviewed`, or `reviewed` with `by` (the name of a person) and `on` (the day); the generator writes `not-review… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-56 | Who may install an entry of the class shell, now that the header that names an agent is the claim of the client (SF-253)? | Only a person signed in to the Anima app in a web browser (a browser token whose request does not name an agent). A login token gets `SHELL_NEEDS_PERSON`: the `… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-57 | What does the install of a generated entry need from a request that is not the Anima app in a web browser (SF-253)? | A passed test on a machine with the image of the entry: `last_test` gives the digests that it ran with, and a pass with other digests does not count. Else `GENE… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-58 | The ports of Anima and the interpreters of the shell check (SF-254)? | ` are a shell. A pin update resets a passed test on a machine to `not-tested`; a pass stays only for the digest that it ran with. Made overnight on this recomme… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-2 | Do you approve HOST-004 to HOST-007 (the home machine, the data copy, the move, and the start on a different machine)? HOST-008 is approved (R-212) and HOST-009… | Yes, after stage 2 is in use. It blocks no task of this plan. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-35 | Each folder of `binds/` can be reached only by the user of the applications program (Section 6.4.5 of the contract), so a service that does not run as root cann… | B. The folders above it stay closed, so no other user of the machine reaches the leaf. It blocks no part of part 1 of task H31; part 2 makes the folders. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-36 | Docker writes the key `https://index.docker.io/v1/` for a login at Docker Hub. "Registries with a login" (Section 6.4.2) permits no `/` in a name, so the applic… | A. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-37 | Values that the contract leaves open and that part 1 of task H31 chose: `tmpfs` with `rw,noexec,nosuid,nodev` and no size; the log with `max-size` 10m and `max-… | A, after the two versions are checked against the release notes of Docker and of Compose. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-38 | Which levels of a database does Anima offer (R-301, HOST-048)? A: level 1 only, one server with copies to a second machine. B: levels 1 and 2; level 2 is two se… | B, with level 1 as the default and level 2 after the copies of level 1 work (HOST-042). Not C: sharding needs an application that is written for it, and none of… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-41 | One server of PostgreSQL for each machine, with a database and a user for each application, or a server of its own in the project of each application (Section 1… | A. It matches your words "letting one server be the db", uses less memory, and level 2 makes one replica of one server. It needs a change of contract K10 Sectio… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-42 | Must the operator see the password of a database (HOST-041 says "shows its connection text one time")? A: no; the password is made on the machine and stays in t… | A first; B when a tool outside the machine needs the database. With A the hub never holds the password. Made overnight on this recommendation (R-324). Confirmed… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-45 | May an entry with the mark `network-port` publish a port below 1024 when the machine has "Open to the network" on (R-229)? The rules of task H28 permit publishe… | A. Port 53 is the reason to install Pi-hole; the mark names the exact port, and the setting at the machine stays the gate. It needs a change of contract K10 Sec… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-46 | For your local network, on a hosted hub, where do the bytes go (Section 16.6 of hosted-applications-stage-2.md)? A: no proxy for the local network; the machine'… | A. One proxy; a hub that you host on your local network gives you the names there. Made overnight on this recommendation (R-324). Confirmed (R-803, operator, 20… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-47 | Streams on a hosted hub before the door has an address for each hub (Section 16.6)? A: no; streams only on a hub that a person hosts until then. B: the door giv… | A. A range of ports on one address is hard to keep apart and to limit. Made overnight on this recommendation (R-324). Confirmed (R-803, operator, 2026-12-10). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-48 | UDP through the link (Section 16.6)? A: TCP streams first; UDP after a change of the link contract and its security read. B: no UDP through the link; UDP only w… | A. Made overnight on this recommendation (R-324). Confirmed (R-803, operator, 2026-12-10). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-49 | Which access does a route have in the first version (Section 16.6)? A: public and private (your devices on the network of Anima). B: also a sign-in of Anima in… | A, then B after its design. Made overnight on this recommendation (R-324). Confirmed (R-803, operator, 2026-12-10). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-50 | The three tiers of the catalogue of LinuxServer.io (Section 15.4 of hosted-applications-stage-2.md): tier 1 tested by Anima (one click, also by an API key or an… | A, as a ruling of its own: tier 2 changes R-300 (2) and (3), which keep "each entry is tested" (SF-250). With B the list is nearly empty until a test machine ru… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-51 | May a file from the hub set `shm_size` (Section 15.8)? It lets 85 more images of LinuxServer.io in, mostly desktops in a browser. A: yes, not more than the memo… | A. Shared memory inside the container gives no right on the machine. A change of contract K10 Section 6.4.4, for its owner. Made overnight on this recommendatio… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-52 | How often does Anima pin a new digest of an image of LinuxServer.io (Section 15.5)? A: on a new version of the application, on an advisory, else each month. B:… | A. B is about 200 changes and many machine tests each week. Made overnight on this recommendation (R-324). Confirmed (R-803, operator, 2026-12-10). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-53 | Where do the machine tests of the catalogue run (Section 15.5, task H37)? A: a test machine of yours, each night, a fixed number of entries. B: a machine of the… | A first. It needs a machine that you name; it is your step. Made overnight on this recommendation (R-324). Confirmed (R-803, operator, 2026-12-10). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-54 | Entries that are a shell (desktops in a browser, code editors, SSH, pages with no sign-in; Section 15.7, SF-247): a credential that the machine makes is require… | A first: "private" is each node of the network of Anima, the containers of each machine included. Made overnight on this recommendation (R-324). Confirmed (R-80… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-75 | K10 version 0.6 Section 6.4.9 (R-689) empties each live volume and `binds/<name>` before the copy back of a way back with `data` true. R-689 accepted that a way… | Open. Recommendation: A. A restore that writes no live place cannot leave the application stopped with mixed data, and the operator keeps the choice between the… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-76 | Three corrections of the accepted copy step of `application_apply` (K10 Section 6.4.6), Q2 to Q4 of Section 9 of h175-isolated-recovery.md. Q2: add a digest of… | Open. Recommendation: A, A, A. The record also proposes, with no decision needed, the corrections F4, F5 and F8 of the same text. H61 waits for this decision be… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-77 | The rules of the proposed `application_restore`, when OD-HOST-75 is A or B: Q5 to Q8 of Section 9 of h175-isolated-recovery.md. Q5: a login or a browser session… | Open. Recommendation: A, A, A, A. Task H189 writes the text after this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-78 | Is the protected check of R-907 for the applied commit of H87 the job ledger of the Hub (layer L) and a receipt that the machine keeps and sends in its signed c… | Open. Recommendation: A. Only the receipt is outside each restore of the Hub database. The H87 activation waits for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-79 | After a restore of the Hub that nobody detected, can the H87 read show the restored commit when the machine receipt names the same job (H171 record, Section 4.5… | Open. Recommendation: A. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-80 | Approve the K1 status root `applicationAppliedSourceStatus` of Section 7.1 of the H171 record (CON-001), and does a read key get the reason when the commit is u… | Open. Recommendation: A. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-81 | Add a trigger of the database owner that removes the H87 record of an application at each claim of a host job of that application (H171 record, Section 7.2; mig… | Open. Recommendation: A. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-82 | For the update owner (daemon-and-hub-update-plan.md): does the release that turns the H87 read on (T8 of the H171 record) need a ROL-036 exception? Today the on… | Open. Recommendation: A, only after T6 (task H203) passes. The update owner answers. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-83 | A refusal of `containers(deviceId)` gives only `extensions.code` and a fixed sentence. The code alone does not tell who can correct it: `CONFLICT` is the machin… | A. The Hub already holds each cause as a typed error, and an unknown reason stays readable as today. Recorded by H176 (2026-12-18). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-84 | A Hub older than `DeviceWork` (K1, 2026-12-05) refuses the whole lookup of `anima hosting readiness`, `hosting setup`, `catalogue plan` and their MCP tools, and… | A. It adds to the output and removes nothing. Recorded by H176 (2026-12-18). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-85 | The JSON of `anima hosting readiness`, `hosting setup` and their MCP tools gives no read time for the Docker, Compose and version observations (H176 record, Sec… | A. It adds to the output and removes nothing. Recorded by H176 (2026-12-18). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-86 | The one-machine `anima catalogue plan` gives no `OFFLINE` for a machine that is down and no `metricsStale`; the comparison with `--also` (H134) gives both. H134… | A. The same machine then gives the same fit in both forms. Recorded by H176 (2026-12-18). | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-88 | Two contract details of the H172 review (record, Section 7). a: a new value `LISTENER_IDENTITY` of the K1 enum `ApplicationRouteWait`, after `APPLICATION_RECORD… | A for a, so that a person sees why a recorded application does not serve; it applies to each answer of OD-HOST-87. A for b; the cause stays in the log of the ma… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-148 | Can an application whose container starts as root have a name? The H172 record permits only a service that is not root. But 18 of the 44 catalogue entries that… | Open. Recommendation: A. The question before R-NEW-appidentity said "Catalogue apps work unchanged", and B does not give that. The text of task H205 has A, mark… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-149 | How does the administrator let the hub open an application through the link (R-796)? A: one command at the machine for each application, as R-796 says; a privat… | Open. Recommendation: B, after the first application works with A. With B, a person adds a name with no step at the machine. The cost: a person who controls the… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-89 | Where is the rollback-resistant evidence for the hostname holds and receipts of H118 and H119 (H173 review)? A restore of the Hub database can erase a hold or d… | Open. Recommendation: D now. A later for automation, after a design and security review of the witness. H118 and H119 wait for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-90 | A Hub has exactly one operator account (OD-2 in the design spec, and the unique index `operators_single` of migration 0002). Who confirms a recovery revision of… | Open. Recommendation: B, the only option that a Hub can have today. The review page says that the same person confirms. A only after a multi-operator contract c… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-91 | Does the first hostname draft of H119 refuse a name two or more labels below the wildcard, such as `a.b.apps.example.test` under `*.apps.example.test` (H173 rev… | Open. Recommendation: A. H119 waits for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-92 | How long does a hostname hold of H119 stay without a receipt (H173 review)? A: 30 minutes, the same as an H109 request. B: a different time that the operator gi… | Open. Recommendation: A. H119 waits for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-93 | Two keys can select overlapping zones, such as `example.test` and `apps.example.test`, and each gets its own wildcard preview (H115, H117, H173 review). A: perm… | Open. Recommendation: A. H119 waits for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-94 | Approve the proposed hostname draft contract in the H173 review as K1 text for H119 (CON-001)? A: approve it with the answers to OD-HOST-89 to OD-HOST-93. B: ch… | Open. Recommendation: decide it after OD-HOST-89. With answer D there, keep the contract proposed. H119 waits for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-95 | Task H174 compares owned machines before enrolled customer capacity. What does that order mean for the models of account discovery? A: `owned` offers first, the… | A. The H174 model tests use this order. T3 of the H174 record, task H214, waits for this answer. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-96 | V1 account discovery names no Hub and no machine, so task H174 cannot bind an observation to this Hub or to an enrolled machine (the H174 record, G1 to G3 and G… | a = A, b = B, c = A, d = A. With b = B the Hub, the CLI and MCP read one value; A is correct only for a page that a browser opens. With d = A the page says whic… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-97 | Three rules of the H174 model need a decision before a contract has them. a: one discovery revision names one observation of the whole page. The same revision a… | a = A, b = A, c = B for version 2 and A until then. b keeps unknown capacity unknown (Phase 1 acceptance). T1 of the H174 record, task H212, waits for this answ… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-98 | Account discovery uses only the workload `vpn` now. The handoff asks for a workload-specific permission for builds. a: the workload name for public source build… | a = A, b = A, c = B. The placement read refuses an API key now (D-23), so C needs a new grant. T1 and T3 of the H174 record, tasks H212 and H214, wait for this… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-99 | Approve part 1 of Section 7 of the H178 record (CON-001): the delivery check of Section 4 for a job that a Compose handoff receipt queued? The job carries the m… | Open. Recommendation: A. Only the release check stops a file after a change between the queue and the release (Section 5). H186 and the follow-up tasks H230 to… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-100 | When the branch moves after the queue of a confirmed repository handoff, does the file release give the confirmed commit (H178 record, Section 4.5)? A: yes; H87… | Open. Recommendation: A. The release then reads no provider while it holds the job lock. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-101 | Part 2 of Section 7 of the H178 record: what may an API key or an MCP tool give for a Compose handoff for H85 and H86? Today the K10 Section 6.4.12 row of `appl… | Open. Recommendation: A first. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-102 | A replaced enrollment of the same device can get the Compose file and the environment file of an apply that the old enrollment claimed and that is `preparing` o… | Open. Recommendation: B. The cost: an apply whose daemon enrolls again during the attempt fails with `secret_failed`, and the operator applies again. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-103 | Which supplier gives the GPU machines of Anima Cloud for HOST-061 and HOST-062? R-910 excludes Amazon Web Services, Microsoft Azure and Google Cloud. Hetzner se… | Open. Recommendation: read the cloud GPUs of Vultr, the supplier of the VPN pilot, first: the hourly price, the regions and the terms for resale. Until a decisi… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-104 | How does the applications program prove which volume a container of an installation attaches (H182 record, F1, F2 and Section 6.1)? Docker gives a volume no ide… | Open. Recommendation: A. A label of a local volume does not change after its creation; this is a Docker fact that T5 of the record tries. H192 and T1 to T3 of t… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-105 | When the volumes of a purge (`application_remove` with `volumes` true) changed after the preview, what does the program do (H182 record, F3, F4 and Section 6.2)… | Open. Recommendation: A. Today the path by the project label removes a replacement. In the model, which takes the untried Docker fact D3 (a `volume rm` of many… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-106 | Does a cleanup (`docker_prune`) carry the exact IDs of its preview (H182 record, F6, F7 and Section 6.3)? Today the item holds classes only, and the application… | Open. Recommendation: A, as the handoff says ("Reject a changed set"). T6 of the record waits for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-107 | Is there a numeric history of one installation, and who may read it? The H180 record proposes it in Section 6.2: one-minute CPU and memory points of the contain… | Open. Recommendation: A, if the operator wants the history. It keeps one purpose for each grant and the H82 rules. R-864 keeps a history-only credential for a s… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-108 | What form does the H114 replacement of a route take (H183 review)? Today a replacement is a removal and a new route, so a refused new route leaves the name with… | Open. Recommendation: A. It keeps the receipts, the audit trail and the proxy key on one route ID. A and B change SF-233 and the text "fixed when the name is ad… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-109 | How does a review show the redirects of this Hub that name a route, at removal and at a hostname change (H183 review)? Today only the direct browser dialog show… | Open. Recommendation: A. Links, bookmarks and DNS records outside the Hub stay unknown, and the review says so. H114 waits for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-110 | A public redirect has no port, so no claim gives it the consent at the machine, and it never serves (H183 review). Which rule applies to a public redirect? A: i… | Open. Recommendation: A. It keeps a public redirect behind the consent of the machine for its application (the scope of R-828). A new redirect name needs no new… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-111 | Does the Hub issue a one-use preview receipt for the removal (H88) and the rollback (H91), and later for an H89 settings change, as Section 5.1 of h179-change-r… | Open. Recommendation: A, the receipt as Section 5.1 gives it. B (an expected device and version in the mutation, no stored preview) binds the version but gives… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-112 | When a claimed host item that changes Docker ends `failed` with `orphan`, does the Hub show "Outcome unknown" and hold the installation or adopted project (Sect… | Open. Recommendation: A, the mark and the fence: a fresh preview before the next change, and a settled Apply before a rollback or a settings change. B, show "Ou… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-113 | Does the applications program record an opaque adoption revision that the adopted list reports and that each `adopted_apply` carries, so that the machine refuse… | Open. Recommendation: A, the revision at the machine. B (the Hub compares the stored folder and files) is advisory only, because the stored list can be old. Unt… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-114 | What does the daemon hold in memory after it cannot write the keep file of a copy? Today the `model_keep` fails with `limit_disk`, but the daemon holds the new… | Open. Recommendation: A. It holds T2 of the H181 record. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-115 | What happens to the copies of a variant that an add under an existing model name replaces? The accepted K1 text of `addLibraryModel` (L1-4, R-343; the trust of… | Open. Recommendation: B. It holds T5 of the H181 record. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-116 | What may the Hub call "served", and may the route take a copy whose server is not `ready`? Today a listening port makes a server `ready`, a router that does not… | Open. Recommendation: A. It holds T4 of the H181 record. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-117 | Where does the independent verifier of a Cloudflare credential run (H184 record)? A successful zone read cannot show that a credential is limited to the zone. O… | Open. Recommendation: D now and A when enrollment opens. The Cloudflare parts of H115 and the provider writes of H118 wait for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-118 | Five rules of the proposed review of provider evidence (H184 record). a: only the signed-in browser operator submits an attestation (A), or the requester key ma… | Open. Recommendation: A for each item. Widen OD-HOST-89 only by a decision of the operator. T2 of the H184 record waits for this decision. | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-119 | Approve the proposed contract diff of Section 9.2 of the H184 record as K1 and K2 text for H115 (CON-001)? A: approve it with the answers to OD-HOST-117 and OD-… | Open. Decide it after OD-HOST-117. With answer D there, the contract stays proposed. With answer A there, the recommendation is B: add the pin operation and its… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-120 | A device threshold episode can open in the first round after a mute expiry, on a window whose final minute begins before the expiry (H188 record, F5). Today tha… | Open. Recommendation: B, so that each notice after a mute rests on at least one complete minute of evidence after the expiry. The cost of B is a later notice: l… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-121 | Does R-868's disposable approval cover a round driver in the test-support Hub? Today only tests start a threshold round (H188 record, F1 and T6). The status lin… | Open. Recommendation: A. HT-410 checks the H125 screens with the evidence, incident and mute that a disposable Hub decides, and only a round makes that evidence… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-122 | Does the direct default install bind the recipe revision that its H73 plan read (H177 record, F5 and Section 7.3)? Today `installCatalogueEntry(entryId, deviceI… | Open. Recommendation: A. It is optional, so older clients keep working, and the person installs only the recipe that the plan showed. The ports and sockets stay… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-123 | Two questions on the text of Section 7.2 of the H177 record for catalogue-overrides.md (R-856, CON-001). a: do you approve the two built rules of part a as an a… | Open. Recommendation: a A and b b2. Part a writes what the tests of the record prove. b2 compares the file with what the machine checked, and its cause names th… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-HOST-126 | How does a recipe give an optional variable that its application refuses when the variable is empty (R-915, HOST-047, task H276)? An optional variable whose lin… | Open. Recommendation: B now, as built in task H276: a local or OpenAI-compatible service, such as Ollama at `/v1`, wants `max_tokens`, and B gives it. The cost… | [plans/hosted-applications-plan.md](plans/hosted-applications-plan.md) |
| OD-OFR4 | DeepInfra's subprocessor page (2024-09-06) names Amazon Web Services and Google Cloud Platform. Does the supplier rule of the business plan cover the subprocess… | Open. Recommendation: A. The page is two years old, and DeepInfra's blog says that it runs its own GPUs. Build nothing that depends on the answer until DeepInfr… | [plans/hosted-offering-plan.md](plans/hosted-offering-plan.md) |
| OD-MOT-1 | Under reduced motion the opacity fades of 150 to 200 ms (`duration-fast`, `duration-base`) stay; only movement and scale stop. Does "reduce" also make the fades… | Keep the fades: a short fade moves nothing, and it shows that the content changed (MOT-041) | [plans/ui-site-language-plan.md](plans/ui-site-language-plan.md) |
| OD-AGL1 | Where is the list? | A. One place for agents; the mockup of v2 already asks this question. It changes AXT-046 | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL2 | Does the hub hold a row for each live agent (a state and times), where today it holds only sums? | A. It is the layer itself. It is the dashed box of the v2 mockup | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL3 | Does a branch name leave a device? | A. The limit of characters of AGL-017 stops an injection, not a disclosure: a name such as `fix/acme-breach-ticket-812` passes whole, and each agent that reads… | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL4 | Who writes the hooks into the configuration of an agent program? | A. B changes a file of a different program with no word of the person, on each computer that signs in | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL5 | Is the repository name in the alert? | A for a channel of a different party (ntfy, a webhook); B can be a setting later | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL7 | How is a session kept? | A on a hub of Anima.ing, where the hub has no SSH login of the person; B stays for a hub with SSH. C is the smallest and loses the fourth part of the direction | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL8 | Can a start of a kept session take an argument or a first prompt? | A. A prompt through the hub is text of a session at the hub, and a free argument is a command line | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL9 | Is the layer on for a hub that Anima.ing runs? | B until HM-T23 | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL10 | Does the alert reach the phone application? | A. The phone application is on a branch | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL11 | When does the build start? | B. AL0 is a record of one day and tells if the core of the layer can work | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL13 | Can a kept session be reached through a hub of Anima.ing? (SF-114) | A | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL14 | How does a start of a kept session reach the machine? (SF-115) | A first; B when the device key exists (task W7). Not C: a person who controls the hub then starts an agent in each repository of each machine whose setting is o… | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL15 | Is a unit with no sandbox, beside the daemon, accepted for the kept sessions? (SF-116) | A | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL16 | Is it accepted that each program of the same user, also a coding agent with a shell, can write a false state, set the two settings of the machine, type into a k… | A for his own machines. B is the measure that would close it, and it is the work of W2 | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL17 | Which environment does an agent in a kept session get? (SF-118) | A if OD-AGL14 is A or B; with C only B | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL18 | Which identifier does a row have at the hub? (SF-122) | A | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL19 | What does an alert give a channel of a different party? (SF-125) | A for ntfy and a webhook; B and C for a channel that the person runs | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-AGL20 | Which gate is before the first code? (SF-130) | A. The rows and the alert go to a hub of a different party too | [proposals/agent-layer.md](proposals/agent-layer.md) |
| OD-MEM1 | R-766 put shared memory later, for paid or larger hubs. Do you open it now? | Open | [proposals/agent-memory.md](proposals/agent-memory.md) |
| OD-MEM2 | When can other agents use a fact that an agent saved? | Open | [proposals/agent-memory.md](proposals/agent-memory.md) |
| OD-MEM3 | Do facts go to agents of all vendors? | Open | [proposals/agent-memory.md](proposals/agent-memory.md) |
| OD-MEM4 | Do facts become old by themselves? | Open | [proposals/agent-memory.md](proposals/agent-memory.md) |
| OD-MEM5 | Does the device note (DEV-038) become a fact? | Open | [proposals/agent-memory.md](proposals/agent-memory.md) |
| OD-MEM6 | Does Anima.ing import the memory files of the agent programs? | Open | [proposals/agent-memory.md](proposals/agent-memory.md) |
| OD-THR122 | Does the hub project and the dispatcher environment (Section 4.21) serve row 4.24, Agent threads and mobile Code? (yes/no) | Open. Recommendation: yes. It is the "any machine" of THR-074 and a new choice at the start of mobile Code (M2-8, R-429). Row 4.7 (jobs) and row 4.21 (the share… | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR123 | What AI may run on a rented machine or on another person's machine? (A) Other people's machines run only non-AI container jobs; AI agents run only on the person… | Open. Recommendation: A. It keeps every consumer sign-in with its owner (BOT-020, BOT-066) and keeps agent threads, which run as the daemon's user with Full acc… | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR124 | Whose machines are in the first version besides the person's own? (A) Rented machines only (Anima.ing rents them, or the person's own Hetzner project). (B) Rent… | Open. Recommendation: A. Rented machines are already devices of the person (CVM-018) and are in the plan. B needs OD-THR125, a broker and the per-job VM of PRO-… | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR125 | May a machine of one person run container jobs for another person's hub through a broker that Anima.ing runs, without joining that person's network, as a bounde… | Open. Recommendation: yes as a direction only, with the requirements written in other-operators.md, and no task before OD-THR124 is B or C and a per-job VM is a… | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR126 | Should STO-001 name the shared project folder of AXT-054 as a bounded exception, limited by the size of a hosted folder that AXT-054 leaves to the hosted offeri… | Open. Recommendation: yes. STO-001 (R-675) keeps bulk data off the hub's disk; AXT-055 (R-714) needs a live directory on the hub's disk because the hub syncs a… | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR127 | Should the last sentence of THR-023 ("Under OD-THR4 option B the hub asks the daemon ... and does not keep them") be marked as not in force, since R-292 decided… | Open. Recommendation: yes, as an editorial fix. It changes no behaviour: THR-012 as changed already governs. | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR160 | Is the wall of the daemon around a run on the one-click hub (TH220, R-782) enough, or does the run need an account of its own? | Open. The operator decides. Until then, TH220 is built as A and K12 Section 14 says that it is not a boundary. Both options need administrator rights on Ubuntu… | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR164 | When does the loop of a pull request run by itself (THR-306 to THR-310)? | Open | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR165 | What occurs when a commit seems to have a secret (THR-314)? | Open | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR166 | Which agent does a review (THR-328)? | Open | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR167 | Can a review go to GitHub (THR-335)? | Open | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR172 | OpenCode does not confirm that it asks, and the variable that turns off the settings of a repository is in no document (record, Section 4). OpenCode makes new v… | Open. A is built | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-THR173 | With no sign-in, OpenCode can use free models that its vendor hosts. The terms permit the vendor to use the content of an account that does not pay to improve i… | Open. A is built | [proposals/agent-threads.md](proposals/agent-threads.md) |
| OD-SBS1 | Is the heavy line something that the agent asks for, or is it automatic? | Open | [proposals/agents-side-by-side.md](proposals/agents-side-by-side.md) |
| OD-SBS2 | What does a warning do? | Open | [proposals/agents-side-by-side.md](proposals/agents-side-by-side.md) |
| OD-SBS3 | How many heavy commands can run at one time? | Open | [proposals/agents-side-by-side.md](proposals/agents-side-by-side.md) |
| OD-SBS4 | Can computers send the names of changed files to the hub? | Open | [proposals/agents-side-by-side.md](proposals/agents-side-by-side.md) |
| OD-SBS5 | Do agents get the titles of other threads? | Open | [proposals/agents-side-by-side.md](proposals/agents-side-by-side.md) |
| OD-AI4 | Is a pane that runs the vendor program as the user of the operator the first way to run an AI agent? | Yes. It is the way that works with a subscription. A run in a container stays in agent-runs.md and comes later. The daemon gets one new function, the session se… | [proposals/ai-direction.md](proposals/ai-direction.md) |
| OD-AI6 | Does the automatic choice of a model wait? | Yes. The operator or the caller names the model. The rule "cheapest model" of a bot waits for its own decision. | [proposals/ai-direction.md](proposals/ai-direction.md) |
| OD-AI7 | Does job 1 get its own row in Section 4 of the work plan, before row 4.5? | Yes: one row "AI agents: usage and panes", tier 2b, before the model service. Row 4.5 keeps its number. | [proposals/ai-direction.md](proposals/ai-direction.md) |
| OD-BOT1 | Is breadth, as the agents that Orca lists, a goal of the first release of Bots, and is the generic runner (BOT-039) the first work of Bots after the agent panes… | Proposed, not ruled: yes. A custom entry gives all 34 agents at launch-and-watch depth for the cost of the panes work. The panes work (AIS-009 to AIS-013, OD-AI… | [proposals/bots.md](proposals/bots.md) |
| OD-BOT2 | Which agents get a Tier 2 catalog entry, and in what order (BOT-043)? | Proposed, not ruled: the order of BOT-043. It comes from GitHub stars on 2026-11-17, a weak signal, and no public number exists for the closed agents (Cursor, C… | [proposals/bots.md](proposals/bots.md) |
| OD-BOT3 | Inside Tier 1, does the generic ACP adapter come before the named adapters of Claude Code and Codex (BOT-042)? | Proposed, not ruled: no. Claude Code and Codex first, as the two agents that Anima.ing detects today and that most operators have. The note estimates each of th… | [proposals/bots.md](proposals/bots.md) |
| OD-BOT4 | Does Anima.ing list Crush at all (BOT-044)? | Proposed, not ruled: no, until counsel has read the "Competing Use" clause of its licence. | [proposals/bots.md](proposals/bots.md) |
| OD-BOT5 | May an operator run `agy` or Gemini CLI on a consumer Google login in a pane that he drives by hand (BOT-045)? A reply on the Google tracker of 2026-11-12 says… | Proposed, not ruled: a bot never uses that login (BOT-036). A person's own terminal pane is his own use, and Anima.ing offers no entry for it. | [proposals/bots.md](proposals/bots.md) |
| OD-BOT6 | Do the agents that speak ACP only through a program that their vendor did not publish (Pi with `pi-acp`, Muse with an unofficial adapter) run through the ACP ad… | Proposed, not ruled: no. They stay terminal entries (BOT-039) until the operator rules. | [proposals/bots.md](proposals/bots.md) |
| OD-BOT7 | Do the 14 agents with no checked terms row show as "terms not checked" in the first release (BOT-041, BOT-043), or does a person read their terms first? | Proposed, not ruled: show them only as custom entries with "terms not checked" (Tier 3); read the rows of Tier 2 before the release (BOT-043). | [proposals/bots.md](proposals/bots.md) |
| OD-BOT8 | May Anima.ing start the unmodified `claude` program against a local server that is not Anthropic's (BOT-052)? Anthropic does not support it and has no text that… | Proposed, not ruled: yes, as an option, with the safe values of BOT-052 and a note in the pane that Anthropic does not support it. The traffic never goes to Ant… | [proposals/bots.md](proposals/bots.md) |
| OD-BOT9 | What is the default mode of a fallback (BOT-051): off, ask each time, or start by itself? The operator ruled full auto for the security choices (R-120). Return… | Proposed, not ruled: ask each time. A model with less skill has the same rights, so a start by itself is a choice for each project. | [proposals/bots.md](proposals/bots.md) |
| OD-BOT10 | Does AIS-022 ("must not read ... a usage limit"), which R-135 approved, forbid that the daemon notices the limit message that the program prints in a pane (BOT-… | Proposed, not ruled: no, because it reads no quota or account. The text of AIS-022 then needs one sentence. If the operator says yes, only the manual start stay… | [proposals/bots.md](proposals/bots.md) |
| OD-BOT11 | Which local model does the fallback use? Stephen named Qwen 3.8. The open Qwen3.8 weights are the 27B and the 2.4T. | Proposed, not ruled: Anima.ing sets no default model. It offers the variants that the fit verdict of the device allows (BOT-048), with Qwen3.8-27B first for a d… | [proposals/bots.md](proposals/bots.md) |
| OD-BOT12 | Does the fallback keep the standing permissions of the stopped session (BOT-006, BOT-051)? | Proposed, not ruled: no. It starts with fewer rights (no push to a shared branch, no delete), and the operator adds them. | [proposals/bots.md](proposals/bots.md) |
| OD-BOT13 | Is the server on the same device in the first version (BOT-049), or on any device of the operator? | Proposed, not ruled: the same device. A server on another device waits for the spike of the path from one device to another. | [proposals/bots.md](proposals/bots.md) |
| OD-BOT14 | Does the fallback also cover Codex when it stops on its limit? | Proposed, not ruled: later. Claude Code first. The terms of Codex are unclear (BOT-033). | [proposals/bots.md](proposals/bots.md) |
| OD-CVM5 | Which provider gets a sign-in with its approval page? (A) DigitalOcean only, as the design in "An approval page of the provider" says. (B) None: one command and… | Open. | [proposals/cloud-machines.md](proposals/cloud-machines.md) |
| OD-CVM6 | Is the new place of "New server" approved (CVM-035, item 3; PLN-019)? Part 1 of the mockup own-cloud shows it: (A) a button "New server" beside "Add device" whe… | Open. | [proposals/cloud-machines.md](proposals/cloud-machines.md) |
| OD-PNL1 | Are Agents and Projects a part of the foundation, or extensions that are on by default? OD-E13 (operator, 2026-11-13) ruled that Projects is not a part of the f… | Proposed, not ruled: extensions that are on by default (PNL-006). It keeps EXT-005 and OD-E13, and the operator can still turn them off. Only EXT-001 and EXT-00… | [proposals/default-panels.md](proposals/default-panels.md) |
| OD-PNL2 | What does "runner" mean in "add runners on easily": an agent runner (BOT-039), a build runner of GitHub Actions (PRO-027), or both? | Proposed, not ruled: both, in one choice on "Add runner" (PNL-005). The two flows stay separate. | [proposals/default-panels.md](proposals/default-panels.md) |
| OD-PNL3 | Which features move out of the foundation as extensions? | Proposed, not ruled: none. Bookshelf (Library, Section 4.14), Maps (Map, Section 4.1) and the others are extensions already. The map canvas component stays shar… | [proposals/default-panels.md](proposals/default-panels.md) |
| OD-PNL4 | Does the first-start question of EXT-008 stay, with Devices, Agents and Projects already selected, or is it removed? | Proposed, not ruled: keep it for a local and a self-hosted first run, and leave it out of the hosted first run (HMD-037). | [proposals/default-panels.md](proposals/default-panels.md) |
| OD-PNL5 | Is the Agents page a new extension, or the extension "AI coding sessions" with its panes and its usage? The text of sessions (AIS-001 to AIS-008) needs the vaul… | Proposed, not ruled: one default-on extension "Agents" with the agent tools (Hermes Agent; Herdr left the tools by R-389; agent-tools-as-extensions.md; AIS-009… | [proposals/default-panels.md](proposals/default-panels.md) |
| OD-PNL6 | Does the phone layout show the same three panels? It has four destinations: Devices, Sessions, Logs and Settings (MOB-010). | Proposed, not ruled: not in the first version. Show Agents and Projects on the phone later. | [proposals/default-panels.md](proposals/default-panels.md) |
| OD-GOA1 | Who runs the loop when the agent program has a goal function of its own? | Open | [proposals/goals-with-proof.md](proposals/goals-with-proof.md) |
| OD-GOA2 | What is the default limit? | Open | [proposals/goals-with-proof.md](proposals/goals-with-proof.md) |
| OD-GOA3 | Can an agent start a goal for its own child thread? | Open | [proposals/goals-with-proof.md](proposals/goals-with-proof.md) |
| OD-GOA4 | What occurs when the agent changed the tests? | Open | [proposals/goals-with-proof.md](proposals/goals-with-proof.md) |
| OD-GOA5 | Does a goal continue by itself after a restart? | Open | [proposals/goals-with-proof.md](proposals/goals-with-proof.md) |
| OD-GOA6 | Can a second agent stop a goal (GOA-030 to GOA-032)? | Open | [proposals/goals-with-proof.md](proposals/goals-with-proof.md) |
| OD-GOA7 | Which program is the checker? | Open | [proposals/goals-with-proof.md](proposals/goals-with-proof.md) |
| OD-GOA8 | Is the separate checker on by default? | Open | [proposals/goals-with-proof.md](proposals/goals-with-proof.md) |
| HM-D12 | What must the phone app have before a phone can use "Sign in"? | Build M5-1 with M3-1. Not ruled. | [proposals/hosted-mode.md](proposals/hosted-mode.md) |
| HM-D31 | Before the first move (HMD-079), does task HM-T44 test two relay nodes of one region on one host against the advice of upstream? | Yes. Test it in HM-T44, and keep HM-D23 unless the test fails. The test on the pool host itself is not done. | [proposals/hosted-mode.md](proposals/hosted-mode.md) |
| HM-D33 | After a hub went back from a new relay (HMD-081), when does it try that relay again, if its link is still given it? | Open. Recommendation: keep one announce period. [NEEDS CLARIFICATION] | [proposals/hosted-mode.md](proposals/hosted-mode.md) |
| OD-LND1 | Does lending a machine while it is idle serve row 4.7, Jobs, builds and AI agent runs? (yes/no) | Open. Recommendation: yes. The owner of "when a machine takes work" is this document (USE-009), and row 4.7 holds jobs and routing. Row 4.5 (the device policy)… | [proposals/jobs.md](proposals/jobs.md) |
| OD-LND2 | When the person returns and borrowed work goes on to finish, does it have a time cap? (one choice: (A) a cap of 30 minutes that the person can change, after whi… | Open. Recommendation: A. It keeps answer 1 ("finishes") for nearly all builds and requests, and it gives the person the machine back with no step. Weakness: a l… | [proposals/jobs.md](proposals/jobs.md) |
| OD-LND3 | Until a virtual machine for each job passes W2 (PRO-070), is the work of other people on a lent machine container jobs only (builds and tests)? (yes/no) | Open. Recommendation: yes. It is the limit of THR-254 and of OD-THR123 option A. An agent thread runs as the user of the person who lends (the W4 same-user path… | [proposals/jobs.md](proposals/jobs.md) |
| OD-LND4 | For a model request in progress when the person returns: (A) it finishes under the cap of OD-LND2, and CAP-013 gets one sentence for lent machines; (B) CAP-013… | Open. Recommendation: B. Nearly all model requests end within 60 seconds, a caller can send a request again, and an approved rule of the compute plan does not c… | [proposals/jobs.md](proposals/jobs.md) |
| OD-LND5 | Is the idle threshold 10 minutes by default, and can the person set it from 5 to 120 minutes for each device? (yes/no) | Open. Recommendation: yes. 10 minutes is the value of the source. A threshold below 5 minutes is shorter than `ACTIVE_WITHIN` today and makes the machine change… | [proposals/jobs.md](proposals/jobs.md) |
| OD-LND6 | Is a machine with lending on and no idle reading never idle (it takes no borrowed work)? (yes/no) | Open. Recommendation: yes. It fails closed: an older daemon or a missing reader never gives work to a person at the keyboard. Weakness: a Windows or headless Li… | [proposals/jobs.md](proposals/jobs.md) |
| OD-LND7 | Does a model request of another person use only a model that is already on the machine that lends (no pull of a model for a borrower)? (yes/no) | Open. Recommendation: yes. A model file that another person asks for is untrusted input, and R-346 accepted a model runtime with no required sandbox. It also ke… | [proposals/jobs.md](proposals/jobs.md) |
| OD-AIN1 | Which levels does the first version have? | Open | [proposals/layered-instructions.md](proposals/layered-instructions.md) |
| OD-AIN2 | How are they given to the agent? | Open | [proposals/layered-instructions.md](proposals/layered-instructions.md) |
| OD-AIN3 | Can an agent with your login change an instruction from the command line? | Open | [proposals/layered-instructions.md](proposals/layered-instructions.md) |
| OD-AIN4 | Does `anima ssh` print the device instructions for you too? | Open | [proposals/layered-instructions.md](proposals/layered-instructions.md) |
| OD-AIN5 | Do agents that you start outside Anima.ing get the instructions? | Open | [proposals/layered-instructions.md](proposals/layered-instructions.md) |
| OD-AIN6 | Can an agent propose a rule after you gave the same correction two times? | Open | [proposals/layered-instructions.md](proposals/layered-instructions.md) |
| OD-LTL1 | Can the code of an agent run in a sandbox inside Anima.ing? | Open | [proposals/live-tools.md](proposals/live-tools.md) |
| OD-LTL2 | Where is a tool kept? | Open | [proposals/live-tools.md](proposals/live-tools.md) |
| OD-LTL3 | Can a button send a message to the agent with no second press? | Open | [proposals/live-tools.md](proposals/live-tools.md) |
| OD-LTL4 | Can a tool show live facts of your devices in the first version? | Open | [proposals/live-tools.md](proposals/live-tools.md) |
| OD-LTL5 | Is this a part of Code, or an extension that you turn on? | Open | [proposals/live-tools.md](proposals/live-tools.md) |
| OD-LTL6 | Does the sandbox part of TH151 move here? | Open | [proposals/live-tools.md](proposals/live-tools.md) |
| Q1 | Is the root helper (Section 4) accepted as a design? | Yes, after a security review. Ship the basic level first. | [proposals/power-health.md](proposals/power-health.md) |
| Q2 | Does the SSH collector also get these readers, or the daemon only? | Daemon first. Add the basic readers to the SSH collector later (MET-016 makes this cheap). | [proposals/power-health.md](proposals/power-health.md) |
| Q3 | Power meters: which plug types first? | Decide after the research task in P4. | [proposals/power-health.md](proposals/power-health.md) |
| Q4 | Is this a part of Phase 3 metrics work or a new phase? | A new package set after the one-click spikes report, so the two do not compete for the same builders. | [proposals/power-health.md](proposals/power-health.md) |
| Q5 | Does the hub keep the power use of each program over time, or only the latest list? | The latest list only at the start. History is large and its value is not proved. | [proposals/power-health.md](proposals/power-health.md) |
| OD-SPW1 | Can agents read parts of old conversations? | Open | [proposals/search-past-work.md](proposals/search-past-work.md) |
| OD-SPW2 | Is the search in PostgreSQL? | Open | [proposals/search-past-work.md](proposals/search-past-work.md) |
| OD-SPW3 | Do you want a search by meaning later? | Open | [proposals/search-past-work.md](proposals/search-past-work.md) |
| OD-SPW4 | Is the output of tools searched? | Open | [proposals/search-past-work.md](proposals/search-past-work.md) |
| OD-SPW5 | Does a device share its threads by default, so that the search finds them? | Open | [proposals/search-past-work.md](proposals/search-past-work.md) |
| OD-BRD1 | Do we start with a full board? | Open | [proposals/shared-whiteboard.md](proposals/shared-whiteboard.md) |
| OD-BRD2 | Do we write the drawing code or use a library? | Open | [proposals/shared-whiteboard.md](proposals/shared-whiteboard.md) |
| OD-BRD3 | Can an agent change what you drew? | Open | [proposals/shared-whiteboard.md](proposals/shared-whiteboard.md) |
| OD-BRD4 | Is the board a live tool (live-tools.md) and not a function of its own? | Open | [proposals/shared-whiteboard.md](proposals/shared-whiteboard.md) |
| OD-SHA8 | Part 2: may a relay on the computer change the requests of a subscription sign-in (the terms of the provider) | Open. | [proposals/shortened-answers.md](proposals/shortened-answers.md) |
| OD-SHA5 | The number of rows kept: fixed (15, plus each row of SHA-001), or Headroom's adaptive number | Open. | [proposals/shortened-answers.md](proposals/shortened-answers.md) |
| OD-AOS15 | The Apple Silicon and Snapdragon previews (AOS-052, AOS-053), four questions. (1) Kernels and firmware in a signed image. (2) Update selection and fallback with… | Open, in part answered (R-777, operator, 2026-12-09): the operator has an M3 Mac and an M5 Mac and does not test on them, and has no Snapdragon laptop. The oper… | [proposals/spare-computer-os.md](proposals/spare-computer-os.md) |
| OD-TMP1 | For which agents is this? | Open | [proposals/temporary-permission.md](proposals/temporary-permission.md) |
| OD-TMP2 | What is the longest time? | Open | [proposals/temporary-permission.md](proposals/temporary-permission.md) |
| OD-TMP3 | Can a grant permit a command in a shell? | Open | [proposals/temporary-permission.md](proposals/temporary-permission.md) |
| OD-TMP4 | Does an approval need Face ID or a fingerprint on the phone? | Open | [proposals/temporary-permission.md](proposals/temporary-permission.md) |
| OD-TMP5 | When is it built? | Open | [proposals/temporary-permission.md](proposals/temporary-permission.md) |
| OD-UND1 | Does this work get a row of its own in the priority order? | Open | [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) |
| OD-UND2 | Do you approve the four words of Section 4 and the rule that each action must have one? | Open | [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) |
| OD-UND3 | Can an agent undo without your press? | Open | [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) |
| OD-UND4 | How long does the hub keep an earlier state and a removed thing? | Open | [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) |
| OD-UND5 | Does an undo bring back an old password or key? | Open | [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) |
| OD-UND6 | Is a rehearsal an offer or a condition? | Open | [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) |
| OD-UND7 | Where does the data of a rehearsal come from? | Open | [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) |
| OD-UND8 | Can the spike UR8 rent machines on your own cloud account? | Open | [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) |
| OD-WKS4 | Where is the page? | Open | [proposals/workstreams.md](proposals/workstreams.md) |
| OD-WKS5 | Do the agents of a workstream share notes other than the brief and the decisions? | Open | [proposals/workstreams.md](proposals/workstreams.md) |
| OD-HOST-129 | C: the copy in the place, and a kind `media` that the copy before an update leaves out | Agree, with F11. The row must also name HOST-054 (R-658) as changed, because HOST-054 names `copies/` of the folder of the application and lists the kinds that… | [research/hosting/h326-design-review.md](research/hosting/h326-design-review.md) |
| OD-HOST-130 | B: the administrator names the owner, the hub fills `PUID` and `PGID` | Agree, with F15 and the layout of F8. | [research/hosting/h326-design-review.md](research/hosting/h326-design-review.md) |
| OD-HOST-131 | A: no move in this version | Agree. A move is a switch of live data, which H192 owns. | [research/hosting/h326-design-review.md](research/hosting/h326-design-review.md) |
| OD-HOST-132 | B: network file systems for `files`, `cache` and the media place | Agree only for the media place. Refuse storage places on a network file system in the first version: NFS with `root_squash` refuses a change of owner by root, s… | [research/hosting/h326-design-review.md](research/hosting/h326-design-review.md) |
| OD-HOST-133 | B: `0750` for the group, only with `nosuid` and `nodev` | Agree, on the layout of F8: the group right is on the named folder, which no container can change. | [research/hosting/h326-design-review.md](research/hosting/h326-design-review.md) |
| OD-HOST-134 | A: the sign-in only on the hub origin | Agree: it keeps SEC-008. Add F7. Say in the plan that on a hub that a person hosts a public route with `signIn` serves only a browser that reaches the hub, so t… | [research/hosting/h329-design-review.md](research/hosting/h329-design-review.md) |
| OD-HOST-135 | A: no way past the gate; such a client uses a private route of the same application with no `signIn` | Agree for this version. The plan must say the cost: on a hub that a person hosts, the "second lock on a private route" (Section 11.3) is then gone for each appl… | [research/hosting/h329-design-review.md](research/hosting/h329-design-review.md) |
| OD-HOST-136 | A: a marked entry may serve on a public route behind the gate, without the R-802 test | Agree only after F1, F2 and F3 are in the design, because the claim "each request comes from the browser of the operator" is false without them. With OD-HOST-13… | [research/hosting/h329-design-review.md](research/hosting/h329-design-review.md) |
| OD-HOST-137 | A: 12 hours, the end of the hub session, 30 minutes idle on a hosted hub | Agree. With F4, the 30 minutes are counted on the route session and on the hub session apart. | [research/hosting/h329-design-review.md](research/hosting/h329-design-review.md) |
| OD-HOST-138 | A: refuse `Service-Worker: script` | Agree, and it is not enough for a worker that exists (F3). | [research/hosting/h329-design-review.md](research/hosting/h329-design-review.md) |
| OD-HOST-1 | C, with A first | Agree. A replica copies a delete at once, so it is not a copy of an earlier day. | [research/hosting/h331-design-review.md](research/hosting/h331-design-review.md) |
| OD-HOST-139 | B: by the kind of each volume | Agree, with F9: a stop is the default for each volume that the recipe does not mark as safe to read live. | [research/hosting/h331-design-review.md](research/hosting/h331-design-review.md) |
| OD-HOST-140 | A: a new actor "A schedule that a person set" | Agree for `application_copy` and the test restore only, with the ruling that K10 Section 6.4.12 and R-249 item 4 ask for. | [research/hosting/h331-design-review.md](research/hosting/h331-design-review.md) |
| OD-HOST-141 | B: a ladder of 7, 4 and 6 | Agree, with calendar buckets and the hold of F5. | [research/hosting/h331-design-review.md](research/hosting/h331-design-review.md) |
| OD-HOST-142 | A: the program seals | Agree, with the pin of F2 and the ruling on STO-002 that the design names. | [research/hosting/h331-design-review.md](research/hosting/h331-design-review.md) |
| OD-HOST-143 | A: only to the same installation | Disagree as written. Take A with the change of F7: a new installation of the same entry on the same device or on a device that replaces a lost one. Without it,… | [research/hosting/h331-design-review.md](research/hosting/h331-design-review.md) |
| OD-HOST-144 | B: a copy set of its own for the media place, off by default | Agree. A daily copy of a library of 10 TB needs the index of F4 first. The read follows no link in the media place (H326 review, F1). | [research/hosting/h331-design-review.md](research/hosting/h331-design-review.md) |
| OD-HOST-145 | B: the whole copy up to 50 GiB, else a sample | Agree, with a disk check before the test and the check of the keys of F1. | [research/hosting/h331-design-review.md](research/hosting/h331-design-review.md) |
| OD-1 | User interface framework | SvelteKit in static mode. It makes small bundles and works well with Tauri. React is also acceptable. | [spec/design-spec.md](spec/design-spec.md) |
| OD-2 | Hub authentication method | One operator account with a password and a TOTP second factor. Add OIDC in a later version. | [spec/design-spec.md](spec/design-spec.md) |
| OD-3 | Desktop client without a hub | Not supported. A later version can add direct SSH from the Rust layer for offline use. | [spec/design-spec.md](spec/design-spec.md) |
| OD-4 | Hub on Proxmox | The operator can run the hub in an LXC container on the Proxmox node. | [spec/design-spec.md](spec/design-spec.md) |
| OD-5 | Time-series storage | Start with plain PostgreSQL and daily partitions. Add the TimescaleDB extension only if metric queries become slow. | [spec/design-spec.md](spec/design-spec.md) |
| OD-7 | Self-signed certificates in the Tauri web view | Test certificate pinning on macOS (WKWebView) and Linux (WebKitGTK) before Phase 2. If the web view cannot pin a certificate, open the interface in the system b… | [spec/design-spec.md](spec/design-spec.md) |
| OD-8 | Spring library | `motion` (vanilla API). It re-targets springs from the current velocity and works with Svelte and React. | [spec/design-spec.md](spec/design-spec.md) |
| OD-9 | Hub location | Hostinger VPS. The hub continues to operate when a site loses power or internet, and it can report that the site is down. Risk: a VPS breach exposes the device… | [spec/design-spec.md](spec/design-spec.md) |
| OD-10 | Headscale or the Tailscale hosted control server | Headscale, because it keeps the control server under the control of the operator. Headscale does not have "Tailnet Lock" (devices must approve each new node). T… | [spec/design-spec.md](spec/design-spec.md) |
| OD-11 | Gateway location | The gateway runs with the hub on the VPS. A session to a device at a site then goes VPS to site. If the latency is too high, a later version can run a gateway a… | [spec/design-spec.md](spec/design-spec.md) |
| OD-14 | Compute workers (R-110) | The hub keeps a job queue for compute work. A job is a WebGPU (WGSL) compute shader with WebAssembly, so every client runs it: desktop, web and iOS (WebKit on i… | [spec/design-spec.md](spec/design-spec.md) |
| OD-6 | Central log search | Not necessary now. A later version can send the process log to Loki or a similar system. | [spec/design-spec.md](spec/design-spec.md) |
| OD-15 | Contract change for the actor kinds (Section 3.8.1) | A programme ruling must approve the additions to K1, K2 and K7 before the build (CON-001). The ruling must also give the value of `AuditEntry.operatorName` for… | [spec/design-spec.md](spec/design-spec.md) |
| OD-19 | How the website reads the feed (SITE-003) | Two options: a build step of the website at each release, or a script in the page. A script in the page needs cross-origin read access to the release host, whic… | [spec/design-spec.md](spec/design-spec.md) |
| OD-20 | Domain name and host of the website (SITE-011) | Host decided: Vercel (operator, 2026-11-13). Domain open: the operator decides. The site is built and not deployed. | [spec/design-spec.md](spec/design-spec.md) |
| OD-23 | Does `anima-daemon` also ship by Homebrew or Cargo (INS-008, INS-010, INS-011; R-151) | Proposed, not ruled. The operator ruled for the command line because it "can operate alone" (R-151). The daemon is a separate program with its own install path… | [spec/design-spec.md](spec/design-spec.md) |
| OD-27 | Can a released application install a lower version with no question (Section 3.9 "Rollback", UPD-003, BLD-069; defect DEF-001) | Open. `allowDowngrades` is true so that the operator can go back by a change of the feed (BLD-069). With it, each installed application installs each version of… | [spec/design-spec.md](spec/design-spec.md) |
| OD-PAL1 | What does the field do? | It is a button that opens the palette of NAV-011. It is not a second search: one place searches. | [work-items/device-manager/PAL-1.md](work-items/device-manager/PAL-1.md) |
| OD-PAL2 | What does the palette show when nothing is found? | One line, "Nothing found for "<text>"", and no other row. The text that was typed stays. Escape closes the palette. | [work-items/device-manager/PAL-1.md](work-items/device-manager/PAL-1.md) |
| OD-PAL3 | What does the palette show before a letter is typed? | The pages, then the devices that need a look, at most 8 rows. | [work-items/device-manager/PAL-1.md](work-items/device-manager/PAL-1.md) |
| OD-PAL4 | What is there on a phone, and in the bar that is collapsed to icons? | On a phone: no field and no shortcut; the Devices page keeps its own search. In the collapsed bar: one icon button with the same accessible name. | [work-items/device-manager/PAL-1.md](work-items/device-manager/PAL-1.md) |

## 3. Documents that wait for an approval (46)

| Document | Kind | State |
| --- | --- | --- |
| [plans/one-click/s12-spec-delta.md](plans/one-click/s12-spec-delta.md) | Proposal: spec delta for packaging | Draft |
| [plans/one-click/s3-spec-delta.md](plans/one-click/s3-spec-delta.md) | Proposal: spec delta for the bundled PostgreSQL | Draft |
| [plans/one-click/s4-spec-delta.md](plans/one-click/s4-spec-delta.md) | Proposal: spec delta for the hub as a background program | Draft |
| [plans/one-click/s6-spec-delta.md](plans/one-click/s6-spec-delta.md) | Proposal: spec delta for the first run | Draft |
| [proposals/add-this-machine.md](proposals/add-this-machine.md) | Proposal | Draft. Deferred; partly built |
| [proposals/agent-layer.md](proposals/agent-layer.md) | Proposal | Direction decided |
| [proposals/agent-memory.md](proposals/agent-memory.md) | Proposal | Draft |
| [proposals/agent-runs.md](proposals/agent-runs.md) | Proposal | Draft |
| [proposals/agent-threads.md](proposals/agent-threads.md) | Proposal | Direction decided |
| [proposals/agent-tools-as-extensions.md](proposals/agent-tools-as-extensions.md) | Proposal, with a task table | Direction decided |
| [proposals/agents-side-by-side.md](proposals/agents-side-by-side.md) | Proposal | Draft |
| [proposals/ai-direction.md](proposals/ai-direction.md) | Proposal | Draft |
| [proposals/anima-os-orchard.md](proposals/anima-os-orchard.md) | Proposal | Direction decided. R-477 selects Anima OS as an Orchard distribution for iPhones and iPads; R-612 keeps the family a preview and approves AOR-024; R-545 authorizes OR1a; R-578 authorizes the experiments FO1 to FO4 on one J71b; R-607 approves AOR-005 as changed; R-605 names the boards J71b, J71t and J81; R-608 keeps Orchard's kernel and amends AOR-024; R-611 keeps the image on Orchard alone; R-609 approves AOR-025 and AOR-026; R-610 keeps "iPhone and iPad" as the working label until OR4; R-606 approves AOR-020, AOR-021 and AOR-023 as changed; no other requirement is approved and no other task or experiment is authorized |
| [proposals/bots.md](proposals/bots.md) | Proposal, with a task table | Draft |
| [proposals/cloud-machines.md](proposals/cloud-machines.md) | Proposal | Draft |
| [proposals/clusters.md](proposals/clusters.md) | Proposal | Direction decided |
| [proposals/coordinator-standby.md](proposals/coordinator-standby.md) | Proposal | Direction decided |
| [proposals/cve-watch-and-network-awareness.md](proposals/cve-watch-and-network-awareness.md) | Proposal | Draft |
| [proposals/default-panels.md](proposals/default-panels.md) | Proposal | Draft |
| [proposals/faster-and-smaller.md](proposals/faster-and-smaller.md) | Proposal | Direction decided |
| [proposals/first-run-setup.md](proposals/first-run-setup.md) | Proposal | Draft. Deferred; not built |
| [proposals/goals-with-proof.md](proposals/goals-with-proof.md) | Proposal | Draft |
| [proposals/hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md) | Proposal, with a task table | Direction decided |
| [proposals/hosted-web-hub.md](proposals/hosted-web-hub.md) | Proposal | Direction decided |
| [proposals/hosting-route-sign-in.md](proposals/hosting-route-sign-in.md) | Proposal | Draft |
| [proposals/hosting-scheduled-copies.md](proposals/hosting-scheduled-copies.md) | Proposal | Draft |
| [proposals/hosting-section.md](proposals/hosting-section.md) | Proposal | Direction decided |
| [proposals/hosting-storage-places.md](proposals/hosting-storage-places.md) | Proposal | Draft |
| [proposals/in-app-enrolment.md](proposals/in-app-enrolment.md) | Proposal | Draft. Deferred; partly built |
| [proposals/jobs.md](proposals/jobs.md) | Proposal, with a task table | Direction decided |
| [proposals/layered-instructions.md](proposals/layered-instructions.md) | Proposal | Draft |
| [proposals/live-tools.md](proposals/live-tools.md) | Proposal | Draft |
| [proposals/machine-profiles.md](proposals/machine-profiles.md) | Proposal | Draft |
| [proposals/new-sources.md](proposals/new-sources.md) | Proposal | Draft |
| [proposals/other-operators.md](proposals/other-operators.md) | Proposal | Direction decided |
| [proposals/power-health.md](proposals/power-health.md) | Proposal | Draft |
| [proposals/release-four-platforms.md](proposals/release-four-platforms.md) | Proposal, with a task table | Direction decided |
| [proposals/search-past-work.md](proposals/search-past-work.md) | Proposal | Draft |
| [proposals/shared-pool-hosting.md](proposals/shared-pool-hosting.md) | Proposal | Draft |
| [proposals/shared-whiteboard.md](proposals/shared-whiteboard.md) | Proposal | Draft |
| [proposals/shell-prompt.md](proposals/shell-prompt.md) | Proposal | Draft |
| [proposals/shortened-answers.md](proposals/shortened-answers.md) | Proposal | Draft |
| [proposals/spare-computer-os.md](proposals/spare-computer-os.md) | Proposal | Draft |
| [proposals/temporary-permission.md](proposals/temporary-permission.md) | Proposal | Draft |
| [proposals/undo-and-rehearsal.md](proposals/undo-and-rehearsal.md) | Proposal | Draft |
| [proposals/workstreams.md](proposals/workstreams.md) | Proposal | Draft |

## 4. Checks that only the operator can do (531)

| Check | What |
| --- | --- |
| HT-231 | Linux MCP startup and connection health |
| HT-228 | Settings navigation and editable file |
| HT-229 | Bundled WayVNC in an existing Hyprland session |
| HT-378 | The last picture under the end panel (SES-END, RA-088) |
| HT-381 | Screen sharing from the command line (LVS-W4) |
| HT-181 | the runner relay with real agent programs (TH118) |
| HT-186 | one VNC monitor at a time on iPad and desktop |
| HT-171-touch | VNC and RDP with touch on iPadOS and Android |
| HT-193 | the iPhone app is back on the network a few seconds after it comes back from the background |
| HT-534 | Solo through Apple in the iPhone and iPad application (M5-10, R-974) |
| HT-533 | Delete account, the privacy policy and support in the iPhone application (M3-11, R-701) |
| HT-451 | the notice of a newer version on an iPhone and an Android phone with an older build (UPD-017, RLS-006, R-896; task U20) |
| HT-194 | the scroll wheel of the trackpad and the motion of the connection steps on an iPhone |
| HT-195 | the haptics of the trackpad wheel and of a session start on an iPhone |
| HT-192 | a remote desktop on an iPhone fills the screen and shows the pointer |
| HT-201 | remote Code writes on iOS and Android (TH52) |
| HT-170-code-handoff | shared Code threads on a phone (TH50, TH51) |
| HT-149 | reporting after an iPad update and the phone Code tab |
| HT-183 | Device Overview and tabs on iPad |
| HT-148 | phone Devices, offline notice and Integrations (M2-5) |
| HT-221 | compact Devices readings and invite enrollment on phones (M2-6) |
| HT-380 | The macOS bundle carries the programs of Manage applications (H33) |
| HT-260 | The AppImage carries the programs of Manage applications (H33) |
| HT-379 | Manage applications on and off on a Mac (H32) |
| HT-230 | Manage applications on and off on Linux (H32) |
| HT-166 | the application updates the daemon on each build (R-437, HMD-055) |
| HT-176 | on Linux the installed daemon tells the person from an agent (DEF-015, R-315) |
| HT-146 | a process that an agent detached cannot answer an approval (R-315, THR-031) |
| HT-069 | Anima OS preview hardware and enrollment |
| HT-066 | a browser gets the session of a hosted hub through the gateway (HMD-061, HMD-062; tasks HM-T25, HM-T26) |
| HT-080 | the web client of a hosted hub behind the gateway (HMD-059, HMD-062, HMD-063, HMD-066; task HM-T27) |
| HT-001 | `anima snapshot` against GitHub |
| HT-002 | the tool inventory from a daemon to the command line |
| HT-003 | the tool inventory in an MCP client |
| HT-161 | a stopped node drains its model servers |
| HT-162 | the checks of the files of a copy on real copies |
| HT-160 | a fault of the child fetch process has its own cause |
| HT-124 | the child fetch process downloads a real release |
| HT-120 | the model work of the daemon on the Mac and on `pop-os` |
| HT-004 | no window of Apple on a Mac without the developer tools |
| HT-005 | the tool inventory of a daemon that runs as a system unit |
| HT-145 | a Codex thread in the home folder cannot write in the folder of the daemon (THR-041) |
| HT-006 | the probes of `claude` and `codex` leave the account alone |
| HT-008 | a macOS release build with the pinned Rust version |
| HT-010 | merge a pull request, and a set of pull requests, on GitHub |
| HT-011 | run a workflow again, cancel a run and start a workflow on GitHub |
| HT-012 | set a commit status on GitHub |
| HT-013 | an API key cannot merge, control a run or read a file |
| HT-014 | the issue tools of the MCP server, and a workflow that a comment starts |
| HT-015 | the Work, Code and History tabs of a project in the client |
| HT-016 | a release build on the Linux builder puts the bundle in its own clone |
| HT-018 | each machine with the old program gets `anima-daemon` and enrols again |
| HT-021 | the delay of the session picture in the Linux application (GH-54) |
| HT-027 | the computer that signs in is a device of the hosted hub (HM-T8) |
| HT-028 | the hosted hub is a device of its own device list (HM-T9) |
| HT-029 | the computer is Up while it is connected to the link (HM-T11) |
| HT-031 | a hosted hub reaches SSH of a computer on its link (HM-T12) |
| HT-077 | the switches of the open ports in Settings (HMD-049; task HM-T13) |
| HT-070 | a hosted hub opens a VNC session to a computer on its link (HMD-048, HMD-049; task HM-T14) |
| HT-033 | an SSH session on a phone, with the key row |
| HT-025 | a phone joins a hub with an invite, through the link in the app |
| HT-032 | the containers of a real device, and the log of one (HOST-001, HOST-013; tasks H1 to H4) |
| HT-026 | the use of AI agent programs from real session files |
| HT-034 | a photo of a phone through the file store (FIL-001 to FIL-005, E0-5 T2 and T4) |
| HT-061 | sign in to a hosted hub, and the metrics of this computer appear (HMD-053, HMD-054; tasks HM-T17 to HM-T19) |
| HT-059 | the application hands its link to a unit of the user on a hosted hub (HMD-058, task HM-T24 parts b and c) |
| HT-083 | the sign-out of a hosted hub takes the daemon off this computer and revokes it (HMD-056; task HM-T21) |
| HT-552 | one command and a QR code add a computer with no application (task HM-T70) |
| HT-129 | the one-line installation of the link and of the daemon on a computer with no application (task HM-T33, R-240 c) |
| HT-112 | a newer application replaces the daemon of this computer and keeps its enrolment (HMD-055; task HM-T20) |
| HT-117 | the daemon of this Mac waits for the person in the Keychain and does not stop (MET-013, MET-019; R-322) |
| HT-132 | the device page of the hub says that the daemon of this Mac needs you in the Keychain (R-364) |
| HT-068 | a Linux computer whose `~/.local/bin` its group can write gets the link as a unit and the daemon (DEF-007) |
| HT-050 | the device link runs as a unit of the user (HMD-058, task HM-T24 part a) |
| HT-049 | the application carries `anima-daemon` (HMD-052, task HM-T16) |
| HT-044 | the application does not start Tailscale on a hosted hub (DEF-005) |
| HT-055 | the sign-in with the Anima.ing account on a phone, to the hosted hub (mobile plan M3-4) |
| HT-053 | the iOS archive with a signature, and the build from TestFlight on a real iPhone (mobile plan M5-3, M5-4) |
| HT-054 | the sign-in inside the iPhone application, through WorkOS (mobile plan M3-5, MOB-043) |
| HT-043 | a reminder reaches a phone through ntfy (E0-7 T2 to T4, REM-001 to REM-010) |
| HT-063 | the hub pulls the points of a Dawarich server (E0-5 T3 and T4, R-261) |
| HT-200 | plain `http` to a Dawarich server on a private address (E0-5 T7, OD-E26) |
| HT-040 | a phone sends fixes and a file transfer gets its context (E0-5 T3 and T4, R-145) |
| HT-035 | a server gets, follows and drops an operational key (E0-6 T2, R-147) |
| HT-036 | the release workflow of GitHub Actions (tasks B8b to B8d and B8g, R-179, R-180, R-182 to R-184, R-190 to R-192, R-198 to R-201) |
| HT-038 | the details of a container, the state of a Compose project, and the images, volumes and networks of a real device (HOST-017, HOST-019, HOST-020; task H8) |
| HT-039 | a newer image for a container, with real public registries (HOST-021; task H13) |
| HT-042 | the tab "Containers" with the details, the mark of a newer image, the log tools, and the images, volumes and networks (HOST-015, HOST-017, HOST-019, HOST-020, H… |
| HT-143 | install and update Anima from F-Droid (M5-7) |
| HT-144 | keep and clear a mobile session (M5-1) |
| HT-075 | Android reports its memory and storage readings (M6-1) |
| HT-030 | the application on a computer shows its copy of recent data when the hub does not answer (FND-007, task F2) |
| HT-037 | the daemon pushes through the Unix socket of the link (task W0, R-172, SF-004) |
| HT-041 | the first crate version and the first formula of `anima` alone (INS-010 to INS-012; tasks R8a and R8d) |
| HT-046 | the iOS application from the release workflow to TestFlight (R-203; task B8i) |
| HT-051 | the workflows `gates` and `merge-to-dev` on GitHub (R-253, R-254, R-252) |
| HT-064 | Read the native capability report in Anima.ing Settings |
| HT-133 | the public names of applications through the route proxy (task H21) |
| HT-134 | streams of TCP and UDP and the access of a route (task H40) |
| HT-107 | the single sessions on the page Agent usage (AIS-025, AIS-026) |
| HT-131 | one account on two computers is one card with one limit on the page Agent usage, and the hub has its address (AIS-022, THR-149) |
| HT-111 | the daemon sends its token only to the signed link at its socket (K8 Section 1, HMD-054) |
| HT-104 | Connect GitHub on a hosted hub through the gateway (HMD-068, HMD-069; task HM-T29) |
| HT-135 | the mockup of the section Routes of Hosting (tasks H21 and H40) |
| HT-138 | the conversation of Code with VoiceOver and the keyboard (TC3, accessibility findings 2, 3 and 4) |
| HT-136 | the section Routes of Hosting (task H21) |
| HT-428 | A first install of Anima OS on a laptop (OS3-R25) |
| HT-243 | Stripe in live mode for the hosted plans |
| HT-240 | Automated email of the account site through Scaleway |
| HT-238 | The DMCA agent in the directory of the US Copyright Office |
| HT-239 | The legal pages after the agent review |
| HT-241 | The move to Solo with consent and the first charge |
| HT-236 | The cancel of Solo and its refund |
| HT-244 | The warnings of a failed payment |
| HT-237 | The delete of day 30 |
| HT-245 | The close, reopen and delete of an account on the pool server |
| HT-251 | The command lines of a paid hub on a real Incus remote |
| HT-281 | The storage gateway keeps objects at the supplier, sealed, in the folder of the account |
| HT-282 | The root key of the storage gateway can be put back |
| HT-280 | The storage gateway applies the mode of an account, its limits, and the delete |
| HT-279 | The storage gateway measures the stored use of each account each day |
| HT-276 | The pool service with the server for paid hubs, also with the link down |
| HT-274 | A paid hub made as a virtual machine |
| HT-272 | The way from the front door to a paid hub |
| HT-275 | The move of a hub between the pool server and the paid server |
| HT-269 | The daily backups of paid hubs and the restore drill |
| HT-271 | The download of a hub that sleeps for a failed payment |
| HT-277 | A hub sleeps when Stripe's retries end |
| HT-278 | Signed requests from the account site to the pool service |
| HT-283 | Leaving the old waitlist, and the retention of the logs of the site |
| HT-268 | The delete of an account, its undo and the delete after 7 days |
| HT-270 | The Stripe customer of a deleted account |
| HT-294 | The server for paid hubs does not answer |
| HT-273 | The delete of an account that pays for the hub of another person |
| HT-223 | hosted sign-in when the system browser does not open |
| HT-258 | AnimaOS Hosting container actions |
| HT-369 | Deploy Compose from AnimaOS Hosting |
| HT-371 | Migrate Podman data to Docker Hosting |
| HT-204 | RDP and VNC on the same Mac |
| HT-262 | Remove a managed Compose application |
| HT-233 | A relay of two nodes on two servers |
| HT-234 | A hub that moves to a new relay by itself |
| HT-391 | Bring a managed Compose application back to its earlier images |
| HT-305 | The history of an application in Hosting and the notice of a failed update |
| HT-264 | Remove of an application in Hosting |
| HT-390 | Start, stop and update of a Compose project adopted at the machine |
| HT-304 | One toolbar for each list of Hosting |
| HT-285 | The relay that a real link uses, in the command and in the client |
| HT-256 | A device that missed a move takes the new address of its hub |
| HT-265 | The relay of Anima.ing admits only known keys |
| HT-266 | The relay counts the bytes of each hub |
| HT-267 | The relay slows a hub above its allowance |
| HT-312 | The jobs program of a Linux machine in its system unit |
| HT-322 | The native jobs of a Mac as the build user |
| HT-047 | the Devices page after the interface review (R-224) |
| HT-048 | the tab Overview of a device after the interface review (R-224) |
| HT-060 | the Projects page after the interface review (R-224) |
| HT-057 | the Settings page after the interface review (R-224) |
| HT-052 | the tab Containers of a device after the interface review (R-224) |
| HT-067 | the tab Overview with the cards Connect and About, the chart figures and the storage table (R-224) |
| HT-062 | `anima mcp install` with the real coding agents (MCP-027 to MCP-038) |
| HT-056 | the bar with Live sessions at the foot and Extensions beside Settings (R-255) |
| HT-058 | the page Extensions as a tight list and as a grid (EXT-001) |
| HT-087 | the pictures, the count line and the tag "Coming soon" on the page Extensions (EXT-001) |
| HT-079 | the page Code with the real sessions of this computer (R-286) |
| HT-098 | the holder on Linux, against a second user, and with a process that leaves the tree (THR-049, THR-113, THR-128) |
| HT-097 | the thread runner of the daemon starts and drives Claude Code and Codex (TH11 to TH13) |
| HT-116 | pin, archive, rename and remove a thread in the list |
| HT-139 | the queue of a thread with a real Claude Code and a real Codex (TH109) |
| HT-141 | files and images with a prompt, with the real programs (TH111) |
| HT-140 | the model, the effort and the mode of a thread after its start, with the real programs (TH110) |
| HT-126 | the diff, the plan, the use, the models, plan mode and the projects with the real programs (TH101 to TH107) |
| HT-110 | a program that does not answer, with the Codex of Homebrew of this Mac |
| HT-109 | "Not logged in" of Claude Code on a busy computer |
| HT-108 | the holder of the threads after an update of the daemon |
| HT-099 | the notice of the folder of a new thread names what its project files run (THR-046, OD-THR21) |
| HT-074 | the native Windows desktop client (WIN1) |
| HT-073 | labels in sentence case in the whole application (R-279) |
| HT-071 | the layout of the Devices list (R-278) |
| HT-085 | the plan and its use on the page of a hosted hub (HM-T39, HMD-073) |
| HT-086 | the daemon of a hosted hub enrols itself and sends the figures of its container (HM-T35, HM-T34) |
| HT-095 | the daemon of a hosted hub keeps its enrolment across starts and enrols again after a refusal (HM-T35, HMD-046) |
| HT-084 | the daemon reads the battery of a real laptop and the hub keeps it (MET-032, BT2, BT3) |
| HT-089 | the battery beside the meters of the Devices list, the Overview and Agent usage (MET-032, BT5) |
| HT-091 | the row Hub and its page show the figures of its container and what it keeps (HM-T36, HMD-073, HMD-046) |
| HT-072 | the motion of the Devices list (UR-7 Phase F, 5.7.3) |
| HT-076 | the motion of the other lists (UR-7 Phase F, 5.7.3) |
| HT-078 | groups of cards on the Projects screen (PRO-059 to PRO-063) |
| HT-113 | the choice Catalogue shows the tier, the class shell, the streams and the optional parts (task H39) |
| HT-115 | a person reads the ten generated entries of LinuxServer.io (task H39) |
| HT-114 | three generated entries of LinuxServer.io start with the rights of the static test (task H39) |
| HT-100 | the list and the thread scroll on their own (THR-013, THR-014) |
| HT-101 | the device page in a narrow window, the Warning badge tip and the skeleton under the tabs (NAV-005, RA-020, D-9) |
| HT-105 | the headscale VPS-001 test is slow under heavy load (VPS-001) |
| HT-125 | the window with no frame on Windows and Linux (task TC2, R-355) |
| HT-128 | Rust host-control diagnostics in the graphical OS preview (OS3-R1 / OS3-R3) |
| HT-127 | final graphical and hardware acceptance of the Rust OS continuation (OS3-R4/R5/R6/R7) |
| HT-130 | the editor of the composer of Code in the desktop application (TC4) |
| HT-137 | the queue of the composer of Code (TC4) |
| HT-142 | the files of the composer of Code (TC4, TH111) |
| HT-150 | the `/` and `$` lists of the composer of Code (TC4S) |
| HT-147 | Anima OS private SSH and graphical remote desktop (OS3-R8) |
| HT-165-private-access | Automatic OS remote access and simple SSH setup (OS3-R11) |
| HT-163 | the Git actions of a thread, when a person can reach them (TC7, steps W1 to W4) |
| HT-156 | the draft page of Code and the menu Add project (TC8, TC9) |
| HT-154 | the keys of Code on Windows (R-399) |
| HT-157 | settled threads, outside sessions and the marks of the programs (R-397, R-396) |
| HT-152 | an approval by a device for a reveal (E0-6 T6; K-E5 Section 3a; OD-E20, OD-E27 to OD-E31) |
| HT-151 | `anima auth login` by a one-time code (cli-mcp T16 and T17, HM-T40; R-381) |
| HT-153 | one sign-in for the app, `anima`, the daemon and the threads (E0-6 T8, cli-mcp T14 and T15, U14, TH114; R-383, R-382) |
| HT-169 | a thread in a worktree of its own, and its checkpoints (TH116) |
| HT-159 | an agent from Anima is as fast as from a terminal (R-403) |
| HT-213 | the model launcher where AppArmor restricts user namespaces |
| HT-214 | a pull of a real copy, its progress, and its removal |
| HT-215 | the running daemon claims model work on `pop-os`, and the switch at the machine stops it |
| HT-212 | the models of Ollama, LM Studio and Hugging Face on `pop-os`, used where they are |
| HT-218 | the loads, the idle time and the pin of real copies on `pop-os` |
| HT-222 | the validation of a real copy on `pop-os` and on the Mac |
| HT-167 | Hosting > Applications lists the containers of each machine (task H42 stage 1; HSE-002, HSE-009) |
| HT-OS5-A1 | automatic Anima OS staging on installed hardware |
| HT-168 | Log and Details in the one list, and the device tab Containers narrowed to its machine (task H42; HSE-008) |
| HT-175 | the commands, the skills and the picker extras of real programs (task TH117) |
| HT-174 | Hosting > Storage lists the volumes of each machine (task H48; HSE-015) |
| HT-173 | Hosting > Applications and Storage on a phone (task H42; HSE-012) |
| HT-172 | Hosting > Machines lists the machines that can host (task H49; HSE-016) |
| HT-178 | the containers of all machines in one list (task H18; HOST-034) |
| HT-180 | Earlier project groups sync across devices (G3) |
| HT-188-code | Grok in Code (TH119) |
| HT-189-pointer | Linux tiled-window pointer alignment |
| HT-185-create | Create a local Code project (TH60A) |
| HT-182 | Default-on remote setup (HM-T41, R-449) |
| HT-191 | Installed mobile tool reporting (TH135) |
| HT-190 | Native session list refresh |
| HT-184-remote-update | Hosted desktop OS updates |
| HT-187 | Local Anima-started sessions only (TC2L) |
| HT-205 | Clone a Code project from Git URL |
| HT-196 | The marks of the programs in Hosting (task H53; HSE-020) |
| HT-198 | The Catalogue as rows and its picker (task H55; HSE-022) |
| HT-199 | The overview at the top of Hosting (task H52; HSE-019) |
| HT-188 | Managed workspace provider sign-in |
| HT-189 | AnimaOS interrupted build cancellation |
| HT-202 | The Builds release bucket |
| HT-206 | Remote Code on an enrolled Mac |
| HT-207 | Remote Code on a supervised Linux installation |
| HT-351 | The switch "Threads may start here" and its folders |
| HT-208 | Mobile Code conversation layout |
| HT-209 | Linux screen sharing with no typed password |
| HT-211 | A model request from the Mac to pop-os through the link (L1-12) |
| HT-224 | Published self-hosted hub image |
| HT-257 | An iPad enrolls as iPadOS (M3-9) |
| HT-225 | Nightly updater isolation and stable promotion rehearsal |
| HT-306 | The install of a catalogue entry on a real machine (H60) |
| HT-226 | Brand marks in their real colours |
| HT-235 | A check and a web interface entry for an installed application |
| HT-232 | Switch between the installed desktop channels |
| HT-308 | The Hosting page of one machine |
| HT-261 | The fit of a catalogue entry on each machine |
| HT-392 | An install that runs is a row of its machine group |
| HT-255 | The load and the numbers of each machine in Hosting > Machines |
| HT-316 | Clean up a machine |
| HT-310 | The route proxy serves a private route on a real hub |
| HT-284 | Split a dev train before the remaining jobs finish |
| HT-309 | Search Hugging Face from Hosting > Models |
| HT-311 | Running now at the foot of the bar |
| HT-313 | Add a repository of an untrusted organisation |
| HT-307 | Retry a disconnected runner on the same train |
| HT-386 | The device key in the TPM of a real Linux machine |
| HT-384 | Give, rotate, lose and remove the key of a real daemon |
| HT-383 | Queue a desktop build of a project on a real hub |
| HT-317 | Takes work on the device page |
| HT-318 | Linux distribution marks on the device list |
| HT-314 | RDP to the Anima OS shared console |
| HT-315 | Administration terminal size, Wi-Fi retry and the reasons of failed steps on Anima OS |
| HT-320 | No "Not on the network" on a Mac while the network is up |
| HT-321 | The Code inbox of the mockup code-bots, version 6, in the desktop app |
| HT-324 | The node chooser in the start question of Code (TH182) |
| HT-325 | The threads of the other nodes in the Code inbox, and the grouping by node (TH183) |
| HT-326 | The right panel of Code with the tabs Changes, Files, Terminal and Browser (TH184) |
| HT-327 | The open question of a thread on the phone, in `anima` and in MCP (TH185) |
| HT-340 | The GitHub events that start a bot of Code, read through the App of the hub (TH191) |
| HT-339 | The schedule of a bot of Code against a real node and a real clock (TH190) |
| HT-343 | The copy of a sign-in on the hub, its removal and the install of a program (TH204) |
| HT-347 | The runner as user 10003 in its container: the users, the capabilities and the clean-up (TH216) |
| HT-348 | The egress probe of the runner in a real network (TH216) |
| HT-349 | The install of an agent program in the runner container (TH217) |
| HT-350 | A copied sign-in on the hub over one day (TH218) |
| HT-355 | Copy a real sign-in from a Linux node to the hub (TH205 to TH207) |
| HT-354 | The chooser of the node of a copied sign-in in the app (TH207) |
| HT-323 | The nightly and the stable app each keep their own device link |
| HT-341 | The session references of two computers, and a read of one through the hub (TH200) |
| HT-342 | The daemon of a real computer reports its sessions and answers a read (TH202) |
| HT-344 | The daemon continues a real session of Claude Code and of Codex (TH209) |
| HT-328 | Install Anima OS onto a disk with old LVM, RAID and partitions |
| HT-337 | Anima OS updates keep their free space and roll back with work running |
| HT-336 | The agent cannot take the owner socket of the runner on Anima OS |
| HT-331 | Anima OS on real PCs with PC firmware only |
| HT-329 | Anima OS boot waits and the shared console |
| HT-333 | Anima OS password lockout and the confined services |
| HT-335 | Anima OS console scale on a 4K panel and after a rotation |
| HT-332 | Anima OS console locks itself after a remote unlock |
| HT-338 | Anima OS console over a real VNC or RDP link |
| HT-330 | Anima OS fresh install has the update floor of its release |
| HT-345 | The host firewall rule of the runner, and its report in preflight (TH214) |
| HT-346 | The users and capabilities of the runner container (TH214) |
| HT-356 | A bot runs on the runner of the hub and on a node (TH193) |
| HT-352 | The bots of Code in the desktop and phone client (TH196, TH197) |
| HT-353 | Import and read the sessions of other computers in Code (TH203) |
| HT-359 | A session of Claude Code or Codex on the runner of the hub (TH210) |
| HT-357 | A bot run replies once on its issue or pull request through the GitHub App (TH192) |
| HT-363 | The section Hardware profiles below the Catalogue in Hosting (AOS-051) |
| HT-358 | GPU hardware profiles: the installer takes the system of the GPUs (OS3-R21) |
| HT-360 | The Agent usage dialog in the desktop application (AU-14) |
| HT-361 | The accounts of Codex on several real computers, with no thread (DEF-019) |
| HT-362 | The Claude Code accounts of real computers in By account (AU-15) |
| HT-453 | The plan limit of a Grok account (AU-21) |
| HT-454 | The use of tokens of Grok in Agent usage (AU-20) |
| HT-452 | The limits of a Claude Code account with no thread (AU-19) |
| HT-367 | The handle of a profile on each computer, and the use of tokens of a profile folder (AU-17, AU-18) |
| HT-365 | Account profiles of Claude Code and Codex on one computer (AU-16) |
| HT-364 | The recipes of Claude Code and Codex on real computers (BI2a, BI2b) |
| HT-377 | The job `macos` of the gates in a throwaway VM of a Mac (B8y) |
| HT-368 | The glass folders and the drag of projects on real screens (PL3) |
| HT-372 | The custom social preview of a repository as the image of its project (PL4) |
| HT-366 | A run on the hub of a one-click install starts on the node of its computer, behind a wall (TH220) |
| HT-430 | Local Magnitude worker (C3-MAG) |
| HT-370 | The model address on one computer (L1-11) |
| HT-382 | A real certificate for a route through DNS-01 at Cloudflare (HOST-038) |
| HT-373 | A bot and a session on "any device" pick a machine on a real hub with two nodes (TH221) |
| HT-375 | Import the bots of other apps, and export an Anima bot (TH222) |
| HT-374 | The bot sheet, the import and the start of a session on real computers (TH223) |
| HT-388 | Sheets, the keyboard and a failed join on a real iPhone (M2-9) |
| HT-376 | The triggers Issue opened and PR opened on a real repository, and the one-line hub warning (TH225) |
| HT-389 | Mobile Code projects, drafts and requests (M2-10) |
| HT-422 | Follow the same adopted Compose receipt in Anima Nightly (H90) |
| HT-400 | Cleanup preview and receipt in Anima Nightly (H106) |
| HT-393 | Compare a model variant on one machine in Anima Nightly |
| HT-418 | Container inventory from Anima Nightly (H79) |
| HT-399 | Volume details in Anima Nightly (H105) |
| HT-421 | Compare saved repository source in Nightly (H87) |
| HT-394 | Review and follow one image rollback (H91) |
| HT-395 | Review and follow one Compose upload (H85) |
| HT-427 | A real Claude Code and Codex thread starts, messages, reads and stops a child (TH80, TH82) |
| HT-426 | A real tree waits at its limit, and each turn of a child reports to its parent (TH83, TH84) |
| HT-420 | Select and pin a Compose repository commit (H86) |
| HT-401 | Check removal storage on a disposable Linux machine (H107) |
| HT-419 | Operator container log snapshot from Anima Nightly (H80) |
| HT-413 | Resume a Hosting install in a separate browser (H65) |
| HT-402 | Review a pending private route from Hosting (H109) |
| HT-404 | Compare one route proof and next blocker (H111) |
| HT-407 | Manual domain selection from Anima Nightly (H115) |
| HT-408 | Manual domain ingress from Anima Nightly (H116) |
| HT-409 | Wildcard DNS preview from Anima Nightly (H117) |
| HT-414 | Follow Hosting readiness to the right machine owner (H69) |
| HT-415 | Trace one machine's workloads in Anima Nightly (H70) |
| HT-424 | Scan a machine and use one discovered model in place |
| HT-425 | Runtime validation of one copy |
| HT-423 | Review an exact Hugging Face import in Anima Nightly (H95) |
| HT-403 | Review redirects and streams in Nightly (H110) |
| HT-406 | Review and verify a scoped route removal (H113) |
| HT-405 | Review one scoped DNS check in the browser (H111) |
| HT-417 | Recover a Hosting operation after closing the client (H77) |
| HT-416 | Review typed Catalogue settings in Anima Nightly |
| HT-410 | Threshold observations and the separate operator review |
| HT-396 | The plan, its price, the use and the invoice of a real account in Settings, the command line and MCP (HM-T68) |
| HT-411 | Rehearse the complete Hosting journey in Anima Nightly (H127) |
| HT-429 | Hosting navigation and Applications in Anima Nightly |
| HT-432 | First request, model switch and recovery (C3-SERVE) |
| HT-431 | Adaptive two-device inference (C3-POOL) |
| HT-437 | Internet exits (LINK-EXIT) |
| HT-436 | The Devices load in the desktop shell and the copy of recent answers (FAS-004, FND-007) |
| HT-436Launch | Launch time of the real desktop window (bench S1) |
| HT-438 | Local Hub update across migration 1134 |
| HT-434 | The launch of the real Tauri window to real device rows (FAS-004) |
| HT-433 | The cost of the macOS keychain for one `anima` command (FAS-006, CMD-012) |
| HT-435 | The Devices map in the installed desktop client (D18-ATLAS) |
| HT-442 | The thread rows of the hub follow the runner with no 5 s clock (FAS-008, TH20) |
| HT-443 | The guard of the runner on a Mac after the process lines (THR-049, R-315, FAS-008) |
| HT-439 | The daemon at rest on a laptop with batteries (MET-014, MET-032, FAS-008) |
| HT-440 | Start Code from a phone on an enrolled computer (TH232) |
| HT-554 | A project made from a phone stays after a restart of the Mac (TH232, THR-129) |
| HT-446 | Local Chat and Code in the desktop model picker (CH23, CH24) |
| HT-445 | First Chat registration on desktop (CH22) |
| HT-441 | Additional local runners (C3-RUNNERS) |
| HT-524 | A bot draft from the chat in a real thread (THR-295, TH233) |
| HT-447 | Four client screens and Storage |
| HT-444 | Desktop Chat discovery and OpenUI (CH21) |
| HT-442 | Library on a phone and live accounts (XP-13) |
| HT-450 | The build that a real daemon reports (U29, ROL-051, R-897, AOS-030) |
| HT-469 | The bootstrap of a real legacy daemon (U28, R-897, ROL-044, ROL-018) |
| HT-449 | The restart into an update when idle (U18) |
| HT-448 | The web page offers the new build and reloads by itself (U19, UPD-016) |
| HT-468 | A rollout of a real daemon release updates two machines and rolls one back (U6-hub) |
| HT-465 | The daemon replaces itself through the second unit (U6-daemon) |
| HT-466 | The monthly usage and extra use of a real account in Settings, the command line and MCP (HM-T69) |
| HT-455 | Anima OS updates itself with no person (OS5-A2, check 1) |
| HT-459 | A job and a live session hold the restart (OS5-A3, check 2) |
| HT-461 | A release that fails its gate falls back and is not tried again (OS5-A4, check 3) |
| HT-460 | A power loss in the activation and in the gate recovers (OS5-A4, check 4) |
| HT-457 | A corrupted feed, an unsigned release and a withdrawn version are refused (check 5) |
| HT-462 | Identity, enrolment, networks and workloads stay; the hub shows Expected offline (check 6) |
| HT-458 | A fleet of three stops at the first failure (AOS-030, check 7) |
| HT-463 | The device finds its time zone on a real network (OS5-A6, OD-AOS22) |
| HT-456 | A daemon-only release is never offered to Anima OS (check 8) |
| HT-464 | The hub reads, checks and keeps a published daemon release (U6-hub) |
| HT-470 | The updates of machines in the client on a real hub (U7) |
| HT-471 | The VM trials of U6-daemon and U28 again, on the code of the final pass of U11 |
| HT-488 | The keys of their own and the screen edges on the bundled RDP host of a Mac |
| HT-500 | After a real sleep the device link probes the hub at once (LNK-017) |
| HT-483 | A remote display session wakes the display and keeps it on (TRL-003) |
| HT-502 | A device on the link wakes a sleeping computer of its local network (TRL-004, link side) |
| HT-486 | The bytes of each device and the name of the relay region (LNK-019, TRL-002) |
| HT-489 | Mouse moves on a slow link do not fall behind (TRL-007) |
| HT-498 | A session connects again by itself after a real drop (RA-054, RA-060) |
| HT-491 | The stages of a slow opening and Reconnect with no picture (TRL-006) |
| HT-492 | The desktop app asks before it shows its own screen (TRL-008) |
| HT-481 | "Copy details" in the end panel (TRL-009) |
| HT-499 | The Back and Forward buttons of a mouse do not end a session |
| HT-485 | Keys reach the device while an input method is on |
| HT-482 | A paste in the session keeps the device's own clipboard |
| HT-494 | An RDP session in a small pane has room for its windows |
| HT-490 | A display session is open in one tab or window of the web client |
| HT-484 | The gateway lab runs on a machine of GitHub (TRL-T6, RA-076) |
| HT-487 | A Wake-on-LAN packet through a device of the link on the same LAN (TRL-004) |
| HT-495 | The wake relay sends to the broadcast address of each of its networks (RA-075) |
| HT-497 | The quality numbers of a session on a direct and on a relayed path (RA-067, TRL-005) |
| HT-501 | The notice "connection unstable" on a real slow network (RA-070) |
| HT-493 | The quality presets of a device, and Low during a session (RA-069, RA-070) |
| HT-503 | No key stays down on the device after a session drops (RA-061) |
| HT-504 | The relay of the VPN keeps a burst of a remote screen (TRL-T10, OD-TRL2) |
| HT-473 | The cloud places of a catalogue application with a real Anima.ing account (H195, H196) |
| HT-472 | An automatic rollout of a real daemon release on disposable machines (U8) |
| HT-477 | The report of the Anima OS updater on a test hub, and the automatic switch (OS5-A7) |
| HT-474 | The restart by itself waits while another device uses this computer as a VPN exit (U31) |
| HT-476 | The planned steps in the confirmation, and "Off" holds an automatic rollout (U7, U8) |
| HT-475 | The way back to a release that holds U30 keeps the database (U30) |
| HT-478 | A refused page of account discovery names the capacity, not the plan (H218) |
| HT-479 | A graphics processor in an application from the hub (H279, H281, H282, H284, H285) |
| HT-480 | A nightly client lists, shows, adds and changes the devices of an older hub (OS5-A7) |
| HT-515 | Ignore one update, and take that back (H319) |
| HT-505 | The `anima` command shows a device of an older hub (U29, OS5-A7) |
| HT-510 | Dead keys, mouse buttons and the clipboard of a remote session (TRL-029 to TRL-031, TRL-039) |
| HT-508 | A sharp VNC picture, the own screen by its LAN address, Tailscale.localized and file names (TRL-027, TRL-032, TRL-033, TRL-041) |
| HT-511 | The link closes a local connection of a different user, and a failed unit step gives its status (TRL-026, TRL-037) |
| HT-512 | Wake-on-LAN interfaces and a display that stays awake on Windows (TRL-036, TRL-040) |
| HT-509 | The loopback port of a link session carries only the user of the hub (TRL-038) |
| HT-513 | An upload to Windows refuses a name that Windows changes (TRL-028) |
| HT-506 | The generated value that a person types is shown one time after an install (H288) |
| HT-507 | The sign-in line of an entry and the first sign-in that it names (H312, H314, H316, H324, H325) |
| HT-505 | The `anima` command shows a device of an older hub (U29, OS5-A7) |
| HT-514 | Automatic hosted hub releases (U15-nightly) |
| HT-519 | Import a server of your own cloud account (CVM-T3) |
| HT-518 | Limits and automatic delete in your own cloud accounts (CVM-T2) |
| HT-531 | A server at Microsoft Azure and at Google Cloud (CVM-T5) |
| HT-559 | Several servers in one order (CVM-T6) |
| HT-560 | Connect a cloud account with one paste (CVM-T8) |
| HT-517 | A server in your own cloud accounts (CVM-T1) |
| HT-516 | A Mac on the native screen of the iPhone app (M4-6) |
| HT-523 | ChatGPT in Chat through the person's own Codex sign-in (CH26) |
| HT-521 | Claude in Chat through the person's own sign-in (CH25) |
| HT-522 | The phone bar, Extensions and Logs on a real phone (M2-17) |
| HT-520 | A thread of Code is the same on each device |
| HT-530 | Hold a key on a Mac, speak, and see the words (VC4) |
| HT-529 | A voice model with no hub, on battery and after a restart (VC9) |
| HT-528 | A computer stays awake by its device setting |
| HT-527 | A new node hosts from its setup, and Docker is installed |
| HT-525 | One command on a real device |
| HT-526 | The question before a destructive action, in a real coding agent |
| HT-537 | One page for the accounts of the hub |
| HT-536 | The hub signs in to Claude Code and Codex itself |
| HT-532 | The picture of a VNC session as video (DRS-004 to DRS-007) |
| HT-535 | The terms of an agent are confirmed before its first thread (THR-233 to THR-235) |
| HT-538 | An agent builds, installs and browses in a managed workspace (OS3-R29) |
| HT-542 | Drive health on real drives (OS3-R32) |
| HT-547 | Folders and Bring over on an installed Anima OS (OS3-R36, OS3-R37) |
| HT-555 | Daily restore points on a real hard drive (OS3-R39) |
| HT-550 | Sharing on the home network with real computers (OS3-R38) |
| HT-544 | Home and Drives on an installed Anima OS (OS3-R35) |
| HT-543 | "Check this machine" on an installed Anima OS (OS3-R30) |
| HT-540 | The result of a real run of a bot shows in `anima code bot runs` (TH234) |
| HT-539 | A piece of a workstream follows a real pull request (WK3) |
| HT-541 | The lead of a workstream reads it and proposes work from a real computer (WK4) |
| HT-551 | Stop everything ends each agent of a workstream, also on a computer that was off (WK9) |
| HT-549 | The lead of a workstream wakes by itself and starts agents on your computers (WK5) |
| HT-546 | A bot that keeps failing pauses, and a hub that was off tells what it missed (TH235) |
| HT-545-repair | A failed update of the daemon repairs itself, and the panel "Daemon" shows it (HMD-055, THR-113) |
| HT-548 | The payment card of a real account in Settings, the command line and MCP (HM-T71) |
| HT-563 | GitHub Copilot with your own sign-in (TH261) |
| HT-566 | OpenCode with your own provider (TH262) |
| HT-557 | A real Cloudflare account shows its domains and takes one approved record (H354, H357) |
| HT-561 | The Routes page connects Cloudflare, shows the domains and adds one approved record (H355) |
| HT-558 | A real refusal and a real test of an account of the hub (TH256) |
| HT-553 | One click connects Claude Code, Codex and GitHub |
| HT-556 | The talk key starts a speech model that stopped |
| HT-562 | Two real accounts of one coding agent on the page Integrations (IT-10) |
| HT-564 | Code as an extension on a hub in use and on a new hub (CX-1) |
| HT-565-upstreams | Connect a real model provider with `anima gateway` (MG-T1) |
| O-4 | SFTP: list, upload, download, the refusals, the audit entries |
| O-6 | The web view on macOS: fingerprint, a changed certificate, the Down page |
| O-7 | OD-7 on Linux: the trust hook spike. Also the frame time of the Devices page |
| O-8 | SSH metrics: a new point each 30 s, the bars on the card |
| O-9 | Docker, SNMP, Tailscale ping and systemd checks |
| P-7 | The notification channels are entered |
| P-8 | Channels are selected on a check |
| P-9 | "Send test" on each channel |
| P-10 | A Down and Up cycle sends the messages |
| P-11 | Maintenance sends no message |
| P-12 | A live RDAP check |
| P-13 | GPU metrics on the Apple silicon Mac |
| P-15 | Optional: the API key checks in Settings |
| P-17 | The desktop application: the update banner |
| S1-T14 | The link between two machines: the direct rate, the first-connection time, relayed Screen Sharing, the firewall prompt. It sets the keepalive numbers (LNK-009) |
| S2-T9 | The native VNC gateway against macOS Screen Sharing and TigerVNC, with the figures |
| S2-RDP | The native RDP gateway against a GNOME Remote Desktop host |
| S3-T10 | The database tree recipe on the Linux builder |
| S3-T12 | Signature and notary check of the database tree |
| S3-T13 | No data loss after a power cut |
| S3-T14 | The database on a real Linux desktop |
| S4-T10 | The systemd user unit on Linux. The Local Network prompt on a Mac |
| S6-1 | The first run in the desktop window: create a hub, TOTP, the key copy, an invite |
| S6-2 | Join from a second Mac, then revoke |
| S6-3 | The first run on Linux with the systemd user unit; finding F-10 |
| S6-4 | No port mapping on a real router; no TCP port answers from outside |
| S6-5 | A relayed path shows `RELAYED` |
| S8-1 to S8-8 | Stay awake on macOS: the tray, keep awake, the set-up, the lid, quit and failure, the battery floor, remove, eight hours (8 checks) |
| S8-9 to S8-13 | Stay awake on Linux: the tray, keep awake, the lid on GNOME, quit, the battery (5 checks) |
| CLI-1 | `anima mcp` with a real MCP client: the tool list, one read, one change, and the approval request for a tool in state "ask" (MCP-013) |
| CLI-2 | The MCP section in Settings in the real desktop application |
| CLI-3 | Linux: the crate compiles; the Secret Service token store and its file fallback |
| CLI-4 | macOS: the Keychain item and its access control |
| CLI-6 | The list of GH-60 against the production hub: sign-in, `anima ssh`, `anima files`, a confirmation prompt |
| REL-1 | A real release confirms the signature, the notarization and the AppImage launcher (OD-16 to OD-18) |

<!-- end of the generated queue -->
