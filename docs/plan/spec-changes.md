# Changes that the work plan needs in other documents

Part of the work plan: [work-plan.md](../work-plan.md) is the entry point, and its Section 8 is this document. A reference to "work plan Section 8" in a different document means this document.

| Item | Value |
| --- | --- |
| Document | Each change to a different document that the work plan needs, and if it is made |
| Version | 2.0 |
| Date | 2026-11-16 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Approved text of the work plan, version 1.3. Version 2.0 only moved the text to this document (operator, 2026-11-16). |

## 8. Changes that this plan needs in other documents

Each row gives the state of one change. A row that says "Not made" needs the approval of the operator (operator checkpoint 3).

| Document | Change |
| --- | --- |
| Design specification 1.1 | Add the purpose line and the three resource types of Section 1. [SPEC](../work-items/extensions/SPEC.md) and [SPEC-C](../work-items/compute/SPEC-C.md) already change this section. |
| Design specification 4.2 and OD-9 | Call the Hostinger VPS the reference setup (ETH-002). |
| Design specification 9 | PLAN-RETIRE-PHASES replaces the delivery phases with the priority order and domain owners. |
| Extensions plan 4.2 and 9 | Add Cloudflare after verification ([new-sources.md](../proposals/new-sources.md)). |
| Extensions plan 4 and 9 | Add Spotify and Screen Time after verification ([new-sources.md](../proposals/new-sources.md)). |
| Extensions plan PRJ-010 and Section 4.4 | Permit an action on a rented service through its CLI tool with `anima run` (OD-W1). |
| Extensions plan 1.1 and EXT-000, design specification 1.4 | Anima is no longer for one person only (OD-W2). The operator approved the new wording of Section 1.1 on 2026-11-13: three layers (foundation, extensions, community extensions later), one operator for each hub. The wording is in Section 1.1 of the extensions plan. |
| Extensions plan FIL-001 | Keep files on the operator's machines, not in a volume on the hub ([bulk-data-placement-plan.md](../plans/bulk-data-placement-plan.md)). |
| Compute plan CMP-002 and OD-C8 | A machine with the daemon takes work by default (OD-W10). [OD-C8](../work-items/decisions/OD-C8.md) has the old recommendation. Made in the compute plan (2026-11-18): R-165 decided OD-C8, and CMP-002 names the one switch "takes work" (R-160). |
| Compute plan 3.3, 12.1 and 13 | Agree with R-084 and with the new scope of [C1](../work-items/compute/C1.md) and [C2](../work-items/compute/C2.md) ([SPEC-C](../work-items/compute/SPEC-C.md)). Make C7 the second job type of [jobs.md](../proposals/jobs.md), after the build (OD-W12). Version 0.3 of the compute plan (2026-11-18) made the first sentence true for Sections 3.3, 12.1 and 13; R-165 approved Level 1. The change for C7 is not made. |
| Extensions plan PRJ-001 and Section 4.2 | Import each repository; the operator leaves some out (OD-W11). PRJ-001 says that the operator accepts each project. OD-W11 is the ruling; PRJ-001 takes the new wording. |
| [jobs.md](../proposals/jobs.md) JOB-001, JOB-004, USE-001 | Changed on 2026-11-13 (OD-W12): a job is a container job or a native job on a Mac, and the build is the first job type. |
| Design specification BLD-001 to BLD-082 | The builder takes a project as a parameter; the release of Anima becomes one project (OD-W11). |
| Design specification Section 3.10 and BLD-029 | A machine can be a runner of GitHub Actions (OD-W13). The text "no GitHub runner" must change. |
| Design specification BLD-028, BLD-040 and Section 3.11 | Add Go to the tool list. The clone address has the new repository name. One name for the macOS application (OD-W19). Tasks R1, R3 and R5 of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md). |
| Extensions plan PRJ-019, OD-E14 and `contracts/extensions/sources.md` | The App needs the events `push` and `workflow_job` (PRO-042). The runner functions join the GitHub functions (PRO-049). The contract says 22 write permissions and the manifest has 23. |
| [cli-mcp-plan.md](../plans/cli-mcp-plan.md) Sections 6 and 7 | Not made: the `build` and `runner` commands and tools (PRO-053). Make them with the build. |
| `AGENTS.md`, [cli-mcp-plan.md](../plans/cli-mcp-plan.md) | Done on the branch `claude/anima-cli`: the command-line-first rule (CMD-030). |
| Design specification 6.10, 7, 9 and 13 | Done (operator, 2026-11-13): the command line and the MCP server are part of the specification. SET-004 names the "MCP" section. |
| Design specification 3.8.1 | Done as text (operator, 2026-11-13): the actor kinds User, Agent and Hub (LOG-012 to LOG-020). Built, except the audit list of the client (commit `17357ccd`; [cli-mcp-plan.md](../plans/cli-mcp-plan.md) holds the state). |
| `contracts/schema.graphql` (K1), `contracts/database.md` (K2), `contracts/conventions.md` (K7) | Made: the additions for the actor kinds are in K1 (`enum ActorKind`), K2 and K7 (commit `17357ccd`). The ruling number that OD-15 of the design specification asks for is not recorded. |
| Design specification 3.11 | Done as text (operator, 2026-11-13): installation from the disk image or the AppImage, with the `anima` program inside (INS-001 to INS-009). INS-002 to INS-007 are built (merge `a6ba6b19`); the check of OD-16 to OD-18 on a real release is open (the release record in [releases.md](../procedures/releases.md)). Added (operator, 2026-11-18, R-151, relayed): the command line alone by Homebrew and Cargo (INS-008 changed; INS-010 to INS-013; OD-23 to OD-26), as text; not built (tasks R8a to R8d). |
| Design specification 3.12 and 11 | Done as text (operator, 2026-11-13): the marketing website (SITE-001 to SITE-012). Not built. The operator must decide OD-20, OD-21 and OD-22 of the design specification. OD-22 is decided (R-676, 2026-12-03). |
| [cli-mcp-plan.md](../plans/cli-mcp-plan.md) Sections 6 and 7 | Made (commit `17357ccd`): `anima key create` takes "made for"; `anima audit list` has the actor column and `--actor`; `anima mcp` sends the agent declaration (LOG-015, LOG-016, LOG-020). [cli-mcp-plan.md](../plans/cli-mcp-plan.md) holds the state. |
| Design specification MET-002 and ruling R-115 | The exception of ROL-015 is made: MET-002 lets a second unit of the daemon replace its program files (ROL-015 to ROL-017). The restart of a watched program (WDG-026) is approved (R-NEW-watchdog, 2026-12-04) and not made: the text changes in the commit of task G4 of [watchdog.md](../proposals/watchdog.md). |
| `contracts/daemon-push.md` (K8) | Not made, and it needs a programme ruling (CON-001): the daemon reports its restarts (WDG-031); the hub tells a daemon a version and gives it the files (ROL-008, ROL-009). Made: the daemon reports its version (ROL-051, R-122). |
| Design specification Sections 3.9, 3.10, 6.4, 6.9 and 7 | Not made, and only after approval: a release has the daemon, the hub and a release record (ROL-001 to ROL-005); the check type `watch` (WDG-035); the new calls in the list of INT-003 (OD-WDG-9, OD-ROL-9); the group "Hub and machines" in the Updates section (SET-006). |
| Design specification 3.12 (SITE-005 and the built state), [cli-mcp-plan.md](../plans/cli-mcp-plan.md) Sections 6 and 7, `AGENTS.md` | Not made. R-207 decides the direction: the install steps of SITE-005 move to the install page of docs.anima.ing, and `www.anima.ing` links to it (OD-UD13); Section 3.12 owns the marketing website only (OD-UD5). Made in task UD17 of [user-documentation.md](../proposals/user-documentation.md), after the approval (task UD20). Also at approval: a pointer row for `anima docs` and the tool set "docs" (UDOC-034 to UDOC-037); two review rules in `AGENTS.md` (UDOC-043). Section 3.12 also says "built and not deployed", which is old: `www.anima.ing` answers (2026-11-19). |

