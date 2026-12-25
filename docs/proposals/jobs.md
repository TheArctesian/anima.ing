---
kind: Proposal, with a task table
state: Direction decided
evidence: Version 9 (2026-12-25): R-NEW-machinefit decides the direction of ROU-017 (the machine must fit the work: its system, its tools, its GPU) and adds the task RT9; the details are not approved. Version 8 (2026-12-07): R-754 records the direction of lending a machine while it is idle (section "Lending a machine while it is idle"; LND-001 to LND-014, OD-LND1 to OD-LND7, tasks IB0 to IB14). The words are Stephen's first-hand picks in the Anima Product Ideas chat, relayed to the planner on 2026-12-07. It approves no requirement and no task; OD-LND1 to OD-LND7 stay open. Version 7 (2026-12-02): R-579 (OD-JOB1) approves JOB-028 to JOB-034 as changed, as rules of each job type; JOB-029 and JOB-031 are conditions on functions that are not approved; JOB-030 amends ROU-007 and OD-ROU8 for jobs. Version 5 (2026-11-23): R-440 (operator, first-hand on the planning question card t53s701, "Routing approval (RT1)") approves ROU-001 to ROU-016 (task RT1 Done) and decides OD-ROU7 to OD-ROU9. OD-ROU9 is against the recommendation: the audit entry keeps the command text, stored only after known secret patterns and environment values are redacted. OD-ROU10 is open (whether LOG-007 gets a written exception for that text). This ruling does not lift RT7: no routed start ships before that review passes. USE-001 to USE-009 and JOB-001 to JOB-027 are not approved. Version 4 (2026-11-19): R-243 (operator, first-hand, 16:41 to 16:50 PT) adds automatic routing of work to the right machine for all work (ROU-001 to ROU-014, not approved; tasks RT0 to RT8) and changes JOB-015 and MCP-006. Direction decided (OD-W10; R-160, 2026-11-18, confirms it also for a hosted hub and replaces the "command channel" item of R-115). No requirement is approved. Version 2 (2026-11-16) adds JOB-011. Its tasks W1 to W6 are in the task table of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md).
---

# Proposal: jobs (work that the coordinator gives to a machine)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: the planning session of 2026-11-12. The operator agreed the form in a side chat: a job is
a container image, models run on the machine directly, jobs call the model service.
Version: 9. Date: 2026-12-25. Version 9 adds ROU-017 and the task RT9 (R-NEW-machinefit; the direction only). Version 8 adds the section "Lending a machine while it is idle" (LND-001 to LND-014, OD-LND1 to OD-LND7, tasks IB0 to IB14) and records its direction (R-754); nothing in it is approved. Version 7 records R-579 (OD-JOB1): JOB-028 to JOB-034 are approved as changed; JOB-029 and JOB-031 only as conditions on functions that are not approved; ROU-007 is amended for jobs. Version 6 adds JOB-028 to JOB-034 and OD-JOB1 from the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault); they are not approved. Version 5 (2026-11-23).
Status: the header of this document holds the state (PLN-020). History: Draft. The operator decided OD-W10 on 2026-11-12 (see "Decision").
The routing requirements ROU-001 to ROU-016 are approved (R-440, task RT1). JOB-028 to JOB-034 are approved as changed (R-579); the other USE and JOB requirements are not yet approved one by one. This ruling does not lift RT7. The decision of OD-W10 changes R-115. Version 2 adds
JOB-011, a proposal that follows OD-W13. Version 3 adds
JOB-012 to JOB-027, jobs that an AI agent starts.
Map: [work-plan.md](../work-plan.md), category Use, decisions OD-W5, OD-W6, OD-W10 and OD-W13.
Identifiers: USE-001 to USE-009, JOB-001 to JOB-034, ROU-001 to ROU-016, LND-001 to LND-014, OD-ROU1 to OD-ROU10, OD-JOB1, OD-LND1 to OD-LND7, tasks RT0 to RT8 and IB0 to IB14.

## Problem

The compute plan lets a machine answer model requests. It has one other type of work: C7,
fine-tuning ([C7](../work-items/compute/C7.md)). The operator also wants to run other work on the machines: a script, a batch,
an AI agent run. There is no common form for that work, so each type would get its own path to
the daemon.

[C1](../work-items/compute/C1.md) and [C2](../work-items/compute/C2.md) already say that some model work needs "asynchronous job, progress and
artifact/result contracts". This proposal must use the same contracts, not a second set.

## Rules for all work on machines

These rules apply to jobs, to AI agent runs ([agent-runs.md](agent-runs.md)) and to hosted
applications ([hosted-applications-plan.md](../plans/hosted-applications-plan.md)).

- **USE-001.** Models run on the machine directly. Jobs run in containers. The one exception is
  a native job on a Mac (JOB-004).
- **USE-002.** A job must use the model service for inference. Thus a job on a Linux machine can
  use a model on a Mac.
- **USE-003.** The coordinator decides where work runs. The placement must be a pure function, as
  in the compute plan (CMP-011).
- **USE-004.** A machine with `anima-daemon` takes work by default. The operator must be able to
  set this off for each machine, at the machine and in the client. A machine that is set off at
  the machine must stay off; the hub must not be able to set it on.
- **USE-008.** The install command and the Device page must say that the daemon takes work from
  the hub (MET-019, MET-024). A daemon that was installed before this function exists takes work
  after its update, with no confirmation (operator, 2026-11-12: "On after update"). The hub must
  write one event for each machine when this starts.
- **USE-009.** "Takes work" is the permission. When a machine takes work is the device policy of
  the compute plan (CAP-010 to CAP-013): mains power, quiet hours, an active operator.
- **USE-005.** The daemon must ask the coordinator for work. The daemon must not listen on a port
  (MET-020).
- **USE-006.** The daemon must accept only the work types in a fixed list. It must refuse all
  other work.
- **USE-007.** If a machine stops during a job, the coordinator gives the job to a different
  machine.

## Jobs

A job runs to its end on one machine. It is a container image, or it is a native job on a Mac
(OD-W12).

- **JOB-001.** A job is a container image, unless it is a native job (JOB-004).
- **JOB-002.** The operator can make the image from a folder of source code with Railpack.
  Nixpacks is in maintenance, so do not use it. Test Railpack on one project of the operator
  before this requirement is final (OD-W6).
- **JOB-003.** The operator can make the image from a Nix recipe (a flake).
- **JOB-004.** A native job runs on a Mac without a container. Use it only for work that needs
  macOS directly, for example a macOS or iOS build. It comes with the first job type, not in a
  later version, and it is not only a Nix recipe: Nix does not supply Xcode or the macOS SDK.
  PRO-022 to PRO-024 of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) give its limits: a
  build user, a new checkout that the machine deletes, and a setting on the Mac. (OD-W12,
  operator, 2026-11-13)
- **JOB-005.** One machine builds an image. The other machines pull it.
- **JOB-006.** Queued jobs come first. A function that answers a request in milliseconds comes
  later (JOB-009).
- **JOB-007.** The client must show each job with its machine, its state, its log and a stop
  control.
- **JOB-008.** The operator can make the image from a Dockerfile. No builder is the only way
  (OD-W6, operator, 2026-11-12: "leave the option to do both").
- **JOB-009.** A later function that answers a request must be a container that stays warm, not
  a WebAssembly runtime (OD-W5, operator, 2026-11-12).
- **JOB-010.** The CLI tool of a rented service can run as a job (OD-W1). The hub opens the
  secret of the project and gives it to the machine for that one job (VLT-007, OD-E12). The hub
  must record the release in the audit log, and the machine must delete the secret when the job
  ends. Thus a build that a push starts needs no client. (operator, 2026-11-13; the first text
  said that a client releases it.)

- **JOB-011.** Proposed, no ruling. The fixed list of USE-006 starts with two work types:
  `build` and `runner`. A `build` runs a recipe of Anima (PRO-032). A `runner` runs the runner
  program of GitHub for one job of a workflow (PRO-027, PRO-039; OD-W13, operator, 2026-11-16).
  The hub cannot name a command in a `runner` item. The workflow file of the repository names
  the steps. Thus a `runner` item must have the isolation of PRO-029.

The build of a project is the first job type (PRO-009, OD-W12). Fine-tuning (compute plan C7,
[C7](../work-items/compute/C7.md)) is the second. Its "done when" text in [C7](../work-items/compute/C7.md) stays. A `runner` is a work type and not a job
type: GitHub schedules it (PRO-047).

The tasks for the work route are W1 to W6 in "Tasks" of
[projects-and-builds-plan.md](../plans/projects-and-builds-plan.md). That table holds their state (PLN-006).

