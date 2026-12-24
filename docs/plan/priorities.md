# Categories, priority order and what is not planned

Part of the work plan: [work-plan.md](../work-plan.md) is the entry point, and its Sections 3, 4 and 6 are this document. A reference to "work plan Sections 3, 4 and 6" in a different document means this document.

| Item | Value |
| --- | --- |
| Document | The five categories, the one priority order, and the work that must not be built |
| Version | 2.4 |
| Date | 2026-12-24 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Approved text of the work plan, version 1.3 (operator, 2026-11-16). Version 2.0 moved the text to this document. Later versions change the states of the rows. Version 2.2 (2026-12-10) corrects the states that an audit found stale (the operator asked for the audit). Version 2.4 (2026-12-24) adds row 4.27 (R-NEW-voicerow). |

## 3. Categories

| Category | Meaning | Content | Owner documents |
| --- | --- | --- | --- |
| Foundation | The parts that all other work uses | Coordinator, VPN between sites, `anima-daemon` on each machine, the clients, the standby copies, bulk data on the operator's machines, the update of the daemon and the hub | Design specification Sections 3, 4, 5 and 10. [vpn-plan.md](../plans/vpn-plan.md). [coordinator-standby.md](../proposals/coordinator-standby.md), [bulk-data-placement.md](../plans/bulk-data-placement-plan.md), [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) |
| See | Know the state of all that is yours | Checks, metrics, notifications, Projects (the front door for rented accounts), the Integrations section, the watchdog (it also restarts a program, which is Use) | Design specification Section 6. Extensions plan Sections 4.2 and 4.5. [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md), [watchdog.md](../proposals/watchdog.md) |
| Reach | Go into a thing and act on it | SSH, RDP, VNC, web interfaces, Secrets | Design specification Section 6.3. Extensions plan Section 4.4 |
| Remember | Keep a copy of the life of the operator | Health, Money, Map, People, History, Documents, Writing, Reminders, Library, Wardrobe, AI coding sessions | Extensions plan Sections 2 and 4. [new-sources.md](../proposals/new-sources.md) |
| Use | Make the machines do work | Model service, builds, jobs, AI agent runs, hosted applications | [compute-plan.md](../plans/compute-plan.md). [jobs.md](../proposals/jobs.md), [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md), [agent-runs.md](../proposals/agent-runs.md), [hosted-applications-plan.md](../plans/hosted-applications-plan.md) |

The command line and the MCP server are not a category. They are a second and a third way to use each function of each category ([cli-mcp-plan.md](../plans/cli-mcp-plan.md); design specification Section 6.10). They are built and are in `dev`, except the rulings that the header of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) names as not built (R-120). A new function is built in this order: the hub API, the `anima` command, the MCP tool, the graphical client (CMD-030).

## 4. Priority order

This order and the owning task tables replace the numbered delivery phases (R-668).
Historical records remain evidence; their phase numbers do not select work.

The tiers first came from the labels of the GitHub issues, read on 2026-11-12. The labels are no longer in use; this table holds the order (R-119). Do the work in this order. A lower row can start earlier only when it does not delay a higher row.

The table gives the order. The section of each row below the table gives the work, the work items and the full state. The column "Waits for" names who must act next. "Operator:" names a decision, an approval or a check. "Agent:" names one task with a link to the document that holds it; that document must be a plan or a work item, not a proposal (the gate checks this). A row with no "Agent:" task has no work for an agent: do not take a task from it. The column is not a ruling: before you build, read the task row and its plan, and stop if the task is not "Not started" or a decision blocks it. Change the column in the commit that changes the state (PLN-008). [operator-queue.md](../operator-queue.md) lists what waits for the operator.