## Delivery planning cleanup

Serves priority row 4.1. The operator approved this task on 2026-12-03:
"okay lets remove them and the phases from the plan".

| Task | Work and acceptance | State |
| --- | --- | --- |
| PLAN-RETIRE-PHASES | Replace the historical delivery phases with the current priority order and domain owners, without removing requirements or acceptance checks. Replace the Phase 2 baseline ref with the target dev revision for CQ-011, retain a historical tag, and remove the obsolete local baseline branch after verification. | Done: implementation `2f5e95d3b` (CQ-011); 90 focused tests and all five quality gates passed. The historical tag `phase-2` is published and the local branch is removed. Integration still requires the normal CI and merge train. |

Validation, 2026-12-03: lint, type checks and the 294 quality-package tests passed.
The local fast gate could not pass the deployment suite: the available PostgreSQL 17 build has no XML support.
The backup and restore tests failed for that reason; the run was stopped after those failures. CI remains required.

## Contract documentation reconciliation

Serves priority rows 4.17 (daemon installation) and 4.24 (agent threads).

| Task | Work and acceptance | State |
| --- | --- | --- |
| CONTRACT-DOCS | Reconcile K8 daemon-link installation and managed Code provider sign-in with the implementation under CON-001. Keep HT-188 open. | Done: `e6866d1c1` and `fce3b6b51`. Independent review and the documents gate passed. HT-188 remains open. |