### Rules from the all-in-one sweep (2026-11-28; approved as changed by R-579)

From the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault; checked against `origin/dev` at `9491da4dd`). Ten of the twenty tools run work on many machines (the count of the sweep synthesis; not verified tool by tool). R-579 (OD-JOB1, 2026-12-02) approves these rules as changed. The first work types are built (`build`, `runner`, the container types and model work), and JOB-028, JOB-032 and JOB-033 restate K10 and bind each new job type. JOB-030 amends ROU-007 and OD-ROU8 for jobs only. JOB-034 extends the slices of AnimaOS to the computers that people use. JOB-029 and JOB-031 are conditions on functions that are not approved, not approval of them. One ruling of CON-001 covers the parts of K1 and K2: the due time, "Expired" and "Did nothing".

- **JOB-028.** Approved as changed (R-579, OD-JOB1). No item that did nothing ends as a
  success. The outcome `idle` of K10 ([work-route.md](../../contracts/work-route.md)) is shown as
  "Did nothing" in the client, in `anima` and in MCP. Each new job type names in its contract which
  of its ends is "Did nothing". A function that matches no machine (JOB-029, JOB-031) ends as "Did
  nothing", with the reason. Source: the lesson of issue 4289 of semaphoreui/semaphore, fixed in
  fd6562b by a temporary inventory file for each run
  (`services/tasks/local_executor_inventory.go:43-53`, MIT); there is no code to port.
- **JOB-029.** Approved as changed, as a condition only (R-579, OD-JOB1): it approves no
  function. If a function that starts the same work on several machines is approved (none is today:
  each item is for one machine, and routing picks one, ROU-001), the hub checks the whole set in one
  call before it makes any item: the parameters, the reach of the key (MCP-003, and MCP-044 as
  R-650 amends it), and the switch (USE-004) and the repository list (K10 Section 3) of
  each machine. One failure refuses all, and the answer names each machine and its reason. At most
  200 machines. The tier is `confirm` with the count (UI-033, R-565). Each machine gets
  its own item and its own result. The function ships only after the review of RT7 covers a prompt
  injection that makes an agent start work on many machines (ROU-014). Source:
  openrmm-project/openrmm@daf2740 `CHANGELOG.md:281-292` (AGPL-3.0-only, idea); the same rule as
  R-556.
- **JOB-030.** Approved as changed (R-579, OD-JOB1), as an amendment of ROU-007 and OD-ROU8
  (R-440) for jobs only. A queued job (`build`, `runner`, and each later job type) has a due time.
  The caller may set one of up to 24 hours; the default is 24 hours (ROU-007). At the due time the
  job ends as "Expired", with the reasons and one notification: for a job, this one word replaces
  the "refused" of ROU-007. A job that names or pins a machine shows on the page of that machine and
  in the list of what runs, with Cancel for the operator and the caller (OD-ROU8), through the hub
  API, `anima work cancel` and an MCP tool (CMD-030). Container items keep their 10 minutes (K10
  Section 7). Agent threads (K10 Section 6.5) and model work (K11) keep their own rules. The due
  time and the end "Expired" are a change of K1 and K2 under CON-001. Sources:
  amidaware/tacticalrmm-web@6f1351a `src/components/logs/PendingActions.vue:138-171` (the column
  Due; Tactical RMM License: idea only); fleetdm/fleet@99425786d
  `frontend/pages/hosts/details/cards/Activity/UpcomingActivityFeed/UpcomingActivityFeed.tsx:47-80`
  (pending work with Cancel; MIT).