| Row | Tier | Work | Category | State, in short | Waits for |
| --- | --- | --- | --- | --- | --- |
| 4.1 | 0 | Finish the device manager | Foundation, See, Reach | The device-manager foundation and remote-access functions are built. | Operator: the acceptance run WP-53 on the hosted hub, the nine checks P-7 to P-13, P-15 and P-17 (R-745; P-13 needs a daemon on the hosted hub; HM-D16 is decided, R-206); the check that an installed application updates (R7, HT-036 and REL-1: the macOS and Linux releases are published, see the release record in [releases.md](../procedures/releases.md)); the check of the rename to `anima-daemon` (HT-018, with new steps for a hosted hub; HT-019 is deferred, R-169); the Linux check of the defect GH-54 (HT-021; HT-020 of GH-52 is Passed, 2026-11-23). Agent: nothing; GH-53 is corrected |
| 4.16 | 1 | One-click install | Foundation, Reach | In progress. Built; the live checks wait for the operator. | Operator: the live checks ([need-human-testing.md](../need-human-testing.md), "One-click") |
| 4.17 | 1 | The hosted mode and the shared pool | Foundation | In progress. The first real sign-in is Passed (HT-022, 2026-11-17). The computer as a device, the hub as a device, the check of the presence on the link and the TCP path from the hub to a computer are built and merged (HM-T8, HM-T9, HM-T11, HM-T12). The Linux device, hub health, and Linux disconnect and reconnect have live results in HT-027 to HT-029. The remaining steps are open. | Operator: HT-027, HT-028, HT-029 and HT-031 in [need-human-testing.md](../need-human-testing.md), which need a hub of the pool from a new hub image and an application with the new link program; the approved relay of a paid hosted hub (HMD-075 to HMD-087, Section 6.13, R-454); R-676 decides HM-D2, HM-D5, HM-D8, HM-D9, HM-D10, HM-D20, HM-D29 and HM-D32, R-136 decides HM-D11, and HT-022 answers HM-D13 (both closed by the operator on 2026-12-04); [hosted-offering.md](../plans/hosted-offering-plan.md) (the hosted offering of 2026-12-02): R-676 decides OD-OFR1 to OD-OFR48 except OD-OFR4 (OD-OFR29 in part), and approves OFR-001 to OFR-092 except OFR-031 to OFR-041, OFR-076 and OFR-077 (hosted AI), which wait for OD-OFR4. The plan exists in `plans/` (tasks OF1 to OF18). Agent: the tasks HM-T54, HM-T64 and HM-T65 in Section 8 of [hosted-mode.md](../proposals/hosted-mode.md). HM-T10 and HM-T13 to HM-T15 are in `dev` (merges `3f78ce37e`, `6364bb038`, `c5ba68d24`, `2ed61ff5`). HM-T58 waits for a ruling that names it. A game-style meter of hosted limits (Section 6.14, HMD-088 to HMD-091, tasks HM-T55 to HM-T57) is parked (R-680); the documents stay; the tasks may not start; HM-D32 is closed as moot. |
| 4.18 | 1 | Update the daemon and the hub | Foundation | Plan, in progress (R-139). U1, U2, U4, U5, U6-wire, U13 and U14 are merged; U15 is built (HT-224); U12 was withdrawn (R-193). | Agent: the tasks U15-required, U17, U15-nightly and U16 in [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) (R-789, R-790; Not started; read the needs of each row first). U6 waits for its U3 prerequisite; U2 is merged. Operator: the sign-in check HT-153 of U14, the check HT-224 of U15, the remaining Mac and privileged Linux trials of U3, and the public release checks in HT-036 |
| 4.2 | 1 | Restore a backup and move the coordinator | Foundation | Proposal. FND-006 is approved for a hub on a server (R-141); task F1 is built. The operator starts fresh on the hosted hub (R-140). | Nothing now. R-169 defers the check HT-024 for the self-host path: it is not necessary now. Task F1 stays built and not checked, and is not Done |
| 4.3 | 1 | Decisions and approvals for the foundation | All | Open | Operator: each decision and approval in the row. Agent: PE-T1, PE-T2 and PE-T5 of [planning-evidence-plan.md](../plans/planning-evidence-plan.md), then PE-T3 and the other tasks in their order (R-793); PE-C1 and PE-C2 are done (R-152) |
| 4.22 | 1 | User documentation and the docs site docs.anima.ing | All | Approved (R-742, 2026-12-04, first-hand): UDOC-001 to UDOC-050 are approved and the tasks UD0 to UD19 are named. Nothing is built | Operator: UD18 (connect the Vercel project and the `docs` record) and the human check UD19 in [user-documentation.md](../proposals/user-documentation.md) Section 10. Operator: the claims of UD0 to UD2 (2026-12-05, branch `docs/ud0-ud2`, which is not on `origin`): keep them or delete them. Agent: the tasks UD0 to UD15 and UD17 in [user-documentation.md](../proposals/user-documentation.md) Section 10, in their order and waves, from UD0. UD16 is work in `anima-site` |
| 4.24 | 1 | Agent threads and mobile Code | Use, See | Desktop Code is in `dev`. New threads, handoff and approvals ship together at the iOS and Android launch (R-429). | TH30 accepted (R-460). Provider terms warnings (Section 4.19, THR-225 to THR-237, tasks TH155 to TH163) are proposed, not approved; OD-THR114 is decided (R-732: the token-file read for reset credits stays as an accepted risk); OD-THR115 is decided (R-707: the in-app ChatGPT sign-in for Codex stays as an accepted risk); OD-THR116 is decided (R-737: the terms confirmation is in the device's agent list only); OD-THR117 is decided (R-706: the tokens of a cross-device Codex sign-in may pass the hub in transit, not stored). A game-style usage meter (Section 4.20, THR-238 to THR-246, tasks TH164 to TH168) is parked (R-680); the documents stay; the tasks may not start; OD-THR118, OD-THR119 and HM-D32 are closed as moot. Hub projects and the dispatcher environment (Section 4.21, THR-247 to THR-260, tasks TH169 to TH179): the direction is decided (R-753); no task is approved; OD-THR122 to OD-THR127 are open; the row is an inference (OD-THR122). Bots of Code (Section 4.22, THR-261 to THR-285 and THR-290, tasks TH188 to TH199 and TH204) and the sessions of all computers (Section 4.23, THR-286 to THR-289, tasks TH200 to TH203) are approved as changed, and their tasks are named (R-767; R-765 and R-766 decide the other open decisions: bots of Code take the place of the Hermes Agent assistants; any node, the hub by default with a copied sign-in and a program installed on demand; the number of workers that the person sets; the MCP tools manage sessions, also with an API key). Agent: use the task states in [agent-threads.md](../proposals/agent-threads.md) and [claims](../claims/README.md). Do not take TH21 merely because its In progress row has no claim; locate its owner first. Current receipt repairs, mobile redesign and desktop row fixes remain with the existing integration owner. Installed acceptance is tracked by HT-201, HT-206 and HT-207. |
| 4.26 | 1 | Faster and smaller (speed bars, half the code, better shape) | All | Direction decided (R-881, 2026-12-14). The tasks W1 to W5 are named. Nothing is built. | Agent: the tasks W1 to W5 in [faster-and-smaller.md](../proposals/faster-and-smaller.md) Section 4, W1 first (its harness lands before each other task). Operator: the approval of the requirements FAS-001 to FAS-018 |
| 4.4 | 2a | The engine (E0) | See, Remember | In progress. | Agent: E0-6 T8 (one sign-in and the thread tokens) of [extensions-plan.md](../plans/extensions-plan.md) Section 5.1 ("Tasks of E0-5, E0-6 and E0-7"); T1 to T4 of E0-7, E0-6 T3 and E0-5 T7 are built. Operator: HT-034, HT-035, HT-040, HT-043, HT-063 and HT-200. OD-E16 is decided (R-704): task T10 of E0-4 in [extensions-plan.md](../plans/extensions-plan.md) builds TML-013 and MET-036 when OD-E34 is decided. Operator: OD-E34 (MET-036 and TML-013 give a different limit and text for the clock warning). OD-E17 is decided (R-731). OD-E4 is decided (R-743: the extraction uses no model of a different provider). OD-E7 is decided (R-716: Health reads Garmin through the Garmin bridge). OD-E33 is decided (R-705: the hub keeps a route for cloud models only). The launch briefs of XP-01 to XP-14 wait for E0-7 (R-156) |
| 4.5 | 2b | Level 1 model service | Use | In progress. Approved (R-165, 2026-11-18): Level 1 of the compute plan, with the tasks L1-1 to L1-21 of its Section 12.4, which holds the state of each task. R-283 (2026-11-20) withdraws the condition of the start. The tool inventory is built. | Agent: the tasks of Section 12.4 of [compute-plan.md](../plans/compute-plan.md), in their order; read the claims first. OD-C1 is decided (R-717), and OD-AI1 is decided (R-465) |
| 4.6 | 3a | Projects | See | In progress. PL3 (the glass folders and the drag of projects) is in `dev` since 2026-12-10. PL4 has a claim (2026-12-10). PL5 is Not started. | Operator: HT-368 of PL3. Agent: nothing free now: PL4 has a claim, and PL5 of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) waits for PL4 and the address of a site. The parts that are not built wait for later plans: a hosting provider as a source (PRO-005, Q1), the Operations area of the project page (PRO-006, Q2) and a second forge (PRO-007, Q4); task W1 (PRO-006, Q3) is Done (R-209); see [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md), "Results of task P0" |
| 4.7 | 3a | Jobs, builds and AI agent runs | Use | In progress. W1 and W2 are Done (R-209, R-467). W3 is built in `dev`, part 2 included (R-270, R-469). W5 and W6 are built and wait for HT-317 and HT-311. See the current claims for W7 and the A2 children. | Operator: an administrator step on a Mac, the check HT-037 of task W0, and the steps of task B1 on his GitHub account. Agent: [A2ae, A5f and A2ah](../plans/projects-and-builds-plan.md#hosting-builds-and-staging-handoff) cover the R-906 reviews. RT0 and RT2 in [jobs.md](../proposals/jobs.md), "Tasks of routing"; RT3 follows RT2, because W3 is in `dev`. HT-065 is Passed (2026-11-23), so W4 does not wait for it. The work item [C7](../work-items/compute/C7.md) (fine-tuning) is Not started. |
| 4.8 | 3b | The other extensions | See, Remember, Reach | Planned, including [optional modules](../plans/extensions-plan.md#56-module-delivery). The shared redaction crate of E0-3 is built (R-166). | Row 4.4 |
| 4.9 | 3c | Hosted applications | Use | In progress. H63 and H64 established the parity and access baseline. H30 was approved in R-799. H57 has the H10 usage read. H161–H168 have implementation evidence. The [Hosting handoff](../plans/hosted-applications-plan.md#hosting-session-handoff) lists remaining checks and dependencies. | Operator: retain HT-032, HT-038, HT-039, HT-042, HT-390–HT-392, HT-411 and HT-429 under [human checks](../need-human-testing.md). Agent: start [H171–H176](../plans/hosted-applications-plan.md#what-to-build-next) independently. H37 retains its machine requirements. H61 needs H175 first. For [Projects](../plans/projects-and-builds-plan.md#hosting-builds-and-staging-handoff) take A2ae, A5f or A2ah under R-906. H122–H126 remain deferred beyond approved reviews and fixtures. |
| 4.10 | 3 | Standby copies of the coordinator database | Foundation | Parked until after the hosted launch (R-161). The copy in the application on a computer (FND-007) is not parked: it is approved (R-157), and task F2 is built. | Operator: the check HT-030 in [need-human-testing.md](../need-human-testing.md). The standbys: the hosted launch. Nothing for an agent |
| 4.11 | 3 | Bulk data on the operator's machines | Foundation | Unparked for the hosted launch (R-676, OD-OFR12 of hosted-offering.md, 2026-12-03); R-161 had parked it. STO-001 to STO-015 are approved (R-675). | Agent: BDP1 in [bulk-data-placement-plan.md](../plans/bulk-data-placement-plan.md). Operator: nothing. E0-5 does not wait for it (R-145) |
| 4.19 | 3 | The watchdog | See, Use | Approved (R-744, 2026-12-04): WDG-001 to WDG-041 and the tasks G1 to G8. After jobs (row 4.7). | Agent: G1 of [watchdog.md](../proposals/watchdog.md) now; G2 to G8 after the jobs of row 4.7 |
| 4.20 | 3 | The terminal screen (`anima tui`) | See, Reach | Approved (R-739, 2026-12-04): TUI-001 to TUI-083 and the tasks TU2 to TU10. TU1 is done; OD-TUI6 and OD-TUI7 are decided (R-740, R-741). Starts after R8a to R8d (row 4.6). | Operator: R8d, the first formula and the first crate version (HT-041), after R8a to R8c. OD-24 and OD-26 are decided (R-217, R-218), so no open decision blocks R8b and R8c. Agent: nothing until R8d is Done; then TU2 to TU10 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) Section 11.8 |
| 4.21 | 3 | Agent tools as extensions (a tool of another vendor in a pane; Code replaces Herdr and T3 Code; Hermes Agent later, R-766) | Reach, Use | Direction decided (R-196). AXT-001 to AXT-045, AXT-054 to AXT-072 and AXT-090 to AXT-102 (without the agent exception) are approved (R-703, R-712, R-708); the other sections are not. R-766 takes Hermes Agent out as the first tool: it may come back later only as an extension, and AXT-020 to AXT-023 and AXT-089 wait with it. Tier 3, after row 4.7 (OD-AXT11); AX0 to AX2 may run earlier than the tier. | Operator: the approval of AXT-079 to AXT-088, the preview of a dev server (AX40), after the record AX39. Operator: the approval of wave 2 of the shared project folder (AXT-073 to AXT-078), after the review AX31. OD-AXT35 and OD-AXT36 are decided (R-718: the operator starts the thread of Code with one click; R-720 and R-738: each tool is a row of its own in the registry of extensions, and there is no switch "Agent tools"; the row of Hermes Agent waits for it as a later extension, R-766). Operator: the approval of the agent exception of AXT-096, after F1, F2, F4 and F6 of the review AX63 (a remote file drop; AXT-090 to AXT-102 approved for the operator, R-708; OD-AXT37 to OD-AXT43 decided, R-435; OD-AXT44 and OD-AXT45 decided, R-695 and R-696: a granted agent only uploads into the inbox of one named device, at most 100 MiB a file and 500 MiB a grant each day). Agent: AX2 (documents only) in [agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md) Section 10; the records AX0, AX20, AX51 and AX63 are done; AX3 to AX16 wait for row 4.7; AX22 (documents only) may start; AX23 to AX31 wait for AX3 and row 4.7; AX32 to AX38 wait for AX31 and the approval of wave 2; AX53 to AX62 wait for row 4.7; AX64 waits for the approval of the agent exception |
| 4.25 | 3 | Agents: named assistants on Hermes Agent (withdrawn, R-766) | Use, Reach | Withdrawn (R-766). Bots of Code (row 4.24, Section 4.22 of [agent-threads.md](../proposals/agent-threads.md)) take its place. [agents.md](../proposals/agents.md) stays as a record; nothing of it was built. | Nothing: the row is withdrawn, and its number stays. |
| 4.23 | 3 | The observability suite: status pages, error tracking, product analytics (PostHog) and short links | See, Reach | Approved (R-725, 2026-12-04): OBS-001 to OBS-066. Before that: direction decided (R-246, 2026-11-19, first-hand). R-144 holds the tasks until WP-53 (OD-OBS13). | Operator: the acceptance run WP-53 of row 4.1, which R-144 waits for (OD-OBS13), and the rest of OD-OBS25 when the general rule of R-249 is written, in [extensions-plan.md](../plans/extensions-plan.md) Section 4.17. OBS-001 to OBS-066 are approved (R-725); OD-OBS21 to OD-OBS24 are decided (R-248, R-249, R-250, R-709). Agent: nothing until WP-53 (R-144); then the tasks OB0 to OB19 of [extensions-plan.md](../plans/extensions-plan.md) Section 4.17.9 |
| 4.27 | 3 | Voice control of the computers of a person | Use | Draft. The operator gave the row (R-NEW-voicerow, 2026-12-24), and the first version includes a phone, other Macs and Linux machines (R-NEW-voicemachines). Requests go directly between the devices (R-NEW-voicedirect). VOC-001 to VOC-042 are not approved. Nothing is built. | Operator: OD-VOC5, the approval of the requirements and of the first tests, in [voice-control.md](../proposals/voice-control.md) |
| 4.12 | 4 | Level 2: one model across machines | Use | Parked. | Row 4.5 in daily use |
| 4.13 | 4 | A hash chain for the audit log | Foundation | The operator made the work item smaller on 2026-11-12 | Operator: HT-023 on the real hub. Agent: nothing |
| 4.14 | 4 | Mobile clients and site operations | Foundation, Reach | In progress (mobile). Planned (site operations). | Operator: the check in WorkOS that the Apple method is on for the production client (R-702, OD-M10 (a)); HT-055 (the account sign-in on a phone, task M3-4), HT-025 (the join through the link) HT-053 (the iOS archive with a signature) and HT-054 (the sign-in inside the iPhone application, with one address to add in WorkOS) in need-human-testing.md. OD-M9 and OD-M10 of [mobile-plan.md](../plans/mobile-plan.md) Section 3 are decided (R-726: the link now, the gateway later as a second path; R-702: Apple on the account page; R-701: "Delete account" in Settings opens the delete page of the site, task M3-11). Agent: check [claims](../claims/README.md) and the owning rows in [mobile-plan.md](../plans/mobile-plan.md) before taking work. M5-1 is In progress: it is built in `dev`, and its device acceptance is open. The claim of M5-7 (2026-11-18, branch `mobile/fdroid-plan`) is stale: the branch has 8 commits that are not in `dev` and no commit after 2026-11-18. The operator decides if the claim stays. M2-8 and the current Code fixes remain with the existing integration owner until their dev merge. M1-3 retains procedure/compile-gate acceptance; an unclaimed In progress row is not free work. Site operations wait for rows 4.4 to 4.8. The mobile launch also needs Code under row 4.24 (R-429). |
| 4.15 | — | Deferred items and ideas | All | Recorded, not planned | Nothing |

### 4.1 Finish the device manager

- Tier: 0
- Category: Foundation, See, Reach
- Work: Finish the device manager: the device-manager acceptance run (WP-53) and the operator steps before it. Three open defects ([GH-52](../work-items/defects/GH-52.md), [GH-53](../work-items/defects/GH-53.md), [GH-54](../work-items/defects/GH-54.md)). The correction of the release of Anima: tasks R1 to R7 in "Tasks" of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) (OD-W21).
- Work items: the historical record [handoff.md](../plans/phase-3/handoff.md) (2026-11-12), Sections 3 and 4. [GH-52](../work-items/defects/GH-52.md), [GH-53](../work-items/defects/GH-53.md), [GH-54](../work-items/defects/GH-54.md). R1 to R7 are in the task table of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md)
- State: The device-manager foundation and remote-access functions are built. Acceptance waits for the operator. This tier removes `blocked: device-manager` (PH-E-000, PH-C-000). R1 to R4 are done and are on `main` (commit `e3058276`, 2026-11-15). R5 and R6 are done. R7: the release workflow published 0.8.24 for macOS and Linux on 2026-11-29, and later versions after it; the release record in [releases.md](../procedures/releases.md) holds what is published. The check that an installed application updates (HT-036, REL-1) is open.

