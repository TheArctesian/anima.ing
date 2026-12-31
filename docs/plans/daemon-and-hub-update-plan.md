---
kind: Plan
state: In progress
evidence: Version 2.30 (2026-12-22): the rows of U9 and U6-daemon name their merges into `dev`, which release 0.8.41 holds. Version 2.29 (2026-12-20): `anima daemon status` and `anima device get` show a device of a hub that is older than R-897 (task U29); HT-505 is open. Version 2.28 (2026-12-19): R-914 is built on its branch: the read of the planned steps of OD-W72 and the hold of Off of OD-W74 (section "The planned steps and the hold of Off as built"); HT-476 is open. Version 2.27 (2026-12-19): task U30 is built on its branch: an older `migrate` keeps a ledger row of a newer release that names it as compatible (section "The way back across a newer ledger as built (task U30)"); HT-475 is open. Version 2.26 (2026-12-18): task U31 is built on its branch: the device link counts the devices that use this computer as a VPN exit, and the desktop application does not restart by itself while one does; HT-474 is open; R-913 decides OD-W89 (task U30), A; R-914 decides OD-W72 (A), OD-W73 (C) and OD-W74 (A). Version 2.25 (2026-12-18): task U8 proves the automatic update of machines through the minute pass and corrects two faults of ROL-050 on its branch (section "The automatic update of machines as built (task U8)"); HT-472 is open. Version 2.24 (2026-12-18): the final pass of U11 over stage B is recorded (U11 record) and its findings are corrected on its branch: H1 to H10 of the hub side (section "The final pass of U11 on the hub side"), D1 to D9 of the second unit and B1 to B10 of the bootstrap; HT-471 is open. Version 2.23 (2026-12-18): task U7 is built on its branch: the section "Machine updates" of Settings, the confirmation, the rollout, the list of machines, the automatic setting, the banner and the link on the Daemon line; HT-470 is open; OD-W72, OD-W73 and OD-W74 are open; the U28 row names its merge. Version 2.22 (2026-12-18): the bootstrap of a legacy daemon (U28) is built on its branch, with its procedure and the U28 record of a disposable VM; R-909 decides OD-W70 and OD-W71, and U28 fetches the release from the hub or from the release host; R-908 item 4 decides OD-W69; HT-469 is open. Version 2.21 (2026-12-18): task U6-hub corrects the six findings of the U11 review of the hub side on its branch (section "The U11 review of the hub side (task U6-hub)"); K8 Section 8.3 changes for the wait of a file turn, the slow-rate end and the rollback version; HT-468 gets two steps; the merge of `dev` brings task U6-daemon as built on its branch and the decision of OD-ROL-26 and OD-ROL-27 by R-900 (version 2.19 of `dev`). Version 2.20 (2026-12-18): R-908 decides OD-ROL-28 to OD-ROL-30 and changes K8 Section 8.3; task U6-hub builds the update check of each machine, the hub's own computer in the last step of a rollout, the releases that the release host does not have in the read of `updates`, and the release for a daemon with no `update` member, on its branch; HT-468 is open. Version 2.19 (2026-12-18): R-900 permits the contract changes of U6-hub (OD-W68 decided, A); task U6-hub is built on its branch: the tables of `rollout` (K2), the update routes, the read of the release host at start and each 4 hours, the target of each machine, the `update` instruction, the rollouts and their steps, the hub API (K1), `anima update` and the MCP read `anima_update_status`; the hub keeps the release that each machine runs or goes back to (U6-daemon VM record); the database tests run on GitHub only; HT-468 is open; OD-ROL-28 to OD-ROL-30 are open (decided later by R-908). Version 2.18 (2026-12-18): task U6-hub builds the read of a daemon release from the release host, its check with the public key in the program of the hub, the folder that keeps the current and the previous release, the rules of the two update routes and the reading of the `update` member of a batch; the storage, the routes, the instruction, the hub API, `anima` and MCP wait for the contract changes of OD-W68, which is open. Version 2.17 (2026-12-17): the gate `versions` of U9 is built on its branch (U9 record); its check of ROL-070 fails on the code of today and does not fail the gate until U30 is released (OD-W67, decided A). Version 2.16 (2026-12-17): the U3 system-unit record measures the replacement on systemd system units in a disposable VM; ROL-015 and ROL-030 change; OD-ROL-25 is open (decided by R-899). Version 2.15 (2026-12-17): R-897 sets "Machines and hub" as the default (ROL-046), changes ROL-051 and K8, and adds U28 and U29. Version 2.14 (2026-12-17): the U21 record measures the front door of ROL-064; ROL-064 changes in one point (at the switch the previous hub closes its subscriptions and request connections); ROL-065 to ROL-070 are proposed (approved later by R-896); tasks U22 to U27 are new and not started; OD-W66 is open. Version 2.13 (2026-12-17): R-895 approves stage C with ROL-064 (no downtime), the default "Machines" and tasks U18 to U21. Version 2.12 (2026-12-09): R-789 decides OD-ROL-20 to OD-ROL-24; ROL-012 gets the exception of a move back to stable; the section of the nightly channel gives the version of a nightly; tasks U15-required and U17 are new and not started. Version 2.11 (2026-12-09): R-790 gives the hub a nightly release and one channel for the hub and its devices; tasks U15-nightly and U16, and OD-ROL-20 to OD-ROL-24, are new and not started or open. Stage C stays deferred (R-139). Version 2.10 (2026-12-04): the operator decides OD-ROL-17 first-hand (R-733); a step waits for a busy machine, as built in U5. Version 2.9 (2026-12-02): the operator decides OD-ROL-19 first-hand (R-561); ROL-061 and ROL-063 are approved as changed. Version 2.8 (2026-12-02): the operator decides OD-ROL-18 first-hand (R-638); ROL-055 to ROL-060 are approved as changed, except the ramp of ROL-057. Version 2.7 records the release cycle for hub images (R-541). Version 2.6 adds items from the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers), and none of them is approved. R-139 approves stages A and B and defers stage C. U1 and the U4 contract are done. U2 is merged and daemon packaging ran. HT-036 is open. U3 has Linux evidence for user services and system units; the Mac part is open. U5 and U6-wire are merged. The fleet update and its compatibility gates are still to build. U13 is merged for the hub-side copy. R-193 withdrew the release server (U12). U14 is built on its branch for each hub, and the sign-in check HT-153 is open.
---

# Plan: update the daemon and the hub on each machine (one press, and automatic)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

Version: 2.30. Date: 2026-12-22. Version 2.30 corrects the rows of U9 and U6-daemon. They said "not merged", but `5751528d8`, `c7c8df1e0` and `58b426d1d` merged them into `dev` on 2026-12-18, and release 0.8.41 holds them. It changes no requirement. Version 2.29 is of 2026-12-20. Version 2.29 records that `anima daemon status`, `anima device get` and the MCP read `anima_device_get` show a device of a hub that is older than R-897 (task U29), with the check HT-505. It changes no requirement. Version 2.28 is of 2026-12-19. Version 2.28 records the build of R-914 (section "The planned steps and the hold of Off as built") with the check HT-476. It changes no requirement. Version 2.27 is of the same day. Version 2.27 records task U30 (section "The way back across a newer ledger as built (task U30)") with the check HT-475. It changes no requirement. Version 2.26 is of 2026-12-18. Version 2.26 records task U31 (section "The restart into an update as built (task U18)") with the check HT-474, and OD-W89 of task U30, which R-913 decides (A), and R-914, which decides OD-W72 (A), OD-W73 (C) and OD-W74 (A). It changes no requirement. Version 2.25 is of the same day. Version 2.25 records task U8 (section "The automatic update of machines as built (task U8)") and the check HT-472. It changes no requirement. Version 2.24 is of the same day. Version 2.24 records the final pass of U11 over stage B ([U11 record](../research/updates/u11-stage-b.md)): the corrections of the hub side (section "The final pass of U11 on the hub side"), of the second unit and of the bootstrap (the sections of U6-daemon and U28 as built), and the check HT-471. It changes no requirement. Version 2.23 is of the same day. Version 2.23 records task U7 as built on its branch (the client of stage B, section "In the client"), the open decisions OD-W72 and OD-W73 of the parts of that section that the hub API cannot give yet, the open decision OD-W74 of task U8, and the merge of U28 into `dev`. It changes no requirement. Version 2.22 is of the same day. Version 2.22 records task U28 ([U28 record](../research/updates/u28-bootstrap.md)): the command `anima-daemon bootstrap`, the [procedure](../procedures/daemon-bootstrap.md), the section "The bootstrap of a legacy daemon as built (task U28)" with the corrections of the U11 review of U28 (S1 to S6), and the check HT-469. R-909 decides OD-W70 and OD-W71, and R-908 item 4 decides OD-W69; the bootstrap fetches the release from the hub or from the release host. It changes no requirement. Version 2.21 is of the same day. Version 2.21 records the corrections of the U11 review of the hub side (section "The U11 review of the hub side (task U6-hub)") and the change of K8 Section 8.3 that they need, and it takes task U6-daemon as built on its branch and R-900 on OD-ROL-26 and OD-ROL-27 from version 2.19 of `dev`. Version 2.20 is of the same day. Version 2.20 records R-908: OD-ROL-28 to OD-ROL-30 are decided (items 1 to 3), K8 Section 8.3 changes (item 4), and the section "The hub side of U6 as built (task U6-hub)" gives the update check, the last step of the hub's own computer, the releases missing on the release host and the release for a daemon with no `update` member. Version 2.19 is of the same day. Version 2.19 records R-900 (OD-W68 is decided), task U6-hub as built on its branch (section "The hub side of U6 as built (task U6-hub)"), the three facts of the U6-daemon VM record (`docs/research/updates/u6-daemon-vm.md` on the branch `updates/u6-daemon`) that the hub side obeys, and the open decisions OD-ROL-28 to OD-ROL-30. Version 2.18 is of the same day. Version 2.18 records task U6-hub as built in part (section "The hub side of U6 as built (task U6-hub)") and the open decision OD-W68. Version 2.17 is of 2026-12-17. Version 2.17 records task U9 ([U9 record](../research/updates/u9-gates.md)): the gate `versions` is built on its branch, ROL-070 fails on the code of today, task U30 is new and OD-W67 is decided (A). Version 2.16 is of the same day. Version 2.16 records the [U3 system-unit record](../research/updates/u3-system-unit.md) of task U3: ROL-015 and ROL-030 change, and OD-ROL-25 is open. Version 2.15 is of the same day. Version 2.15 records R-897: the default of ROL-046 is "Machines and hub", ROL-051 changes (the version report and K8), and tasks U28 and U29 are new. Version 2.14 is of the same day. Version 2.14 records task U21 ([U21 record](../research/updates/u21-front-door.md)): ROL-064 changes in one point, ROL-065 to ROL-070 are proposed and not approved, tasks U22 to U27 are new, and OD-W66 is open. Version 2.13 records R-895: stage C is approved with the update with no downtime (ROL-064), the default of "Update automatically" is "Machines", ROL-049 and OD-ROL-14 change, U10 is not deferred, and tasks U18 to U21 are new. Version 2.12 is of 2026-12-09. Version 2.12 records R-789: OD-ROL-20 to OD-ROL-24 are decided, ROL-012 changes, the section "The nightly channel of a hub" changes, and the tasks U15-required and U17 are new. Version 2.11 records R-790: the section "The nightly channel of a hub", the tasks U15-nightly and U16, and the open decisions OD-ROL-20 to OD-ROL-24. Version 2.10 records the decision of OD-ROL-17 (R-733). Version 2.9 records the decision of OD-ROL-19 (R-561). Version 2.8 records the decision of OD-ROL-18 (R-638). Version 2.7 records the release cycle for hub images (R-541). Version 2.6 adds ROL-055 to ROL-060 and OD-ROL-18 from the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault); they are not approved. It also adds ROL-061 to ROL-063 and OD-ROL-19 from the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers): the lowest client version in the hub API, and the count of running agent turns in the confirmation of a rollout. ROL-062 is withdrawn before approval: the behaviour of the clients is UPD-015 and UPD-016 of the design specification. None of them is approved. Version 2.5 (2026-11-28) records merged work and the evidence for packaging, the Linux prototype and the hosted hub copy. Version 2.4: task U5 is built (the pure rules of a rollout, `crates/hub/src/fleet/rollout/`), with the open decision OD-ROL-17 and the section "The rules of a rollout as built"; it also records how the hosted hub of the operator was updated on 2026-11-19 and how the tasks relate to that. Version 2.3: task U13 is built (the copy of a hub root and its check), with two more points for the pool plan. Version 2.2 records R-189 (OD-ROL-16 is decided: option B with three conditions), adds ROL-053 and ROL-054 and task U13, and says what the pool plan must take. Version 2.1 adds the section "The update of a hosted hub" and the open decision OD-ROL-16; it changes no requirement. Version 2 is of 2026-11-17. Version 1 (2026-11-16) was the proposal. Version 2 is the plan: R-139 approves stages A and B, defers stage C, and decides OD-ROL-1 to OD-ROL-14. It adds the section "The hub that the pool runs" and OD-ROL-15.
From: the operator's request of 2026-11-16 for two proposals: a watchdog
([watchdog.md](../proposals/watchdog.md)), and the update of the daemon and the hub.
Status: the header of this document holds the state (PLN-020). History: a proposal until 2026-11-17. The
operator decided its tier (OD-W23) and OD-ROL-8 on 2026-11-16, and approved it on 2026-11-17 (R-139).
A requirement with the words "Not approved" has no ruling and is not built (PLN-007).
Map: [work-plan.md](../work-plan.md), category Foundation, decision OD-W23.
Identifiers: ROL-001 to ROL-070. The prefix `UPD` belongs to the desktop application (design
specification Section 3.9) and is not changed here.

## Problem

The desktop application has its own updater (UPD-001 to UPD-012). A desktop build can
also replace its bundled daemon at app start (HMD-055, R-437). A machine without
the application still needs an install or upgrade outside a fleet rollout. The hub
can report the version sent by a daemon (U1). Stage B will let the hub direct a
signed daemon update in steps and recover a machine when the update fails.

## Terms

| Term | Meaning |
| --- | --- |
| Release | One version of each program of Anima, built from one commit. |
| Release record | The signed list of the files of a release for one target. |
| Rollout | The update of the hub and the machines to one release, in steps. |
| Step | The machines that update at the same time in a rollout. |
| Previous version | The program files that a machine had before its update. The machine keeps them. |

## What exists