- **JOB-031.** Approved as changed, as a condition only (R-579, OD-JOB1): it approves no
  schedule. If schedules of jobs are approved (none is today: K10 lists "A scheduled command in a
  container" as not proposed), the hub keeps each schedule. At each fire time it makes an item, at
  an offset that is fixed for each pair of machine and schedule and derived from their IDs. The due
  time of the item (JOB-030) is at most one interval. An item that no machine claimed by its due
  time ends as "Missed" and is not run later. The machine never starts work from its own clock: each
  item comes from a claim (K10 Sections 2 and 4; USE-003). Source: everwas/everwas@2b05785
  `docsite/src/content/docs/guides/schedules.md:11-48` (AGPL-3.0, idea); its firing on the clock of
  the device is not taken.
- **JOB-032.** Approved as changed (R-579, OD-JOB1). The daemon starts each pair of item
  and attempt at most once, across restarts. A second delivery of a pair that it holds or has
  finished gets the state that it has, and is not started again. Each new job type keeps this rule.
  Built: `crates/daemon/src/source_work/journal.rs:130-144`. Source: everwas/everwas@2b05785
  `agent/internal/jobs/consumer.go:134-161` (Apache-2.0 by `agent/LICENSE`: it may be ported with
  its notice; the rest of everwas is AGPL-3.0).
- **JOB-033.** Approved as changed (R-579, OD-JOB1). The parameters of each job type are a
  closed schema in the daemon program (K10 Section 6). Each member is a whole number with a range, a
  choice from a fixed list, a truth value, or a text with a fixed pattern and length. The hub
  applies the schema before it queues, and the daemon applies it again (`member_unknown`). No
  parameter reaches the job as a command, an argument, a path, an address, an image name or an
  environment variable that the caller chose (K10: an `Item` never holds one). There are no inputs
  that the operator defines. A secret is never a parameter: it is a purpose of K10 Section 8
  (JOB-010, VLT-007). Source: semaphoreui/semaphore@fd6562b `db/Template.go:109-130` (MIT), for the
  types and the check only; Semaphore delivers its inputs as arguments and environment variables
  (:125-129), which is not taken.
- **JOB-034.** Approved as changed (R-579, OD-JOB1). A job runs below the work of the
  person and below hosted applications. On Linux it runs in the slice of AnimaOS for preemptible
  work (`os/modules/resources.nix:13-22`): CPUWeight 10, IOWeight 10, the disk scheduling class
  idle, and an OOM score of 500 or more; a container job uses `--cgroup-parent` of that slice. On a
  computer that a person uses, the installer places the slice at the top level, beside `user.slice`.
  On a Mac, a native job (JOB-004) runs with the background policy of macOS, and a container job is
  bounded by the VM of Docker Desktop. The record of each job type gives its measured cost on one
  machine of each platform. Not verified: whether an install on a Linux desktop can make a top-level
  slice, and the background policy of macOS for a native job. Source: getumbrel/umbrel@1cd9cd6
  `packages/os/overlay/etc/systemd/system/umbrelbackground.slice:1-23` (PolyForm Noncommercial: idea
  only); the code of AnimaOS. A bet of the all-in-one sweep (umbrel-22).

| ID | Question | Recommendation |
| --- | --- | --- |
| OD-JOB1 | Do you approve JOB-028 to JOB-034 as rules of the first job types? | **Decided (R-579, operator, 2026-12-02: "D"):** as changed. JOB-028, JOB-032 and JOB-033 restate K10 and bind each new job type. JOB-030 amends ROU-007 and OD-ROU8 for jobs only. JOB-034 extends the slices of AnimaOS to the computers that people use. JOB-029 and JOB-031 are conditions on functions that are not approved, not approval of them. One ruling of CON-001 covers the parts of K1 and K2 (the due time, "Expired", "Did nothing"). The approval of JOB-001 to JOB-027 stays a separate question. The row said, 2026-11-28: Open. Recommendation: yes. Each is small, and each costs more after the first job type ships. |

## Jobs that an AI agent starts

Proposed on 2026-11-15. JOB-017 and JOB-018 are approved for build as the command
`anima snapshot` (operator, 2026-11-15: "lets build the two buildable ones now"; ruling number
to be assigned). The other requirements of JOB-012 to JOB-027 are not approved. The operator said: "if
the daemon can't access or can't put extra resources on this machine it can branch out to other
that is coding agent agnostic using all the resources it can get".

The operator develops on one computer, and that computer often has no free memory or processor
time. An AI agent on that computer, for example Claude Code or Codex, must be able to give a
build or a test to a different machine. It uses the `anima` command or the MCP server, so the
function does not depend on one AI agent program. The compute plan uses "offload" for the layers
of a model (its Section 5.2); this proposal does not use that word for jobs.

| Term | Meaning |
| --- | --- |
| Requirement set | The tools, the build target and the resources that a job needs |
| Scratch ref | A git ref under `refs/anima/wip/` that holds a snapshot of a working tree |
| Artifact | A file that a job makes and keeps, for example a binary or an application bundle |

### Placement from the tool inventory

- **JOB-012.** A job must state a requirement set: the tools with a minimum version, the build
  target, the minimum free memory and the minimum free disk.
- **JOB-013.** The placement must be a pure function of the requirement set, the capabilities
  (compute plan CAP-001 to CAP-031), the measurements and the device policy (USE-003, USE-009).
- **JOB-014.** When no machine fits, the job waits in the queue (ROU-007; R-244, OD-ROU4;
  R-259). The reply of the start must name each requirement that no machine meets now.
  Example: "No machine has the target `aarch64-unknown-linux-gnu`". A job that names a machine
  that does not fit is refused at once with the reasons (ROU-006). (Before R-259 this
  requirement said "refuse the job at once".)
- **JOB-015.** No command and no MCP tool takes a command line for a machine (USE-006, MCP-006). Exception (R-244, OD-ROU1; R-440 approves ROU-015 and ROU-016): a routed session or command line (ROU-015, ROU-016). The exception has no effect before RT7. The proposal [routed-command-lines.md](routed-command-lines.md) is withdrawn. A command that names its machine is not a job: `anima ssh DEVICE -- COMMAND` runs it as a session (RA-091, R-936).
  A caller names a job type from the fixed list and gives the parameters of that type. When the
  caller names no machine, routing picks it and starts the work with no question (ROU-001, R-243).
  Routing does not change this rule: it never adds a command line or a work type.
- **JOB-016.** The build of a project and the test of a project are the first two job types
  that a caller can start. The steps come from the configuration of the project (PRO-009), not
  from the caller.

### Automatic routing to the right machine (R-243)

The operator, first-hand (R-243, 2026-11-19): "And then also the MCP layer just automatically does the routing for you. Like if this machine is not the right machine to run it, then the other machine is the right machine to run it." (16:36 PT), then "Multiplexer Q1: ... send MCP machine routing to the jobs and agent-runs work on row 4.7." and "Multiplexer Q2: automatic for all work." The Planner had recommended that routing suggests a machine and asks first. These requirements are approved (R-440, task RT1). The security review RT7 still comes before any routed start ships (ROU-014, ROU-016). Placement stays one pure function (USE-003, JOB-013, CMP-011, PRO-051); routing is the use of that function for work that an AI agent or a person starts with no machine named.

- **ROU-001.** When a caller (the `anima` command, an MCP tool, or a run) starts work and names no machine, the hub must pick the machine with the placement function and start the work there, with no question to the operator. "Work" is a job of a type in the fixed list (USE-006, JOB-015), an agent run ([agent-runs.md](agent-runs.md)), and an agent task that BOT-069 starts in a Herdr pane (AXT-012, AXT-026; the Herdr pane is withdrawn by R-389, so read: in its `tmux` session). The container work types of [hosted-applications-stage-2.md](hosted-applications-stage-2.md) Section 4 are not routed: an application has one machine, the item names it, and R-234 limits what an API key or an MCP tool may ask for there; routing does not change R-226 to R-238. The placement of a managed stack (extensions-plan.md OBS-032) is a proposal of the hub that the operator confirms, not a routed start. "Work" also includes an interactive session and a command line on a device (R-244, OD-ROU1: "OD-ROU1: yes, automatic routing also opens sessions and command lines."; against the recommendation). ROU-015 and ROU-016 apply to them. R-258 (2026-11-19) says that an agent and an API key get them with no question, and what must come first; the mechanism, the texts that it changes and its security review are in [routed-command-lines.md](routed-command-lines.md).
- **ROU-002.** The right machine is the result of the placement function over: the requirement set (JOB-012: tools and versions from the inventory, CAP-023; the build target; free memory; free disk), the device policy (USE-004, USE-009), the state of the machine (online; no check of the machine Down), the work that runs on it now, and whether it holds the local copy of the repository. The queue is a pull queue: a machine asks, and the hub never opens a connection to a machine (K10 Section 2; R-259). Thus the free memory is a tie-break and not a choice over each machine: among the machines that fit and that ask within 20 seconds after the work came into the queue, the one with the most free memory gets it (R-244, OD-ROU2; R-259; task W3 part 3 of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md)). The function takes the time as a parameter (CQ-021).
- **ROU-003.** Routing never widens access. It picks only from the machines that the caller's token may use (MCP-003, INT-003), that take work (USE-004), and where the needed tool is installed and granted (AXT grants for each device). It never installs a tool (AXT-021), never sets "takes work" on, never moves a secret to a machine that the work could not get without routing (JOB-010, JOB-020), and never uses a machine that the operator excluded (ROU-006).
- **ROU-004.** The result of a routed start must name the machine and give the reason in one line, for example "studio: has cargo 1.83 and 22 GB free; laptop refused: 2 GB free". The caller sees it in the reply of the command or of the MCP tool. The text is data (MCP-008). With the pull queue the machine is known when a machine claims the work, not at the start: the reply of the start names the work and says that it waits, and the reason is on the work in the one list of what runs (PRO-052; R-259).
- **ROU-005.** Each routing decision must write one audit entry (LOG-005, LOG-012 to LOG-020): the actor kind and the caller, the work type, the requirement set, each candidate with the reason it was refused, the machine picked, and the time. It holds no secret and no prompt text (LOG-007). `anima routing log` and the MCP read tool `anima_routing_log` read these entries. The names stay a suggestion: R-259 puts the list of queued work and its reasons in the one list of task W6, not in a second list.
- **ROU-006.** Pins. The operator can pin a machine for a project, for an agent or for one start, and can exclude a machine from routing (it still takes work that names it). A caller can name a machine; then routing does not run. A pinned or named machine that does not fit is refused with the reasons (JOB-014); routing must not pick a different machine in its place (as RTR-014: a named node is never replaced silently). Both the operator and the caller can pin (R-244, OD-ROU3).
- **ROU-007.** When no machine fits, the work waits in the queue until a machine fits (R-244, OD-ROU4: "OD-ROU4: queue the work until a machine fits."; against the recommendation). The reply names each requirement that no machine meets now (JOB-014) and says that the work waits. Queued work is refused after 24 hours, with the reasons and one notification (R-440, OD-ROU7: "Queued work is refused after 24 hours, with the reasons and one notification."). Queued work shows in the list of what runs (PRO-052) with the state Queued, in `anima work list --queued` and in an MCP read, with Cancel for the operator and the caller that queued it (R-440, OD-ROU8: "Queued work shows in the list of what runs, in anima work list --queued and an MCP read, with Cancel for me and the caller."). For a job, R-579 (OD-JOB1, JOB-030) names this end "Expired", lets the caller set a due time of less than 24 hours, and shows a job that names or pins a machine on the page of that machine. A session or a command line does not wait in the queue: it is refused at once with the reasons.
- **ROU-008.** If a machine stops during routed work, USE-007 applies: the hub routes the work again, and that is a new decision with its own audit entry. A run that wrote to a scratch ref starts again from its last commit (AGN-011).
- **ROU-009.** The tools that start routed work follow the MCP states (MCP-002): with nothing saved they are `allow` (R-120) and route with no question; `ask` makes each start a question; `off` hides them. Routing never changes a state.
- **ROU-010.** A limit: at most 30 routed starts for each caller in each hour, and at most the free slots of the machines. (R-244, OD-ROU5.) Queued work counts at its start.
- **ROU-011.** The client shows the machine and the reason on each routed item of the list of what runs (PRO-052) and on the Agents page (AXT-051).
- **ROU-012.** The command line has `anima work start <type>` with the parameters of the type and an optional `--on <machine>`; MCP has the same as one change tool. [NEEDS CLARIFICATION: the names are a suggestion for the interface review.]
- **ROU-013.** A routed start from the Chat page follows ROU-009 and needs no click (CHAT-041, R-243; R-244, OD-ROU6). Each other tool of the Chat page that acts on a machine keeps the click.
- **ROU-015.** A routed session or command line is a session of the hub (design specification Section 6.3) with the access rules and the record of an SSH session. It opens on the machine that routing picked, as the user of the daemon, and never with more rights than a session that the operator opens. Each routed session writes one audit entry when it opens and one when it closes: the caller, the machine, the reason, the start, the end and the exit state; no output and no prompt (LOG-007). For a routed command line the entry also keeps the command text, after known secret patterns and environment values are redacted, at most 4 KiB (R-440, OD-ROU9: "Yes, the audit entry keeps the command text."; against the recommendation; the redaction is the safety control). This agrees with the recommendation of OD-RCL3 in [routed-command-lines.md](routed-command-lines.md) and with MCP-026 (R-120). LOG-007 has the written exception for that redacted text (OD-ROU10, R-936). [routed-command-lines.md](routed-command-lines.md), which proposed a different user and two mechanisms, is withdrawn (R-936).
- **ROU-016.** A routed session or command line must not ship before RT7 passes, and it has its own part of that review. It is not a pane: AXT-012 does not change, and only the operator opens a pane.
- **ROU-017.** Direction decided (R-NEW-machinefit); the details are proposed. The machine must fit the work before its free resources count.
  This holds for each routed start and for "any device" of Code (THR-291). The order is: a pin (ROU-006); then what the work must have; then the
  best machine for the kind of work; then the free memory and the load.

  | Work | Must have | Best |
  | --- | --- | --- |
  | An application for iOS or macOS | macOS with Xcode; for iOS, an installed simulator runtime | The free resources |
  | An application for Android | The Android SDK | A machine that has the emulator already |
  | Work that needs a GPU | A GPU that the tools of the work can use | The largest GPU memory |
  | Each other work | The system and the tools of its requirement set (JOB-012) | The free resources |

  The kind of work comes from the person or the caller, or else from the files of the repository (for example an Xcode project or a Gradle
  file). The reply says which rule decided (ROU-004). When no machine fits, ROU-007 applies. The hub installs nothing (ROU-003).
  Today the daemon reports the simulator runtimes, the emulator and the GPU (`crates/daemon-core/src/inventory/mobile.rs`,
  `crates/daemon-core/src/hardware.rs`), but the offer of a machine has none of them (`crates/hub/src/work/jobs/placement.rs`), and
  "any device" reads only the load (`crates/hub/src/fleet/agent_threads/any_device.rs`).