### 4.16 One-click install

- Tier: 1
- Category: Foundation, Reach
- Work: A person installs the application and installs nothing else ([one-click-plan.md](../plans/one-click/one-click-plan.md)). The link (S1), the native VNC and RDP gateway (S2), the bundled PostgreSQL (S3), the hub as a background program (S4), the access rules by device key (S5), the first run (S6), the stay-awake control (S8) and packaging (S12).
- Work items: The task breakdowns hold the tasks: [s1-link-tasks.md](../plans/one-click/s1-link-tasks.md), [s2-vnc-tasks.md](../plans/one-click/s2-vnc-tasks.md), [s2-rdp-tasks.md](../plans/one-click/s2-rdp-tasks.md), [s3-database-tasks.md](../plans/one-click/s3-database-tasks.md), [s4-local-hub-tasks.md](../plans/one-click/s4-local-hub-tasks.md), [s5-access-tasks.md](../plans/one-click/s5-access-tasks.md), [s6-first-run-tasks.md](../plans/one-click/s6-first-run-tasks.md), [s8-stay-awake-tasks.md](../plans/one-click/s8-stay-awake-tasks.md), [s12-packaging-tasks.md](../plans/one-click/s12-packaging-tasks.md)
- State: In progress. The operator put it here on 2026-11-16: directly after tier 0, before the engine. Most tasks have commits in `dev`. The live checks of each breakdown wait for the operator. [register.md](register.md) holds the state of each breakdown.

