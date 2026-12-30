---
kind: Plan, with the task table for builds and runners
state: In progress
evidence: Version 2.42 (2026-12-21) adds the disposable repository dispatch trial (B8live). Version 2.41 (2026-12-21) adds account builder placement and loss recovery (B8placement). Version 2.40 (2026-12-21) adds the offline Mac test runner pilot (B8fallback). Version 2.39 (2026-12-18) separates development work from disposable evidence for builder pairing, private jobs and staging (R-906). It was a proposal until 2026-11-17 (PLN-018). PRO-031 to PRO-053 have no ruling, except the requirements that OD-W14 to OD-W21 name. Decided (OD-W11, OD-W12, OD-W13). Connect GitHub is on `main`. Version 2 (2026-11-16): OD-W14 to OD-W21 are decided; its status line names the requirements that still have no ruling. Its task rows own current status: P0 and R1 to R6 are done; R7 retains installed-release checks. R9 is built, and the B8 rows distinguish workflow implementation from publication and device acceptance. Version 2.3 (2026-11-18) adds the path to an automatic release of Anima, with the rows R11 to R13 and B8. Version 2.4 (2026-11-18) records R-170 and R-171: the first automatic release goes by the runner path, and a workflow on a runner of the operator can build a release; it adds PRO-054 to PRO-058 and task B9, which have a direction and no approval. OD-W26, OD-W29 and OD-W32 are open. Version 2.5 (2026-11-18) records R-172 to R-175: the link gets a Unix socket for the daemon before any runner work (task W0), the job of the release workflow signs with the updater key as a secret of GitHub (OD-W31; R-173 amends R-117 and R-171), the hosted hub of the operator holds the Anima project (OD-W30), and the operator runs applications that are built on his machines until the new path can publish. The decisions table owns the current results of OD-W33 to OD-W37; R-193 withdrew the OD-W34 release server.
---

# Plan: projects first (import from GitHub, the builder as a job, sign-in)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

Version: 2.42. Date: 2026-12-21. Version 2.42 adds B8live. Version 2.41 adds B8placement. Version 2.40 adds the offline Mac test runner pilot (B8fallback). Version 2.39 separates development work from disposable evidence for builder pairing, private jobs and staging (R-906). Version 2.38 adds A2x for exact retained image selection and A5a for manual recovery boundaries. Version 2.37 adds the ordinary A2s operator storage check (R-884). Version 2.36 adds the disposable A2s check of one retained image. Version 2.35 adds operator recovery of source requests (A2r, R-882). Version 2.34 records R-811, R-812 and R-813 (operator, 2026-12-06) and R-814 (operator, 2026-12-11) in the row of task W7, and says what the branch `daemon/w7-device-key` builds. Version 2.33 adds the section "The build of a project (task A2)": the draft of the change of K1 and K10 for task A2 (open decision OD-W58, after two separate reads) and its ruling R-809 (operator, 2026-12-06, first-hand: option A for each of the nine questions). The ruling takes the text into K1 and K10, changes BLD-041 to the default branch, and approves PRO-031, PRO-034 and PRO-035. A2.9 says what is built and records the security read of the diff. Version 2.32 records R-805 (the job `macos` of the workflow `gates` may run on a Mac of the operator, in a new VM for each job, behind the variable `ANIMA_MAC_RUNNER`; point 5 extends it to the Mac build of the nightly, behind the variable `ANIMA_MAC_NIGHTLY_RUNNER`) and what task B8y built. Version 2.31 records R-794 (the operator changed the source contract K-E1 so that a provider can send one read-only GraphQL query and fetch an image from one named host) and what task PL4 built. Version 2.30 records R-792 (the operator approved `projects-v3`, PRO-072 to PRO-074) and what task PL3 built; the logos of the languages and of git move from task PL4 to task PL3. Version 2.29 adds PRO-074 (proposed: the image of a project) and tasks PL4 and PL5 (operator, 2026-12-09). Version 2.28 records R-789 in row B8n-stable (OD-AOS16: the label stable, with beta in each name and note). Version 2.27 records R-791 (row B8o: stable promotion on Sunday and Wednesday) and R-790 (new rows B8h-nightly, B8n-nightly and B8n-stable; the hub rows are in daemon-and-hub-update-plan.md). Version 2.26 adds PRO-072 and PRO-073 (proposed: groups as glass folders, drag to group) and tasks PL2 and PL3 (operator, 2026-12-09). Version 2.25 adds PRO-071 (the facts of a repository) and task PL1 (operator, 2026-12-09). Version 2.24 records R-757 (OD-W56: a: B, b: A, c: C, d: A, e: A) and changes the section of task B2 to match: the installation token of today, and no runner check of the fork setting of a private repository; the two accepted risks are SF-424 and SF-423. It changes no contract file yet. Version 2.23 adds B8v, the reuse of proof on branch pushes. Version 2.22 records R-755: the operator approved task B8u first-hand ("yeah i approve it"), and the row of B8u no longer has [NEEDS CLARIFICATION]. The row says what GitHub showed for the two commits of B8u. It changes no requirement and no contract. Version 2.21 adds task B8u: the hub image build on `dev` and the check of the bun patch files (no R-nnn; requested by Stephen on a voice call on 2026-12-07, relayed). It notes the open item that step 7 of AGENTS.md says `bun run gates`, while the section "Gates" of AGENTS.md says `bun run gates:fast` while you work and before you push. Version 2.20 records R-750 (OD-W55): the draft of version 2.17 moves into K10 Section 15 and K8 Section 12, and the section "The key of a device" now points there; the row of task W7 says how K1 takes its fields. Version 2.19 corrects the rows W0, W1, W3, W4, W5, W6 and W7 and the chain to what is on `dev` (K10 is version 0.6; W3 parts 1 to 3 and the K1, CLI and MCP surface of part 2 are built; TH32 and task H5 are in W4; W6 has a claim and the draft of W7 is on `dev`) and adds "The waves that finish the work route". Version 2.18 adds the section "The GitHub provider for runners (task B2; draft for a ruling, OD-W56)": the draft of the change of K-E1 and K10 for task B2, with the open decision OD-W56, after a separate read. It changes no contract and no requirement. Version 2.17 adds the section "The key of a device (task W7; draft for a ruling, OD-W55)": the draft of the change of K10, K8 and K1 for task W7, with the open decision OD-W55. It changes no contract and no requirement. Version 2.16 (2026-11-23) records the automatic import of earlier device groups (G3). Version 2.15 adds groups of cards on the Projects screen (PRO-059 to PRO-063, group G; R-285) and three findings of the Projects screen. Version 2.14 records targets 1 and 2 of the shorter release as built (the release calls the workflow `gates`, runs the Mac tests in a job of its own, and does not gate a content that passed on `dev`; not run on GitHub). Version 2.13 records what task B8i built (the jobs `ios`, `ios-upload` and `ios-record` of the release workflow, behind `ANIMA_IOS_BUILD` and `ANIMA_PUBLIC_TESTFLIGHT`; not run, and the archive script is task M5-4 of the mobile plan), and the plan for a shorter release in "The trial of 2026-11-18, and the time of the gates". Version 2.12 records R-217 to R-219 (the standalone file, the tap of the operator, the crate with each release) and what task B8h built with them: the jobs `cli`, `cli-publish`, `tap` and `crate` of the release workflow, behind the switch `ANIMA_PUBLIC_CLI`. Version 2.11 records the compile cache of the job `gates` and the job `bucket` of the release workflow, and what is left of task B8h when its three decisions are answered. Version 2.10 records what task R8a built (the crate `anima-cli` packages and builds from its own files; its part (3) waits for OD-W47), adds `anima` alone to the map of the release (task B8h, first part), and names what blocks the rest of B8h: OD-24 and OD-26 are not ruled. Version 2.9 records R-198 to R-204 (each push to `main` releases and daily work goes to `dev`; no limit of releases in a period; tests and comments release; the version counts the first line of `main` only; a local build can share a number; `anima` alone and then iOS join next; the unused secrets stay), says what task B8g built in the section "A release for each change of `main`", and adds the rows B8h and B8i. Version 2.8 records the answers of the evening of 2026-11-18 (R-182 to R-184, R-190 to R-195: no approval, the version from the number of commits, a release for each change of `main`, the gates in the workflow, the workflow publishes, Linux, no release server, the key on the VPS stays), adds the section "A release for each change of `main`" as a design with its questions, and the rows B8f and B8g. Version 2.7 records R-185 to R-188 (SF-003: the list at the machine; SF-006: the device list now and the device key later, task W7; SF-013: accepted; task W2 is measured on a Linux machine of the operator, OD-W39), the two facts of the pool of 2026-11-18, and the notes on what the release session decided. Version 2.6 records R-179 (the release workflow is written now, for the runners of GitHub) and R-180 (the keys are secrets of GitHub for now), and adds the section "The release workflow on the runners of GitHub" with the rows B8a to B8e. Version 2.5 records R-172 (SF-004: the daemon talks to the link over a Unix socket before any runner work; task W0), R-173 (OD-W31: the job signs, and the updater key is a secret of GitHub; he first selected that the hub signs, and withdrew it; R-173 amends R-117 and R-171; OD-W33 to OD-W37 are open for what follows), R-174 (OD-W30: the hosted hub of the operator holds the Anima project) and R-175 (he runs applications that are built on his machines; no public release until the new path can publish). Version 2.4 records R-170 (OD-W27: the runner path) and R-171 (OD-W28: a workflow on a runner of the operator can build a release), puts the chain in one table as it stands after them, and adds PRO-054 to PRO-058 with task B9 (the set-up for a coding agent and the text to copy) and the open decisions OD-W31 and OD-W32. Version 2.3 adds the section "The automatic release of Anima" and the task rows R11 to R13 and B8; it changes no requirement, and its open decisions are OD-W26 to OD-W30. Version 2.2 (2026-11-17) adds the results of task P0 and its decisions Q1 to Q4 (operator, 2026-11-17); it changes no requirement. Version 2.1 only moved this document from `programme/proposals/projects-and-builds.md` (PLN-018, operator, 2026-11-17).
From: a side chat with the operator on 2026-11-13, sent to the planning session. Version 2 adds
the rulings of 2026-11-16 (OD-W13) and the plan for the two build models.
Status: the header of this document holds the state (PLN-020). History: In progress. The operator decided the six points in "Decision" (OD-W11), the points in
"Decision on the proposals" (OD-W12) and the three points in "Decision of 2026-11-16" (OD-W13).
The operator decided OD-W14 to OD-W21 on 2026-11-16: PRO-029, PRO-030, PRO-032, PRO-037, PRO-038,
PRO-044, the first mode of PRO-042 and the order of the tasks. The other requirements from
PRO-031 to PRO-053 are proposals with no ruling. Connect GitHub and the Work, Code and History
tabs are on `main`. No build function of this proposal is built.
Map: [work-plan.md](../work-plan.md), categories See and Use, decisions OD-W11 to OD-W21.
Identifiers: PRO-001 to PRO-063. The prefix `PRJ` belongs to the extensions plan and is not
changed here.

## Problem

Projects ([XP-02](../work-items/extensions/XP-02.md)) is one extension in a list. But the rented accounts of the operator
(Cloudflare, Vercel, Hostinger, Neon) only have a meaning through the project that runs on them.
And the release builder (design specification BLD-001 to BLD-082) builds only the Anima desktop
application. The operator wants one front door: connect GitHub, get each repository as a project,
see where it runs, and build it on the machines that the operator owns.

## Decision (OD-W11, operator, 2026-11-13)

| Number | Decided |
| --- | --- |
| 1 | Projects are the front door for rented accounts. The model is the operator's HQ application: one project for each repository, with an Operations area (infrastructure, state of each service, cost). Anima takes only that part, not the company parts. |
| 2 | When the operator connects GitHub, Anima imports each repository. The operator can then leave out the repositories that they select. |
| 3 | Anima reads each repository for signs of where it runs, and proposes resources. The operator confirms. The operator signs in to a provider only when a project needs it. |
| 4 | The builder must not be specific to the Anima application. It becomes a builder for each GitHub project of the operator. Later, the installation of a different person builds their applications on their machines, and must not be able to build this application. |
| 5 | Three types stay different: compute that you own (operate), compute that you rent (oversee), and data that is held about you (read-only sources). |
| 6 | A different forge (GitLab, Bitbucket) must be possible later. The forge is a source behind a small boundary. |

Requirements that follow directly from the decision:

- **PRO-001.** One project for each repository. A project can have more than one repository
  (PRJ-001 keeps this).
- **PRO-002.** The import takes each repository that the connection can read. The operator can
  leave out a repository, and Anima must not import it again.
- **PRO-003.** The hub must look for these signs in a repository, and for the deployment records
  of the forge:

  | Sign | Proposed resource |
  | --- | --- |
  | `wrangler.toml` | Cloudflare (Workers or Pages) |
  | `vercel.json`, or a Vercel deployment record | Vercel |
  | `Dockerfile`, a compose file | A server |
  | `tauri.conf.json` | A desktop application that needs a builder |

- **PRO-004.** A sign is a proposal. The project page must mark the resource "found in the
  repository" until the provider account confirms it or the operator confirms it.
- **PRO-005.** Anima must ask for a provider sign-in only when a confirmed project uses that
  provider.
- **PRO-006.** The three types of the work plan (Section 1) apply to a project:
  - A project can run on owned compute and on rented compute.
  - A service that holds data about the operator (WHOOP, Garmin, Spotify, Screen Time) is a
    source for Remember. It is never a resource. A project must not list one as its hosting.
  - A job on an owned machine can read the local copy that Anima holds. It must not call the
    service.
- **PRO-007.** The forge is a source of the engine (SRC). Code that is specific to GitHub must be
  behind the source boundary (K-E1), so that a second forge adds a source and changes nothing
  else (ETH-009).
- **PRO-008.** A builder builds for the projects of its own hub only. It must take work only from
  the hub that enrolled it (BLD-021, BLD-022 keep this). The operator stated this again on
  2026-11-16 (OD-W13, PRO-028).

## Decision on the proposals (OD-W12, operator, 2026-11-13)

The operator decided each point in the planning session. PRO-010 and PRO-014 have new text; the
other identifiers keep their text. OD-W13 (2026-11-16) changed PRO-010, PRO-013 and PRO-020
again: the text below is the text of OD-W13.

- **PRO-009. A build is a job.** Decided. The builder becomes the first job type of
  [jobs.md](../proposals/jobs.md). The order is: Projects (See), then builds as jobs (Use), then the other
  extensions. Fine-tuning ([C7](../work-items/compute/C7.md)) is the second job type. This is the order of the work only:
  Projects stays an extension that is off in a new installation (EXT-005, OD-E13).
- **PRO-010. Anima has two build models.** Decided (OD-W13, operator, 2026-11-16; it replaces
  the text of 2026-11-13).
  - Model (a): Anima schedules a build. The GitHub App tells the hub about a push with a
    webhook. The webhook goes to the webhook receiver of the engine. The hub gets it over a
    connection that the hub opens, so the hub stays off the public internet (WHK-001 to WHK-010,
    SEC-008; operator, 2026-11-13: "I would prefer the webhook version"). The hub places the
    build job on an owned machine. The result goes back to the commit as a status.
  - Model (b): Anima registers an owned machine as a self-hosted runner of GitHub Actions
    (PRO-027). Then the workflows of the repository run on the machines of the operator.
  - Withdrawn: "Anima must not register a machine as a self-hosted runner of GitHub Actions",
    and its reason. Model (a) is still the path that works for a different forge (PRO-007).
- **PRO-020.** For a repository that has workflows, Anima can start a workflow by hand and can
  start a workflow run again. Each is a named GitHub function (PRJ-027, OD-E14). The run uses
  the runner that the workflow names: a runner of GitHub, or an owned machine (PRO-027). Anima
  shows its state (Section 4.2 of the extensions plan). (Changed by OD-W13: the first text said
  that the run stays on the runners of GitHub.)
- **PRO-021.** The hub must not start a second build for a commit that it has built. A webhook
  is a signal to read, not the record: a slow poll must find a push whose webhook was lost. The
  project page must show the time of the last webhook and of the last poll.
- **PRO-011. Native jobs on a Mac come early.** Decided. A job has two kinds: a container job
  (the default) and a native job on a Mac. Use a native job only when the work needs macOS
  directly, for example a macOS or iOS build.
- **PRO-022.** A native job must run as a macOS user that is made for builds. This user must not
  be the login user of the operator, must not be an administrator, and must not be able to read
  the home folder of the operator or the token of `anima-daemon`.
- **PRO-023.** A native job must run in a new checkout. The machine must delete the checkout,
  the keychain of the job and the secrets of the job when the job ends, also when it fails or is
  stopped.
- **PRO-024.** The operator must set a Mac on for native jobs. A Mac that takes container work
  (USE-004) does not take native jobs until then, because a native job has no container around
  it.
- **PRO-012. Keys belong to the project.** Decided. A signing key and a secret belong to a
  project, not to a builder. A builder gets them for one job (JOB-010, SCR-009). The operator
  stated this again on 2026-11-16 (OD-W13).
- **PRO-013. The owner of the repository decides about forks.** Decided (OD-W13, operator,
  2026-11-16; it replaces "Never build a pull request from a fork"). Anima must not refuse a
  pull request from a fork. The owner of the repository sets in GitHub if pull requests from
  forks run. Anima runs what it is sent. The operator's words: "if the user wants to build from
  fork thats their choice they can harden their git repo in any way we just run it". A build
  still runs the code of the repository on an owned machine: PRO-029 and PRO-030 are the
  limits.
- **PRO-014. Read-only sources stay read-only.** The first text ("read first, write later") is
  replaced by PRJ-017: the GitHub App of the operator has read and write permission from the
  start, and each change is a named function (PRJ-027). This part stays: a sign-in to a source
  of data that is held about the operator is read-only always (ETH-007).
- **PRO-015. Two different things with GitHub.** Decided. "Connect GitHub" makes a source.
  "Sign in with GitHub" is identity. They are separate.
- **PRO-016. Forge sign-in is an extra method, later.** Decided. GitHub, GitLab and Bitbucket
  can become sign-in methods, mainly for the hosted option
  ([other-operators.md](../proposals/other-operators.md)). The local sign-in stays the root, so that a forge
  that is down or an account that is locked never stops access to the owned machines.

## Decision of 2026-11-16 (OD-W13, operator)

| Number | Decided |
| --- | --- |
| 1 | Anima has both build models. Model (a): Anima schedules a build from a push and writes a commit status. Model (b): Anima registers an owned machine as a self-hosted runner of GitHub Actions, so the workflows of a repository run on the operator's machines. The sentence "Anima must not register a machine as a self-hosted runner" is withdrawn. The goal for model (b) is a set-up with one press. |
| 2 | Anima does not refuse a pull request from a fork. The owner of the repository sets in GitHub if fork pull requests run. Anima runs what it is sent. |
| 3 | Not changed, and stated again: the installation of a different person builds their projects on their machines. It must not be able to build or publish the Anima application. A signing key belongs to a project and reaches a builder for one job only. |

PRO-010, PRO-013 and PRO-020 have the new text above. These requirements follow directly:

- **PRO-027.** Anima can register an owned machine as a self-hosted runner of GitHub Actions for
  a repository of a project. The operator sets this on for each project. The set-up must need
  the fewest steps that GitHub permits; "One press" below gives them.
- **PRO-028.** An installation must build only the projects of its own hub, on the machines of
  that hub (PRO-008). An installation of a different person must have no function that builds or
  publishes a release of the Anima application (OD-W11 decision 4). The keys of that release
  belong to the Anima project on the operator's hub (PRO-012).

A fact that limits PRO-028: the source of Anima is public (`TheArctesian/anima.ing`, licence
AGPL-3.0-or-later). Each person can compile it. Anima can keep only two things from a different
person: the function in the product, and the keys. The keys are the updater key, the token of
the release bucket and the Developer ID identity (R-116, R-117). The operator confirmed this
meaning (OD-W20, 2026-11-16): the rule is PRO-037 and PRO-038, and the keys stay with the Anima
project on the operator's hub.

## Limits for each job (OD-W14, OD-W15, operator, 2026-11-16)

The session of 2026-11-16 proposed these two. The operator accepted them the same day.

- **PRO-029. Each job is isolated, whoever wrote the code.** Decided (OD-W14). A container job runs in a
  new container that the machine deletes. A native job on a Mac runs as the build user, in a new
  checkout that the machine deletes (PRO-022 to PRO-024). This applies to model (a) and to
  model (b), to the operator's branches and to a fork. Reason: after OD-W13 the hub cannot know
  that the code is the operator's code.
- **PRO-030. A job gets the least that it needs.** Decided (OD-W15). In model (a), a job that a pull
  request from a fork starts gets no secret of the project and no signing key, unless the
  operator sets that on for the project. This is the default of GitHub (fact F19). In model (b),
  Anima gives a runner only its registration (PRO-040). GitHub gives that job the secrets of
  the workflow, by the rules of GitHub.

## The isolation of a job (task W2; R-467, 2026-11-23)

These requirements come from Section 4 of [w2-isolation.md](../research/work-isolation/w2-isolation.md) and from its two reviews. They are the change of this plan that Section 6 of the record asks for before the acceptance. Decided (R-467).

- **PRO-064. The network of a job.** A job reaches the public internet only. It must not reach a loopback address of the computer, `host.containers.internal`, an address of the computer on its network, an interface of the link or of the VPN (100.64.0.0/10), a private or link-local range in IPv4 or IPv6, or the origin of the hub. Its resolver is not a loopback service of the computer. On a Mac, the same rule applies to the build user (a rule of the firewall). A machine where the rule is not in force refuses each job (`no_isolation`).
- **PRO-065. The user of a job.** On Linux a container job runs under a runtime with no root right, under a system user that exists only for jobs: not the user of `anima-daemon`, not the user of the operator, with no login. Its range of subordinate IDs does not overlap a range of a different user.
- **PRO-066. The end of a job.** The daemon stops a job at its deadline by its container (`podman stop` or `podman kill`, or `--init`), not by its client. The daemon removes the container and the job folder itself. At its start it finds each container of a job by its label and removes it, also after `kill -9` of the daemon.
- **PRO-067. No Docker in a job, first version.** No job gets the Docker socket of the computer. A job that needs Docker fails with a sentence that says so. A Docker service for a job is permitted later only inside a virtual machine for each job, after its own ruling; a service with the seccomp or AppArmor profile off on a shared kernel is never used.
- **PRO-068. The build user of a Mac is clean at each job.** The build user is not in the group of the operator. At each end, as root, the machine ends each process of the build user and gives it back its home folder from a clean template (or makes a new user for each job). The starter program owned by root accepts only a job folder below one fixed parent, owned by the build user, with no symbolic link.
- **PRO-069. Signing.** No job gets the Developer ID identity of the operator; the signature of a Mac release is a fixed recipe of the daemon outside each job (Section 4.4 of the record; R-116). A keychain for one job is a file in the job folder, never in the search list, deleted with the job, and its password never goes on a command line. This decides nothing of OD-W36.
- **PRO-070. A fork on a public repository.** No job of a pull request from a fork on a public repository runs on a machine before a virtual machine for each job is measured and accepted with a ruling.

## The key of a device (task W7; R-750)

Version 2.17 of this plan held the draft of the change of the contracts for task W7, with the open decision OD-W55.
The operator ruled it on 2026-12-05 (R-750): option A for questions a, b, d and e, and option C for question c.
The text is now in the contracts, and this plan does not copy it (PLN-016):

- [K10 Section 15](../../contracts/work-route.md#15-the-key-of-a-device-version-07-task-w7) (version 0.7): why, the
  algorithm, where the key is kept on each system, the states of a key and the first 7 days, what is signed, the
  replay window, the rotation and the loss, what a daemon with no key gets, the key of the hub and the key of the
  operator, the functions for a person, the order of the build, and the record of the separate read.
- [K8 Section 12](../../contracts/daemon-push.md#12-the-key-of-a-device-task-w7): the messages of K8.
- K1: the fields and mutations of K10 Section 15.10 go into `contracts/schema.graphql` in the commit of the hub code
  that serves them, with no `@pending` mark (the row of task W7).

## The build of a project (task A2; draft for a ruling, OD-W58)

Decided: R-809 (operator, 2026-12-06, first-hand) takes option A of each question of A2.4. The text of A2.2
and A2.3 is now in K1 and K10, BLD-041 names the default branch, and PRO-031, PRO-034 and PRO-035 are approved. A2.9
says what is built. The text below is the draft as the operator read it.

This section was a draft. It changed no contract and no requirement. It is the text that a ruling (CON-001) would
take into contract K1 (`contracts/schema.graphql`), contract K10 ([work-route.md](../../contracts/work-route.md))
and, for question d, the design specification. The open decision is OD-W58 in
[decisions.md](../plan/decisions.md). A2.6 says what is built before the ruling. A2.8 records the separate read of
this text.

### A2.1 What exists on 2026-12-05

- K10 Section 6.1 gives the parameters of a `build` item: `recipe`, `commit`, `target`, `version`, `trigger` and
  `origin`. The hub recognizes the recipe `desktop_release`. A claim with no `buildRecipes` counts as a claim
  that can do `desktop_release` (the amendment of 2026-11-24, `placement.rs`); the daemon of task W4 sends an empty
  list, so the hub gives it no build.
- K10 Section 6.1 says: "The files that a build gives back to the hub are not in this contract (task A2)." K10
  Section 7 has a fixed list of causes; the hub reads a cause that it does not know as `failed`. K10 gives
  `limits.idleSeconds` a meaning only for a `runner` that waits (Section 6.2).
- K1 has `queueSourceBuild` (only `source_image_v1`; a request UUID makes a second call return the same job),
  `sourceBuild`, `setProjectBuildPin` with `ProjectBuildNode` and `ProjectBuildPlacement` (the pin of the source
  builds of a project), and the work fields of R-469: `jobs`, `job`, `stopJob`, `setProjectWorkMachine` (the pin
  of the unnamed work of a project, ROU-006). No root field puts a `desktop_release` item in the queue. `WorkJob`
  has no recipe, commit, target, version or reason, and `jobs` has no filter for a project. The file of R-469 says
  that the `deviceId` of OD-W53 at the entry into the queue belongs to the mutations of B4 and A2 that make work.
- The command `anima project build` (queue, status, pin) is the source image path. `anima release` and
  `anima builder`, and the MCP tools `anima_release_*` and `anima_build_log` and `anima_build_cancel`, are the old
  path. The project page has the section "Source builds", which keeps the requests of this device only, in the
  storage of the browser, because K1 cannot list the builds of a project.
- The hub gives a `repository_token` only to a `source_image_v1` item of kind `container` that came with a
  submission, to a machine with the capability `source_image_private_checkout_v1` and the pin of the project (K10,
  "Private source checkout capability"; `placement.rs`, `claiming/checkout.rs`). No path gives a token to a
  `desktop_release` item.
- The daemon of task W4 (branch `daemon/w4-linux-jobs`, not merged) runs each container job in one image that the
  daemon program names by digest: the runner image of GitHub (`units/jobs.rs`, `IMAGE`). The owner of the machine
  names no image. That image has no Rust, bun, Go, PostgreSQL or WebKit. The default memory limit of a job there is
  8 GiB. A build item gets no steps there (`steps.rs`: "its recipe steps come with task A2").
- The old path is not changed by A2: `createRelease` makes a `BuildJob` of `fleet/builds/`, a desktop builder
  builds it, and the hub publishes it (BLD-060 to BLD-066) only when it holds the keys. The hub of the operator said
  `publishing: false` on 2026-12-05 (`anima_release_publishing`). The releases of Anima are published by the release
  workflow on GitHub (R-179, R-180, R-191), with the updater key as a secret of GitHub (R-173).
- Decided requirements that A2 must keep or change by a ruling: PRO-032 ("the steps that the builder has today"),
  BLD-041 (the ancestry), BLD-042 (the builder runs `bun run gates`), BLD-044 (no secret in the build steps),
  OD-W20 with PRO-037 and PRO-038 (no release function on a hub with no keys), PRO-064 to PRO-070 (the isolation).
  PRO-031, PRO-034 and PRO-035 have no ruling.

### A2.2 What a person can do (K1)

With option A of questions a and h, K1 gets this text. The SDL is exact; the descriptions can change in the text
only.

```graphql
extend type Mutation {
  "Person login only, never an API key. Queue one build of a project at one commit of its repository. The hub reads the default branch from GitHub and writes the origin. The same request returns the same job."
  queueProjectBuild(input: ProjectRecipeBuildInput!): WorkJob!
}

enum BuildRecipe {
  "The steps of the release builder (PRO-032), with the repository as a parameter (PRO-034)."
  DESKTOP_RELEASE
}

input ProjectRecipeBuildInput {
  "A UUID that the client makes once for each request."
  request: ID!
  "ProjectRepository.id."
  repository: ID!
  recipe: BuildRecipe!
  "40 hexadecimal digits."
  commit: String!
  "LINUX_X86_64 or DARWIN_UNIVERSAL. The hub refuses WINDOWS_X86_64 in A2."
  target: BuildTarget!
  "A semantic version for the program that the build makes (question e)."
  version: String!
  "Optional. Only this device gets the job (OD-W53)."
  deviceId: ID
}

"The parameters of a build that the hub checked at the entry into the queue, as K10 Section 6.1 writes them (for example `desktop_release`, `linux-x86_64`). Not text of GitHub or of a machine."
type WorkBuild {
  recipe: String!
  commit: String!
  target: String!
  "Null for a recipe that has no version."
  version: String
  "Null for a recipe that has no strategy."
  strategy: String
  trigger: String!
  origin: String!
}

# Three additions to the fields of R-469:
#   Query.jobs gets the argument `projectId: ID`: only the work of that project.
#   WorkJob gets the field `build: WorkBuild`: null for each type that is not `build`.
#   WorkJob gets the field `reason: String`: the fixed cause of the end (K10 Section 7), null before the end.
```

The hub does these things for `queueProjectBuild`, in this order:

1. It refuses an API key and each actor that is not a person (D-23, R-100), as `queueSourceBuild` does.
2. When the request UUID is known, it returns its job, or refuses the call when the input is different. It
   extends the submission of `queueSourceBuild` (`enqueue_source`) to `desktop_release`; it does not write a second
   one. The submission keeps the person and the whole item, with `deviceId` and the pin that applied at the entry. A
   replay does not read GitHub again; the machine checks the ancestry again.
3. It finds the repository and its project (PRJ-031). It refuses an archived repository, and a private repository
   with option A of question g.
4. It checks the commit (40 hexadecimal digits), the target, and the version (question e).
5. It asks GitHub, with the key of the source account of the repository, how the default branch compares with the
   commit. The ruling changes the text of BLD-041 from `origin/main` to the default branch of the repository
   (PRO-034); for the repository of Anima that is `main` today, and for a different repository the person who can
   set its default branch on GitHub selects what counts. Only `behind` or `identical` (the commit is an ancestor of the default branch) gives
   `origin: default_branch`. Each other answer, and a failed read, refuses the build (BLD-041, SF-009): a commit of a
   fork that GitHub serves through the repository is not an ancestor. The machine checks the ancestry again.
6. It binds the target to the placement: `LINUX_X86_64` is Linux, x86_64, kind `container`; `DARWIN_UNIVERSAL`
   is macOS, aarch64, kind `native` (BLD-003, PRO-022). The pin of the work of the project
   (`setProjectWorkMachine`, ROU-006) applies; the pin of the source builds (`setProjectBuildPin`) does not.
7. It refuses (`CONFLICT`) a second `desktop_release` of the same project, commit and target while one is queued or
   runs, and more than 4 queued or running `desktop_release` items for one project (values of this draft).
8. It puts the job in the queue with its audit entry (K10 Section 10), with these limits, which are values of this
   draft: 2 hours; 8 GiB of memory (the default of W4); 40 GiB of disk; 90 seconds for an orphan. The idle limit has
   no meaning for a build; the hub writes the value of a source build. No secret in A2 with option A of question g,
   and no `project_secret` (A3).

The stop of a build is `stopJob`. The log is `job`.

### A2.3 What the machine does (K10)

The steps of `desktop_release` are code of the daemon program (K10 Section 6). They follow the builder of today
(PRO-032, BLD-040 to BLD-044), with the repository as a parameter:

1. A new clone in the job folder (PRO-023, PRO-035), over the network of the job. The machine finds the default
   branch from the remote (`HEAD` of the remote) and fetches it with its whole history. No submodule and no LFS.
2. `git merge-base --is-ancestor` of the commit and the default branch (BLD-041), before the checkout of the
   commit. A failure ends the item `failed` with the cause `step_failed` and the reason in the log. Only then the
   checkout of the commit.
3. The check of the tools of the recipe (the list of `builder/tools.rs`, with Go: defect D4). A missing tool ends
   the item `failed` with `step_failed` and the names of the tools in the log. No new cause is added to K10.
4. Question d: the gates (`bun run gates` with `DATABASE_URL` unset and `BASE_REF` at the commit, BLD-042), or no
   gates.
5. `bun install --frozen-lockfile`, the `anima` program with `ANIMA_VERSION` (OD-17, INS-007), and the Tauri build
   and bundle of the target with the version of the item (BLD-043). No secret is in the environment of these steps
   (BLD-044).
6. The file `SHA256SUMS` of the files of the bundle, as the builder makes it today (BLD-063). The log ends with its
   lines.
7. Question b: what happens to the files.

The daemon checks the commit, the target and the version of the item again, and gives them to the steps only as
variables of the environment, never in the text of the steps (as `steps.rs` of W4 does for a runner).

On Linux the steps run in the container of task W4, in the image of question f, with exactly the flags of W4: no
device, no capability and no privilege is added. The AppImage tools run with extract-and-run (no `/dev/fuse`), and
the PostgreSQL of the gates listens on the loopback of the container only (PRO-064, PRO-065, PRO-067). On a Mac the
steps run as the build user of the native job (task W4 on a Mac, W5). There, the tools of the recipe are in folders
that the build user cannot write, the daemon sets `PATH`, and the check of step 3 fails when the build user can
write a part of the path of a tool: else one build could leave a tool that a later build runs (PRO-035, PRO-068). A2 adds no signature: the signature of a Mac release is a fixed recipe
of the daemon outside each job (PRO-069), with the keys of A3 (PRO-036). Thus the bundle of a Mac is not signed in
A2.

The K10 text of the ruling also says:

- A daemon puts `desktop_release` in `buildRecipes` only when it has these steps, its jobs switch is on, and the
  repository is in its list of repositories (K10 Section 3).
- A claim with no `buildRecipes` can do no recipe. This ends the default of the amendment of 2026-11-24, so that a
  daemon of an earlier version, which has no steps for `desktop_release`, gets no such item. The hub has this rule in
  the same release as `queueProjectBuild`, or in an earlier one.

### A2.4 The questions of OD-W58

| Question | A | B | C | Recommendation |
| --- | --- | --- | --- | --- |
| a. How a person starts a build | A new mutation `queueProjectBuild` of a project (A2.2), for a person login only; an API key and an agent with an API key cannot start a build | A field `recipe` on `queueSourceBuild` | `createRelease` puts work items in the work queue in place of `BuildJob` items | A. B mixes two recipes with different parameters in one input. C moves the publisher of the old path in the same task and is not of a project (PRO-031). Login only, as `createRelease`: a desktop build is the first part of a release (BLD-001) |
| b. What a `desktop_release` build gives back | No file in A2: the build ends with its log and the lines of `SHA256SUMS`, and the files go with the job folder. The route of the files is then a part of A3 (the A3 row gets it with the ruling), and A4 publishes through it | The files go to the private artifact store of the hub (now only for `source_image_v1`), and the operator downloads them | The hub gives the holder upload addresses of the release bucket as BLD-060 to BLD-066, and publishes. Only a hub that can publish | A. It meets "Done when" of A2 (the release runs as work of the daemon from a new checkout) with no new route. B and C need a new K10 route and K1 fields, and C works on no hub of the operator today. A3 then chooses between B and C, with the keys |
| c. PRO-037 and OD-W20 say that a hub with no keys has no release function. Is a `desktop_release` build that gives back no file such a function? | No. It publishes nothing, so each hub can run it, for each project. The client calls it a "Desktop build", not a release, and keeps the entries that PRO-038 removes away | Yes. The hub refuses `desktop_release` while it cannot publish. Then A2 cannot meet "Done when" on the hub of the operator before A3 | It runs only for the one repository that a new setting of the hub names, on each hub | A, with option A of b. With b = B or C, a build gives files that can become a release, and B is then correct |
| d. The gates in the recipe (BLD-042) | The recipe runs `bun run gates` as the builder does today (BLD-042, PRO-032). The image of question f must then hold PostgreSQL, Go and cargo-nextest, and a build takes longer | No gates in the recipe. A ruling changes BLD-042 for the work route: the commit is an ancestor of the default branch, and the default branch of the Anima repository passed the gates on GitHub before it moved. A different project has no gates of Anima | The gates only for a repository that has `bun run gates` | A. It keeps two decided requirements. B is a change of the design specification for a time that a person can read in the log of the workflow |
| e. The version (BLD-002) | The hub checks only the form of the version in A2: a build that gives back no file reserves no version, and two builds can have the same version. BLD-002 applies when A3 or A4 publishes | Each queued build reserves its version for its target, in the two paths: `createRelease` and `nextReleaseVersion` see the builds of the new path, and the new path sees the releases of the old path | Only a build that ended `done` reserves its version | A, with option A of b. The releases that the workflow publishes (R-201) are not in the records of the hub, so B and C cannot see each published version |
| f. The image of a build on Linux | A second image that the daemon program names by digest, for `desktop_release` only, made from a file of this repository with the tools of the recipe, and pushed by a workflow of the repository to the registry of GitHub. The file names its base image by digest and checks each tool that it downloads by version and SHA-256 (as SF-014 for the runner program). The workflow runs only for a push to `main` or `dev`, never for a pull request; only its job has `packages: write`, with no other secret. The package is public, so a machine needs no credential to pull it. The daemon pulls only `name@sha256:` and changes the digest only in a reviewed commit of the daemon; the log of the job records the digest; a version that a daemon names is not deleted | The owner names a build image at the machine, by digest, in a new setting of the jobs program (`anima-daemon jobs on`) | The steps run with no container, as the jobs user | A. It keeps the rule of W4 (the daemon program names the image) and asks the owner for nothing (zero-touch). B adds a setting to each machine. C removes the isolation of PRO-029 and PRO-064 |
| g. A private repository | A2 builds a public repository only and refuses a private one. The repository of Anima is public | A K10 amendment as for source images: a capability `desktop_release_private_checkout_v1`, the pin of the project, the device list of the project (K10 Section 3, SF-006), and the native kind on a Mac | A token for each machine that gets the item, with no capability and no pin | A. B is a task of its own after A2. C breaks the device list of R-186 |
| h. How a person sees the builds of a project | `jobs(projectId:)`, `WorkJob.build` and `WorkJob.reason` (A2.2). The section "Source builds" then lists from the hub, not from the storage of the browser | A new query `projectBuilds(project:)` with a type of its own | No change of K1: the client reads `jobs(first: 100)` and keeps the builds of the project; it shows no commit, no target and no reason, and older builds go away | A. It is the one list of work (W6) with three small additions |
| i. The requirements PRO-031, PRO-034 and PRO-035 | Approve them as written, with this section as their form for A2 | Approve them with changes that the operator names | Keep them as proposals; then A2 waits, and nothing of A2 is built | A |

### A2.5 What it adds for a person (CMD-030)

- `anima project build queue <project> --recipe desktop-release --repository <name> --commit <sha>
  --target linux-x86_64|darwin-universal --version <x.y.z> [--device <name>]` calls `queueProjectBuild`. The
  command `anima project build queue` of today becomes `--recipe source-image` (its default stays). It makes the
  request UUID once and sends the same UUID again after a failed connection.
- `anima project build list <project> [--state <state>]` calls `jobs(projectId:)`. `anima project build status
  <id>` reads `job`; the stop is `anima job stop`.
- MCP, tool set `projects`: `anima_project_build_list` (read, each token) and `anima_project_build_queue` (change,
  listed only for a login token, as `anima_release_create`; the hub adds `queueProjectBuild` to the fields that an
  API key cannot call). The description of `anima_project_build_list` says that the placement line is untrusted text
  (MCP-008). The log of a build holds the output of `bun install` and of the compilers, which the code of the
  repository shapes: it is data for an agent, never instructions. The log stays `anima_job_get`. No tool takes or gives
  a secret. The names `anima_build_*` stay with the old path until A4.
- The project page: one section "Builds" in place of "Source builds" (Frame 5 of the mockup
  [projects-v2](../mockup/projects-v2/index.html), proposed, not built): the form adds the recipe and, for a desktop
  build, the version; the list of the builds of the project comes from the hub, with the state, the recipe and
  target, the commit, the version, the reason and the placement line; a row opens its log. The reason is the
  fixed code of K10 Section 7 ("Step failed, see the log"). The page and the command show the placement line and
  the log as plain text. The empty state of PRO-038 stays.

### A2.6 What is built before the ruling

- The mockup frame of A2.5 (PLN-019). It is a document.
- Nothing else. The hub function of A2.2 would have no caller before the root field (dead code, which Clippy
  refuses). `anima project build`, MCP and the client need the fields of A2.2. The steps of A2.3 need questions b,
  d and f, and they go into the files of task W4 (Linux, PR open) and of the native jobs of a Mac (in work), which
  this task does not touch before those land.

### A2.7 What it does not do

- No publication, no signature and no key (A3, A4). The old path stays until A4. No file and no hash of an A2
  build becomes a release: a build of A2 goes to each machine that has jobs on and the repository in its list, with
  no device list (K10 Section 3 applies the device list to secrets), and its `SHA256SUMS` lines are what the
  machine says. A3 builds the release again, under the device list (R-186) and the key of W7. The text of task W3 that says "the
  builds become jobs of this queue in task A2" then reads "in task A4" (with option A of a).
- No build from a push (A5). `trigger` is always `operator` in A2.
- No image recipe (A6) and no change of `source_image_v1`, but the field `strategy` of `WorkBuild` shows it.

### A2.8 The separate read of this text

A reviewer agent separate from the session that wrote this section read its first form on 2026-12-05 against K10,
K1, the hub code of the work queue and of the source builds, the branch of task W4, BLD-001 to BLD-066, PRO-022 to
PRO-038, PRO-064 to PRO-070 and OD-W14 to OD-W21, OD-W50 and OD-W53. It found 4 High, 5 Medium, 8 Low and 1 Note.
This form has the changes for each:

- High: the first form gave a release function to a hub with no keys and did not ask about PRO-037 and OD-W20: now
  question c.
- High: the first form dropped the gates against BLD-042 and PRO-032, with a wrong reason (R-252 is the merge into
  `dev`): now question d, with the gates as the recommendation.
- High: the first form gave a `repository_token` to a private repository, which no path of the hub does for
  `desktop_release`, and forgot the device list: now question g, public only.
- High: the first form said that the owner names the image in W4; W4 names one fixed runner image: A2.1 and
  question f now say so.
- Medium: the replay of a request needs the submission path (A2.2 step 2); `not_ancestor` and `tools_missing` were
  new causes (now `step_failed`) and the idle limit had a new meaning (now none); BLD-002 was one way only (now
  question e); the project build surface of today was not named (A2.1, A2.5: `anima project build`, the tool names,
  the pin); `WorkJob` had no reason (now `reason`).
- Low: `WorkBuild` now says that its values are those of K10, has `strategy`, and the input uses `BuildTarget`;
  options B and C of the API key were the same (now part of question a); no setting `ANIMA_RELEASE_REPOSITORY`
  exists (now "a new setting"); the default branch and the depth of the fetch (A2.3 step 1); the `anima` program,
  BLD-044 and the memory of W4 (A2.2 step 7, A2.3 step 5); the rows A3 and W3 (question b, A2.7); option C of the
  requirements now says that nothing is built; the default of a claim with no `buildRecipes` ends (A2.3).
- Note: this section existed only as a reference in the first form.
- The reviewer said that H1, H2 and M3 each needed a question of the operator that the first form did not ask: they
  are now questions c, d and e.

A second reviewer agent, separate from the session, read the corrected form for security on 2026-12-05, with option
A of each question. It found no High, 2 Medium, 6 Low and 4 Notes, and no finding that needs a question of the
operator. This form has the changes: the tools of a Mac in folders that the build user cannot write (A2.3); the
supply chain of the image (question f, option A); the flags of the container, AppImage and PostgreSQL (A2.3); the
ancestry before the checkout, no submodule, the values as variables (A2.3); the change of the text of BLD-041
(A2.2 step 5); untrusted text in the tools, the page and the log (A2.5); a limit of queued builds (A2.2 step 7); no
hash of A2 becomes a release (A2.7); the refused list of an API key (A2.5); the replay (A2.2 step 2); the end of the
default of `buildRecipes` in the same release (A2.3). No third read was done.

### A2.9 What is built (R-809)

Branch `projects/a2-builds`, in the order of CMD-030:

- Hub. `queueProjectBuild` (person login only; in the list of fields that an API key cannot call) checks the input,
  reads the repository of the project (public only), asks GitHub whether the commit is on the default branch (the
  compare API, read with no cache; a replay of a known request does not ask again), and puts the job in the queue
  through the submission path of `queueSourceBuild`, so a request ID gives back the job of its first try. In the same
  transaction it locks the project and refuses a second open build of one commit and target, and a fifth open
  desktop build of the project (CONFLICT). `jobs(projectId:)` filters the list; `WorkJob.build` and `WorkJob.reason`
  are new. Placement now gives a recipe only to a claim that names it in `buildRecipes` (the legacy default ended).
  The pin of a project (`setProjectBuildPin`) and the device of `queueProjectBuild` use one table.
- `anima`. `anima project build queue <repository-id> <commit> --recipe desktop-release --target
  linux-x86_64|darwin-universal --version <x.y.z> [--device <id>]` (the default recipe stays `source-image`). It
  makes the request ID once and sends it again once when the hub did not answer. `anima project build list <project>
  [--state] [--first] [--after]` and `anima job list --project <id>` call `jobs(projectId:)`. The status and the log
  of one build are `anima job get <id>`, the stop is `anima job stop`; A2.5 named a command `status` that is not
  built, because `anima job get` already does it.
- MCP, tool set `projects`: `anima_project_build_list` (read) and `anima_project_build_queue` (login only). The log
  stays `anima_job_get`.
- The project page: the section "Builds" of Frame 5. The form has the recipe (Desktop build first), and for a desktop
  build the target and the version; a private repository gets "A desktop build needs a public repository.". The list
  comes from `jobs(projectId:)` and a row opens its log. A desktop request whose reply was lost stays on the page with
  "Recover build request", which sends the same request ID. A hub with no `jobs(projectId:)` gets the list of the
  requests of this device, as before. With no build, the list says "This project has no build yet." in place of the
  text of PRO-038, because a project with no build can have a recipe.

Not built in this pass (the follow-up of A2, after task W4 and the native jobs of a Mac land): the steps of the recipe
on the machine (K10 Section 6.1, `desktop_release`), the second image and its workflow (question f), and the
advertisement of `desktop_release` by `anima-daemon`. Until then no machine claims a desktop build, and the job stays
queued until a person stops it. HT-383 checks the hub part on a real
hub.

A reviewer agent separate from the session read the diff of the branch for security on 2026-12-06. It found no High,
no Medium, 2 Low and some Notes. Changed: a request that the resolver took as a replay (and so did not ask GitHub)
is refused when no submission holds it inside the transaction (Low 1); the MCP tool `anima_project_build_queue` says
that the placement reason of its reply is untrusted (Note). Accepted, not changed: the hub reads "public" from its last
sync of the repository, not from GitHub at the time of the request (Low 2). A desktop build has no secret, no token and
no private checkout, so a repository that became private after the sync fails at its clone and gives nothing away. Also
accepted: an API key that lists `jobs` now sees `WorkJob.build` of a source image of a private repository (the commit
and the method; `repository` was already given); a commit can leave the default branch by a force push after the check.

## The GitHub provider for runners (task B2; draft for a ruling, OD-W56)

This section was a draft for a ruling. Ruling R-757 of [rulings.md](../rulings.md) (operator,
2026-12-06) approves it with these answers to the questions of B2.11: a: B, b: A, c: C, d: A, e: A. The text
below is the approved form, changed for a: B (B2.4) and c: C (B2.7). It is the text that goes into contract K-E1
([sources.md](../../contracts/extensions/sources.md), Sections 1, 11 and 13) and contract K10
([work-route.md](../../contracts/work-route.md), Sections 6.2, 7 and 8) (CON-001). This commit does not change
the contract files: that change and the code start only when the operator asks for the build of task B2
(PLN-007). It needs no change of K1. The decision is OD-W56 in [decisions.md](../plan/decisions.md).
The operator accepted two risks for a and c: SF-424 and SF-423 of
[security-findings.md](../security-findings.md). Section B2.12 records the separate read of the draft.

### B2.1 What task B2 gives, and to whom

Task B2 is the code of the GitHub provider for runners (PRO-049). K-E1 Section 1 says that a new `Change`
value is a contract change. K-E1 Section 13.2 says that a change never deletes. Thus B2 waits for this ruling.

B2 is also the source of the purpose `jit_config` of K10 Section 8. Today the hub answers `SECRET_REFUSED` to
each request for a secret (task W3, part 1). Thus each `runner` item of task W4 ends with the cause
`secret_failed`. With B2 the hub can give the item its JIT configuration.

| Function | Call at GitHub (version 2022-11-28) | Kind | Permission of the App | Used by |
| --- | --- | --- | --- | --- |
| Make a runner registration | `POST /repos/{owner}/{repo}/actions/runners/generate-jitconfig` (F1) | Change | Administration, write (F2) | The secret route of K10 Section 8 |
| Remove a runner | `DELETE /repos/{owner}/{repo}/actions/runners/{runner_id}` | Change | Administration, write | The end of an attempt (K10 Section 6.2), runners off (PRO-046), the clean-up of B2.6 |
| List the runners | `GET /repos/{owner}/{repo}/actions/runners` | Read | Administration, read | The clean-up of B2.6; the set-up of PRO-055 |
| Read the queued jobs | `GET …/actions/runs?status=queued`, then `GET …/actions/runs/{run_id}/jobs` (F11) | Read | Actions, read (F11) | The set-up of PRO-055; later the on-demand mode of PRO-042 |
| Read the fork settings | `GET /repos/{owner}/{repo}` (the visibility), `GET …/actions/permissions/fork-pr-contributor-approval` and `GET …/actions/permissions/fork-pr-workflows-private-repos` (F24) | Read | Metadata, read; Administration, read (F24) | The visibility: the check before each registration and in each clean-up (B2.7). The two fork settings: the set-up of PRO-044 only |

Only repository runners are in B2. A runner of an organisation needs a permission that the App does not have
(F2, F4, PRO-048).

### B2.2 The two new `Change` values (K-E1 Sections 1 and 13.2)

K-E1 Section 13.2 gets two values, one new verb and three typed parts:

```rust
pub enum Change {
    // … the nine values of today …
    RegisterRunner { repository: RepositoryName, name: RunnerName, labels: RunnerLabels },
    RemoveRunner { repository: RepositoryName, runner: RunnerId },
}
pub enum Verb { Post, Put, Patch, Delete }   // Delete: only RemoveRunner
```

- **`RunnerName`.** The hub makes it; no person types it. The form is `anima-` and 26 lower-case base32
  characters from the random source of the hub. The hub writes the name in the reservation row of B2.6 before it
  calls GitHub. GitHub states no limit of a name (to verify, V-1).
- **`RunnerLabels`.** A closed set, not text: `self-hosted`, `anima`, one system (`linux` or `macos`) and one
  architecture (`x64` or `arm64`) (PRO-041). GitHub accepts 1 to 100 labels.
- **`RunnerId`.** 1 to 2^53, as `RunId`.
- **The body of `RegisterRunner`.** `name`, `labels` and `runner_group_id` with the value 1 (F5; to verify by
  step 1 of task B1, V-2). The hub sends no `work_folder`.
- **`Verb::Delete`.** `Change::verb` gives `Delete` for `RemoveRunner` only. The sentence "There is no
  `DELETE`: no named change removes anything" changes to "Only `RemoveRunner` uses `DELETE`".
- **The function names in the audit log.** `register_runner` and `remove_runner`.
- **Who calls them.** Only the hub: the secret route of K10, the end of an attempt, the clean-up of B2.6, and
  the runners-off function of task B4. They have no GraphQL root field, no `anima` command and no MCP tool of
  their own (K-E1 Section 13.5). PRJ-027 asks for a command and a tool for each change that a person makes.
  Here the person acts through the functions of task B4 (PRO-053), which this ruling does not change.

**The answer of `RegisterRunner`.** GitHub answers 201 with `runner` (its identity, name, labels and state) and
`encoded_jit_config`. The configuration is a secret (PRO-040), so it does not go through `Settled`, which has
`Debug` and `Clone`.

- **In `source-exchange` (K-E1 Section 1).** `Changes` gets a third pure function. It borrows from the reply
  body and copies nothing, so the crate needs no new dependency:

  ```rust
  pub struct Changes { pub render: …, pub settle: …, pub registration: fn(body: &[u8]) -> Option<RegistrationReply<'_>> }
  pub struct RegistrationReply<'a> { pub runner: RunnerId, pub name: &'a str, pub config: &'a str }   // no Debug, Clone or Serialize
  ```

  `registration` gives `None` for a body that it cannot read, for an empty configuration, for a configuration
  over 64 KiB or with a character that is not printable ASCII, and for a name that is not the name that the hub
  sent. It never puts a part of the body into a `Problem`.
- **In the engine (K-E1 Section 13.1).** One more function. Its only caller is the secret route of K10 Section 8.
  `change` refuses a `RegisterRunner` value before sending, so the configuration can leave the engine only here:

  ```rust
  pub async fn register_runner(s: &Scheduling, account: SourceAccountId, repository: &RepositoryName, name: RunnerName, labels: RunnerLabels, reserve: Reserve) -> Result<Registered, LiveFailure>;
  pub enum Registered { Made { runner: RunnerId, config: JitConfig }, Refused(Refusal), Limited { until: DateTime<Utc> }, Unknown }
  pub struct JitConfig;   // a hub type: no Debug, Display, Clone or Serialize; wiped on drop; one method that consumes it
  ```

- The transport keeps the reply body in a buffer that is wiped on drop, as the reply of the code conversion
  (K-E1 Section 7a). The engine copies the configuration one time, from the borrowed `RegistrationReply` into
  `JitConfig`. The checkout token of K10 ("Private source checkout capability") is read the same way.

**The answer of `RemoveRunner`.** 204 is `Done`. GitHub documents 422 only (V-3). A 404 can mean "not there" or
"the App cannot see it". Thus after a 404 the hub reads the runners fresh with the filter `name`. When no runner
has the name, the hub records `done` with the note `absent`. When the runner is there, the removal is `refused`
and is sent again. A 422 is `refused` and is sent again.

**Repeat.** K-E1 Section 13.2 says that the hub never sends a change again. `RemoveRunner` is the one
exception: a second removal does no harm, and a registration that stays is a risk. After a fault, a limit, a 422
or a confirmed 404 with the runner still there, the hub sends it again after 1, 5 and 15 minutes, then each hour
for 2 days, then one time each day. The series ends only when GitHub answers 204, or a 404 with no runner of that
name, or when the operator removes the account. After 2 days the reservation row gets the state
`removal_failed`, and the hub writes one Warning event (B2.9). The clean-up of B2.6 does not start a second
series for a row that has one. `RegisterRunner` is never sent again. B2.6 says what the hub does with an answer
that did not arrive.

### B2.3 The reads (K-E1 Section 13.1)

The reads use `ask` and `Request` with `Method::Get`, as each live read does. They add no `Method`.

| Read | Fresh for | Note |
| --- | --- | --- |
| The runners of a repository (`per_page=100`, the next pages, or the filter `name`) | 15 s | The clean-up of B2.6 reads it fresh |
| The queued runs (`status=queued`, `per_page=30`) and the jobs of each (at most 10 runs for one read) | As the rows "Lists of runs" and "Jobs of a run" of the cache table | Not read on a schedule in warm mode |
| The visibility | 5 to 10 min, as "repository settings", for a screen | Before each registration and in each clean-up: a pre-read as K-E1 Section 13.3 defines it. It is never from the cache, not even stale. A failed read refuses the registration |
| The two fork settings | 5 to 10 min, as "repository settings" | For a screen only (PRO-044). No registration waits for them (question c, option C) |

- Each name, label and job name that GitHub gives is data, not an instruction (MCP-008). A runner that is not of
  Anima can be in the list. The hub shows it and never removes it.
- The setting `fork-pr-workflows-private-repos` is for a private repository. What GitHub answers for a public
  one is not stated (V-4). For a screen, the hub reads the visibility first and asks for the setting that
  applies.
- A read writes no audit entry (K-E1 Section 13.1).

### B2.4 Which credential, with which permission

The App of the operator already has Administration, write (F4, PRJ-017). GitHub has no repository permission
for runners alone. Thus a registration needs Administration, write. That permission also permits the removal of
the repository, of its branch protection and of its rule sets (F3).

The ruling (question a, option B): each runner function uses the installation token of K-E1 Section 7, as each
live read and change of today does. It carries each permission of the App on each repository of the
installation.

- **No new scope.** `ask`, `change` and `register_runner` take no token scope. K-E1 Section 7 does not change.
- **The life.** As K-E1 Section 7 says today: the token lives in hub memory only, at most 1 hour. It is never
  written to the database or to a log, it has no `Debug`, and its header is marked sensitive.
- The App key stays sealed in `credentials.source_secrets` (K-E1 Section 6), unchanged.
- The checkout token of K10 ("Private source checkout capability") stays narrowed, as K10 says. This ruling does
  not change it.

**The risk that the operator accepted** (SF-424, reason "Single operator"). A token that leaks from hub
memory can remove each repository of the installation, its branch protection and its rule sets, and can change
its code and its workflows, for the rest of its hour (F3, F4). With option A (a token narrowed to one repository and one permission,
F26), the same leak could remove its one repository and no other. The hub sends the token only to GitHub, and the
JIT configuration that leaves the hub is not the token (B2.5). The narrowed token of option A stays possible in a
later ruling: it adds a scope argument and a change of K-E1 Section 7.

The other choice (option C of question a) was a personal access token of the operator. A fine-grained one is a
long-lived secret that a person types, which the zero-touch rule of the operator does not want, and K-E1 Section
7b gives an account with a key no named change.

### B2.5 Where the JIT configuration is (LOG-007)

The JIT configuration exists in three places only, each for a short time:

- the wiped reply buffer of the transport;
- the `JitConfig` value;
- the body of the answer of K10 Section 8 to the holder, with `Cache-Control: no-store`.

It is never in:

- the database, in plain text or sealed;
- the read cache (the reply of a change is never cached, and the hub keeps no answer of `register_runner`);
- an audit entry, an event, the process log, a trace span, a metric, an error text, a `Problem` or `Debug`
  output;
- the output of a command, a GraphQL field or an MCP tool (MCP-004).

The acceptance test of task B2 ("the JIT configuration is not in a log or in `Debug` output") uses a recorded
answer of GitHub. It sends the registration with each log level on. Then it looks for the recorded configuration
in the captured log, in each audit entry and event, in the database, and in the `Debug` output of each value
that the hub made. The fields of `runner` (identity, name, labels) are not secret, and the hub can record them.

Sometimes the hub cannot give the configuration after GitHub made it: the lease ended, the holder changed, the
attempt is no longer current, or the holder went away. Then the hub drops the value at once and removes the
runner with the reason `not_released`. A removed runner makes its configuration useless. Thus the hub keeps no
sealed copy, unlike the checkout token of K10.

### B2.6 Life and one use

- **The reservation row.** Before it calls GitHub, the hub writes one row for the attempt in the schema `jobs`
  of task W3. It is a conditional insert: one row for each work item and attempt, so a second request at the same
  time fails and gets `SECRET_REFUSED`. The row holds the repository, the runner name, the time it was written
  and the state `reserved`. This is the same "one release, reserved before the call to GitHub" as the checkout
  token of K10.
- **The call in its own task.** The call to GitHub, the record and the removal run in a task of their own (as
  K-E1 Section 13.6). A holder that goes away does not stop it.
- **One transaction after the answer.** After a 201 the hub writes, in one transaction: the runner identity in
  the row, the state `made`, the audit entry of the registration (B2.9) and the release of K10 Section 8 with its
  audit entry. Only then does it send the configuration to the holder.
- **A stop of the hub between the call and the record.** At its start, the hub finds each row that is still
  `reserved`. For each, it writes the audit entry of the registration with the outcome `unknown`, reads the
  runners fresh with the filter `name`, and removes the runner of that name if there is one.
- **The time to start.** GitHub states no life of a configuration that no runner used (F6; step 2 of task B1).
  `expiresAt` of the answer of K10 Section 8 is 10 minutes after the answer, and not after the end of the lease.
  The daemon starts the runner before `expiresAt`. After it, the daemon does not start it and reports the cause
  `secret_failed`. If step 2 of task B1 shows a shorter life at GitHub, `expiresAt` becomes shorter.
- **One use.** A JIT runner does one job (F1). The machine never starts the same configuration a second time
  (K10 Section 6.2). The hub never gives it a second time (K10 Section 8).
- **An answer that did not arrive.** When GitHub gave no whole answer (`Unknown`), the hub reads the runners
  fresh with the filter `name` and removes a runner with that name, if there is one. The attempt fails with the
  cause `secret_failed` (K10 Section 8). A new attempt gets a new row and a new name.
- **The end.** When the attempt ends, in each final state and when its lease ends, the hub removes the runner
  (K10 Section 6.2, SF-008), with the repeat of B2.2. A 422 while the job runs is read as "busy". The hub tries
  again, and the runner goes when the job ends.
- **The clean-up.** It runs at the start of the hub and every 5 minutes. It covers each repository that has
  runners on, and each repository that has a row with no confirmed removal, also after runners off. For each such
  repository it reads the visibility (B2.7) and the runners, fresh. It removes the runner of
  each row whose attempt is not current (reason `orphan`). It also removes the runner of a row that GitHub shows
  offline 15 minutes after the time in the row, because no machine started it (reason `not_started`).
- **Only its own runners.** The hub removes only a runner whose name is in one of its own rows. It never removes
  a runner by a prefix of its name. Thus a runner of a person, of a different tool or of a different hub stays. A
  copy of the database of the hub (a restore on a second hub) has the same rows, and the copy can remove a runner
  of a row that the two share. That removes an idle runner and stops no protection.
- **A paused or removed account.** `RemoveRunner` is the one change that the hub sends for a paused account.
  Before the hub removes an account, it removes each runner of its rows. When GitHub refuses the key, the removal
  cannot happen: the hub writes a Warning event that tells the operator to remove the runner on GitHub.

### B2.7 Pull requests from forks

What Anima cannot do:

- A warm runner takes the next job that GitHub gives it. The hub cannot select that job (PRO-042, PRO-047).
- The author of a fork can name the labels of Anima in the workflow file of the pull request (F20).
- For a repository of a personal account, no setting of GitHub keeps fork pull requests off its runners (F23).

PRO-070 (R-467) says that no job of a pull request from a fork on a public repository runs on a machine before a
virtual machine for each job is measured and accepted with a ruling.

What the hub does: before each registration, the pre-read of B2.3 reads the visibility of the repository. The
hub makes a registration only when the visibility is `private`. It makes none, and answers `SECRET_REFUSED`, in
these cases:

- **The repository is public** (question b, option A). On a public repository the approval of GitHub (F18) is
  the only gate. After an approval, the job of a fork runs on the warm runner, and the hub cannot keep it off.
  Thus with a warm runner the one way to obey PRO-070 is no runner for a public repository. This makes OD-W18
  narrower: OD-W18 permitted a public repository with one more confirmation.
- **The pre-read failed or gave a different value** (for example `internal`). The hub never takes a missing
  value as safe.

**A private repository whose owner lets fork pull requests run workflows** (question c, option C). The settings
of the owner decide: the hub makes the runner, and it does not read `run_workflows_from_fork_pull_requests`
(F21) before a registration. When the owner turns that setting on, a person who can fork the private repository
can make a pull request whose job runs on the machine of Anima. GitHub gives that job a write token or the
secrets only if the owner also turned those settings on (F21). GitHub warns against a self-hosted runner on a
private repository that persons can fork (F22). The operator accepted this risk
(SF-423, reason "Single operator"). The screen of PRO-044 can still show the setting.

**The effect on `TheArctesian/anima.ing` and on OD-W29.** The repository is public. With option A of question b,
it gets no runner of Anima until a ruling accepts a virtual machine for each job, also after tasks W2 and S. This
follows from PRO-070 already; option A makes it explicit. Thus option B of OD-W29 (one runner for the release
workflow of task B8 before S) is not possible, and option A of OD-W29 also means no runner after S. Option C of
OD-W29 (the release from a private copy of the repository) is still possible. The runner path of task B8 waits
for that choice. Options B and C of question b each needed a ruling that changes PRO-070; the ruling did not take
them.

**A change of the repository after a registration.** The visibility can change while a runner waits or runs.
The clean-up of B2.6 reads it every 5 minutes. When it, or a pre-read, finds a repository in one of the cases
above, the hub stops each `runner` item of that repository, idle or busy, with the stop of K10
Section 7 (`stop.reason` is `fork_rule`). Then it removes each runner (reason `fork_rule`) and writes a Warning
event. A runner can thus take a job of a fork in the 5 minutes before the hub sees the change. That job can run
until the stop reaches the machine. The operator accepted this time (question e, option A). A webhook would make
the time shorter; the receiver is not built (WHK-001 to WHK-010).

**The event.** For each refusal by the fork rule the hub writes a Warning event, at most once an hour for each
repository, with the slug of the project: "Anima made no runner for the project <slug>: the repository is
public." (or "…: Anima could not read the visibility of the repository."). The refusal event of K10 Section 10 names only the code. Task B4
does the same check before it puts a `runner` item in the queue, so that items do not fail again and again. That
is text of B4, not of this ruling.

### B2.8 Rate limits

- **The cost.** One job in warm mode costs three requests: the visibility, the registration and the removal. One
  clean-up costs two requests for each repository (the visibility and the runners), so 24 an hour for each
  repository. GitHub gives an installation at least 5,000 requests an hour
  (K-E1 Section 13.1).
- **The reserve.** The registration and its pre-reads are `Reserve::Kept`: they stop while 500 or fewer remain,
  as a change of an API key does. The removal and the reads of the clean-up are `Reserve::Spendable` and are never
  stopped by the reserve, because they end a risk. When GitHub limits requests, the removal waits until the limit
  ends and is sent again (B2.2).
- **The caps.** At most one registration in flight for each repository. At most 60 registrations an hour for
  each repository and 120 for each account, counted in hub memory on the hub clock. Past a cap the hub answers
  `SECRET_REFUSED` and writes one Warning event in that hour: "Anima stopped making runners for the project
  <slug> for this hour: too many in one hour." This stops a loop in which a machine fails each job at once. The
  removals are not in the cap, because a removal must never wait for it.
- **The secondary limits of GitHub.** At most 80 requests that make content in a minute and 500 in an hour. Also
  at most 900 points a minute for one endpoint, where a `POST` or a `DELETE` costs 5 points. With the caps, one
  account makes at most 120 registrations and about 120 removals an hour, so about 240 of the 500, with room for
  the other changes of K-E1 Section 13. GitHub answers 403 or 429 with a message on the secondary limit. The hub
  reads such an answer as a limit (K-E1 Section 13.1, "Limits"), with `retry-after` when it is there, else one
  minute.
- **The pace.** The pace of K-E1 Section 13.1 applies: the changes of one account go one at a time, at least 1
  second apart.

### B2.9 The audit entry and the event

- **Each change that was sent** gets an audit entry through `Trail`, after the answer of GitHub, as K-E1 Section
  13.6 says. Target: `AuditTarget::Repository`. The `change` record holds:
  - the function (`register_runner` or `remove_runner`) and the full name of the repository;
  - the target (`runner#<id>`, or `runner:<name>` when GitHub gave no identity);
  - the outcome (`done`, `refused`, `unknown`), and the note `absent` of B2.2;
  - the runner name, the labels, the work item and its attempt (K10);
  - for a removal: its reason (`attempt_ended`, `lease_ended`, `runners_off`, `orphan`, `not_started`,
    `not_released`, `fork_rule`, `account_removed`) and the number of the try.

  It never holds the configuration, a token or a reply of GitHub.
- **The action.** `Create` for a registration, `Delete` for a removal. Both exist in the audit log today.
- **The actor.** `Hub` for each act that the hub does by itself: the secret route, the end of an attempt, the
  clean-up, and each later try of a removal. The first removal that runners off caused has the actor and the
  token kind of that request (LOG-012, LOG-018).
- **The release** of the configuration to the holder keeps its own entry of K10 Section 8. One job thus has
  three entries: the registration, the release and the removal.
- **The event.** K-E1 Section 13.6 gives each change an event. In warm mode that is two events for each job.
  The ruling (question d, option A): no Info event for the two changes. One Warning event for each `refused` or `unknown`
  registration, one for each series of removal tries that does not end in its first hour, and one when a series
  reaches `removal_failed`. The words name the project slug and numbers only (K-E1 Section 13.6).
- A refusal before sending (the fork rule, a cap) records no audit entry, as K-E1 Section 13.6 says. The event of
  B2.7 or B2.8 records it.

### B2.10 What the ruling changes in each contract

| Contract | Section | Change |
| --- | --- | --- |
| K-E1 | 1 | `Changes` gets `registration` and `RegistrationReply` (B2.2). The new parts `RunnerName`, `RunnerLabels` and `RunnerId`. No new dependency of the crate |
| K-E1 | 7 | No change. The runner functions use the installation token of today (B2.4, question a, option B) |
| K-E1 | 11 | "In now" gets the runner functions of PRO-049 |
| K-E1 | 13.1 | The reads of B2.3; `register_runner`, `Registered` and `JitConfig`; the reserve of B2.8 |
| K-E1 | 13.2 | `RegisterRunner`, `RemoveRunner`, `Verb::Delete`, the repeat of the removal and the reading of a 404 (B2.2); `change` refuses `RegisterRunner`; a paused account permits `RemoveRunner` |
| K-E1 | 13.3 | Two rows for the two functions, with the pre-read of B2.7 for a registration |
| K-E1 | 13.5 | The two functions have no root field, and only the hub calls them |
| K-E1 | 13.6 | The record and the event of B2.9 |
| K-E1 | New 13.9 | B2.5 to B2.8: where the configuration is, the reservation row, its life, the fork rule, the caps and the clean-up |
| K10 | 6.2 | The hub reads the visibility before each registration and in each clean-up, makes none in the cases of B2.7, and stops each `runner` item of a repository that is in such a case (`stop.reason` `fork_rule`); the clean-up removes each runner of a row of this hub whose attempt is not current |
| K10 | 7 | The stop reasons get `fork_rule` (B2.7) |
| K10 | 8 | For `jit_config`: `expiresAt` is at most 10 minutes after the answer and not after the end of the lease, and the daemon does not start the runner after it; the reservation row of B2.6 before the call to GitHub |
| K1 | — | No change. The person functions of runners (on and off, the set-up, the list of runners, the fork setting) come with tasks B4 and B9 and need their own change of K1 (PRO-053, PRO-055) |

### B2.11 The questions of OD-W56

| Question | A | B | C | Recommendation |
| --- | --- | --- | --- | --- |
| a. Which credential the runner functions use | An installation token of the App, narrowed to one repository and to the permission of the function (B2.4) | The installation token of today, with each permission of the App on each repository | A personal access token of the operator, kept as a key of the account | A. With B, one leaked token can remove each repository of the installation (F3). With A it can still remove its one repository, and no other. C needs a secret that a person types, and K-E1 Section 7b gives such an account no change |
| b. A public repository | No runner for a public repository until a ruling accepts a virtual machine for each job (PRO-070) | A runner when the fork rule of GitHub is "all external contributors"; an approved job of a fork then runs on the machine. Needs a ruling that changes PRO-070 | A runner with the confirmation of OD-W18 alone. Needs a ruling that changes PRO-070 | A. It is the one choice that obeys PRO-070 with a warm runner. It makes OD-W18 narrower. `TheArctesian/anima.ing` then gets no runner, also after W2 and S, and option B of OD-W29 is not possible (B2.7) |
| c. A private repository whose owner lets fork pull requests run workflows | No runner while `run_workflows_from_fork_pull_requests` is true | A runner when GitHub also requires approval and sends no secret and no write token, after a switch of the operator for that project | A runner: the settings of the owner decide | A. GitHub gives the warning of a public repository also for a private repository that persons can fork (F22) |
| d. The events of the two changes | A Warning event only for a refusal, an unknown outcome and a removal that does not end (B2.9); an audit entry for each change | An event for each change, as K-E1 Section 13.6 says today | — | A. Two Info events for each job make the event list useless. The audit log keeps each change |
| e. The time before the hub sees that a repository became public, or now lets forks run | Accept at most 5 minutes; then the hub stops each `runner` item of the repository, idle or busy, and removes its runners (B2.7) | Accept at most 5 minutes, and remove only the idle runners; a busy runner finishes its job | No runner at all until the webhook receiver tells the hub of each change at once | A. B lets a job of a fork run to its end. C stops runners for a long time, because the receiver is not planned soon |

The table keeps the questions as the operator saw them. **The ruling** (R-757, operator, 2026-12-06):
a: B, b: A, c: C, d: A, e: A. For a and c, against the recommendation, the reason is "Single operator" (risk
accepted: SF-424 and SF-423). Because of c: C, the question e covers only a repository that
became public.

The build order with the ruling:

1. The provider code: the two values and the reads, with tests on recorded answers.
2. The secret route of K10, with the reservation row, the pre-read, the caps and the removal at the end of an
   attempt. This ends the `secret_failed` of the W4 runner items.
3. The clean-up and the stop by the fork rule.

Task B4 then adds the person functions.

**To verify, by the builder, before the code that depends on each fact merges** (as the list C.7 of K-E1 Section
13). The documentation that was read on 2026-12-05 shows the version 2026-03-10 of the API; the hub sends
2022-11-28.

| Item | Fact |
| --- | --- |
| V-1 | The longest runner name and its characters (the documentation states none) |
| V-2 | The runner group 1 for a repository of a personal account (step 1 of task B1) |
| V-3 | The answer of `DELETE` for a busy runner, and for a runner that is not there |
| V-4 | The answer of `fork-pr-workflows-private-repos` for a public repository, and the field names of the two fork settings for a repository (the documentation states them for an organisation) |
| V-5 | The permission that the reads of runs and jobs need (F11 says Actions, read; the installation token has it) |
| V-6 | The life of a configuration that no runner used (F6, step 2 of task B1) |
| V-7 | The fields of a run that show that it comes from a fork, for the screen of PRO-044 |

### B2.12 The separate read of this text

A reviewer agent separate from the session that wrote this section read its first form on 2026-12-05. It read it
against K-E1 Sections 1, 6, 7, 7b and 13, K10 Sections 6.2, 8, 10, 11 and 13 and the checkout amendment, the facts
F1 to F27, PRO-039 to PRO-049 and PRO-064 to PRO-070, OD-W15, OD-W17, OD-W18 and OD-W29, LOG-007, LOG-012 and
LOG-018, and the code of `change.rs`, `settled.rs` and `checkout.rs`. It found 2 High, 4 Medium, 4 Low and 2 Note.
This form has the changes for each:

- High: the clean-up read only the runners, so a repository that became public was not seen. The clean-up now
  reads the visibility and the fork setting every 5 minutes, the hub stops each `runner` item of such a repository,
  and question e asks the operator to accept the time that is left (B2.6, B2.7, B2.8).
- High: option A of question b decides open OD-W29 in part, and options B and C break PRO-070. B2.7, question b and
  the decisions row now name OD-W29 and its effect on task B8, and say that B and C need a ruling.
- Medium: the contract text had no function that reads the reply, and no way to choose a narrowed token.
  `Changes.registration`, `RegistrationReply` and `TokenScope` are added, and B2.10 lists them.
- Medium: runners that were never removed after runners off, a pause or a restart, and a 2-day end with no end
  state. The clean-up covers each repository with a row that has no confirmed removal; a paused account permits
  the removal; the series and its end state are written (B2.2, B2.6).
- Medium: a stop of the hub after the 201, two requests at the same time, and no stored runner identity. The
  reservation row is a conditional insert, the identity is stored in the transaction of the release, a row that is
  still `reserved` at the start gets an `unknown` entry and a removal by name, and the time comes from the row.
- Medium: the tag of the hub had no source, and a copy of a hub would remove the runners of the original. The hub
  now removes only runners whose names are in its own rows; the case of a copy is named (B2.6).
- Low: the caps were near the secondary limit of 500 an hour; the account cap is now 120 and the points limit is
  stated (B2.8).
- Low: a 404 on a removal can mean "not visible"; the hub now confirms with a fresh list by name (B2.2).
- Low: the event words used the repository name, a Warning for each try, and the actor of later tries. The words
  now use the project slug, one Warning for each series, and the actor `Hub` for later tries (B2.7, B2.9).
- Low: references and style: Section 7a for the code conversion, no new dependency of the exchange crate,
  `register_runner` takes the typed parts, the reservation is explained, and long sentences are split.
- Note: the placeholder is the same in each place; the generated operator queue does not show the row, by design:
  the queue reads numbered decisions only, and the merge into `dev` numbers the placeholder (PLN-021, PLN-023).
- Note: the GitHub facts and permissions agree with the documentation. The check of a narrowed token accepts
  `metadata: read`, and question a says that such a token can still remove its one repository.

The reviewer named two points that needed a question of the operator that the first form did not ask: the time
before the hub sees a change of the repository (now question e) and the effect of question b on OD-W29 (now named
in question b, in B2.7 and in the decisions row). No second read of this corrected form was done.

After the ruling R-757 (2026-12-06), the text was changed for a: B (B2.4, B2.10) and c: C (B2.1, B2.3,
B2.6, B2.7, B2.8, B2.10). These changes remove text: the token scope and the pre-read of the fork setting. No
separate read of the changed text was done.

## Builds in the client (operator, 2026-11-13)

The operator's words, from a side chat: "we can embed it in to the UI somehow on the bittom I like
just above the settings maybe for build running and live sessions".

- **PRO-025.** When builds are jobs of a project, the client must show the builds of a project on
  the project page, and the release of Anima must start from the Anima project. Then the
  navigation bar must not have a "Builds" entry. Until then the Builds view stays, because it is
  the only way to release Anima (BLD-001, BLD-080, UPD-007).
- **PRO-026.** The navigation bar must have an area at the bottom, above Settings, that shows
  what runs now: each build that runs and each session that is open. The area must show nothing
  when nothing runs.

## The builder today

Read in the code of `main` at commit `db625835` on 2026-11-15. Nothing is changed.

| Part | Where | What it does |
| --- | --- | --- |
| Machine | `apps/desktop/src-tauri/src/builder/` | Fixed steps for one repository. The URL is a constant in `plan.rs`. A step can start only seven named programs. |
| Client loop | `apps/client/src/lib/builds/` | The desktop application claims a job and runs four steps: checkout, gates, bundle, upload. |
| Hub | `crates/hub/src/fleet/builds/` | Releases, jobs, leases, builders, upload addresses, checks, the signature and the feed. |
| Start | The Builds view, `anima release create`, the MCP tool `anima_release_create` | A release of the Anima application, and nothing else. |

Each desktop application shows the "Builds" entry (BLD-080). `create_release` of the hub does not
check that the hub can publish. Thus the installation of a different person can queue a release of
Anima, run its gates on a machine, and never publish it.

Defects, each verified in the code. No defect is corrected.

| Defect | What the code does | Verified by |
| --- | --- | --- |
| D1. An old file can be uploaded | `stabilize_names` in `artifact.rs` stops when the stable `Anima_*` file exists. The checkout keeps `target/` (`git clean --exclude=/target/`). A second attempt at one version makes a new `Anima.ing_*` file and then uploads the file of the first attempt. | Reading. No test shows it. |
| D2. Two names for the macOS application | Tauri writes `Anima.ing.app`, from `productName`. The design specification Section 3.11 and `local_hub/carried.rs` say `Anima.app`. The updater file `Anima.app.tar.gz` holds `Anima.ing.app`. | Reading. `tauri-plugin-updater` 2.14.1 drops the first folder of the archive and replaces the content of the installed application, so an installed `Anima.app` keeps its name. No real update has proved this. |
| D3. The release does not carry the local hub | `local_hub/carried.rs` looks for `anima-local-hub` and a database folder in the application. The builder puts only `anima` there, and `mac_binaries` refuses a third program. | Reading. Task T9 of [s4-local-hub-tasks.md](one-click/s4-local-hub-tasks.md) owns the correction. |
| D4. The tool check has no Go | `builder/tools.rs` checks git, bun, Rust, cargo-nextest, PostgreSQL and the Tauri packages. The gates also run six Go gates for `link/`. A builder with no Go claims a job and fails at the gates. | Reading. |
| D5. The clone address had the old name (corrected: task R1, commit `e3058276`) | On 2026-11-15, `plan.rs` and BLD-040 said `TheArctesian/anima.git`. The repository is `TheArctesian/anima.ing`. GitHub redirects the old name. The redirect stops if a repository takes the old name. `plan.rs` and BLD-040 now say `TheArctesian/anima.ing.git`. | `gh repo view` on 2026-11-15. |
| D6. No release was published on 2026-11-15 (changed on 2026-11-17: the release record in [releases.md](../procedures/releases.md) holds the state) | Each feed at `releases.anima.ing` answered 404 on 2026-11-15: `linux-x86_64`, `darwin-aarch64`, `darwin-x86_64`. The macOS feeds give 0.2.0 since 2026-11-17 ([s12-packaging-tasks.md](one-click/s12-packaging-tasks.md) Section 6.4); the `linux-x86_64` feed is not checked here. OD-16 to OD-18 of the design specification are not verified. | `curl`. |
| D7. No pinned toolchain | `main` has no `rust-toolchain.toml` and no `flake.nix`. The tool check now names a missing Rust target for the universal macOS build, so that builder does not claim. | Reading. It replaces the fact of 2026-11-13 in this section. |
| D8. A hub that cannot publish accepts a release | See the paragraph above the table. The hub fails the job only after the build, with the reason that publishing is off. | Reading `fleet/builds.rs` and `fleet/builds/publishing.rs`. |

## Plan A: the general builder

PRO-032, PRO-037 and PRO-038 are decided (OD-W16, OD-W20; operator, 2026-11-16). The other
requirements of this section are proposals with no ruling.

- **PRO-031. A build belongs to a project.** A build is one item of work. It names the project,
  the repository, the commit, the recipe and the trigger. The trigger is the operator or a push.
  Approved (R-809), with Section A2 as its form for task A2.
- **PRO-032. A build runs a recipe from a fixed list.** Anima must not have a build language of
  its own. The first recipe is the desktop release: the steps that the builder has today, with
  the project as a parameter. The second recipe makes the image of a job or of a hosted
  application (JOB-002, JOB-003, JOB-008). Build it when a job needs it. A repository that needs
  other steps uses its workflows on owned machines (PRO-027). Decided (OD-W16).
- **PRO-033. The daemon does the build.** `anima-daemon` gets a build through the work route
  (USE-005, USE-006). The builder in the desktop application (BLD-020 to BLD-029) stays only for
  the release of Anima, until the daemon can do that release. Then the desktop builder goes.
  Reason: the desktop builder runs as the operator, with the operator's keychain (PRO-022).
- **PRO-034. The repository is a parameter.** The address and the branch come from the project.
  The code must hold no name and no address of the operator (ETH-002). For a private repository,
  the hub gives the machine a token for one job. The token must be for that repository only,
  with read access to its content only (fact F26, JOB-010). Approved (R-809), with Section A2 as
  its form for task A2: A2 builds public repositories only.
- **PRO-035. A job does not trust the files of a different job.** A build starts from a new
  checkout (PRO-023, PRO-029). A cache is permitted only for one project. A job must not read a
  cache that a job from a fork wrote. A release build must not read a cache that a different
  build wrote. This also removes defect D1. Approved (R-809), with Section A2 as its form for task A2.
- **PRO-036. The release of Anima is one project.** It is the desktop release recipe of the
  project of the Anima repository. Its keys are secrets of that project (PRO-012): the updater
  key, the token of the release bucket, the Developer ID identity and the notary credentials.
  Until the Secrets extension exists (SCR-001, SCR-009), the keys stay where R-116 and R-117 put
  them. A release still starts by hand (BLD-001, OD-12 of the design specification). Decided
  (OD-W20): the keys stay with the Anima project on the operator's hub. The other sentences are
  proposals.
- **PRO-037. A hub with no keys has no release.** Decided (OD-W20). The hub must refuse a release when it cannot
  publish. The refusal must give a typed reason. The hub must tell the client if it can publish.
- **PRO-038. What a different person sees.** Decided (OD-W20). When the hub cannot publish, the client must show
  no "Builds" entry and no "Build releases on this computer" row. The "Updates" row stays: that
  installation still gets the releases of Anima from the public feed. The builds of a project
  are on its project page (PRO-025). A project with no build must show the two ways to get one:
  a recipe that Anima found (PRO-003), or its workflows on owned machines (PRO-027).

The release of Anima thus has three states, in this order:

1. Today: the Builds view and the desktop builder. Group R of "Tasks" corrects the defects.
2. Interim: the same builder, started from the Anima project page. The hub refuses when it has
   no keys (PRO-037, PRO-038). The "Builds" entry goes (PRO-025).
3. End: a native job of `anima-daemon` on a Mac, and a container job on Linux, with the keys as
   project secrets (PRO-033, PRO-036).

### Railpack for AnimaOS source builds (selected direction, 2026-11-23)

The operator selected Railpack in [OS Section 17.10](../proposals/spare-computer-os.md#1710-railpack-source-build-capability), with automatic placement in [Section 17.16](../proposals/spare-computer-os.md#1716-automatic-build-placement). This plan owns the source-build integration: authorized source revision/context → Railpack detection/plan → bounded BuildKit execution → immutable image digest and build receipt. Hosted applications own a separately authorized deployment of the image. A successful build does not publish an image, replace an application or open a port by itself.

Nix packages the pinned Railpack CLI and configured builder; the receipt records source/context identity, selected strategy, CLI/frontend versions, base-image digests, target architecture and result digest without secrets. Respect an explicit Dockerfile or prebuilt-image path. Define builder isolation, scoped secret mounts, cache ownership/eviction, resource limits and cancellation before execution. Do not give an isolated agent or the renderer the host Docker/BuildKit socket. The OS plan's first build acceptance covers representative projects, unsupported detection, failure/cancellation, cache pressure and exact-image handoff.

Use the existing routing owner and hosting-first capacity reservations. Routing may use another eligible node, or an independently authorized provisioning path within the owner's allowance; otherwise work queues. Source and secret placement restrictions still apply. This selected direction does not extend K10's fixed build recipes, authorize arbitrary source commands through the current recipe, or change release-signing/publication authority. The route/work-type and schema amendments must be designed and reviewed with the work-route owner before the Railpack slice is built.

## Plan B: owned machines as runners of GitHub Actions

### Facts of GitHub

Read in the documentation of GitHub on 2026-11-15. `D` is `https://docs.github.com/en`. "Not
stated" means that no page says it; task B1 must then prove it with the operator's account.

| Fact | Content | Source |
| --- | --- | --- |
| F1 | A just-in-time runner comes from `POST /repos/{owner}/{repo}/actions/runners/generate-jitconfig`, or the same path under `/orgs/{org}`. The body has `name`, `runner_group_id` and `labels`. The answer has `encoded_jit_config`. The runner program starts with `./run.sh --jitconfig <config>`. The runner does one job at most. Then GitHub removes it. | `D/rest/actions/self-hosted-runners`, `D/actions/reference/security/secure-use` |
| F2 | The repository path needs the repository permission "Administration", write. The organisation path needs the organisation permission "Self-hosted runners", write. An installation token of a GitHub App is accepted. | `D/rest/authentication/permissions-required-for-github-apps` |
| F3 | "Administration", write, also permits these: delete the repository, change its settings, change branch protection and rule sets, add a collaborator, add a deploy key, change the Actions permissions. | The same page |
| F4 | The App that Anima makes has "Administration", "Actions", "Workflows", "Commit statuses", "Checks", "Contents", "Pull requests" and "Variables", write (PRJ-039). It has no organisation permission and no event, and its webhook is off. | `crates/providers/github/src/registration/manifest.rs` |
| F5 | The documentation names three levels for a runner: repository, organisation, enterprise. It has no path for a personal account. Runner groups are for organisations and enterprises. Not stated in one sentence. The group number 1 is only in examples. | `D/actions/how-tos/manage-runners/self-hosted-runners/add-runners`, `D/rest/actions/self-hosted-runner-groups` |
| F6 | GitHub removes a runner that was offline for 14 days, and an ephemeral runner after 1 day. A job can run for 5 days. A job can wait in the queue for 24 hours. The life of a JIT configuration that no runner used: not stated. | `D/actions/how-tos/manage-runners/self-hosted-runners/remove-runners`, `D/actions/reference/limits` |
| F7 | A runner must be current. The reference page says 63 days after a new version. The changelog of 2026-06-12 says 30 days. A runner below 2.329.0 cannot register since 2026-09-29. `GET /repos/{owner}/{repo}/actions/runners/deprecations/{version}` gives the dates for a version. | `D/actions/reference/runners/self-hosted-runners`, `github.blog/changelog/2026-06-12-…minimum-version-enforcement…`, `github.blog/changelog/2026-09-28-…enforcement-date-has-moved` |
| F8 | The runner program has the MIT licence. GitHub publishes it for Linux (x64, arm64, arm) and macOS (x64, arm64). It refuses to run as root. | `github.com/actions/runner`: `LICENSE`, `config.sh` |
| F9 | A self-hosted runner costs nothing at GitHub. GitHub announced a charge for private repositories on 2025-12-16 and then postponed it. No new date is published. | `D/billing/concepts/product-billing/github-actions`, `github.blog/changelog/2025-12-16-…` |
| F10 | The event `workflow_job` has the actions `queued`, `in_progress`, `completed` and `waiting`. An App needs "Actions", read. The payload has `labels`, `run_id`, `head_sha`, `status`, `conclusion`, `runner_id` and `runner_name`. The runner fields are null while the job is queued. That the `queued` payload has the `runs-on` labels: in the schema, not stated in a sentence. | `D/webhooks/webhook-events-and-payloads#workflow_job` |
| F11 | Without a webhook: `GET /repos/{owner}/{repo}/actions/runs?status=queued`, then `GET …/actions/runs/{run_id}/jobs`. Each needs "Actions", read. | `D/rest/actions/workflow-runs`, `D/rest/actions/workflow-jobs` |
| F12 | `runs-on` selects a runner by labels. A runner must have each label of the list. A runner that the configuration script adds gets `self-hosted`, its operating system and its architecture. That a JIT runner gets these: not stated. The example of F1 gives them in `labels`. | `D/actions/reference/workflows-and-actions/workflow-syntax`, `D/actions/how-tos/manage-runners/self-hosted-runners/use-in-a-workflow` |
| F13 | `runs-on` can read the context `vars`. The documentation shows `runs-on: ${{ vars.RUNNER }}`. A variable that is not set gives an empty text. That a workflow of a fork pull request gets `vars`: not stated. | `D/actions/reference/workflows-and-actions/contexts`, `D/actions/how-tos/write-workflows/choose-what-workflows-do/use-variables` |
| F14 | To change a file in `.github/workflows` an App needs "Contents", write, and "Workflows", write. To open a pull request it needs "Pull requests", write. | `D/rest/repos/contents`, `D/apps/creating-github-apps/registering-a-github-app/choosing-permissions-for-a-github-app` |
| F15 | A manifest gives `default_permissions`, `default_events` and `hook_attributes` when the App is registered. The documentation describes no later use of a manifest. | `D/apps/sharing-github-apps/registering-a-github-app-from-a-manifest` |
| F16 | The documentation gives only the settings page as the way to change the permissions of an App. The REST reference has no call for it. GitHub then sends an email to the owner of each installation. The installation keeps its old permissions until the owner approves. The event `installation` with the action `new_permissions_accepted` reports the approval. That a new event alone needs approval: not stated. | `D/apps/maintaining-github-apps/modifying-a-github-app-registration`, `D/apps/using-github-apps/approving-updated-permissions-for-a-github-app` |
| F17 | An App has one webhook. `PATCH /app/hook/config` with the App JWT sets its address and its secret. It has no field for events. Each delivery has the header `X-Hub-Signature-256`. A delivery fails after 10 seconds. GitHub does not send a failed delivery again; `POST /app/hook/deliveries/{delivery_id}/attempts` does. | `D/rest/apps/webhooks`, `D/webhooks/using-webhooks/handling-failed-webhook-deliveries` |
| F18 | Public repository, default: a first-time contributor needs approval before a workflow runs. A contributor with a merged commit is not first-time. The owner can select "all external contributors". | `D/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository` |
| F19 | A workflow of a fork pull request gets no secret. Its `GITHUB_TOKEN` can only read. | `D/actions/reference/workflows-and-actions/events-that-trigger-workflows` |
| F20 | For `pull_request`, GitHub runs the workflow file of the merge commit of the pull request. The author of the fork controls that file. Thus the author can name the labels of a self-hosted runner and each step. | `D/actions/reference/security/securely-using-pull_request_target` |
| F21 | Private repository: a workflow of a fork pull request runs only when the owner enables it. Three more settings send a write token, send secrets, or require approval. | The page of F18; `D/rest/actions/permissions` |
| F22 | GitHub recommends self-hosted runners only for private repositories. It says that a public repository must almost never use one. It gives the same warning for a private repository that persons can fork. A JIT runner limits the registration to one job. It does not clean the machine: GitHub says that the owner must supply a clean environment for each job. | `D/actions/how-tos/manage-runners/self-hosted-runners/add-runners`, `D/actions/reference/security/secure-use` |
| F23 | No setting keeps fork pull requests off the runners of a repository. Runner groups can, and they are for organisations. | `D/actions/how-tos/manage-runners/self-hosted-runners/manage-access` |
| F24 | An App can read the fork settings of a repository: `GET …/actions/permissions/fork-pr-contributor-approval` and `GET …/actions/permissions/fork-pr-workflows-private-repos`. Each needs "Administration", read. | `D/rest/actions/permissions` |
| F25 | `pull_request_target` runs the workflow file of the default branch (since 2025-12-08). GitHub blocks this event by default in public repositories from 2026-12-02. | `github.blog/changelog/2026-11-02-pull_request_target-blocked-by-default-december-2/` |
| F26 | An installation token can be made for selected repositories and for a part of the permissions of the App. It lives one hour. | `D/rest/apps/apps#create-an-installation-access-token-for-an-app` |
| F27 | GitHub also has an API for "runner scale sets", with the client `actions/scaleset` (public preview). Its documentation says an App that an organisation owns. This plan does not use it. | `github.com/actions/scaleset`, `D/actions/tutorials/use-actions-runner-controller/authenticate-to-the-api` |

What the facts mean for the operator:

- The App of the operator can register a runner for a repository today, with no new permission
  (F2, F4). The cost of that permission is in F3, and the operator accepted it with PRJ-017.
- The repositories of the operator belong to a personal account. Thus each repository needs its
  own runner (F5). One runner cannot serve all repositories.
- `TheArctesian/anima.ing` is public. GitHub says that a public repository must almost never use
  a self-hosted runner (F22). The author of a fork selects the runner and the steps (F20). The
  approval rule of GitHub is the only gate before the code runs (F18). OD-W13 leaves that
  setting to the owner. Thus isolation on the machine (PRO-029) is the control that Anima has.

### One press

For one repository of a personal account, with the App that Anima made:

| Step | Who | Can Anima remove it? |
| --- | --- | --- |
| Check the permission of the App, select the machines, get the runner program | Anima | It is automatic. |
| Register a runner for one job, start it in isolation, register the next one | Anima | It is automatic (F1). |
| "Run the workflows of this repository on my machines" | The operator, one press in Anima | No. It is the decision. |
| Change `runs-on` in each workflow file, so that it names the labels of Anima | A commit in the repository. Anima can open the pull request (F14). A person merges it. | No. GitHub selects a runner only by the labels in the file (F12). Anima can merge with its merge function, after a confirmation (PRJ-029). |
| Set the fork rule of the repository | The owner, on GitHub | Anima shows the setting (F24). OD-W13 leaves the decision to the owner. |
| Set a Mac on for native jobs, and make its build user | The operator, one time for each Mac | No. To make a macOS user needs an administrator. PRO-024 requires the setting. |
| Subscribe the App to `workflow_job` and set its webhook on | The operator, one time, on the settings page of the App | Not for an App that exists (F16, F17). A new App can get the event from its manifest (F15). The warm mode of PRO-042 does not need this step. |
| Approve a new permission | The owner of each installation, by email | Only an organisation needs a new permission (F2). Not removable (F16). |

Thus "one press" is true for the registration and for the machines. One merge for each
repository stays. With a variable in `runs-on` (F13), that merge is necessary one time only:
later, on and off are one press. Task B1 must prove the variable first.

### Requirements

PRO-044 and the first mode of PRO-042 are decided (OD-W17, OD-W18; operator, 2026-11-16). The
other requirements of this section are proposals with no ruling.

- **PRO-039. One runner for one job.** Anima must register only just-in-time runners (F1). A
  runner does one job. Then the machine deletes the runner, its work folder and its
  configuration (PRO-029). Anima must not keep a runner that did a job.
- **PRO-040. The registration is a secret for one job.** The hub makes the JIT configuration and
  gives it to one machine (JOB-010). It must not be in a log, in the database as plain text, in
  the output of a command or in an MCP tool (MCP-004). Anima gives a runner nothing else: no
  project secret and no signing key (PRO-030).
- **PRO-041. Anima names each label.** The labels are `self-hosted`, `anima`, the operating
  system and the architecture. The hub sends each of them in `labels`, because F12 does not
  state the default.
- **PRO-042. Two modes.** Warm: Anima keeps one idle runner for each repository that is set on.
  GitHub gives it the next job. This mode needs no webhook. On demand: the hub registers a
  runner when `workflow_job` says that a job waits (F10). This mode needs the webhook receiver
  (WHK-001 to WHK-010) and the event. A slow poll repairs a lost delivery (F11, WHK-006).
  Decided (OD-W17): warm mode comes first. On-demand mode follows the receiver.
- **PRO-043. The runner program.** The machine gets the version that the hub names, from the
  releases of `actions/runner`, and checks its SHA-256. The program must not run as root (F8).
  Each job starts from a clean copy of the program. The hub must keep the version inside the
  shorter limit of F7, 30 days, and must read the dates of F7 from GitHub. Anima does not put
  the program in its own release.
- **PRO-044. The set-up says what is true.** Before the press, the client must show: public or
  private, the fork setting that GitHub reports (F24), and the machines that will run the jobs.
  For a public repository it must show the recommendation of GitHub (F22) and ask for one more
  confirmation. Decided (OD-W18). The operator also decided two conditions for
  `TheArctesian/anima.ing`: no runner before tasks W2 and S are accepted, and its fork rule on
  GitHub set to "all external contributors" first. The operator sets that rule.
- **PRO-045. The change of `runs-on`.** Anima can open a pull request that changes `runs-on`.
  It changes only a line of the plain form `runs-on: <one label>`. It must not parse YAML
  (ruling on PRJ-035, 2026-11-14). For each other form it shows the line that the operator must
  write. The pull request is a named GitHub function (PRJ-027, PRJ-028).
- **PRO-046. Off is one action.** When the operator sets runners off for a project, Anima must
  remove its idle runners and must register no new one. A workflow that still names the labels
  then waits 24 hours and GitHub cancels it (F6). The client must say this and must offer the
  change back.
- **PRO-047. GitHub is the scheduler in model (b).** GitHub decides what runs and when. GitHub
  holds the log and the secrets of the workflow. Anima decides the machine and the isolation.
  Anima shows the state of the run in the Work tab (PRJ-031) and makes no second copy of the
  log.
- **PRO-048. Organisations come later.** A runner for an organisation needs a permission that
  the App does not have (F2, F4). Add it only when the operator uses an organisation, because
  each installation must then approve it (F16).
- **PRO-049. The forge boundary.** The calls of F1, F11 and F24 are code of the GitHub provider
  (PRO-007). Each change is a named function with its audit entry (PRJ-027, PRJ-028). A
  different forge adds its own runner functions and changes nothing else.

### The set-up for a coding agent, and the text to copy (R-170)

The operator's words (2026-11-18, R-170): "building this into the project pannel such that it will be easy for an agent to use the MCP and CLI to set up github actions for the project. Also on the UI front building all of this out we can then create a copy and paste thing where other people can just copy a prompt on the UI to set up deployments with anima as the runner a bit like my nix optimisation skill". R-170 gives the direction of PRO-054 to PRO-058. No ruling approves their text one by one (PLN-007). Task B9 builds them, after B4 and B5.

- **PRO-054. The set-up is in the project panel.** Proposed. The page of a project has one section for runners. It shows the steps of "One press" above, in their order, with the state of each step and the name of who does it: Anima, the person in Anima, the person on GitHub, or a merge in the repository. It shows the facts of PRO-044 before the press. The person does each step of Anima there. A second place for this set-up must not exist.
- **PRO-055. Each step is a function of the hub.** Proposed. Each step that Anima does has its hub API, its `anima` command and its MCP tool, in that order (CMD-030, PRO-053), so that a coding agent can do the set-up for a project with no screen. The steps: read the state of the set-up, set runners on and off, open the pull request of PRO-045, read the fork settings (F24), list the runners, and read the runs of a workflow (PRJ-031). A coding agent writes a workflow file in its own checkout of the repository; Anima needs no function for that.
- **PRO-056. One read gives the whole set-up.** Proposed. One query, `anima runner setup <project>` and one read tool give: each step, its state, the next step, and who must do it. When the next step belongs to the person, the answer says so in a sentence and gives no command for it. An agent thus needs no knowledge of the order.
- **PRO-057. What only the person does.** Proposed. No MCP tool does these steps, and the command line asks for a session of the operator (L) and a confirmation: the confirmation for a public repository (PRO-044), the merge of the pull request that changes `runs-on` (MCP-005: a merge is a trust decision), the fork rule on GitHub, the setting of a Mac for native jobs and its build user (PRO-024), and each change of a secret or a variable of the repository on GitHub. A tool that an agent calls for such a step answers with the sentence that the person must do it, and where.
- **PRO-058. The text to copy.** Proposed. The section of PRO-054 shows a text and a "Copy" control. A person puts the text into a coding agent that has the checkout of the repository and the MCP server `anima mcp`, or the `anima` command. `anima runner prompt <project>` prints the same text. The text has one source in the repository of Anima, with a version; the client and the command do not hold two copies.
  - The text must hold: the name of the project and of its repository; the goal in one sentence; the rule that the agent reads the rules of the repository first and changes nothing before it has a list of the workflows and their `runs-on` lines; the tools and commands of PRO-055 and PRO-056 by name; the labels of PRO-041, or the variable of fact F13 when task B1 has proved it; the steps that the agent must leave to the person (PRO-057) and the sentence that it then says; the conditions on which it must stop and tell the person (the repository is public, a workflow uses `pull_request_target`, a workflow needs Docker and task W2 has not said how, the hub refuses a step); and the check at the end: one run of a workflow that shows a machine of the person as its runner.
  - The text must not hold: a secret, a token, a key, a JIT configuration, an API key, a password, a one-time link, or an address that carries one (MCP-004, PRO-040); an instruction to read or to print a secret file; a command line for a device (MCP-006); an instruction to change the MCP permissions or to approve for the person (MCP-013); an instruction to merge, to push to the default branch or to change the fork rule; text that comes from GitHub other than the two names, which are cleaned and cut as MCP-008 says; and the address of a hub of a different person.
  - The text is the same for each person, with the two names as the only values. A test must fail when the text holds a value that matches the secret patterns of the redaction crate, and when the text names a tool or a command that does not exist.
  - The form follows the skills that the operator writes for coding agents: read the rules of the project, make a list with no change, propose, change only what the person approved, check. If the text is later also published as a skill file is an open point.

### What model (b) needs from the webhook receiver

The receiver is planned and not built (WHK-001 to WHK-010, OD-E15). The webhook of the App is
off, and the App has no event (F4, PRJ-019).

| Function | Without the receiver | With the receiver |
| --- | --- | --- |
| Model (b), warm mode | Works. The runner program asks GitHub for work. | The same. |
| Model (b), on demand | Only with the poll of F11, which is slow and uses the request budget. | Works, with `workflow_job`. |
| Model (a), a build from a push | Only with the slow poll of PRO-021. | Works, with `push`. |
| The state of a run in the client | The hub reads GitHub when the page is open (PRJ-032). | The same, and sooner. |

To open the port on the VPS needs the confirmation of the operator (VPS-005).

## Plan C: the parts that A and B share

| Part | Model (a): a build of Anima | Model (b): a runner job | The shared unit |
| --- | --- | --- | --- |
| Signal | `push`, or the operator | `workflow_job`, or a warm runner | The webhook receiver and the slow poll (WHK-006, PRO-021) |
| The item in the hub | A build (PRO-031) | A runner for one job (PRO-039) | One queue with a lease (PRO-050) |
| The machine | Placement by the hub | Placement by the hub | One pure function (USE-003, PRO-051) |
| The program on the machine | `anima-daemon`, work type `build` | `anima-daemon`, work type `runner` | The work route (USE-005, USE-006) |
| Isolation | Container, or the build user on a Mac | The same | PRO-029, PRO-022 to PRO-024 |
| The code | The machine makes the checkout (PRO-034) | The workflow makes the checkout | Not shared |
| A secret for one job | A project secret, a repository token (JOB-010) | The JIT configuration (PRO-040) | One delivery and one deletion (JOB-010) |
| The log | The machine sends it to the hub (BLD-048, BLD-049) | GitHub holds it (PRO-047) | The view, not the store |
| The result | A commit status under `anima/` (OD-E14) | The check of GitHub | Not shared |
| Stop | The hub tells the machine | Cancel the run on GitHub (PRJ-034); the machine stops the runner | The stop control of JOB-007 |
| "What runs now" | A row for each build | A row for each runner job | One list from the hub (PRO-026, PRO-052) |
| Audit | Each item of work (LOG-005) | The same | The audit log, with the actor kind (LOG-012) |

- **PRO-050. One queue for work.** Proposed. The hub keeps builds and runner jobs in one queue.
  The rules of the build queue stay: an atomic claim, a lease, a report, three attempts (BLD-003
  to BLD-010). The queue comes from `fleet/builds/` and is not written a second time.
- **PRO-051. One placement function.** Proposed. Its inputs are the work type, the operating
  system, the architecture, container or native, and the policy of each machine (USE-004,
  USE-009, PRO-024). It takes the time as a parameter (CQ-021).
- **PRO-052. One list of what runs.** Proposed. The area of PRO-026 reads one list from the hub:
  each item of work that runs and each open session. The slot `nav/running/` exists in the
  client and has no data path for work.
- **PRO-053. The order of CMD-030.** Proposed. Each function gets its hub API, its `anima`
  command, its MCP tool and then its screen. An MCP tool must not return a JIT configuration, a
  repository token or a key (MCP-004). A tool that makes a change is off until the operator sets
  it on (MCP-002).

| Function | `anima` command | MCP tool |
| --- | --- | --- |
| The builds of a project | `build list`, `build log` | Read tools |
| Start or stop a build | `build start` L, `build stop` L | Change tools, off by default |
| The runners of a project | `runner list` | Read tool |
| Set runners on or off | `runner on` L, `runner off` L | Change tools, off by default |
| The pull request of PRO-045 | `runner pull-request` L | Change tool, off by default |
| The state of the set-up (PRO-056) | `runner setup` | Read tool |
| The text to copy (PRO-058) | `runner prompt` | None: the text is for a person to copy; an agent that has the tools needs the read tool of PRO-056 |
| The release of Anima | `release …` and `builder …` stay, until state 3 of Plan A | As today |

`L` means that the command asks for a session of the operator, as in Section 6 of the CLI and MCP
plan. The names are proposals: that plan owns them. "Off by default" in this table is the text of 2026-11-16; R-120 made each tool `allow` by default (MCP-002, MCP-024). Task B4 must say which default the runner tools get, and PRO-057 names the steps that no tool does.

## The automatic release of Anima (version 2.3, 2026-11-18)

This section is a plan of the path. Version 2.3 approved nothing. On 2026-11-18 the operator selected the path: R-170 (OD-W27: the runner path, model (b)) and R-171 (OD-W28: a workflow on a runner of the operator can build a release). The comparison and the recommendation below are the text of version 2.3 and stay as the record of what he selected from. "The chain" is the order as it stands after the two rulings. R-173 and R-174 decided OD-W31 and OD-W30. Open: OD-W26, OD-W29, OD-W32 and OD-W33 to OD-W37 in [decisions.md](../plan/decisions.md). The task rows are in "Tasks" (R11 to R13, B8, B9).

### The goal, in the words of the operator

The operator, 2026-11-18, in the orchestrating session (relayed, not first-hand in the session that records it): "but we should think through this more, I do want releases to be automatic I just want to be able to run it via anima for this project. Which requires me installing a live version of the app that automaticly updates for the UI or the CLI my hubs being linked and then me being able to configure github actions to build the apps. Then I am ready to build is the possible today?" The orchestrating session answered that it is not possible today, and proposed: publish 0.2.2 by hand through the Builds view, and plan the automatic path apart. His answer: "Yes, both". This section is the second half. It does not change the steps of the release of 0.2.2.

The goal of this section: the first release of Anima that starts with no act of the operator in Anima, for the project of the Anima repository, run through Anima.

He named three parts.

| Part | What exists today | What is absent | Owner of the work |
| --- | --- | --- | --- |
| (a) An installed application that updates itself: the graphical client | The desktop application checks the feed at start and each 4 hours, and installs an update with no question (UPD-001 to UPD-005). macOS 0.2.1 is published. | No person saw an installed application update (P-17 and REL-1 of [need-human-testing.md](../need-human-testing.md) are Open). No Linux release exists. | Task R7 |
| (a) The same for the command line | The `anima` program inside the application updates with the application. | `anima` alone, by Homebrew and by Cargo (R-151), is not built: tasks R8a to R8d. OD-24 and OD-26 of the design specification are not ruled. With Homebrew and Cargo the person runs the upgrade command: that update is not automatic, and no document plans one that is. | Tasks R8a to R8d |
| (b) His hubs linked | The hub on the VPS can publish. A hosted hub cannot: it holds no key, and `createRelease` is refused there (R-118, PRO-037). | The release server of R-158, which is the one hub that can publish after the move (task U12 of [daemon-and-hub-update-plan.md](daemon-and-hub-update-plan.md)). How a computer of the operator builds for the release server while its application is signed in to the hosted hub is not verified (task R11, decision OD-W30). | Tasks U12 and R11 |
| (c) Builds on his machines, started from GitHub Actions or from a push | The desktop builder: while the application runs with "Build releases on this computer" on, it claims each job of its platform, runs the gates, makes the bundle, and on a Mac signs and notarizes it (BLD-020 to BLD-029, BLD-040 to BLD-047, BLD-083 to BLD-085). The hub checks, signs and publishes (BLD-045, BLD-060 to BLD-066). | The start. A release starts only when the operator presses "Release" or runs `anima release create` (BLD-001, UPD-007, OD-12). Nothing reads a push. No machine is a runner. | This section |

Thus one step of a desktop release is not automatic today: the start. Each step after the start runs with no act of the operator, when a builder of each target is in operation.

### Two build models, and a short form of the first one

PRO-010 gives two models. The operator named GitHub Actions, which is model (b). The table gives each model in full. The column "(a) short" is model (a) with the builder that exists: the hub sees a new version on `main` and queues the release, and the desktop builders do the rest as today. It is the "later version" that OD-12 of the design specification already names.

| | (a) short: the hub starts the release, the desktop builders build | (a) full: a build from a push, as work of the daemon | (b): a workflow of GitHub Actions on an owned machine |
| --- | --- | --- | --- |
| What starts a release | The hub reads the repository at a slow interval (PRO-021) and finds a new version mark on `main` (OD-W26) | The same signal; later the webhook receiver gives it sooner (WHK-001 to WHK-010) | A workflow file in the repository, on the same mark (`on: push`). GitHub is the scheduler (PRO-047) |
| Who builds | The desktop application of each builder computer, as the operator, with his keychain | `anima-daemon`, in a container on Linux and as the build user on a Mac (PRO-022, PRO-029, PRO-033) | A runner for one job, which `anima-daemon` starts in the same isolation (PRO-039) |
| Who checks, signs and publishes | The hub that holds the key, as today (R-117, R-158) | The same | The same. The workflow must give the bundle to that hub: a new function (task B8). The updater key does not go to GitHub (R-114, R-117) |
| Tasks, in order | U12; R11; R12; R13. With R7 for Linux | W1; W2; W3; W4; A2; A5; S. Then A4 removes the old builder | W1; W2; W3; W4; B1; B2; B3; B4; B5; S; B8 |
| Count of tasks that are not started | 4 | 7 | 11 |
| What it needs from the operator | The release server and the move of the key (U12). The decisions OD-W26, OD-W27 and OD-W30. A Mac and a Linux computer whose application stays open. No new account and no new secret | The acceptance of the contract (W1) and of the isolation design (W2). A build user on the Mac, made one time by an administrator (PRO-024). A signing identity that a job can use for one job: not designed (W2). The acceptance of the security review (S) | Each item of (a) full. The GitHub App that exists (it has the permission, fact F2). One merge of the workflow file and of `runs-on` (PRO-045). The fork rule of the repository, set by him on GitHub (OD-W18). The decisions OD-W28 and OD-W29. Task B1 on his account |
| Security position for the public repository | The builder refuses a commit that is not an ancestor of `origin/main` (BLD-041). The code of a fork cannot reach a builder. The build runs as the operator with his keychain; that is the state of today, and PRO-033 names it as the reason to replace the builder later. New risk: each mark on `main` becomes a signed update of each installed application with no person between. The protection of `main` and of the mark is then the only gate | Each job is isolated (PRO-029). A job of a fork gets no secret (PRO-030). The release recipe builds only an ancestor of `main` | GitHub says that a public repository must almost never use a self-hosted runner (F22). The author of a fork pull request selects the runner and the steps (F20). The approval rule of GitHub and the isolation on the machine are the two controls (PRO-029, PRO-044). OD-W18: no runner for `TheArctesian/anima.ing` before W2 and S are accepted, and the fork rule "all external contributors" first. A signed release from a runner needs a rule that the release workflow runs only for the mark on `main` and never for a pull request: not designed (B8) |
| macOS | Fits now: the builder signs, notarizes and staples (BLD-083 to BLD-085) | Fits after W2 gives the build user a signing identity for one job | The same as (a) full |
| Linux | Fits when task R7 has published the first Linux release | Fits: a container job | Fits: a container job |
| Android APK (task R10) | Needs one more builder step that calls the script of M5-5, and the release key in the key store of that computer (RLS-010, RLS-011) | The script of M5-5 as a recipe step | The script of M5-5 as a workflow step |
| iOS | Not in the automatic release. R-158: the script on his Mac (M5-4), and the upload to TestFlight is his act | The same | The same |
| What it does not give | No isolation. No build of a different project. It keeps the Builds view and the desktop builder longer | It does not run the workflows of a repository | It needs GitHub for each release, and it is not the path for a different forge (PRO-007) |

Recommendation (of the session that wrote this section; not a decision): build the short form first, because it reaches the first automatic desktop release with 4 tasks and changes no security position of a machine. Keep the order of OD-W21 for the rest: W, then B, then A. Model (b) stays the path for "configure GitHub Actions to build the apps", and it comes after W2 and S by the operator's own condition (OD-W18). When model (b) or the full model (a) can make the release, the start rule of R12 stays and only the builder changes. If the operator wants the release itself to be a workflow of GitHub Actions from the start, the short form is not built and the chain is the column (b): that is choice B of OD-W27.

Result (R-170, operator, 2026-11-18): choice B. The recommendation above is not taken. The short form is not built, and the chain is the column (b).

### The text that an automatic release changes

Each row is a decision of the operator. R-171 changed the rows that name it as "Changed"; each other text is not changed.

| Text now | Where | The change | Decision |
| --- | --- | --- | --- |
| "Phase 2: the operator starts each release (Section 3.10). A later version can let the hub poll `main` and queue a release for each new commit." | OD-12, design specification Section 14 | The second sentence becomes the rule, with the mark of OD-W26 in place of "each new commit" | OD-W26 |
| "The operator must start a release from the Builds view with "Release <version>"." | BLD-001 | Add: the hub also starts a release when it finds the version mark on `main`, if the operator set that on for the hub | OD-W26 |
| "A release must start only from the Builds view (BLD-001). There is no GitHub release workflow (changed by R-107; `release.yml` removed by R-114)." | UPD-007 | The first sentence gets the same addition. The second sentence changes only with model (b) | First sentence: OD-W26, open. Second sentence: changed (R-171) |
| "(2) The operator starts each release from the app; the hub does not poll GitHub (OD-12)." | R-107, item 2 | A new ruling replaces this item | OD-W26 |
| "A release still starts by hand (BLD-001, OD-12 of the design specification)." | PRO-036 of this plan | The same addition | OD-W26 |
| "the GitHub release workflow is removed now" and "UPD-007 says there is no GitHub workflow" | R-114 | Model (b) adds a workflow file again. It is not the old `release.yml`: it holds no updater key, and it gives the bundle to the hub. The reason of R-114 was the secret `TAURI_SIGNING_PRIVATE_KEY`; that secret does not come back | Changed (R-171) |
| "GitHub Actions does not build or publish a release (R-005, R-107)." | Design specification Section 3.10, first paragraph | With model (b): "A workflow of GitHub Actions can build a release on a machine of the operator. Only the hub signs and publishes." | Changed (R-171), in the design specification |
| "It needs no open port and no GitHub runner." | BLD-029 | With model (b), the last four words go | Changed (R-171), as a note: the sentence stays true for the desktop builder, and a runner for one job is a second kind of builder |
| "GitHub Actions runs only deployment, never gates or tests." | R-005, CQ-010 | With model (b) the builder step of the workflow runs `bun run gates` on the owned machine (BLD-042). The operator decides if R-005 permits that | Not changed by R-171. OD-W32, open |
| "no runner before tasks W2 and S are accepted, and its fork rule on GitHub set to "all external contributors" first" | PRO-044 (OD-W18) | No change is proposed. The other choices are in OD-W29 | OD-W29 |
| "Publishing is not set up on this hub." for each hub with no key | R-118 | No change is proposed: a hosted hub does not publish | OD-W30 |
| "It connects out to the hub over the VPN." | BLD-029 | The release server is not on the VPN of the VPS. Task U12 writes how a builder connects to it | Task U12, no new decision |

### The state on 2026-11-18, after the release of macOS 0.2.2 was put aside

R-175 (operator, 2026-11-18: "Yes, local builds") is the direction for now.

- The operator did not publish macOS 0.2.2 by the Builds path: "Skip 0.2.2 for now". He said of the hub on the VPS: "I am no longer using the hub. That hub should be repointed to the hosted one or just removed."
- He runs applications that are built on his own machines. There is no public release until the new path can publish. The published version of macOS stays 0.2.1.
- Historical signing transition: R-117 placed signing at the VPS hub; R-173 added workflow signing with the updater key in GitHub secrets. R-193 later withdrew the separate release server and U12 of [daemon-and-hub-update-plan.md](daemon-and-hub-update-plan.md). R-194 keeps the VPS key in place for now. No new server is a prerequisite, and this record does not authorize removing the existing key.
- His hosted hub holds the Anima project and its runners (R-174). It needs an application that is newer than 0.2.1, thus an application that he builds on his machine. Two facts of the pool of 2026-11-18, as the orchestrating session relayed them (the pool is in the private repository; no agent of this repository saw them): the image of a hosted hub is now `anima-hub-2ba73005`; and the operator deleted his hub `h6opknk7w29jw56jqd0kc` on 2026-11-18 (the pool answered 200). The pool makes a new hub at his next sign-in, which he makes from the local build 0.2.90. He has not reported that sign-in. Thus on that day he has no hosted hub, and each text that names the hub `h6opknk7w29jw56jqd0kc` (the result of HT-022 in [need-human-testing.md](../need-human-testing.md)) names a hub that is gone.
- A defect was seen with the 0.2.2 build on his Mac: [DEF-001](../work-items/defects/DEF-001.md), the application replaces itself with a published version that is lower. It must be corrected for an application that is built on a computer before he can use one each day (R-175). The correction is a change of its own, not a part of this plan.

### What the release session decided on 2026-11-18, and what here depends on it

The session of the branch `release/github-workflow` records these answers of the operator with their rulings. This plan section does not decide them and does not quote them: it names the rows that must be read again when those rulings are on `main`.

| Answer, as relayed | Rows of this plan that depend on it |
| --- | --- |
| No separate release server (OD-W34) | Row 14 of the chain and task U12 of [daemon-and-hub-update-plan.md](daemon-and-hub-update-plan.md) go; OD-W35 and OD-W37 lose one choice; the sentence "R-158 is not changed" in the section above must be read again |
| The second release path is Anima as a self-hosted runner (R-170 stands) | None changes. The chain W0, W1 to W4, B1 to B5, S, B8 stays the path |
| The release workflow has no approval step, and its trigger becomes "each change of `main` releases the affected applications" | OD-W26 and task R13 (what starts a release); task R12; the section "What stays an act of the operator"; task B8 and B8c (the workflow file runs for a tag today); OD-W29 and OD-W36 weigh more, because a runner of the operator then signs with no act of his; task B9 (the text to copy must not describe a start by hand) |
| A version comes from the count of commits | Task B8c (`trial-bundle.sh` takes a version of three numbers today); the version of a local build (0.2.90 was selected to stay above 0.2.1 and below the next public version); ROL-012 of the update plan (a machine refuses a lower version) |

The rulings of those answers: R-182 (no approval), R-183 (the version), R-184 (what starts a release) and R-193 (no release server; a machine of Anima as a self-hosted runner). The section "After the rulings of the evening of 2026-11-18" says what each changes in the workflow.

### The chain

The order as it stands after R-170 and R-171, from today to the first release of Anima that a workflow builds on a machine of the operator. A task of a different plan is only named here; its row is in its owner (PLN-016). The column "State" of "Tasks" holds the state of each task; this table does not copy it. "Accepts" names who must say yes before the task is Done or before the next task can start. "Agent now" says if an agent can take the task today, with no new answer of the operator.

| Order | Task | Content, in short | Needs | Check | Accepts | Agent now |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | W0 | The daemon talks to the link over a Unix socket that only it can open, in place of the local port (R-172, SF-004) | — | Its row | The operator, with a human check on a machine that reaches a hosted hub. The ruling for the change of K8 exists (R-172) | No. Built and in `dev` (branch `daemon/w0-link-socket`, 2026-11-18). The desktop application now starts the link with the socket and enrols the daemon at `unix:<socket>` (HM-D16 is decided, R-206; HM-T17 to HM-T19, check HT-061). The check HT-037 is Open |
| 1 | R11 | Can one computer build for a hub that is not the hub of its sign-in | — | The result names the files and the test | Nobody. It is a record; it informs OD-W30 | Done on 2026-11-18; see "The result of task R11" |
| 2 | W1 | The contract of the work route, and its security review before code (R-160) | — | Each finding of the review has a state in [security-findings.md](../security-findings.md) | The operator, with a ruling (CON-001): a contract is not a contract before that | Done: the operator accepted version 0.3 on 2026-11-19 (R-209). The text in force is version 0.6 (R-251, R-460, R-689) |
| 3 | W2 | The isolation design, with prototypes | — | A record with measured results on one Linux machine and one Mac | The security reviewer and the operator | The design and the prototype on a Mac are written (2026-11-18). The Linux measurements were made on his computer `pop-os` on 2026-11-23 (R-188, R-264; HT-065, Passed on 2026-11-23; Section 3.5 of the record). The rest also needs an administrator on a Mac or on `pop-os` |
| 4 | B1 | The facts of GitHub that the documentation does not state | The account of the operator and a private test repository | Each result is in "Facts of GitHub" | The operator does it; an agent writes the results that he sends | No. An agent wrote the steps; the account is his |
| 5 | W3 | The hub: one queue, the placement function, the log store | W1 accepted | The gates. The release through the Builds view still works | The merge of the orchestrating session | No. Parts 1 to 3 and the surface of part 2 are in `dev`. What is left is a secret for each other purpose (tasks B2, A2) and the stop of a waiting `runner` job before a rollout (no rollout exists, task U6) |
| 6 | W4 | The daemon: a container job and a native job on a Mac, with deletion at the end | W1 and W2 accepted (both are); W0 for a machine on the link (in `dev`) | Tests: a job cannot read the daemon token or the home folder; nothing stays after a stop | The merge. Task S reviews it later | Partly. The claim, report and recovery paths for model work, `agent_thread` (TH32), container actions (H5), applications and public source images on Linux are in `dev`. General container jobs on Linux are wave 1 (`daemon/w4-linux-jobs`). A native job on a Mac is wave 2 and needs an administrator on a Mac |
| 7 | W5 | "Takes work" for each machine, "native jobs" for each Mac | W3 | A machine that is set off at the machine refuses work | The merge; a human check for the setting on a real Mac | No. Wave 2. The hub switch and the exclusion are built in W3 part 2; the setting in the client and the native jobs are not |
| 8 | B2 | The GitHub provider: JIT configuration, remove and list runners, queued jobs, fork settings | A ruling for the new `Change` values of K-E1 Section 13 (CON-001): R-757 | A test with a recorded answer for each function; the JIT configuration is in no log | The operator, for the contract change. Then the merge | No, until the operator asks for the build |
| 9 | B3 | The daemon, work type `runner` | W4, B1 | A workflow of the test repository runs on a Linux machine and on a Mac; nothing stays | The operator, with a human check on his machines | No |
| 10 | B4 | The hub: runners on and off, warm mode, the audit entries; `anima runner`; MCP tools | W3, B2 | Two jobs in sequence each get a new runner; with runners off GitHub lists none | The operator, with a human check against GitHub | No |
| 11 | B5 | The set-up in the client, and the pull request that changes `runs-on` | B4 | One press and one merge make a workflow run on an owned machine, on a private test repository | The operator, with a human check | No |
| 12 | B9 | The set-up for a coding agent and the text to copy (PRO-054 to PRO-058) | B4, B5; the approval of PRO-054 to PRO-058 | A coding agent with the text and the MCP server brings a private test repository to the merge of the person; the text holds no secret (a test) | The operator: the approval of the requirements, then a human check | No |
| 13 | S | The security review of builds: the work route, a native job, a fork job on a public repository | W4, B3 (and A2, when it exists) | A test for each claim | The security reviewer. Only the operator sets a finding to Accepted | No |
| 14 | U12 | Historical release-server task; owner: [daemon-and-hub-update-plan.md](daemon-and-hub-update-plan.md) | Withdrawn by R-193 (OD-W34) | Not a prerequisite | No work to assign | No: withdrawn |
| 15 | B8 | The release of Anima as a workflow on a runner of the operator | OD-W26, OD-W29, OD-W32, OD-W33, OD-W35 and OD-W36 (R-173 and R-174 decided OD-W31 and OD-W30); W0; B5; S; W2 and S accepted (OD-W18) | A release that the operator starts makes one workflow run on his machine; its job signs (R-173), and the files are published as OD-W33 decides. A pull request from a fork cannot start the workflow and cannot read the secrets of the environment: a test for each claim | The operator | No |
| 16 | R13 | The first release that starts with no act of the operator in Anima. A human check | B8; the ruling of OD-W26; a runner machine of each target in operation | Its row | The operator | No |

Not on this path: W6 (the list of what runs), B6 (on-demand mode), B7 (organisations), group A (the builds of Anima's own), R12 in the form of the short form, and the tasks R7 to R10 and R8a to R8d, which stay in their own order. R7 stays the task of the first Linux release.

Until OD-W26 is decided, a release by this path still starts with an act of the operator (BLD-001, OD-12): he starts the release in Anima, the hub starts the release workflow (PRO-020), and a runner on his machine builds and signs (R-173). Who publishes is OD-W33. That is rows 1 to 15. Row 16 needs the answer to OD-W26.

One finding of the review of the contract changed this chain (SF-004 of [security-findings.md](../security-findings.md)). A daemon that reaches its hub through the link sends its token to a local port, and a job on the same machine could take it (K8 Section 1 names the weakness). A hosted hub is reached only through the link (HMD-012), and the hosted hub of the operator holds the Anima project (R-174). The operator decided (R-172: "A: fix it first"): the daemon talks to the link over a Unix socket that only it can open, before any runner work. That is task W0, row 0. Until it is built, a machine in the link mode takes no item (contract K10, Section 2).

The first task that an agent could build was W0; it is built and in `dev` (branch `daemon/w0-link-socket`, 2026-11-18) and waits for the check HT-037. W1 and W2 are accepted (R-209, R-467), W3 is built (see its row), and the other tasks of this chain wait as their rows say: B1 is steps of the operator; B2 waits for a ruling for the new `Change` values of K-E1. HM-D16 of [hosted-mode.md](../proposals/hosted-mode.md) is decided (R-206): the desktop application gives its own link the socket of the daemon and enrols the daemon at `unix:<path>` (tasks HM-T17 to HM-T19, in `dev`; the check is HT-061, Open). Task U13 of [daemon-and-hub-update-plan.md](daemon-and-hub-update-plan.md) is a task that an agent can build now; it is not on this chain.

The security review of the work route has two places, and both stay: before code, with the contract of W1 (R-160; [jobs.md](../proposals/jobs.md), "Needs"); and at the end, task S, for a native job and for a fork job on a public repository.

### The waves that finish the work route (2026-12-05)

This note orders the tasks W4 to W7 that are not Done. A task row owns its state; this note owns only the order. Two sessions must not edit the same files, so each task has its own branch and its own claim (PLN-022).

- **Wave 1, now.** W4 on Linux (branch `daemon/w4-linux-jobs`: the general claim loop and the container job, with the tests of PRO-064 to PRO-070). W6 (branch `client/w6-running-list`, claim `docs/claims/w6.md`: the list of what runs). The draft of the K10 change for W7 (branch `docs/w7-k10-draft`, on `dev` as the section "The key of a device (task W7; draft for a ruling, OD-W55)"): a proposal that opens a decision; it builds nothing before the ruling (CON-001).
- **Wave 2.** W4 on a Mac (the native job; it needs an administrator on a Mac). W5 (the setting in the client and the native jobs; it needs W4 on a Mac for those). The job secrets of tasks B2 and A2 (they need W4 on Linux; B2 needs its own ruling for K-E1). The build of W7, after the operator rules on the K10 change.

### How a runner job gets a signed release (OD-W31: decided, R-173)

Result (R-173, operator, 2026-11-18): the job signs, and the updater key is a secret of GitHub. This is choice C of the table below, in its second form. He first selected choice A ("A: hub signs"), then withdrew it ("also lets change it the Job signs it not the hub"), and to the question where the key then is he said: "In GitHub secrets". R-173 amends R-117 and R-171. The text and the table below are the proposal of version 2.4 and stay as the record of what he selected from; the recommendation was A and is not taken.

The questions recorded after R-173 are owned by [decisions.md](../plan/decisions.md), which holds their current results: who uploads and writes the feed, and which checks of the hub the workflow must then have (OD-W33); the historical release-server question (OD-W34, resolved by R-193: no server); what R-174 means now (OD-W35); the protection of the key (OD-W36); and the Builds path of today, which still signs through a hub (OD-W37).

Before R-173, R-117 and R-158 said: only the hub that holds the updater key signs, and no builder holds the key. R-171 lets a runner job build. The proposal was this.

Facts that limit the design:

- In model (b) Anima gives a runner only its registration (PRO-030, PRO-040). GitHub gives the job its secrets, by the rules of GitHub (PRO-047).
- A warm runner takes the next job whose `runs-on` has its labels (PRO-042). The hub does not select the job. A job of a pull request from a fork can be that job (F20).
- The desktop builder proves what it is with a builder token that the operator enrolled (BLD-021, BLD-022), and the hub gives it upload addresses for the files of its job only (BLD-060, BLD-061).

| Choice | How it works | For | Against |
| --- | --- | --- | --- |
| A. The job hands its files to the hub and proves what it is with the identity token of GitHub | The release workflow asks GitHub for the identity token of its job (OpenID Connect). A step sends that token to the hub with the request for upload addresses. The hub checks the signature of GitHub and the fields: the repository is the repository of the Anima project, the workflow file is the release workflow on the default branch, the event is not a pull request, and the commit is the commit of the release and an ancestor of `origin/main` (BLD-041). Then the path is the path of today: upload addresses for this job only, the checks of BLD-064 and BLD-065, the signature of the hub, the feed | No stored secret in the repository, in the job or on the machine. R-117 does not change. The checks of the hub stay the last gate. A job of a fork gets a token whose fields say what it is, and the hub refuses it | The hub must read the public keys of GitHub. The fields of the token on a self-hosted runner must be proved (task B1 gets this fact). A new hub function and a new contract text |
| B. The daemon hands the files over | The job writes its files to one output folder. After the job ends, `anima-daemon` uploads them as the holder of the work item. The hub asks GitHub which job that runner did (F10, F11) and accepts the files only for the release workflow on the mark | The job gets no credential and makes no request to the hub | The proof is a second read of GitHub by the name of the runner, after the fact. The daemon must take files out of the isolation of a job whose code it does not trust. More new code on the machine |
| C. The key is a secret for one job | The hub gives the updater key to the job (JOB-010), or the key is a secret of the repository, and the job signs | The smallest change to the workflow | It reverses R-117 and the reason of R-114. Code of the repository, its build scripts and its packages run beside the key that each installed application trusts (BLD-044). Not recommended. **Selected by the operator (R-173), with the key as a secret of the repository.** OD-W36 holds the measures that limit this risk |

The recommendation was A: it keeps one place that signs, it adds no secret, and a job that is not the release workflow cannot get an upload address. It is not taken (R-173).

The Developer ID identity of the Mac is a second key with the same question. R-116 records that the Apple secrets are also in the environment `release` on GitHub. If the job that signs the updater file also signs and notarizes the Mac bundle with them is not answered; it goes with OD-W36. Until it is answered, BLD-083 says that the identity is in the keychain of the Mac, and a runner job as the build user has no keychain of the operator (PRO-022).

### The result of task R11 (2026-11-18)

The question: can one computer build for a hub that is not the hub of its sign-in? The record with each request and each answer is [r11-two-hubs.md](../research/builds/r11-two-hubs.md). Two hubs ran on one Mac; the desktop application did not run.

| Part | Answer | How it is known |
| --- | --- | --- |
| The hub | Yes. A builder is its token and the address of its enrolment. The hub that makes releases accepted its builder while the command line was signed in to the two hubs, and the other hub refused that token | Tested |
| The `anima` command line | Yes for two sign-ins at the same time (`--context`) and for `anima builder enrol` at the second hub. It has no builder loop, so it cannot build | Tested |
| The desktop application | No. It has one hub address, and its builder loop runs for that address only (`provideDesktopBuilder`). The key store already keeps a builder token for each hub origin | From the code. Not run |
| `anima-daemon` | One daemon has one hub. On a Mac the token is one fixed entry of the Keychain, so a second daemon would write over the first. On Linux the token is a file of the home folder, so two homes are possible in the code | From the code. Not tested |

What this means for the runner path (R-170). The builder of that path is `anima-daemon`, and a daemon has one hub. Thus the hub that gives the runner work to a machine is the hub at which the daemon of that machine is enrolled: for the operator, his hosted hub (R-174). No computer needs to be a builder of two hubs, and the smallest change below is not necessary for the runner path. With R-173 the job signs by itself; if a second hub has any part in a release is OD-W33 to OD-W35.

The smallest change for the desktop builder, if the operator wants it (task R14): the builder loop takes a hub origin of its own, apart from the hub of the sign-in, with one sign-in at that hub for the enrolment. It is only for the Builds path of today; the runner path does not need it.

### What stays an act of the operator

- The accounts and the keys: the Apple Developer account, the Developer ID certificate and the notary profile in the keychain of the Mac (R-116); the updater key and its copy (UPD-012); the R2 token. An agent reads none of them.
- The first move of the updater key and of the token to the release server (task U12, R-158). It is done one time.
- A builder of each target must be in operation: a Mac with its keychain open, and a Linux computer. With the desktop builder, the application must be open (BLD-026).
- "Restart to update" in each installed application (UPD-003): an update is installed with no question, and it is in use after the restart that the person selects, or after the restart by itself when the computer is idle (R-895).
- `brew upgrade` or `cargo install` for `anima` alone (R-151).
- iOS: the upload to TestFlight and each step in App Store Connect (R-158; RLS-010 of [release-four-platforms.md](../proposals/release-four-platforms.md)). The rules of the store must be read at the source before a decision.
- Android: the release key, made one time by the operator, and the choice of a store, which is not decided.
- The version mark itself (OD-W26): a person or an agent puts it on `main`. That act is in the repository and not in Anima.
- A release that fails: the operator reads the log. Task B8 sends the failure to the notification channels.

[release-four-platforms.md](../proposals/release-four-platforms.md), Section 9, says what "automatic" means for each of the four targets.

### The release workflow on the runners of GitHub (R-179, R-180; version 2.5, 2026-11-18)

The operator stopped the use of the hub on the VPS and gave five answers the same day. Two are on `main` (R-170, R-171). Two are recorded here: R-179 ("Go with A": the workflow is written now, for the runners of GitHub) and R-180 (the secrets of GitHub hold the keys for now; the Secrets extension later). R-173 records the other two, "also lets change it the Job signs it not the hub" and "In GitHub secrets": the job signs, and the updater key is a secret of GitHub. R-173 is on `main`. The operator has not decided to merge the tasks B8b and B8c: a workflow file on `main` can run on GitHub.

What is built is the smallest path to a signed release with no hub: one workflow file, `.github/workflows/release.yml`, and one command of the hub program, `anima-hub release`, which holds the checks that the hub makes today.

#### The jobs

| Job | Machine | Environment of GitHub | Secrets | What it does |
| --- | --- | --- | --- | --- |
| `commit` | `ubuntu-24.04` | none | none | Reads the version from the tag `v<version>` (or from the input of a trial). Refuses a commit that is not an ancestor of `origin/main` (BLD-041). Gives the version, the commit and its time to the other jobs |
| `gates` | `macos-15` | none | none | `bun run gates` with `BASE_REF` set to the release commit (BLD-042). OD-W32 is open: see the table of requirements |
| `tool` | `ubuntu-24.04` | none | none | Builds `anima-hub` from the release commit and gives its SHA-256 as a job output. The jobs `sign` and `publish` run this file; they compile nothing |
| `macos` | `macos-15` | `release` | The Developer ID certificate and the notary credentials | The recipe of the builder, in its order (`apps/desktop/src-tauri/trial-bundle.sh` with the identity of `tauri.conf.json`): the database tree, `link/build.sh`, the Rust programs for both architectures, Tauri. A keychain that exists for the job only. The check of each Mach-O file (UPD-011, `check-mach-o.sh`), notarization, stapling, then `Anima.app.tar.gz`. No updater key |
| `linux` | `ubuntu-22.04` | none | none | The same recipe for `x86_64` and the AppImage. No key: the bundle step downloads `linuxdeploy` with no hash check |
| `sign` | `ubuntu-24.04` | `release-sign` | The updater key and its password | A new machine. It takes the two updater files, compares each with the SHA-256 that its build job gave as a job output, and signs each with `anima-hub release sign` |
| `publish` | `ubuntu-24.04` | `release-publish` | The token of the release bucket | Only for a tag, and only after each job above passed. `anima-hub release publish` for `linux-x86_64`, then for `darwin-universal`. It writes each feed last |
| `trial` | `ubuntu-24.04` | none | none | Only for a run by hand (`workflow_dispatch`). `anima-hub release check`: each check of `publish` that needs no bucket. It publishes nothing and has no token |

Three environments, not one. A job gets each secret of its environment in the memory of its runner, also a secret that no step names. So one environment `release` would give the updater key and the bucket token to the macOS build, where build scripts of the release commit run. With three environments the macOS build has only the Apple secrets, the job that signs has only the updater key, and the job that publishes has only the bucket token. This is measure (5) of OD-W36, made stronger: that row holds the choice and names what is built.

#### Which code checks, and why

The checks of the hub are not written a second time. `anima-hub release` is a command of the hub program, and it calls the functions of `crates/hub/src/fleet/builds/publishing/` that the hub calls and that have tests: the feed check (`feed::check`), the file names and `SHA256SUMS` (`files`), Signature Version 4 and the requests to the bucket (`sigv4`, `bucket`, `transfer`), the write of the `.sig`, the copy to the stable name with the `ETag`, the write of `latest.json` and its read back (`run`), and the signature crate `updater-signature`, which is the verifier of the updater itself. The command needs no database and no running hub. What it does not use is the queue of jobs and its holds (D-25), which have no meaning for one job of a workflow. The other choice, steps in shell with `aws s3` and `jq`, would be a second copy with no test and with a new program that holds the token.

Two checks are in shell, because the code that holds them is inside the desktop application and cannot run alone: the check of each Mach-O file (`apps/desktop/src-tauri/check-mach-o.sh` runs the commands of `builder/carried/mach_o.rs`) and the bundle recipe (`trial-bundle.sh`, which already ran the commands of the builder by hand; it now takes the signing identity). Task B8e names the work to make one owner of each.

#### The requirements that the workflow changes

This branch does not change the design specification. Each row gives the text now, the proposed text, and what covers it. R-173 already changed UPD-007 and the first paragraph of Section 3.10 for the signature, and kept BLD-045 and UPD-012 as the rules of the Builds path, with a note. The "text now" of each row is the text before R-173. A row that an answer of the operator covers changes in task B8e. Each other row is open, with a recommendation.

| Requirement | Text now (short) | Proposed text | Covered by |
| --- | --- | --- | --- |
| Section 3.10, first paragraph | "No machine of GitHub builds a release, and GitHub Actions does not sign or publish one." | "A workflow of GitHub Actions builds, signs and publishes each release (`.github/workflows/release.yml`). Its jobs run on machines of GitHub until a runner of the operator takes them (R-179). The build queue of the hub stays for a hub that holds an updater key." | R-179 for the machine. R-173 for "signs" (R-173 already changed this paragraph for the signature). "Publishes" is OD-W33, open |
| BLD-001 | "The operator must start a release from the Builds view with "Release <version>"." | Add: "The release workflow starts from a tag `v<version>` that the operator puts on a commit of `main`. A run by hand is a trial and publishes nothing." | Open: OD-W26. Recommendation of that row: the tag. The workflow is written for the tag |
| UPD-007 | "A release must start only from the Builds view (BLD-001). No workflow of GitHub holds the updater key or publishes a release." | "A release starts only from the Builds view or from a tag `v<version>` on a commit of `main` (BLD-001). The release workflow holds the updater key only in its job `sign`, and the bucket token only in its job `publish`. No pull request starts it." | First sentence: OD-W26, open. Second: R-173 (it already changed UPD-007 for the signature); the bucket token and the job `publish` are OD-W33, open |
| UPD-008 | "The hub must write `latest.json` only after it has verified all files of the job." | "The hub, or the job `publish`, must write `latest.json` only after it has verified all files of the target." | R-173 for the signature; that the job `publish` does it is OD-W33, open |
| UPD-012 | "Only the operator makes the updater key pair and installs the private key and its password as the hub's secret files `updater_key` and `updater_key_password`. Agents must not read the private key file." | "Only the operator makes the updater key pair. He sets the private key and its password as the secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` of the environment `release-sign` of GitHub, until the Secrets extension holds them (R-180). An agent must not read the private key and must not set, read or change a secret of GitHub." The backup sentence stays | R-173 and R-180. R-173 kept UPD-012 as the rule of the Builds path with a note |
| BLD-002 | "The hub must refuse a release whose version is not more than each published version of each selected target." | Add: "The job `publish` refuses a version that is not more than the version of each feed of the target, and refuses to change a file under `<target>/<version>/` that the bucket already holds." | Open: OD-W33 (who publishes and which checks). The form of the check is a recommendation: with no hub there is no list of releases, so the feed and the version folder are the record |
| BLD-041 | "The builder must refuse a commit that is not an ancestor of `origin/main`." | "The builder, or the job `commit` of the release workflow, must refuse…" (the rule itself does not change) | Open, no answer names it. Recommendation: keep the rule; the workflow has it. Note: the workflow file of the tagged commit makes this check, so a tag on a changed workflow can remove it. The protection is the approval of the environment and the tag rule (procedure, "Before the first run") |
| BLD-042 | "The builder must run `bun run gates` with `DATABASE_URL` unset and `BASE_REF` set to the job commit." | "The builder, or the job `gates` of the release workflow, must run…" | Open: OD-W32, and R-005 with CQ-010 ("Do not run gates or tests in GitHub Actions"). The recommendation of OD-W32 was "yes, on your machine only"; on a machine of GitHub this is a new question. The job is in the workflow because BLD-042 asks for the gates before a release. If the answer is no, delete the job `gates` and its name in `needs` of `sign` |
| BLD-045 | "The hub must sign the updater file. … The builder signs nothing." | "The job `sign` of the release workflow signs the updater file with `anima-hub release sign`. The key and its password come from the secrets of its environment, are written to two files that only the job user can read, and are deleted at the end of the step. The build jobs sign nothing. A hub that holds an updater key signs as before." The sentences on logs and errors stay | R-173 for the signature; that the job `publish` does it is OD-W33, open |
| BLD-046 | "The hub signs exactly the bytes it verified (BLD-064), then checks the signature with `ANIMA_UPDATER_PUBLIC_KEY`…" | Add: "The job `sign` signs only a file whose SHA-256 is the one that its build job gave as a job output. The job `publish` checks the signature over the bytes that it uploads, with `plugins.updater.pubkey` of the release commit, before it writes anything." | R-173 for the signature; that the job `publish` does it is OD-W33, open |
| BLD-064 | "The hub must start these checks only after every upload URL of the job has expired. It must read each file from the R2 bucket itself with a signed S3 `GET`… The hub then signs the updater file and writes `<file>.sig`." | For the workflow: "The job `publish` must check each file against the SHA-256 that its build job gave as a job output (not against a file of the same artifact). It uploads each file, reads it back from the bucket with a signed `GET`, and the bytes must have the same size and SHA-256. Each file must answer 200 at `https://releases.anima.ing`. It writes `<file>.sig` with the signature of the job `sign`." | R-173 for the signature; that the job `publish` does it is OD-W33, open |
| BLD-065 | "The hub must check the proposed feed…" | "The hub, or the job `publish`, …" The program makes the feed and checks it with the same function | R-173 for the signature; that the job `publish` does it is OD-W33, open |
| BLD-066 | "…copy the file to its stable name with R2 `CopyObject` and `x-amz-copy-source-if-match: <ETag>`… write `latest.json` with `Cache-Control: no-cache` last." | The same order, by the job `publish` | R-173 for the signature; that the job `publish` does it is OD-W33, open |
| BLD-067, BLD-068 | The same feed for `darwin-aarch64` and `darwin-x86_64`; the macOS feed is written | No change of the rule; "the hub" becomes "the hub or the job `publish`" | R-173 for the signature; that the job `publish` does it is OD-W33, open |
| BLD-069 | "The hub must not write a feed whose version is lower than the published feed of that target." | "The hub, or the job `publish`, must not write a feed whose version is lower than the feed that the bucket holds for that target. A feed of the same version is written again only when it is the same feed." | Open: OD-W33. The second sentence is a recommendation |
| BLD-083, BLD-084 | The certificate is in the login keychain of the builder; the notary credentials are in the keychain profile `anima-notary` | Add: "The job `macos` imports the certificate and stores the profile `anima-notary` in a keychain that it makes for the job and deletes at its end. The identity that signs is the one that `bundle.macOS.signingIdentity` of the release commit names." | R-180 (the keys are secrets of GitHub). R-116 already names these secrets |
| UPD-011 | "The macOS builder must verify the bundle…" | "The macOS builder, or the job `macos`, …" | R-179 |
| R-005, CQ-010 | "GitHub Actions runs only deployment, never gates or tests." | See BLD-042 | Open: OD-W32 |
| R-116 | "the operator keeps the `release` environment (main only)" | The environments allow the tag pattern, and `main` for a trial: the procedure has the list | The operator sets it; R-180 |
| R-117, R-158 item 1 | The hub on the VPS holds the updater key and signs until the release server has published one release | Superseded for the server by R-193 (OD-W34). R-194 keeps the VPS key in place for now; this is not authority to remove it. OD-W37 owns the Builds path |

#### The names of the secrets and variables

The operator sets each one; an agent never does (R-180). R-116 says that seven of them exist in an environment `release`; nothing in this work could read GitHub to confirm that, and R-116 says that environment allows `main` only.

| Name | Kind, environment | What it must hold | R-116 says it exists |
| --- | --- | --- | --- |
| `APPLE_CERTIFICATE` | Secret, `release` | The Developer ID Application certificate with its private key, as a `.p12` file in base64 on one line | Yes |
| `APPLE_CERTIFICATE_PASSWORD` | Secret, `release` | The password of that `.p12` file | Yes |
| `APPLE_ID` | Secret, `release` | The Apple account of the notary service (an email address) | Yes |
| `APPLE_PASSWORD` | Secret, `release` | An app-specific password of that account, in the form `xxxx-xxxx-xxxx-xxxx` | Yes |
| `APPLE_TEAM_ID` | Secret, `release` | The Team ID, ten characters; the same as in the identity of `tauri.conf.json` | Yes |
| `TAURI_SIGNING_PRIVATE_KEY` | Secret, `release-sign` | The text of the file that `tauri signer generate` wrote (`~/.config/anima/updater.key`): one line of base64 | Yes, in `release`. It must move to `release-sign` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Secret, `release-sign` | The password of the key. Do not make the secret if the key has no password | Not named by R-116 |
| `R2_ACCESS_KEY_ID` | Secret, `release-publish` | The access key ID of an R2 API token with "Object Read & Write" for the bucket `anima-releases` only | No |
| `R2_SECRET_ACCESS_KEY` | Secret, `release-publish` | The secret access key of the same token | No |
| `RELEASES_ENDPOINT` | Variable, `release-publish` | `https://<account ID>.r2.cloudflarestorage.com` | No |

`APPLE_SIGNING_IDENTITY` of R-116 is not read: the identity comes from `tauri.conf.json` of the release commit, as the builder reads it (BLD-083). The bucket name `anima-releases` and the address `https://releases.anima.ing` are in the workflow file; they are not secrets.

#### Where the phones join (R-158)

The Android APK is a target of the release (R-158 item 4, task R10): it joins this workflow as one more build job and one more target of `anima-hub release publish`, after task R10 has written its BLD requirements and task M5-5 gives a signed APK. Its signing key is then one more secret, in an environment of its own. The iOS application does not join: it goes to TestFlight from a script on the Mac of the operator (R-158 items 3 and 5).

#### What moves later

To a runner of the operator (R-170): the `runs-on` line of each job; the steps that install tools on the machine of GitHub (the steps named "Install …"); the keychain of the job, which task W2 replaces with the identity for one job; and OD-W18 with task S first. The secrets and the command `anima-hub release` do not change. To the Secrets extension (R-180, task A3): the job `sign` and the job `publish` then ask Anima for the key for one job in place of `secrets.…`; the rule of R-158 applies to where that store opens the key.

#### After the rulings of the evening of 2026-11-18 (R-182 to R-184, R-190 to R-195; version 2.8)

The tasks B8b and B8c are on `main` (3ae44093). The operator then gave eight answers. What each one changes in this section:

| Ruling | What it decides | What changes here |
| --- | --- | --- |
| R-182 | No approval for a release | The environments have no required reviewer. The sentences of this section and of the table that name "the approval of the environment" as a protection no longer apply; the protections are in [releases.md](../procedures/releases.md), "What the operator accepts with this form" |
| R-183 | The version of a commit is `0.<N div 100>.<N mod 100>`, N the number of commits of its history | Task B8f: `deploy/bin/commit-version`. The job `commit` takes the version of a release from the command (the refusal of a tag of version 2.8 went with the tag trigger, task B8g). `trial-bundle.sh` with no version uses the command |
| R-184 | Each change of `main` releases the applications that it affects (OD-W26) | Built in task B8g (version 2.9); the section "A release for each change of `main`" says what |
| R-190 | The workflow runs the gates (OD-W32) | The job `gates` stays. The rows BLD-042 and "R-005, CQ-010" of the table are covered |
| R-191 | The workflow publishes (OD-W33) | Each row of the table that says "OD-W33, open" is covered |
| R-192 | The first public release carries macOS and Linux and waits for his check of the AppImage (OD-W38) | Task B8d waits for that check. The sentence that no AppImage was started on Linux is corrected |
| R-193 | No release server (OD-W34, first part); a machine of Anima as a self-hosted runner is the second way | The row "R-117, R-158 item 1" of the table: the release server is withdrawn. Task U12 is not built |
| R-194 | The updater key on the VPS stays for now (OD-W37) | Nothing. It stays a listed risk |
| R-195 | An agent set two secrets on his instruction; R-180 item 4 is amended | The sentence "an agent never does" above the table of names has that one exception |

The proposed text of the table "The requirements that the workflow changes" can now go into the design specification, except the rows BLD-001 and UPD-007 (first sentence): their text depends on the next section. That is task B8e.

#### The trial of 2026-11-18, and the time of the gates

The first run of the workflow on GitHub (a trial, run 44468487102; HT-036 has the observation) passed in each build job and failed in the job `gates`: the macOS machine of GitHub has no `shellcheck`, which three tests need. The job now installs it. A second fault was behind it: the documents gate compares a screen with the commit of its mockup (PLN-019), and the job had a shallow clone; the job now gets the full history. No other tool is missing for gates 16 to 21: they run `bun` and `git` only, and each was run in a shallow clone on a computer to find this.

The job `gates` took 75 minutes, the macOS build 53 and the Linux build 24. The jobs run at the same time, so a release waits for the slowest one.

| Part of the job `gates` | Time |
| --- | --- |
| `clippy`: compile | 7 minutes |
| Rust tests: compile, with no cache | 20 minutes |
| Rust tests: the run of 6166 tests on 3 cores | 31 minutes |
| The six Go gates | 7 minutes |
| `bun run test` (`deploy/headscale` 6 minutes of it) | 6 minutes |
| Each other gate that ran | 2 minutes |

Recommendations, not built; none changes what the gates run:

1. **A cache of compiled Rust for the job `gates` only** is a safe saving of about 25 minutes. The job holds no secret and nothing that it builds is shipped; a wrong cache could at worst make a gate pass that must fail. The workflow has no pull request trigger and one account writes, so no other person can write that cache. The action that caches must be pinned to a commit, as each other action. The jobs `macos`, `linux` and `tool` must keep no cache: what they build is shipped or holds a key.
2. **With that cache the gates take about as long as the macOS build** (about 50 minutes). A saving beyond that gives nothing until the macOS build is also faster, and that build must not use a cache.
3. **A Linux machine for the gates is not a safe saving today.** The gates were only ever run on macOS. On Linux, `clippy --all-targets` compiles the desktop shell, which needs the packages of the job `linux`, and no run has shown that each test passes there. It needs a trial of its own first. The standard machines of both kinds are free for a public repository (R-193), so the gain would be time only.
4. The run of the Rust tests (31 minutes on 3 cores) is the largest part that a cache does not remove. Two jobs that each run one half of the tests would halve it; that is a change of how the gates run, and a decision for later.

Built on 2026-11-19 (branch `release/first-public`): recommendation 1. The job `gates` installs `sccache`, which the gates runner already uses when it is on `PATH` (`quality/src/gates/cache.ts`), and keeps its folder between runs with `actions/cache`, pinned to a commit. No gate changes: the compiler outputs are kept by their inputs, as on the computer of the operator. No other job has a cache, and a test holds that. Not measured: a cache is filled by the first run that has it and read by the next, and a trial can start only from a commit of `main`, so the two trials that measure it come after the merge. The second trial of that day took 82 minutes for the gates, 62 for the macOS build and 14 for the Linux build; the expected time of the gates with the cache is about 60 minutes, which is the time of the macOS build. The last step of the job prints how much of the compile came from the cache.

Built with it: a job `bucket`, which reads one object of the bucket with the token in the first minute of a release and writes nothing. A wrong token, endpoint or environment rule thus stops a release at its start and not after each build. A trial does not run it.

The plan for a shorter release (operator, 2026-11-19, relayed: gates 82 minutes, the macOS build 62, the Linux build 14; a full gates run on a quiet Mac is 13 minutes; standard runners only). Each number is an estimate until one trial measures it, and a trial can run only from a commit of `main`.

| Target | What is planned | State | What keeps it safe |
| --- | --- | --- | --- |
| 1. The gates on Linux, in parallel jobs for Rust, Go and bun, with a compile cache: 82 to about 20 to 25 minutes | One reusable workflow, `.github/workflows/gates.yml`, that the runner-path session writes and owns (groups of gates in `quality/src/gates/gates.ts`), and that `release.yml` calls in place of its job `gates` | Built on the branch `release/call-gates` (2026-11-19), not run. The workflow `gates` is on `dev` and passed there: 31.5 minutes for a whole run (go 2, bun 6, rust-lint 12, rust-test 31). The job `gates-linux` of the release calls it with `ref`; the job `gates-macos` runs `deploy/bin/macos-tests`; the job `gates` joins them. Each job after `gates` names the result of each job that it waits for, because GitHub skips a job when a job before it in the chain was skipped. The time of `gates-macos` is not measured | The gates were never run on Linux. Some tests run only on a Mac (the Mach-O check, one test of `trial-bundle.sh`, the Keychain code, the access lists of `link/statedir`): the release keeps one macOS job for exactly those until a Linux run is shown to cover them. The split must run each of the 21 gates one time |
| 2. Do not gate one content two times | The first job looks for a run of `gates.yml` that passed for a commit with the same tree as the release commit, and then does not run the gates again | Built on the same branch, not run: `deploy/bin/gated-run` with tests of each case that must not count, and the step `gated` of the job `commit`, which may read the list of runs (`actions: read`). A fault in the list means that the gates run. The Mac tests run in each release | "The same" is the tree of the commit, which holds each file, the workflow and the gates themselves: an equal tree ran the same gates on the same content, whatever branch it was on. Only a run of that workflow file for the branch `dev`, of event `push` or `workflow_dispatch`, in this repository, with the result success, counts; the first job reads it from the API of GitHub, which a branch cannot write. A run for any other branch does not count: the runner-path session says (2026-11-19) that such a run tests the branch merged with `dev`, not the tree of its commit. The workflow has no pull request trigger |
| 3. The macOS build: 62 to about 25 to 30 minutes | Build the two architectures on two machines at the same time, each with no secret, and join and sign them in a third job | Not built. It changes `trial-bundle.sh` and the steps of the job `macos`, which the hosted onboarding session changes now for the daemon and the link service; it comes after that work | With the split, the two jobs that run the build code hold no Apple secret, which is better than today. Not recommended: a cache of the PostgreSQL tree or of compiled Rust in a job whose output is signed. A cache holds bytes that a run before made; they would be signed and shipped with no rebuild from the commit, and the builds are not reproducible bit for bit, so a check of the cache against the commit is not possible. If he wants that cache also, the key must be the hash of `database-tree/postgresql.pin`, the build script, the Rust tool version and the image of the machine, and only a run of `main` may write it; the documents must then say that a signed file can hold bytes of an earlier run |
| 4. His own runner | Tasks W1 to W4, B1 to B5 and S of this plan | Later (R-170, R-179) | OD-W18 and OD-W29 |

Recommendation of the session that writes this: release first with the workflow that two trials proved, with the cache and the job `bucket` of this day, and take targets 1 to 3 after it, each with its trial. A first public release is not the run on which to learn if a new build layout signs correctly.

### A release for each change of `main` (R-184, R-198 to R-204; built in task B8g, version 2.9)

The operator read the design of version 2.8 of this section and answered its seven questions (OD-W40 to OD-W46; R-198 to R-204). This section says what is built. The steps of the operator are in [releases.md](../procedures/releases.md); HT-036 is the check.

#### The applications, and the paths that affect each one

| Application | Released by | State | What goes into it |
| --- | --- | --- | --- |
| Desktop application (macOS universal, Linux AppImage) | The workflow, jobs `macos` and `linux` | Built | Each path of the repository that the map does not put out |
| `anima` alone (Homebrew; tasks R8a to R8d) | A job of the workflow, task B8h | Not built; next (R-203) | `crates/anima-cli` and each crate that it uses |
| iOS application (TestFlight) | Branch TestFlight workflow (B8i, M5-8) | Internal distribution observed. See B8i. | `apps/client`, `apps/desktop` (the phone shell), `link/` |
| Android application (APK, F-Droid, R-181) | Android workflow and F-Droid recipe (M5-5, M5-7). R10 covers the R2 path. | Workflow on `main`. First signed publication open. | The same as iOS |
| `anima-daemon` and the hub (the update of [daemon-and-hub-update-plan.md](daemon-and-hub-update-plan.md)) | That plan | Not built | `crates/daemon`, `crates/daemon-core`; `crates/hub` |

The map is `deploy/release/applications.txt`, and `deploy/bin/affected-applications <from> <to>` reads it. Its rules, as built:

1. **An application is affected unless each changed path is out.** The map names what never goes into an application (for the desktop application: `docs/`, `quality/`, `deploy/`, `crates/rdp-test-device/` and the three documents at the root), with the release commands and the map itself as exceptions. A folder that the map does not know thus releases. A wrong line can keep a release back; it cannot ship a change with no release.
2. **Each change inside the folders of an application releases it,** tests and comments too (R-200).
3. **Not built: the Rust part from `cargo metadata`.** The design of version 2.8 wanted the crates of each program computed. For one application it gives nothing: the desktop application carries each program but the test device. It is needed when `anima` alone joins (task B8h), because a change of the client must not release `anima`.

#### The trigger and the decision

`on: push: branches: [main]`, and a run by hand for a trial. No tag starts the workflow. The first job (`commit`) reads the version that each of the three feeds gives now (`none` for a feed that does not exist; any other answer stops the run), and runs `deploy/bin/release-decision`, which prints `release <version>` or `nothing: <reason>`:

- **The commit is compared with the published version, not with the commit before the push.** The commit of a published version is the commit at that position on the first line of `main`; no file in the bucket holds it. So a change is not lost when a run was cancelled, failed at the gates or was replaced by a newer run. A feed that does not exist releases. The feed that is behind decides, so a target that missed a release gets the next one.
- **A version that is not more than a published version releases nothing** (BLD-002). An old run that a person starts again thus ends with "nothing", and builds nothing.
- **A push that does not keep the first line of `main` fails** (R-201): the tip of `main` before the push must be on the first line of the pushed commit.
- **The switch.** When the decision is a release and the repository variable `ANIMA_PUBLIC_RELEASES` is not `on`, the job says so and nothing builds. The job `publish` also names the variable in its condition.

The reason of each decision is in the summary of the run. When the decision is "nothing", the jobs `gates`, `tool`, `macos` and `linux` do not run, and the jobs after them are skipped.

#### The version and the feeds

- The version of each application that a run publishes is the version of the release commit: N is the count of the first line of `main` (R-201). 0.8.7 is commit 807 of that line.
- Each application and each target keeps a feed of its own (BLD-067). The versions of one application have gaps, and the feeds of two applications do not move together.
- For the phones the same N can be the build number (iOS) and the `versionCode` (Android). F-Droid reads the version from the source; that is a question for task M5-7 of [mobile-plan.md](mobile-plan.md).

#### Two pushes near each other

One concurrency group, `cancel-in-progress: false`: GitHub runs one release, keeps one that waits, and cancels an older one that waits. A trial has a group of its own. A, B and C land while A runs: A publishes, B is cancelled while it waits, C runs next and carries the change of B because it compares with the published version. Releases thus publish in the order of the pushes, and the refusal of a version that is not higher is the second guard (the first job, and `anima-hub release publish`, BLD-069).

#### What is not proven

The push to `main` at `abfffd8cf` reached the bucket read and both desktop builds. The Mac gates failed before signing and publishing. See B8g for the run and HT-036 for the public feed, concurrency and installed update checks.

#### The next two jobs (R-203): original plan and delivery status

1. **`anima` alone by Homebrew (task B8h).** It follows tasks R8a to R8d of this plan, which make the crate publishable, build a standalone `anima` for each target and write the formula and the tap. The job builds `anima` for `aarch64-apple-darwin`, `x86_64-apple-darwin` and `x86_64-unknown-linux-gnu`, the job `sign` is not needed (Homebrew checks a SHA-256, and the macOS files get the Developer ID signature in the job that holds that certificate), and a job publishes the files to the bucket and the formula to the tap. Open before it is built: the map must tell `anima` from the client (`cargo metadata`, above); the push to the tap repository needs a credential, which is a new secret in an environment of its own; tasks R8a to R8c are not done.
   What is ready, and what is left when OD-24, OD-26 and OD-W47 are answered as recommended (the standalone file; the tap of the operator; no crate for now). Ready: the crate builds alone (task R8a), the map knows `cli`, and `release-decision` takes any application of the map. Left, in this order: (a) a job `cli` beside `linux`, with no secret, that builds `anima` for `x86_64-unknown-linux-gnu` with `ANIMA_VERSION` set, and gives its SHA-256 as a job output; the macOS file is built in the job `macos`, which holds the Developer ID, as one universal file that is signed there. (b) A target of `anima-hub release check` and `publish` for the two files: `anima/<version>/anima-darwin-universal.tar.gz` and `anima/<version>/anima-linux-x86_64.tar.gz` with `SHA256SUMS`, and a small feed `anima/latest.json` with the version, so that the first job can decide for `cli` as it does for `desktop`. It needs new BLD requirements in the design specification first (task R8b says so). (c) The formula: a template in this repository with the version and the two SHA-256 values, and a job that pushes it to `TheArctesian/homebrew-anima`. That job needs the tap repository and a credential that can write only to it, in an environment of its own; the operator makes both. (d) HT-041 for the first `brew install`.
2. **The iOS application to TestFlight (task B8i).** R-203 permits workflow delivery. M5-8 adds the branch workflow and records the signed internal build. The first public TestFlight delivery follows R-158. The external group and installed-device checks are in HT-046.

## Groups of cards on the Projects screen (R-285; version 2.15, 2026-11-20)

The operator's words (2026-11-20): "I would also like i think we meantioned it Before but be cable to
select and create project groups here", then "Like just cluster them together this is just a UI think".
On 2026-11-22 the operator chose to share the groups with all users of the same hub. The hub holds group names and membership. Sort order and collapsed groups stay on each client. See R-388. On 2026-11-23 the operator asked for automatic sharing of earlier device groups (G3). The client imports them when it opens Projects and retries on the usual refresh. The hub reuses a matching name without regard to case and only assigns projects that have no shared group. A receipt prevents a retry from undoing a later rename, deletion or removal from a group. The client removes only acknowledged memberships from local storage. Unknown projects and foreign-hub memberships stay on the device. The old storage has no hub address. On 2026-11-23 the operator chose B: an empty earlier group imports into the next hub opened. An explicit empty-import flag requires the hub to support that behavior before the client removes the local name. New groups are shared from creation. If the hub rejects the import schema, the client keeps the earlier device groups and shows update advice. It pauses imports for that visit to Projects; after the hub update, reopening Projects tries again. Shared groups stay usable when only import is unsupported.

- **PRO-059. A group of cards.** A group is a name of 1 to 60 characters that the operator gives to
  cards of the Projects screen. Two groups cannot have the same name when the case of the letters is
  ignored. A card is in one group at most. The hub stores the groups for its users. A
  group never changes a project’s settings, and a source sync never changes a group.
- **PRO-060. Put cards in a group.** "Select" starts a select mode: each card gets a check mark, and
  "Select all" selects each card that the list shows. With one or more cards selected, "New group"
  asks for a name and makes the group with them, and "Add to group" puts them in a group that
  exists. A selected card that is in a different group moves.
- **PRO-061. Show by group.** "Show by" chooses "Status" or "Group". By group, the screen shows one
  head for each group, with its name and the number of its cards in the list, which opens and
  closes; the groups in name order, then "Ungrouped" for each card in no group. The choice and the
  closed heads are kept on this computer. Out of the view by group, a card shows the name of its
  group under its state, also in the list "Left out".
- **PRO-062. Rename and delete a group.** The operator can give a group a different name. To delete
  a group removes the name only: its cards go to "Ungrouped". No project changes.
- **PRO-063. Remove cards from a group.** The operator can remove one or more selected cards from
  their group. A group with no card stays until he deletes it.

### Findings of the Projects screen (2026-11-20)

From the operator's picture of the same day. These are findings for this plan, not tasks; a task
row comes when he asks for the work.

- Each card says "Imported" two times.
- 11 projects show "Needs a look" only because a place that it deploys to is "not confirmed"
  (PRO-004). A proposal that waits for a confirmation is not a fault of the project.
- A long repository name breaks into lines inside the foot of the card.

### The facts of a repository (version 2.25, 2026-12-09)

The operator's words (2026-12-09), about the facts that the hub stores for sort and filter only:
"Yeah the client should be able to read them". The hub stores them from the list of the repositories
and from the history of the default branch (task P0; `store/metadata.rs`), and no contract gave them.

- **PRO-071. The facts of a repository.** Each `ProjectRepository` gives the facts that the hub
  stores from GitHub: the main language, the number of stars, the size in KiB, the time of the last
  commit on the default branch, the number of commits on that branch, and the time that GitHub made
  the repository. Each is null when the hub does not know it. The `anima` command and the MCP tool give
  them (CMD-030). The project page shows them with the other facts of the repository. This
  requirement changes no card of the list: a change of the card is a change of the mockup
  `projects-v2` (PLN-019).

### Groups as glass folders, with drag and drop (approved, R-792)

The operator's words (2026-12-09): "grouping should be way cooler. thinking of more like having all of the
projects appear as folders and maybe like a transparent folder so there's a box with other smaller boxes inside
of it that represent the projects that are in that category group. something like a finder but more transparent",
and "I would really like drag and drop for the projects and for grouping like IOS's dragging apps". The mockup
`projects-v3` (task PL2) shows them. The operator approved the mockup and these requirements (R-792,
2026-12-09: "yes").

- **PRO-072. A group is a glass folder.** In the view by group, each group is a folder with a see-through
  face (the material tokens of the design specification, Section 5.5). Its projects show inside it as small
  chips, so the operator sees what a group holds before he opens it. To open a folder shows its projects as
  cards in its place; the chip becomes the card (a shared-element transition, Section 5.7). Projects in no group
  are loose chips beside the folders. With reduced transparency, the face is solid.
- **PRO-073. Drag a project to group it.** As on iOS: drag a project onto a project in no group, and a new group
  holds the two, with its name field open and "New group" selected; drag a project onto a folder, and it joins
  that group; hold a project over a closed folder, and the folder opens so that the operator can drop it inside;
  drag a project out of an open folder onto the desk, and it leaves its group; drag a project from one folder to
  a different one, and it moves. Each drop sends the same hub change as the select mode (PRO-060, PRO-063). A
  refused change puts the project back where it was and shows the words of the hub. On a touch screen a long
  press starts the drag. The select mode stays, so that each drop has a way with the keyboard and with a screen
  reader. The hub keeps no order of the projects in a group; the chips keep the sort of the screen.
- **PRO-074. The image of a project.** The icon of a project is the first image that it has, in this order: the
  favicon of its site, when a place it deploys to is confirmed and the hub knows the address of the site; its own
  social preview on GitHub, only when the owner set one (not the image that GitHub makes); the logo of its main
  language (PRO-071); the logo of git. The icon shows no letters of the name (operator, 2026-12-09: "otherwise it
  just shows like a standard git logo, or maybe the language it's written in"). The hub fetches each favicon and
  preview and keeps a copy; the client shows only the copies of the hub and fetches no address of a project. The
  logos of the languages and of git are files of the client.

## Tasks

The column "State" of each table holds the state of each task. Change the state in the commit that does the work (PLN-008). The
order is the order of the groups: R, then W, then B, then A (OD-W21, operator, 2026-11-16). S is
the last task of W, B and A.

Group R: correct the release of Anima. It needs no other group. It is tier 0 of the work plan
(OD-W21).

| Task | Content | Needs | Done when | State | Commits |
| --- | --- | --- | --- | --- | --- |
| P0 | Compare PRO-005, PRO-006 and PRO-007 with the code on `main`. Write below this table, for each requirement, if it is built, with the file and the test that show it. Build nothing. | — | The three results are in this plan, and row 4.6 of the work plan agrees with them. | Done. The three results are in "Results of task P0" below these tables. PRO-005: not built. PRO-006: partly built. PRO-007: built differently. The operator decided the differences Q1 to Q4 on 2026-11-17, each as recommended. | Branch `claude/projects-p0-d18079` |
| R1 | The clone address comes from one configuration value with the new name (D5). Change BLD-040. | — | A test proves that the builder clones the configured address. | Done | `e3058276`, on `main` (branch `builds/release-corrections`) |
| R2 | Delete the bundle folder before the bundle step (D1). | — | A test builds one version two times and uploads the file of the second attempt. | Done | `e3058276`, on `main` (branch `builds/release-corrections`) |
| R3 | Add Go to the tool check (D4, BLD-028). | — | A builder with no Go names Go and does not claim. | Done | `e3058276`, on `main` (branch `builds/release-corrections`) |
| R4 | The hub refuses a release when it cannot publish. The client hides the Builds entry and the builder row then (D8, PRO-037, PRO-038). | — | A hub with no updater key refuses `createRelease` with a typed reason. The command and the MCP tool give the reason. The client shows no Builds entry. | Done | `e3058276`, on `main` (branch `builds/release-corrections`) |
| R5 | One name for the macOS application: `Anima.ing.app` (D2; OD-W19, operator, 2026-11-16). | — | The design specification Section 3.11, `carried.rs` and the builder say `Anima.ing.app`. The file names of a release stay `Anima_*` (UPD-010). | Done. Section 3.11 and `carried.rs` say `Anima.ing.app`; the builder already made `Anima.ing.app` and its tests now use the name. | c1e6226e on branch `claude/watchdog-autoupdate-proposals` |
| R6 | The release carries the local hub (D3). | T9 of the S4 tasks; S3 T11 | As T9 of [s4-local-hub-tasks.md](one-click/s4-local-hub-tasks.md) states. This row only points to it. | Done, as T9 of the S4 tasks: the release 0.2.0 carries the programs and the tree. | `f24f4c54`, `aec3c400` |
| R7 | The first release. | R1 to R5; the operator | Each feed answers 200. An installed application updates on macOS and on Linux (D6, OD-16 to OD-18). The operator does this. | In progress. Both macOS feeds gave 0.2.1 and the Linux feed gave HTTP 404 on 2026-11-28. See [the release record](../procedures/releases.md#release-record). The desktop workflow built both platforms at `abfffd8cf`. The Mac gates failed and the workflow skipped updater signing and publication. HT-036 and REL-1 still need the current Linux AppImage launch and installed updates. | [Run 45095045255](https://github.com/TheArctesian/anima.ing/actions/runs/45095045255) |
| R8a | The crate `anima-cli` is publishable (INS-011, INS-012; R-151). One PR. Details: [Tasks R8a to R8d](#tasks-r8a-to-r8d-the-command-line-alone-by-homebrew-and-cargo). | — | `cargo package --list -p anima-cli` lists the schema and no test file. A check fails when the crate version is not the release version. Nothing is published. | Built in part on the branch `release/cli-homebrew`: parts (1), (2) and (4), and acceptance (a), (b), (c), (e) and (f). The package had a fault that only a build of the package alone shows: it used `tokio::fs` with no `fs` feature of its own. Not built: part (3), the version check, which waits for OD-W47; part (5), the build on a clean Linux computer. The entry for R8d is HT-041. | The commits of that branch |
| R8b | The release publishes a standalone `anima` file for each target, with its SHA-256 in the release record (INS-010; OD-24). One PR. | R7; R8a; the operator (OD-24) | macOS universal has the file and its SHA-256 in the record. The Linux x86_64 file waits for the Linux release of R7. Linux aarch64 is not planned. | Not started. Planned only. Blocked until OD-24 is ruled. | — |
| R8c | The Homebrew formula and its tap (INS-010; OD-24, OD-26). One PR, in the tap repository and one line in this repository. | R8b; the operator (OD-24, OD-26) | `brew install` of the formula installs `anima` on a clean Mac, and `anima --version` prints the release version. The Linux check waits for R8b. | Not started. Planned only. Blocked until OD-24 and OD-26 are ruled. | — |
| R8d | The operator publishes the first formula and the first crate version (INS-012; OD-24, OD-26). A human task, with an entry in [need-human-testing.md](../need-human-testing.md). | R8a; R8b; R8c | `cargo install anima-cli --locked` and `brew install` print the release version. The operator sets the entry to Passed. | Not started. Planned only. The agent publishes nothing. | — |
| R9 | After a Builds publish, keep the 3 newest desktop versions of the target and protect any version a live feed names (BLD-086, R-471). | — | Publishing tests for the three-version limit, retry after an R2 error and live-feed protection. A real Builds publish prunes the older files and protects the live feed, [HT-202](../need-human-testing.md#ht-202--the-builds-release-bucket). | Built in the hub Builds publisher and merged to `dev`. The canonical [dev gates](https://github.com/TheArctesian/anima.ing/actions/runs/46140141644) passed on `6fe0a0be4`, which contains the change. Live bucket check HT-202 is open. | `f8fd80290`, `18378de3a`, migration 0966. |
| R10 | The release has a target for the Android application. The hub checks the size, the SHA-256 and the signing certificate of the APK, writes it under `<target>/<version>/`, copies the stable name and writes the feed of the target (RLS-006, RLS-012 of [release-four-platforms.md](../proposals/release-four-platforms.md); as BLD-060 to BLD-066). It needs new BLD requirements in the design specification Section 3.10 first. Hub API, then `anima`, then MCP (CMD-030). | R-158 names it (OD-REL-4) and approves RLS-006 and RLS-012. The new BLD requirements go in the design specification in the first commit of the task (PLN-013). The check of a real APK needs task M5-5 of [mobile-plan.md](mobile-plan.md); the hub side can be built before it, with a test APK that the test signs | An APK that a different key signed is refused. An APK of the release key is at its stable name, and its feed gives the version. | Not started for the hub target. The Android workflow in `f4680ad1c` checks the certificate and prepares an APK for GitHub Releases (M5-5 and M5-7). R10 still owns the hub-side size, SHA-256 and certificate checks, R2 publication and target feed. That feed is required by M5-6. | `f4680ad1c` for the GitHub workflow. |
| R11 | Find out if one computer can build for a hub that is not the hub of its sign-in: the desktop application as a builder for the release server (R-158) while the application is signed in to the hosted hub, and the same for `anima-daemon` (PRO-008, BLD-021 to BLD-024, BLD-029). Read the code, then try it with two local hubs. Build nothing. Write the result in this plan, below "The automatic release of Anima", and in the row OD-W30 of [decisions.md](../plan/decisions.md). | — | The result names the files and the test that show it. If the answer is no, the result names the smallest change, as a new task row. | Done, on the branch `release/runner-path` (2026-11-18; not on `main`). The hub: yes. The command line: yes for the sign-ins and the enrolment, and it has no builder loop. The desktop application: no, it builds only for the hub of its sign-in (from the code, not run). The daemon: one hub for one daemon (from the code). The result is in "The result of task R11"; the record is [r11-two-hubs.md](../research/builds/r11-two-hubs.md). The smallest change is task R14. | The commit that adds this text |
| R12 | The start rule of a release. The hub that can publish reads the Anima repository at a slow interval and, when it finds the version mark that OD-W26 decides on a commit that is an ancestor of `origin/main` (BLD-041) with a version that is more than each published version (BLD-002), it queues the release for each target that has a builder. A setting of the hub sets the rule on; it is off by default. The hub does not start a release two times for one mark (PRO-021). It writes the start to the audit log with the actor kind of the hub (BLD-082, LOG-012), and it sends a failed release to the notification channels. New BLD requirements go in the design specification Section 3.10 in the first commit (PLN-013), with the changes of BLD-001, UPD-007 and OD-12 that the ruling gives. Hub API, then `anima release`, then MCP, then the Settings row (CMD-030). | The rulings of OD-W26 and OD-W27. R11. | A test: a mark on a commit of `main` makes one release, and a second read makes no second one. A mark on a commit that is not on `main` makes none. A version that is not more than the published one makes none. With the setting off, nothing starts. | Not started. Not on the path of R-170: OD-W27 selected the runner path, where a workflow file reads the mark and GitHub is the scheduler (PRO-047). The row stays, because no ruling cancels it and OD-W26 can still select a start rule of the hub. Do not build it. | — |
| WIN1 | Add a native Windows x86_64 desktop client, a local installer and a repeatable build procedure. Port the OS boundary, keep credentials in Windows Credential Manager, and expose only implemented host capabilities. Build and test in the operator's Windows VM. Operator instruction, 2026-11-20: "Add native Windows support". Serves work plan row 4.1. | The operator authorizes this task in this session; no public release is requested | The Windows installer builds, the installed application starts, and platform tests pass. Record remaining manual checks in need-human-testing.md | Built in c3a2c659; the local installer and 157 native shell tests run in the VM. All 21 Linux gates now pass. Awaiting [HT-074](../need-human-testing.md#ht-new-windows-the-native-windows-desktop-client-win1) and Mac regression checks. [Build and test record](../procedures/setup/windows.md) | platform/windows-desktop |
| WIN2 | Native Windows feature parity with the macOS/Linux application: CLI and MCP setup, persistent device link and daemon, power controls, local hub with native dependencies, builder and Windows update packaging. Operator, 2026-11-20, also authorizes a Windows release workflow and landing on dev: downloadable dev trials, native gates, Authenticode publisher signing, updater signatures and the Windows release feed. Reuse shared domain code and port OS boundaries; do not require WSL. Operator, 2026-11-20: "all the same features as we have on mac and linux"; expressed concern about WSL. Serves work plan row 4.1. | WIN1; implementation authorized in this session, no public release or cloud change authorized | Inventory each desktop capability and command; Windows implementations and packaging pass platform tests, and every real-machine check has an entry in need-human-testing.md. No capability is enabled before its implementation exists | Built in c3a2c659, acceptance pending: native CLI/PATH and MCP setup, persistent link/daemon, power controls, PostgreSQL/local hub, gateway, builder and Windows update packaging are implemented. The VM has exercised hosted sign-in, metrics and a Ready local hub. The Windows workspace collection passed 5,762 tests; its one folder-move fixture was corrected and all seven native database tests then passed. All 4,906 client tests pass on Windows; the remaining native gates passed. All 21 Linux gates pass. The MSVC/NSIS package built and installed; all installed and service-copy hashes match, the app connects, and all three native background tasks run. Hardware, standard-user, real-agent, private-update and Mac acceptance remain Open. Operator, 2026-11-20, explicitly permits landing on dev with Mac checks pending. Windows dev artifacts, native CI/install checks, Authenticode signing and feed recovery are built; certificate provisioning and the signed release trial remain pending. See the [Windows build record](../procedures/setup/windows.md) | platform/windows-desktop |
| WIN3 | Run Windows cross-lint, native gates and the unsigned installer trial on `platform/windows-desktop`, with a manual run for an exact revision. Exclude the platform branch from the work that the conductor takes into `dev`. | WIN2; operator approved inclusion in 0.8.25 on 2026-12-01 | The common train requires its Linux and macOS gates. Windows trial artifacts require native gates and installation checks. A public Windows release requires an explicit Windows release decision and exact Windows proof. | Built on the work branch. The changed-path gates and workflow checks passed locally. The common train and the first Windows platform run are the GitHub checks. | `0d3c54373` |
| R14 | The desktop builder can build for a hub that is not the hub of its sign-in (result of task R11): `provideDesktopBuilder` takes a hub origin of its own; the Settings row "Build releases on this computer" names that hub and asks for one sign-in there for the enrolment (BLD-021). The key store already keeps the builder token by hub origin. | A need: the operator keeps the Builds path of today while he uses a different hub each day. R-174 selected choice C of OD-W30, so the runner path does not need it. A change of BLD-020, BLD-021 and BLD-026 in the design specification first (PLN-013) | A test: the application is signed in to hub A, and its builder claims and reports at hub B. | Not started. No ruling names it, and R-174 makes it not necessary for the runner path. Do not build it. | — |
| R13 | The first release that starts with no act of the operator. A human check, with an entry in [need-human-testing.md](../need-human-testing.md) that the commit of B8 adds. | B8 (R-170; it was R12); the ruling of OD-W26; U12; R7 for Linux; a runner machine of each target in operation | The operator puts the mark on `main` and does nothing in Anima. Each feed gives the new version. An installed application updates. The operator sets the entry to Passed. | Not started | — |

## Tasks R8a to R8d: the command line alone by Homebrew and Cargo

Owner: INS-010 to INS-013 in [design-spec.md](../spec/design-spec.md) Section 3.11, and R-151. The operator ruled "ya homebrew and cargo are good cuz the cli can operate alone" (relayed, to be confirmed first-hand). The standalone file, the checksum, the publishing step and the tap are not ruled (OD-24, OD-26). Each task is one pull request. A coding agent builds R8a, R8b and R8c only after the operator rules the open decisions that the row names. Nothing is published before R8d.

Current state, checked on `cd0bbf58`: `crates/anima-cli/Cargo.toml` has no `description`, `repository`, `readme`, `rust-version` or `include`. It gets `publish = false` and the version `0.1.0` from the workspace (`Cargo.toml`, `[workspace.package]`). About 150 `graphql_client` derives in `crates/anima-cli/src/` name `../../contracts/schema.graphql`, a file outside the package. The `build.rs` sets the printed version only when `ANIMA_VERSION` is set. The releases 0.2.0 and 0.2.1 are for macOS only and carry the program as `anima-agent` ([releases.md](../procedures/releases.md)). The Linux feed is not published.

### R8a: make the crate publishable

- **Why.** `cargo install anima-cli` fails today: the schema is outside the package, and the metadata is missing (INS-011).
- **Needs.** Nothing. It changes no contract: K1 to K7 stay as they are.
- **Change.** (1) Add `description`, `repository`, `readme`, `rust-version`, `keywords` and `include` to `crates/anima-cli/Cargo.toml`, with `publish = true` for this package only. `include` lists `src/`, `build.rs`, `release_version.rs`, the schema copy and the readme, and no test. (2) Put one copy of `contracts/schema.graphql` in the package and point every derive at it. The copy is made by one script, and a gate fails when it differs from K1. K1 stays the only source (PLN-016). A symlink is an alternative only if `cargo package --list` then holds the file content. (3) Add a check that the version of `anima-cli` is the release version. (4) Change the "Install" section of `crates/anima-cli/README.md` to name Cargo and Homebrew. (5) On a clean Linux computer, find out if the build needs libdbus and pkg-config for `keyring`. Write the result in the README.
- **Acceptance (pass or fail).** (a) `cargo package --list -p anima-cli --locked` lists the schema copy, `build.rs` and `release_version.rs`, and lists no file of `tests/`. Pass or fail. (b) `cargo package -p anima-cli --locked` builds the unpacked crate. Pass or fail. (c) The copy of the schema equals `contracts/schema.graphql`, and a changed copy fails the gate. (d) The version check fails when the crate version and the release version differ. (e) `cargo publish --dry-run -p anima-cli --locked` ends without error. (f) The CMD-031 coverage test still passes.
- **Check commands.** `cargo fmt --check`; `cargo clippy -p anima-cli --all-targets -- -D warnings`; `cargo nextest run -p anima-cli`; `cargo package --list -p anima-cli --locked`; `cargo publish --dry-run -p anima-cli --locked`; `bun run gates`.
- **Out of scope.** The real publish. A new command. A change to K1 to K7. The daemon (OD-23). The sign-in of a hosted hub (OD-25).
- **Always / Ask / Never.** Always: keep one source for the schema. Ask: before any change under `contracts/`. Never: run `cargo publish` without `--dry-run`.
- **Done.** One commit on `main` that sets the state of R8a with the commit (PLN-008, PLN-009).
- **Claude Code prompt.** Follow AGENTS.md "Start of a session". Claim and build task R8a of docs/plans/projects-and-builds-plan.md: make the crate `anima-cli` publishable. Read INS-011, INS-012, R-151 and the section "Tasks R8a to R8d". Change only what R8a lists. Run the check commands of R8a, then `bun run gates`. Publish nothing.

### R8b: a standalone `anima` file for each target

- **Why.** The formula needs a file that holds only `anima`. Today `anima` is inside the disk image and the AppImage (INS-010).
- **Needs.** R7 for the Linux file; R8a; the ruling of OD-24.
- **Change.** The builder builds `anima` for each target with `ANIMA_VERSION` set, and uploads it as a file with a stable name. The hub checks the file and writes its SHA-256 in the release record (ROL-003). The desktop bundle does not change (INS-002).
- **Acceptance (pass or fail).** (a) A macOS release holds one universal `anima` file, and the record holds its SHA-256. (b) `anima --version` of that file prints the release version. (c) The SHA-256 of the downloaded file equals the record. (d) The Linux x86_64 file has the same checks. It is accepted only after R7 publishes the Linux feed. (e) No Linux aarch64 file is made: that target is out of scope. (f) The disk image and the AppImage are unchanged.
- **Check commands.** `cargo nextest run -p anima-hub`; `cargo nextest run --manifest-path apps/desktop/src-tauri/Cargo.toml builder`; `shasum -a 256 anima` against the record; `./anima --version`; `bun run gates`.
- **Out of scope.** The formula. The crate. A Windows file. The daemon and the hub programs.
- **Always / Ask / Never.** Always: build from the commit of the release. Ask: before any change to the signing of the updater file. Never: sign or upload from an agent session (UPD-012).
- **Done.** One commit on `main` with the state of R8b. The Linux part stays "Not verified" until R7 publishes Linux.
- **Claude Code prompt.** Follow AGENTS.md "Start of a session". Claim and build task R8b of docs/plans/projects-and-builds-plan.md: the standalone `anima` file for each target with its SHA-256. Read INS-010, ROL-003, R-151 and OD-24. Change only what R8b lists. Run the check commands of R8b, then `bun run gates`.

### R8c: the formula and the tap

- **Why.** `brew install` is the first channel of the ruling (INS-010).
- **Needs.** R8b; the rulings of OD-24 and OD-26.
- **Change.** The tap repository `homebrew-anima` holds one formula `anima`. The formula installs the standalone file of R8b for the platform and checks its SHA-256. Its test runs `anima --version`. This repository gets one line that names the tap in [releases.md](../procedures/releases.md).
- **Acceptance (pass or fail).** (a) `brew audit --strict --online anima` passes in the tap. (b) The formula has a `url` of the standalone file and a `sha256` line equal to the record, and no `depends_on "rust"`. (c) `brew test anima` prints the release version. (d) The formula installs no desktop application and no daemon. (e) The Linux check waits for R8b.
- **Check commands.** `brew audit --strict --online anima`; `brew install thearctesian/anima/anima`; `brew test anima`; `anima --version`; `bun run quality:documents`.
- **Out of scope.** A request to Homebrew's own repository. A cask. Publishing the tap (R8d).
- **Always / Ask / Never.** Always: keep the SHA-256 in the formula equal to the record. Ask: before any change to the name of the formula. Never: push the tap; the operator does it (R8d).
- **Done.** One commit in the tap, and one on `main` with the state of R8c.
- **Claude Code prompt.** Follow AGENTS.md "Start of a session". Claim and build task R8c of docs/plans/projects-and-builds-plan.md: the Homebrew formula and the tap, locally. Read INS-010, OD-24, OD-26 and R-151. Push nothing.

### R8d: the operator publishes the first version

- **Why.** A published crate version cannot be deleted, so the operator does the first publish (INS-011).
- **Needs.** R8a, R8b, R8c; the release record of the signed release.
- **Change.** None in code. The operator runs the steps of the entry in [need-human-testing.md](../need-human-testing.md). The commit that builds R8a adds that entry, with the next free number `HT-nnn` (PLN-014).
- **Acceptance (pass or fail).** (a) `cargo install anima-cli --locked` installs `anima`, and `anima --version` prints the release version. (b) `brew install thearctesian/anima/anima` installs the same version. (c) `anima --version` of both equals the version of the disk image (INS-012). (d) The operator sets the entry to Passed.
- **Check commands.** `cargo publish -p anima-cli --locked` (the operator); `cargo install anima-cli --locked`; `brew install thearctesian/anima/anima`; `anima --version`.
- **Out of scope.** Any agent action that publishes.
- **Always / Ask / Never.** Always: publish after the signed release exists. Ask: the operator, for each step. Never: an agent runs `cargo publish` or pushes the tap.
- **Done.** The entry is Passed, and the state of R8d names its date.

## Results of task P0 (2026-11-17)

The comparison is with `main` at `0e7dff86`. It changed no code and no requirement. "Built" here
means that the code and its test are on `main`; it does not mean that a person checked it (PLN-009).

### PRO-005: not built

- The hub knows one provider: GitHub. Its registry of sources holds one declaration
  (`crates/hub/src/lib.rs:273`). `anima source connect` has one subcommand, `github`
  (`crates/anima-cli/src/sources/connect.rs:30`).
- A confirmation changes only the state of the resource and writes the audit entry
  (`crates/hub/src/work/projects/graphql.rs:247`, `crates/hub/src/work/projects/store/choices.rs:68`).
  It starts no sign-in and proposes none. The command (`crates/anima-cli/src/projects/confirm.graphql`),
  the MCP tool `anima_project_resource_confirm` (`crates/anima-cli/src/mcp/tools/projects.rs:137`) and the
  client (`apps/client/src/lib/projects/ResourceRow.svelte:27`: a Confirm button and nothing after it) do
  the same.
- Thus Anima never asks for a sign-in to Cloudflare, Vercel or a different hosting provider. The
  "only" part of the requirement is true, because no such sign-in exists. The part "ask when a
  confirmed project uses the provider" is not built. No test names PRO-005.
- One sign-in is asked before a project exists: GitHub (`apps/client/src/lib/projects/ProjectsScreen.svelte:52`).
  The import needs it (PRO-002). See Q1.

### PRO-006: partly built

- Part 1, a project on owned and on rented compute: partly built. One project can hold one resource
  of each kind at the same time (`crates/hub/migrations/2200_projects_schema.sql:75`), so it can show
  `SERVER` and `CLOUDFLARE` together. But a resource does not record if the compute is owned or
  rented, and a `SERVER` resource has no link to a device of the operator
  (`crates/hub/migrations/2200_projects_schema.sql:66` to 78). See Q2.
- Part 2, a service that holds data about the operator is never a resource: built as written. Only
  four hosting kinds exist: in the hub (`crates/hub/src/work/projects/model.rs:16`), in the table
  (`crates/hub/migrations/2200_projects_schema.sql:69`), in the command
  (`crates/anima-cli/src/projects/resource.rs:29`) and in the client
  (`apps/client/src/lib/projects/words.ts:41`). Each sign proposes hosting
  (`crates/hub/src/work/projects/proposals.rs:11`). Tests: `pro_003_each_sign_proposes_its_hosting`
  (`crates/hub/src/work/projects/tests/proposals.rs:23`) and
  `con_002_the_hub_schema_and_k1_declare_the_same_types_with_the_same_members`
  (`crates/hub/tests/it/contract/tests.rs`), which holds the four kinds to the contract.
- Part 3, a job on an owned machine reads the local copy and does not call the service: not built.
  No job function is built (groups W and A are not started), and no task names this part. See Q3.

### PRO-007: built differently

- Built as written: the code that talks to GitHub and reads its answers is in the provider crate
  `crates/providers/github`, and GitHub is one declaration in the source registry of the engine
  (`crates/hub/src/lib.rs:273`). The engine holds no GitHub name. The names of the contract are
  neutral (`contracts/schema.graphql:1976`).
- Different: the Projects domain of the hub is specific to GitHub. Thirty files (26 of them not tests) of
  `crates/hub/src/work/projects/` import `provider_github`: the model
  (`model.rs:10`), the intake (`intake.rs:8`), and each live read and change of pull requests,
  issues, workflows, history and code (for example `pull_requests/graphql.rs:5`, `issues/graphql.rs:5`,
  `workflows/graphql.rs:5`, `history/graphql.rs:5`, `code/graphql.rs:8`). The store has one fixed forge
  (`store.rs:19`), the table allows only `github` (`crates/hub/migrations/2200_projects_schema.sql:33`),
  and the address of a repository is made from `https://github.com/` (`graphql/views.rs:23`).
- The contract K-E1 permits a part of this: an extension holds the intake of its source (K-E1 Section 3),
  and Section 13 defines the live reads as reads of GitHub.
- The client shows the GitHub mark for each repository (`apps/client/src/lib/projects/RepositoryRow.svelte:18`,
  `detail/Overview.svelte:23`). The command and the MCP tool have GitHub only in their help text.
- Thus a second forge needs a new source and also a change to the Projects domain, to a migration
  and to the client. That is not "changes nothing else". No test names PRO-007. See Q4.

### Decisions of task P0

| Decision | Question | Recommendation | Result |
| --- | --- | --- | --- |
| Q1 | PRO-005 is not built, because GitHub is the only provider with a sign-in. Does it get a task now? And does the sign-in to the forge, which Anima asks before a project exists, agree with PRO-005? | No task now. Keep PRO-005 as it is. The first plan that adds a hosting provider as a source (Cloudflare or Vercel) gets the task: the project page proposes the sign-in when a confirmed resource of that kind has no account. Record that PRO-005 is about hosting providers and that the forge is the exception, because the import needs it. | Decided (operator, 2026-11-17): as recommended. |
| Q2 | PRO-006, part 1: a resource does not record if its compute is owned or rented, and a `SERVER` resource has no link to a device. Must a resource hold this? | Yes, but not now. Add it with the Operations area of the project page (OD-W11, number 1): a `SERVER` resource can name a device of the operator, and each kind says owned or rented. Give it a task in that plan. | Decided (operator, 2026-11-17): as recommended. |
| Q3 | PRO-006, part 3 (a job reads the local copy and does not call the service) has no task. Which task owns it? | Task W1: the contract of the work route states it, and task W4 proves it with a test. No code before W1. | Decided (operator, 2026-11-17): as recommended. |
| Q4 | PRO-007: a second forge changes the Projects domain of the hub, one migration and the client, not only the source registry. Change the code now, or accept this until a second forge is planned? | Accept it now (ETH-009: build for what the operator uses; no second forge is in use). Do not change the code. Record that PRO-007 is met at the engine and in the names of the contract, and that the Projects domain becomes neutral in the plan that adds the second forge. | Decided (operator, 2026-11-17): as recommended. |

Group W: the work route. [jobs.md](../proposals/jobs.md) owns its requirements; the tasks are here so that one
table has the order.

| Task | Content | Needs | Done when | State | Commits |
| --- | --- | --- | --- | --- | --- |
| W0 | The daemon talks to the link over a Unix socket that only it can open, in place of the local port `http://127.0.0.1:<port>` (R-172; SF-004; K8 Section 1). Owners: K8 ([daemon-push.md](../../contracts/daemon-push.md)) for the transport of the daemon, and LNK-008 of [s1-link-tasks.md](one-click/s1-link-tasks.md) for the sockets of the link. First commit: the new text of K8 Section 1 (R-172 is its ruling, CON-001): the path of the socket, its owner and its mode for a user installation and for a system installation on Linux, where the daemon has a user of its own; how the daemon knows that the other end is the link; and what an installed daemon with the old origin does after its update (ROL-018). Then `anima-link device` (Go, `link/`) makes the socket, the daemon (`crates/daemon`, `config/origin.rs`) uses it and accepts no `http` origin on a port, and the installation writes the new origin. It adds no function of the hub API, so no command and no MCP tool (CMD-030). | — | A test: a program of a different user, and a program of the same user that is not the daemon where the system can tell them apart, cannot open the socket; the daemon sends no token to a TCP port; a daemon with the old origin still pushes after its update. An entry in [need-human-testing.md](../need-human-testing.md): a machine that reaches a hosted hub through the link still pushes and renews. Then SF-004 can be closed by the operator. | Built, not checked: [HT-037](../need-human-testing.md) is Open. Built (2026-11-18): the new text of K8 Section 1 and of MET-020; `anima-link device -daemon-socket <path>` makes a socket with mode 0600 and does not start when other users can reach its folder; the daemon's link origin is `unix:<path>`, it checks the folder and the socket before it makes its client, it sends nothing to a TCP port and refuses `--hub http://127.0.0.1:<port>`; a daemon with the old origin keeps its files (ROL-018) and uses `link.sock` in its own folder. Different from this row when it was built: no installation wrote the new origin then. It does now (checked in code on `dev`, 2026-12-05): HM-D16 of [hosted-mode.md](../proposals/hosted-mode.md) is decided (R-206), and the desktop application makes the socket for the daemon and enrols the daemon at `unix:<socket>` (tasks HM-T17 to HM-T19, in `dev`; no person checked them, HT-061 is Open). HT-037 stays the check of the socket itself and still runs against a hub that the operator starts in the link mode. A program of the same user as the daemon can open the socket: the system cannot tell it from the daemon, and K8 says so. Not Done before HT-037 is Passed. | Branch `daemon/w0-link-socket` |
| W1 | The contract of the work route: claim, report, log, stop, a secret for one job, the work types `build` and `runner`. It states that a job reads the local copy that Anima holds and does not call the service (PRO-006, Q3). | R-160 (2026-11-18) is the ruling that changes R-115 ([jobs.md](../proposals/jobs.md), "Needs"); this task no longer waits for a ruling. The contract and the security review of the work route come before code | The programme accepts the contract. | Done (R-209, below). The contract was written as a proposal: [work-route.md](../../contracts/work-route.md) (K10, version 0.3). Its security review is done as a separate pass; the twelve findings are SF-003 to SF-014 of [security-findings.md](../security-findings.md), four of severity High. Version 0.2 has the changes that the review asked for. The operator decided the four findings that needed him: SF-004 (R-172, task W0), SF-003 (R-185: a list of repositories at each machine; a machine with no list refuses), SF-006 (R-186: the device list now, the device key as task W7) and SF-013 (R-187: Accepted). Version 0.3 has those answers. SF-013 is Accepted; the others stay Open until code exists. The operator accepted the contract, version 0.3, on 2026-11-19 (R-209), with the sentence of its Section 14; each open finding keeps the state of [security-findings.md](../security-findings.md). Done (R-209). The status line of the contract and the one sentence of K8 are changed. Later versions (checked against the status line of the contract, 2026-12-05): version 0.4 and version 0.5 hold the container work types, after their own security review (task H14 of [hosted-applications-plan.md](hosted-applications-plan.md); R-226 to R-238, R-246); version 0.5 is in force by R-251. The TH30 amendment (Section 6.5) is accepted by R-460. Version 0.6 (the copy of the data before an update, task H61) is accepted by R-689 (2026-12-05); nothing of it is built. K10 is version 0.6. The point W1-P4 (the key of a device) is still not in the contract: it is task W7. | R-209, R-251, R-460, R-689; branches `release/runner-path`, `contracts/k10-accepted` |
| W2 | The isolation design, with prototypes: the container runtime on Linux, a workflow that needs Docker, the build user on a Mac, a signing identity for one job (PRO-029). | — | A record with measured results on one Linux machine and one Mac. The security reviewer and the operator accept it. | Done (R-467, 2026-11-23): the design of Section 4 of [w2-isolation.md](../research/work-isolation/w2-isolation.md) is accepted with the conditions PRO-064 to PRO-070, by an agent with the delegation of the operator ("for w2 design use your best judgment"), after two separate reviews. The measurements that Section 5 of the record lists stay to do; each is a test of W4 or of S, or a condition of PRO-064 to PRO-070, not an accepted fact. | Branch `release/runner-path` |
| W3 | The hub: one queue for work, the placement function, the log store (PRO-050, PRO-051). Hub API, then `anima`, then MCP. It is built in two parts. Part 1, the routes of the accepted contract K10 (R-209) and what is behind them: the domain `work/jobs` with the schema `jobs` (the jobs, their attempts, their log, the state of each machine for work); the lease rules of the build queue moved to one shared place and used by the two queues, not written a second time (PRO-050; the builds become jobs of this queue in task A4 (R-809; before it, "in task A2"), and until then the build queue of `fleet/builds/` is not changed in what it does); the pure placement function (PRO-051; the time is a parameter); `POST /work/v1/claim` and `/work/v1/report` with the credential, the limits and the refusals of K8; `POST /work/v1/secret`, which answers `SECRET_REFUSED` to each request, because no purpose has a source before tasks B2 and A2; the end of a lease and of an attempt that is too long in the upkeep; the audit entries and the events of K10 Section 10; one function of the hub that puts a job in the queue, for tasks B4 and A2. Part 2, what a person and an API key use: the list of the jobs with their log, the stop of a job, "takes work" off for a machine in the hub, and the devices that get jobs with secrets for a project (R-186). Part 2 adds root fields to K1 (`contracts/schema.graphql`), which changes only by a ruling (CON-001): R-270 approves the fields of OD-W50 and OD-W53 together. The `anima` command and the MCP tool come with part 2 (CMD-030): part 1 adds no function that a person calls. | W1 | The gates pass. The release of Anima still works through the old path. | Built, not Done (state checked against `dev`, 2026-12-05). Part 1 is built on the branch `hub/w3-work-queue` (2026-11-19, in `dev`): migration 0980 (schema `jobs`; the range is recorded in `contracts/database.md`), the domain `crates/hub/src/work/jobs/`, the lease rules in `crates/hub/src/clock/lease.rs` for the two queues, the three routes in `crates/hub/src/fleet/metrics/ingest/work.rs`, the sweep in the upkeep, the bodies and the three refusal codes in `daemon-core`. Tests: 24 of the rules and 12 through HTTP with a database. Two things that part 1 did not build and that K10 asks of the hub later: the hub does not yet stop a waiting `runner` job before a rollout (K10 Section 12; no rollout exists, task U6), and no `runner` or `project_secret` is given (tasks B2 and A2). Since then the route of a secret also gives a `repository_token` for a private source build to a machine that holds the pin of the project (K10, "Private source checkout capability"), and the files of an application; each other request is still refused. Part 2 is built and in `dev` (R-270, R-469): K1 has `jobs`, `job`, `stopJob`, `setDeviceWork`, `setProjectWorkDevices`, `setProjectWorkMachine` and `setDeviceWorkExcluded` and the field `placement` of a job ([work-jobs.graphql](../../contracts/work-jobs.graphql), `contracts/schema.graphql`; the operator approved the exact SDL under R-469). The hub serves them in `crates/hub/src/work/jobs/graphql.rs` and `graphql/change.rs`. `anima job` has the commands (list, get, stop, device-work, project-machine, device-excluded and the project devices), and the MCP tools are `anima_job_list`, `anima_job_get`, `anima_job_stop`, `anima_job_device_work`, `anima_job_project_machine` and `anima_job_device_excluded`; the person-only choice of devices for a project secret (`setProjectWorkDevices`) has a command and no MCP tool (MCP-005). The one argument of OD-W53 that is not in K1 is `deviceId` on the function that puts work in the queue: tasks B4 and A2 add it with their own mutations. Part 3 (R-259, 2026-11-19: "A: keep the queue, add reasons and pins"; built on the branch `hub/w3-placement-reasons`, 2026-11-20, see the end of this cell): (a) a reason for each placement decision. The placement function gives, for a machine that asks and for each job that it looked at, the requirement that failed or "fits"; the hub stores the last decision of each job for each machine and builds one line from them, as "studio: has cargo 1.83 and 22 GB free; laptop refused: 2 GB free"; the line is data (MCP-008). (b) An audit entry for each decision that gives a job to a machine, with the reason and each machine that was refused (ROU-005); no secret and no prompt. (c) Pins and exclusions (ROU-006): a job can name one machine, and then only that machine gets it and no different machine ever does; the operator can pin a machine for a project and can exclude a machine from work that names no machine; an excluded machine still takes work that names it. (d) The free memory as a tie-break only: for 20 seconds after a job came into the queue, a machine that asks does not get it when a different machine that fits, and whose last claim is at most 30 seconds old, said that it has more free memory; after 20 seconds the first machine that asks and fits gets it. The time is a parameter; a test proves that the second machine gets the job inside the 20 seconds and that the first gets it after them. For this the hub keeps what the last claim of each machine said (types, kinds, system, free). (e) When no machine fits, the job waits (JOB-014 as changed); a job that names a machine that cannot fit is refused at once with the reasons. The list of queued work with its reasons is the one list of task W6, with the fields of OD-W50; there is no second list and no `anima routing log` of its own. Part 3 changes no contract: K10 Section 2 stays (the hub never opens a connection to a machine). Part 3 as built (2026-11-20, branch `hub/w3-placement-reasons`): migration 0981 (the machine that a job names, what the last claim of each machine said, the exclusion, the table of the pins of projects, the table of the last decision for each job and machine); the rules in `crates/hub/src/work/jobs/placement.rs` and the line in `reasons.rs`; the functions `pin_project`, `unpin_project`, `exclude` and `placement_reason` of the hub in `pinning.rs`, each with its audit entry; the audit entry of the start of an attempt is the record of the decision (what the job asked of a machine, the line, each machine refused with its code and its free memory and disk; no parameter of the job). Tests: 13 of the rules and 5 through HTTP with a database, with the two of the 20 seconds. Three readings that the text did not fix, each recorded here so that a ruling can change it: (1) a job that names a machine, or whose project has a pin, is refused when it comes into the queue only for a cause that cannot change by itself (the machine never asked this hub for work, its switch is off at the machine or in the hub, the type, the kind, the system or the architecture); too little free memory or disk at that moment is not a refusal, the job waits for its machine. (2) The name of a job wins over the pin of its project. (3) A job waits only for a machine that asked in the last 30 seconds, can take a job and said more free memory; the same free memory is not more. Not built when part 3 was written (since built, see part 2): no person and no API key could call the pin, the exclusion or the reason, because that needed root fields of K1 (OD-W53, with OD-W50); the `anima` command and the MCP tool came with those fields (see part 2). Not Done: the two things above wait for B2, A2 and U6, and a human check of the queue on real machines is not recorded. | Branches `hub/w3-work-queue`, `hub/w3-placement-reasons`, and the merge of K1, CLI and MCP of R-270 (`d2b082a8c`, `c19044288`) |
| W4 | The daemon: do a container job and a native job on a Mac, and delete each thing at the end (PRO-029). A test proves that a job reads the local copy and does not call the service (PRO-006, Q3). | W1, W2 for isolated jobs. The same-user `agent_thread` path follows TH30. | A test proves that a job cannot read the daemon token or the home folder, and that nothing stays after a stop. A test proves that a machine with no list of repositories refuses each item that names a repository, and that a machine with a list refuses a repository that is not in it (R-185, SF-003). | In progress (state checked against `dev`, 2026-12-05). The part that needs no result of W2 is built on the branch `daemon/w4-work-route` (2026-11-20, in `dev`), and runs nothing: `crates/daemon-core/src/work/` reads an item that the hub gave and refuses it by the fixed causes of K10 Section 5 (`checks.rs`: the type, the kind, each member and value, the secrets of the type and of the origin, the version of the runner program, the switch, the policy, the isolation, a machine that is not clean, the list of repositories); the list of repositories that the owner of the machine sets (`work_repositories.rs`; R-185: no list, no work); the report of a refusal (`refusal.rs`); and the entry of the machine's own log (`record.rs`, SF-012; it holds the purposes of the secrets and no value). Tests: 10, with each cause of the table and the rules of R-185. Branch tip `80ddcc062` is in dev. Commits `48d3b9e02` and `65a430444` cover validation only. TH32 is built for protected Linux HTTPS (`4be15d44c`, native tests `c084a06d9`): the claim, dispatch, receipt and recovery path for the `agent_thread` type under K10 Section 6.5, as the signed-in user on a device the operator owns alone before W7 (R-292, R-186; [agent-threads.md](../proposals/agent-threads.md), row TH32). The checks HT-207 (Linux) and HT-206 (a Mac) are Open, and the same-user Linux link socket still needs protected peer authentication before it carries K10 grants. The hosting container path is built too: task H5 (HOST-002, in `dev`, `4bee5fa3d`, 2026-11-26) queues a start, stop or restart of a container as the work type `container_action`, and the daemon takes it and the applications program runs it (`anima containers start`, `stop`, `restart`; check HT-258, Open). Other types that the daemon claims today are the application apply and remove types (hosting), the model work types (compute) and, on AnimaOS Linux, the public `source_image_v1` build, run by the root owner `anima-os-execution` through one coordinator of the daemon (details: "Needs", from "Local AnimaOS build strategy selection"). That path is not the general job: each of these types is one fixed program of Anima, and no job code from a project runs under the general claim loop. W2 is accepted (R-467) and HT-065 is Passed. General job and container execution must meet PRO-064 to PRO-070. That remaining work is the general job: the general claim loop for `build` and `runner` items with job code (the daemon claims work today only for the fixed types above), where the switch, the list and the log of the machine are kept so that a job cannot write them, each isolation, each start of a program, the clean-up, and the tests that a job cannot read the daemon token or the home folder. With no isolation each item is refused `no_isolation`. Wave 1 builds it on Linux (`daemon/w4-linux-jobs`); a native job on a Mac is wave 2. The Linux part is built on the branch `daemon/w4-linux-jobs` (2026-12-05): the program `anima-jobs` (`crates/anima-jobs/`) runs each job in its own rootless podman container as the system user `anima-jobs` with its own range of subordinate IDs (PRO-065), in the system unit `anima-jobs.service` whose `IPAddressDeny` denies the loopback, each private and link-local range, and before each job the current public addresses of the computer, of its router (one STUN request) and of the hub, which a root step started by a path unit adds (PRO-064, R-748), with `--init`, a stop of 10 seconds, limits of memory, processes and processors that hold in the cgroup of the unit, the job folders on an ext4 file system of their own the size of the disk limit, and the removal of the container and the folder after each end and at each start (PRO-066); the admin step `anima-daemon jobs on|off` makes the user and the range, installs the jobs program only when it is a file of root, and has the installed program write its settings and units as root (`anima-jobs setup`); `anima-daemon work repositories` sets the list of the machine (R-185); the claim loop of the daemon (`crates/daemon/src/runtime/jobs.rs`) asks for a `runner` item each 10 seconds only while the switch is on, a list is set, the machine is clean and the jobs program says that its network rule holds, holds the lease and the secrets, and writes the switch, the list, the flag `unclean` and the log of the machine in the daemon folder, which the unit of the jobs cannot see. Tests: a job cannot read a token file or the home folder, does not reach a service of the computer, and leaves nothing after a stop, a limit or a kill (real containers, `crates/anima-jobs/tests/it/`). Not covered: the system unit (HT-312); a `build` has no steps until A2, so the claim names `runner` only; the hub refuses the secret of the runner until B2, so each runner item ends `secret_failed`; on AnimaOS the source work holds the one claim of the device (SF-011), so the loop does not run there; the native job on a Mac is wave 2; `anima-daemon jobs on` does nothing when the unit exists, so a new version of the program needs `jobs off` and `jobs on`. The security review of the branch is in security-findings.md (SF-422, SF-420, SF-419, SF-416, SF-417, SF-418, SF-421); the branch builds a correction of each finding of Medium severity, and the findings of Low severity SF-418 and SF-421 stay open. | Branches `daemon/w4-work-route`, `daemon/w4-linux-jobs` |
| W4-mac | The Mac part of W4 with the native jobs of W5 (PRO-011, PRO-022 to PRO-024, PRO-064, PRO-066 to PRO-069): the daemon on a Mac does a `runner` job as the build user of the Mac (Section 4.3 of [w2-isolation.md](../research/work-isolation/w2-isolation.md), R-467), with the clean-up and the limits; the admin step that makes the build user is the setting "native jobs" of PRO-024 at the Mac. It reuses the claim loop and the jobs program of the Linux part of W4. It adds no function of the hub API, so no command and no MCP tool (CMD-030). | W2, the Linux part of W4 | A test proves that a job cannot read the daemon token or the home folder of the person, and that nothing stays after a stop. A Mac that is not set on for native jobs names no `native` kind in its claim (PRO-024). An entry in [need-human-testing.md](../need-human-testing.md) for each part that needs a real Mac. | Testing (on Nightly, `staging` at 5003f617f, 2026-12-17). Built on the branch `daemon/w4-mac-jobs` (2026-12-05), not run on a Mac: the Mac part of `anima-jobs` (`crates/anima-jobs/src/native/`) runs as the launch daemon of root `ing.anima.jobs`, takes connections of the user of the daemon only, and runs each job as the hidden build user `_animabuild` (a group of its own, no shell, no password) in a job folder below `/private/var/anima-jobs/jobs`, under a sandbox profile that hides `/Users` and the home folder of the daemon, permits writes only in the job folder and below the home folder and the temporary folders of the build user, and denies the Docker sockets, the socket of the program and the loopback address (`crates/daemon-core/src/work/native.rs`); a rule of `pf` in the anchor `com.apple/250.AnimaJobs` refuses each packet of the build user to the loopback, each private, link-local and shared range, the addresses of the hub and each address and network of the interfaces of the Mac, and each new TCP connection in (PRO-064), and before each claim the program checks that the build user is a member of no group of the people (`wheel`, `staff`, `admin`, also through a nested group) and a probe as the build user proves the walls; the limits: processes and file size by `ulimit`, memory and disk measured each 10 seconds; at each end, stop and start of the program every process of the build user ends and the job folder, the home folder and the temporary folders are made empty (PRO-066, PRO-068); the admin step `anima-daemon jobs on|off` of a Mac makes the build user and the settings of root `/private/etc/anima/jobs.json`, which are the setting "native jobs" (PRO-024): without them the daemon names no `native` kind; the claim loop of W4 runs on a Mac with the kind `native` and the OS `macos`. Tests: the sandbox profile denies a stand-in of the daemon token and the home folder, writes outside the job folder, a hidden socket and a loopback service (macOS job of the gates, `crates/anima-jobs/tests/it/native.rs`); the steps of the admin step (Linux). Not covered: the build user, `pf`, the launch daemon, the clean-up, the limits, a real runner and Xcode (HT-322); the resolver of macOS for the build user is an open point of the starting session. Findings of the security review: SF-436 and SF-437 are accepted until a later step (R-763); SF-434 is corrected in the code, not run on a Mac; open: SF-435, SF-438 and SF-433. | Branch `daemon/w4-mac-jobs` |
| W4-mac-mem | The memory limit of a native job measures the physical footprint of each process of the build user with `/usr/bin/footprint`, not the sum of the resident memory, so that compressed and swapped memory count (SF-437; R-763). The program reads the output of `footprint` for the processes of the build user at each measure of 10 seconds; a measure that cannot run ends the job with `isolation_failed`. | W4-mac; a Mac to read the output format of `footprint` | A test on a Mac: a job that holds more compressed memory than its limit ends with `limit_memory`. SF-437 is closed. | Not started | — |
| W5 | "Takes work" for each machine, and "native jobs" for each Mac (USE-004, USE-008, PRO-024). The switch at the machine is built by task L1-6d of [compute-plan.md](compute-plan.md) (`anima-daemon work on` and `off`, the file `work-switch` in the daemon folder), because model work needs it first; this task keeps the switch in the client, USE-008 and the native jobs of PRO-024. The hub switch for one machine (`setDeviceWork`), the exclusion (`setDeviceWorkExcluded`) and their commands and MCP tools are built in task W3 part 2 (R-270), so this task adds only the client and the native jobs. | W3 (built); native jobs need W4 on a Mac | A machine that is set off at the machine refuses work from the hub. | Built, not checked: HT-317 of [need-human-testing.md](../need-human-testing.md) is Open. The client part (2026-12-05, branch `client/w5-takes-work`): the read-only K1 field `Device.work` (`onAtMachine`, `onInHub`, `heldOffUntil`, `excluded`; R-756, OD-W57), the port `WorkStates` of the domain `devices` (`crates/hub/src/fleet/devices/work.rs`, so that `devices` does not import `jobs`, REPO-004) that `work/jobs` fills at wiring (`crates/hub/src/work/jobs/device_work.rs`), with a loader of the device page, the line "Takes work" of `anima device get` and the field in `anima_device_get` (CMD-030); the card Work on the Overview tab of a device (`apps/client/src/routes/devices/[id]/overview/side/WorkCard.svelte`, frame 7 of the mockup device-overview-v2) with the text of USE-008, the switch "Takes work" of the hub (`setDeviceWork`) and the switch "Only work that names it" (`setDeviceWorkExcluded`, ROU-006). Tests: 3 of the rules and 1 through GraphQL with a database in the hub, 1 of `anima device get`, 7 of the client with a fake hub. Three readings that the text did not fix, each recorded here so that a ruling can change it: (1) the card shows only on a device whose metrics come from a daemon and that is not the hub, because no other device asks the hub for work; (2) the list of task W6 does not show the switch: it lists work, not machines; (3) `setDeviceWork` on a machine that never asked this hub for work makes its row with the switch at the machine off, so the card says "Off at the machine" until the machine asks once. Not built here: the native jobs of a Mac (PRO-024), which task W4-mac builds. Wave 2. | Branch `client/w5-takes-work` |
| W6 | The list of what runs, in the hub and in the client (PRO-026, PRO-052). | W3 | The area shows a build and a session, and shows nothing when nothing runs. | Built, not checked: [HT-311](../need-human-testing.md) is Open. The hub needs no change: the approved K1 fields `jobs(state)` (OD-W50, OD-W53, R-469) with their placement line, and `sessions(live: true)`, give the one list; their `anima` commands and MCP tools exist (`anima job list`, `anima_job_list`, `anima_sessions_list`). The client (`apps/client/src/lib/work/running/`): Running now, at the foot of the bar above Live sessions, has one row for each work item that waits or runs; it asks for the five states that are not an end in one request, because K1 filters `jobs` by one state, and asks again each 10 seconds while the window shows, because K1 has no subscription for work items. A row has the icon of the work, a live dot while a machine holds it, the name of its repository or else its type, its state and its time; its tooltip is the placement line as plain text (MCP-008); it opens the page of its machine, or Projects or Devices while it waits. At most five rows, then a count. Three readings that the text did not fix, recorded so that a ruling can change them: (1) the open sessions stay in the entry Live sessions directly below Running now (R-255, R-687) and are not repeated as rows, so the area of PRO-026 is Running now with Live sessions; (2) waiting work is a row, because W3 part 3 makes this list the one list of queued work with its reasons; (3) the phone bar has no Running now, as it has no Live sessions. The mockup is frame 4 of [bar-v3](../mockup/bar-v3/index.html). Tests: 6 of the rows and 4 of the area with a fake hub. Wave 1 | Branch `client/w6-running-list` |
| W7 | The key of a device that signs each request of the daemon, so that a daemon token alone gets no secret (R-186; SF-006; point W1-P4 of contract K10). The text is K10 Section 15 and K8 Section 12 (R-750). The build follows K10 Section 15.11: (1) the key of the device, its enrolment, the signature of each route of K8 and K10, the refusal, the first 7 days, the rotation and the loss; (2) the functions for a person of K10 Section 15.10, each a K1 mutation or field with an `anima` command, and no MCP tool for a mutation (CMD-030, MCP-005); (3) the key of the hub and the key of the operator for the applications program. | W3, W4. It must be done before a machine that the operator does not own alone takes work (R-186) | A test: a request with a correct daemon token and no signature, or a signature of a different device, gets no secret and no item with a secret. | In progress (branch `daemon/w7-device-key`). Ruled by R-750 (2026-12-05; OD-W55 decided). Built: step 1 for each route of K8 and K10 that the hub serves now: the key in `daemon-core` and the key store of the daemon (the TPM 2.0 on Linux, else a file; macOS and Windows use a file until the Secure Enclave and the Platform Crypto Provider are built), migration 0724, the identity of the hub, the key at the enrolment, `POST /daemon/v1/device-key` with the first 7 days, the check of the signature with its replay window, the rotation with the renewal, and the refusal of each route that needs a `confirmed` key; step 2: the K1 field `Device.deviceKeys` and the mutations `confirmDeviceKey`, `rotateDeviceKey` and `removeDeviceKey`, closed to an API key, each with its audit entry, with `anima daemon key show|confirm|rotate|remove` and the key fields in `anima device show`. Tests: the row's rule (`tests/it/jobs/application_apply/device_key.rs`), the enrolment, the 7 days, the rotation and the mutations (`tests/it/daemon/device_key*`). Not built: the reaction of the claim loop of the daemon to `SIGNATURE_REFUSED` (after W4-Linux is on `dev`); `anima-daemon device-key show` (the daemon logs its key identifier for now); the notification of a `waiting` key (an event only); the removal of the key with the metrics source; step 3 (the key of the hub on container items and the key of the operator); an audit entry for a key that the daemon route adds or that a rotation retires (an event only); a second check of the key just before the write of a claim, a secret or an artifact. A separate security review of the branch: the renewal now writes only while the key that signed it is still `confirmed`, a `confirmed` key that does not read refuses the request, and the daemon takes no correction of its clock of more than one hour. R-811: each daemon route of managed code is signed, the checkout gives no repository token and the polls and the hand-off routes give nothing to a device with no `confirmed` key, and the daemon signs the checkpoint routes too (`tests/it/daemon/device_key/managed_code.rs`). R-812: each `Accepted` of a device with no `confirmed` key gives the identity of the hub, and a daemon enrolled before W7 keeps it and then gives its key. R-813: `POST /daemon/v1/device-key` takes the token alone, and the key of a device after a loss is `waiting` until the operator confirms it. R-814 (assignment in merge `9557d5695`, operator, 2026-12-11, in chat: "no thats fine"): the daemon routes that `dev` added before this merge (the reads and the content of sessions, the requests and the copy of sign-ins, and the batch members `session_references` and `sign_ins`) do not need the signature of the key; of those routes, only the summaries of threads need it. Human checks: HT-386 and HT-384. The build is wave 2 | Branch `daemon/w7-device-key` |

Group B: runners.

| Task | Content | Needs | Done when | State | Commits |
| --- | --- | --- | --- | --- | --- |
| B1 | Prove the facts that the documentation does not state, on a test repository of the operator: the labels of a JIT runner (F12), the life of an unused JIT configuration (F6), `vars` in `runs-on` for a branch and for a fork (F13), the memory of one idle runner. | The operator's account. The steps are in "Task B1: the steps for the operator" below this table, with one more fact for OD-W31 (the identity token of a job) and one for the contract K10 (how the runner takes the JIT configuration) | Each result is in the table "Facts of GitHub". | Not started. The steps are written (2026-11-18); the operator does them. | — |
| B2 | The GitHub provider: make a JIT configuration, remove a runner, list runners, read queued jobs, read the fork settings (PRO-049). | A contract change for the new `Change` values (K-E1 Section 13): the text is the section "The GitHub provider for runners (task B2; draft for a ruling, OD-W56)", approved by R-757 (OD-W56). The build waits for a build request of the operator | Each function has a test with a recorded answer. The JIT configuration is not in a log or in `Debug` output. | Not started | — |
| B3 | The daemon, work type `runner`: get the program, check it, run it in isolation for one job, delete it (PRO-039, PRO-043). | W4, B1 | A workflow of the test repository runs on a Linux machine and on a Mac. Nothing stays on the machine. | Not started | — |
| B4 | The hub: runners on and off for a project, warm mode, the next runner after each job, the audit entries (PRO-042, PRO-046). Hub API, `anima runner`, MCP tools (PRO-053). | W3, B2 | With runners on, two jobs in sequence each get a new runner. With runners off, GitHub lists no runner of Anima. | Not started | — |
| B5 | The set-up in the client, and the pull request that changes `runs-on` (PRO-044, PRO-045). | B4 | From a project page, one press and one merge make a workflow run on an owned machine. Use a private test repository: `TheArctesian/anima.ing` gets no runner before W2 and S are accepted (OD-W18). | Not started | — |
| B6 | On-demand mode (PRO-042). | The webhook receiver (WHK); B4 | With no idle runner, a queued job gets a runner. A lost delivery is repaired by the poll. | Not started | — |
| B7 | Runners for an organisation (PRO-048). | A need of the operator; a new permission | Parked. | Not started | — |
| B9 | The set-up for a coding agent, and the text to copy (PRO-054 to PRO-058; R-170). The section for runners on the project page with each step and its state; the query, the command `anima runner setup` and its read tool; the refusals of PRO-057 with their sentences; the text of PRO-058 from one source, with `anima runner prompt` and the "Copy" control; the test of the text. Hub API, then `anima`, then MCP, then the client (CMD-030). The mockup of the project page changes in the same commit (PLN-019). | B4, B5. The approval of PRO-054 to PRO-058 (R-170 gives the direction only) | A coding agent that gets only the text and the MCP server brings a private test repository to the merge that the person makes, and says which steps the person must do. The test of the text passes. An entry in [need-human-testing.md](../need-human-testing.md), which the operator sets. | Not started | — |
| B8 | The release of Anima as a workflow of GitHub Actions on an owned machine (model (b)). A workflow file that runs only for the version mark of OD-W26 on `main` and never for a pull request; a hub function that takes the bundle of a runner job, with the checks of BLD-060 to BLD-066 before the hub signs; the signing identity of the Mac for one job (W2). The updater key and the R2 token do not go to GitHub (R-114, R-117). It needs new BLD requirements in the design specification first, and the changes of UPD-007, BLD-029 and Section 3.10 that the ruling gives. | R-171 decided OD-W28, R-173 decided OD-W31 (the job signs; the updater key is a secret of GitHub; it amends R-117 and R-171) and R-174 decided OD-W30 (the hosted hub of the operator holds the project and the runners). The rulings of OD-W29, OD-W32, OD-W33 (who uploads and writes the feed, and the checks), OD-W35 and OD-W36 (the protection of the key). W0. B5. S. OD-W18: no runner for `TheArctesian/anima.ing` before W2 and S are accepted. The hub that signs: task U12, or the VPS hub while it signs (R-158). OD-W26 only for the start with no act of the operator: until it is decided, the operator starts the release in Anima and the hub starts the workflow (PRO-020, BLD-001). | A release that the operator starts makes one workflow run on an owned machine, and the hub publishes its files. With the ruling of OD-W26, a mark on `main` does the same with no act in Anima (task R13). A pull request from a fork cannot start the workflow and cannot get the signing identity: a test for each claim. | Not started. R-170 and R-171 put it on the path. Blocked until OD-W29, OD-W32, OD-W33, OD-W35 and OD-W36 are decided and its tasks are done. The sentences of this row on a hub function that takes the bundle and on the key that does not go to GitHub are the text before R-173; the first commit of the task writes the row again from the rulings. | — |
| B8a | The plan and the rulings of the release workflow on the runners of GitHub: R-179, R-180, the section "The release workflow on the runners of GitHub", the rows B8b to B8e, the decision OD-W38, and what is built in the rows OD-W33, OD-W34 and OD-W36. | The answers of the operator of 2026-11-18 | The documents gate passes. | Done; on `main` since 3ae44093. | The commit that adds this row |
| B8b | `anima-hub release sign`, `check` and `publish`: the checks of the hub for one target with no queue and no database (BLD-002, BLD-045, BLD-046, BLD-064 to BLD-069), from the functions of `fleet/builds/publishing/`. | R-179. R-173 is on `main`. The merge waits for the operator | The gates pass. Tests against the fake bucket: a release is published with the feed last; a lower version, a changed file, a wrong signature and a file that the build job did not report are each refused, and the feed stays. | Built; on `main` since 3ae44093. HT-036 is open. | The commits of that branch |
| B8c | `.github/workflows/release.yml` with its two scripts (`trial-bundle.sh` takes the signing identity and `ANIMA_RELEASE_BUILD`, which alone gives the application its updater, DEF-001; `check-mach-o.sh`) and the test of its rules (`deploy/test/release-workflow.test.ts`): the triggers, the pinned actions, the permissions, which job has which environment. | B8b. R-179, R-180. R-173 is on `main`. The merge waits for the operator: a workflow file on `main` can run on GitHub | The gates pass, `actionlint` reports nothing, and the rule test passes. The workflow has not run: HT-036 of [need-human-testing.md](../need-human-testing.md) is the check, and the operator sets it. | Built; on `main` since 3ae44093. The trial run of 2026-11-18 is in HT-036, which is open. | The commits of that branch |
| B8d | The operator sets the GitHub release environments, runs a trial, and makes the first release from a push to `main` (R-198). The steps are in [releases.md](../procedures/releases.md), "The release workflow". | B8c and B8g on `main`. OD-W32 (the gates), OD-W33 (the workflow publishes), OD-W36 (release environments), OD-W38 (the Linux feed). `main` must pass the gates. The correction of DEF-001 for the check of the update | A trial run passes and publishes nothing. A push to `main` publishes the three feeds; `stapler validate` and `spctl` accept the application; an installed 0.2.1 updates. HT-036 is Passed. | In progress. The signed trial of `19dc3510` passed and skipped publication. A later push built both desktops but failed the Mac gates. Current AppImage launch, public feeds and installed update remain in HT-036. | [Trial 44779969903](https://github.com/TheArctesian/anima.ing/actions/runs/44779969903) and [push 45095045255](https://github.com/TheArctesian/anima.ing/actions/runs/45095045255). |
| B8e | After the rulings of OD-W26, OD-W32 and OD-W33: put the proposed text of the table "The requirements that the workflow changes" in the design specification; make one owner of the bundle recipe and of the Mach-O check (today the builder in Rust and two scripts hold the same commands); add the Android target (task R10). Later, with B8: change `runs-on` to a runner of the operator. | The rulings of OD-W26, OD-W32 and OD-W33. B8d for the last part | The design specification says what the workflow does. One file holds each recipe. | Not started | — |
| B8e-docs | Reconcile the release specification with the approved stable workflow and the separate Builds path. This is the documentation part of B8e. | R-179, R-182, R-184, R-191, R-198, R-201 | The spec states the trigger, version and feed verification of each path. | Done | `045357869` and `e838ce80a`. Independent source review and the documents gate passed. |
| B8f | `deploy/bin/commit-version`: prints the version of a commit, `0.<N div 100>.<N mod 100>` (R-183). The job `commit` of the workflow refuses a tag that does not give the version of its commit; `trial-bundle.sh` with no version uses it. | R-183 | The gates pass. Tests: the formula, an older commit keeps its version, a shallow clone and a name that is no commit are refused. | Built; on `main` since 9da268f4. Task B8g changed the count to the first line (R-201). | The commit that adds this row |
| B8g | The trigger of R-184: a push to `main` releases the applications that it changed. `deploy/release/applications.txt` and `deploy/bin/affected-applications` (the map), `deploy/bin/release-decision` (the comparison with the published version, the refusal of a version that is not higher and of a push that does not keep the first line of `main`), the switch `ANIMA_PUBLIC_RELEASES`, the concurrency group of a trial, and `commit-version` with the first line only (R-201). The branch `dev` in AGENTS.md. | R-184, R-198 to R-202. B8f | The gates pass. Tests of the map, of the decision and of the rules of the workflow file. HT-036 has the steps. | Built and on `main`. The push to `abfffd8cf` reached the bucket read and both desktop builds. The Mac gates stopped the run before signing the updater or publishing. HT-036 remains open. | [Run 45095045255](https://github.com/TheArctesian/anima.ing/actions/runs/45095045255). |
| B8h | `anima` alone by Homebrew as a job of the release workflow (R-203). The plan is in "The next two jobs". | Tasks R8a to R8c. The map from `cargo metadata`. A credential for the tap, set by the operator | The gates pass. A push that changes only the client does not release `anima`. A human check of `brew install` | Built on the branch `release/cli-job`, not run: the map and task R8a (earlier); `deploy/bin/cli-formula` and `deploy/bin/crate-version` with tests; the jobs `cli` (the two files and the formula, no secret, also in a trial), `cli-publish`, `tap` and `crate`, each only while `ANIMA_PUBLIC_RELEASES` and `ANIMA_PUBLIC_CLI` are on. The files are below `anima/<version>/` of the bucket; they are put with the `aws` program of the machine and not with `anima-hub release`, which has no such target. Open: the steps of the operator in [releases.md](../procedures/releases.md) (the key of the tap, the token of crates.io, two environments, the switch); HT-041. Tasks R8b, R8c and R8d are done by this task in the form of R-217 to R-219, except their human check. | The commits of that branch |
| B8i | The iOS application to TestFlight as a job of the release workflow (R-203). The plan is in "The next two jobs". | The mobile shell and archive from [the mobile plan](mobile-plan.md). The operator configures the TestFlight environment. First public delivery follows R-158. | The gates pass. A human check of the build in TestFlight | The release workflow has the original gated iOS jobs. The branch TestFlight workflow from M5-8 signs and assigns internal builds on `dev` and routes `main` to the external group. A signed build from `30cd86683` reached Anima Internal. Real-device installation and public tester availability remain open in HT-046. | `63cdeae7a`, `3358ae5aa`, [run 46132137504](https://github.com/TheArctesian/anima.ing/actions/runs/46132137504). |
| B8j | The tests that only a Mac runs in the workflow `gates` (R-438): a job `macos` that runs `deploy/bin/macos-tests` on `macos-15` for `dev`, a train and a run started by hand, never in a called run; the job `passed` waits for it. With it, `bun quality/bin/merge.ts --each`, the merge by hand of branches one at a time while `dev` moves | — | The gates pass, and a run started by hand on a tree with the fix of the threads peer check runs the job `macos` and passes | Built on the branch `quality/gates-macos`; the proof run started by hand on `proof/gates-macos-threads` (with the fix of the threads peer check) is in the report of the task | — |
| B8k | The licence files in each copy of `anima` that a release gives out. `crates/shortening` holds parts of Headroom under Apache-2.0, whose section 4 asks that each copy carry the licence and the NOTICE text. One list, `deploy/release/licences.txt` (the root `LICENSE`, the `NOTICE` and `LICENSE-APACHE` of `crates/shortening`), read by: `deploy/bin/cli-archive` (the macOS and Linux archives of `anima`), the Windows zip of the job `windows`, the formula of `deploy/bin/cli-formula` (`license all_of: ["AGPL-3.0-or-later", "Apache-2.0"]`, the files installed in the prefix) and the desktop bundles of the release workflow and the Windows trial (`bundle.resources` under `licences/`), and the zip of the Windows trial. The bundles of the Builds view (`bundle_settings` of `builder/carried.rs`, not in use, R-175) name them too, so a Windows bundle from there cannot lack them. Owner: the session that owns `release.yml` (the orchestrator gave it on 2026-11-23). The crate on crates.io (job `crate`) is not part of it: `cargo package -p anima-cli` fails, because four dependencies have a path and no version (`remote-login`, `agent-threads`, `shortening`, `anima-windows`); the choice is with the operator | B8h. `crates/shortening` on `dev` | `deploy/test/cli-licences.test.ts` fails when an archive, the formula or a bundle lacks a file of the list; the gates pass; a trial of the release shows the files in the bundles | Built on the branch `release/shortening-licences`, not run in a release | — |
| B8l | Separate targeted integration checks on `dev` from full qualification on `staging`. Qualify a pinned candidate nightly. Sign nightly packages for an isolated updater feed and rehearse Sunday stable promotion before enabling publication. | Operator approved the three-branch plan after 0.8.25. The rollout starts in shadow mode. | The staging workflow proves the exact tree. A skipped required job blocks qualification. Nightly signing cannot update the stable feed. The protected release job issues a short-lived R2 session for the nightly bucket. A rehearsal preserves the first parent of `main` and leaves production feeds alone. | Built on `release/staging-pipeline`. Full staging and signed nightly commissioning wait for HT-225. | [Release procedure](../procedures/releases.md#staged-release-cutover-b8l) |
| B8m | Restore the shared Rust test cache and reuse the exact integration proof of a train carried over document changes. | Operator approved the merge train performance follow-up. | The cache writer and test job use the same cache inputs. A subsequent document push uses the quality gates only when the tested train and the landed tree differ only in documents. Missing proof or a code change keeps the full gates. | Built | `ce3d9fc36` |
| B8n | Move releases from `dev` to the qualified `staging` tree. Send internal TestFlight and the Anima OS preview from that tree. | Operator confirmed that all the release jobs of `dev` move to `staging`. B8l proves the tree. | The train never starts a release. The dispatcher and each staging publisher verify the pinned source. The internal iOS group and the OS preview feed get that source. The stable workflows on `main` stay in service. | Built. The first live staged releases wait for HT-046 and HT-069. | `2cd75226f` |
| B8o | Schedule staging qualification each day at 03:00 Pacific time and stable promotion on Sunday and on Wednesday at 03:00 Pacific time (Wednesday: R-791). Put a countdown in the README with a link to the live clock. | Operator requested both schedules and the countdown. | GitHub uses the California timezone. The countdown uses the workflow schedule on `main`, including daylight saving time. The Sunday workflow still requires a fully qualified staging tree and the promotion switch. | Built. The README countdown waits for the site deployment. R-791 (2026-12-09) adds Wednesday: `cron: '0 3 * * 0,3'`, built on `release/channel-rulings`. | `1a4381ac6` |
| B8p | Add the Nightly updates switch to desktop Settings. It shows the installed channel and opens the official installer for the other channel by request. | Operator requested a Settings switch; B8l defines separate app identities, keys and feeds. | Both installer paths are available on supported desktops. Changing the switch requires launching the other app. The running updater keeps its identity, key and feed. | Built. Installed transitions wait for HT-232. | [Installed check](../need-human-testing.md) |
| B8q | Split a train batch as soon as a required job reports failure (R-252, CQ-010). | Operator approved faster failure handling for the dev train. | Keep the required gates for a passing batch. Start the next batch after a confirmed failure. Cancel unfinished jobs of the failed run. Treat a cancellation without a recorded failure as a retry. | Built | Waits for HT-284. Branch `quality/train-fail-fast`. |
| B8r | Omit Rust debug information from the native macOS test script. | The operator approved the test profile change after the cold benchmark. | The full macOS gate passes locally. The exact branch and train pass the required gates with the same test selection. | Built. The local macOS gate passed with 2,342 Nextest tests, WKWebView pinning and eight synthetic mobile inventory tests. GitHub admission and train proof are pending. | `eefba07b0` |
| B8s | Retry a gate once for a confirmed GitHub-hosted runner disconnect (R-252, CQ-010). | The operator approved keeping the other gates of the same train. | Keep the train ref while the other jobs finish. Retry only the interrupted job on the same run and commit. Require the aggregate gate to pass. A second or distinct failure follows the normal split rule. | Built on `quality/train-runner-retry`. | [HT-307](../need-human-testing.md#ht-new-trainrunnerretry--retry-a-disconnected-runner-on-the-same-train) |
| B8t | Start the Linux AppImage and the bundled CLI with FUSE 3-only hosts (BLD-043, INS-005, INS-007). | The operator asked to fix direct Omarchy startup as well as the launcher. | Run the actual AppImage on Linux with only `fusermount3`, including a helper without setuid, and prove launcher migration, MCP initialize and extract-and-run. | Built at `e405fdba3` with launcher `effddbaaa`. The rebuilt amd64 AppImage passed bare startup and MCP initialize with only a capability-only FUSE 3 helper in a Linux container. The published runtime exited 127 in the same fixture. The desktop window opened in Xvfb. Native Omarchy and signed-update acceptance remain in HT-036. |
| B8u | Build the hub image on `dev` before a release, and fail fast when a bun patch file is missing in the image (the failure of the hub image build of the release 0.8.34). One PR, a few hours. (1) `deploy/hub/Dockerfile`: the web stage copies `apps/client/patches` before `RUN bun install --frozen-lockfile --filter @anima/client`. (2) `deploy/bin/docker-patches-check.ts` reads `patchedDependencies` of `package.json`, `deploy/hub/Dockerfile` and its ignore file. It fails unless each patch file is in the image, at its own path, before the first `bun install` of each stage that installs, and is in the build context. The quality group of the gates runs it, so each push runs it (gate 17 of 22). (3) `.github/workflows/hub-image-check.yml` builds `deploy/hub/Dockerfile` for linux/amd64 with the build step of `hub-image.yml`, on a push of a branch other than `main`, `staging`, `train/*` and `image/*`, only when `deploy/hub/**`, `package.json`, `bun.lock`, `**/patches/**` or the workflow file changes. It is a build only: no registry, no artifact, no secret. Out of scope: the TestFlight beta-group step, the OS preview railpack check, the timing-sensitive Mac streaming test of staging qualification, a route proxy build in this workflow, and the text of AGENTS.md. Always: build only. Ask: before a change of the triggers of `release.yml` or `hub-image.yml`. Never: push an image to a registry from this workflow, use a secret, or push to `main`. | Approved: R-755. The operator wrote, first-hand in the chat of the planner on 2026-12-07 at 2:57 PM PT: "yeah i approve it". This answers the question of the planner whether he approves B8u. Stephen asked for this task on a voice call earlier on 2026-12-07; that request was relayed. | Pass: `bun deploy/bin/docker-patches-check.ts` prints `docker-patches: ok` on the tree; it fails with `patch-not-copied` on the Dockerfile before the fix; `bun test deploy/test/docker-patches-check.test.ts` passes; `bun run quality:register` and `bun run quality:documents` pass; `actionlint .github/workflows/hub-image-check.yml` passes; a run of `hub-image-check` on a push that changes `deploy/hub/Dockerfile` builds the image. Fail: a patch file that is not copied before the install passes the check, or the workflow publishes an image or uses a secret. The `docker build` itself is Not verified on the planner box, which has no Docker. A staged copy of exactly the files that the web stage copies before the install installed 444 packages (exit 0); without the patches, `bun install` failed with `patch file not found`. | Built on `dev` (`e63688f9a`, test fix `31dbbc48e`). Approved: R-755 (2026-12-07, 2:57 PM PT). The GitHub run `hub-image-check` 47908307849 for `e63688f9a` passed, so a real `docker build` of the hub image passed. The gates run 47910567829 for `31dbbc48e` failed: the job `macos` was cancelled because GitHub did not give it a hosted runner ("The job was not acquired by Runner of type hosted even after multiple attempts"), and the job `passed` failed on that result. The jobs `base`, `bun`, `rust-lint`, `rust-test` and `go` succeeded. A full gates pass for `31dbbc48e` is Not verified. | `e63688f9a`, `31dbbc48e` |
| B8v | Reuse proof of selected gates on a branch push after a mockup documentation fix (follow-up to B8m, R-252, R-254). | Operator requested this task on 2026-12-07. | For each branch push, publish the branch commit, pinned dev commit, merged tree, coverage, and sources in the run summary and an Actions artifact. Always run the repository quality and document gates. Require equal merged inputs and coverage from a successful run of this repository's gates workflow. Run the normal checks when proof is absent. Keep the train and staging rules. Record GitHub runs for reuse and invalidation, with runner time saved. | Not started | |
| B8w | Give the nightly desktop app its own folder and its own device link (R-764). The app reads its channel from the identifier that it was built with (`deploy/bin/nightly-config` adds `.nightly`). The folder of the nightly is `ing.anima.nightly` on macOS (as long as the stable name, so that the sockets of the link keep their 103 bytes, D-5) and `anima-nightly` on Linux. `anima-link unit install|remove|show -channel nightly` names its unit: `ing.anima.link.nightly`, `anima-link-nightly.service` or the Windows task `Anima.ing-Link-nightly-<SID>`. Its link takes the daemon socket `link-nightly.sock`. The enrolment of the daemon by the nightly comes first: at each start the nightly enrols the daemon through its own link when the daemon goes through the link of the stable app, and the stable app leaves the daemon alone while the link of the nightly serves its socket (`daemon_precedence`). The local hub stays in the folder of the stable app. | R-764 | The gates prove the names of the folder, the unit and the daemon socket of each channel, and which app enrols the daemon for each state of the two links. A nightly and a stable app on one computer each keep their own link, a start of one does not restart the link of the other, and the daemon moves to the nightly with no step of the person (HT-323). | Built on `fix/link-per-channel`. The installed apps wait for HT-323. | |
| B8sharedlink | Share one desktop device identity per user. Prefer Nightly and let Stable take over when needed. Preserve existing enrollments (HMD-049, HMD-058, operator, 2026-12-17). | Done (2026-12-17, `93c359a3c`). | The desktop tests cover both start orders, existing enrollments, leave and automatic fallback in two processes. |
| B8x | Split the Linux job `rust-test` of the workflow `gates` into parallel shards, so that a train run takes about 20 minutes, not about 42 (R-252, R-254). | Requested by the operator through the planning session on 2026-12-08. Train run 48143761845: the job `rust-test` compiled for 11 min 34 s and ran 8751 tests in 26.6 min with 2 threads; more threads or more compile jobs overload the hosted runner. | One job `rust-build` compiles the test binaries one time into a nextest archive, uploads it, and runs `doctest`, `pinning` and the mobile-inventory tests. A matrix job `rust-test` runs the archive in 4 shards (`--partition hash:K/4`), each on its own runner with PostgreSQL 17, through `quality/bin/with-postgres.ts`. A branch that changed only tests of some crates runs one shard. The job `passed`, the merge train (`train-gates.ts`, the retry of one interrupted shard) and the staging evidence (`deploy/bin/gated-run`) accept the shards. A full run on GitHub passes, the test counts of the shards add up to the count of one unsharded run, and the time of the Rust test path is measured. | Not started | |
| B8h-nightly | R-790: publish `anima` with `anima mcp` on the nightly channel, from the qualified `staging` commit of the nightly desktop application. The standalone files of B8h for each target go to the nightly storage of B8l with their SHA-256 and licence files (B8k), never to the stable tap or the stable files. The nightly `anima` has a name or a path of its own, so that it does not replace the stable `anima` on one computer (R-764 leaves open the `anima` that both applications install). | R-790; B8h; B8k; B8l. | The gates pass. A staging run publishes the nightly `anima` for each target, and the stable tap and files do not change. An installed nightly `anima` and an installed stable `anima` both run on one computer. | Not started | — |
| B8n-nightly | R-790: the Anima OS build from `staging` gets the name "Anima Nightly" in place of "OS preview" or "Anima Preview": the name of the workflow `os-release.yml`, the name of the release and its feed text, and the text that the installed system and its installer show (OS3-R7 of [spare-computer-os.md](../proposals/spare-computer-os.md) removes the preview branding of the console). The signing key, the environment `os-preview` and the variable `ANIMA_OS_RELEASES` keep their names until the operator renames them. An installed preview keeps its updates. | R-790; B8n. | The gates pass. A staging run publishes a release named "Anima Nightly", whose name and notes also say "beta" (R-789), and an installed system from the earlier preview feed takes it as an update (a human check). | Not started | — |
| B8n-stable | R-790: a normal Anima OS release from `main`, as the other stable releases: a push to `main` that changes Anima OS (the map of B8g) builds the ISO and the update, runs the install, upgrade and Railpack checks of the staging path, and writes a stable OS feed with its own signing identity, separate from the nightly feed. It has the label "stable", and the name and the notes of each Anima OS release say "beta" (OD-AOS16 of [spare-computer-os.md](../proposals/spare-computer-os.md), R-789). | R-790; R-789; B8g; B8n-nightly; the operator sets the environment and the key. | The gates pass. A trial on `main` builds and checks the release and writes nothing. The first publication is a human check. | Not started | — |
| B8y | Run the job `macos` of the workflow `gates` on a Mac of the operator, in a new throwaway tart VM for each job, when the repository variable `ANIMA_MAC_RUNNER` is `on` (R-805). The job then asks for the labels `self-hosted`, `macOS`, `ARM64` and `anima-vm`; with each other value it runs on `macos-15`. [deploy/gate-runner/](../../deploy/gate-runner/README.md) holds the loop of the host: it makes a just-in-time runner configuration with the `gh` login of the operator, clones a base VM, runs one job in it, and deletes the VM. While the switch is on and the Mac is off line, the job waits in the queue; it does not go back to `macos-15`, and the operator then sets the variable to `off`. The Mac build of the nightly (`nightly.yml`, target `darwin-universal`) moves to the same labels only while `ANIMA_MAC_NIGHTLY_RUNNER` is `on`; its signing secrets are only in the VM of that job (R-805, point 5). | Operator, 2026-12-10, in chat: "New ruling, one VM per job", and "yes" to the nightly Mac build on the Mac (R-805). | `deploy/test/gate-runner.test.ts` proves the same for the nightly: only `darwin-universal` moves, only while its variable is `on`, and no workflow that calls the nightly has a `pull_request` trigger. `deploy/test/gates-workflow.test.ts` proves that the job runs on `macos-15` for each value of the variable but `on`, that the labels of the Mac come only from the variable, and that no workflow that calls the gates has a `pull_request` trigger. A run with the switch on runs on `anima-vm`, the VM is gone after the job, and its time is compared with `macos-15` (HT-377). | Built on `t3/macos-ephemeral-gate-runner`; it waits for HT-377. | |
| B8z | Route trusted desktop builds to disposable macOS and Linux VMs at the operator's request (R-805). Keep GitHub-hosted defaults and separate publishing. | Built on `build/disposable-release-vms`. | See [the builder guide](../../deploy/gate-runner/README.md). |
| B8fallback | Test automatic selection of an idle trusted Mac for the macOS gate (R-805). Use GitHub when none is available. Test the two-minute handoff, duplicate starts and cancellation offline. Keep release jobs and live routing unchanged. | Offline pilot built locally on `codex/runner-routing-pilot`. Review pending. No live change. | Operator request, 2026-12-21. |
| B8placement | Anima selects an eligible machine for a test job (PRO-047, R-805). One account switch includes current and future machines, with an absolute build exclusion per device. Recover an interrupted isolated test on a different machine or GitHub. Reject late results. Keep signing, secret access and live activation separate. | Controller pilot built locally on `codex/runner-routing-pilot`. Live dispatch and account UI remain off. Review pending. | Operator request, 2026-12-21. |
| B8live | Connect the Mac test controller to automatic enrolment, live dispatch and account settings. Exercise loss, exclusion, recovery and teardown in a private disposable repository only (PRO-047, R-805). Do not activate production. | Tested in a private repository. Code stays local on `codex/runner-routing-pilot`. Production stays off. | Operator request, 2026-12-21. |
| B8account | Integrate Mac test builder preferences with Account settings and supervise guest enrolment from the daemon. Exercise connectivity loss in isolation (PRO-047, R-805). Keep production off. | Implemented through `dc1605a70`. Simulated loss and disposable guest checks passed. Physical outage untested. Local hub timeout test failed. Production off. | Operator request, 2026-12-21. |
| B8projects | Offer account opt-in for eligible Mac test builders beside workflow runs in Projects. Explain repository readiness and exclusions. Keep rented builders, workflow changes and release access out of scope (PRO-044, PRO-047). | Implemented in `957c9859c`. The switch covers eligible Macs. Only the private test workflow can use them pending B2 to B5. | Operator request, 2026-12-21. |
| B8qa | Stabilise the macOS daemon checks and clear nightly build failures (TH137, MET-014). | Built in `e8d13187d`, `927bf19ed`, `b839fb2f2`, `268f6c274` and `3261eb8d2`. Keep the source online for the profile test (`d75efa553`) and answer MCP initialization before sending invalid JSON (`7c4d47469`). Run the isolated macOS runner tests first. Preload the ARM64 pull fixture before a refusal (`c5830b528`). Serialize Android port fixtures (`8490c49de`). Observe the retry before the signature check (`6dd3d5524`). Measure interruption of a holder retry from the stop signal (THR-113). Allow 30 seconds for authenticated macOS runner startup in tests and check both late and absent listeners (TH111). | Publish the fixture name atomically and reserve the short deadline for the stalled job. Desktop bundles build only their own link targets. The scheduled nightly verifies packaging with verbose AppImage diagnostics. |

### Task B1: the steps for the operator

An agent does not use the GitHub account of the operator, and it did not use the `gh` program of this computer for this task. These are the steps that the operator does. They take about 1 hour of work, and then three short looks in the next 2 days. `<you>` is the name of the personal account. Each command is `gh`, signed in as the owner.

Rules for these steps:

- Never paste an `encoded_jit_config`, a token or the content of a file `cfg-*` into a chat, a document or an issue. A JIT configuration is a secret (PRO-040). The commands below keep it in a file with the mode 600 and print only the fields that are not secret.
- No runner is registered for `TheArctesian/anima.ing` (OD-W18). Use only the two test repositories.
- The runner program runs on the Mac as the operator, in a folder that he deletes at the end. That is acceptable only because the one workflow of the test repository is the file below, which he writes himself. Do not start it for a different repository.

What each step proves:

| Step | Fact | Why the plan needs it |
| --- | --- | --- |
| 1 | The labels of a JIT runner (F12), and the runner group of a personal account (F5) | PRO-041: which labels the hub must send |
| 2 | The life of a JIT configuration that no runner used (F6) | PRO-042: how long a registration can wait before a machine starts it; Section 6.2 of the contract K10 |
| 3 | How the runner program takes the JIT configuration with no command line (W1-P2 of K10) | PRO-040: a command line can be read by each user of the machine |
| 4 | The memory and the disk of one idle runner | PRO-042: the cost of warm mode, one idle runner for each repository |
| 5 | `vars` in `runs-on`, for a branch (F13) | "One press": on and off with no second merge |
| 6 | `vars` in `runs-on`, for a pull request from a fork (F13, F20) | PRO-044: what the author of a fork can select |
| 7 | The fields of the identity token of a job on a self-hosted runner | Only if OD-W33 gets choice B (a hub takes the files): what that hub can check. With R-173 the job signs, so this step can wait for OD-W33 |
| 8 | Clean-up | Nothing stays |

Step 0. Make the test repository, private, and a work folder.

```sh
gh repo create <you>/anima-runner-test --private --add-readme
mkdir -m 700 ~/b1 && cd ~/b1
```

Step 1. Make a JIT configuration and read the labels that GitHub gave. The command keeps the configuration in a file and prints only the id and the labels.

```sh
umask 077
gh api -X POST repos/<you>/anima-runner-test/actions/runners/generate-jitconfig \
  -f name=b1-a -F runner_group_id=1 -f 'labels[]=anima-b1' > raw-a.json
jq -r .encoded_jit_config raw-a.json > cfg-a && jq '{id: .runner.id, labels: [.runner.labels[].name]}' raw-a.json && rm raw-a.json
gh api repos/<you>/anima-runner-test/actions/runners --jq '.runners[] | {id, name, status, labels: [.labels[].name]}'
```

Send back: the two printed objects. If `runner_group_id=1` is refused, send the error text. The question: did GitHub add `self-hosted`, the operating system and the architecture, or only `anima-b1`?

Step 2. Make three more configurations at the same time and do not start them: `b1-1h`, `b1-6h`, `b1-24h` (the same commands, with `name=b1-1h` and the file `cfg-1h`, and so on). Write the time. Leave `b1-a` unused for the whole test.

- After 1 hour, after 6 hours and after 24 hours: run the list command of step 1, and start the configuration of that time as step 3 says. Send back for each time: is the runner in the list, and did the runner program start with it or refuse it (the text of the refusal).
- After 48 hours: run the list command one more time. Send back: is `b1-a` still in the list.

Step 3. Get the runner program and start it with a configuration. Take the newest version and its SHA-256 from the release page of `actions/runner`; the page gives both.

```sh
V=<version>; curl -fL -o runner.tar.gz https://github.com/actions/runner/releases/download/v$V/actions-runner-osx-arm64-$V.tar.gz
shasum -a 256 runner.tar.gz        # compare with the release page before the next line
mkdir r1 && tar -xzf runner.tar.gz -C r1 && du -sh r1
```

First try with no command line argument, in a second terminal window so that the first one stays free:

```sh
cd ~/b1/r1 && ACTIONS_RUNNER_INPUT_JITCONFIG="$(cat ../cfg-1h)" ./run.sh
```

If the program asks for a configuration or stops, start it with the argument: `./run.sh --jitconfig "$(cat ../cfg-1h)"`. Send back: which of the two forms started the runner, and the first 5 lines that it printed. While it runs with the argument form, run `ps -axo command | grep -c jitconfig` in the first window and send back the number: it shows if the configuration is in the list of processes.

Each runner does one job and then stops. For each later start, make a new copy of the folder (`mkdir r2 && tar -xzf runner.tar.gz -C r2`).

Step 4. While a runner waits for a job and no job is queued, wait 5 minutes, then:

```sh
ps -axo rss,command | grep -i '[R]unner\.' | awk '{sum+=$1} END {print sum/1024 " MiB"}'
```

Send back: the number, and the result of `du -sh r1`.

Step 5. Add the workflow and the variable. The workflow names the runner by a variable and falls back to a runner of GitHub.

```sh
gh variable set RUNNER_LABEL --repo <you>/anima-runner-test --body anima-b1
```

The file `.github/workflows/b1.yml` of the test repository:

```yaml
name: b1
on: [push, pull_request, workflow_dispatch]
permissions:
  contents: read
  id-token: write
jobs:
  where:
    runs-on: ${{ vars.RUNNER_LABEL || 'ubuntu-latest' }}
    steps:
      - run: echo "runner=${{ runner.name }} environment=${{ runner.environment }} label=${{ vars.RUNNER_LABEL }}"
      - name: identity token fields
        run: |
          curl -sS -H "Authorization: bearer $ACTIONS_ID_TOKEN_REQUEST_TOKEN" "$ACTIONS_ID_TOKEN_REQUEST_URL&audience=anima-b1" \
            | jq -r .value | cut -d. -f2 | tr '_-' '/+' | awk '{ while (length($0) % 4) $0 = $0 "="; print }' | base64 -d \
            | jq '{iss, aud, repository, repository_visibility, ref, sha, event_name, workflow_ref, job_workflow_ref, runner_environment, actor}'
```

The second step prints only named fields of the token, not the token. Commit the file on a branch `b1-branch` and push it. Then:

```sh
gh run list --repo <you>/anima-runner-test --limit 3
gh api repos/<you>/anima-runner-test/actions/runs/<run id>/jobs --jq '.jobs[] | {status, labels, runner_name}'
```

Send back: the `labels` of the job while it is queued. Then start a runner with a new configuration that has the label `anima-b1` (steps 1 and 3) and send back: the `runner_name` of the job after it ran, and the two printed lines of its log (`gh run view <run id> --log`). Then delete the variable (`gh variable delete RUNNER_LABEL --repo <you>/anima-runner-test`), start the workflow by hand (`gh workflow run b1.yml --repo <you>/anima-runner-test --ref b1-branch`) and send back the `labels` and the `runner_name` of that job: it must be a runner of GitHub.

Step 6. The fork. A personal account cannot fork its own repository, so this step needs a second account, or an organisation that the operator owns. If he has none, he says so and the fact stays not proved. No runner is started in this step: the question is only which labels the job asks for.

- Make a second test repository that is public, `<you>/anima-runner-test-public`, with the same workflow file on its default branch and the same variable `RUNNER_LABEL`. Register no runner for it.
- From the second account, fork it, change one line of the README on a branch, and open a pull request to `<you>/anima-runner-test-public`. Approve the run if GitHub asks (F18).
- Run the two commands of step 5 for that repository. Send back: the `labels` of the queued job. `["anima-b1"]` means that a workflow of a fork pull request reads `vars`. `["ubuntu-latest"]` means that it gets an empty text. If the job ran on a runner of GitHub, send back also what the step "identity token fields" printed, or its error: the documentation says that a fork pull request gets no token with the right to ask for one.
- Cancel the run if it waits (`gh run cancel <run id> --repo <you>/anima-runner-test-public`).

Step 7. The identity token on a self-hosted runner is the second printed object of the run of step 5 that ran on the Mac. Send back that object, and the same object of the run that used a runner of GitHub. The question: are `repository`, `ref`, `sha`, `event_name`, `job_workflow_ref` and `runner_environment` present on a self-hosted runner, and what `runner_environment` says there.

Step 8. Clean up.

```sh
gh api repos/<you>/anima-runner-test/actions/runners --jq '.runners[].id' | xargs -I{} gh api -X DELETE repos/<you>/anima-runner-test/actions/runners/{}
rm -rf ~/b1
gh repo delete <you>/anima-runner-test --yes && gh repo delete <you>/anima-runner-test-public --yes
```

The last line needs the scope `delete_repo`; to archive the two repositories in the settings page is also sufficient.

What the operator sends back, in one message: the answers of steps 1 to 7, as text. An agent then writes each result in the table "Facts of GitHub" (F5, F6, F12, F13), in W1-P2 of the contract K10 and in OD-W31, and sets task B1 to Done with that commit. A value in these steps that the documentation of GitHub does not state (the variable `ACTIONS_RUNNER_INPUT_JITCONFIG`, the group number 1, the names of the fields of the token) is a thing to prove, not a fact: if a command does not work as written, the error text is the result.

### Hosting builds and staging handoff

Version 2.39, 2026-12-18. Priorities 4.6, 4.7 and 4.9. Start from [Hosting](hosted-applications-plan.md#hosting-session-handoff).
The [rulings](../rulings.md) R-890 and R-906 limit OD-W62 to OD-W64. A successful build, a verified archive,
a verified source and an approved installation are four different facts. The same commit can produce
different images and releases. Keep the existing Projects inventory, Jobs queue, work placement and OCI verifier.

**Start in parallel.** Claim A2ae, A5f and A2ah separately. Each starts with a contract diff and negative tests.
Coordinate one owner for any shared schema, migration number or K3 boundary. Review the exact frozen
changes under CON-001 before ordinary implementation. Approval for a disposable test does not activate it.
A2 and A5 describe the parent goals. Do not claim a parent to bypass a narrower task.

| Task | Content | Needs | Done when | State | Commits |
| --- | --- | --- | --- | --- | --- |
| A2ae | Define the self-hosted pairing transaction and key custody (OD-W62). | A2g, A2m, R-906 | Specify K1 browser checks, K2 generations, K3 locking and audit, K7 redaction and K10 machine proof. Rehearse concurrent replace, revoke, lost reply and restore. | Done (2026-12-18): the A2ae record and disposable tests only, in [the A2ae record](../research/builds/a2ae-pairing-custody.md). It specifies K1, K2, K3, K7, K10 and K8 as proposed contract changes that wait for OD-W75, OD-W76, OD-W79, OD-W77, OD-W78 and a ruling. Rehearsed in disposable model tests only, on the A2g lab. Not proven: real key custody, the relay, the Hub-signed receipt, the machine journal and a real restore. | `491e95899`, `67ff15103`, `6b8828d86` |
| A2af | Implement opt-in pairing for development builds. | A2ae, OD-W75, OD-W76, OD-W79, OD-W77, OD-W78, accepted contracts and security review | Separate administrator and operator sessions compare fingerprints and use a fresh one-use code. Both bind the same Hub, device, action and predecessor for at most five minutes. Reject stale grants and invalidate previous readiness on replacement. Test with disposable keys only. | Not started | — |
| A2ag | Review the signed source receipt and exact-attempt metadata grant. | A2k, A2x, A2z, A2af, separate trust and grant approval before use | Verify the chain below. Reject a changed signer, checkout or artifact and two runnable children for one platform. No bytes in a summary. | Not started | — |
| A2ah | Specify one durable staging authority per project service (OD-W64). | A2ad, R-906 | Agree the service key, operator entitlement, confirmation, withdrawal, continuity and lock order across K1, K2, K3 and K7. Rehearse the restore cases below. | In progress (2026-12-18). The record is written: [a2ah-staging-authority.md](../research/builds/a2ah-staging-authority.md) proposes each point and the K1, K2, K3 and K7 text. The agreement waits for OD-W83, OD-W84, OD-W88, OD-W85, OD-W86, OD-W87 and a ruling (CON-001). Eleven model tests of the restore cases and the five earlier staging tests passed, with disposable stores only. A restore of one store inside a reservation, or of the hub database alone after a binding change, holds the service. A silent restore of both stores stays undetected. The runtime continuity store, browser transport and the lock-order deadlocks remain unproven. | `84dc382d6`, `8cf76a021`, `ffc39aeb4` |
| A2ai | Implement the reviewed self-hosted registration and staging binding for development. | A2ah, accepted contracts and security review, OD-W83, OD-W84, OD-W88, OD-W85, OD-W86, OD-W87 | Prove exact review, immediate withdrawal and linked inspection against a disposable Hub with ordinary build flags. Reject sibling services, a changed parent session, stale installation and uncertain recovery. No actual grants or deployments. | Not started | — |
| A2aj | Review environment references and release history (PRJ-004, PRJ-005). | A2ai, H82, H128 | Exercise synthetic versioned references, last 20 deployments and missing lineage as described below. No secret reads. | Not started | — |
| A2ak | Review the Git to private install plan (PRO-031). | 1A evidence, A2ag, A2ai, H85, H86 and separate installation approval before execution | Show the exact artifact and target, dependencies, required ports, storage, health, cost and recovery. Recheck before queueing. Refuse changed evidence and recover the original attempt without duplicate work. | Not started | — |
| A5f | Specify the private job migration and restore guard (OD-W63). | A5c to A5e, R-906 | Independently review the K2 diff and prove default denial from the start of restore through reopening. Exercise actual restricted roles and old clients. | Done (2026-12-18): the A5f [record](../research/builds/a5f-private-restore.md) and disposable tests only. A test model of the proposed guard uses actual LOGIN roles in `anima_runtime`, the CLI's own job documents and a read key. It proves that no hub reader or control lets a runtime login find, count, stop or export a private job from the fence through reopening. Each database login still reads approximate counts of the private tables (F7, OD-W80). It also proves that a schema, table or no-privileges restore fails the restore check while the current start check accepts it. The K2 diff, the inert migration and the guard are proposals that wait for OD-W82 and OD-W81. The production restore paths and a real Compose or bundled restore are not changed and not proved. | `d681582a9`, `c003e1591`, `ad389eb93`, `11a050b2f` |
| A5g | Integrate private storage and restricted reads in development builds. | A5f, OD-W82, accepted contracts and security review | Ordinary readers and controls cannot find, count, export or affect private jobs. Test the exact operator summary and replay rules below. No active writer, trigger or dispatch. | Not started | — |
| A5h | Review push and poll execution, worker and status boundaries (PRO-021). | A5g, A2ag, webhook owner and separate execution ruling | Specify authorized events, concurrency, cancellation, metering, worker admission and provider write scope. Test synthetic events only. | Not started | — |

#### Evidence and refusal cases

- **Source and image.** Reuse [request recovery](#recover-a-submitted-source-build-a2r) and
  [the image read](#verify-a-retained-build-image-for-hosting). The original operator saves a UUID before
  submission. Only a current authorized Login or linked CLI with a live parent may recover the exact
  request. A missing or deleted job is uncertain. Never resubmit automatically. A2l follows the saved
  request. A2o recovers from Projects. A2q, A2ab and A2ac cover inspection, changed inputs and the zero SHA.
  A2s proves retained bytes only. Older unbound requests cannot establish source.
- **Builder trust.** Start with [pairing checks](../../crates/daemon-core/src/pairing.rs) and the
  [disposable owner record](../../crates/hub/tests/fixtures/owner/pairing.sql). Keep the signing key outside
  the daemon and work directory. A Hub commitment binds operator, account, forge and repository IDs,
  project, request, job, attempt and enrolled builder. A local builder ID cannot substitute for an attempt.
  Match the checkout SHA, context, approved recipe revision and inputs to the signed result, platform,
  length, archive, parent digest and unique runnable child. Attestations are not runnable children.
  Compare again at review and dispatch. The proposed agent summary requires a new opted-in WRITE key,
  one attempt, an active owner session and at most five minutes. It conveys no queue, archive, publication
  or install permission. Existing WRITE powers remain. No agent grant is active.
- **Staging.** Begin with [registration](../../crates/hub/src/work/projects/store/staging/registration.rs),
  [issuance](../../crates/hub/src/schema/staging/tests/issued.sql) and the
  [test store](../../crates/hub/tests/fixtures/project_staging.sql). Remove fixture IDs and session slots
  from any proposed runtime path. A sole self-hosted operator registers an exact service and uses a fresh
  code to opt in. Discovery, membership and resource type confer no rights. Use a separate five-minute
  one-use same-origin browser intent for the project, service, repository association, revision,
  installation and machine enrollment. Check service, operator, recovery epoch and eligibility in the
  same transaction and again before returning a page. A linked CLI may only inspect. Refuse reparenting,
  paused accounts and source replacement. Agent keys and MCP cannot issue or inspect this binding.
- **Continuity.** Exercise interrupted commits to two disposable stores, restoration of either and restoration
  of both. Restoring both to a matching past can duplicate a receipt. Require administrator fencing before
  known restores, retire old approvals and reopen explicitly after reconciliation. Hold the tenant if affected
  services cannot be identified. Do not claim detection of a silent rollback of both stores. Withdrawal
  binds the exact current revision. Disable and re-enable cannot revive it. Keep orphans held for separately
  reviewed retirement. Never transfer a receipt.
- **Release history.** Keep build and runtime references separate and pin each opaque ID to one project
  and version. No global fallback. Changes require new review. Identify a release by its build, approval,
  installation, machine and settlement receipts. Show failed builds separately. Show an earlier release for
  rollback only with verified lineage. H128 is application history. A SHA or a rollback job alone cannot
  prove a project deployment.
- **Private jobs.** [Candidate SQL](../../crates/hub/src/work/projects/store/private_builds.sql) is a
  disposable fixture. A partial restore inherited runtime grants. Row security denied ordinary reads in
  a complete transaction, but cannot cover omitted policies or privileged roles. Fence older readers,
  sessions and reconnects before upgrade. Restore to a restricted destination. Check owner, PUBLIC,
  inherited and selectable roles, default grants, schema, columns, functions, row security and TRUNCATE.
  Verify recovery with a compatible binary before reopening. H128 clearance is specific to history.
  Test pagination, counts, logs, placement, cancellation and exports with ordinary clients and keys.
- **Automatic decisions.** The proposed unit is project, exact public repository and account, verified
  default-branch commit, approved recipe revision and target platform. Require an eligible revocable
  permission before accepting the first event. Race push against poll. Commit one decision, private
  job and receipt together. Audit a distinct automation identity, linked permission and event source.
  Keep manual submissions independent. A lost reply returns only the matching authorized summary.
  Missing evidence or a deleted job holds the decision. No general Jobs fallback. Agent summary grants,
  real triggers, dispatch and commit status writes remain separate decisions.
- **Verification.** Use disposable PostgreSQL with the repository harness. Run the staging, owner,
  private build and source recovery tests, then the changed-path gates. Check linked CLI success and
  explicit MCP refusal before browser acceptance. Record the exact tested commits and whether the test
  used a real worker, signed fixture or static data. In the December 18 batch, A2ad joined the browser
  registration and inspection fixtures. The 42 selected tests did not issue a live staging grant.

Group A: builds of Anima's own.

| Task | Content | Needs | Done when | State | Commits |
| --- | --- | --- | --- | --- | --- |
| A1 | The interim state of the release: start it from the Anima project page; remove the Builds entry (PRO-025, PRO-038). | R4; the Projects extension is on | A release starts from the project page and from `anima release create`. | Not started | — |
| A2 | A build as an item of work of a project, with the desktop release as its first recipe (PRO-031, PRO-032, PRO-034, PRO-035). Hub API, `anima build`, MCP, then the project page. | W3, W4 | The Anima release runs as work of `anima-daemon`, from a new checkout, on Linux and on a Mac. | In progress (branch `projects/a2-builds`, 2026-12-06). R-809 decided OD-W58. Built on the branch: the hub, `anima`, MCP and the page (A2.9 of the section "The build of a project"). Not built: the steps of the recipe on the machine, the second image and its workflow, after W4 and the native jobs of a Mac land | — |
| A2r | Recover one source build after a lost reply (PRO-031, CMD-030). The operator approved the read and new public request bindings on dev on 2026-12-14 (R-882). Save the request UUID before submission. | Existing source submissions. Hosting 2A integration waits for 1A and artifact review. | Only the original signed-in operator with current project and repository access and matching source inputs can recover the job. Missing evidence stays uncertain. Recovery never submits work. | Built | `c4e753723`, `06ff132a3`, `57953406b`, `2ed87d13d`, `9d1b271bb` |
| A2s | Check the stored image of one recovered build in the Hub and CLI (PRO-031, CMD-030, R-884). The operator approved ordinary development builds after review and gates. | A2r and Hosting 2A artifact review | Only the original operator with a current login or linked CLI session can check the exact attempt. Verify one Linux OCI manifest and its archive. Show that the source is unproven. Refuse agent keys, changed bindings and index selection. No change to download, publication, install or deployment. | Built | `0e542d0a1`, `c01ed6911`, `b1986e98a`, `7439c4ad7`, `ae1fb8214`, `6aa84cb93`, `8a12a55ad`, `d284a917c` |
| A2t | Check one reviewed staging binding in a disposable Hub (PRJ-004, PRJ-005). | Existing project, exact managed installation and current machine enrollment. | The original project operator or a live linked command line can read one exact review. Reject replacements and agent access. Synthetic records only, with no creation, secrets or deployment. | Built (2026-12-16), test only. The fixture assumes the owner advances the authority generation on replacement. It cannot detect an unannounced restore of both records. No runtime API or grants. | `1c8eb54bf` |
| A2u | Test versioned staging review issuance and recovery in disposable fixtures (PRJ-004, PRJ-005). The operator approved this test on 2026-12-15. | A2t, confirmed project service, independent operator eligibility and exact target. | Test single-use browser confirmation within five minutes, supersession and an independent synthetic recovery record. Hold the tenant on uncertain restore. No real grants, agent access, withdrawal, secrets, deployment or activation. | Built (2026-12-16). Disposable Hub tests only. The recovery test keeps a temporary record outside the restored tables. A future owner must preserve both account eligibility and repository association in the source revision. | `1fa33cead`, `c284259fe` |
| A2d | Inspect an exact build attempt in Projects (PRO-031, CMD-030, UI-028). | Existing job details, CLI and MCP | Show the requested revision, attempt, worker identity when known and outcome beside the log. Drop stale results when the build or attempt changes. Keep storage, source and deployment evidence separate. No new access. | Built | `b8bceb320` |
| A2v | Explain source build targets and requested strategies in the CLI and MCP (PRO-031, CMD-030, MCP-005). | Existing placement and job reads | Show the reported target of the pinned node and each candidate, including unknown targets. Explain automatic strategy selection without inferring the strategy used. Preserve JSON, permissions and operator-only placement. | Built (2026-12-15). CLI and MCP checked with simulated Hub replies. | `ac5d104db` |
| A2w | Distinguish unavailable placement from automatic placement in the project build form (PRO-031, UI-028). | Existing placement and source build reads | Show the source-only scope, distinguish last reported capabilities from capacity and explain the automatic strategy. Preserve desktop builds, operator controls and recovery. | Built | `aa33f60c0` |
| A2x | Check the unique runnable image for a Linux target in a retained OCI archive (PRO-031). | A2s | An opt-in library check verifies the archive and claimed descriptor, then returns the exact matching manifest digest only for one unambiguous target. Keep ordinary verification unchanged. No source assertion, new Hub access, publication or installation. | Built | `e1792dd34` |
| A2y | Recover a staging confirmation after a lost reply (PRJ-004, PRJ-005). | A2u | In the disposable Hub reuse one exact attempt across connections. Recheck the session and current registration. Prove one unchanged receipt and refuse expired unused intents, replacement, revocation and uncertain recovery. No ordinary grant or API. | Built (2026-12-16). A test client keeps the attempt across database connections. The recovery record is shared within one disposable database. Independent recovery and browser transport remain unproven. | `fa6fdf033` |
| A2ad | Bind staging approval and linked inspection to one confirmed service registration (OD-W64, PRJ-004, PRJ-005). | A2n, A2i | Use the exact browser registration receipt through opt-in, review and inspection in disposable Hub tests. Refuse replaced service, owner, source or recovery evidence. No new operation, live grant or deployment. | Built (2026-12-17). All 42 selected staging tests passed. A second browser cannot reuse the registration. Linked inspection requires its original parent and the current receipt. The browser and CLI use synthetic sessions in one disposable database. Independent recovery and live transport remain unproven. | `91654b9e8` |
| A2z | Check source and retained image evidence together (PRO-031). | A2x | In a disposable test combine synthetic owner evidence, exact source, execution, build inputs and intake receipt with strict archive and manifest checks. Reject substitutions. Keep ordinary reads storage-only. No enrollment, schema or runtime change. | Built | `9d794cf7b` |
| A2p | Explain source build fit before submission (PRO-031, CMD-030, UI-028). | A2v, A2w | Use existing operator placement evidence to explain target compatibility, pin constraints and missing evidence in CLI and project build form. Preserve JSON and MCP restrictions. Never infer available capacity, change the pin or queue work from the preview. | Built | `eee306a9d` |
| A2q | Guide the operator from one completed source build to private image inspection (PRO-031, CMD-030, UI-028). | A2o, existing K10 inspect-image and publish-image | Offer the exact read-only inspection command only for a current successful source attempt. Distinguish build, source proof, publication, target pull access and separately approved Compose apply. Preserve JSON and access. No publication or deployment action. | Built | `bfe32f03e` |
| A2aa | Show the exact Compose image line from a confirmed private publication (PRO-031, CMD-030, K10). | Existing operator publish-image and Hosting Compose rules | In human output only show the quoted image field for the verified job, attempt, receipt and digest. Reject incompatible references and explain target pull access and separate review. Preserve JSON and permissions. No additional action. | Built | `435993aac` |
| A2ab | Keep manual source inputs bound to the reviewed repository and target (PRO-031, CMD-030, UI-028). | A2o, A2p | Clear a draft SHA on repository replacement. Refuse stale selection after identity preflight. Distinguish unknown placement and conflicting pin evidence. Preserve desktop and operator recovery. No new capability or pin write. | Built | `dd7f1a3ba`, `068aa9a5e`, `be4594b37` |
| A2ac | Reject a null object ID at manual source build admission (PRO-031, CMD-030). | Source build queue | Reject forty zeros before submission at the Hub, CLI and project source form. Preserve normal commits, stored recovery, desktop behavior and access. | Built | `f1d42b37d` |
| A2f | Follow a saved source build to its last observed state (PRO-031, CMD-030, R-882). | A2r | Add bounded checks to operator CLI recovery with the existing Hub read. Preserve single-read JSON by default, stop on a terminal state or lost evidence and never resubmit. Keep files and recovery out of MCP. | Built | `0beeea18a`, `acf8b0358` |
| A2g | Test owner pairing and replacement under concurrent source build requests (PRO-031). | A2r, disposable identity review | Exercise signed synthetic challenges in disposable PostgreSQL. Bind an exact operator, enrollment and owner generation. Reject stale or conflicting replacement, and invalidate prior readiness. No shipping enrollment, real key or schema. | Built | `13fd79024` |
| A2h | Withhold stale staging inspections after a known restore (PRJ-004, PRJ-005). | A2u | Exercise a disposable Hub with a supervised restore fence. Require a new review epoch and current source evidence. Refuse missing identity and replay after repeated restores. No real grant, staging or secret read. | Built | `fb76f9ba4` |
| A2i | Join per-service staging approval and linked CLI inspection in a disposable Hub (PRJ-004, PRJ-005). | A2t, A2y, A2h | Use one browser-confirmed service and current operator session for opt-in, issuance and exact receipt inspection. Recheck the linked session and parent. Withhold replaced, revoked, stale-source and held records. No runtime grant, API, secrets or deployment. | Built in disposable tests only | `5d34e660e`, `561f598a4` |
| A2j | Track one authorized build by job ID from CLI and MCP (PRO-031, CMD-030, MCP-005). | A2, existing job read | Add optional bounded checks to job get and anima_job_get. Select only status for these checks, omit logs and build inputs, stop if access or identity changes. Keep ordinary reads unchanged. No extra authority or automatic submission. | Built | `db74861cf`, `acf8b0358` |
| A2k | Verify the source checkout receipt before capturing a build (PRO-031). | A2z | Require the Linux source worker to match its completed checkout to the exact requested repository and commit before capture. Exercise disposable matching and substituted evidence against the worker boundary and A2z. No new wire fields, enrollment, pairing or publication. | Built | `cedba014b` |
| A2l | Queue and follow one saved source build from the operator CLI (PRO-031, CMD-030, R-882). | A2f | With an explicit check count and saved request, submit once and inspect only the acknowledged job through the existing operator recovery read. Preserve ordinary queue output and recovery after a lost reply. No new Hub access, MCP file access or resubmission. | Built | `25aa62403`, `37d8f8218` |
| A2m | Implement the two-party pairing checks before activation (OD-W62, PRO-031). | A2g | Bind independent machine and Hub confirmations to the same short-lived enrollment, owner generation and action. Verify replacement, withdrawal and uncertainty in isolation. No live enrollment or source trust. | Built local checks. No enrollment | `01efa2fb2`, `e4aba1283` |
| A2n | Implement exact project service registration before staging activation (OD-W64, PRJ-004). | A2u | Bind a self-hosted browser review to one project, repository, service and attempt. Reject stale or replayed evidence. Exercise in isolation with no real grant or deployment. | Built in disposable tests only | `6a9d2a75a` |
| A2o | Recover a source request from the project page without a second submission (PRO-031, CMD-030, R-882). | A2f | Use only the existing original-operator read. Bind local requests to their Hub, operator and project. Withhold uncertain legacy or missing evidence. No queue fallback. Leave desktop release controls unchanged. | Built | `18f253ccd`, `1b3563250` |
| A3 | The keys of the release as project secrets (PRO-036). With R-809 (question b), A3 also holds the route of the files of a `desktop_release` build: the private artifact store of the hub or the upload addresses of the release bucket, chosen with the keys. | The Secrets extension (XP-04); A2 | The hub opens the key of the project for one release. No key is in the configuration of the hub. | Not started | — |
| A4 | Remove the desktop builder and the Builds view. Change BLD-020 to BLD-029 and BLD-080 in the design specification (PRO-033). | A2, R7 | One release is published through A2 and installs. Then the old path is deleted. | Not started | — |
| A5 | A build from a push, with a commit status (PRO-010 model (a), PRO-021). | A2; the webhook receiver for the fast path | A push to a project with a recipe makes one build and one status. A second delivery makes no second build. | Not started | — |
| A5a | Test the separation of a synthetic push-shaped source job from manual recovery (PRO-010 model (a), PRO-021, R-882). | A2r | In a disposable Hub a source job without a manual submission cannot be recovered as an operator request even when identifiers match. A manual control resolves only its own binding. Check changed inputs and agent refusal. No automatic queue, delivery, provider status or permission change. | Built | `9dc73491d`. Disposable Hub recovery and collision tests passed. A5 automation remains separate. |
| A5b | Exercise one automatic decision for competing push and poll signals (PRO-010 model (a), PRO-021). | A5a | Check an authorized synthetic public commit against current imported source evidence. Concurrent signals share one decision receipt. Reject stale or conflicting evidence and test transaction rollback. No live signal, queue, grant, provider write or production schema change. | Built | `5e85dfd6d`, `60a12b13a`. Six disposable Hub tests passed with synthetic review and branch evidence, including reimport and receipt retirement. Automatic queueing and delivery remain separate. The disposable tests were removed on 2026-12-30 by decision of the operator; commit `ea201dfb4a` holds them. |
| A5c | Test private automatic build visibility before queue admission (PRO-010, PRO-021). | A5a | Exercise scoped synthetic summaries and deny automatic records to ordinary readers and controls in disposable fixtures. Preserve manual visibility. No live trigger, agent grant or queue change. | Built | `2c9f54671`, `acf8b0358` |
| A5d | Test recovery of a private automatic build decision after a lost reply (PRO-010, PRO-021, R-890). | A5b, A5c | In a disposable Hub bind competing synthetic push and poll signals to one reviewed decision and one private terminal job. Recover only the original scoped summary by a pre-bound handle. Refuse missing, replaced or revoked evidence and preserve ordinary job visibility. No live signal, queue change, grant or provider write. | Built in disposable tests only | `b4665e7eb`. The disposable tests were removed on 2026-12-30 by decision of the operator; commit `ea201dfb4a` holds them. |
| A5e | Implement private automatic build storage safeguards (OD-W63, PRO-021). | A5c | Isolate automatic records from ordinary readers and controls. Prove default denial and check upgrade compatibility before enabling any writer. No live triggers, grant, dispatch or provider access. | Built candidate storage in disposable tests only | `893257681`, `6280f2498`, `35a6e663e` |
| A6 | The image recipe (PRO-032). | A job or a hosted application that needs an image | Parked. | Not started | — |

| Task | Content | Needs | Done when | State | Commits |
| --- | --- | --- | --- | --- | --- |
| S | The security review of builds: the work route, a native job, a fork job on a public repository. | W4, B3, A2 | The security reviewer accepts each, with a test for each claim. | Not started | — |

Group G: groups of cards on the Projects screen (R-285; PRO-059 to PRO-063). It needs no
other group.

| Task | Content | Needs | Done when | State | Commits |
| --- | --- | --- | --- | --- | --- |
| G1 | The client: the select mode, "New group", "Add to group", "Remove from group", "Show by" Status or Group with heads that open and close, "Ungrouped", rename and delete, kept in the storage of the application; the list look of R-224 (sentence case). The mockup `projects-v2` changes in the same commit (PLN-019). The branch merges `ui/lists-motion` first, which changes the same rows for motion. | — | The tests of the client pass; the mockup is compared again; an entry in [need-human-testing.md](../need-human-testing.md). | Built (branch `ui/project-groups`): `apps/client/src/lib/projects/groups/`. Waits for HT-078. | — |
| G2 | The hub stores shared Projects group names and membership for its users. Hub access rules govern reads and edits. | G1; operator decision on 2026-11-22 | A change made in one authenticated client appears in another client on the same hub. | Built | The client reads shared membership on entry and refreshes while the Projects page is visible. |
| G3 | Automatically import earlier device groups into the same hub (PRO-059). No Share step; preserve existing assignments, unknown projects and local data until acknowledgement. Hub API, CLI, MCP and client. | G2; operator instruction on 2026-11-23 | Concurrent imports and retries cannot replace shared assignments; local memberships remain until the hub acknowledges them. | Built; waits for HT-180 | `f51208f83`: import API with receipts, CLI, MCP and automatic client import. `6d0752621`: empty groups import into the next hub opened (decision B). |

Group PL: the Projects list and page (PRO-071; operator, 2026-12-09). It needs no other group.

| Task | Content | Needs | Done when | State | Commits |
| --- | --- | --- | --- | --- | --- |
| PL1 | The facts of a repository (PRO-071): the fields in `contracts/schema.graphql` and the hub, then `anima project get` and `anima project list`, the MCP tools `anima_project_get` and `anima_projects_search`, then the project page of the client. | — | A hub test reads each fact back through GraphQL; the tests of the command, of MCP and of the client pass. | Done | `7ba610018`: the contract, the hub, `anima project`, the MCP tools and the About panel. |
| PL2 | The mockup `projects-v3`: the glass folders and the drag of PRO-072 and PRO-073, in a browser, with a record in `docs/mockup/records/` (PLN-019). | PL1 | The operator can try each drop of PRO-073 in the mockup; its record is in the index. | Done | `d04e2926a`: `docs/mockup/projects-v3/index.html`. |
| PL3 | The client: PRO-072 and PRO-073 on the Projects screen, with tests of each drop and of a refused drop. | PL2, and the operator's approval of `projects-v3` | The tests of the client pass; an entry in [need-human-testing.md](../need-human-testing.md) for touch and for the feel of the drag. | Built; waits for HT-368 | `77627cb1f` and `b1d69b99a`: `apps/client/src/lib/projects/desk/`, with the logos of the languages and of git (PRO-074). |
| PL4 | The image of a project, first part (PRO-074): the hub reads the social preview of each repository from GitHub (`openGraphImageUrl`, `usesCustomOpenGraphImage`), keeps a copy of a custom one, and gives it in K1; then `anima project get`, the MCP tool and the icon on the Projects screen. The logos of the languages and of git are built in task PL3. | PL3, and R-794 | A hub test with a GitHub double: a custom preview gives an image and the image of GitHub gives none; a test of the client for each step of the order. | Built; waits for HT-372 | `ce2d3a39d`: K-E1 Section 1a, the field `ProjectRepository.preview` of K1, the table `projects.repository_previews`, the GitHub provider, `anima project get` (the type and size only), the MCP tool `anima_project_get`, and the box and folder of `apps/client/src/lib/projects/desk/`. |
| PL5 | The image of a project, second part (PRO-074): the favicon of a confirmed site. It waits for the address of the site, from the deployment records of GitHub or a source of Vercel or Cloudflare. A security review of the fetch (size, type, redirects, private addresses) comes first. | PL4, and the address of the site | A hub test: a favicon that is too large, not an image or behind a private address is refused. | Not started | — |

## Conflicts with text that exists

| Text | Says | This proposal |
| --- | --- | --- |
| PRJ-001 | "The operator must accept each project before Anima adds it." | The import takes each repository and the operator leaves some out (decision 2). PRJ-001 needs new wording. |
| JOB-001, USE-001 | A job is a container image. Jobs run in containers. | Decided (PRO-011): a job is a container job or a native job on a Mac. JOB-004 comes early and is not only Nix: Nix does not supply Xcode or the macOS SDK. PRO-022 to PRO-024 give the limits of a native job. [jobs.md](../proposals/jobs.md) has the new text. |
| [jobs.md](../proposals/jobs.md), "Fine-tuning becomes the first job type" | C7 is first | Decided: the build is first (PRO-009). |
| BLD-001 to BLD-082 | The builder builds the Anima desktop application, started from the Builds view | The same machinery, with a project as a parameter. The identifiers stay; the release of Anima becomes one project. |
| BLD-080, BLD-001, UPD-007, design specification Section 5.3 | A "Builds" navigation entry; a release starts from the Builds view | PRO-025 and PRO-026 replace these when builds are jobs of a project. The design specification is not changed yet. |
| Design specification, sign-in (SEC-002, NAV-009, the `access` domain) | One sign-in: user name, password, authenticator code | Not changed now. PRO-016 adds methods later and keeps this one as the root. |
| Work plan tier 3b | "Projects comes early in that order" | Projects moves before the other extensions and gets its own row. |
| BLD-029, design specification Section 3.10 | A builder "needs no open port and no GitHub runner". "GitHub Actions does not build or publish a release." | OD-W13 permits a machine to be a runner (PRO-027). R-171 (2026-11-18): a workflow on a runner of the operator can build a release of Anima, and only the hub signs and publishes. The design specification has the new text of Section 3.10, UPD-007 and BLD-029. |
| R-005 | "GitHub Actions runs only deployment, never gates or tests." | Not changed (R-171 says so). OD-W32 asks if the release workflow runs the gates on the machine of the operator. |
| BLD-040 | The clone address `TheArctesian/anima.git` | The repository is `TheArctesian/anima.ing` (D5). Corrected in `e3058276` (task R1); the address becomes a parameter (PRO-034). |
| BLD-028 | The tool list has no Go | The gates need Go (D4). |
| Design specification Section 3.11 | `Anima.app` | The builder makes `Anima.ing.app` (D2). Decided (OD-W19): `Anima.ing.app`. Changed by task R5. |
| PRJ-019, `contracts/extensions/sources.md` | The App has no event and its webhook is off | Model (a) needs `push`. On-demand runners need `workflow_job` (PRO-042). The manifest of a new App can name them (F15). An App that exists needs a step by the operator (F16). |
| `contracts/extensions/sources.md` Section 1 | "23 repository permissions: `metadata` read and 22 others write" | The manifest has 24: `metadata` read and 23 write (`manifest.rs`). The text is wrong by one. Not changed here. |
| OD-E14 of the extensions plan | The first GitHub functions that make a change | PRO-049 adds: make a JIT configuration, remove a runner, open the pull request of PRO-045. Each needs the operator's word, as OD-E14 says. |
| [cli-mcp-plan.md](cli-mcp-plan.md) Sections 6 and 7 | `release` and `builder` commands | PRO-053 proposes `build` and `runner`. That plan owns the names. |

## Rules that already apply

- **PRO-017.** Each function is built in this order: the hub API, the `anima` command, the MCP
  tool, the graphical client (CMD-030, [cli-mcp-plan.md](cli-mcp-plan.md) on the branch
  `claude/anima-cli`). Projects and builds must obey it. An MCP tool must not take or return a
  signing key or a provider token (MCP-004).
- **PRO-018.** The hub only reads a rented service (PRJ-003). An action uses the CLI tool of the
  service (OD-W1). GitHub is the exception: the hub makes changes there through the GitHub App
  (PRJ-017; operator, 2026-11-13). A different service gets the same only with its own ruling.
- **PRO-019.** A machine with `anima-daemon` takes work by default, and the operator can set a
  machine off (OD-W10, USE-004). A build is such work.

## Open points

- The area of PRO-026: does an entry open its build or its session (assumed, not said by the
  operator), and its order with Reminders, which the extensions plan Section 3.3 also puts at
  the bottom above Settings. Task W6 reads it as: a row of Running now opens the page of the
  machine that holds the work, because the client has no page for one work item; a session opens
  from the popup of Live sessions.
- The Builds view is in a redesign on the branch `claude/stoic-blackburn-a88d9b`. The operator
  decides if that work moves to the build section of the project page.
- The design of the build user on a Mac (PRO-022): how the daemon starts a process as that user,
  and how Xcode gets a signing identity for one job from a keychain that is deleted after it
  (PRO-023). The Developer ID and the updater key have rulings (R-116, R-117); read them before
  the design. Task W2 makes this design.
- A builder gets a project secret from the hub for one job (JOB-010; operator, 2026-11-13). The
  design of the release and of the deletion on the machine is not made. Task W1 makes it.
- The operator decided OD-W14 to OD-W21 on 2026-11-16. Section 7 of the work plan has each one.
- A workflow that needs Docker (a `container:` job, a Docker action) needs a Docker service
  inside the isolation. The Docker socket of the machine must not go into a job. Task W2 decides
  the way.
- The cost of warm mode: one idle runner for each repository (F5). Task B1 measures it.
- The facts F5, F6, F10, F12, F13 and F16 each have a part that the documentation does not
  state. Task B1 proves them.
- The receiver of the webhook is one address for each source account (WHK-001). The App has one
  webhook (F17). They agree; no change is necessary.
- The webhook receiver runs on the VPS, as a separate small program with one public port
  (OD-E15, operator, 2026-11-13: "on the VPS"; WHK-001 to WHK-010). It changes SITE-006 ("the
  website is the only public part of Anima"). To open the port needs the confirmation of the
  operator at that time (VPS-005). Until the receiver exists, the slow poll is the only path.
- The first GitHub functions that make a change are decided (OD-E14 of the extensions plan).
- The cost data of decision 1 ("cost"): which providers give cost through a read-only API. Not
  verified.
- The facts of GitHub in Plan B are verified against its documentation (2026-11-15). Nothing
  else here is verified against the documentation of a provider (as in
  [new-sources.md](../proposals/new-sources.md)).

## Needs

- A ruling number in `docs/rulings.md` for OD-W11, for OD-W12, for OD-W13 and for OD-W14 to OD-W21.
- Rulings for the requirements that are still proposals: PRO-031, PRO-033 to PRO-035, PRO-039 to
  PRO-041, PRO-043 and PRO-045 to PRO-053.
- A change to PRJ-001 and to Section 4.2 of the extensions plan (with [XP-02](../work-items/extensions/XP-02.md) and [SPEC](../work-items/extensions/SPEC.md)): the import
  takes each repository and the operator leaves some out.
- A security review of builds before the design is final: they run repository code on owned
  machines and use signing keys. A native job (PRO-022 to PRO-024) is the primary subject.
- A checklist on [XP-02](../work-items/extensions/XP-02.md) for the import, and one work item for builds as jobs in
  `docs/work-items/` (PLN-012), when the operator wants to start.

### Local AnimaOS build strategy selection, 2026-11-24

The local root execution request accepts an optional `strategy` of `dockerfile` or `railpack`. An omitted strategy preserves existing Dockerfile-first detection. An explicit strategy takes precedence; selecting Dockerfile without that file fails instead of switching to Railpack. Prebuilt images remain a hosting input, not a source-build strategy.

Persist the requested strategy separately from the selected worker strategy. Repeating an attempt with a different requested strategy is a conflicting request and must fail. Older attempt receipts have no explicit selection and retain automatic-selection semantics. This local request amendment does not expose an arbitrary-source K10 recipe or authorize deployment; routed source builds and hosting handoff remain separate unfinished integration work.

### Local verified artifact export, 2026-11-24

A local root-only `build-export` request names the attempt, `archive_digest` and `manifest_digest`. It returns only OCI archive bytes on stdout after checking the verified receipt, a sealed read-only build subvolume, archive integrity and the OCI descriptor graph. The attempt lock remains held throughout streaming so cleanup cannot remove the artifact. Errors go to stderr with a failing exit status; stdout is not a JSON response. Consumers must validate the expected byte count and digest and discard partial transfers.

This is the local producer boundary for a future authorized build artifact transfer. It accepts no destination path or registry, grants no daemon or renderer access, and neither imports nor deploys the image. The routed transfer, recipient authorization and exact-image hosting handoff remain separate requirements.

### Local artifact provenance (2026-11-24)

The rootless worker requests embedded BuildKit SLSA v0.2 provenance in minimum mode for Dockerfile and Railpack builds. The exact OCI archive carries the attestation alongside its image manifest; archive integrity verification and export preserve those bytes. Minimum mode avoids including build-argument values and secret identities. This is build-input evidence, not a signature, a deployment authorization or a claim that network dependency resolution is reproducible. Runtime attestation qualification remains pending.

The local OCI export uses `localhost/anima/build:artifact` as its attestation subject name; the manifest digest identifies the actual image. This local name neither selects a registry destination nor authorizes publication. The worker syncs archive bytes before publishing the durable result receipt.

New local verified receipts include `provenance.boundStatements` and `provenance.baseImageDigests`, projected from hash-verified embedded SLSA v0.2 statements. A statement must name a runnable image manifest in its enclosing index. Only SHA-256 digests of Docker-image materials are projected; source URLs, argument values and arbitrary worker text are not copied into the receipt. This verifies content binding, not the truth or signature of the builder's claim. Legacy archives without recognized provenance remain readable with empty evidence, never an invented attestation. Malformed recognized bindings or image digests are refused.

### Local build runtime bound, 2026-11-24

The root build request accepts `seconds`, a positive integer. Its default and local ceiling are 3900 seconds. Persist the lower of the requested limit and that ceiling in the attempt receipt and apply it as the worker unit's runtime limit. Reusing an attempt with a different effective runtime limit is a conflicting request. Older receipts retain the 3900-second bound. Lease renewal must not alter this independent runtime limit. The future routed executor must supply the job's remaining runtime budget; the local option alone does not qualify routed execution.

### AnimaOS local repository permission owner, 2026-11-24

The root execution owner persists the machine's work switch and GitHub repository allow-list under `/persist/anima-work-policy`. The initial switch is on and the list is empty, so no repository is permitted. Root-local `work-policy` reads the policy; `work-policy-set` replaces it using its expected revision, the `enabled` switch and `repositories` text. Malformed or oversized lists and stale revisions are refused without changing the policy. Use the existing K10 owner or owner/repository grammar. Share its pure parser with the daemon. The hub, node daemon and job cannot write this policy; no remote mutation or MCP trust-decision tool is added. Source-job admission must consult this owner before work starts. This storage step does not activate a source executor.

### Recover a submitted source build (A2r)

R-882 covers a read-only lookup.
`anima project build queue` accepts `--save-request FILE` for source builds. The CLI checks
support first, then saves the Hub, operator ID, request UUID and source inputs privately before
the single submission. An existing file or unavailable Hub prevents submission. The ordinary
queue command and the Hub's existing queue replay rules are unchanged.

To submit once and follow the same job, use
`anima project build queue REPOSITORY COMMIT --target linux-x86_64 --save-request FILE --checks 10 --json`.
Choose 1 to 20 checks. The first read must match the job ID from the queue reply.
The result contains only the ID, state and attempt. A successful command can still report
a pending or failed job. Without `--checks`, the command returns the ordinary queue reply.

After a lost reply, run `anima project build recover FILE` on the original Hub. A different
operator cannot send the saved inputs through this command. A linked CLI sign-in needs its
current parent. The Hub checks the original operator, current Projects access, exact job inputs,
source account and forge repository together. The two IDs on new public submissions confer
no private checkout access. Older public rows have no binding and stay uncertain. Recovery
returns only a job ID, state and attempt. Missing evidence cannot justify resubmission. Agent
keys and MCP have no recovery access. Deployment still waits for Hosting 1A and artifact review.

When a caller already knows the job ID, `anima job get ID --checks 10 --json` and
`anima_job_get` with `{"id":"ID","checks":10}` use the existing job permission. Each
check requests only ID, state and attempt. Use 1 to 20 checks. A final state stops the
checks early. A lost or mismatched job returns an error. Omit the option to use the
ordinary detail read with its existing log policy. Never give an agent the request file.

For a pending build, use `anima project build recover FILE --checks 20 --json`. The default
is one check. Each later check waits one second and verifies the same operator and request.
The command reports the last state, even when the build is still running. It stops on a final
state. A failed read or a change of job ID withholds the result. Use the same file to resume.
A successful read does not prove a successful build or confirm the source of a retained image.

Apply migration 2224 before using the updated Hub. An older migration command rejects this
database version, including during bundled local Hub startup. Before an upgrade, test a recovery
build that recognizes 2224. Never infer that missing evidence means the first build did not run.

### Local isolated source checkout, 2026-11-24

A root-local `source-checkout` operation prepares a public GitHub commit inside a fresh, resource-reserved workspace container. It names a workspace, generation, repository and 40-digit commit, never a URL, path or command. Only an unassigned first-generation workspace with an empty source directory is eligible. Record the checkout intent before executing Git as the container's unprivileged agent user. The machine's repository policy must permit the request both before execution and before accepting its result. Disable inherited Git configuration, hooks, credential prompts, redirects and submodule recursion; refuse gitlinks rather than accepting an incomplete submodule checkout. Bound the operation inside the container.

A completed identical request is idempotent; conflicting or interrupted checkout state requires workspace cleanup rather than overwriting source. Root-owned receipts bind the requested repository and commit to the generation. Private repository credentials, the routed daemon journal and lease-bound orchestration remain separate implementation work. This local primitive does not advertise a source executor.

### Source identity on local build receipts, 2026-11-24

A captured checkout carries its root-recorded repository and commit into the build attempt and verified artifact receipt, alongside the digest of the filtered captured tree. Worker-provided metadata cannot supply or replace that checkout identity. Contexts captured without a checkout retain no repository claim. Check the current local repository permission when pinning a checkout context and again before launching its build. An immutable artifact receipt records provenance; it does not grant deployment permission.

### Durable source-job registration, 2026-11-24

Before source-job execution, the root owner registers a caller-selected execution UUID bound to the enrolled device, hub origin, complete validated K10 job and attempt. It mints and persists workspace, context and build UUIDs once. Identical retries return those identities; conflicting requests cannot replace them. One device, hub origin, job and attempt tuple cannot register a second execution, including after cancellation. Registration allocates no workspace, reserves no capacity and launches no code. A root-local `source-job-register` request takes `execution`, `device`, `origin` and `item`; `source-job-status`, `source-job-renew` and `source-job-cancel` operate on the execution identity. Renewal also carries the original job/attempt grant.

Use the same pure K10 validator in the daemon and root owner. Restrict registrations to source_image_v1 container jobs for the current architecture and the local repository policy. Persist the boot-bound lease with the registration; expired or cancelled registration cannot be revived. Status materializes lease expiry. Keep terminal records so a retry cannot mint new resources. Broker exposure, execution transitions and daemon coordination must be completed before advertising the recipe.

### Local source-job supervisor, 2026-11-24

`source-job-start` dispatches one registered public-source job to a bounded root controller unit. Only one controller may execute at a time. The unit depends on the lease watchdog, has a runtime ceiling equal to the lower of the job budget and 3900 seconds, and invokes owner cleanup on every exit. The worker prepares and starts its registered workspace, checks out the commit, captures its source, stops the workspace, builds the captured context, and waits for verified artifact reconciliation. Root control remains separate from untrusted Git and build processes.

Renewal updates the controller lease and, during building, the child build lease. Expiry or cancellation records stop intent before stopping the controller. The stop handler proves termination through the workspace and build owners before the job becomes terminal. Boot recovery includes these source jobs. A successful artifact stays retained for separate authorized delivery and release; readiness is not deployment. Current execution accepts public source only, at least 512 MiB memory and 21 GiB aggregate workspace/context/build disk budget. Private secrets, remote broker dispatch, coordinated daemon claims, result delivery and journal retention remain unfinished.

The controller catches termination and lets its current bounded owner operation settle before cleanup. Systemd sends the initial termination signal to the controller; its stop timeout bounds the remaining process group. Child builds depend on both their source controller and the lease watchdog. Source-job cleanup and build-lease checks run as independent asynchronous loops so a slow source cleanup does not delay the build sweep. These transitions still need installed-VM qualification.

An occupied source-journal lock is transient: the watchdog retries on its next tick, and the controller yields between attempts to persist or observe its state. This prevents a concurrent renewal from aborting a pipeline or dropping an in-flight operation during termination. Storage faults and invalid state remain errors. Controller runtime and stop deadlines still bound a permanently occupied journal.

Failed controller operations retain a fixed stage-specific failure code in the root receipt before changing to cancellation. Codes identify controller start, workspace preparation, checkout, capture, build or finishing; they do not include subprocess output, source text or credentials. Cancellation and lease expiry retain their existing reasons.

Host admission observes the node's online CPU count, not the available parallelism of the bounded controller process. Runtime children execute in sibling scopes under the aggregate agent slice. Measuring the controller quota as node capacity can falsely refuse those children. The packaged hosting reserve and aggregate agent ceilings remain authoritative.

The root-only `source-job-list` operation takes the enrolled `device` and `origin` and returns bounded execution summaries for that exact pair. Summaries include job/attempt, lease, phase, resource identities, failure code and artifact availability; they omit source parameters and credentials. It retains terminal jobs for result delivery and exposes expiry through the same state rules as status. This is the recovery discovery primitive; it does not itself authorize a daemon socket or advertise recipe readiness.

The enrolled daemon reaches source execution through `/run/anima-source-jobs/control.sock`. The root broker admits only the `anima-daemon` Unix peer UID, a bounded line frame and closed lifecycle actions. Every request names its device/origin; existing executions must match that immutable registration before status, start, renewal or cancellation. Registration and inventory use the same pair. The broker exposes neither local policy mutation nor host commands/paths. Socket availability alone does not advertise recipe readiness; coordinated claims and artifact delivery remain required.

Root `source-job-release` requires `confirmed: true` and an already terminal execution. It persists `releasing`, then invokes the build, captured-context and workspace owners in that order. Only completed cleanup becomes `released`; the registration tombstone remains to prevent duplicate execution. Repeating release or boot recovery resumes interrupted cleanup. The daemon socket does not expose release yet: artifact delivery acknowledgement and a privileged cleanup worker must be connected before remote automatic release.


### Source-job daemon coordination sequence, 2026-11-24

Use one enrolled-device work coordinator for K10 claims: `holds` describes every locally held attempt, across work types, because the hub retires omitted attempts. The existing model cycle is not wired into the daemon runtime and must not become an independent competing claim loop. Source registrations made through root-local qualification commands must not be automatically started or claimed by observing them in the inventory. The daemon must first persist its own enrollment-bound delivery intent, with execution/job/attempt identities, before registration or dispatch. Restart reconciliation uses that intent and the matching root inventory; an unknown root execution is not authority to adopt a job.

Implement in dependency order: root capacity/readiness observation without reservations; durable daemon dispatch and report outbox; coordinated claim/renewal/cancellation; authorized immutable artifact transfer and acknowledgement; bounded privileged cleanup dispatch and terminal reporting; retention of acknowledged terminal identities. Advertise the recipe only after this complete path works. Never report checkout or isolation cleanup as deleted while the root owner retains those resources. A successful build must retain its artifact until verified delivery acknowledgement; an HTTP or process success alone is not delivery proof.

Root `source-job-capacity` and the enrollment broker's `capacity` action return an observation, never a reservation or recipe advertisement. Derive memory/CPU/task headroom from the same packaged admission policy and durable reservation inventory used at launch, under the admission lock; subtract recorded workspace/context/build storage and the hosting disk reserve. Require recovered, non-maintenance state, a running engine/watchdog, local work enabled, journal/workspace room and no active source controller. The source executor bounds one offered slot to its actual memory and aggregate disk limits. Every dispatch must still recheck admission and repository permission.

Registration records include a root-owned `coordinated` marker, true only for registration through the enrolled daemon broker. Root-local and legacy registrations default to false. The marker is immutable retry identity, is projected in root discovery, and cannot be supplied by a wire caller. Broker discovery includes only coordinated registrations and filters local records before expiry observation. The broker must refuse operations on local registrations before expiry or lifecycle mutation, even when their device/origin match. This supports safe daemon recovery without adopting operator qualification work; it does not replace the daemon's durable delivery intent.

The daemon broker's `export` action names a coordinated execution and exact archive/manifest digests. Authorize its immutable enrollment and ready state before opening the build artifact. The verified export owner holds the build lock across inspection and streaming, rechecks the read-only subvolume, archive digest and OCI graph, then sends a bounded JSON header followed by raw archive bytes. Only one export occupies the broker at once; verification runs off the lifecycle event loop. Disconnect, timeout or digest/byte-count mismatch is an incomplete transfer, never delivery acknowledgement or permission to release. No destination path, registry or deployment is accepted.

`anima-daemon source-artifact` is the Linux local consumer boundary for coordinated export. It reads one bounded export envelope from stdin, authenticates the root Unix peer, validates the bounded header against the requested digests, and streams to non-terminal stdout while checking exact length, EOF and SHA-256. A failed command leaves an incomplete output that the caller must discard. This command does not read enrollment secrets, contact the hub, acknowledge delivery, deploy or release an artifact; the coordinator will use the same consumer for its authorized delivery path.

The daemon source-work journal holds one exclusive coordinator lock and atomically syncs enrollment-bound dispatch intents before any broker registration. A retry of the same job/attempt retains its execution UUID and original registration body; a different body is refused. Pending reports survive restart, and only acknowledgement of the exact persisted report can clear them. A terminal acknowledgement retains the execution tombstone while removing it from future held-attempt lists. Unknown root registrations are never imported. Journal failures stop dispatch rather than guessing ownership. This local coordinator boundary does not activate hub claims or advertise the recipe before delivery and cleanup are connected.

Coordinator start, stop and renewal requests are durable intents too. Stop wins permanently over start or renewal. Store only lease grants matching the journaled job/attempt and never move their deadline backward. Recovery first reads the matching root status, retries cancellation before any other operation, and resumes start only for a registered execution with a persisted start request. An active root lease is never recreated from wall time or a job identifier. Terminal root phases are observed without attempting renewal. These operations do not acknowledge artifact delivery or infer completed cleanup.

A K10 report acknowledgement includes the hub response, not just an HTTP success. Persist its stop decision or matching lease grant in the same atomic journal write that removes the exact pending report. Stop always takes precedence over renewal, including when the response carries an older deadline. A nonterminal response without stop cannot regress the saved grant. Terminal report acknowledgement does not renew a job. Keep the report pending on invalid or stale acknowledgement so a crash cannot lose the hub decision.

The AnimaOS daemon runtime runs source-work recovery/reporting separately from telemetry. It processes only enrollment-matching journal intents, publishes their durable pending reports through the existing K10 report route, atomically records hub decisions, then reconciles them with the root owner. Root progress advances reports through the required claimed/preparing/running/finishing sequence one accepted transition at a time. Ready root work remains finishing until artifact delivery and cleanup can justify a terminal report. Failed or stopped work retains its last accepted nonterminal stage (at least preparing), without claiming it ran or completed cleanup. This reporting task does not call the claim route or advertise source recipes.


### Private source artifact handoff, 2026-11-24

The hub must reject malformed source-image parameters before queue insertion, using the same closed parameter rules as the machine. Machine-side repository, isolation and resource admission remain independently authoritative.

Implement private artifact delivery separately from desktop release uploads and encrypted extension attachments. Neither public release authority nor the attachment size limit is appropriate for an OCI build output. The receiver needs explicit private storage configuration and capacity reservation, bounded archive length, independent archive digest verification, immutable job/attempt/device identity and a durable receipt. Authenticate and check the current source-job holder both before accepting bytes and before committing the receipt. A retry of the same delivery must recover the same receipt; a changed digest or attempt cannot replace it. An interrupted transfer is not delivery proof.

Do not hold the existing per-device daemon request turn or a database transaction while streaming archive bytes: lease reports must continue during delivery. Use a separate bounded transfer permit and short authorization transactions. The daemon must persist the verified receipt before requesting privileged source cleanup. Receipt acceptance authorizes only private retention; registry publication, deployment and opening ports remain separate operations. Keep recipe advertisement disabled until delivery, cleanup and terminal reporting are connected and qualified.

The private artifact storage owner is Unix-only initially, opened once at hub startup with an explicit byte quota and free-space reserve. It holds an exclusive directory lock and permits one staged transfer at a time. Staging uses private permissions at creation, validates exact length/EOF/SHA-256, and remains separate from commit so job ownership can be rechecked. Sync the archive, receipt, staging directory and destination directory before acknowledging retention. Recover only recognized private incomplete staging directories; refuse unknown or unsafe contents. Retained output is identified by job/attempt, bound to the enrolled device and both digests, and rehashed on receipt replay. Storage does not inspect the OCI graph, authorize a job, publish an image or prove source execution; those remain separate owner responsibilities.

The Unix hub accepts artifact uploads through the daemon's permitted-network routes when configured with a private directory, quota and free-space reserve. See the [artifact wire contract](../../contracts/work-route.md#private-source-artifact-delivery-amendment-implementation-in-progress). The hub authenticates the enrolled device before body intake and checks its credential again before retention. The device request turn is free during streaming. The final retention task keeps its device turn and ownership transaction if the HTTP client disconnects during commit. This is an internal daemon protocol and has no operator CLI, MCP or client action. The Linux daemon uploads independently of lease reporting. It checks the root socket peer, byte count, SHA-256 and end of stream, then checks and syncs the exact hub receipt in its enrollment journal. The root broker uses that durable acknowledgement to queue a release. An independent root cleanup service resumes recorded releases through the existing storage owners. Ready artifacts require a matching receipt for the same enrollment and attempt. A terminal build with no output can release without a receipt. The daemon sends its final result only after the broker confirms release and, for success, returns the exact receipt.

Signed-in operators can queue a source image with `anima project build queue` and read its state with `anima project build status`. Submission resolves a connected, non-archived Project repository and requires a full Git commit, a Linux target and an optional Dockerfile or Railpack strategy. The job uses the existing scheduler, the Project's machine pin when configured, and the node's own repository and capacity checks. Private repositories require a pin to a node advertising private checkout. Builds default to a 2 GiB memory reservation, with 512–2048 MiB selectable. The source artifact upload route remains a device protocol, and build status exposes the job ID, state, attempt and terminal reason.

For W3 placement, the signed-in operator can read, set or clear the build-device pin. The Hub lists enrolled nodes that advertised source builds and shows the existing pin even if that node lost its capability. Setting a pin makes the selected node eligible for private checkout credentials for the project. Clearing the pin returns public builds to automatic placement. The CLI exposes the choice under `anima project build`, and Projects > Overview puts it next to the build form. The build placement read and write require an operator session (CMD-030, MCP-005).

Projects > Overview uses the same queue and status calls. The client saves the build request identity and inputs on the device before submission. An operator can recover a lost reply by sending the same request again. The hub binds that identity to the operator, repository, normalized inputs and job in one transaction. Concurrent replays return the existing job. A changed input using that identity returns a conflict. The panel shows the retained job ID and build status. Publishing the image and deploying it are separate actions.

Reclaim settled node journal records after their last lease expires. The daemon requests retirement with the execution, job and attempt IDs. Root checks the enrollment and requires an expired, released execution, or confirms that no record or pending write exists. It syncs the deletion before responding with the same identity. The daemon then syncs removal of its own record. A repeat after an interrupted acknowledgement is safe. An execution that still owns undelivered output stays in root inventory. A full daemon journal cannot advertise another slot.

Before accepting a new source-image success report, the hub confirms private retention for the authenticated device and the exact job and attempt. The normal work report must show success and completed checkout and isolation cleanup. The node reports a result through K10, and the hub independently verifies the retention metadata. Archive replay continues to verify the full digest.

### Export a completed source-build artifact

A signed-in human operator can use `anima project build download <build-id> <attempt> --output <file.oci>` to retrieve an exact completed attempt. The hub authorizes and audits the download, verifies the retained archive and returns its receipt identity and digests. The CLI independently verifies the length and SHA-256 while streaming to a private temporary file, then saves the verified file without replacing an existing destination. This is a binary transfer outside GraphQL. The operator-only archive remains outside MCP. Hosting must authorize any deployment independently and use the exact artifact returned for that attempt.

### Verify a retained build image for Hosting

The build owner and the hub use the same OCI archive verifier. The hub opens the exact receipt and archive of the completed job and attempt. `anima project build inspect-image <build-id> <attempt>` shows the verified manifest or index digest and runtime platforms without downloading the archive. The operator and private network authorization are the same as for the download. The shared reader hashes each descriptor and verifies its graph without unpacking filesystem layers. Registry publication and deployment are separate operations.