- **ROU-014.** No routed start ships before the security review RT7 passes with no open finding of severity high. The review covers: a prompt injection that makes an agent start work on many machines; the reach of a write key; a secret on a machine that routing picked; the limits of ROU-010; a session or a command line that routing opens (ROU-015, ROU-016); queued work that starts later than the caller expects.

#### Tasks of routing

One pull request for each task. They follow W3 (the queue and the placement function, PRO-051) and the agent runs. RT1 is Done (R-440, the commit of that ruling). RT0 and RT2 may start. RT2 writes the contract text as a proposal; the texts of K1 and K10 change only with their own acceptance (CON-001). RT3 waits for RT2 and for W3 (W3 is In progress, not Done). No later RT task starts before its Needs are met. This ruling does not lift RT7: no routed start ships before that review passes with no open finding of severity high (ROU-014, ROU-016). This ruling does not approve AX1, and it does not change AXT-012 (ROU-016). The JOB-015 and MCP-006 exception for a routed session or command line has no effect before RT7.

| Task | Wave | Content | Needs | State | Commits |
| --- | --- | --- | --- | --- | --- |
| RT0 | 0 | A record: the inputs of ROU-002 that exist (inventory CAP-023, free memory MET, checks) and a threat model of automatic starts for RT7 | — | Not started | — |
| RT1 | 1 | The operator approves ROU-001 to ROU-016 and decides OD-ROU7 to OD-ROU9 | The operator | Done (R-440, the commit of that ruling) | — |
| RT2 | 1 | Docs: the contract text for the routed start and the audit entry (K1 schema; K10 if the claim carries the reason) | RT1 | Not started | — |
| RT3 | 2 | Hub: routing over the placement function, the reasons, the audit entry (ROU-002 to ROU-005, ROU-007) | RT2; W3 | Not started | — |
| RT4 | 2 | Hub: pins and exclusions (ROU-006), the limit (ROU-010), failover (ROU-008) | RT3 | Not started | — |
| RT5 | 3 | `anima work start`, `anima routing log`; the MCP change tool and `anima_routing_log` (ROU-009, ROU-012) | RT3 | Not started | — |
| RT6 | 4 | Client: the machine and the reason on routed items (ROU-011, AXT-051); the pin settings; mockup `agent-routing` frame 2 compared | RT5; AX19 | Not started | — |
| RT7 | 5 | The security review of ROU-014; entries in `need-human-testing.md`. No routed start ships before it passes | RT3 to RT6 | Not started | — |
| RT8 | 6 | Human check: an agent on the laptop starts a build with no machine named; it runs on the machine that fits, and the log gives the reason | RT7 | Not started | — |
| RT9 | 2 | Hub: the system, the simulator, the emulator and the GPU in the offer of a machine and in "any device" (ROU-017); the contract text first if the claim carries them | Approval of the details of ROU-017 | Not started | — |

| Task | Pass or fail | Check commands | Out of scope |
| --- | --- | --- | --- |
| RT0 | Pass when the record lists each input with its source and the threats with a proposed control; fail otherwise | `bun run quality:documents` | Code |
| RT1, RT2 | Pass when the ruling or the documents exist and the gates pass; fail otherwise | `bun run quality:register`, `bun run quality:documents` | Code |
| RT3 | Pass when the function is pure (a table test with fixed inventory and time), a machine without the grant or the tool never fits, no fit refuses with each reason, and each decision writes one audit entry with no secret; fail otherwise | `cargo nextest run -p anima-hub` | Pins |
| RT4 | Pass when a pinned machine that does not fit is refused and never replaced, an excluded machine is never picked, the 31st start in an hour is refused, and a stopped machine leads to a new decision; fail otherwise | `cargo nextest run -p anima-hub` | — |
| RT5 | Pass when the commands follow the output rules, the MCP tool follows `allow`, `ask` and `off`, and both pass their JSON-RPC tests (MCP-017); fail otherwise | `cargo nextest run -p anima-cli` | — |
| RT6 | Pass when the client shows the machine and the reason, and the mockup row names the commit; fail otherwise | `bun run --cwd apps/client test`, `bun run gates` | — |
| RT7 | Pass when no finding of severity high is open and the `HT-nnn` entries exist; fail otherwise | `bun run quality:documents` | Fixes outside the findings |
| RT8 | Pass when the operator sets the entry to Passed; fail otherwise | — | — |
| RT9 | Pass when a table test sends iOS work only to a Mac with a simulator runtime, Android work first to a machine that has the emulator, GPU work to the largest GPU that is free to use, and work with no fit to the queue with each reason; fail otherwise | `cargo nextest run -p anima-hub` | Code |

Rules for each task:

- Always: work in a worktree from `origin/dev` and merge to `dev`; claim the task (PLN-022); keep CMD-030 order; run `bun run quality:register` and `bun run quality:documents` before each commit; write "Not verified" for a step you did not run.
- Ask first: a contract change (K1, K10); a new work type; a change to a limit of ROU-010.
- Never: a command line or a session from a routed start; a machine that the caller's token, the grants or USE-004 do not permit; an install of a tool by routing; a secret or a prompt in the audit entry; a fact of the business vault.

Prompt for each task: "Follow AGENTS.md 'Start of a session'. Claim and build task RTn of docs/proposals/jobs.md, section 'Automatic routing to the right machine'. Read that section, USE-001 to USE-009 and JOB-012 to JOB-015 first. Build only what the row of RTn says. Run the check commands of the row, then bun run quality:documents and bun run gates."

#### Open decisions of routing