The draft [spare-computer OS proposal](../proposals/spare-computer-os.md) also serves row 4.16 as a dedicated-machine installation path. OD-AOS2 is decided (R-700, 2026-12-04): it stays under this row as a second install path, with no tier change and no work ahead of the existing tasks of this row. Rulings authorize named slices only: the OS1 recovery experiment (R-276, R-277) and the preview slices of the installer and the console of OS2 and OS3 (R-274 and the rulings after it). `os/` and the `anima-os-*` crates on `dev` hold that work. The proposal stays a Draft outside those slices, and no release is authorized.

The [Orchard proposal](../proposals/anima-os-orchard.md) serves row 4.16 in the same way, for old iPhones and iPads. R-477 decides its direction, and R-612 keeps it a preview. Its tasks OR1b and OR2 to OR9 are not authorized (R-545 authorizes OR1a, and R-578 the experiments FO1 to FO4), and it changes no tier or task order.

### 4.17 The hosted mode and the shared pool

- Tier: 1
- Category: Foundation
- Work: Sign-in is the default first run and makes a hosted hub for the account. The self-host mode is the second choice (HM-R1; the operator confirmed it on 2026-11-16). The link on the server stack, the sleep of a free hub, the shared pool with its isolation and its security review ([hosted-mode.md](../proposals/hosted-mode.md), [shared-pool-hosting.md](../proposals/shared-pool-hosting.md)).
- Work items: The tasks HM-T1 to HM-T67 in Section 8 of [hosted-mode.md](../proposals/hosted-mode.md). No work item document yet
- State: In progress. The operator put it here on 2026-11-16: directly after tier 0, before the engine. The direction is decided (HM-R1 to HM-R9). The rulings R-127 to R-130 name the tasks HM-T1 to HM-T7 and approve HMD-037 to HMD-041 and HMD-043. HM-T1 to HM-T3, HM-T6 and HM-T7 are built and merged to `main` (2026-11-17); HM-T4 is built in the private repositories and its site half is deployed. The first real sign-in with an account is Passed (HT-022, 2026-11-17). R-163 (2026-11-18) approves the requirements HMD-001 to HMD-036 in their revised text; 16 of them are not built, and HMD-051 is proposed. R-159 (2026-11-18) decides the second sign-in factor (HM-D4: required before the first device with remote access) and the security review (HM-D7: none by a person from outside). These decisions were open on 2026-11-18 and are now closed: "Add this computer" for a computer of the link only (HM-D11, R-136), the form of the WorkOS requests (HM-D13, answered by HT-022), the usage line (HM-D2, R-676) and the numbers of the sleep (HM-D8, R-676). R-164 decides a free hub that is not used (HM-D15: it sleeps, and it is deleted after 60 days with no sign-in). R-163 decides the meaning of "remote access" (HM-D14). The operator selected WorkOS AuthKit for the sign-in on 2026-11-16 (HM-R9); its requirements are HMD-032 to HMD-036. On 2026-11-17 the operator said that he will use only the hosted version and that his self-hosted hub can go away later (R-130); no row of this table has changed its tier for that. The hosted offering has its own plan, [hosted-offering-plan.md](../plans/hosted-offering-plan.md), with tasks OF1 to OF18 (PLN-018); OF10 and OF14 are Done.

### 4.18 Update the daemon and the hub

- Tier: 1
- Category: Foundation
- Work: Update the daemon and the hub on each machine with one press, and automatically: signed releases, a rollout in steps, a rollback, machines that are not connected (ROL-001 to ROL-052)
- Work items: No work item yet. The tasks are in "Tasks" of [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md)
- State: Plan, in progress. The operator put it here on 2026-11-16: directly after the first release (OD-W23), and approved stages A and B on 2026-11-17 (R-139). Stage C (the hub of a server) is deferred: the pool updates a hosted hub (R-130). U1, U2, U4, U5, U6-wire and U13 are merged. The public release checks of U2 remain open. U3 has partial Linux evidence and still needs its Mac and privileged trials. U6 owns the unfinished fleet update wiring. U12 was withdrawn by R-193. U14 is built and is in `dev` (`9efb95daf`) for each hub; its installed sign-in check is HT-153. U15 (the published hub image) is built; its check is HT-224. R-789 and R-790 add the tasks U15-required, U17, U15-nightly and U16, which are Not started. The owning plan lists each prerequisite.

### 4.2 Restore a backup and move the coordinator