- The Builds view is the earlier desktop release path (BLD-045, BLD-064 to BLD-066,
  R-117). The GitHub Actions release workflow builds and signs desktop bundles and
  has jobs to package, sign and publish the standalone daemon and its release record
  for `linux-x86_64` and `darwin-universal` (U2, R-173, R-191). The
  [release record](../procedures/releases.md#release-record) owns the published
  versions. HT-036 remains open.
- `crates/updater-signature` signs and verifies. `crates/release-record` checks
  the record and the program bytes. The release signing command uses these checks
  (U2). Installation and rollback using a record are work for U6.
- A desktop bundle carries `anima-daemon` for its target. With HMD-055, the app
  can replace an older installed copy at start. R-437 extends that path to ad hoc
  builds (`11cc3c78` on `dev`, HT-112 and HT-166 are open). This path starts from
  a bundle on this computer. Fleet update starts with a hub instruction.
- The Linux system unit runs with no capability and `ProtectSystem=strict`.
  ROL-015 calls for a separate replacement unit. The U3 spike covers user services, and the
  [U3 system-unit record](../research/updates/u3-system-unit.md) covers system units: it proposes the three unit files that U6 ships.
- The daemon reports its version to the hub (U1). K8 Section 8 defines the update
  exchange (U4), and the wire types are merged (U6-wire). The metrics push answer
  puts `None` in its update field. The hub does not direct a fleet update yet (U6).
- A self-hosted server uses the Compose update and backup procedure. U15 supplies the versioned Docker archive. A hub
  installed on the operator's computer can replace its programs on a second
  `install` (ROL-020). The pool owns hosted container replacement.

## The hub that the pool runs (R-130, R-139)

The operator will use only the hosted version (R-130). A hosted hub is a container that the pool
service makes from an image ([hosted-mode.md](../proposals/hosted-mode.md)). This changes the plan:

- The pool replaces the container of a hosted hub. That work belongs to the pool service in the
  private repository. This plan does not update a hosted hub. The method is decided (R-189): a volume,
  a copy, a replacement; see "The update of a hosted hub".
- A hub on the operator's computer updates with the desktop application (ROL-020). That stays.
- A hub on a server that a person runs (the self-hosted setup of `deploy/`) is updated by hand, as
  today. Stage C, which gives that work to a daemon on the server, was deferred by R-139;
  R-895 approves it, with the update with no downtime of ROL-064.
- Thus a rollout updates machines only. It brings each machine to the version of its hub.
- The pool updates a hub while its machines have the previous daemon. Thus ROL-034 and ROL-037 and
  their gates (task U9) are necessary for the pool also.
- The GitHub Actions job signs the release records (R-173). R-193 withdrew the
  release server of OD-ROL-15, so U12 is withdrawn. R-194 leaves the VPS key in
  place for the Builds path and keeps the question of its removal open.

## The nightly channel of a hub (R-790)

R-790 (operator, 2026-12-09) owns the decision; this section says what it changes in this plan.

- A hub has one channel: stable or nightly. The nightly hub is built from the same qualified `staging` commit as the
  nightly desktop application (B8l, B8n of [projects-and-builds-plan.md](projects-and-builds-plan.md)). Task
  U15-nightly publishes it; U15 stays the stable path (R-541).
- When one device of a hub takes the nightly release, the hub and each device of that hub go to the nightly, with no
  question to the operator (R-789, OD-ROL-20). The channel is one for the hub, for each person who uses
  it and for each device (OD-ROL-22). The daemons follow the channel of their hub through the rollout of stage B (U6):
  a rollout already brings each machine to the version of its hub, in the steps and with the checks of ROL-023 to
  ROL-027. Task U16 adds the channel to the hub and to the rollout.
- A hub leaves the nightly for the current stable version. It does not undo a migration. Before the move, the hub
  tells the operator what the stable version does not support, by name (the functions and the data of the nightly
  migrations), and the move drops them (OD-ROL-21). ROL-012 permits this one move to a lower version. Task U16 builds
  the warning.
- The hub moves by the path that its kind has today: the pool for a hosted hub (R-189; the pool plan in the private
  repository must take the channel), the desktop application for the hub on the computer of the operator (ROL-020),
  and a person, by hand, for a self-hosted hub.
- Stage C is approved (R-895) and not built. No daemon replaces a hub yet (ROL-019, U10), and the value "Machines and hub" of
  OD-ROL-5 is not built.
- A failed hub image stops the stable release (OD-ROL-23): the stable feeds are not written until the hub image of
  the same commit is built and passes its smoke test. Task U15-required builds it.

### The version of a nightly (OD-ROL-24, task U17)

The operator decided that a nightly is not lower than the stable version that it comes after, so that the move from
stable to the nightly is an update under ROL-012 and ROL-041 (R-789). The scheme below is the design
of the session that wrote this section, under that decision; the operator did not select the form.

- **The form.** A nightly has the version `0.A.B-nightly.R`. `0.A.B` is the version that the next stable release
  will have: `deploy/bin/commit-version` of the count of the first line of `main` plus 1 (R-183, R-201). `R` is the
  number of the staging run (`GITHUB_RUN_NUMBER` of `staging.yml`). Example: with stable `0.8.35` on `main`, the
  nightly is `0.8.36-nightly.212`.
- **The order.** The rules of SemVer 2.0.0 Section 11: a version with a pre-release part is lower than the same
  version without it, and the numbers of the pre-release part compare as numbers. Thus
  `0.8.35 < 0.8.36-nightly.212 < 0.8.36-nightly.213 < 0.8.36`. A move from stable to the nightly is an update; the
  next stable release is higher than each nightly before it. When `main` gets more than one commit before the next
  promotion, the next stable version is higher than `0.A.B`, and the order stays correct.
- **What must change (task U17).** (1) `deploy/bin/commit-version` gets a form for the nightly. (2) The one parser of
  a version, `crates/release-record/src/version.rs` (the hub uses it), accepts only
  `MAJOR.MINOR.PATCH` today; it must accept the one suffix `-nightly.R` and order it as above, with one written form
  for each version (BLD-002). (3) An older daemon refuses a record whose version has a suffix, so the new parser must be
  in a stable release before a stable daemon can take a nightly record; a new `format` of the record (ROL-003) is not
  necessary when the field keeps its name. (4) The Tauri updater compares with SemVer and accepts the suffix; the
  bundle version of macOS (`CFBundleShortVersionString`) accepts only numbers, so the macOS nightly writes `0.A.B` there
  and the full version in `CFBundleVersion`, or the task finds and records the form that Tauri 2 writes.
  (5) The nightly feeds of B8l, now at `0.0.N`, move to the new form; the first new nightly is higher than each `0.0.N`.
  (6) The design specification text of the version (its release table, "derived from the first-parent commit count
  of `main`") gets the nightly form in the same task.
- **Build metadata** (`+…`) is not used: SemVer does not order it.

## The update of a hosted hub (OD-ROL-16: decided, R-189)

The operator, 2026-11-18, on the fact that a hosted hub has no update path and must be deleted and made again for a new image: "this also needs a better method". His words were typed in a side chat of the orchestrating session; they are relayed here. He selected no method that day. On a question card of the orchestrating session he then selected "B: volume, copy, replace" (R-189, 2026-11-18; relayed). This section gives the options, what the code of this repository shows, and what the decision adds.

Who owns what. The pool service in the private repository makes, replaces and deletes the container of a hosted hub; its method is its own plan. This repository owns what the hub program must permit: where a hub keeps its state, what a newer program does with an older database, and how a copy of the state is made. OD-ROL-16 is the decision for this repository. The pool plan takes its result.

What the code showed before U13 (`main` at `aae8831e`, read on 2026-11-18):

| Fact | Where | Effect |
| --- | --- | --- |
| A hub keeps each file of its state below one root: the database cluster, the vault key, the sealing keys (`data-keys/`), the sealed files, the state of the link with its key and its devices, the logs | `crates/anima-local-hub/src/folders.rs` | One volume at that root holds each thing that must stay. The pool gives the root with `--root` and `--socket-folder` (`arguments.rs`) |
| The programs of an installed hub are below the same root, in `programs/current` | The same file; `programs.rs` | With a volume at the root, a new image does not replace the programs unless the pool starts `run` from the programs of the image, or runs `install` at each start. The pool plan must say which |
| `install` on a hub that runs is an update: stop, replace the programs, start. It keeps the replaced programs. It refuses programs of a lower version unless `--step-back` is given | [local-hub.md](../procedures/setup/local-hub.md), `programs.rs` | The step that option A needs exists for a hub on a computer. It is not built for a container |
| The migrations go one way. The hub has 73 migration files and no file that undoes one. `anima-hub migrate` applies them at the start, as the owner role (R-016) | `crates/hub/migrations/`, `crates/hub/src/main.rs` (`migrate`) | After a new hub has started on a database, the way back to the older hub is a copy that was made before, or the rule ROL-034 |
| ROL-034 says that a migration only adds, so that the hub before it can use the database. No gate checks it: task U9 is not started | This plan | Today nothing proves that an older hub runs on a newer database. A way back that only starts the older image is not proved |
| A backup is `pg_dump` of the database, made while the hub serves. `restore` needs an empty database. The code says that a copy of the cluster folder while the server runs is not a backup | `crates/anima-database/src/backup.rs`, `main.rs` | A snapshot of the volume is a correct copy only when the hub is stopped, or when the provider makes it atomic and the database replays its log at the next start (`recovered` in `status`). A `pg_dump` beside it is the copy that this repository can check |
| The backup holds the database only. The vault key, the sealing keys, the sealed files and the key of the link are files beside it | `folders.rs` | A copy for a way back must hold the whole root, not only the dump. An export of option D that holds only the dump loses the keys, and a database without its vault key cannot be read |
| A hub refuses a database cluster of a different PostgreSQL major version, older or newer, before it reads it | `crates/anima-database/src/cluster.rs`, `startup.rs` | An image with a new PostgreSQL major version cannot start on the old volume. That one case needs a dump and a restore, with each method |
| The path `/var/lib/anima/hub` is not in this repository | `git grep` | It is the root that the pool gives. This repository does not fix it |

The options:

| Option | What it is | For | Against |
| --- | --- | --- | --- |
| A | The pool puts new programs into the container that runs: stop the hub, replace `programs/current`, start | The step exists for a hub on a computer (`install`). No new container, no new volume | The container is no longer what its image says: two hubs of one image can run different programs. A change of the base image, of a system library or of PostgreSQL does not arrive. The way back is the replaced programs on the same disk, and the database has already changed |
| B | The state of a hub is on a volume of its own. The pool makes a copy of the volume, replaces the container with the new image on the same volume, and checks the hub. It does this in steps: one hub, then the others | The container is always its image. The copy is the way back and does not depend on ROL-034. The steps are the rollout of this plan (ROL-023, ROL-026, ROL-027) at the pool. A hub keeps its link key, so its devices stay joined | The pool must hold one volume for each hub and one copy for each update. A copy must be of a stopped hub, or atomic. The first move of a hub that has no volume of its own is a migration of its own. The PostgreSQL case above stays |
| C | The hub updates itself from the release feed, as the desktop application does | No work of the pool for each update | The hub in a container must then replace its own programs: it needs a right that ROL-015 keeps away from the part that speaks to the network, and the container must never get the Docker socket (ROL-019). No image of the hub is published (OD-ROL-3 is deferred). Each hub of each person updates when it wants, with no steps and no copy first |
| D | Delete and make again, with an export before and an import after | No volume to keep. It is the method of today with one more step | The hub is away for the whole time. The import needs an empty database and each key file of the root. A fault in the middle leaves no hub. The address of the hub and its place on the link can change, so each device joins again unless the export holds the link key |

The operator selected option B (R-189). The check against the code: the facts agree with B, with three conditions, and R-189 carries them.

1. The copy is of the whole root, made while the hub is stopped or as an atomic snapshot, with a `pg_dump` in it that `anima-database` can check. The code does not accept a copy of a cluster that runs as a backup.
2. The way back is the copy. It is not the older image on the new database: the migrations cannot be undone, and no gate proves ROL-034 (task U9). When U9 exists, the older image on the same volume becomes a second, faster way back.
3. The programs run from the image, not from `programs/current` on the volume. If not, option B becomes option A without the pool knowing.

Not decided by R-189 (a recommendation of the session that wrote this section): build task U9 before the first update of a hub that holds the data of a person who is not the operator. Options A, C and D are not selected.

R-189 permits the operator to delete his own hub by hand for recreation at the next sign-in until option B is available. This permission is for his own hub. See the record of the operator’s hosted hub below for the later replacement.

What R-189 adds to this plan: the requirements ROL-053 and ROL-054 (in "Requirements", "The copy of a hub before its replacement") and task U13. Stage C (a hub on a server that a person runs) was deferred by R-139 and is approved by R-895; the same three conditions apply to it, and ROL-064 adds the update with no downtime.

What the pool plan must take. The pool service is in the private repository, and no session of this repository changes it. Its plan must take these points from this section:

1. One volume for each hosted hub, at the root that the pool gives with `--root`. Each thing that must stay is below that root: the database cluster, the vault key, the sealing keys, the sealed files, the state of the link with its key, the logs.
2. Before each update: stop the hub, make a copy of the whole root, and make sure that the copy holds a dump that `anima-database` can check (ROL-054 gives the command). A copy of a hub that runs is not a copy, unless the provider makes an atomic snapshot.
3. The programs of the hub run from the image, not from `programs/current` below the root (ROL-053). If not, a new image does not change the programs.
4. The way back is the copy on a new volume, with the older image. It is not the older image on the volume that the new hub has used: the migrations go one way.
5. The update goes in steps: one hub, a check that it answers and that its machines are connected, then the others (as ROL-023, ROL-026 and ROL-027 for machines).
6. A new image with a different PostgreSQL major version cannot start on the old volume. That case needs a dump and a restore, with each method.
7. A hub that has no volume of its own today needs one move first. For the hub of the operator the move is the deletion of the R-189 transition above.
8. A hub must keep its address and its link key through an update, so that its devices stay joined. A copy of the whole root gives that.
9. The way back uses the same root path and the same socket folder as the hub had. The URL files of the database are in the root and name the socket folder; a hub that gets a different socket folder does not reach its database (found by the test of task U13, 2026-11-19).
10. The commands are `anima-local-hub copy --root <root> --socket-folder <folder> --tree <tree> --to <new folder>` and `anima-local-hub check-copy <copy> --tree <tree>`. `copy` needs the programs of the image beside it, because it starts the database alone for the dump. It leaves out `programs/`, the lock files and the sockets. The copy holds every secret of the hub: its place must be as private as the volume.

Two facts of the pool of 2026-11-18, as the orchestrating session relayed them (not seen by a session of this repository): the image of a hosted hub is `anima-hub-2ba73005`; and the operator deleted his hub `h6opknk7w29jw56jqd0kc` that day (the pool answered 200). A new hub is made at his next sign-in, which he has not reported.

## Requirements

### One release, one version

- **ROL-001.** A release must give one version and one commit to each program of Anima: the
  desktop application, `anima`, `anima-hub`, `anima-daemon`, `anima-gateway` and `anima-link`
  (INS-002 says this for two of them).
- **ROL-002.** A release must publish `anima-daemon` for each target that a machine of the
  operator has, and the hub for each target that runs a hub. Decision OD-ROL-8 gives the list. (The part for the hub was deferred with stage C by R-139; R-895 approves it, with ROL-064.)
- **ROL-003.** Each target of a release must have one release record. The record gives the
  version, the commit, the target, and the name, the program, the size and the SHA-256 of each
  file. It also gives the lowest version that this release can replace (ROL-041).
- **ROL-004.** The hub must sign the release record after its checks of the files (BLD-064), with
  the version in the signature (as BLD-046). One signature then covers each file of the target.
- **ROL-005.** The release record and its files must be under `<target>/<version>/` of the
  release host (as BLD-060). There is no package manager channel (INS-008).

### How a release is fetched and verified

- **ROL-006.** The hub must read the release host at start and then each 4 hours (as UPD-001).
  A hub that cannot reach the release host must say so in the Updates section, with no dialog.
- **ROL-007.** The hub must verify the signature of the record and the size and the SHA-256 of
  each file before it offers the release. The public key must be in the program of the hub, not
  in its configuration.
- **ROL-008.** A daemon must get the record and its file from its hub, with its daemon token. It
  must not connect to the release host. MET-020 stays as it is. The hub must keep the files of
  the current release and of the release before it.
- **ROL-009.** The hub must tell a daemon only the version to get. It must never send an
  address, a path, a command or a file name.
- **ROL-010.** The machine must verify by itself. The part that replaces the program (ROL-015)
  must verify the signature of the record with the public key in the program, then the version,
  the target and the program name in the record, then the size and the SHA-256 of the file. It
  must not trust the part that did the download.
- **ROL-011.** If one check of ROL-010 fails, the machine must install nothing. It must report
  "Refused" with the cause, and continue with its version (as UPD-002).
- **ROL-012.** A machine must refuse a version that is lower than its own. The exceptions are
  its own previous version in a rollback (ROL-031), and the stable version of its hub when the hub
  leaves the nightly channel (R-789, OD-ROL-21).
- **ROL-013.** A file must name its program in the signed record. Thus a signed file of the
  desktop application cannot be installed as the daemon or as the hub.
- **ROL-014.** A hub that holds no signing key gets the releases of the Anima project in the same
  way. It cannot publish one (PRO-037, PRO-038, OD-W20).

### Who replaces a program

- **ROL-015.** The part of the daemon that speaks to the hub must not hold the right to replace a
  program file. A second unit of the same program must hold that right. It must have no network
  access. This is the same division as WDG-040 of the watchdog. The second unit is not a child of
  the daemon unit, and the daemon only asks for it: on Linux a path unit of systemd starts it. The
  second unit must run the last version that passed its check, never the file that it replaces
  (changed by the [U3 system-unit record](../research/updates/u3-system-unit.md), 2026-12-17, confirmed by R-899, because a second unit that ran the
  replaced file let a broken new version make the decision after a restart of the machine, and
  nothing rolled back; the form before ended at "the same division as WDG-040 of the watchdog.").
- **ROL-016.** The machine must replace a program file with one rename, so that a loss of power
  leaves the old file or the new file, never a part of one.
- **ROL-017.** The machine must keep the previous version of each program that it replaces. It
  keeps one previous version only.
- **ROL-018.** A release must not change a file that the daemon keeps (configuration, token,
  buffer) in a way that the previous version cannot read.
- **ROL-019.** On a server, the hub is a container. The second unit of the daemon on that machine
  must replace it: load the image, compare its digest with the record, start the hub, and keep
  the previous image. The container of the hub must never get the Docker socket. (Deferred with stage C by R-139; approved by R-895, with ROL-064.)
- **ROL-020.** A hub that runs as a background program on the operator's computer (S4) updates
  with the desktop application on that computer (UPD-003). A rollout must show it and must not
  replace it.
- **ROL-021.** A user installation of the daemon (MET-019) updates with the same checks. Its
  files belong to the user, so it needs no administrator password (as INS-009).

### The rollout

- **ROL-022.** The operator must be able to start a rollout with one press. The hub must write
  the start, each pause, each stop and each rollback to the audit log (LOG-005).
- **ROL-023.** A rollout must update in this order: the hub, then one machine, then the other
  machines in steps. Each step has at most a quarter of the machines, and at least one. (The part for the hub was deferred with stage C by R-139; R-895 approves it, with ROL-064.)
- **ROL-024.** While a step replaces a program of Anima on a machine, the watchdog of that
  machine must not restart that program (WDG-030).
- **ROL-025.** A policy must select the first machine: a machine that is connected, that is not
  the machine of the hub and that runs no job. The policy must be a pure function. The operator
  can select a different machine before the press.
- **ROL-026.** A step is good when each of its machines passes its check (ROL-029). The next step
  must start 10 minutes after a good step, not earlier.
- **ROL-027.** A rollout must stop when one machine rolls back or refuses the release. The
  machines that have the new version keep it. The operator can then continue, or roll back each
  updated machine with one press.
- **ROL-028.** A machine must not start its update while it runs a job, a build or a job of a
  runner. The operator can hold a machine: a rollout leaves a held machine out and says so. A
  machine that is set off for updates at the machine must stay off; the hub cannot set it on.

### The check after an update, and the rollback

- **ROL-029.** A new daemon passes its check when, in 3 minutes: it starts, it passes the checks
  of `anima-daemon doctor` (MET-023), the hub accepts one push from it, and the hub sees the new
  version.
- **ROL-030.** The decision to roll back must not depend on the new version. A new version that
  cannot start, or that stops, must be rolled back by the machine, also after a restart of the
  machine. The limit is 3 failed starts, or 3 minutes with no good check (R-115). The second unit of
  ROL-015 keeps the count in its own state on disk: each start of the daemon that ends with no good
  check is a failed start, and the 3 minutes are counted while the machine runs, also across a
  restart. The supervisor must not decide first: on Linux the daemon unit starts the daemon again
  after each exit (`Restart=always`) and has no start limit (`StartLimitIntervalSec=0`), and the
  second unit clears the failed state (`systemctl reset-failed`) before each start that it asks for
  (changed by the [U3 system-unit record](../research/updates/u3-system-unit.md), 2026-12-17, confirmed by R-899, because with `Restart=on-failure` a
  version that exits with status 0 stayed stopped like a stop by a person, and a unit at its start
  limit refused the start of the previous version; the form before ended at "(R-115).").
- **ROL-031.** A rollback must put the previous version back, start it, and report "Rolled back"
  with the cause. The hub must write an event with the severity Error and send a notification.
- **ROL-032.** A machine must try one version at most two times without the operator. After the
  second rollback, it waits for "Try again".
- **ROL-033.** Before the hub is replaced, the machine of the hub must make a database backup
  (DB-007) and must wait for its success. (Deferred with stage C by R-139; approved by R-895, with ROL-064.)
- **ROL-034.** The hub of a release must be able to use the database of the release after it. A
  migration in one release can add; it must not remove or change what the previous hub reads. A
  gate must run the previous hub on the new database.
- **ROL-035.** A new hub passes its check when, in 5 minutes: `anima-hub health` is good, the API
  gives the new version, and the hub accepts one push of a daemon. If not, the machine must start
  the previous image. The database stays as it is (ROL-034). (Deferred with stage C by R-139; approved by R-895, with ROL-064.)
- **ROL-036.** A release that cannot obey ROL-034 must say so in its record. A rollout of it
  needs a second confirmation that names the restore procedure. An automatic rollout must never
  take it.
- **ROL-037.** The hub and the daemon of a release must work with the daemon and the hub of the
  release before it. A gate must test each of the two pairs.
- **ROL-038.** While the hub restarts, the client must show "The hub is updating", with the time
  that it started. It must not show the error state of a lost hub (UI-030) for 5 minutes. (Deferred with stage C by R-139; approved by R-895, with ROL-064.)

### A machine that is not connected

- **ROL-039.** A rollout must not wait for a machine that is not connected. That machine leaves
  its step with the state "Waiting: not connected". The rollout can finish without it.
- **ROL-040.** When the machine connects again, the hub must tell it the version of the newest
  rollout that includes it. That can be newer than the version of the rollout that it missed. The
  machine then updates alone, with the same check and the same rollback. Its failure sends a
  notification and does not change a finished rollout.
- **ROL-041.** A machine must be able to go to the newest release directly. If a release cannot
  replace a version, its record says so (ROL-003), and the hub gives the releases between them in
  order.
- **ROL-042.** The hub must keep the push route and the update route of a contract version while
  one enrolled machine last reported that version. Before a hub update that removes a contract
  version, the client must name the machines that the new hub cannot update.
- **ROL-043.** A machine whose daemon token ended while it was not connected (MET-013) cannot get
  an update. Its state is "Enrol again".
- **ROL-044.** A daemon that was installed before this function has no update function. Its
  state is "Needs a manual installation". One installation by hand, or by the desktop application
  on its own computer, gives it the function.
- **ROL-045.** If the hub stops while a machine is in its check, the machine rolls back
  (ROL-030). That is safe. The hub must then give that machine the update one more time.

### Automatic update

- **ROL-046.** The setting "Update automatically" must have three values: "Off", "Machines" and
  "Machines and hub". The default is "Machines and hub" (changed by R-895 and R-897; the form of R-895: "The default is \"Machines\"."; the first form: "The default is \"Off\"."). The operator can set it to "Off". (The part for the hub was deferred with stage C by R-139; R-895 approves it, with ROL-064.)
- **ROL-047.** With the setting on, the hub must start a rollout by itself when it has verified a
  new release (ROL-007). The rules of the rollout stay the same, but the wait after the first
  machine is 1 hour.
- **ROL-048.** The operator can set a window for automatic rollouts, as a rule with fields
  (MW-004). An automatic rollout must start a step only in the window.
- **ROL-049.** An automatic update of the hub must start in the window of ROL-048 and must not wait
  for live sessions: the previous hub keeps them (ROL-064). It must not start while a build runs on
  the hub; then it waits for the end of the build (changed by R-895; the form before: "An automatic
  update of the hub must start only when no session is live and no build runs. If that does not
  occur in the window, the hub waits for the next window."). (Deferred with stage C by R-139; approved by R-895, with ROL-064.)
- **ROL-064.** An update of a hub must not stop the hub for its clients and its machines (no
  downtime). The new hub must start beside the previous hub, on the same state, after the copy of
  ROL-054. The copy is made from an atomic snapshot or from a dump of the running hub with the key
  files, so the hub does not stop for it (R-189, condition 1, permits an atomic snapshot). When the
  new hub passes its check (ROL-035), each new connection must go to the new hub. The previous hub
  must take no new connection, must keep each live session (the tunnel of a remote desktop, a
  terminal or files) until it ends or for 24 hours, and then stop. At the switch it must close each
  other connection that it holds after its request, also the kept-alive connections and the GraphQL
  subscriptions, so that the client opens them again to the new hub (changed by the U21 record,
  2026-12-17, because a subscription on the previous hub shows only what that hub writes; the form
  before: "must keep each live session and each connection that it holds until it ends or for 24
  hours, and then stop"). Until it stops, the way back is to send new connections to
  it again; after it stops, the way back is the copy (R-189, condition 2). The address and the link
  key of the hub must not change. One front door, in front of the two hubs, holds the address and
  the link and gives each new connection to the hub that serves now. Two versions use one database at
  the same time, so ROL-064 needs ROL-034 and ROL-037, and their gates (task U9), before its first use.
  A release that cannot obey ROL-034 (ROL-036) must use the update with a stop, and the client says
  so (ROL-038). ROL-064 applies to a hosted hub (the pool plan in the private repository must take it)
  and to a hub on a server (stage C). A hub on the operator's computer stops with the desktop
  application (ROL-020); the app restarts by itself only when that hub has no live session (UPD-003).
  Approved (R-895). Not built. Task U21 measured the front door
  ([U21 record](../research/updates/u21-front-door.md)); ROL-065 to ROL-070 and tasks U22 to U27 follow from it.
- **ROL-050.** An automatic rollout that stops (ROL-027) must send a notification. It must not
  start again for the same release without the operator.

### What the hub records and shows

- **ROL-051.** The daemon must report with each push its release version, the commit that it was built
  from, its architecture and whether it can update itself (the update function of ROL-015). A daemon
  that was built with no release version (no `ANIMA_VERSION`) must report that its version is unknown,
  not `0.1.0`. The hub must keep these facts for each machine, and its own version, and give them
  through the API (changed by R-897, which approves the change of K8, CON-001; the form before: "The
  daemon must report its version with each push.").
- **ROL-052.** The hub must write one event for each machine that updates, rolls back or refuses.
  The actor kind of a rollout from the press is User. The actor kind of an automatic rollout is
  Hub (LOG-013). An API key must not start a rollout (OD-ROL-9).

### The copy of a hub before its replacement (R-189)

- **ROL-053.** A hub must keep each file of its state below one root, and its programs must be
  able to run from a place that is not below that root. A test must prove the two parts. (True
  in the code of 2026-11-18; not stated and not tested before.)
- **ROL-054.** One command must make a copy of the whole root of a stopped hub, with a dump of the
  database in it, and one command must check a copy: each part is present and the dump can be
  read. The command must refuse a hub that runs. It must write no key and no secret to its output.

### The update with no downtime: what the hub program needs (U21; not approved)

From the [U21 record](../research/updates/u21-front-door.md) (M1 to M13 are its measurements). The session of
task U21 proposes these requirements so that ROL-064 (R-895) can be built. They are not approved (PLN-007);
tasks U22 to U27 build them after a ruling.

- **ROL-065.** Approved (R-896). Only one hub process at a time may run the background work of the hub: the
  check scheduler, the metrics collector, the notification dispatcher, the reminders, the daily jobs, the
  lease sweeps, the certificates, the VPN reader and the other loops of `upkeep::spawn`. The hub that holds
  one lock in the database (a PostgreSQL session advisory lock on a connection of its own) runs them. A hub
  that does not hold it runs none of them and tries again. When the process of the holder ends, the database
  frees the lock. At the switch the previous hub stops its loops and frees the lock, and then the new hub
  takes it. Reason: with two hubs, each hub probed a slow check in each interval (M4).
- **ROL-066.** Approved (R-896). Each live session row must name the hub process that holds its tunnel, and that
  process must renew a lease in the database. A hub that starts must end only the rows of a process whose
  lease ended. An end of a session that the operator asks for on one hub must reach the process that holds
  the tunnel. A change of a session that the previous hub writes must reach the subscribers of the hub that
  serves now. Reason: a hub that starts ends each live session row today, also the rows of a hub that runs
  (M2), and the bus of live updates is in one process (M5).
- **ROL-067.** Approved (R-896). The hub must have a hand-over mode. In it the hub stops accepting connections,
  closes each request connection after its request, closes each GraphQL subscription with the WebSocket code
  1012, gives no new session ticket, keeps each session tunnel until it ends or for 24 hours, frees the lock
  of ROL-065, and then stops. The time comes from the clock of the hub, as a parameter. Only the owner of the
  hub root can start the mode. The client and `anima` must connect again after the code 1012, and must start a
  session again one time when the hub refuses its ticket during a hand-over; a ticket stays in the memory of
  the hub that made it (API-009). Reason: today a stop ends each session and each subscription at once,
  with the code 1006 (M7), and a ticket of the previous hub is not known to the new hub.
- **ROL-068.** Approved (R-896). `anima-local-hub` must be the front door. It must hold the listening socket of the
  address of the hub and give it to the hub that serves, so that the peer address stays true (NET-002) and TLS
  stays in the hub (SEC-007). It must switch the link with an atomic rename of the socket of the new hub onto
  the target path of `anima-link`, so that the link and its key do not change. It must start the new hub beside
  the previous hub with a private check address, run the check of ROL-035 there, and switch only when the
  check passes. While the previous hub runs, it must be able to switch back. A hub must not replace a socket
  that it did not make. Reason: the rename and the hand-over of a listening socket switched with no failed
  connection (M9, M10); a proxy hides the peer address; a second hub on the same socket path takes the link at
  its start, before its check (M8). Where the front door of a hub on a server is: OD-W66.
- **ROL-069.** Approved (R-896). A migration of a release for the update with no downtime must take only short
  locks. Its gate (U9) runs the migration while the previous hub serves, and fails when an answer of the
  previous hub waits more than 1 s. A release that cannot obey this uses the update with a stop (ROL-036).
  Reason: a lock of 3 s stopped the answers of the previous hub for 2994 ms (M12).
- **ROL-070.** Approved (R-896). An older hub must be able to start on a database that a newer hub migrated, when
  the newer release obeys ROL-034. `migrate` must accept a ledger row of a newer release that obeys ROL-034,
  and must refuse each other row that it does not know. Reason: `migrate` refuses each row that it does not
  know, and `anima-local-hub` runs it before each start of the hub, so the previous hub cannot start again
  after the switch (M13), and the second way back of R-189 (condition 2) does not work.

### From the all-in-one sweep (2026-11-28; not approved)

From the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault; checked against `origin/dev` at `9491da4dd`). ROL-055 to ROL-060 are approved as changed (R-638, OD-ROL-18 option D, 2026-12-02), except the ramp and the time of observation of ROL-057, which wait. They are not built. Two of them change approved rules: ROL-058 changes what counts as a try of ROL-032, and the ramp of ROL-057, if a later ruling approves it, changes ROL-023, ROL-026 and the numbers that R-139 fixed for the first version (OD-ROL-6).

- **ROL-055.** Approved (R-638, OD-ROL-18); it is built with stage C. Before an update of the hub, the client must show a report of readiness: pass, warning or blocked, with the reason of each line. When a line is blocked, the update button is off. (The part for the hub waits for stage C, R-139.) Source: rcourtman/Pulse@e6d4b3a `internal/api/update_readiness.go:15-60,167-245` (MIT, port).
- **ROL-056.** Approved as changed (R-638, OD-ROL-18). Each path that restarts the daemon or the hub (an update, and a restart that the operator asks for) must first drain: it starts no new job and waits for the running jobs before the restart. The watchdog does not restart the daemon (WDG-030), so it is not such a path. For an update, ROL-028 is this rule: a machine does not start its update while it runs a job, a build or a job of a runner. For a restart that the operator asks for, the wait has a limit that the task sets; at the limit, the restart does not occur, and the client names the jobs that still run, so that the operator can wait or stop them. Sources, ideas only, because neither drains: Thin-Remote/thinr-agent@4d53265 `src/thinr/extensions/updater.cpp:356-518` (MIT; it refuses a second update, and puts off an automatic update while a session is open); the update command of runtipi/cli@71097f4 `internal/commands/update.go:16-71` (GPL-3.0; it refuses a jump of a major version).
- **ROL-057.** Approved in part (R-638, OD-ROL-18). Approved: the operator can freeze all rollouts (no new step of any rollout starts; the "Pause" of the section "In the client" is for one rollout) and can stop one release on each machine (each machine on it rolls back, ROL-031). Not approved, and left for a ruling after the first version, because R-139 fixed the numbers of OD-ROL-6 for it: the release record can give a time of observation and a ramp, where a step takes the machines whose hash of the machine identifier is below a fraction. That ramp would change ROL-023 and ROL-026. Source: Thin-Remote/thinr-agent@4d53265 `src/thinr/update/manifest.cpp:77-117`, `scripts/release/freeze.sh` and `scripts/release/panic.sh` (MIT, port); the canary of Termix-SSH/Plugin-Operations-Center@998521b `src/backend/rollouts.ts:31-34,156-170` (Apache-2.0, idea).
- **ROL-058.** Approved as changed (R-638, OD-ROL-18). A rollback must keep its cause. A rollback after a loop of crashes or a failed check (ROL-030) counts as one of the two tries of ROL-032, and after the second the machine waits for "Try again" (ROL-032 stays). A rollback or a refusal whose cause is a stop of the hub during the check (ROL-045) or a fault of transport (a download that failed, a hub that did not answer) does not count as a try: the hub gives the version again. So a stop of the hub does not mark a good release as bad. Today the hub counts each rollback (`crates/hub/src/fleet/rollout/instruction.rs`), and a stop of the hub during the check gives the same cause as a bad daemon (`NoCheck` in `crates/daemon-core/src/wire/update.rs`). The daemon sends the cause in its push as a code of a closed list (contract K8), which needs a ruling on the change of the contract first (CON-001). This changes ROL-032 only in what counts as a try. Source: Thin-Remote/thinr-agent@4d53265 `src/thinr/update/watchdog_core.hpp:11-68` and `src/thinr/update/poll_schedule.hpp:22-29` (MIT, port); there, only a missed deadline is tried again after 24 hours.
- **ROL-059.** Approved as changed (R-638, OD-ROL-18). An automatic rollout must not replace the link of a machine while a live session goes through the link. The machine waits until the session ends. When the window of ROL-048 ends first, the machine waits for the next window. A rollout that the operator starts is not held by this rule. Source: Thin-Remote/thinr-agent@4d53265 `src/thinr/extensions/updater.cpp:394-401,455-461` (MIT, port); there, only an automatic update waits, and it looks again each 10 minutes (`src/thinr/update/poll_schedule.hpp:22-23`).
- **ROL-060.** Approved (R-638, OD-ROL-18). Before each release, a test must load a hub with many simulated daemons (for example 1,000) and record the time of a push and of the device list (DEV-001). It also gives the size of a host of the shared pool. Source: fleetdm/fleet@99425786d `cmd/osquery-perf/README.md:1-50` (MIT, idea). A bet of the all-in-one sweep (fleet-fleetdm-19).
### The lowest client version, and agents during a rollout (proposed)

Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers,
item 29). ROL-061 and ROL-063 are approved as changed (R-561, OD-ROL-19 option D,
2026-12-02). They are not built. ROL-062 is withdrawn before approval.

- **ROL-061.** The hub must give in its API the lowest version of the desktop application and of
  `anima` that it serves. The value is a constant of the program of the hub, and only a release that
  breaks an older client raises it. A client can read it before the sign-in, through a request that
  an older client can still make, so that a client whose other requests fail learns that it must
  update. It is a new field of K1, so a ruling on the change of the contract comes first (CON-001).
  Approved as changed (R-561, OD-ROL-19). What a client below that version shows is
  UPD-015 of the design specification Section 3.9 and, for `anima`, CMD-042 of
  [cli-mcp-plan.md](cli-mcp-plan.md) (both approved as changed, R-604, OD-68). RLS-009 of
  [release-four-platforms.md](../proposals/release-four-platforms.md) is a related rule: it is a
  window of compatibility for a mobile application, not a lowest version. Source:
  juanfont/headscale@00822e6 `hscontrol/capver/capver_generated.go:88-93` (BSD-3-Clause; an idea: a
  constant lowest version in the program).
- **ROL-062.** Withdrawn before approval (2026-11-28): the notice of a web page that is older
  than its hub is client behaviour, now UPD-016 of the design specification Section 3.9 (R-604, OD-68).
- **ROL-063.** The confirmation of a rollout must give, for each machine, the number of agent turns
  that run on it, and must say that the update does not stop them: the holder keeps them, and the
  old holder keeps its agents until their turns end (THR-113 of
  [agent-threads.md](../proposals/agent-threads.md)). The hub counts them from the summaries of
  agent threads that it already has (K8 Section 4.1, the state `working`), with no new call to the
  machine; a thread of an excluded repository is not counted (AIS-008). A machine whose holder is
  older than its new daemon shows that only after K8 gets a field for it, which needs a ruling on
  the change of the contract (CON-001): today only the machine knows it. Approved as changed
  (R-561, OD-ROL-19).

Evidence. No requirement of this plan or of the design specification gives a lowest client
version (a search of `docs/spec`, `docs/plans` and `docs/proposals` at 9491da4dd). The daemon update does not stop a
turn: the holder survives it (THR-113), and the test
`th98_an_older_holder_is_named_kept_while_a_thread_runs_and_replaced_after`
(`crates/daemon/tests/it/threads/holder_update.rs:33`) proves that an older holder is kept while
a thread runs. Thus "update only when no turn runs" is built for the daemon and is not proposed
here. For the hub, "no session live" is already ROL-049 (changed by R-895: the previous hub keeps live sessions, ROL-064). Sources:
Agent Orchestrator keeps a lowest desktop version and asks for an update below it
(`frontend/src/main/desktop-version-floor.ts@e04c206:1-30`; Apache-2.0; an idea: it reads the
version from a file on GitHub, and here the hub gives it); HumanLayer counts the
sessions that an upgrade affects
(`apps/riptide-ui/src/hooks/live-queries/useUpgradeAffectedSessionCount.ts@fb899cd:6-12`;
Apache-2.0; an idea). A port keeps the licence and the notice of its source.

## In the client

The build order is CMD-030: the hub API, the `anima` command, permitted MCP reads, then the client. OD-ROL-9 excludes agent/API-key start, stop and rollback; these are not default-off MCP tools. This table describes approved Stage B machine updates only. Stage C hub-first ordering and hub-restart controls are deferred by R-139 and OD-ROL-4/5, not instructions for U7. The setting "Update automatically" has three values (R-897); "Machines and hub" acts as "Machines" until stage C.

| Place | What the operator sees |
| --- | --- |
| Navigation | One banner with `role="status"`, as UPD-004: "Anima 0.3.0 is available for 7 machines", with the button "Review update". A rollout in progress shows in the "running now" area (PRO-026). |
| Settings, Updates (SET-006) | The row of the desktop application stays. A new group "Machines" shows the available daemon version, the versions in use ("5 machines have 0.2.4. 2 machines have 0.2.3.") and the primary button "Update machines". |
| The confirmation | One sheet before the rollout starts. It gives the first machine by name, then the remaining steps, and the disconnected-machine count: "2 machines are not connected. They update when they connect." It does not offer to restart the hub. The operator can change the first machine here. |
| A rollout in progress | The steps in order, each with its machines and their states. The time to the next step. The buttons "Pause" and "Stop". After the end, one summary line, for example "Done. 2 machines wait." |
| The list of machines | One actionable row for each machine: the name, the version and the state in words, never as a colour only: "Up to date", "Update available", "Waiting for its step", "Updating", "Checking", "Waiting: not connected", "Rolled back" with the cause, "Refused" with the cause, "Held", "Set off at the machine", "Needs a manual installation", "Enrol again". Row actions: "Update now", "Roll back", "Hold". |
| The hub row, local hub | "The hub updates with the application on this computer" (ROL-020), with no button. |
| Automatic update | A segmented control "Off", "Machines", "Machines and hub" (R-897; the default is "Machines and hub"), and the window. The control saves at once (SET-005); the fields of the window save together with "Save changes". |
| Devices page and device detail | The Overview shows "Daemon 0.2.4", with "Update available" as a link to the Updates section. "Rolled back" puts the device in "Needs attention" (DEV-026), and the reason sentence of DEV-020 gives the cause. The Logs tab has the events of ROL-052. |
| While the hub restarts | Stage C presentation (ROL-038, approved by R-895); only for an update with a stop (ROL-064); not part of U7. |
| `anima` and MCP | `anima update status`, `start`, `pause`, `stop`, `rollback`, `hold`. MCP may read status. Start, stop and rollback have no MCP tool and refuse API keys (OD-ROL-9, INT-003). Any other tool must obey the exclusions of the CLI/MCP plan; this row grants no additional authority. |

## What depends on unfinished work

| Dependency | State today | Effect |
| --- | --- | --- |
| Signed releases: the first release (tasks R5 to R7 of [projects-and-builds-plan.md](projects-and-builds-plan.md)) | In progress: see the release record in [releases.md](../procedures/releases.md). OD-16 to OD-18 are open. | U2 needs a public release with signed daemon records. The daemon packaging job has run. Signing and publication of those records still need evidence. |
| The builder | It builds the desktop application only, from a fixed recipe (OD-W16), for two targets. The general builder (group A) is not started. | The GitHub release workflow packages the daemon on macOS and Linux (U2). A published hub image belongs to deferred stage C. |
| A builder for each target (BLD-003) | `linux-x86_64` and `darwin-universal` only | A machine of a different target, for example Linux on ARM, gets no daemon file (OD-ROL-8). |
| The local hub bundle (ROL-020) | The desktop workflow builds the local hub programs. See [local-hub.md](../procedures/setup/local-hub.md) for install and replacement. | A hub installed on the operator’s computer gets its programs from the desktop application. |
| A change to K8, which is frozen (CON-001) | Section 8 approved by R-139 and merged (U4). The wire types are merged (U6-wire). | U6 must serve the update routes and act on the messages. |
| A ruling number for OD-W10, which changes R-115, and a change to MET-002 | R-160 (2026-11-18) is the ruling for OD-W10. R-139 gives the change to MET-002 for the update | The daemon replaces a program on the machine. MET-002 permits it to write only its configuration, its token and its buffer. |
| The hub on the VPS is built there from source | No image is published | ROL-019 needs a published image and a program on the VPS with the Docker right. The first installation of that program is a change to the VPS (VPS-005). |
| The restore procedure (FND-006, work plan tier 1) | Proposal, not written | It is the last way back when the hub cannot roll back (ROL-036). Decision OD-ROL-4 puts the hub after it. |
| The isolation design and the security review (tasks W2 and S) | The owning work-route plan records W2 acceptance (R-467). That is not proof of daemon-update privilege separation. | U11 reviews Stage B under ROL-010, ROL-015 and ROL-030. ROL-019 remains deferred with Stage C. |
| The gates for ROL-034 and ROL-037 | They do not exist | Without them, a rollback of the hub and a rollout that stops in the middle are not safe. |
| The watchdog ([watchdog.md](../proposals/watchdog.md)) | Proposal | ROL-024 applies only when the watchdog exists. This proposal does not need the watchdog. |

The key is a larger risk after this proposal. R-117 accepted that a hub that holds the updater
key can sign an application that an installed application trusts. With this proposal, the same
key signs a program that runs on each machine, and on some machines with the right to replace
programs. The operator must accept this again, or select a second key (OD-ROL-2).

## Conflicts with text that exists

| Text | Says | This proposal |
| --- | --- | --- |
| MET-002 | The daemon writes only its configuration, token and buffer files | Add its own program files, through the second unit (ROL-015). |
| R-115, "Later, not yet spec" | Signed daemon self-update with rollback after 3 failed starts | This proposal is that specification (ROL-030). |
| K8 | Three requests; the push answer is empty | See "What depends on unfinished work". |
| MET-020 | The daemon connects only to the hub | Kept (ROL-008). |
| Design specification Sections 3.9 and 3.10 | A release is the desktop application | Add the daemon, the hub and the release record (ROL-001 to ROL-005). The `UPD` requirements stay. |
| BLD-069, Section 3.9 "Rollback" | The hub writes no lower feed; a rollback is a manual write | Kept. A rollback of a machine uses its own previous version (ROL-017), not the feed. |
| INT-003 | The calls that an API key must not make | Add the start of a rollout (OD-ROL-9). |
| SET-006 | The Updates section shows the version of the application | Add the group "Hub and machines". |
| `deploy/README.md` | The operator builds and starts the hub by hand | That path must stay and must work beside ROL-019. |
| VPS-005 | No change to the VPS without the operator's confirmation in chat | The rule is for agents that build Anima. A press in the client is the operator's own act. An automatic update of the hub needs a ruling that the setting is that confirmation. |

## Open decisions

| Number | Decision | Recommendation | Result |
| --- | --- | --- | --- |
| OD-ROL-1 | Where a daemon gets its files: from its hub, or from the release host | From its hub (ROL-008). MET-020 and the VPN rules stay, and a machine with no internet access can update. | Decided (R-139): from its hub. |
| OD-ROL-2 | The signing key: the updater key of UPD-012 for each program, or a second key for the daemon and the hub | One key in the first version, with the program name in the signed record (ROL-013). It is one key to keep safe and to back up. A second key is correct if the operator wants a limit on the risk of R-117. | Decided (R-139): one key, with the program name in the signed record. OD-ROL-15 asks where the key is. |
| OD-ROL-3 | The form of the published hub: an image file on the release host, an image in a registry, or a build from source on the machine of the hub | An image file on the release host, with its digest in the signed record. GitHub is not in the release path (R-107), and a build from source is slow and needs the tools on the VPS. | Decided (R-541) for manual updates: a versioned Docker archive and SHA-256 file on GitHub Releases. Stage C automatic self-hosted replacement stays deferred (R-139). |
| OD-ROL-4 | The order of the build | Three stages. A: the versions show (ROL-051). B: the machines update with one press. C: the hub joins, after the restore procedure (FND-006) is written. Until C, the hub row shows the command for an update by hand. | Decided (R-139): stages A and B. Stage C is deferred. The hub row shows that the pool, the application or the person updates the hub. |
| OD-ROL-5 | The values and the default of the automatic update | "Off" by default. "Machines" in stage B. "Machines and hub" only in stage C. | Decided (R-139): "Off" by default, and "Machines". The value "Machines and hub" is not built. Changed by R-895 (operator, 2026-12-17): the default is "Machines", and "Machines and hub" is approved with stage C. |
| OD-ROL-6 | The numbers: a quarter for each step, 10 minutes between steps, 1 hour after the first machine of an automatic rollout, 3 minutes and 5 minutes for the checks | As written. Fixed in the first version. | Decided (R-139): as written. |
| OD-ROL-7 | Who selects the first machine | The policy, and the operator can change it in the confirmation (ROL-025). | Decided (R-139): the policy, and the operator can change it. |
| OD-ROL-8 | The targets of the daemon and the hub | **Decided (operator, 2026-11-16): no Linux machine on ARM is in use ("don't have any").** The daemon: `linux-x86_64` and `darwin-universal`. The hub: `linux-x86_64`. Add a target only when the operator has such a machine and a builder for it (ETH-009). | Decided (operator, 2026-11-16). |
| OD-ROL-9 | Can an API key or an AI agent start, stop or roll back a rollout? | No. Add those calls to the list of INT-003. A key can read the state. | Decided (R-139): no. A key can read the state. |
| OD-ROL-10 | Does a machine that has "Takes work" off (USE-004) get updates? | Yes. The update has its own switch at the machine (ROL-028). If not, a machine that takes no work keeps an old daemon. | Decided (R-139): yes. |
| OD-ROL-11 | What a rollout does when it stops: only stop, or also roll back each updated machine | Only stop (ROL-027). The updated machines passed their check. The operator has "Roll back" for one and for all. | Decided (R-139): only stop. |
| OD-ROL-12 | A release whose database change the previous hub cannot read | Forbid it in the gates (ROL-034). Permit an exception that the record names, with a second confirmation and no automatic rollout (ROL-036). | Decided (R-139): forbidden in the gates, with the exception that the record names. |
| OD-ROL-13 | On a computer that has the desktop application, who updates the daemon: the rollout, or the application when it updates itself | The rollout only. The application installs the daemon only when the computer has none (MET-019). Two updaters for one program can roll each other back. | Decided (R-139): the rollout only. HMD-055 and R-437 later approved bundled daemon replacement at app start. How the two paths will work together remains part of U6. |
| OD-ROL-14 | Is the desktop application part of a rollout? | No. UPD-001 to UPD-006 stay. The application installs with no prompt and waits for "Restart to update". | Decided (R-139): no. Changed by R-895 (operator, 2026-12-17): the application is still not part of a rollout, but it no longer waits for "Restart to update": it restarts by itself when the computer is idle (UPD-003 of the design specification). |
| OD-ROL-15 | The operator's hub on the VPS holds the updater key and signs each release (R-117). When the operator uses only a hosted hub (R-130), which place holds the key and signs? The options A to E, with their risks, are in [release-four-platforms.md](../proposals/release-four-platforms.md) Section 5: (A) the VPS hub stays; (B) a small server that only makes releases, apart from the pool; (C) a server of the pool or a hosted hub; (D) the account service; (E) the computer of the operator. | Version 2 recommended keeping the VPS hub until a different design was approved. | Decided. R-158 selected a separate release server. R-173 moved signing to the workflow and R-193 withdrew the server (OD-W34). R-194 leaves the VPS key in place for now. |
| OD-ROL-16 | A hosted hub has no update path: for a new image the pool deletes it and makes it again. The operator (2026-11-18): "this also needs a better method". Which method must the hub program of this repository support? The options A to D, with what the code shows, are in "The update of a hosted hub": (A) the pool puts new programs into the container that runs; (B) the state of a hub is on a volume of its own, the container is replaced, with a copy before each update and a rollout in steps; (C) the hub updates itself from the release feed; (D) delete and make again, with an export and an import. | B, with three conditions: the copy is of the whole root of a stopped hub or an atomic snapshot, with a `pg_dump` that can be checked; the way back is the copy, because the migrations go one way and no gate proves ROL-034 (task U9); the programs run from the image and not from the volume. | Decided (R-189, operator, 2026-11-18: "B: volume, copy, replace"), with the three conditions. Until it exists he deletes his own hub by hand. ROL-053, ROL-054, task U13. |
| OD-ROL-17 | A machine that is connected and busy (it runs a job, a build or a job of a runner) does not start its update (ROL-028). Does its step wait for it? ROL-039 lets a step go on only without a machine that is not connected. | Yes, the step waits, with no limit, and the client shows that machine as the one that the rollout waits for; the operator can hold it, and a held machine leaves the step. A limit of time would update the other machines while one machine still has the old daemon and nobody decided that. Built this way in task U5; a different answer changes one line of `progress.rs`. | Decided (R-733, operator, 2026-12-04: "A"): the step waits with no time limit, as built in U5. The client shows the machine that the rollout waits for; the operator can hold it, and a held machine leaves the step. |
| OD-ROL-18 | Do you approve ROL-056 to ROL-060 now, and ROL-055 with stage C? From the all-in-one sweep of 2026-11-28. | Yes. A stop of the hub must not mark a good daemon release as bad, and an update must not stop a build in its middle. | Decided (R-638, operator, 2026-12-02: "d"): yes, as changed. ROL-055 with stage C and ROL-060 as written. ROL-056 without the watchdog, and at its limit no restart. ROL-057: the freeze and the stop now; the ramp and the time of observation wait, because R-139 fixed the numbers for the first version. ROL-058: a rollback caused by a stop of the hub or a fault of transport is not a try of ROL-032, "Try again" stays, and the cause goes in the push after a ruling on K8. ROL-059: the link only, automatic rollouts only, and the next window. |
| OD-ROL-19 | Which of ROL-061 and ROL-063 (the agent multiplexer sweep of 2026-11-28) does this plan take? ROL-062 is withdrawn: its client part is UPD-016 of the design specification. (A) both; (B) ROL-063 only; (C) none. | (A). ROL-061 is the hub field that UPD-015 of the design specification needs (OD-68). ROL-063 uses facts that the daemon already has, and tells the operator that a rollout does not stop agent work. The lowest version is a new field of the hub API in K1, which needs a ruling (CON-001). | Decided (R-561, operator, 2026-12-02: "D"): both, as changed. ROL-061: the lowest version is a constant of the program of the hub, raised only by a release that breaks an older client, and a client can read it before the sign-in through a request that an older client can still make; the ruling on K1 comes first. ROL-063: the hub counts from the summaries of K8 Section 4.1 that it already has, without excluded repositories; the line of an older holder waits for a field of K8 and its ruling. |
| OD-ROL-20 | R-790: when one device of a hub takes the nightly release, the hub and each device go to the nightly. Does the hub move with no question, or does it ask the operator first? (A) No question: the first nightly device moves the hub and its fleet. (B) The hub asks the operator, in the client and in `anima`, and shows the devices that will move. (C) The hub moves only when the operator sets the channel of the hub; a nightly device on a stable hub shows that the hub is stable. | B, recommended by the session that wrote this row: a channel move replaces the hub and each daemon, and the migrations of the database go only forward (OD-ROL-21). | Decided (R-789, operator, 2026-12-09): A. The hub moves by itself, with no question, when one device takes the nightly. |
| OD-ROL-21 | How does a hub and its fleet go back from the nightly to stable? The migrations go one way (see "The update of a hosted hub"), and a nightly hub can have migrations that no stable hub has. (A) The hub stays on the nightly until a stable release holds each of its migrations, then it moves at the next stable version. (B) The way back is the copy of ROL-054 that was made before the move to the nightly, and the changes after the move are lost. (C) No way back: a hub that went to the nightly stays on the nightly. | A, recommended by the session that wrote this row, with the copy of B before each move to the nightly as the way back after a fault. | Decided (R-789, operator, 2026-12-09): the hub goes to the current stable version, and what the stable version does not support is dropped. The hub warns the operator first and names what it drops. No migration is undone. |
| OD-ROL-22 | A hub that more than one person uses. One person takes the nightly release on one device; the channel of the hub then changes for each person and each device. (A) Each person can move the hub. (B) Only an owner or an administrator of the hub can move it; the other persons see the channel. (C) A hub of more than one person stays stable. | B, recommended by the session that wrote this row. | Decided (R-789, operator, 2026-12-09): each thing moves together. One channel for the hub, each person who uses it and each device. |
| OD-ROL-23 | A proposal of the session, not of the operator. The stable hub image job (`release.yml`, then `hub-image.yml`, U15) failed in 0.8.31, 0.8.32 and 0.8.34, and the stable desktop application still went out, so the application was ahead of the hub. Must a failed hub image stop the stable release? (A) Yes: the stable desktop feeds are not written until the hub image of the same commit is built and its smoke test passes. (B) No: the jobs stay separate, as today; B8u and its check on `dev` find the fault before the release. | A, recommended by the session: an application that needs a field of a newer hub shows "This hub is older than this application" on each hub that cannot get that hub. | Decided (R-789, operator, 2026-12-09): A. A failed hub image stops the stable release. Task U15-required. |
| OD-ROL-24 | The nightly versions are `0.0.N`, lower than the stable `0.8.N` (R-764 leaves them open). A rollout refuses a lower version (ROL-012, ROL-041), so a daemon cannot go from stable to the nightly, and the lowest client version of ROL-061 compares across channels. (A) The rollout compares versions only inside one channel; a channel move is its own instruction, with the version of the hub. (B) The nightly gets versions above the stable versions (for example the next stable version with a suffix). | A, recommended by the session that wrote this row: it keeps the version of R-183 for stable and needs no change of the nightly feeds. | Decided (R-789, operator, 2026-12-09): a nightly is not lower than the stable version before it. The form `0.A.B-nightly.R` is the design of the session (section "The version of a nightly"). Task U17. |
| OD-ROL-25 | A person stops the daemon (`systemctl stop`) during the check of a new version. The second unit of ROL-015 survives the stop. What must it do? (A) Put the previous version back and leave the daemon stopped; the stop is not a try of ROL-032. (B) Keep the new version, leave the daemon stopped, and continue the check at the next start. (C) Put the previous version back and start it. | A, recommended by the session of U3: a stop by a person stays stopped (as WDG-025), and the machine keeps a version that passed its check. The U3 prototype does A, but counts the stop as a try; U6 must not count it (as ROL-058). | Decided (R-899, operator, 2026-12-17): (A). The second unit puts the previous version back and leaves the daemon stopped; the stop is not counted as a try (ROL-032). |
| OD-ROL-26 | The daemon holds the public key of the stable updater only (`crates/daemon/src/update/verify.rs`; a test compares it with `tauri.conf.json`). The nightly key is only a variable of GitHub. A nightly daemon then refuses each nightly record with `record_signature`. (A) Each build holds the key of its channel, set at the build from the variable (`option_env!`), and the build fails when it is not set. (B) Each daemon holds both keys, and the record names its channel. (C) No nightly for the daemon. | (A): one channel, one key, and a nightly key never admits a stable record. | Decided (R-900, operator, 2026-12-18): both keys, not the recommendation. Each daemon build holds the stable and the nightly key and takes a record that either signed; the hub chooses the channel; ROL-012 stays. |
| OD-ROL-27 | The replacement and the rollback on real systemd units need a record signed with the release key. A session must not read that key, so the VM of the U3 record cannot run the real path. (A) A build for tests only that takes a different public key at the build (`option_env!`), refused by a test of the release workflow. (B) Only the human check HT-465, with real releases. | (B) until U6-hub is merged; then (A) only if the operator approves a second key path in the code. | Decided (R-900, operator, 2026-12-18): (A), as recommended. The feature `test-release-key`, off by default; a release build refuses it, and `deploy/bin/daemon-build` refuses a program that holds its mark. |
| OD-W66 | Where is the front door of ROL-068 for a hub on a server (stage C)? `deploy/compose.yaml` runs PostgreSQL, the migration, `guacd` and the hub in separate containers and publishes `ANIMA_HUB_ADDRESS:443` to the hub container; Docker cannot move a published port from one container to a second with no gap. The hosted hub already runs under `anima-local-hub` in its container. (A) The hub container runs `anima-local-hub` with a plan of only the hub and the link: it holds the address and starts the new hub beside the previous one in the same container; PostgreSQL and the gateway stay in their containers. (B) A separate proxy container holds the address and sends a PROXY v2 header; the hub takes the header only from that container. (C) The host holds the socket (a systemd socket unit) and gives it to the hub; no Docker for the hub. | A, recommended by the session of U21: one front door for each kind of hub, the peer address stays true, no new program and no new header to parse (U21 record, M6, M10). B adds a parser of hostile input on the address and a hop; C changes how a server runs the hub. | Decided (R-896, operator, 2026-12-17): option A. The hub container runs `anima-local-hub` with only the hub and the link; PostgreSQL and `guacd` stay in their own containers. |
| OD-W67 | The check `rol-070` of the gate `versions` (U9) fails on the code of today: `anima-hub migrate` of the previous release refuses the ledger rows of the candidate, and ROL-070 is approved (R-896) but not built. A required check would fail each merge into `dev` until a release of the hub holds the change. (A) Keep the check reported and not required until task U30 is built and released, then make it required. (B) Make it required now, and stop each merge until U30 is built. (C) Leave ROL-070 out of the gate. | A, recommended by the session of U9: the check runs in each run and its failure shows in the job, the other six checks are required, and U30 makes it pass. B stops all work; C hides the fault that R-189 condition 2 needs to see. | Decided (operator, 2026-12-17; recorded in the ruling on the answers to U2 to U29): A. The check `rol-070` stays a GitHub warning that does not fail the gate until U30 is built and released; then it becomes required. The other six checks are required now. |
| OD-W70 | Where does the bootstrap of U28 get the release? ROL-008 says that a daemon gets its files from its hub, but a legacy daemon has no update route. (A) From the release host (`releases.anima.ing/linux-x86_64/<version>/`), fetched by the operator with `curl`, with the SHA-256 of the program compared from a second source; the program then checks the signed record itself. (B) From the hub, through the update routes of U6-hub, with the token of the daemon, after U6-hub is built. (C) A, and B when it exists. | C, recommended by the session of U28: A is built and needs no hub change; B removes the step of the second source, but it needs the token of the daemon in the command, and U6-hub is not built. The first run of a downloaded program as root trusts HTTPS and the operator's comparison in each option, the same as the install script (R-361). | Decided (R-909 item 1, operator, 2026-12-18): C. The hub by default, with the address and the token of the daemon in memory only; `--from-release-host` prints the SHA-256 of the program; the check of the signature comes before any change. Built; the fetch from the hub needs a hub release that holds U6-hub (R-908 item 4). |
| OD-W71 | A legacy daemon in a user unit (`~/.config/systemd/user/anima-daemon.service`, home `~/.config/anima-daemon`). The bootstrap of U28 refuses it. (A) Refuse, as built: the operator installs the daemon again as a system unit and enrols it again. (B) The bootstrap moves the home into `/var/lib/anima-daemon`, gives it to the account `anima-daemon` and installs a system unit; the enrolment stays. (C) A second unit for user services (ROL-021), with no move. | A until the operator says which form the four production machines use; B if one of them uses a user unit, because B keeps the enrolment and A does not (ROL-018). The session of U28 did not look at the production machines. | Decided (R-909 item 2, operator, 2026-12-18): A. The bootstrap refuses a user unit with a clear message. Before the rollout the operator confirms the form on one machine with `systemctl list-unit-files 'anima*'` and `systemctl --user list-unit-files 'anima*'` (HT-469). The conversion (B) is deferred ([deferred.md](../deferred.md)). |
| OD-W69 | K8 Section 8.3 gives the release of a version only to a device to which the hub tells that version, and the hub tells a version only to a daemon that sends the member `update`. A legacy daemon does not send it, so the fetch from the hub of R-909 item 1 always gets 404 `NO_RELEASE`. (A) K8 Section 8.3 also gives a device whose newest batch has no member `update` the release that the hub would tell it, a version of the channel of the device that is not lower than its `daemonVersion` (ROL-012); U6-hub builds it in `serving.rs`. (B) No change: each bootstrap uses `--from-release-host`. | A, recommended by the session of U28: it removes the step of the second source and keeps the rule of the channel. It is a change of the frozen contract K8 (CON-001), so the session did not make it. | Decided (R-908 item 4, operator, 2026-12-18): A. The hub also gives a device whose newest batch has no member `update` the release that it would tell that device, never lower than its `daemonVersion` (ROL-012). The hub side lands with U6-hub. |
| OD-W68 | Task U6-hub needs four contract changes that no ruling permits (CON-001). R-139 permits the change of K8 only, R-897 the change of K8 for U29, and R-899 (item 7) the changes of K2 and K3 for U29 only. (1) K2: a new range and schema `rollout` (the reserved range 0940–0959 is free) with the tables of ROL-022 to ROL-032 and ROL-046: the newest `update` member of each machine and the time of its batch (the progress and the result of each machine), the rollouts (version, start, actor kind, automatic or by a press, pause, stop), the machines of a rollout with their step and the first machine, the start and the good time of each step, the holds of the operator, and the one row of the setting "Update automatically" with its window (ROL-048). (2) K3: the push routes of `metrics` import `rollout` (the reading of the `update` member, the rules of the update routes, the store functions that write the member and read the instruction), and `rollout` is a domain of the list of `fleet`. (3) K7: one setting, for example `ANIMA_RELEASE_STORE`, the folder of the kept releases; the compose file gives it a volume and `anima-local-hub` a folder below the root. (4) K1: `Device.update` (the state of K8 Section 8.4 with its cause), one read of the Updates group (the verified version, the versions in use, the rollout in progress) for `anima update status` and its MCP read, and the mutations start, pause, stop, roll back, hold, try again and the setting, which refuse an API key (OD-ROL-9, D-23). (A) Permit the four now. (B) Permit K2, K3 and K7 now, and K1 after the hub side runs: the automatic rollout of the default (ROL-046) then runs with no read in the API. (C) Permit only K3 and K7: the hub serves the releases with what it holds in memory, and tells no version, because the steps of ROL-023 and the count of ROL-032 must survive a restart. | A, recommended by the session of U6-hub: the four parts change together, and the default "Machines and hub" of R-897 starts a rollout by itself, so the operator must be able to read it and stop it through the API in the same release. | Decided (R-900, item 3): A. The four changes are made on the branch `updates/u6-hub`: K2 (migration 0940, schema `rollout`), K3 (`metrics` imports `rollout`; `rollout` is a domain of `fleet`), K7 (`ANIMA_RELEASE_STORE`) and K1 (`Device.update`, `updates`, and seven mutations that refuse an API key). |
| OD-ROL-28 | ROL-031 and ROL-050 ask for a notification when a machine rolls back and when an automatic rollout stops. The notifications of the hub come from the observations of checks (domain `notifications`), not from events. U6-hub writes an event for each rollback (severity error) and for each stop, and sends no notification. (A) A new kind of notification for rollouts in the domain `notifications`, with its template (a change of K1 and K2). (B) A check of a new kind for each machine with a daemon, which goes down at a rollback. (C) Events only until task U8. | A, recommended by the session of U6-hub: a rollback is not the state of a check, and a check for each machine adds a row that the operator did not make. | Decided (R-908, item 1, operator, 2026-12-18): (B). Each machine with a daemon that can update itself gets one update check, which the hub makes and removes by itself; it goes down at a rollback or when a rollout stops at that machine, and up at the next passed update or when the operator continues. The notifications come from its observations. |
| OD-ROL-29 | "Machines and hub" (ROL-046, R-897) and the computer of the hub. No field tells the hub which device runs the hub program, so U6-hub treats the computer of the hub as each other machine (`with_hub` is false), and "Machines and hub" acts as "Machines" for the daemons. (A) As built, until stage C (ROL-064, tasks U18 to U27) gives the hub program its own update. (B) The daemon on the computer of the hub says so in its batch (a field of K8), and that machine goes in the last step. | A now, and B with stage C, recommended by the session of U6-hub. | Decided (R-908, item 2, operator, 2026-12-18): the device of kind `hub` is the hub's own computer, and its daemon always goes in the last step of a rollout. No field of K8 is added; the hub program stays with stage C (ROL-064). |
| OD-ROL-30 | A release that a machine runs or keeps as its previous version, and that the release host does not have (for example a build that was never published). The read of each 4 hours asks for it each time, and the fault of the read names it after the fault of the version of the hub. (A) As built. (B) Show each release that the hub could not get in the read of `updates` (a field of K1). | A now, and B with the client of the Updates group, recommended by the session of U6-hub. | Decided (R-908, item 3, operator, 2026-12-18): (B) now. The read of the updates (K1) lists each such release, and `anima update status` and its MCP read show it. |
| OD-W72 | The confirmation of "Update machines" must give "the first machine by name, then the remaining steps" (section "In the client"). The hub plans the steps only when `startRollout` keeps them (`planned_steps`, ROL-023, ROL-025, the hub's computer last by R-908 item 2), and the hub API has no read of a planned rollout. Task U7 shows the version, the number of machines, the first machine (or "Chosen by the hub"), the machines that are not connected and the line "steps of at most a quarter of the machines, 10 minutes apart"; the steps show after the start. (A) A read of K1, for example `rolloutPlan(version, firstDeviceId)`, that gives the steps that `startRollout` would keep, with `anima update plan` and an MCP read (CMD-030); a change of K1 that needs a ruling (CON-001). (B) The client computes the steps with a copy of the rule. (C) As built: no steps before the start. | A, recommended by the session of U7: one rule in the hub, and `anima`, MCP and the client show the same plan. B gives two copies of one rule that can disagree. C until a ruling. | Decided (R-914, operator, 2026-12-19): A. |
| OD-W73 | The list of machines must have the row actions "Update now", "Roll back" and "Hold" (section "In the client"). The hub API has "Hold" (`holdDeviceUpdate`) and "Try again" (`tryDeviceUpdateAgain`), and no mutation that updates or rolls back one machine outside a rollout. Task U7 builds "Hold", "Release hold" and "Try again". (A) Two mutations of K1, for example `updateDeviceNow(deviceId)` and `rollBackDevice(deviceId)`, that refuse an API key and write an audit entry (ROL-022, OD-ROL-9), each with its `anima` command and no MCP tool (Section 7 of the CLI/MCP plan); a change of K1 that needs a ruling (CON-001). (B) "Update now" starts a rollout of the available release with that machine first (`startRollout` with `firstDeviceId`); "Roll back" waits. (C) As built: "Hold" and "Try again" only; the rollout has "Roll back" for all machines (ROL-027). | C, recommended by the session of U7, unless the operator needs to update or roll back one machine alone; then A. A machine alone outside a rollout skips the steps of ROL-023, and B starts a rollout of each machine. | Decided (R-914, operator, 2026-12-19): C. |
| OD-W74 | The setting "Update automatically" is set to "Off" while an automatic rollout is open. As built (U6-hub), the hub starts no new automatic rollout, and the open one goes on: its next steps start in the window (ROL-048). ROL-046 does not say what "Off" does to a rollout that is already open. (A) An open automatic rollout starts no new step while the setting is "Off"; it goes on when the setting is on again, and the operator can stop it or roll it back. (B) As built: the open rollout goes on to its end. (C) "Off" stops the open automatic rollout (ROL-027: the updated machines keep the new version). | A, recommended by the session of U8: "Off" means that the hub updates nothing by itself, and A keeps the rollout so that the operator can continue it with one press; C ends it, and the next automatic start of the same release is refused by ROL-050. | Decided (R-914, operator, 2026-12-19): A. |
| OD-W89 | Task U30 (ROL-070): `anima-hub migrate` of an older release must accept a ledger row of a newer release that obeys ROL-034, and refuse each other row that it does not know. Today `main/history.rs` refuses each row that the program does not hold, and the migrator of sqlx refuses an applied migration that it does not hold unless `ignore_missing` is set. The number of a migration does not say its release: migrations come out of order (0940 came after 2226). So the older program needs a sign that the newer release writes. (A) Each release from U30 on keeps, in the transaction of its migrations, one row for each of its migrations that obeys ROL-034 in a new table, for example `public.anima_compatible_migrations (version, checksum, release)`; the older `migrate` accepts an unknown row only when that table names it with the same checksum, and then runs with `ignore_missing`. A change of K2 that needs a ruling (CON-001). (B) A mark in the name of the file of each migration that does not obey ROL-034 (ROL-036); the older `migrate` accepts each unknown row that succeeded and has no mark. No change of K2, but a row of a broken or foreign database is accepted too, and a missing mark is not seen. (C) The release record of the newer hub (ROL-005) lists the versions and checksums of its migrations, and `anima-local-hub` gives that list to the older `migrate` at the way back. No change of K2, but the way back needs the record of the newer release, and a hub on a server has no `anima-local-hub`. | A, recommended by the session of U8 and U11: it names each row that may stay, by its checksum, in the database that holds the rows, so it refuses each other row, as ROL-070 asks; the gate `versions` already proves ROL-034 at each merge. | Decided (R-913, operator, 2026-12-18): A. |

The tier of this proposal is decision OD-W23 of the work plan.

## Tasks

The task rows record what is merged, what has run and what still needs evidence.

| Task | Content | Needs | State | Commits |
| --- | --- | --- | --- | --- |
| U1 | Stage A. The daemon reports its version; the hub keeps it and gives it. Hub API, then `anima`, then MCP, then the Device page. | R-122 (operator, 2026-11-16): the optional member of K8 | Done | `e29e59db`, `553a6522`, `68b293fe`, `328f6ff4`, `d162234f`. The independent source review accepted U1. The release build now passes `ANIMA_VERSION` when building the daemon (`7ada561b`). The Linux batch version regression passed in [run 44889797062](https://github.com/TheArctesian/anima.ing/actions/runs/44889797062/job/136803146611). See the release evidence below for the published builds. |
| U2 | The release record: its fields, its signature, its place on the release host. The recipe of the Anima release makes the daemon files and the record. | Tasks R5 to R7 and a release for each daemon target in OD-ROL-8. R-173 and R-193 place signing in the workflow. | Built on branch `updates/u2-signed-daemon` (2026-12-17); HT-036 open. Cause of the skips: `sign` and `daemon-publish` waited for the whole desktop chain, so a failure of the macOS gates (run 45095045255), of the bun job of the Linux gates (run 48731126690) or of the `linux` job (0.8.38, run 49892790742) skipped them; records of 0.8.33 to 0.8.39 exist except 0.8.36 and 0.8.38. Now each target has its own chain (`daemon-linux`, `record-linux`, `daemon-publish-linux`; the same for darwin), the record is written last, the publish jobs run `anima-hub release check-record` first, and the nightly publishes the Linux daemon into nightly storage (ROL-007, R-897). Local proof: the tests `u2_rol_010_*` (throwaway key, tampered file, wrong key) and `deploy/test/release-put.test.ts`. The real publication is HT-036, step 9. | `4c01f704`, `1474d92c`, `00f72ede` (merge to `dev`), `630c954c` (link and install script), `a5ea68af` (the chain of each target, U2 2026-12-17). |
| U3 | A prototype on one Linux machine and one Mac: the second unit, the rename, the rollback of a version that stops at once and of one that does not answer, also after a restart of the machine (ROL-030). A record with measured results. | R-139 names it. The operator names one Linux machine and one Mac on which an agent can install a test unit and restart the machine | Measured on Linux; the Mac part is open. The [U3 Linux record](../research/updates/u3-linux.md) (2026-11-23) covers user-service replacement, rollback and recovery of a staged handoff. The [U3 system-unit record](../research/updates/u3-system-unit.md) (2026-12-17, R-897) covers systemd system units in a disposable Debian 13 VM with systemd 257: a new version kept with its previous version, a version that exits at once, one that never passes its check and one that crashes at each start (with three start limits), a reboot and a loss of power during the check, a stop of the daemon during the check, no write right of the daemon unit to its program, and no network in the second unit. It proposes the unit files that U6 ships. ROL-015 and ROL-030 changed; OD-ROL-25 is open. The Mac (launchd), the real check of ROL-029 and the signature check remain open. | `ceaa50a6`, merged in `f05af12f`; branch `updates/u3-system-unit` (`e9894a2e3` and after). |
| U4 | The contract: how the hub tells a version, how a daemon gets the record and the file, the states of a machine. | R-139: the change to K8 and to MET-002 | Done | `5bd69f99`: K8 Section 8. The full gates passed on 2026-11-17 (21 of 21). U6-wire implements the message shapes. U6 still needs to connect them to the system. |
| U5 | The pure rules: the order of a rollout, the steps, the first machine, the states (ROL-023 to ROL-028, ROL-039 to ROL-041). | U4 | Done for the pure rules. The module has 42 tests and [its branch gates passed](https://github.com/TheArctesian/anima.ing/actions/runs/44781382628). U6 owns storage, routes and callers. OD-ROL-17 is decided as built (R-733). | `32d14690`, merged in `d09d4963`. |
| U6 | Stage B in the hub and the daemon: fetch, verify, serve, replace, check, roll back. Hub API, then `anima`, then permitted MCP reads. | Implementation: U2, U3, U5. Fleet acceptance: U9 compatibility evidence and U11 Stage B review. | Split into U6-hub and U6-daemon on 2026-12-18. Integrated work still to build. U6-wire is merged. The hub does not yet fetch and serve signed releases for fleet update, send instructions or persist rollout progress. The daemon still needs the privileged replacement, check and rollback path. | `e9a34fb8` for U6-wire. |
| U7 | Stage B in the client: the Updates group, the confirmation, the rollout, the list of machines. | U6; fleet acceptance also needs U9 and U11 Stage B | Built on branch `updates/u7-machine-updates`: the section "Machine updates" in Settings (`apps/client/src/lib/updates/machines/`): the hub version, the checked releases, the versions in use, the read of the release host and each missing release in words, "Update machines" with one confirmation (the first machine, the machines not connected, the quarter steps), the rollout in progress (steps, machine states, time to the next step, Pause, Continue, Stop, Roll back, the summary after the end), the list of machines with Hold and Try again, "Update automatically" with three values and its window, the banner of UPD-004 and the link "Update available" on the Daemon line of a device. DEV-026: a rolled-back machine is already in "Needs attention" through its update check (R-908 item 1), so nothing more is built. R-914 decides OD-W72 (A), built on branch `updates/u7-u8-rollout-plan` (section "The planned steps and the hold of Off as built"): the K1 read `rolloutPlan`, `anima update plan`, the MCP read `anima_update_plan` and the steps in the confirmation; not proved by the gates: HT-476. It decides OD-W73 (C): "Update now" and "Roll back" for one machine are not built, as built. The running-now area of PRO-026 is not built. The review of the branch makes the client find the hub's computer as the hub does (spaces and case ignored) and offer "Stop" for a rollout that stopped for a machine. Not proved by the gates: HT-470. | `f43a387b8`, `2694ef9a9`, `bc3e1c88b` and the merge into `dev` that records this. `123ffa30f`, `4e7ccc377`, `752da84d4`, `e2cbf38df` (OD-W72); the merge into `dev` that records them. |
| U8 | The automatic update of machines (ROL-046 to ROL-050). | U6; fleet acceptance also needs U9 and U11 Stage B | Built and tested through the minute pass of the hub (section "The automatic update of machines as built (task U8)"): ROL-046, ROL-047, ROL-048 and ROL-050, with two faults of ROL-050 corrected (the second start after more than 20 newer rollouts or after a stopped press; a lost down report). Left: the fleet acceptance on disposable x86-64 machines with KVM (HT-472), which this computer cannot run, and OD-W74, which R-914 decides (A), built on branch `updates/u7-u8-rollout-plan`: an open automatic rollout starts no new step while the setting is "Off" (section "The planned steps and the hold of Off as built", HT-476). The claim is deleted until a session can run the fleet acceptance. | `4ee88b86c`, `c1fa9b4f4`, `6bf33d6c1` and the merge into `dev` that records this. `6124e44cf`, `4e7ccc377`, `e2cbf38df` (OD-W74); the merge into `dev` that records them. |
| U9 | The gates of ROL-034 and ROL-037, and the release gate of FND-016 of [coordinator-standby.md](../proposals/coordinator-standby.md) (R-636): restore the dump of the previous release and a copy of ROL-054 on an empty setup, run the migrations, start the hub and ask `anima-hub health`. For ROL-064 (U21 record): run the candidate migrations while the previous hub serves and fail when one of its answers waits more than 1 s (ROL-069), and start the previous hub again on the migrated database (ROL-070). | A recorded previous released hub/daemon pair and candidate pair, with versions, source commits, artifacts and database fixtures. R7 supplies the released baseline; its separate installed-desktop check is not a prerequisite for writing these tests. | Built on the branch `updates/u9-version-gates`, merged into `dev` in `5751528d8` (2026-12-18) and in release 0.8.41 ([U9 record](../research/updates/u9-gates.md)). The gate `versions` (`deploy/bin/version-gates.ts`, job `versions` of `gates.yml`) has seven checks; each message names its requirement. The previous release is the newest `hub-X.Y.Z` tag whose commit is not the candidate, built from the source of the tag (`git archive`, `cargo build --locked`) with the version of the tag; the candidate is built with the next patch. Reason: no secret and no download (the workflow holds no secret, the daemon has no published Linux artifact, HT-036), the tag is in each checkout, and its source does not change, so the workflow `rust-cache` keeps the programs by commit under `main`. A daemon reaches each hub through a stand-in link that writes the PROXY v2 header of the link; the operator signs in with TOTP (FRN-007). Result on GitHub (run 50237203665 of `gates` passed, each job; job `versions` 608 s): the six required checks pass: ROL-069 (39 answers, the slowest 8 ms), ROL-037 both pairs, ROL-034, FND-016 dump and FND-016 copy. Findings: (1) ROL-070 fails on the code of today: `migrate` of 0.8.39 refuses the ledger rows of the candidate ("rollback history upgrade held"); the check runs and reports and does not fail the gate, because it would fail each merge (OD-W67, decided: A, task U30). (2) The update messages of K8 Section 8 are not covered: U6 is not built. (3) The dump check uses the scripts of `deploy/`, not the containers of the Compose layout. | d64033596, 0152dc10e, the commit that records this and the merge `5751528d8` |
| U10 | Stage C: the image of the hub in the release, the replacement of the hub with the copy and the check (ROL-019, ROL-033, ROL-035), with no downtime (ROL-064). | R-895 approves stage C. U6, U9, U21 (done), U22 to U27; FND-006; the operator for the first installation on the VPS (VPS-005) | Not started | — |
| U11 | Security review of approved Stage B: release verification, replacement privilege and recovery (ROL-010, ROL-015, ROL-030). A later Stage C extension is separate. | Stage B after U6; Stage C only after a ruling approves U10 and its implementation exists. | Done for the review of stage B; waits for HT-471. The reviews of U6-daemon (F1 to F6, F5 deferred), U6-hub (F1 to F6) and U28 (S1 to S6) are done and corrected. The final pass over the whole of stage B (tree `7543e3cf1`, [U11 record](../research/updates/u11-stage-b.md)) found H1 to H10, D1 to D10 and B1 to B10; each must-fix and should-fix finding is corrected with a test that failed before, and D3b stays open (a parent folder of root for the two bound folders, a later change of the layout). Not proved by the gates: the VM trials of U6-daemon and U28 on the corrected code (HT-471). Stage B can close independently of deferred Stage C. | `ad5bb4b89`, `a25575e73`, `142b75ddb`, `be998f1a5` (the hub); `e19441ea4`, `e571f28e2`, `2d87a5477`, `185cb29db` (the daemon and the bootstrap); the merge into `dev` that records this. |
| U12 | Former task: move release signing from the VPS hub to a separate release server (R-158). The former check required a start log showing publishing on, a release from the new server and an installed app update. See HT-036 for the workflow release and installed app check.  | R-173 places signing in the workflow. | Withdrawn (R-193, OD-W34). R-194 keeps the VPS key in place for now. | [R-193 and R-194](../rulings.md). |
| U13 | The hub side of the update of a hosted hub (R-189; ROL-053, ROL-054): the test that the state is below one root and that the programs run from outside it; the command that makes a copy of the whole root of a stopped hub, and the command that checks a copy, in `anima-local-hub` with `anima-database` for the dump. It is a command of the hub programs on a server, not a function of the hub API, so no `anima` command and no MCP tool (CMD-030). The pool work is in the private repository and is not this task. | R-189 names this task | Done for the hub-side copy and check commands. Their integration tests cover a stopped hub, missing key files, a bad dump and a start from the copy. The restored hub needs the original socket folder. Linux integration tests passed in [run 44889797062](https://github.com/TheArctesian/anima.ing/actions/runs/44889797062/job/136803146611). The pool’s container replacement is owned by the private repository. | `6d9a90db`, merged in `8cdba76ac`, present in `dev` and `main`. |
| U6-wire | The first part of task U6, split from it on 2026-11-20 because it needs neither U2, U3 nor U5: the wire of K8 Section 8 in `daemon-core`. The `update` member of a `Batch` and its checks (a value that breaks Section 8.1 is `MALFORMED`; a cause that the hub does not know is `failed`), the `update` member of `Accepted` that the hub takes, the `update` instruction of the hub's answer, the bodies of the two update routes, and the refusal `NO_RELEASE`. The hub stores nothing of it and tells no version yet, and the daemon sends no `update` member yet: that is task U6, which keeps its needs. The contract adds one rule: a `target` is 1 to 64 bytes of ASCII letters, digits, `-` and `_`, so that the hub never stores an unbounded text. | U4 | Done for the wire types and validation. Tests cover the batch example, invalid fields, unknown refusal causes and base64 bounds. [Branch gates passed](https://github.com/TheArctesian/anima.ing/actions/runs/44785998026). | `ec8aab03`, `b6a8d12a`, merged in `e9a34fb8`. |
| U6-hub | The hub side of U6 (split on 2026-12-18 so that two sessions build at the same time; the wire of K8 Section 8 is in U6-wire): fetch the signed release record and the daemon files of U2, verify them (ROL-010, ROL-011), keep and serve them on the two update routes, choose the target of each machine by its version report (U29) and the default of ROL-046, send the `update` instruction in the answer of a batch, and store the progress and the result of each machine (K2, a migration). Hub API first, then the `anima` command, then the permitted MCP reads (CMD-030). | U2, U5, U6-wire, U29, R-900, R-908 | Built on branch `updates/u6-hub` (2026-12-18), see "The hub side of U6 as built (task U6-hub)". Built: the tables of `rollout` (K2), the two update routes of K8 Section 8.3, the read of the release host at start and each 4 hours (ROL-006), the folder of the kept releases with the release that each machine runs or goes back to (ROL-008, ROL-017), the target of each machine (U29), the `update` instruction in the answer of a batch (ROL-009), the rollouts, their steps and the automatic rollout of the default (ROL-023 to ROL-032, ROL-046), the hub API (K1), `anima update` and the MCP read `anima_update_status`; with R-908: the update check of each machine (item 1), the hub's own computer in the last step (item 2), the releases that the release host does not have (item 3), and the release for a daemon with no `update` member (item 4, K8 Section 8.3); the corrections of the U11 review of the hub side (F1 to F6, section "The U11 review of the hub side (task U6-hub)"). Not proved by the gates: HT-464 and HT-468; the database tests ran on GitHub and on a throwaway PostgreSQL 17 of the session. | `521d8d7d7`, `942235ee5`, `e89075c55`, `05eaa6b77`, `e507d427e`, `db3520188` on branch `updates/u6-hub`. |
| U6-daemon | The daemon side of U6 (split on 2026-12-18): take the `update` instruction, fetch and verify the files, and replace the daemon through the second unit of ROL-015 on the systemd system units that the U3 record measured; check the new daemon, and roll back to the previous one when the check fails (ROL-030); report each step in the `update` member of a batch (K8 Section 8). On a machine with no second unit it reports that it cannot update itself (U29), and on Anima OS it leaves the update to the image (AOS-026). | U2, U3, U6-wire | Built on branch `updates/u6-daemon`, merged into `dev` in `c7c8df1e0` (2026-12-18) and in release 0.8.41. See "The replacement of the daemon as built (task U6-daemon)". Tests (no network, no root) prove the parse of each hostile file of the inbox (a property test of 4000 changed requests), the check of the record with the stable, the nightly and a test key (R-900), the detection of the second unit and the field `updater` of U29, the trial (replace, check, rollback, a loss of power at each step, a restart of the machine, the stop of a person of R-899) and the choice of the fetch; a deploy test proves that no release build holds the test key. The [U6-daemon VM record](../research/updates/u6-daemon-vm.md) runs the real daemon on the shipped system units in a disposable VM with a fake hub: the update, the asked rollback, `no_check` two times and no third try, `start_failed`, the stop by a person and a loss of power in the check; it found that a failed try lost the previous version (ROL-017), corrected on the branch. The U11 security review of `6f1afe877` found no privilege escalation and no signature bypass; its findings F1 (a stop in the window of a rollback), F2 (a rollback lowered the updater), F3 (a hard link into the inbox), F4 (the test key with forced debug assertions) and F6 (the reach of `CAP_DAC_READ_SEARCH`) are corrected on the branch with tests in `update/tests/review.rs`, and run 3 of the VM record proves F1, F2 and F6 on systemd; F5 (no limit of "Try again") is in `docs/deferred.md`. A defect that finding F1 of the U11 review of the hub found is corrected on branch `updates/u6-daemon-busy` (ROL-032), merged into `dev` in `58b426d1d`: a `503 UNAVAILABLE` of an update route meant `refused` `fetch_failed` after 3 tries, so a busy hub stopped its own rollout. Now a busy hub ends the fetch with no refusal and no try; the next instruction fetches again after the wait of K8 Section 7, and a hub that stays busy for 30 minutes ends it as `fetch_failed`. Real failures keep `fetch_failed`, and `NO_RELEASE` still drops the instruction (K8 Section 8.3). Not proved: a release build with the real keys, the real hub of U6-hub, the installer of U28 and a real machine (HT-465). Not built: the doctor of MET-023 (the check is the start and the first accepted push), the install of the second unit (U28), the busy state of builds and of the agent runner, an `anima` command for the switch of ROL-028, and the Mac. | `cbb83366d`, `7e1d87b20` (U11 findings), the commit of the branch that sets this state, and the merges `c7c8df1e0` and `58b426d1d` |
| U14 | R-382: the app installs and enrols the daemon of this computer at the sign-in on each hub, not only on a hosted hub (`installDaemonOnThisComputer` in `apps/client/src/lib/desktop/daemon/here.ts`, called from `+layout.svelte`). On a hub of the person, the app first adds this computer as a device, as the silent add of a hosted hub does. The daemon token stays a device token. One line tells the person that it was installed. | The bundled daemon update is merged (R-437). T15 of [cli-mcp-plan.md](cli-mcp-plan.md) follows U14. | Built on the branch `feat/u14-enrol-every-hub` (R-382). At the sign-in and at each start, the app installs the daemon of this computer on each hub. Behind the link, the app finds this computer by its link address. At the own address of a hub, it finds this computer by its VPN address, with one read of the VPN client for each install that finds it (DEF-005). When a hub of the person does not list this computer, the app adds it first, one time for each start, with the steps of "Enroll this computer" (`enrolComputerOnOwnHub` in `apps/client/src/lib/devices/enrollment/own-hub-computer.ts`). On a hosted hub the Devices page still adds it (HMD-044). The daemon enrols with a one-time code and keeps a device token. After an install in this start, one line at the foot of the window says that the daemon is installed and what it reports (`apps/client/src/lib/desktop/daemon/installed/InstalledLine.svelte`; HMD-057). No hub field, `anima` command or MCP tool is new: the app uses `createDevice` and `enrolDaemon` (`anima device create`, `anima daemon enrol`); `enrolDaemon` gives a code, so it has no MCP tool (MCP-004). Not built: the watch of the Keychain (R-322) and the removal at the sign-out (HMD-056) still find this computer only through the link. The button "Enroll this computer" in `routes/devices/+page.svelte` keeps its own copy of the add steps, because a change there must compare the mockups of Devices again (PLN-019). The sign-in check HT-153 is open. | `7572c923` for hosted installation. `11cc3c78` for bundled replacement. |
| U15 | With each stable release from `main`, build and smoke-test the Docker hub image at the release commit. Publish the Linux x86-64 archive, SHA-256 and source tag under that version for self-hosters. The stable main workflow gives the private pool workflow the same commit and version. It dispatches and checks each stage with a credential, or prints the exact manual command. Fleet deployment needs the operator's approval in both paths. The pool builds its native image and runs its R-189 upgrade. | R-541. The pool owns the hosted rollout. | Built. Publication and installation evidence: HT-224. | `hub-image.yml`, called after stable publication, and [the deployment procedure](../../deploy/README.md#use-a-released-hub-image). |
| U15-nightly | R-790: build, smoke-test and publish the nightly hub from the qualified `staging` commit of the nightly desktop application (`staging.yml`, then `nightly.yml`): the Linux x86-64 Docker archive with its SHA-256 and the source commit, in the nightly storage of B8l and never in a stable feed, and a receipt that the pool reads after staging succeeds for hosted hubs on the nightly. The steps of U15 and the patch check of B8u apply. | R-790; U15; U17; B8l; B8u on `main`. The pool plan in the private repository for hosted hubs. | In progress | Built on the work branch for the current nightly version scheme. The pool reads public release evidence without a dispatch token. HT-514 is open. U16 owns channel changes from the client. |
| U16 | R-790: the channel of a hub. The hub keeps one channel (stable or nightly) and gives it; the hub API, then `anima`, then an MCP read (a change of the channel replaces programs, so it has no MCP tool and refuses API keys, as OD-ROL-9). The rollout of U6 takes the daemons of the hub to the channel and the version of the hub. A nightly device on a stable hub moves the hub and each device with no question (OD-ROL-20); the channel is one for each person and each device (OD-ROL-22). A move back to stable first warns the operator and names the functions and the data that the stable version does not support, then drops them (OD-ROL-21; ROL-012). The client shows the channel in the group "Hub and machines". It needs a ruling on K1 and K8 for the new fields (CON-001). | R-790; R-789; U6; U17; the K1 and K8 ruling. | Not started | — |
| U15-required | R-789 (OD-ROL-23): a failed hub image stops the stable release. In `.github/workflows/release.yml` the job `hub-image` runs before the job `publish` and its smoke test is required: `publish` (and each job that writes a stable feed) needs it, so that no stable application goes out ahead of its hub. The publication of the archive to GitHub Releases can stay after `publish`. Ask before a change of the triggers of `release.yml` or `hub-image.yml` (B8u). | R-789; U15; B8u on `main`. | Not started | — |
| U17 | R-789 (OD-ROL-24): the version of a nightly, `0.A.B-nightly.R`, as the section "The version of a nightly" gives it: `deploy/bin/commit-version`, `staging.yml` and `nightly.yml`, the two parsers of a version and their order, the release record, the macOS bundle version, the move of the nightly feeds from `0.0.N`, and the text of the design specification. Tests: the order `0.8.35 < 0.8.36-nightly.212 < 0.8.36-nightly.213 < 0.8.36`, and the refusal of each other suffix and of a second spelling. | R-789; B8l. A stable release with the new parser before the first nightly record that a stable daemon takes. | Not started | — |
| U18 | R-895: the desktop application restarts by itself into a downloaded update when the computer is idle (UPD-003, UPD-004, UPD-013 of the design specification; the requirements stay there). Needs first the part of UPD-003 of R-533 that is not built: install only at the restart or the quit. A pure rule decides "idle" from the time since the last input, the state of the window, the list of UPD-013 and the unsaved text; the shell gives the facts; the window opens the same screen after the restart. No hub field: no `anima` command or MCP tool (CMD-030 does not apply). A human check of a real update on macOS and Linux. | R-895, R-896; UPD-003, UPD-013 | Built on branch `updates/u18-idle-restart`, as R-896 changed it, see "The restart into an update as built (task U18)". Tests prove the idle rule, the list of UPD-013 with the VPN exit and the install of the daemon, the schedule and its races, the saved screen, the kept file of the download (written whole, private, a hostile version names no other file), the counts of `anima-hub busy` (database tests that run on GitHub) and the parse of its line in `anima-local-hub` and the shell. Not proved: a real update on macOS and Linux, the install at the exit, the restart into the new version, the screen after it, the kept file after a crash or a forced quit, and the counts of a real hub on this computer (HT-449). An exit that other devices use is a separate task: the link reports it. | The commit of the branch that sets this state. |
| U19 | R-895: the web client reloads by itself to the build that the hub serves when the page is hidden for 15 minutes, no session is live in it and no text is unsaved (UPD-016 of the design specification). No hub field. | R-895; UPD-016 | Built on the branch `updates/u19-web-reload` (`apps/client/src/lib/updates/web/`; the release version names the build through `ANIMA_RELEASE_VERSION` in the hub image). A hidden page also checks every 15 minutes (UPD-016, R-896). The check in a real browser waits for HT-448. | — |
| U20 | R-895, R-896: the iOS and Android applications show the notice "Anima <version> is available" with "Update" and rely on the automatic updates of the store (UPD-017, RLS-006). Built in `apps/client/src/lib/store-updates/` (pure rules in `notice.ts`, `app-store.ts`, `feed.ts` and `source.ts`; the edge in `apps/client/src/lib/desktop/store-updates/store.ts`; the capability `storeUpdates` for both phones). Source of the version (R-896): the public App Store lookup when the iOS application has a listing (it needs no key and no hub field, so no K1 change); else the version feed `ios/latest.json` or `android/latest.json` of the release host, which holds a version and no file. "Update" opens the App Store page when the version came from the lookup; else on iOS it opens the TestFlight application with `itms-beta://testflight.apple.com/join/<code>`, the code of the public TestFlight link (R-899); the shell command `system_browser_open` accepts this one form and every https address, and no other scheme, and on Android it opens the stable `Anima.apk` of the release host until a Google Play listing exists. The feeds: `ios/latest.json` is already written by the job `ios-record` of `release.yml` (a version, `Cache-Control: no-cache`); `android-release.yml` gets one new job `feed` after `publish`, with no change of trigger, that writes `android/<version>/Anima.apk`, the stable `android/Anima.apk` and last `android/latest.json` (no-cache) to the bucket. The APK in the bucket is the one the workflow signed and checked; the hub checks of RLS-012 (task R10) are not built. The staging TestFlight workflow `testflight.yml` writes no feed. The app asks once to turn on the automatic updates of the store. Not proved: the web view of iOS reading the lookup and the feed (CORS of the release host) and the real workflows; HT-451. | R-895; R-896; the mobile plan | Built (this commit) | HT-451 |
| U21 | R-895: a measured spike of the front door of ROL-064 on one hub: two hub programs on one state, the hand-over of new connections, the drain of live sessions (SSH, VNC, subscriptions), and the link key held once. A record with measured results, and the change of this plan that follows. | R-895; U9 for the database part | Done: the [U21 record](../research/updates/u21-front-door.md) (M1 to M13). Two hubs of one build ran on one database; the link socket and a listening socket switched with no failed connection; the start of a second hub ends the live session rows of the first; a slow check was probed by each hub; a subscription showed only what its own hub wrote; a 3 s migration lock stopped answers for 2994 ms. Not measured: a real tunnel through `guacd`, a daemon push, two versions, the 24 hours, `anima-local-hub` itself, macOS. ROL-064 changes in one point; ROL-065 to ROL-070 and U22 to U27 follow. | This commit. |
| U22 | ROL-065: the lock of the background work. The hub takes a PostgreSQL session advisory lock on a connection of its own; the holder runs the loops of `upkeep::spawn` and the check scheduler, and a hub without it runs none; the hand-over mode frees it. No hub API field, so no `anima` command and no MCP tool (CMD-030 does not apply). Test: two sets of loops on one test database, and a due check is probed one time. | A ruling on ROL-065 | Not started | — |
| U23 | ROL-066: the hub process and the lease of a session row (an additive migration); `close_stale` ends only the rows of a process whose lease ended; an end that the operator asks for reaches the hub that holds the tunnel through the database; a session change of the previous hub reaches the subscribers of the hub that serves (a PostgreSQL notice, or a read of the rows). The fields of the API do not change. | A ruling on ROL-066; U9 for the migration | Not started | — |
| U24 | ROL-067: the hand-over mode of `anima-hub`, started by its parent through an owner-only channel: no accept, requests closed after their answer, subscriptions closed with 1012, no new ticket, tunnels kept for at most 24 hours with the clock as a parameter, then the end. A command of the hub program like U13, not a function of the hub API: no `anima` command, and no MCP tool, because it changes which hub serves (Section 7 of the CLI plan). | A ruling on ROL-067; U22 | Not started | — |
| U25 | ROL-068, the side of the hub: `anima-hub` takes its listening sockets (the address and the link socket) from its parent in place of binding them, serves a private check address, and does not replace a socket that it did not make (`private_socket`). | A ruling on ROL-068 | Not started | — |
| U26 | ROL-068, the front door in `anima-local-hub`: hold the sockets, start the new hub beside the previous one with no second database and no second link, run the ROL-035 check at the private address, switch by giving the address socket and by the rename of the link socket, switch back while the previous hub runs, and end the hand-over. A test with two hub programs on one root. A human check on a hub with a live remote desktop session across the switch. | U24, U25; OD-W66 for a hub on a server; the pool plan in the private repository for a hosted hub | Not started | — |
| U27 | ROL-067, the clients: the client and `anima` connect again after the code 1012, and start a session again one time when its ticket is refused during a hand-over. Nothing of the hand-over shows to the person. | U24 | Not started | — |
| U28 | R-897: the bootstrap of a legacy daemon (ROL-044, ROL-021): one supported command and a procedure that give a daemon with no update function the second unit of ROL-015, with no desktop application. It keeps the enrolment, the device identity, the configuration, the token, the buffer and the workspaces (ROL-018). Until then the hub shows the machine as "Needs a manual installation". | R-897; U29 (the hub must know whether a daemon can update) | Built, merged into `dev` in `10609ca4d` (branch `updates/u28-bootstrap`): the command `anima-daemon bootstrap` (`crates/daemon/src/bootstrap/`), the [procedure](../procedures/daemon-bootstrap.md) and the [U28 record](../research/updates/u28-bootstrap.md) of a disposable VM. The check on a real machine with a real hub is HT-469; it waits for a release that holds U6-daemon, because only that daemon writes the mark of its check. R-909 decides OD-W70 and OD-W71, and this commit builds the fetch from the hub and from the release host. R-908 item 4 decides OD-W69: the fetch from the hub needs a hub release that holds U6-hub. The copies of U6-daemon are folded into its one copy. The corrections of the U11 review of U28 (S1 to S6) are built, with the five tests of the review and run 3 of the record. | `10609ca4d` |
| U29 | R-897: the version report of ROL-051 as changed: release version, build commit, architecture and update capability; "unknown" in place of `0.1.0`. The change of K8 (`contracts/daemon-push.md`) in the same branch. Hub API, then `anima`, then the MCP read, then the Device page. | R-897 | Built on branch `updates/u29-version-report` (this commit): the member `daemonBuild` of K8, the migration 0729, `Device.daemonBuild`, `anima daemon status` and `anima device get`, the MCP read `anima_device_get`, and the About card. No daemon reports `unit` until U28 or U6 installs the second unit. On a hub that is older than R-897, the three reads ask again without `daemonBuild` and show it as null (R-790, HT-505). | `d7d8cc125` and `0e71c886b` (a hub older than R-897) |
| U30 | ROL-070: `anima-hub migrate` accepts a ledger row of a newer release that obeys ROL-034 and refuses each other row that it does not know; `anima-local-hub` can then start the previous hub again after an update. When U30 is released, the check `rol-070` of the gate `versions` passes and becomes required: its line in `WAITING` (`deploy/versions/gates.ts`) goes (OD-W67, decided A). | R-896; OD-W67 | Built on branch `updates/u30-newer-ledger` (section "The way back across a newer ledger as built (task U30)"): each `migrate` names the migrations of its release that obey ROL-034, with their checksums, in `public.anima_compatible_migrations` (K2 0941), and an older `migrate` keeps an unknown ledger row only when it is named with the same checksum. The check `rol-070` of the gate `versions` can pass only when a release that holds U30 is the previous release. Not proved by the gates: HT-475. | `bec5af9a7`, `169666525`, the commit that moves the migration to 0941 and the merge into `dev` that records them. |
| U31 | R-899: the device link (`anima-link`) reports whether other devices use this computer as a VPN exit, and the desktop application waits for it before a restart by itself (UPD-013 as changed by R-896, UPD-003). Link first (one read of the link state, Go, `link/`), then the shell. If the fact has a hub field, the `anima` command and the MCP read follow (CMD-030). | R-899; U18 | Built (section "The restart into an update as built (task U18)"): the device link counts the devices that use this computer as a VPN exit (`exitPeers` of `anima-link ctl status`), and the desktop application puts that exit on the list of UPD-013 and does not restart by itself while a device uses it; a link that does not answer is read as used. No hub field, so no `anima` command or MCP tool (CMD-030). Not proved by the gates: HT-474. | `7f9b9aaf8`, `c9ec4757c` and the merge into `dev` that records this. |
| U32 | Restore a signed-in desktop after a restart while the link starts. Keep the check of the listener before access to a token. | Operator request after the Nightly update, 2026-12-23 | Built locally. Integration and the signed update check (HT-449) remain open. | Local branch `fix/nightly-audit-1223` |
| U33 | Read the devices on the link when the hub lacks optional traffic fields (LNK-004, LNK-019). | Operator request after the Nightly update, 2026-12-23 | Built locally. Integration and the signed update check (HT-449) remain open. | Local branch `fix/nightly-audit-1223` |
| U34 | Read the Hosting catalogue when a hub lacks optional recipe fields. | Operator request after the Nightly update, 2026-12-23 | Built locally. Integration and the signed update check (HT-449) remain open. | Local branch `fix/nightly-audit-1223` |
| U35 | Show the state of VPN nodes when the hub cannot give all link fields. | Operator request after the Nightly update, 2026-12-23 | Built locally. Integration and the signed update check (HT-449) remain open. | Local branch `fix/nightly-audit-1223` |
| U36 | Show the result of the read of paired Android devices in Hosting. | Operator request after the Nightly update, 2026-12-23 | Built locally. Integration and the signed update check (HT-449) remain open. | Local branch `fix/nightly-audit-1223` |
| U37 | Count the applications and machine issues in Hosting with the same rules as the filters. | Operator request after the Nightly update, 2026-12-23 | Built locally. Integration and the signed update check (HT-449) remain open. | Local branch `fix/nightly-audit-1223` |
| U38 | Give each desktop route its own accessible title after navigation. | Operator request after the Nightly update, 2026-12-23 | Built locally. Integration and the signed update check (HT-449) remain open. | Local branch `fix/nightly-audit-1223` |
| U39 | Restore the previous safe workspace. Explain the hub version and connection state. Simplify Hosting navigation and controls. Distinguish installed models from files on a machine. | Operator request after the Nightly update, 2026-12-23 | Built locally. Integration and the signed update check (HT-449) remain open. | Local branch `fix/nightly-audit-1223` |

U6 to U8 implementation and fleet acceptance are separate milestones. U9 must
exercise ROL-034 and both mixed-version pairs of ROL-037; U11 covers the Stage B
security boundary. A record containing `database: compatible` does not prove
these checks. ROL-036 retains its existing exception and operator-confirmation
rules. These are fleet acceptance dependencies, not new blanket gates on desktop
publication. The recommendation about U9 before other persons' hosted-hub updates
in the hosted-hub section remains a recommendation, not a new R-189 ruling.

The [release record in releases.md](../procedures/releases.md#release-record) owns
published desktop versions. The published macOS builds 0.2.0 and 0.2.1 predate U1.
On 2026-11-28 both macOS feeds still reported 0.2.1 and the Linux feed returned
404. The successful packaging job at `abfffd8c` is evidence of built artifacts.
HT-036 records the public release and installed application checks. A daemon
version report by itself gives no evidence that the machine can take a rollout.

## The bootstrap of a legacy daemon as built (task U28)

This section records how U28 builds ROL-044 for R-897. The requirements stay in "Requirements". The
[procedure](../procedures/daemon-bootstrap.md) gives the steps for the operator, and the
[U28 record](../research/updates/u28-bootstrap.md) gives the trial on a disposable VM.

- **The command.** `anima-daemon bootstrap --version <version> [--from-release-host | --from <folder>] [--plan]`, on Linux x86-64,
  as root (`crates/daemon/src/bootstrap/`). It is a command of the machine, like `anima-daemon install`. It has no
  hub API, no `anima` command and no MCP tool: it replaces programs as root and makes a trust decision
  (Section 7 of the [command line plan](cli-mcp-plan.md)), and the legacy daemon has no route to ask for it.
  It changes no contract; the fetch from the hub needs a change of K8 (below).
- **The legacy install.** `anima-daemon install --system` (`crates/daemon/src/units/plan.rs`) wrote
  `/etc/systemd/system/anima-daemon.service`, which starts `<program> run` as the account `anima-daemon` with
  `ANIMA_DAEMON_HOME=/var/lib/anima-daemon`. The command reads the effective unit from systemd (its fragment and
  its drop-in files) and refuses each other form: a unit of a package, a user unit (R-909 item 2),
  an `ExecStart=` that is not one plain `<program> run`, a different account or a different home. A drop-in file
  stays when the unit is replaced, so the command refuses, by the name of the file, a drop-in file that sets
  `ExecStart=`, `User=`, `Group=`, `DynamicUser=`, an empty `Environment=`, `UnsetEnvironment=` or
  `EnvironmentFile=` (S5 of the U11 review of U28).
- **The state (ROL-018).** The home is already the home of the layout of U6-daemon, so nothing moves. The
  command checks that the home and its `token` and `daemon.json` are real entries of the account, closed to
  others, and it opens no file in the home. The record compares the digest, the owner, the mode and the inode
  of each file of the home before and after each case.
- **The source of the release (R-909 item 1).** By default the command fetches the release from the hub
  of the machine over the routes of K8 Section 8.3, with the client `hub/update.rs` of U6-daemon (the same bytes). With
  `--from-release-host` it fetches `https://releases.anima.ing/linux-x86_64/<version>/` (no redirect, no proxy) and
  prints the SHA-256 of the program for the operator to compare. `--from <folder>` reads a folder, for a trial. The
  fetch runs in a second process of the same program as the account `anima-daemon`, with an empty environment, so
  that the daemon reads its own configuration, token and key as their owner. Root never reads the token, and the hub
  address and the token are only in the memory of that process; no message holds them (LOG-007). Root reads only
  the exit status of that process and the folder `/var/lib/anima-daemon-bootstrap-release`, which it empties before
  and removes after. Only a run that changes the machine fetches; `--plan` takes no lock, makes no folder and
  fetches nothing. The second process starts as root and takes on the account by itself, before it does anything
  else (S1 of the U11 review): a session of its own, so it has no controlling terminal and cannot type into the root
  shell of the operator; then no groups, the group and the user of the account, which makes it "not dumpable", so
  the account cannot trace it; then no new privileges and `SIGKILL` when root ends. Root stops it after 15 minutes,
  also when the account stopped it. The workspace forbids `unsafe`, so `Command::pre_exec` is not used.
- **The fetch from the hub needs a hub release that holds U6-hub.** R-908 item 4 changes K8 Section 8.3: the hub
  also gives a device whose newest batch has no member `update` the release that it would tell that device, never
  lower than its `daemonVersion` (ROL-012). U6-hub builds that side. A hub without it answers 404 `NO_RELEASE`, and
  the command then says to run again with `--from-release-host`; it changes nothing before that answer.
- **The check of the release (ROL-010, ROL-011).** The command reads `anima-daemon`, `release-record.json` and its
  signature from one folder, with no link followed and a limit on each size,
  and checks them with `release_record::check` and the key that it holds. It refuses a release lower than its own
  version (ROL-012), and a release of the other channel: R-900 item 1 lets the second unit take a record of either
  key because the hub chooses the channel, but the bootstrap has no hub to choose, so it keeps the channel of its own
  program (a nightly is `0.0.N` today; U17 changes that form and this rule with it). It checks the release once: the
  SHA-256 that it prints and the record that it installs come from that one check. It copies the program through the
  check of the record before it changes anything, so a refused file stops nothing and starts nothing.
- **The layout.** The program goes to `/usr/local/lib/anima-daemon/anima-daemon`, with the hard link
  `anima-daemon.updater`, and the units `anima-daemon-update.service` and `anima-daemon-update.path` go to
  `/etc/systemd/system`: the layout that the function `second_unit` of U6-daemon finds. The command makes
  `/usr/local/lib/anima-daemon` with mode 0755 and refuses it if it, or a folder above it, is not a folder of root
  that only root can write (F6 of U11, and S6 of the U11 review of U28; a folder with the sticky bit is allowed above); it writes the first link `anima-daemon.updater` and the new `ExecStart=`, and tests prove all
  three. The two unit files in
  `crates/daemon/units/` are the same bytes as on the branch of U6-daemon. The new `anima-daemon.service` is the
  template of `anima-daemon install --system` with the new program. Drop-in files stay. A line of the legacy unit
  that the new unit does not hold is not copied: the command prints only the names of those directives and keeps
  the legacy unit in `/var/lib/anima-daemon-bootstrap/`.
- **The check (ROL-029, ROL-030, OD-ROL-25).** The command starts the new daemon and waits for the mark of the
  check of U6-daemon (`/var/lib/anima-daemon/check/good`, the version and the invocation of the unit). It fails
  after 3 failed starts, a stop of the unit, or 3 minutes with no mark. Only then does it start the path unit of
  the second unit. Before U6-daemon is in a release, each real run rolls back after 3 minutes.
- **The way back.** A failed check puts the legacy unit back, removes what the command made and starts the legacy
  program, which never moved. A journal in `/var/lib/anima-daemon-bootstrap/` makes a second run safe: a machine
  with the second unit changes nothing, and a run that stopped before its end is rolled back first. A lock file
  refuses two runs at the same time. The folder must be a folder of root with mode 0700. The copy of the legacy unit
  is written before the journal that names it, and the journal holds its SHA-256, its mode, its owner and whether it
  was enabled. A rollback puts back only a copy with that SHA-256, with that mode and owner, and enables or disables
  the unit as it was; then it removes the copy, so a later run never takes it for its own (S3 and S4 of the U11
  review).
- **The user units.** The command looks for a user unit of the daemon in the home of each account, so that its
  refusal names it. It does not read a home on a file system of the network, one that is mounted on use, or one of
  FUSE (`/proc/self/mountinfo`), so a server that does not answer cannot stop it.
- **The keys (R-900 items 1 and 2).** The bootstrap trusts the keys of the second unit
  (`update::ReleaseKeys::built_in`): the stable and the nightly updater key, and, in a debug build with the feature
  `test-release-key`, the key of `ANIMA_DAEMON_TEST_RELEASE_KEY` for a trial. A release build refuses that feature.
- **One copy with U6-daemon.** The bootstrap uses the code of the second unit and holds no copy of it: the folders
  (`update::layout::Layout`), the writes and the last step of each read (`update::files`, with the refusal of a file
  with a second name or of another owner than its folder, F3 of U11), the mark of the check (`update::trial::Mark`),
  the keys, the checked copy of the program (`update::copy_checked`), the two unit files and the hub client
  (`hub/update.rs`). It keeps only what is its own: the walk from `/` with no link followed, the folder rules of F6,
  the legacy unit, its journal, its check loop and its fetch as the account of the daemon.
- **A risk that stays.** During the check the new daemon can write files in the home. After a rollback the legacy
  daemon reads them. ROL-018 forbids a release to write them in a form that the previous version cannot read; that
  is the same rule as for a rollback of U6-daemon, and the trial with stand-in programs cannot show it.
- **A cut run waits for the next run.** A run that is killed during the check leaves the new daemon, with no check,
  in place until the command runs again (finding 3 of the U28 record). The path unit of the second unit starts only
  after the check passes, so the second unit does not act on that version. A timer that rolls back by itself is not
  built.
- **The final U11 pass (2026-12-18), the bootstrap.**
  - B1 (ROL-015, ROL-030): the install enables only `anima-daemon.service`; the units of the update are enabled after
    the check, so after a restart of the machine a cut run has no second unit that acts on a version with no check.
    A rollback also removes `anima-daemon.previous` and `anima-daemon.older`, so the folder that the run made goes.
  - B2: the run after a cut run only rolls back, with no fetch and no release, and says to run again
    (`CutRunRolledBack`). The procedure keeps the printed SHA-256 as information only.
  - B3 (ROL-012): the fetch process runs the legacy program with `--version` (no shell, no environment but `PATH`,
    10 seconds, 64 bytes) and leaves what it printed in the release folder; root reads it as a hostile file, and a
    release lower than that version is refused (`LowerThanLegacy`). An unknown version keeps the rule of the own
    version, with one line that says so. With `--from <folder>` the version is unknown.
  - B4: the unit text is read in lines as systemd reads them (an odd number of backslashes continues a line, a
    comment line is dropped also inside a continued line, `\r` and `\0` end a line, a first byte order mark is
    dropped); `NeedDaemonReload=yes` is refused, with the advice to reload systemd and look at the unit again.
  - B5: step 3 of the procedure names the second source of the SHA-256 (the summary of the release run, or the check
    by hand of `releases.md`) and reads the program with `sudo`.
  - B6: a unit file or a drop-in file of the daemon, or its folder, that is not of root or that another account can
    write is refused by its name.
  - B8: the folders above `/usr/local/lib/anima-daemon` are checked again after the folder is made.
  - B9: the fetch process makes itself not dumpable and stops when it holds a capability after the change of the
    account.
  - B10 (LOG-007): the list of dropped lines names only words of the form of a directive.

## The restart into an update as built (task U18)

This section records how U18 builds UPD-003, UPD-004, UPD-005 and UPD-013 of the design specification, as R-895 and
R-896 changed them. The requirements stay there.

- The download and the install. The client asks the updater plugin for a check. Then it gives the resource of the
  update to the shell command `update_download`. The shell downloads the file, and the plugin verifies the signature
  (UPD-002). The shell installs the update at `RunEvent::Exit`, after it stops the device link, whose program is in the
  bundle. The plugin verifies the signature again before it writes. The web view does not have the permission
  `updater:allow-download-and-install`.
- The kept file (R-896). The shell writes the verified bytes to one file in the folder `update` of the app's own folder
  of this user (`apps/desktop/src-tauri/src/desktop/kept_update.rs`). It writes a partial file and then renames it, so a
  crash leaves no half file under the name of a download. The folder has the mode 0700 and the file 0600 on macOS and
  Linux. A version from the feed names the file only when it is a plain name (letters, digits, `.`, `-` and `+`, no
  `..`), so the feed cannot name a different file. A new download removes each other kept file. After a crash or a
  forced quit, the check at the next start offers the same version. Then `update_download` reads the kept file and
  verifies its signature with the update of that check. If the signature verifies, the shell does not download again.
  If not, it removes the file and downloads again. At the exit the shell reads the file, and the plugin verifies it
  again before the install. Then the shell removes the file. If the file cannot be written, the bytes wait in memory and
  the process log has one fixed line. No line names the path or the content of the file (LOG-007).
- One exit for each restart. "Restart to update" and the restart when idle call `relaunch` of the process plugin
  2.4.0. That is `AppHandle::request_restart`. In Tauri 2.12.5 it sends `RunEvent::Exit` and then starts the new
  process (`app.rs`, `request_restart` and `RuntimeRunEvent::Exit`). Thus the quit and the two restarts install at the
  same place. The issue tauri-apps/tauri#13047 was not read (no network in the session). The source of Tauri 2.12.5
  shows that a restart from a command goes through the exit. Thus the issue does not stop this design. A real update
  (HT-449) must show that the new version starts.
- The list of UPD-013. The shell command `update_restart_facts` reads, from the states that `on_run_event` stops: a
  build step that runs, the device link when the app runs it and no unit keeps it, the system VPN of this computer
  through an exit (`link::exit`, which also keeps the window open), an install of the daemon that runs
  (`daemon::Installing`), and a remote desktop that this computer hosts. It also reads whether the window is hidden or
  minimised. The client adds the live sessions of the window.
- The hub on this computer (R-896). The same shell command asks the hub of this computer itself, also when the window
  is signed in to a different hub: the shell runs `anima-local-hub busy`, which runs `anima-hub busy` of the installed
  hub on its database. That prints one line with the number of live sessions of each operator and the number of builds
  that a builder holds (`claimed`, `building`, `uploading`). It prints `null` when the hub does not run. The shell and
  `anima-local-hub` take only that line, of at most 256 bytes. An answer that is not read is "unknown", and then the app
  does not restart by itself. `anima-hub busy` is a command of the hub computer, as `anima-hub operator show` is. It is
  not a field of the hub API, so it has no `anima` command and no MCP tool (CMD-030).
- The idle rule. `apps/client/src/lib/updates/restart/idle.ts` is a pure function of the facts and the time. The
  schedule (`idle-restart.ts`) looks once a minute while an update is ready. It reads the shell first and the input,
  the typed text and the sessions of the window after it. A fact that it cannot read is not idle. A restart that fails
  is written once to the process log, and the app does not try again by itself.
- Typed text. A field counts from its first focus. Its value at that time is the saved value. A submit of its form saves
  it again. A field that leaves the page drops out. Thus a value that the page changes after the focus counts as typed,
  and the rule errs toward no restart.
- The screen. Before each restart for an update the client keeps the path of the screen in local storage. The next
  start opens it once, when it is at most 10 minutes old and is a path of the client.
- The banner says "Anima <version> is ready" (UPD-004).

Decided by R-896:

- When this computer runs the hub, the banner always says that the hub stops. That line alone does not stop the
  restart by itself, because UPD-003 makes the app idle when the hub has no live session and runs no build.
- On Linux the exit closes the remote desktop of wayvnc too (`link::wayvnc::close`). It is on the list with the remote
  desktop of a Mac, so that the list and the exit agree.

U18 puts on the list the state that the app holds, `link::exit`, the system VPN of this computer through an exit.

Task U31 (R-899 item 5) adds the exit of this computer that other devices use. The device link counts each device from
the start of its exit offer until its exit has closed (`exit.Peers` in `link/exit/peers.go`; a device link with no
counter gives no exit), and `anima-link ctl status` gives the count as `exitPeers`. The shell asks the link of the
device folder, whether the app or a unit of the user runs it, at each look of the idle rule (`link::exit_peers`), and
puts "Ends the VPN exit that other devices use through this computer." on the list (`shared-exit`). Only a count of
none, or no device link, lets the app restart by itself: a link that does not answer, that answers late or that gives
no count is read as used, so a restart never cuts the devices that go out through this computer. "Restart to update"
is not blocked. No hub field: CMD-030 does not apply. Not proved by the gates: a real exit with a real device
(HT-474).

## The rules of a rollout as built (task U5)

The merged hub domain `crates/hub/src/fleet/rollout/` holds the rules as pure functions. The time and each fact of a machine are parameters. The functions have test callers. U6 must call them in the running hub.

| Rule | Function | What it decides |
| --- | --- | --- |
| Who is in a rollout (ROL-028, ROL-043, ROL-044) | `place` | A machine is included when its token did not end, its daemon has the update function, its switch is on, it is not held, the hub holds a release of the version for its target, and its version is lower. If not, the reason is one of six. A machine that is not connected and a busy machine are included |
| The first machine (ROL-025) | `first_machine` | The first machine, in the order given, that is connected, is not the machine of the hub and runs no job. None when no machine is such: the operator then selects one |
| The steps (ROL-023) | `steps`, `step_size` | The first machine alone, then the others in their order. A step has at most a quarter of all the machines of the rollout, rounded down, and at least one: 10 machines give steps of 1, 2, 2, 2, 2 and 1 |
| What comes next (ROL-026, ROL-027, ROL-039) | `next`, `standing` | Start a step, record that a step is good, stop, finish, or wait. A step is good when no machine of it is still updating, checking or busy. A machine that is not connected, or that the hub tells nothing (held, set off, no update function, token ended), leaves its step. A rollback or a refusal in a started step stops the rollout until the operator continues after that machine. The next step starts 10 minutes after the time that the hub recorded for the good step; for an automatic rollout, 1 hour after the first machine (ROL-047) |
| What the hub tells a machine (K8 Section 8.2; ROL-031, ROL-032, ROL-040, ROL-045) | `instruction` | A version or nothing. Nothing to a machine that has the version, that refused it, or that rolled back from it 2 times, until "Try again". "Roll back" tells the previous version of the machine until the machine has it |
| The way to the newest release (ROL-041) | `next_hop` | The newest release when its record says that it can replace the installed version; if not, the highest held release below it that can |
| The state that the client shows (K8 Section 8.4) | `state` | The 12 states, in the order of the table of the contract |

Three points that the requirements did not fix, and how they are built: a quarter is of all the machines of the rollout, the first one included; a step waits for a busy machine (OD-ROL-17, decided by R-733); a release that a machine refused is told again only after "Try again", as a rollback after 2 tries is.

Left for task U6: the tables of a rollout and of its steps, the times that `next` reads, the audit entries (ROL-022), the hold of a machine by the operator, and the reading of the `update` member of a batch into these types.

## The hub side of U6 as built (task U6-hub)

This section records what task U6-hub builds on the branch `updates/u6-hub` (2026-12-18), and what waits. The
requirements stay in "Requirements" and in K8 Section 8.

What is built (`crates/hub/src/fleet/rollout/release/`, `rollout/said.rs`, `crates/hub/src/main/update.rs`):

- **The read of a release (ROL-005, ROL-006).** `fetch` reads `<target>/<version>/release-record.json`, its
  signature and then `anima-daemon` from the origin of `ANIMA_RELEASES_PUBLIC_BASE` (K7; `https://releases.anima.ing`
  when it is not set). The client follows no redirect. Each length that the host gives is ignored: the record stops
  at 64 KiB, the signature at 1 KiB (K8 Section 8.3), and the file at the size that the checked record gives. A body
  that passes its limit is refused as it arrives. The address of the file is made from the target, the version and
  the file name of the checked record as path segments; an origin with a path or a query is refused. The timeout of
  the client limits each read, and one deadline limits the read of the whole release (`FETCH_DEADLINE`, 30 minutes:
  the largest file of ROL-010 at about 150 KB/s). At the deadline the read stops with `Late` and leaves nothing, so a
  host that sends a few bytes at a time cannot hold the hub.
- **The check (ROL-007, ROL-010, ROL-011).** The record and its signature are checked with the code of the crate
  `release-record` (the same check as `anima-hub release check-record` and as the machine), with the public key that
  is in the program of the hub (`rollout::release::PUBLIC_KEY`; a test holds it equal to `plugins.updater.pubkey` of
  `tauri.conf.json`). The program file is read only for a record that passed its check. Its size and its SHA-256 are
  checked as it is written. A refusal has the code of K8 Section 8.1. A release that fails a check leaves nothing.
- **The folder (ROL-008).** `Shelf` keeps one folder `<target>/<version>/` for each release, with the record, its
  signature and `anima-daemon`, mode 0700 for the root and for the folder of each release, and 0600 for the files. A release comes in through a
  private folder of its own and gets its place with one rename. After each read the hub keeps the two highest versions
  of each target, and each version that a machine runs or keeps as its previous version (`prune`): a rollback that the
  hub asks for fetches the release of the version that the machine goes back to, and fails with `fetch_failed` when the
  hub removed it (U6-daemon VM record, finding 5). Each read of the folder (`held`) checks each release again, and
  removes a folder that fails, because the folder is a copy and not a source of trust.
- **The command `anima-hub update fetch <target> <folder> [<version>]`.** It runs the read, the check and the
  keeping on a computer of the hub, with no secret and no other setting. Without a version it reads the release of
  this hub. It prints the version, the target and the size. It is a command of the hub program, as
  `anima-hub release check-record` is, not a function of the hub API, so it has no `anima` command and no MCP tool
  (CMD-030).
- **The version of the hub (ROL-051).** `hub_release` is `ANIMA_VERSION` of the release build. The desktop bundle
  already sets it (`trial-bundle.sh`); `deploy/hub/Dockerfile` now gives the hub build `ANIMA_RELEASE_VERSION` as
  `ANIMA_VERSION`. A build with no release version fetches no release by itself.
- **The rules of the two update routes (K8 Section 8.3).** `served` gives a kept release only to a device to which
  the hub tells that version now, and only for the target that the device gave in its newest `update` member; each
  other request is `404 NO_RELEASE`. `program_file` refuses a file whose length is not the size of the record.
  `FileTurns` gives two turns; a third request waits at most one minute for a turn (`release/sending.rs`, U11 F1).
- **The reading of the `update` member (K8 Section 8.1).** `said` reads the member into the facts of the rules of U5
  (`Said`): a target that the hub does not know names no release, a cause that it does not know is `failed`, and a
  version text that is not `MAJOR.MINOR.PATCH` names no previous version and no try.

Tests: `crates/hub/src/fleet/rollout/tests/` (`release.rs`, `release/kept.rs`, `said.rs`, `serving.rs`), with a
release host on a loopback port and throwaway keys: a good release, a record of a different key (no program file is
read), a changed and a longer program file, a record of a different version, a record and a signature past their
limits, a 404, an origin with a path, the two highest versions, a kept file that changed on disk, the folder mode and
the removal of what a stopped fetch left, and a property test of the bounded read of a body in any chunks.

What R-900 permits, and how it is built (`crates/hub/src/fleet/rollout/`, `crates/hub/src/fleet/metrics/ingest/update.rs`,
`crates/anima-cli/src/updates/`):

- **The tables (K2, migration 0940).** `rollout.machines` keeps the newest `update` member of each machine, the time
  and the version of its batch, the hold of the operator, the version that the hub told last and the "Try again" of
  ROL-032. The push writes it in its own transaction, so the rules of a rollout read no table of `metrics`.
  `rollout.rollouts` and `rollout.steps` keep each rollout, its steps and their times, so the steps of ROL-023 and the
  count of ROL-032 survive a restart. `rollout.releases` keeps the releases that the folder held at its last check.
  `rollout.setting` keeps "Update automatically" (default "Machines and hub", R-897), its window and the newest read of
  the release host.
- **The update routes (K8 Section 8.3).** `POST /daemon/v1/update/record` and `POST /daemon/v1/update/file` take the
  daemon token, read the machine from `rollout.machines`, check the kept release again with the public key, and serve
  it only to a machine to which the hub tells that version (`served`). A machine whose
  newest batch has no `update` member also gets the highest kept release of the asked target, when that version is not
  lower than its `daemonVersion` (R-908 item 4, ROL-012; `Shelf::newest`); a machine with no batch and a machine of the
  Anima OS image get none. Each other request is `404 NO_RELEASE`. The file route holds the turn of the device and one
  of the two file turns until the last byte. A watch ends the file after 10 minutes, or after 30 seconds when its rate
  is below the rate of that deadline, also when the client stops reading (U11 F1).
- **The read of the release host (ROL-006).** At start and each 4 hours the hub reads the release of its own version for
  each target, and each version that a machine runs or keeps as its previous version (`store::needed`). The fault of the
  read is kept; the fault of the version of the hub comes first. Each release that a machine runs or keeps and that the
  release host does not have (an answer 404) is kept in `rollout.setting.read_missing` and given as
  `releaseHost.missing` (R-908 item 3); `anima update status` prints one row "Missing on host" for each. The read runs only when
  `ANIMA_RELEASE_STORE` is set (K7).
- **The instruction (ROL-009).** The answer of a push carries `update` with the version of the newest rollout whose step
  for the machine started, or the previous version of the machine after "Roll back". The hub keeps the version that it
  tells in `told`, and serves only that version. A rollback tells the previous version only when it is lower than the
  installed one (ROL-012, U11 F2).
- **The rollouts (ROL-023 to ROL-032, ROL-046).** Each minute the hub plans and moves each rollout (`running/advance.rs`):
  it starts the next step, marks a step good, and halts at the first machine that rolls back or refuses (ROL-027). An
  automatic rollout starts once for each release (a unique index) in the window of ROL-048. The device of kind `hub`
  is the hub's own computer (`devices::hub_computers`): it is never the first machine, and it goes alone in the last
  step (R-908 item 2; `steps::planned_steps`).
- **The update check (R-908 item 1).** A check of the kind `update` (`CheckType::Update`, migration 0327; at most one
  for each device, the unique index `checks_one_update`) is kept for each machine whose newest batch has an `update`
  member, and removed when a batch has none (`checks::keep_update_check`, after the commit of the push). The scheduler
  never runs it. A new try that rolled back for a cause other than `asked` reports Down, and a new `installed` reports
  Up (`push::reported`); a halt of a rollout at a machine reports Down, and "Continue" past it reports Up. The reports
  go through `checks::report_update_check`, so the notifications come from the observations of the check, as for each
  other check. The rollout domain uses the public face of `checks` only (K3).
- **A rollback that the hub asked for (U6-daemon VM record, finding 3).** The daemon names the version that it left in
  `last.version`, with `rolled_back` and the cause `asked`, and `daemonVersion` is the version that it went back to. The
  hub keeps and shows the pair as the daemon gives it. Such a rollback is not a failed machine of a step
  (`progress::standing`), spends no try of ROL-032 (`instruction`), and its event has the severity information.
- **A loss of power in the check (U6-daemon VM record, finding 2).** The daemon counts it as one failed start, and the
  try goes on. The hub reads only `last.tries` and `last.result`, so it needs no change: the count of the daemon is in
  the tries that the hub shows.
- **One open rollout (ROL-022).** The check that no rollout is open and the insert of the new one are in one
  transaction (`store::begin`), and the unique index `rollouts_one_open` of migration 0940 lets only one rollout be
  open (running, paused or halted for a machine). Of two presses at the same moment, or a press and the automatic start,
  the second gets "A rollout is in progress." (the automatic start then does nothing). The unique index
  `rollouts_automatic_once` keeps one automatic rollout for each version (ROL-050).
- **The hub API (K1).** `Device.update` gives the state of K8 Section 8.4 with its cause, the told version, the version
  available, the tries and the hold; a loader reads it for a list of devices with one read of the releases and the
  rollouts, one query of the machines and one of the daemon tokens (API-005). `updates` gives the version of the hub, the releases that it holds, the versions in
  use, the rollout in progress, the setting and the newest read of the release host. The mutations `startRollout`,
  `pauseRollout`, `stopRollout`, `rollBackRollout`, `holdDeviceUpdate`, `tryDeviceUpdateAgain` and `setUpdateSetting`
  refuse an API key (OD-ROL-9) and write an audit entry.
- **The command line and MCP (CMD-030).** `anima update status|start|pause|continue|stop|rollback|hold|try-again|set`.
  The MCP read `anima_update_status` (tool set `releases`) gives the same facts as `anima update status`. The mutations
  have no tool ([cli-mcp-plan.md](cli-mcp-plan.md) Section 7).

Tests: the rules and the folder in `crates/hub/src/fleet/rollout/tests/` (they need no database), and the update routes
and the push in `crates/hub/src/fleet/metrics/ingest/tests/update.rs` (they need PostgreSQL and run on GitHub).

Points that are known and not built:

- **The version report (U29).** The target of each machine comes from the `update` member of its batch.
- **The channel of a machine.** Each daemon build trusts the stable and the nightly key, so only the hub keeps a
  machine on its channel (answer of the operator on U6-hub, 2026-12-18). The hub checks each record with the key of
  its own channel, and a record of the other key is refused (`record_signature`); so the hub keeps and serves only
  releases of its channel. A hub has one channel (R-790), and each of its machines has that channel.
- **The nightly key.** A nightly daemon release is signed with the nightly key, and the hub holds only the stable key.
  A hub on the nightly channel (U16) needs the nightly key in its program too.
- **The hosted hub.** The image of the pool is built by the private repository. It gets a release version only when
  that build gives `ANIMA_VERSION`; that is a point for the pool plan.

## The U11 review of the hub side (task U6-hub)

The U11 security review of commit `c3edfe5bd` asked for six changes. Task U6-hub makes them on the branch
`updates/u6-hub`. The regression tests are in `crates/hub/src/fleet/rollout/tests/review.rs`; the tests of F4 and F6
need PostgreSQL.

- **F1 (K8 Section 8.3, ROL-027).** A third file request waits at most one minute for one of the two file turns
  (`FileTurns::take`, `FILE_TURN_WAIT`), then gets `503 UNAVAILABLE`. A watch ends a file after 30 seconds when its rate
  is below 256 MiB in 10 minutes (`too_slow`, `start_sending`), and ends it at the deadline, also when the client stops
  reading. A file turn goes only to a device that the update routes serve: a device that an open rollout tells a
  version, a device that rolls back, or a device of the legacy route of R-908 item 4 (`served` runs first). The daemon
  side (a `503` is "busy", not a try) is a change of U6-daemon.
- **F2 (ROL-012).** `served` no longer gives the claimed `previous` of a device. A rollback is a told version, and the
  instruction tells the previous version only when it is lower than the installed one (`instruction`, `Aim::Back`).
- **F3 (ROL-026, ROL-039).** A device that waits for its file or gets it is connected (`Machine::sending`, from
  `FileTurns::sending`), so the turn that its file holds does not make it leave its step. The first step is never good
  while no machine in it passed its check (`progress::next`). No contract changes.
- **F4 (ROL-022, ROL-052, LOG-005).** The automatic start writes an audit entry (actor Hub, target
  `updates.rollout`) and its event in the transaction of `store::begin`. `advance` takes the version of the hub as a
  parameter (`Tick::hub_version`), so the core reads no build constant (CQ-021). The start takes a version only when
  each held record of it may be taken by an automatic rollout.
- **F5 (ROL-017).** `anima-hub update fetch` removes no release: the hub prunes with the versions that the machines
  need, and writes `rollout.releases`, at its next read. The folder of kept releases has a lock file: `open`, `keep`
  and `prune` take its lock, each incoming folder has a lock of its own while its fetch runs, and `open` removes only
  an incoming folder whose lock nobody holds.
- **F6 (ROL-027).** `mark_step` writes a step only while its rollout is not paused, stopped or rolled back, so a pause
  that came after the turn read the rollout wins.

Points that stay as they are:

- **Two hubs.** Two hubs on one database can each write the event of the same halt, so the event can be there twice.
  The halt itself is written once. This stays as it is (U11 review, information item).
- **A first step whose machines all left.** By F3 such a step waits until the operator acts (hold, continue, stop or
  roll back); before, it became good with no machine that passed.

### The final pass of U11 on the hub side

The final pass of U11 over the whole of stage B (tree `7543e3cf1`, 2026-12-18) found ten points on the hub side, H1 to
H10 ([U11 record](../research/updates/u11-stage-b.md)). The corrections of the daemon and the bootstrap are in the
sections "The replacement of the daemon as built" and "The bootstrap of a legacy daemon as built". Each new test failed
before its correction.

- **H1 (ROL-032).** One "Try again" let a machine whose failure repeats with the same text try again for each push for
  up to one hour. The request of the record of the version of the press now spends the press (`rollout::spend_again`,
  in `metrics/ingest/update.rs`); a newer press stays.
- **H2 (ROL-031, ROL-032, ROL-041).** "Try again" sent nothing for a release between or for the previous version of a
  rollback. The aims carry the version of the press (`Aim::Forward { press }`, `Aim::Back { press }`), and the told
  version carries `again` when it is that version.
- **H3 (ROL-027, ROL-050).** A failed try of a release between did not stop the rollout. It now stops it, only when that
  release is the release between that the hub tells the machine now (`next_hop`): the newest try stays until the next
  try ends, so an older failed try of a different release stops nothing.
- **H4 (ROL-008, ROL-017).** The check of the kept releases removed a folder for each fault of input or output, and
  without the lock of the folder. It now holds the lock, removes a folder that the check refuses or that has a missing
  file, and keeps a folder that cannot be read (the read reports the fault `disk`).
- **H6b (ROL-012).** When the hub cannot read its newest release, the route of R-908 item 4 now serves no release.
- **H8 (ROL-027, ROL-028).** A hold forgets the version that the hub told the machine, and a stop or a rollback forgets
  the version of the rollout told to its machines, so no update route serves it before the next push.
- **H10 (ROL-022, R-908 item 3).** A halt at a machine writes an audit entry with its one event; a read of the release
  host keeps at most 256 missing releases.

Points that stay as they are: a press is spent also by the record request of a try that started without `again`; after
a stop, a machine that the hub told a release between can still fetch it until its next push (H8); the points H5, H6a,
H6c, H7, H9 and H10c to H10e are information.

## The automatic update of machines as built (task U8)

U6-hub built the automatic rollout (section "The hub side of U6 as built"). Task U8 proves it through the minute pass
of the hub (`running/advance.rs`) against PostgreSQL, with a moving time (`rollout/tests/automatic/`), and corrects two
faults of ROL-050.

- **ROL-046.** With "Off" the hub starts no rollout by itself; with "Machines" it starts one of its own version; the
  default "Machines and hub" is proved by the test of the migration default.
- **ROL-047.** The hub keeps a rollout as automatic and reads it back with its pace: the second step starts 1 hour after
  the first step was good, and each next step 10 minutes after the step before it was good.
- **ROL-048.** A step of an automatic rollout starts only in the window; a step of a rollout that a person started
  starts at any time. The rollout itself is made outside the window, and its steps wait.
- **ROL-050, the second start.** The hub starts a version by itself only when no rollout of that version ever started,
  by a press or by the hub (`store::ever_started`, with no limit). Before, the check read only the 20 newest rollouts:
  with more than 20 newer ones, each pass tried an insert that `rollouts_automatic_once` refused, and after a stopped
  rollout that a person started the hub started the version by itself.
- **ROL-050, the notification.** A halt reports the update check down before it keeps the halt. Before, a failed
  report after the halt was lost for good, because the next pass saw the halt and did nothing. Now a failed report
  keeps no halt, and the next pass tries again; a failed halt after the report gives one more down report.

Points that stay as they are: what "Off" does to an open automatic rollout (OD-W74, open); "Continue" past a machine
keeps the continue before it reports the update check up (`graphql/rollouts.rs`), and the operator gets the error of a
failed report. The fleet acceptance on disposable machines is HT-472.

## The way back across a newer ledger as built (task U30)

R-913 decides OD-W89 (A). Task U30 builds it for ROL-070.

- **Which migrations a release names.** Each migration of the program (`anima_hub::MIGRATIONS`) obeys ROL-034,
  except the exceptions of ROL-036 in `NOT_COMPATIBLE` (`fleet/rollout/ledger.rs`; today only 1134, the change of
  H128). The checksums come from the migrator of the program, so they cannot drift from the files. A wrong
  exception only makes an older `migrate` refuse, and the way back is then the copy (ROL-036).
- **The names.** `migrate` writes one row for each named migration in `public.anima_compatible_migrations` (K2 0941):
  in the same transaction where `migrate` runs in one transaction (a new database, `--review-history`), else once
  before the pending migrations and once after them. A crash or a failed migration leaves each applied row named,
  and an unnamed row only makes an older `migrate` refuse. A second `migrate` adds no row. The login of the running
  hub has no right on the table (R-016).
- **The check of an older `migrate`.** `inspect` keeps an unknown ledger row only when the table names it with the
  same checksum (the pure `ledger::staying`). It refuses a row that failed, a row that is not named, a row with a
  different checksum, and each unknown row when the table is missing. The refusal names the version only. `migrate`
  ignores the missing migrations of the sqlx migrator only when a row stays. `--check-history` uses the same check.
- **The first pair.** A release from before U30 does not read the table, so the way back to it stays the copy (M13
  of the U21 record). The first way back that keeps the database is from a later release to the release that holds
  U30.

Points that stay as they are:

- ROL-034 does not chain: a name says that the row obeys ROL-034 for the release before the writer. A way back of
  two releases or more can keep a row that the older program cannot use. The table cannot see this.
- The release record still gives `database: compatible` for each hub release (`builds/publishing/built/record.rs`);
  a new exception in `NOT_COMPATIBLE` does not set `restore_needed`.
- The gate `versions` cannot prove ROL-070 until a release that holds U30 is the previous release. At that release,
  the gate says that `rol-070` passes; then remove its entry from `WAITING` in `deploy/versions/gates.ts` (OD-W67).

Not proved by the gates: the way back between two real releases (HT-475).
## The planned steps and the hold of Off as built (R-914)

R-914 decides OD-W72 (A), OD-W73 (C) and OD-W74 (A). OD-W73 needs nothing: the list of machines keeps "Hold",
"Release hold" and "Try again".

- **OD-W72, the planned steps (task U7).** The K1 read `rolloutPlan(version, firstDeviceId)` gives the steps that
  `startRollout` would keep, with each machine of each step, the hub's own computer in the last step (R-908 item 2)
  and the machines left out with their reason. The read and the press read the same facts and call the same pure
  rule (`steps::press`, which calls `planned_steps`; `membership::left_out`, which calls `place`), so the plan cannot
  differ from the steps of a press on the same facts. A machine can change between the read and the press, so the
  plan is advisory. The read writes nothing and takes the guard of `updates`. A start that would be refused gives a
  `refusal` in the answer (`NO_RELEASE`, `NO_MACHINE`, `FIRST_MACHINE`, `IN_PROGRESS`), not an error. `anima update
  plan <version> [--first <device>]` and the MCP read `anima_update_plan` give the same facts. The confirmation of
  "Update machines" reads the plan when it opens and again for each first machine, and shows the first machine by
  name and the next steps. A failed read shows the line of before and does not block the start.
- **OD-W74, the hold of Off (task U8).** An automatic rollout starts a step only while "Update automatically" is not
  "Off" and in the window (`window::may_start`). A step that started ends as it would. When the setting is on again,
  the rollout goes on in its window and with its pace. A rollout that a person started is not held. The rollout view
  and `anima update status` say that "Off" holds the rollout.

Not proved by the gates: the confirmation and the hold in the running app on a real hub (HT-476).

## The hosted hub of the operator on 2026-11-19, and the tasks

Relayed by the orchestrating session on 2026-11-20; no session of this repository saw the pool. `hub.anima.ing` moved to the hosted front door. The image of the hubs of the pool is `anima-hub-3a277cfd`, which `deploy/hub-image` of the private repository builds from `main` at `3a277cfd`. A hub keeps the programs of its image, so the reported manual update used a copy of the root, a replacement container and a start on the same volume (R-189, ROL-053, ROL-054). This records one operator hub and supplies no evidence of pool-wide automation or acceptance. U13 supplies the hub-side tools.

How the tasks of this plan relate to that update:

- **It is not a rollout.** The pool updates a hub. A rollout of this plan updates the daemons of the machines of one hub, to the version of that hub (tasks U5 to U8). After an update of a hosted hub, its machines keep the daemon that they have until stage B exists; then the rollout brings them to the version of the hub.
- **The hub must work with the daemons before it.** Each update of a hosted hub leaves machines with the previous daemon. ROL-037 says that this pair must work, and no gate proves it: task U9. The update of 2026-11-19 was of the operator's own hub.
- **The way back was the copy**, not the older image on the same volume: no gate proves ROL-034 (task U9).
- **The image of the pool is not a release of this plan.** It is built from a commit of `main` by the private repository. The release record of task U2 has no entry for it. U15 publishes the separate Docker image for self-hosters. The files that a rollout needs, `anima-daemon` for each target with its record, come from the release workflow of this repository (task U2), not from that image.
- **Which hub holds the daemon files.** A daemon gets its file from its hub (ROL-008). A hosted hub must thus fetch and verify the release of its own version (ROL-006, ROL-007; task U6). The image could carry the files in its place; that is a question for task U6 and for the pool plan, and nothing is decided.

## The release record as built (task U2)

The crate `crates/release-record` holds the record and its check. The signing command checks the record it writes. U6 must use the same code when the hub offers a release (ROL-007) and when the machine replaces a program (ROL-010).

- **The place (ROL-005).** `<target>/<version>/release-record.json` and its signature `release-record.json.sig`, with the program files beside them, on the release host.
- **The fields (ROL-003).** JSON: `format` (1), `version`, `commit` (40 hexadecimal digits), `target` (`linux-x86_64` or `darwin-universal`), `replaces_from` (the lowest version that the release can replace, ROL-041), `database` (`compatible`, or `restore_needed` for a release that cannot obey ROL-034, ROL-036), and `files`: for each, `name`, `program` (`anima-daemon`, `anima`, `anima-hub`, `anima-gateway` or `anima-link`), `size` and `sha256`. One file for each program (ROL-013). A record with an unknown field, or of a different `format`, is refused as a whole: a new field needs a new format.
- **The signature (ROL-004, OD-ROL-2).** The updater signature, with the updater key, over the bytes of the record. Its trusted comment names the version and the file name `release-record.json`, and the check requires both. Thus the signature of a different file is never the signature of a record, and the signature of a record is never the signature of a program. The bytes that were signed are the bytes that are read.
- **The check (ROL-010), in its order.** The signature with the public key that the program holds, for the version that the machine was told; then the record: its rules, its version, its target, and a file for the program; then the size and the SHA-256 of the file, as the bytes arrive, reading no more than the size of the record. Then the version rules: a higher version that the release can replace, or the previous version for a rollback; each other version is refused (ROL-012, ROL-041). Each refusal has the code of K8 Section 8.1, and a test holds the codes against the contract.
- **Who signs.** The jobs of the release workflow that hold the updater key (R-173), with the function `sign`. Part 2 calls it.

- **The release workflow (part 2, changed by U2 on 2026-12-17).** Each target has its own chain, so a failure of an unrelated platform job does not stop the daemon (R-897). For `linux-x86_64`: the job `daemon-linux`, with no secret, builds `anima-daemon` with `ANIMA_VERSION` of the release and `anima-link` (`deploy/bin/daemon-build`, which refuses a program whose `--version` is not the release version). The job `record-linux`, in the environment `release-sign`, waits for the Linux gates (R-190), checks the digests of the programs and of the tool, and runs `anima-hub release record`; the command signs the record and checks it with the public key before it ends. The job `daemon-publish-linux` runs only for a push to `main` with `ANIMA_PUBLIC_RELEASES` on; it runs `anima-hub release check-record` (the check of ROL-010 with the public key only, on the bytes that go), then puts the two programs, the signature and, last, the record (`deploy/bin/release-put`). For `darwin-universal`: the job `daemon-darwin` takes the programs out of the macOS application (with its Developer ID signature, which must be universal); `record-darwin` waits also for the macOS gates; `daemon-publish-darwin` runs after the Linux publication and publishes the one-line install script last (HM-T33, R-361). A file that the bucket holds with the same bytes stays; other bytes stop the job. A trial makes and signs the records and publishes nothing. The nightly workflow builds, signs (nightly key, environment `nightly-sign`) and publishes the `linux-x86_64` daemon into nightly storage when `ANIMA_NIGHTLY_PUBLISH` is on.
- **`replaces_from`** is one line of the repository, `deploy/release/replaces-from`, which the first job reads: `0.0.0` today, which means each version. Raise it in the commit that makes an older daemon unable to take the release directly.
- **`database`** is `compatible` for each release, until the gate of task U9 exists. A release that is not compatible must then say so; no setting does it yet.
- Each release build gives `anima-daemon` the version of the release: `ANIMA_VERSION` in `trial-bundle.sh` (the applications), in `deploy/bin/daemon-build` (the Linux daemon alone) and in `deploy/bin/windows-bundle.ps1`. The image of Anima OS (`os/release/prepare-runtime.sh`) does not set it yet; its version has a different form. The daemon now has a `--version` flag (`4ff03ad3`). The signing job takes the record version from the release run.
- The crate has its own `Version`, with the same rule as `fleet::builds::Version` of the hub; task U6 can make the hub use one of the two.

## The replacement of the daemon as built (task U6-daemon)

The code is in `crates/daemon/src/update/` and `crates/daemon/src/hub/update.rs`. The units are in `crates/daemon/units/`.

- **The second unit is there** (ROL-015, the detection that U29 reports). The daemon has a second unit only when all of
  these are true: the program that runs is `/usr/local/lib/anima-daemon/anima-daemon`, its home is
  `/var/lib/anima-daemon`, and `/etc/systemd/system` holds `anima-daemon-update.service` and
  `anima-daemon-update.path`. A user installation, a copy in a different folder, a container and Anima OS (AOS-026) have
  no second unit. Such a daemon never fetches an update and reports no `update` member.
- **The daemon** (no right to replace a file). It follows `PushAccepted.update` of K8 Section 8 only when it is not busy,
  not working on a different version, the switch of ROL-028 is not on (`/var/lib/anima-daemon-update/off`, set by root),
  and the tries of ROL-032 are not spent. It gets the record (three tries), checks its signature before it gets the file,
  streams the file into its inbox (`/var/lib/anima-daemon/update/`) through the check of the size and the digest, and
  writes the request file last. `NO_RELEASE` drops the instruction. Its own refusals go to `refused.json` of the inbox.
- **The second unit** (`anima-daemon.updater update`, no network). It reads each file of the inbox as hostile (no link,
  a regular file, a limit of size, a folder that only its owner can write), checks the record again (ROL-010, ROL-012),
  copies the checked file into its own folder, keeps the previous version (ROL-017), and replaces the program with one
  rename (ROL-016). It keeps no file of the daemon other than the program: the enrolment, the identity, the
  configuration, the token, the buffer and the workspaces stay (ROL-018). Its state is in `state.json`, so a loss of
  power or a restart of the machine at each step continues the same trial.
- **The check** (ROL-030, R-899). The new daemon passes when it writes the mark `check/good` (its version and the
  invocation of systemd) after the first push that the hub accepts. Three failed starts (`start_failed`) or no mark in
  3 minutes (`no_check`) put the previous version back. A stop by a person puts the previous version back, leaves the
  daemon stopped and counts no try. Only after the check does the second unit link itself to the new version and write
  `installed`. The doctor of MET-023 is not built, so the check is only the start and the accepted push.
- **The keys** (R-900). The daemon holds the stable and the nightly updater keys as constants (`update/verify.rs`) and takes a
  record that either signed; the hub chooses the channel and ROL-012 still holds. The nightly workflow refuses a daemon whose
  constant is not the variable `NIGHTLY_UPDATER_PUBLIC_KEY`. The feature `test-release-key`, off by default, adds the public
  half of a key made for one test run; a release build refuses it at compile time, and `deploy/bin/daemon-build` refuses a
  program that holds its mark (`deploy/test/daemon-test-key.test.ts`).
- **The previous version** (ROL-017). While a new version is checked, the second unit keeps the previous version aside
  (`anima-daemon.older`), so that a failed try leaves the previous version that the machine had; a pass removes it.
- **The updater only rises** (ROL-015, ROL-031; U11 review F2). The request comes from the daemon, which can ask for a
  rollback and write its own check mark. So the second unit links `anima-daemon.updater` to a version that passed its check
  only when that version is higher than the updater, whose version it keeps in `updater.json` of its own folder. A
  rollback never lowers the updater: a fault of the root unit that a higher version corrected stays corrected.
- **A rollback across a stop** (ROL-017, ROL-030; U11 review F1). The second unit writes `rolled_back` to its state before
  the rename that puts the previous version back. At its next start it does the rename again only while the program is
  still the new version, then puts the version kept aside back. A stop by a person uses the same order with no ending.
- **The files of the daemon** (ROL-010; U11 review F3, F6). A hostile file with a second name, or with an owner other than
  the owner of its folder, is refused. Below `/var/lib` the second unit sees only its own folder and, read-only, the
  daemon's folders of the request and of the check mark (`TemporaryFileSystem=`, `BindReadOnlyPaths=`), so its
  `CAP_DAC_READ_SEARCH` reaches no token, buffer or workspace of the daemon.
- **What U28 must make.** The installer of U28 makes `/usr/local/lib/anima-daemon` as `root:root` with mode 0755, the
  first `anima-daemon.updater` as a hard link of the program, and `ExecStart=` of the daemon unit rewritten to
  `/usr/local/lib/anima-daemon/anima-daemon run`, as the VM harness of the record does (`setup.sh`).
- **The field `updater` of U29.** `unit` when the daemon has its second unit, `none` when it has none, `anima_os` on Anima OS;
  on Anima OS the daemon sends no `update` member and fetches nothing (AOS-026).
- **The units.** `anima-daemon.system.unit` now has `Restart=always` and `StartLimitIntervalSec=0`, as the U3 record
  measured: with `on-failure` a version that exits with 0 stops the daemon for good, and the start limit of systemd
  stops the restarts before the second unit decides.
- **The final U11 pass (2026-12-18), the daemon side.**
  - D1 (ROL-030, ROL-032): a start of the second unit with no live trial removes a mark `pending` that a stop left
    before the first state, so the daemon asks again.
  - D2 (ROL-030): a state that does not write (a full disk) no longer ends the watch; a rollback puts the previous
    program back first and gives the error of the state after.
  - D3a (ROL-030): the two read-only binds start with `-`, so a missing folder of the daemon means no request and no
    mark, not a unit that does not start; a folder of root in their place is refused, as the daemon never makes one.
    Open (D3b): systemd follows a link at a bind source; the fix is a parent folder of root, a later change of the
    layout.
  - D5 (ROL-029): a check mark that did not write is written at the next accepted push.
  - D9 (R-900): the code that takes the test key refers to its mark, so the linker keeps the mark that
    `deploy/bin/daemon-build` looks for.

## Needs

- For task U3: the Mac trials (launchd) and the real check of ROL-029. The Linux system-unit trials are in the [U3 system-unit record](../research/updates/u3-system-unit.md).
- A public daemon record and files for each target of OD-ROL-8 (U2, HT-036). U9 needs a released baseline for its compatibility gates.
- The security reviewer for ROL-010, ROL-015 and ROL-030 (a `security` task, U11).
- R-139 gives the ruling for the change to K8 and to MET-002. The ruling for the work route of OD-W10 is R-160 (2026-11-18); this plan does not need it.

## Council follow-up: mixed-version acknowledgement (2026-11-18)

R-152 names the preparation below. It changes no approved requirement or contract. Read current `main` and the claims before taking a task. A source review is not a Passed human check. The task owner records the tested build and the result; unknown results stay unknown.

| Task | Work and acceptance | Depends on | State |
| --- | --- | --- | --- |
| U-C1 | Give the U6 owner the regression cases for metrics receipt with an optional update instruction: valid instruction, invalid optional instruction and no instruction. Separate a stored metrics batch from update negotiation and execution; specify the observable sender and target outcomes. Do not turn a stored timestamp into proof of an update handoff. This is evidence for U6 and the U9 matrix, not a second update implementation. | U6 owner; approved K8 contract; an update-capable sender and target fixture | Not started. Preparation only; test implementation waits for assignment and the integrated U6 interface |