| Number | Question | Recommendation, with strengths and weaknesses | State |
| --- | --- | --- | --- |
| OD-ROU1 | Does "automatic for all work" include an interactive session or a command line on a device (open point 1 of cli-mcp-plan.md, MCP-006)? (yes/no) | Decided (R-244): "OD-ROU1: yes, automatic routing also opens sessions and command lines." Against the recommendation. ROU-001, ROU-015, ROU-016. |
| OD-ROU2 | The order among machines that fit (one choice: the one with the local copy, then the most free memory; the most free memory only; the operator's fixed order of machines) | Decided (R-244): "OD-ROU2: the machine with the most free memory." Against the recommendation (local copy first). |
| OD-ROU3 | Who can pin a machine? (one choice: the operator only, in settings; also a caller with `--on`) | Decided (R-244): "OD-ROU3: both the operator and the caller can pin a machine." As recommended. |
| OD-ROU4 | When no machine fits (one choice: refuse at once with the reasons; wait in the queue for up to 15 minutes; offer a VM) | Decided (R-244): "OD-ROU4: queue the work until a machine fits." Against the recommendation. ROU-007; OD-ROU7 and OD-ROU8 decided (R-440). |
| OD-ROU5 | The limit of ROU-010: 30 routed starts for each caller in each hour? (yes/no) | Decided (R-244): "OD-ROU5: yes, a limit of 30 routed starts per caller per hour." As recommended. |
| OD-ROU6 | Does a routed start from the Chat page also need no click (CHAT-041)? (yes/no) | Decided (R-244): "OD-ROU6: yes, routed starts from the Chat page need no click." As recommended. |
| OD-ROU7 | After how long is queued work refused? (one choice: 1 hour; 24 hours; never, until cancelled) | Decided (R-440, operator, first-hand: "Queued work is refused after 24 hours, with the reasons and one notification."). As recommended. |
| OD-ROU8 | Where are queued items seen and cancelled? (one choice: the list of what runs (PRO-052) with the state Queued, plus `anima work list --queued` and an MCP read; the needs-you inbox only) | Decided (R-440, operator, first-hand: "Queued work shows in the list of what runs, in anima work list --queued and an MCP read, with Cancel for me and the caller."). As recommended. |
| OD-ROU9 | Does the audit entry of a routed command line keep the command text? (yes/no) | Decided (R-440, operator, first-hand: "Yes, the audit entry keeps the command text."). Against the recommendation. The text is stored only after known secret patterns and environment values are redacted, at most 4 KiB (ROU-015). This agrees with OD-RCL3. Whether LOG-007 gets a written exception is OD-ROU10. |
| OD-ROU10 | Does LOG-007 get a written, narrow exception for the redacted command text of a routed command line? (yes/no) | Decided (R-936): yes, for the command text only, also for the command of RA-091. Recommendation: yes. LOG-007 stays in force for a password, a private key, an access token, and the content of a session (output and prompt stay out of the log). The design specification gets one sentence: the audit entry of a routed command line may keep the command text after known secret patterns and environment values are redacted, at most 4 KiB, as MCP-026 already does for cleaned arguments (R-120). A secret that no pattern finds can still appear; that residual risk is accepted. Strength: the rule and the practice agree, and a missed known pattern is a defect. Weakness: a written exception can be read as a wider hole than it is. Until this is decided, the redacted text is stored as OD-ROU9 requires, a known-pattern secret in the log is a defect, and the design specification is not changed (CON-001). |

### AnimaOS hosting priority and automatic placement (2026-11-23)

The operator selected hosting-protected agent execution and automatic build placement in [the OS plan, Sections 17.11 and 17.16](spare-computer-os.md#1711-hosting-priority-and-remote-development-previews). This routing owner must reserve hosted-application and OS/remote-management capacity before admitting ordinary agents or Railpack builds. Use available local capacity, another eligible permitted node, or provisioning within an existing owner-approved budget and policy; otherwise queue with a reason. Do not evict, move or restart a hosted application to make room for agent work. Define enforceable limits for CPU, memory, PIDs, storage growth, cache/log retention and I/O contention, and measure management availability under pressure.

The selection is a planning extension, not an implicit amendment of ROU-003's rule that routing does not install tools, nor authority to provision resources. A separate approved provisioning/tool-preparation owner must establish eligibility before the existing placement function considers a new machine. Preserve named-machine constraints, token scope, source/secret-placement policy and the fixed work-type list. Railpack supplies a build plan, not another scheduler.

For relocation, the existing holder/workspace owner transfers recoverable state, preserves uncommitted changes, fences the old attempt and follows the work-class retry rule. USE-007 is not permission to replay an unknown external effect or live-migrate an arbitrary process. Already-authorized work may continue through brief hub outages while its existing limits and authorization permit; [Section 17.13](spare-computer-os.md#1713-hub-outage-bounded-continuation) preserves K10's distinct expiry/orphan policies. Hosted applications continue independently. Required contract/schema changes and implementation acceptance remain separate from these directions.

### Lending a machine while it is idle (direction decided, R-754, 2026-12-07)

Direction decided (R-754), not approved. R-754 records three answers of the operator of 2026-12-07 at 11:56 AM PT (America/Los_Angeles). They were Stephen's first-hand picks on a question card in the chat of Anima Product Ideas, relayed to the planner on 2026-12-07. The direction is: borrowed work that runs when the person returns finishes; idle lending covers other people from the start; a lent machine also takes model requests. The ruling approves no requirement and no task. Nothing in this section is built until a ruling names a task (PLN-007). The row that this section serves (row 4.7) is an inference of Anima Product Ideas: OD-LND1.

**What was read.** The vault brief "Idle Machine Borrowing" (Ready for Planner, read on 2026-12-07). anima `origin/dev` `242ead299` (2026-12-07), which holds R-753 and [agent-threads.md](agent-threads.md) Section 4.21. No program was run. The words "Not verified" mark each point that was not run or read in the code.

**The relayed answers, recorded as the direction by R-754.** (1) "Running borrowed work finishes". (2) "Yes, idle lending covers other people from the start". (3) "Lent machines take model requests too". These are the labels of the options that the operator picked.

#### Overlap (PLN-004)

This section changes the owner. It makes no new document.

| Part | Owner today | State on `242ead299` | This section |
| --- | --- | --- | --- |
| When a machine takes work | This document, USE-004 and USE-009 | Not approved | Owns the lent state of a machine (LND-001 to LND-014) |
| The device policy: memory share, quiet hours, mains only, idle only, the drain | [compute-plan.md](../plans/compute-plan.md) CAP-010 to CAP-013 | Approved; built for model work | Adds two fields to the same policy. CAP-013 is not changed without a ruling (OD-LND4) |
| Whether the person is active | compute-plan.md CAP-004 | Built on a Mac only | Asks for the idle seconds and for readers on Linux and Windows (LND-002, LND-003) |
| Placement, the pull queue, the reasons, pins | This document, ROU-001 to ROU-016 (R-243, R-440) | Approved; built for jobs | The lent state is one more input of ROU-002 (LND-005) |
| The dispatcher of hub projects | [agent-threads.md](agent-threads.md) Section 4.21, THR-251 (R-753) | Direction decided | Reads the lent state as a filter. Not merged (Section 4.21.1 there) |
| Jobs below the work of the person | This document, JOB-034 (R-579); agent-threads.md THR-206 (R-549) | Approved | Used for borrowed work (LND-008) |
| Keep the computer on while agents work | [design-spec.md](../spec/design-spec.md) Section 3.13, AWK-009 to AWK-013 | Proposed | Used for borrowed work (LND-009) |
| Job isolation | [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md) PRO-064 to PRO-070 (R-467) | Accepted with conditions; no virtual machine for each job | A gate for the work of other people (LND-011) |
| Sign-ins of AI programs | [bots.md](bots.md) BOT-020, BOT-066; agent-threads.md THR-252 | Approved / proposed | A hard rule (LND-012) |
| One hub for each person; a broker between people | [other-operators.md](other-operators.md) ETH-001, OD-W2; agent-threads.md OD-THR125 | No requirements | A gate for the work of other people (LND-011) |
| The deferred list | [deferred.md](../deferred.md) | No item about idle lending | Nothing to move |

#### Code state on origin/dev `242ead299`

- **The idle signal is a yes or no, on a Mac only.** `crates/daemon/src/readers/hardware/macos.rs` reads `ioreg -c IOHIDSystem -d 4 -r -k HIDIdleTime`. `crates/daemon-core/src/hardware/parse.rs` turns it into `operator_active` with the fixed `ACTIVE_WITHIN` of 5 minutes. The idle seconds are not sent. `crates/daemon/src/readers/hardware/linux.rs` sends `operator_active: None`. On Windows, `crates/daemon/src/readers/hardware.rs` sends no hardware report. The field is `operatorActive` in [contracts/schema.graphql](../../contracts/schema.graphql).
- **The device policy stops model work only.** `crates/hub/src/fleet/compute/policy/verdict.rs` (`takes_model_work`) stops a node for the switch, quiet hours, battery (`mains_only`) and an active person (`idle_only`, off by default in `rules.rs`). A value that the node did not report does not stop it. Model work uses it: the claim budget (`model_budget` in `crates/hub/src/fleet/compute/policy.rs`, passed by `crates/hub/src/routing.rs`) and the route of a model request (`crates/hub/src/fleet/compute/model_address/route.rs`, the refusal `policy_stops`).
- **Jobs do not read the device policy.** `crates/hub/src/work/jobs/placement.rs` (`can_take`, `alone`, `verdict`, `choose`) checks the switch of the claim, free slots, a pin, an exclusion, the work type, the recipe, the system, memory and disk. It has no lent state and no idle input. Agent threads are not a work type of the claim (`crates/daemon-core/src/wire/work.rs`); a thread starts on one named device (R-458, R-459).
- **The drain of model work is 60 seconds.** `crates/hub/src/fleet/compute/policy/drain.rs` (`DRAIN_LIMIT`) and `crates/daemon-core/src/model_work/drain.rs` (`DRAIN_LIMIT_SECONDS`, the `model_drain` work type) end the wait at 60 seconds and count the requests that were left.
- **The command and the tool exist for the policy.** `anima compute set` (`crates/anima-cli/src/compute/set.rs`) and the MCP tools `anima_compute_policy_list` and `anima_compute_policy_set` (`crates/anima-cli/src/mcp/tools/devices/compute_policy.rs`) set `idle_only`. The client has no screen for the device policy. The client has the stay-awake rows (`apps/client/src/lib/stay-awake/`).
- **Low priority exists on Linux.** The sandbox of builds (`crates/anima-os-execution/src/linux/builds/sandbox.rs`) and source jobs use CPUWeight 10, IOWeight 10 and the idle disk class (JOB-034).
- **Not verified:** how often the daemon sends a hardware report, and thus how fast the hub sees the return of the person; a reader of the idle time of systemd-logind or of Windows on a real machine.

#### Scope, design and engineering

**Scope review: selective expansion.** Step 1, own machines: the switch, the idle seconds, the lent state, jobs of the types `build` and `runner` and model requests on a Mac, then Linux. Step 2: agent threads that the dispatcher places (THR-251), after its tasks. Step 3, other people: in the scope from the start (R-754), but each part waits for its gate: OD-THR125 (the broker), OD-LND3 (container jobs only) and a virtual machine for each job (PRO-070). Hold: a market of strangers' machines, payment between people, checkpoint and move of a running agent, and the pooling of subscriptions (the brief puts it out of scope).

**Design review (0 to 10).** Clarity of the state 8: one badge, Lent or Paused, with the reason. Control of the person 9: off by default, set at the machine, Stop now, a machine set off at the machine stays off. Trust 6: the work of another person on a personal computer needs the isolation that is not built, so the switch for other people is disabled in the mockup. Discoverability 6: the device policy has no screen in the client today. Copy 7: "Lend this machine when idle" and "Paused: you are back". The mockup is [idle-machine-borrowing/index.html](../mockup/idle-machine-borrowing/index.html).

**Engineering, in the order of CMD-030 (hub API, command, MCP, client).**

1. **Hub API (K1, CON-001).** The device policy gets `lendWhenIdle` and `idleMinutes`. The hardware report gets `idleSeconds` beside `operatorActive`. A device gets its lent state (`LENT`, `PAUSED` with a reason, or `OFF`). This changes a contract and needs a ruling (task IB2).
2. **Hub.** One pure function gives the lent state from the policy, the switch, the report and the time (USE-003, CMP-011). The placement of jobs (ROU-002) and the route of a model request take it as an input. A machine with no idle reading is never idle (LND-004).
3. **Daemon.** The idle seconds on a Mac, and readers on Linux and Windows. The daemon checks the lent state itself before it claims, so that a report that arrives late does not give work to a person who is back.
4. **Command and MCP.** `anima compute set --lend-when-idle --idle-minutes <n>`, the lent state in `anima device get`, and the same fields in `anima_compute_policy_set` and `anima_device_get`. [NEEDS CLARIFICATION: the names are a suggestion for the interface review.]
5. **Client.** The device policy rows on the Device page, the badge on the Overview and in the tray item (as AWK-013 places the hold), and the machine, the owner of the work and the reason on each borrowed item (ROU-011).

**Failure modes.** The report is late: the daemon refuses its own claim (LND-005). The idle reader fails: the machine is not idle (LND-004). The person returns during a long job: no new claim, the job finishes at low priority, under the cap of OD-LND2, and Stop now ends it (LND-007). The computer sleeps by the hand of the person: the work stops and goes to a different machine (USE-007, ROU-008). The hub is not reachable: the daemon claims nothing new.

**Trust boundaries.** The person sets lending on at the machine, and the hub cannot set it on (USE-004, ROU-003). The work of another person crosses a boundary between two hubs: it needs the broker of OD-THR125 and the isolation of PRO-064 to PRO-070. No sign-in, token or key of a consumer AI program crosses a machine or a person (BOT-020, BOT-066, THR-252).

**Blast radius.** K1 (the device policy, the hardware report, the device); the announcement of the daemon (the hardware report; CON-001); `crates/hub/src/fleet/compute/policy/` (shared by the model work and the route of a model request); `crates/hub/src/work/jobs/placement.rs` (shared by all jobs); migration of the table `compute_device_policies`; the CLI and MCP lists of [cli-mcp-plan.md](../plans/cli-mcp-plan.md); THR-251 of agent-threads.md (a reader of the lent state); the stay-awake rows of the client. A daemon of an older version sends no idle seconds: with lending on, its machine is never idle, and all other work is as before. With lending off (the default) nothing changes.

**Tests.** Table tests of the pure lent-state function (threshold, no reading, battery, quiet hours, switch off at the machine). Placement tests: a paused machine is refused with the reason; a named machine of the person still takes the person's own work. Daemon tests with fixed readings for each system. A human check on one Mac (task IB14).

#### Requirements (direction decided by R-754; not approved)

- **LND-001.** The device policy (CAP-010) gets the switch "Lend this machine when idle" and an idle threshold in minutes. The switch is off by default. The default threshold is 10 minutes. [NEEDS CLARIFICATION] OD-LND5: the range. The person sets it at the machine and in the client. A machine that is set off at the machine stays off; the hub cannot set lending on (USE-004, ROU-003).
- **LND-002.** The daemon must report the idle seconds of the person (the time since the last input of the keyboard or the mouse), and `operatorActive` as before (CAP-004). On a Mac it reads `HIDIdleTime`.
- **LND-003.** The daemon must read the idle time on Linux and on Windows. On Linux it reads the idle hint of the session of systemd-logind of the seat. On Windows the daemon runs as a service and cannot read the input of the person, so the desktop application of the person gives the value. [NEEDS CLARIFICATION: both readers are Not verified on a real machine; task IB0.]
- **LND-004.** A machine with lending on and no idle reading (an older daemon, a Linux machine with no seat session, Windows before its reader) is never idle. It takes no borrowed work. [NEEDS CLARIFICATION] OD-LND6.
- **LND-005.** The lent state of a machine with lending on is Lent when the idle seconds are at or above the threshold and the other rules of the device policy permit work (CAP-011 mains, quiet hours, the switch). Otherwise it is Paused, with the reason. One pure function gives the state (USE-003, CMP-011). The placement (ROU-002) treats Paused as a refusal, with the reason in the routing log (ROU-004, ROU-005). The daemon also checks the state before it claims, and claims nothing while it is Paused.
- **LND-006.** Borrowed work is work that the machine takes while it is Lent: a job of the type `build` or `runner` that names no machine, an agent thread that the dispatcher places (THR-074, THR-251), a model request (R-754 answer 3), and each item of work of another person. Work of the person that names or pins the machine (ROU-006) is not borrowed and is not affected. Work of another person always obeys the lent state, also when it names the machine.
- **LND-007.** When the person returns, the machine claims no new borrowed work at once and shows Paused. Borrowed work that runs then finishes (R-754 answer 1), at low priority (LND-008). [NEEDS CLARIFICATION] OD-LND2: a time cap. The person can end all borrowed work at once with Stop now; the stopped work goes back to the queue (USE-007).
- **LND-008.** Borrowed work runs below the work of the person: a job in the slice for preemptible work on Linux (JOB-034), an agent thread in the slice for agents on Linux (THR-206). On a Mac there is no slice (OD-THR99). [NEEDS CLARIFICATION: a lower priority for a job on a Mac is Not verified.]
- **LND-009.** While borrowed work runs, the daemon holds the computer against idle sleep (AWK-009 to AWK-013, proposed). A sleep that the person starts still occurs; the work stops and goes to a different machine (USE-007, ROU-008). No borrowed work starts on battery unless the person permits it (CAP-011).
- **LND-010.** A model request in progress when the person returns follows OD-LND4. Until that is decided, CAP-013 applies: no new request, and the requests in progress continue for 60 seconds or fewer.
- **LND-011.** Lending covers other people from the start (R-754 answer 2). Work of another person on a lent machine waits for: the broker and the requirements between people (OD-THR125, [other-operators.md](other-operators.md)); the person who lends picks each person who may borrow, at the machine, and can stop it at once; the machine never joins the network of the borrower (CVM-018, THR-255). Until a virtual machine for each job is measured and accepted (PRO-070, R-467), the work of another person is container jobs only (builds and tests), as a separate system user (PRO-065), with the public internet only (PRO-064), no Docker (PRO-067) and no agent thread. Docker Sandboxes is an optional tool for that gap; it is never required. [NEEDS CLARIFICATION] OD-LND3, OD-THR123, OD-THR125.
- **LND-012.** A model request of another person uses local inference on the hardware of the person who lends, through the model service (USE-002). It never uses a consumer AI sign-in of the lender or of the borrower, and it never uses a cloud model route of the model gateway. No sign-in moves between machines (BOT-020, BOT-066, THR-252). [NEEDS CLARIFICATION] OD-LND7: only the models that are on the machine.
- **LND-013.** The client shows the lent state on the device (the Overview and the tray item): "Lent" while it takes work, "Paused" with the reason, "Off". Each borrowed item in the list of what runs shows the machine, whose work it is, and the reason (ROU-011). The Device page shows the work that finishes after the return, with Stop now.
- **LND-014.** Each change of the lent state and each borrowed start writes one audit entry: the device, the state, the reason, the owner of the work and the time. It holds no prompt and no secret (LOG-007). `anima device get` and `anima_device_get` give the lent state (CMD-030).

#### Tasks of lending

One pull request for each task. No task starts before a ruling names it (PLN-007). R-754 names none. IB1 is the ruling. Tasks IB12 and IB13 also wait for OD-THR125, OD-LND3 and PRO-070.

| Task | Wave | Content | Needs | State | Commits |
| --- | --- | --- | --- | --- | --- |
| IB0 | 0 | A record in `docs/research/`: the idle reading on a Mac, on Linux (systemd-logind under GNOME, KDE and a Wayland compositor; a machine with no seat session) and on Windows (from the desktop application); how often the daemon sends a hardware report | — | Not started | — |
| IB1 | 1 | The operator approves LND-001 to LND-014 and decides OD-LND1 to OD-LND7 | The operator | Not started | — |
| IB2 | 1 | Docs: the contract text of K1 (`lendWhenIdle`, `idleMinutes`, the lent state) and of the hardware report (`idleSeconds`) | IB1 | Not started | — |
| IB3 | 2 | Daemon: the idle seconds on a Mac (LND-002), `operatorActive` unchanged | IB2 | Not started | — |
| IB4 | 2 | Daemon: the idle reader on Linux (LND-003) | IB0; IB2 | Not started | — |
| IB5 | 2 | Hub: the two policy fields (a migration), the pure lent-state function, the GraphQL fields (LND-001, LND-004, LND-005) | IB2 | Not started | — |
| IB6 | 3 | Hub and daemon: placement of jobs and the route of a model request obey the lent state; the daemon refuses its own claim while Paused; the routing log gives the reason (LND-005, LND-006) | IB3; IB5 | Not started | — |
| IB7 | 3 | Hub and daemon: the return of the person, the time cap of OD-LND2, Stop now, low priority (LND-007, LND-008, LND-010) | IB6 | Not started | — |
| IB8 | 3 | `anima compute set --lend-when-idle --idle-minutes`, the lent state in `anima device get`; the same in `anima_compute_policy_set` and `anima_device_get`; the audit entry (LND-014) | IB5 | Not started | — |
| IB9 | 4 | Client: the policy rows, the badge on the Overview and in the tray item, the borrowed items with Stop now (LND-013); compare the mockup `idle-machine-borrowing` and write the commit in its record | IB7; IB8 | Not started | — |
| IB10 | 4 | Hub: agent threads that the dispatcher places obey the lent state (THR-251) | IB6; the placement task of agent-threads.md Section 6.14 | Not started | — |
| IB11 | 5 | The idle reader on Windows through the desktop application (LND-003) | IB0; IB5 | Not started | — |
| IB12 | 6 | Container jobs of another person on a lent machine (LND-011) | OD-THR125; OD-LND3; PRO-070 accepted; a broker contract | Not started | — |
| IB13 | 6 | Model requests of another person, local inference only (LND-012) | OD-THR125; OD-LND7; IB6 | Not started | — |
| IB14 | 7 | Human check on one Mac: lending on, 10 minutes; a queued `build` job starts only after 10 minutes with no input; input makes the machine Paused with no new claim; the running job finishes at low priority; Stop now ends it | IB9 | Not started | — |

| Task | Pass or fail | Check commands | Out of scope |
| --- | --- | --- | --- |
| IB0 | Pass when the record gives each reading with its source, the system and the measured result, and marks what was not run "Not verified"; fail otherwise | `bun run quality:documents` | Code |
| IB1, IB2 | Pass when the ruling or the documents exist and both gates pass; fail otherwise | `bun run quality:register`, `bun run quality:documents` | Code |
| IB3 | Pass when a fixed `ioreg` output gives the idle seconds and the same `operatorActive` as before; fail otherwise | `cargo nextest run -p daemon-core -p anima-daemon` | Linux, Windows |
| IB4 | Pass when fixed logind values give the idle seconds and a machine with no seat session gives none; fail otherwise | `cargo nextest run -p anima-daemon` | Windows |
| IB5 | Pass when a table test covers the threshold, no reading (never idle), battery, quiet hours and the switch off at the machine, and the default policy is lending off; fail otherwise | `cargo nextest run -p anima-hub` | Placement |
| IB6 | Pass when a Paused machine is refused with the reason, the person's own named work still runs there, work of another person never does, and the daemon claims nothing while Paused; fail otherwise | `cargo nextest run -p anima-hub -p anima-daemon` | Threads |
| IB7 | Pass when the return stops new claims at once, running work goes on at low priority up to the cap, and Stop now sends it back to the queue; fail otherwise | `cargo nextest run -p anima-hub -p anima-daemon` | A move of a running agent |
| IB8 | Pass when the commands follow the output rules and the MCP tools pass their JSON-RPC tests (MCP-017); fail otherwise | `cargo nextest run -p anima-cli` | Client |
| IB9 | Pass when the client shows the three states and the reason, Stop now works, and the mockup record names the commit; fail otherwise | `bun run --cwd apps/client test`, `bun run gates:fast` | Other people |
| IB10 | Pass when a thread of the dispatcher never goes to a Paused machine; fail otherwise | `cargo nextest run -p anima-hub` | Other people |
| IB11 | Pass when the desktop application gives the idle seconds and the daemon reports them; fail otherwise | `cargo nextest run -p anima-daemon`, `bun run --cwd apps/client test` | — |
| IB12, IB13 | Pass when their gates are met and their own tests, written in that ruling, pass; fail otherwise | Named in the ruling | — |
| IB14 | Pass when the operator sets its `HT-nnn` entry to Passed; fail otherwise | — | — |

Rules for each task:

- Always: work in a worktree from `origin/dev` and merge to `dev`; claim the task (PLN-022); keep the CMD-030 order; lending is off by default; a machine with no idle reading is never idle; run `bun run quality:register` and `bun run quality:documents` before each commit; write "Not verified" for a step you did not run.
- Ask first: a contract change (K1, the hardware report); a change to CAP-013; a new work type; a change to the default threshold.
- Never: set lending on from the hub; give borrowed work to a machine that is Paused; run an agent thread, Docker or a non-container job of another person on a lent machine before PRO-070 is accepted; read, move or use a consumer AI sign-in; put a prompt or a secret in the audit entry; a fact of the business vault.

Prompt for each task: "Follow AGENTS.md 'Start of a session'. Claim and build task IBn of docs/proposals/jobs.md, section 'Lending a machine while it is idle'. Read that section, USE-004, USE-009, ROU-002 to ROU-007, and CAP-004 and CAP-010 to CAP-013 of docs/plans/compute-plan.md first. Build only what the row of IBn says. Run the check commands of the row, then bun run quality:documents and bun run gates:fast."

#### Open decisions of lending

| Number | Question | State |
| --- | --- | --- |
| OD-LND1 | Does lending a machine while it is idle serve row 4.7, Jobs, builds and AI agent runs? (yes/no) | Open. Recommendation: yes. The owner of "when a machine takes work" is this document (USE-009), and row 4.7 holds jobs and routing. Row 4.5 (the device policy) and row 4.24 (the dispatcher) stay neighbours. Anima Product Ideas inferred the row; the operator did not name it. |
| OD-LND2 | When the person returns and borrowed work goes on to finish, does it have a time cap? (one choice: (A) a cap of 30 minutes that the person can change, after which the work stops and goes back to the queue for a different machine; (B) no cap, with Stop now only) | Open. Recommendation: A. It keeps answer 1 ("finishes") for nearly all builds and requests, and it gives the person the machine back with no step. Weakness: a long job that is cut starts again on a different machine, and a run starts again from its last commit (AGN-011). |
| OD-LND3 | Until a virtual machine for each job passes W2 (PRO-070), is the work of other people on a lent machine container jobs only (builds and tests)? (yes/no) | Open. Recommendation: yes. It is the limit of THR-254 and of OD-THR123 option A. An agent thread runs as the user of the person who lends (the W4 same-user path), so it is not isolated. |
| OD-LND4 | For a model request in progress when the person returns: (A) it finishes under the cap of OD-LND2, and CAP-013 gets one sentence for lent machines; (B) CAP-013 stays: 60 seconds or fewer, and only jobs and threads finish | Open. Recommendation: B. Nearly all model requests end within 60 seconds, a caller can send a request again, and an approved rule of the compute plan does not change. Weakness: it narrows answer 1 for model requests. A needs a ruling that changes CAP-013. |
| OD-LND5 | Is the idle threshold 10 minutes by default, and can the person set it from 5 to 120 minutes for each device? (yes/no) | Open. Recommendation: yes. 10 minutes is the value of the source. A threshold below 5 minutes is shorter than `ACTIVE_WITHIN` today and makes the machine change state too often. |
| OD-LND6 | Is a machine with lending on and no idle reading never idle (it takes no borrowed work)? (yes/no) | Open. Recommendation: yes. It fails closed: an older daemon or a missing reader never gives work to a person at the keyboard. Weakness: a Windows or headless Linux machine cannot lend until it has a reader; a machine with no person can take work with lending off, as now. |
| OD-LND7 | Does a model request of another person use only a model that is already on the machine that lends (no pull of a model for a borrower)? (yes/no) | Open. Recommendation: yes. A model file that another person asks for is untrusted input, and R-346 accepted a model runtime with no required sandbox. It also keeps the disk of the person who lends under the share of CAP-010. |

Changes that this section asks of other documents (no change is made before its ruling):

| Document | Change | Needs |
| --- | --- | --- |
| [compute-plan.md](../plans/compute-plan.md) CAP-004, CAP-010 | The idle seconds; the two policy fields (LND-001, LND-002) | IB1 |
| [compute-plan.md](../plans/compute-plan.md) CAP-013 | One sentence for a lent machine, only if OD-LND4 is A | OD-LND4 |
| [agent-threads.md](agent-threads.md) THR-251 | Its [NEEDS CLARIFICATION] about the lent state points to LND-005 | IB1 |
| [other-operators.md](other-operators.md) ETH-001, OD-W2 | The requirements for lending between people | OD-THR125 |

### The working tree

A job builds a commit. The working tree of the operator has changes that are not committed.

- **JOB-017.** `anima job start` must be able to send a snapshot of the working tree. It must
  make a commit of the tree with no change to the index, the branch or the stash. It must push
  that commit to a scratch ref on the forge of the project.
- **JOB-018.** The snapshot must obey the ignore rules of the repository. It must refuse a tree
  that contains a file that matches the secret patterns of the project (`.env*`, key files).
  Until jobs exist, the command is `anima snapshot push`. `anima snapshot list` and
  `anima snapshot delete` let the operator remove a scratch ref, because no hub job does it
  (JOB-019). The secret patterns are a fixed list in the command until a project has its own.
- **JOB-019.** The machine must build the scratch ref in a new checkout and delete the checkout
  when the job ends (PRO-023). The hub must delete each scratch ref when its job ends, and each
  scratch ref that is older than 7 days.
- **JOB-020.** A job from a scratch ref must not get a project secret (JOB-010) and must not
  publish a release. BLD-041 stays for releases.

### Artifacts

- **JOB-021.** A job type can name the files that it keeps. Each of them is an artifact. The
  artifact record is part of the one contract for job results (see "Needs").
- **JOB-022.** The hub must record each artifact with its job, its project, its commit, its
  build target, its size and its SHA-256.
- **JOB-023.** Artifacts are bulk data. They must use the store of
  [bulk-data-placement.md](../plans/bulk-data-placement-plan.md). The hub must not keep them on its own disk.
- **JOB-024.** Until that store exists, the machine that made an artifact keeps it. When a
  request for it comes, the machine uploads the file through the hub. The daemon must not listen
  on a port for this (MET-020).
- **JOB-025.** `anima artifact fetch` writes a file to a path that the caller gives and verifies
  the SHA-256. The MCP tool returns the path, not the content.
- **JOB-026.** An artifact from a scratch ref must carry the mark "not a release". The updater
  and the Releases page must never offer it.
- **JOB-027.** The Data retention section of the Settings page (SET-004) must get one period for
  artifacts. The default is 14 days.

### Decisions for the operator

| Question | Recommendation |
| --- | --- |
| How does the working tree get to the other machine? | A scratch ref on the forge (JOB-017). A file sync is a second transport. |
| Does MCP-006 stay? | Changed by R-243: an MCP tool may start work of a fixed type, or an agent run, on the machine that routing picks (ROU-001). R-244 (OD-ROU1) adds routed sessions and command lines (ROU-015, ROU-016); open point 1 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) is thus decided for routed work. |
| Which token can start a job? | A write API key, with the MCP tool `off` until the operator allows it (MCP-002). |

## Decision (OD-W10, operator, 2026-11-12)

R-115 (operator, 2026-11-12) listed as **not taken**: "a command channel from the daemon to the
hub, because it would make the daemon a remote-execution endpoint (MET-013, MET-020); anything
that changes a device". K8 says that the daemon makes no request other than enrol, push and renew.
A job is remote execution. So are CAG-003 of the compute plan (install a runtime, start a
server), HOST-002 and the store machines of [bulk-data-placement.md](../plans/bulk-data-placement-plan.md).

The options were: one daemon with work off by default (the recommendation), a second program
for compute machines, or R-115 kept as it is. The operator selected one daemon and changed the
default: **"it should be on by default"**.

What this means:

| Subject | Decided |
| --- | --- |
| Programs | One: `anima-daemon` (as [OD-C2](../work-items/decisions/OD-C2.md) says). No second binary. |
| Default | A machine with the daemon takes work (USE-004). The operator can set a machine off. |
| R-115 | Its "not taken: a command channel" line is replaced. The other lines of R-115 stay. R-160 (2026-11-18) is the ruling that does this. |
| MET-020 | Not changed: the daemon listens on no port and connects only to the hub (USE-005). |
| Compute plan CMP-002, [OD-C8](../work-items/decisions/OD-C8.md) | They say "off by default". They must change to agree. |

The cost that the operator accepts: a person who controls the hub can run work on each machine
that has the daemon. R-084 selected the daemon so that the hub needs no SSH login on each device
(OD-9); this decision gives the hub a second way in. These rules limit it, and none needs a step
from the operator:

- The daemon accepts only the work types in a fixed list (USE-006). There is no "run this
  command" type. After OD-W13 the type `runner` runs the steps that a workflow file names
  (JOB-011). The hub still cannot name a command.
- Jobs run in containers (USE-001), with no access to the daemon token or the home folder. A
  native job on a Mac has the same two limits through its build user (PRO-022).
- A machine that is set off at the machine cannot be set on from the hub (USE-004).
- Each item of work is in the audit log (LOG-005), and the machine keeps its own log of the work
  that it took.

This decision comes before [C1](../work-items/compute/C1.md), not only before jobs.

R-160 (operator, 2026-11-18: "A: on everywhere") confirms this decision also for a hosted hub on the pool: the default is on for each hub. The limits above stay.

## Needs

- Done: the ruling that changes R-115 is R-160 (2026-11-18). Still open: the transport decision in [C1](../work-items/compute/C1.md) and
  [SPEC-C](../work-items/compute/SPEC-C.md), and the new default in [OD-C8](../work-items/decisions/OD-C8.md).
- A new contract for the work route. K8 is frozen for Phase 3 (CON-001), so this is a new
  contract or `/daemon/v2/`, not a change to K8.
- A security review of the work route (a `security` task for the security reviewer).
- One contract for job state, progress and results, shared with [C1](../work-items/compute/C1.md) and [C2](../work-items/compute/C2.md).
- A test of Railpack on one project of the operator (JOB-002).
- A design for how the hub gives a secret to one job run and how the machine deletes it
  (JOB-010), with the security review of the work route.
- A security review of JOB-017 to JOB-020: a scratch ref lets a caller select the code that a
  machine builds. Build scripts are code.
- The tool inventory of the compute plan (CAP-020 to CAP-031) before JOB-012 to JOB-014.
- After approval: change the title of [C7](../work-items/compute/C7.md) or add one work item for jobs in
  `docs/work-items/` (PLN-012).