- Tier: 1
- Category: Foundation
- Work: The procedure to restore a backup on a new machine and to move the coordinator (FND-006)
- Work items: No work item yet. The requirement is in [coordinator-standby.md](../proposals/coordinator-standby.md), which is a draft
- State: Proposal. The operator put it here on 2026-11-12: directly after tier 0. R-141 approves FND-006 for a hub on a server; task F1 of [coordinator-standby.md](../proposals/coordinator-standby.md) is built and waits for HT-024. R-169 (operator, 2026-11-18: "Approve the sorting") defers HT-024 for the self-host path. That is the ruling that this row asked for: the check is not necessary now. F1 is not Done (PLN-009); the check goes back to Open when a hub on a server is in work again.

### 4.3 Decisions and approvals for the foundation

- Tier: 1
- Category: All
- Work: Decisions and approvals that the foundation work needs
- Work items: Extensions: [SPEC](../work-items/extensions/SPEC.md) (done, R-735), [KEYS](../work-items/extensions/KEYS.md). Compute: [SPEC-C](../work-items/compute/SPEC-C.md) (done, R-734), [KEYS-C](../work-items/compute/KEYS-C.md), [OD-C1](../work-items/decisions/OD-C1.md), [OD-C2](../work-items/decisions/OD-C2.md), [OD-C5](../work-items/decisions/OD-C5.md), [OD-C7](../work-items/decisions/OD-C7.md), [OD-C8](../work-items/decisions/OD-C8.md). This plan: Section 7, where OD-W22 is decided (R-162)
- State: Open

### 4.22 User documentation

- Tier: 1, after row 4.3 (R-207, OD-UD4: "OD-UD4: row 4.22 at tier 1, after 4.3."). The first public download needs the install docs.
- Category: All. The docs explain each category; they are not a category.
- Work: the user pages in `docs/user/`, the site docs.anima.ing, the generated references of the command line and the MCP tools, the copy for AI agents (`.md` pages, `llms.txt`, `llms-full.txt`, the skill file, `INSTALL.md`), `anima docs` and its MCP tools, and a privacy page (UDOC-001 to UDOC-050)
- Work items: No work item yet. The tasks UD0 to UD20 are in [user-documentation.md](../proposals/user-documentation.md) Section 10; UD20 is done
- State: Approved (R-742, operator, 2026-12-04, first-hand). OD-UD1 to OD-UD13 are decided (R-207). The requirements UDOC-001 to UDOC-050 are approved, and the ruling names the tasks UD0 to UD19, so they may start (PLN-007). UDOC-050 takes the usage line of HM-D2.

### 4.4 The engine (E0)

- Tier: 2a
- Category: See, Remember
- Work: The engine (E0), with Writing as its sample extension
- Work items: [E0-1](../work-items/engine/E0-1.md), [E0-2](../work-items/engine/E0-2.md), [E0-4](../work-items/engine/E0-4.md), [E0-5](../work-items/engine/E0-5.md), [E0-6](../work-items/engine/E0-6.md), [E0-7](../work-items/engine/E0-7.md), [E0-8](../work-items/engine/E0-8.md), [XP-03](../work-items/extensions/XP-03.md)
- State: In progress. On `main` (2026-11-13): E0-1, the hub folder regroup (merge `78df5bcb`); E0-2, the sources framework and Settings > Integrations (merges `c70a3e32`, `8c98653d`); E0-8, the extension registry and its switches (merges `3750eb87`, `efcf2fe5`). The launch briefs of E0-8 are not written (ENG-012). On `main` in part since the merge of the branch `engine/e0-5-places` (2026-11-18): E0-5 (places, the file store and extraction proposals with their commands and MCP tools) and E0-6 (the operational keys of the hub and the key cache of the daemon), and the contracts K-E4 Sections 8 to 13, K-E5 and K-E6; the task table of the extensions plan says what is not built. Not in `dev` (2026-12-10): Writing (XP-03) and the collector of E0-3 (T3, T4). T1 to T4 of E0-7 are in `dev`; its live check T5 waits for HT-043. E0-4 is on `main` since 2026-11-17 (merge of the branch `engine/e0-4-timeline-links`): the hub, the `anima timeline` and `anima record-link` commands and their MCP tools. Its task T7, the client component, is later work (extensions plan, "Tasks of E0-4"). The index of the work items holds the state of E0-1, E0-2 and E0-8 ([work-items/](../work-items/README.md)).

### 4.5 Level 1 model service

- Tier: 2b
- Category: Use
- Work: Level 1 model service: C1 and C2
- Work items: [C1](../work-items/compute/C1.md), [C2](../work-items/compute/C2.md)
- State: In progress. Approved (R-165, operator, 2026-11-18). R-283 (operator, 2026-11-20) withdraws the condition of the start of R-165. The compute plan owns the requirements and the tasks L1-1 to L1-21 (its Section 12.4); version 0.3 took in the scope of 2026-11-07 of the two work items, R-131 and the link. Section 12.4 of the plan holds the state of each task. The record of the comparison is [plan-reconcile-2026-11-18.md](../research/compute/plan-reconcile-2026-11-18.md).

### 4.6 Projects

- Tier: 3a
- Category: See
- Work: Projects: import each GitHub repository, find where it runs, propose resources (PRO-001 to PRO-008)
- Work items: [XP-02](../work-items/extensions/XP-02.md)
- State: In progress. On `main` (2026-11-13): the Projects domain in the hub, the `anima project` commands, the MCP tools, and the list and detail pages of the client (PRO-001 to PRO-004; merges `566238d2`, `3f9e9536`, `cf6d59bb`, `cc0490bf`). Connect GitHub (PRJ-039 to PRJ-042) is on `main` (2026-11-14). PRO-005 to PRO-007 were compared with the code (task P0, 2026-11-17): PRO-005 is not built, PRO-006 is partly built and PRO-007 is built differently; the results and the decisions Q1 to Q4 (operator, 2026-11-17) are in the plan. PRO-008 was not compared with the code. The direction is decided (OD-W11). It changes PRJ-001. The parts of the engine that it needs are in `dev` (tier 2a).

### 4.7 Jobs, builds and AI agent runs

- Tier: 3a
- Category: Use
- Work: Jobs, with the build as the first job type. Then AI agent runs. Anima has two build models: its own builds, and owned machines as runners of GitHub Actions (PRO-010, PRO-027, OD-W13).
- Work items: [C7](../work-items/compute/C7.md), [C3](../work-items/compute/C3.md). No work item yet for the proposals
- State: In progress (2026-12-10; the table row holds the details). On 2026-11-18: [C7](../work-items/compute/C7.md) was planned. R-160 (operator, 2026-11-18: "A: on everywhere") is the ruling that changes R-115: the hub can send work to the daemon, on by default on each hub, a hosted hub included. Task W1 no longer waits for a ruling; the contract and the security review come before code. The operator put jobs before the extensions (OD-W8) and the build as a job directly after Projects (PRO-009, OD-W12). A Mac build is a native job (PRO-011). The tasks are planned and not started: groups W, B and A in "Tasks" of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) (2026-11-16). Their order is W, then B, then A (OD-W21). R-243 (operator, 2026-11-19, first-hand) adds automatic routing of work to the right machine for all work (ROU-001 to ROU-016 and tasks RT0 to RT8 in [jobs.md](../proposals/jobs.md); after W3). R-244 decides OD-ROU1 to OD-ROU6: routing also opens sessions and command lines, the most free memory wins, work waits in a queue. R-440 (operator, first-hand, 2026-11-23, task RT1) approves ROU-001 to ROU-016 and decides OD-ROU7 to OD-ROU9; OD-ROU9 is against the recommendation (the audit entry keeps the command text, redacted). OD-ROU10 is open (a written LOG-007 exception). This ruling does not lift RT7: no routed start ships before that review passes. USE and JOB requirements are not approved. RT0 and RT2 may start; RT2 needs CON-001 for a contract change; RT3 waits for RT2 (W3 is built in `dev`, 2026-12-10).

### 4.8 The other extensions

- Tier: 3b
- Category: See, Remember, Reach
- Work: The active extensions in XP-005 and the [package checks](../plans/extensions-plan.md#55-package-delivery-checks). [Section 5.6](../plans/extensions-plan.md#56-module-delivery) adds twelve optional workflows, starting with Trips, Belongings and Gatherings (R-841). XP-11 is retired (R-840).
- Work items: [XP-01](../work-items/extensions/XP-01.md), [XP-04](../work-items/extensions/XP-04.md) to [XP-10](../work-items/extensions/XP-10.md), [XP-12](../work-items/extensions/XP-12.md) to [XP-14](../work-items/extensions/XP-14.md), [E0-3](../work-items/engine/E0-3.md), [SEAMS](../work-items/extensions/SEAMS.md). Decisions [OD-E4](../work-items/decisions/OD-E4.md), [OD-E10](../work-items/decisions/OD-E10.md), [OD-E3](../work-items/decisions/OD-E3.md)
- State: Planned. One part is built: the shared redaction crate, tasks T1 and T2 of E0-3 (R-166, 2026-11-18, commit `f03429d1`); their rows in [extensions-plan.md](../plans/extensions-plan.md) Section 5.1 hold the state. The collector of E0-3 (T3, T4) and the other extensions stay later.

### 4.9 Hosted applications

- Tier: 3c
- Category: Use
- Work: Hosted applications
- Work items: none. The tasks are in [hosted-applications-plan.md](../plans/hosted-applications-plan.md). HOST-053 (a first-party ARTEX recipe) has its direction (R-433); OD-HOST-59 to OD-HOST-64 are decided; the requirement is not approved as a whole; task H43 is named.
- State: Plan, in progress (R-149, 2026-11-18). Stage 1 (see the containers of a machine) is built: tasks H1 to H3. It waits for the check HT-032 on a real machine (task H4). Stage 2 (control, install, the catalogue) is in progress: task W1 of row 4.7 is Done (R-209), and tasks H5 and H6 are built in `dev`. The tier is not changed.

### 4.10 Standby copies of the coordinator database

- Tier: 3
- Category: Foundation
- Work: Standby copies of the coordinator database (FND-001 to FND-005, FND-007 to FND-012)
- Work items: No work item yet
- State: Parked until after the hosted launch (R-161, operator, 2026-11-18: "B: park both"). No requirement of the standbys is approved. Its direction is decided (OD-W9). FND-006 is row 4.2. FND-007 is not part of the parking: it is approved for the application on a computer (R-157), and task F2 is built and waits for HT-030.

### 4.11 Bulk data on the operator's machines

- Tier: 3
- Category: Foundation
- Work: Bulk data in encrypted pieces on the person's own machines, as one of the places of the hosted offering
- Work items: No work item yet. It changes the file store of [E0-5](../work-items/engine/E0-5.md)
- State: Unparked for the hosted launch (R-676, OD-OFR12 of hosted-offering.md, operator, 2026-12-03: "B: unpark it now"); R-161 had parked it on 2026-11-18. Version 2 of the proposal (2026-12-03) fits it to the hosted offering. Its direction is decided (OD-W9). OD-STO1 to OD-STO11 are decided, and R-675 (2026-12-03) approves STO-001 to STO-015 as changed. The plan exists in `plans/` with task rows BDP1 to BDP8, and no task is started (PLN-018); a task that rests on a rule of hosted-offering.md waits for that rule. E0-5 builds the file store in a folder of the hub and does not wait for it (R-145).

### 4.12 Level 2: one model across machines

- Tier: 4
- Category: Use
- Work: Level 2: one model across machines (C4 to C6)
- Work items: [C4](../work-items/compute/C4.md), [C5](../work-items/compute/C5.md), [C6](../work-items/compute/C6.md). Decisions [OD-C3](../work-items/decisions/OD-C3.md), [OD-C4](../work-items/decisions/OD-C4.md)
- State: Parked. Start only after Level 1 is in daily use (CMP-004, PH-C-001).

### 4.13 A hash chain for the audit log

- Tier: 4
- Category: Foundation
- Work: A hash chain for the audit log, so that a change to an old entry shows
- Work items: [GH-2](../work-items/device-manager/GH-2.md)
- State: The operator made the work item smaller on 2026-11-12: only its phase L0 stays. Its phases L1 to L5 are withdrawn (OD-W9). The operator asked for the build of L0 on 2026-11-17 (R-138). The operator approved the requirements LOG-021 to LOG-028 (design specification Section 3.8.2) the same day.

### 4.14 Mobile clients and site operations

- Tier: 4
- Category: Foundation, Reach
- Work: iOS client and Android client. Site operations and traffic data
- Work items: Design specification Section 9. [GH-55](../work-items/device-manager/GH-55.md). [mobile-plan.md](../plans/mobile-plan.md)
- State: In progress for the mobile clients ([mobile-plan.md](../plans/mobile-plan.md) Section 5 holds each task). Planned for site operations. [GH-55](../work-items/device-manager/GH-55.md) puts site operations after the extension foundations and compute. The mobile clients start now, beside tier 0 (operator, 2026-11-16, OD-M2 of the mobile plan).

### 4.15 Deferred items and ideas

- Tier: —
- Category: All
- Work: Deferred items and ideas from other products
- Work items: [deferred.md](../deferred.md)
- State: Recorded, not planned

### 4.19 The watchdog

- Tier: 3, after jobs (R-162)
- Category: See, Use
- Work: The watchdog: `anima-daemon` restarts the programs that the operator marked, and reports each restart (WDG-001 to WDG-041)
- Work items: No work item yet. The tasks are in "Tasks" of [watchdog.md](../proposals/watchdog.md)
- State: Approved (R-744, operator, 2026-12-04: "A for WDG"): WDG-001 to WDG-041, the exception of MET-002 and the change of K8, and the tasks G1 to G8; G1 goes on, and G2 to G8 start after jobs. Before: direction decided (R-162, operator, 2026-11-18: "A: approve, tier 3"); the decisions OD-WDG-1 to OD-WDG-13 take the recommendations of the proposal. R-160 is the ruling for OD-W10. It needs a change to K8; its second stage needs the work route (group W).

### 4.20 The terminal screen

- Tier: 3, after R8a to R8d of row 4.6 (R-151). The operator decided the direction in R-168 (first-hand, 2026-11-18). Anima Product Ideas had relayed the first answers.
- Category: See, Reach
- Work: `anima tui`, a read-only full-screen view of the hub in a terminal (devices with live status, events, sessions) that hands the terminal to `anima ssh` (TUI-001 to TUI-083)
- Work items: No work item yet. The tasks TU1 to TU10 are in [cli-mcp-plan.md](../plans/cli-mcp-plan.md) Section 11.8
- State: Approved (R-739, operator, 2026-12-04: "A for the approval"): TUI-001 to TUI-083, and the tasks TU2 to TU10, which start when R8d is Done. Before that: Direction decided (R-168, operator, 2026-11-18: "OD-TUI1: yes, I confirm."). OD-TUI1 to OD-TUI5 and OD-TUI8 are decided. Task TU1 (a measurement, a record only) may run before R8d (OD-TUI8); TU2 to TU10 wait for R8d. TU1 is done (`5dbacd3be`). OD-TUI6 is decided (R-740, operator, 2026-12-04: "A for OD-TUI6"). OD-TUI7 is decided (R-741, operator, 2026-12-04: "A for OD-TUI7"): at most 2,000,000 bytes of growth of the stripped file. Windows is out of scope. The design specification Section 2 and Section 6.10 are changed.

### 4.21 Agent tools as extensions

- Tier: 3, after row 4.7 (the work route, which the install needs) (R-196, OD-AXT11: "yes, tier 3 after 4.7; AX0 to AX2 may run earlier."). Tasks AX0 to AX2 are documents and may run earlier than the tier; AX2 still waits for AX1.
- Category: Reach, Use
- Work: a host that opens tools of other vendors, which run on the operator's machines, in a pane of the client (AXT-001 to AXT-045). R-766 (2026-12-08, first-hand) takes Hermes Agent out as the first tool: it may come back later only as an extension, and the first catalogue holds no tool until a ruling names one. R-389 (2026-11-23, relayed) took Herdr and T3 Code out: Code (row 4.24) replaces both. Hermes Agent is the assistant for tasks that are not coding, and it can hand a coding task over to Code (AXT-089, not designed; OD-AXT35 decided by R-718: the operator starts the thread with one click). The goal (operator, first-hand, 2026-11-18): support the open-source projects and gain their users
- Work items: No work item yet. The tasks AX0 to AX64 are in (AX51 to AX64: a remote file drop with a rewritten path, Section 6.12, direction decided by R-435, OD-AXT37 to OD-AXT43 decided, OD-AXT44 and OD-AXT45 decided (R-695, R-696); AX49 and AX50: the hand-over from Hermes Agent to Code, Section 6.11; AX39 to AX48: the preview of a dev server and the forward of its port, Section 6.10, direction decided by R-281, OD-AXT32 to OD-AXT34 decided (R-729: the SSH channel; R-730: any loopback port except the ports of Anima.ing; R-728: the real origin)) [agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md) Section 10
- State: Direction decided (R-196, operator, 2026-11-18, first-hand). OD-AXT1 to OD-AXT18 are decided: the native agent panes (AIS-009 to AIS-017) and the native bot runtime are withdrawn, and the host may start before the 15 extensions with manifests of Anima.ing only (EXT-009). AXT-001 to AXT-045 are approved (R-703, operator, 2026-12-04: "A for AX1"), after the run of Hermes Agent in AX0 (R-721). The form of the Hermes install is decided (R-719, operator, 2026-12-04: "A for the install"): the script of the vendor in two fixed steps, with a check that stops the install before a call to `sudo` (AXT-023). AX2 (documents only) may start now; AX3 to AX16 wait for row 4.7. R-243 (2026-11-19, first-hand) adds the view of all agents on all devices (AXT-046 to AXT-053, tasks AX17 to AX19; not approved; R-244: a tab beside PNL-002, an alert through the needs-you inbox) and keeps Herdr hosted as it is. R-389 (2026-11-23, relayed; a reading of the orchestrating session) amends R-196 and R-243: Herdr and T3 Code are not hosted, and the catalogue of the first version holds Hermes Agent only. What a Hermes Agent entry needs is in Section 6.5.2 of the proposal; no entry is made, and nothing is approved by that ruling.
- Shared project folder (R-280, operator, first-hand, 2026-11-20: OD-AXT22 to OD-AXT24 decided): a directory that the hub syncs with Syncthing, revision-checked writes, folder tokens, search on the hub copy and MCP file tools, with MCP over HTTP for the hosted hub only (Section 6.9, AXT-054 to AXT-078, tasks AX20 to AX38). Wave 1 approved, wave 2 not approved. OD-AXT25 is decided (R-713, 2026-12-04: the folder is the one exception to "No MCP tool returns file content"). OD-AXT26 is decided (R-715, 2026-12-04: folder tokens follow JOB-010 and MCP-004). OD-AXT27 is decided (R-710, 2026-12-04: file links only through the gateway or the relay, no public link). OD-AXT28 is decided (R-711, 2026-12-04: MCP-008 covers file content, limits 64,000 and 500 characters). OD-AXT29 is decided (R-736, 2026-12-04: Syncthing, hosted as it is). OD-AXT30 is decided (R-714, 2026-12-04: the copy of record is on the hub). AXT-054 to AXT-072 (wave 1) are approved (R-712, 2026-12-04: "A for AX21"); the hosted limits of AXT-054 are set in the private hosted plan. Operator: the approval of wave 2 (AXT-073 to AXT-078) after the review AX31.
- Remote file drop (R-435, operator, first-hand, 2026-11-22, 11:40 PM PT: OD-AXT37 to OD-AXT43 decided): a local file dropped onto a remote SSH session or a Code thread is uploaded to a dedicated inbox on that machine, and the path the agent sees is rewritten. `anima cp` is in the first version (OD-AXT39, against the recommendation). An agent with a grant may start a transfer after a security review (OD-AXT42, against the recommendation; narrow exception to MCP-006; INT-003 is not lifted; OD-AXT44 decided by R-695: upload into the inbox of one named device only; OD-AXT45 decided by R-696: 100 MiB a file, 500 MiB a grant each day). RA-038 is built for every SFTP upload. It extends the files tunnel of RA-032, which is already built, and sits beside Section 6.10 (R-281). Section 6.12, AXT-090 to AXT-102, tasks AX51 to AX64. AXT-090 to AXT-102 are approved for the operator (R-708, 2026-12-04: "A for AX52"); OD-AXT44 and OD-AXT45 are decided (R-695, R-696). Operator: the agent exception of AXT-096, after the conditions of AX63.
- Beside it (R-263, 2026-11-20, relayed twice): the agent layer of Anima, [agent-layer.md](../proposals/agent-layer.md). Direction decided; AGL-001 to AGL-034 are not approved; no code before the approval and before the launch path. It uses AXT-046 to AXT-053 and names three texts of them that a ruling must change. Operator: OD-AGL1 to OD-AGL20, which hold the ten findings of its security read that need him

### 4.24 Agent threads

- Tier: 1 for stage 1 (R-286) and for the iOS and Android Code launch (R-429). The launch needs stages 2, 3 and 6 of the agent threads plan. Stage 3 needs W3 part 2 and the W4 `agent_thread` path of row 4.7. Before W7 it runs only on devices the operator owns alone (R-292, R-186).
- Category: Use, See
- Work: the behaviour of T3 Code built in Anima: a list of the threads of Claude Code and Codex beside one thread with its prompts, replies, tool calls, approvals, plans and diffs; first read from the session files of this computer, then driven through a thread runner of `anima-daemon`, then on the other machines through the hub, then worktrees, checkpoints and pull requests (THR-001 to THR-141). Proposed, not approved (Section 4.15 of that document, OD-THR69 to OD-THR74): a persistent attachable session layer on the holder, so a program outlives the window and the same operator can reattach (THR-150 to THR-164).
- Work items: No work item yet. The tasks TH0 to TH119 and TC1 to TC12, and TH120 to TH130 (attachable sessions, Section 6.10, not approved), and TH131 to TH150 (agent device leasing, Section 6.11; R-439 decides OD-THR75 to OD-THR82; TH131 Done; OD-THR83 decided (R-724, a key permission `DEVICE_LEASE`); OD-THR84 decided (R-727, no factory reset); OD-THR85 decided (R-722, a longest age of 4 hours); OD-THR86 decided (R-723, later and optional)), are in [agent-threads.md](../proposals/agent-threads.md) Section 6
- State: Desktop Code is in `dev`. The shared hub work starts with TH20 and TH30. R-353 requires a separate security review of the code for remote starts and phone commands before merge, with no open High findings. R-432 (first-hand) decides OD-THR69 to OD-THR74 of the attachable session layer; the requirements are not approved as a whole; TH120 is the record of that ruling; no task of TH121 to TH130 may start before a ruling names it.
- Bots of Code (Section 4.22, THR-261 to THR-285) take the place of the named assistants on Hermes Agent of row 4.25 (R-766, OD-THR128). The sessions of all computers are Section 4.23 (THR-286 to THR-289). Both are approved as changed, and tasks TH188 to TH204 are named (R-767).
- Beside it: row 4.21 (Hermes Agent may come back later only as an extension, R-766; the hand-over AXT-089 waits with it; Herdr and the T3 Code entry are withdrawn by R-389, because Code replaces them; the list of agents AXT-046 to AXT-053 and the thread list must be one list) and [agent-layer.md](../proposals/agent-layer.md) (the hooks and the alert).

### 4.25 Agents

- Tier: none. Withdrawn (R-766, 2026-12-08, first-hand: "Get rid of Hermes we have bots it can be an extenstion later"). Bots of Code of row 4.24 take its place.
- Category: Use, Reach
- Work: several named assistants, each one a Hermes Agent instance on a device of the operator, each with routines, a budget, a stop and a chat in Anima (HAG-001 to HAG-042, tasks HG0 to HG16). Code ([agent-threads.md](../proposals/agent-threads.md), row 4.24) is the coding side; this row is "for everything".
- State: Withdrawn (R-766). R-682 (operator, 2026-11-20, first-hand, relayed) gave the direction. The proposal stays as a record.

### 4.23 The observability suite

- Tier: 3 (R-246, OD-OBS5: "OD-OBS5: new row 4.23 at tier 3."). It is not under row 4.8. R-144 still holds it until the acceptance run WP-53 (OD-OBS13: "OD-OBS13: yes, R-144 holds these extensions until WP-53."). In the order of XP-005 it comes right after XP-02 (OD-OBS12).
- Category: See, Reach
- Work: four extensions, off by default, built together (OD-OBS3): status pages served on one public path of the hub, error tracking and product analytics on a self-hosted PostHog that the hub places on a machine with room or a VM, and short links. Uptime checks stay in the design specification.
- Work items: No work item yet. The tasks OB0 to OB19 are in [extensions-plan.md](../plans/extensions-plan.md) Section 4.17.9
- State: Direction decided (R-246, operator, 2026-11-19, first-hand). OD-OBS1 to OD-OBS14 are decided (OD-OBS9 withdrawn); R-242 (2026-11-19, first-hand) decides OD-OBS7 and OD-OBS15 to OD-OBS20: Dub for short links, automatic image updates, OD-E6 reversed when the extension works. OD-OBS21 to OD-OBS23 are decided (R-248, R-249, R-250). OD-OBS24 is decided (R-709, operator, 2026-12-04: "A for OD-OBS24"): Dub with local parts only, and Shlink in its place if OB0 fails. OD-OBS25 is decided in part (R-249). OBS-001 to OBS-066 are approved (R-725, operator, 2026-12-04: "A for the approval"); R-144 holds the tasks until WP-53 (OD-OBS13).

### 4.27 Voice control of the computers of a person

- Tier: 3 (R-NEW-voicerow, OD-VOC1)
- Category: Use
- Work: the person holds a key and says one short request, and Anima does it on that computer or on another Mac or Linux machine of the person, with models that run on these devices; the person can also speak on a phone (VOC-001 to VOC-042)
- Work items: No work item yet. The tasks VC1 to VC8 are in [voice-control.md](../proposals/voice-control.md) Section 8
- State: Draft. The row (R-NEW-voicerow) and the devices of the first version (R-NEW-voicemachines) the direct route between them (R-NEW-voicedirect), the microphone for one helper program (R-NEW-voicemicrophone) and the place of the models (R-NEW-voicemodels) are decided. OD-VOC5 is open, the requirements are not approved, and no ruling names a task.

### Notes on the order

Notes:

- Tiers 2a and 2b do not depend on each other. They can run at the same time.
- Each extension needs the engine (PH-E-000). The extensions are independent workflows (XP-004).
- The rows 4.16, 4.17 and 4.18 are tier 1 (operator, 2026-11-16). They come before the engine, the model service and the extensions. Their numbers follow 4.15 because a published number does not change.
- Row 4.19 is tier 3, after jobs (R-162). It keeps its number.
- Row 4.20 is tier 3, after R8a to R8d of row 4.6. It is a new row, so it follows 4.19. The operator chose a row of its own for the terminal screen (R-168). It is not a category: the command line and the MCP server stay a way to use each category.
- Row 4.21 is tier 3, after row 4.7 (R-196, OD-AXT11). It is a new row, so it follows 4.20. The operator confirmed a row of its own first-hand (R-196, OD-AXT1).
- Row 4.25 is withdrawn (R-766); before that it was tier 3, beside row 4.21 (proposed, OD-HAG1). Its number follows 4.24 because it is a new row; it was 4.24 before the branch met `dev`, where row 4.24 is agent threads.
- Row 4.22 is tier 1, after row 4.3 (R-207, OD-UD4). Its number follows 4.21 because it is a new row; a published number does not change.
- Row 4.23 is tier 3 (R-246, OD-OBS5). It is a new row, so it follows 4.22. R-144 holds it until WP-53 (OD-OBS13).
- Row 4.27 is tier 3 (R-NEW-voicerow). It is a new row, so it follows 4.26.
- The states in this table were read on 2026-11-12, except where a row gives a later date. The rows of tier 0, tier 2a and Projects in tier 3a were compared with the commits on `main` on 2026-11-16. Version 2.2 compared the rows 4.1, 4.4, 4.6, 4.7, 4.9, 4.14, 4.17, 4.18, 4.20, 4.22 and 4.23 with `dev` on 2026-12-10.
- Proxmox VE is withdrawn (R-109). Session recording is deferred (R-113). This plan does not include them.

## 6. Not planned

Do not build these.

| Item | Reason |
| --- | --- |
| Kubernetes, with each machine as a node | It needs servers that are the same and always on. A Mac cannot be a full node. |
| A new coordinator without the operator's confirmation | Two sites that lose the VPN link can each elect one. Anima selects the copy; the operator confirms (ETH-004, FND-005). |
| A live database that is split across machines, or that more than one machine can write | Each query then needs more than one machine. The database is small (DB-009). Bulk data is spread as encrypted pieces (STO-001). |
| Automatic moves of applications that keep data | HOST-006 applies. |
| Preview deployments for hosted applications; a build from source for them now | HOST-009 as R-213 replaced it: no preview deployments. A build from source is later (R-214). A reverse proxy is planned for stage 3 (HOST-037). |

Level 2 of the compute plan is not in this table. It stays in the compute plan and it is parked (tier 4).
