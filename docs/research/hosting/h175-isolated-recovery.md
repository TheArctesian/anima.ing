# Record: H61 recovery into isolated storage (task H175)

| Item | Value |
| --- | --- |
| Document | The review of task H175 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md). It adds no requirement (PLN-010). |
| Version | 1 |
| Date | 2026-12-18 |
| Status | Review done. The proposed contract text waits for the operator (CON-001). Disposable tests only. |
| Reviewed at | `origin/dev` at `ba08c95e1` |
| Needs of the row | H19 (built), R-689 (K10 version 0.6), HOST-054 of [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md), the storage owner (not yet read) |
| Scope | R-906 and R-907: review and disposable tests. No live operation, no Docker, no contract change, no migration. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Result in short

- The accepted copy step of `application_apply` (K10 Section 6.4.6) writes only below `copies/`. It
  keeps the old copy and the kept version until its check passes. Under insufficient disk, timeout,
  partial data and failed verification, the model of that text starts the earlier version again
  with its volumes, its copy and its kept version unchanged. Six gaps remain (Section 4, F3 to F8).
- The accepted way back with data (K10 Section 6.4.9, `data` true) empties each live volume before
  it copies the old data back. A timeout, a stop, a failed copy or a full disk after that point
  leaves the live volume partly replaced. The data that the newer version wrote is then gone, and no
  copy holds it. A disposable test reproduces this. This text must not be built (F1, F2).
- The review proposes a restore into isolated storage: new volumes and folders that no container of
  the project uses, a check against `copies.json`, and then a stop. The live application is not
  stopped and not changed. The switch to the restored copy is a different item with its own
  approval, as the handoff says. It is not in this task (increment 3A).
- Nothing of H61 is built on `dev`. The hub refuses `data` true, and the daemon refuses it with
  `member_unknown`. Thus no in-place restore can run today.

## 2. What was read

- Rulings: R-658 (HOST-054 as changed), R-689 (K10 version 0.6 as written), R-230 ("The hub may
  delete volumes"), R-445 (security read of install code), R-565 (tier `name`), R-906 and R-907.
- [work-route.md](../../../contracts/work-route.md) (K10): Sections 6.4.5, 6.4.6, 6.4.8, 6.4.9, 6.4.12
  and 7, as version 0.6 changed them; Section 17 of the stage 2 proposal, with its separate read.
- The plan: the handoff paragraph "Changes" (H61 needs separate approval to switch verified copies;
  reconcile the K10 restore text before code; a timeout cannot undo emptying a live volume), the
  rows H19, H61, H91, H122, H182 and increment 3A.
- Code, in the order of CMD-030:
  - Hub: `queueApplicationBack` always sends `data: false`
    ([back.rs](../../../crates/hub/src/work/containers/graphql/back.rs)). The validation refuses
    `data` true (test `k10_6_4_9_a_way_back_with_data_or_outside_its_limits_is_not_queued` in
    [going_back.rs](../../../crates/hub/src/work/jobs/tests/going_back.rs)). K1 has no `data` input.
  - Daemon: `Work::read` refuses an item with `data` true as `member_unknown`
    ([back.rs](../../../crates/daemon/src/runtime/source_work/hosting/apply/back.rs)). No test that
    runs by default covers this refusal: the daemon harness tests of hosting are ignored.
  - Applications program: no copy step. The disk check of an apply compares the free disk with the
    limit only when `pull` is true, with no volume size
    ([apply.rs](../../../crates/anima-applications/src/work/apply.rs)). The free disk is the
    `statvfs` of the root folder of the engine
    ([observe.rs](../../../crates/anima-applications/src/control/apply/observe.rs)), not of the
    folder of the application. The version records change through the transition journal of
    [version.rs](../../../crates/anima-applications/src/execution/version.rs).
  - Prior art in the same crate: the Podman import keeps the source store, verifies a Docker
    candidate and needs a separate local confirmation before the cutover
    ([cutover.rs](../../../crates/anima-applications/src/migration/cutover.rs)).
  - CLI: `anima containers back` and `anima applications rollback` (H91), with their status reads.
    MCP: `anima_application_back` and `anima_application_back_status`. Client:
    [GoBack.svelte](../../../apps/client/src/lib/hosting/compose/GoBack.svelte) says "This does
    not bring back data." Each of them knows only the images-only way back.

## 3. Method

The tests are a model, not the product. A synthetic engine holds places (named volumes and folders)
with files, the free bytes of two file systems (the volumes of the engine and the folder of the
application), one project with its run state and its mounts, and injected faults. Three sequences
run on it: the accepted copy step (6.4.6), the accepted in-place copy back (6.4.9) and the proposed
isolated restore. Each test takes a snapshot of each live place, the project, `copies/`,
`copies.json` and the kept version before the item, and compares it after the item. The snapshot
leaves out only the places of a restore attempt. The comparison does not use the report of the
sequence. Nine mutations of the sequences were each found by at least one test (Section 10).

## 4. Reconciliation of the K10 restore text with H61

| ID | Severity | Finding | Proposal |
| --- | --- | --- | --- |
| F1 | High | 6.4.9 empties each live volume and `binds/<name>` before the copy back. After a stop, the end of `limits.seconds`, a failed copy or a full disk, the containers stay stopped and the live place holds part of the old copy. The text says that the copy stays so that the operator can ask again. That brings back only the old data: the data of the newer version is lost. Test `k10_6_4_9_an_interrupted_copy_back_has_already_emptied_the_live_volume`. | Do not build 6.4.9 with `data` true. Restore into isolated storage (Section 5). Keep `data` true refused. |
| F2 | High | After a way back with data that succeeded, 6.4.9 deletes the copy and the kept version. The replaced data of the newer version is not kept anywhere. Increment 3A needs "separate switch with recovery of old data". | The later switch keeps the replaced live places until the operator deletes them. This is a point for the switch review (Section 9, T7). |
| F3 | Medium | The check "count of the entries and bytes of the regular files" accepts a changed file of the same length. Test `k10_6_4_6_counts_and_bytes_accept_a_copy_with_a_changed_file_that_a_digest_refuses`. | Add a digest of each path and its bytes to `copies.json`, and use it for the copy and for the restore (Q2). |
| F4 | Medium | 6.4.6 replaces "in one rename" the old copy, `copies.json` and the kept Compose file, environment file and digests. Section 6.4.5 puts the kept files in `files/` and the copy in `copies/`: one rename cannot replace both. A rename over a folder that is not empty also fails on Linux. | Record in `copies.json` the identity of the kept version (the SHA-256 of its digests file). Commit through the existing transition journal of `version.rs`. A copy whose identity is not the kept version counts as absent (`nothing_kept`). Swap folders with an exchange rename, then delete the old one. |
| F5 | Medium | The program measures the free disk of the root folder of the engine. The copy step writes into the folder of the application, which can be on a different file system. On an engine in a virtual machine the host cannot measure the file system of the engine. | Measure each destination file system. Add the needs when two places are on the same device. When a file system cannot be measured, refuse with `copy_not_possible`. |
| F6 | Medium | After a timeout during the copy, 6.4.6 starts the earlier version after `limits.seconds`. The hub ends the attempt at `limits.seconds` and 5 minutes. A slow start can pass that time, and the machine then acts on an item that the hub shows as `orphan`. | End the copy at a reserve before `limits.seconds`, so that the start of the earlier version and its report are inside the limit (Q3). |
| F7 | Medium | K10 does not say what the program does when it restarts during a copy step: a partial new copy, and a project that the item stopped. | At its start the program deletes an unfinished new copy through the transition journal. It does not start the project by itself: a step is never done again after a restart. The claim reports the application as interrupted (Q4). |
| F8 | Low | After a failed copy, the start of the earlier version can also fail. "The application keeps running as it was" is true only for a refusal before the stop. | The result adds `restarted`, a truth value. The screen says when the earlier version did not start. |
| F9 | Medium | `docker volume create` returns a volume that exists under the name and changes nothing. A restore that writes into a volume of that name can write into a volume of a different owner. The plan says: "Docker can reuse a name. Prove volume ownership at attachment." Test `h175_a_reused_volume_name_is_refused_and_that_volume_is_not_written`. | Write only into a volume that carries the label of this attempt and holds no file after its creation. Else refuse with `name_taken`, and do not write or delete that volume. |
| F10 | Low | `docker container cp` is not tried on Docker Desktop or on a rootless engine (R-689 leaves it open). A copy into a volume of a container that never started is also not tried. | Try both at implementation, with a human check. |
| F11 | Low | The daemon refusal of `data` true has no test that runs by default. | Add a unit test at the daemon when H61 changes that code (T6). |

## 5. The proposed sequence: restore into isolated storage

The item `application_restore` (proposed name, Q1) restores the one copy of one application into
new places. It never stops, changes or starts the project. It never changes a live volume, a live
`binds/<name>`, `copies/`, `copies.json` or the kept version.

1. **Hub admission.** A login or a browser session, with the typed name of the application (tier
   `name`, R-565). The machine must say in its claim that it can do `application_restore`. The hub
   refuses an API key and an MCP tool (Q5).
2. **Machine checks.** Managed applications are on; no item that changes Docker runs (`busy`); a
   kept version exists and `copies.json` names it (`nothing_kept`); the ID of the item was never
   used for a restore (`name_taken`).
3. **Check of the copy.** Each folder of `copies/` must agree with `copies.json`: entries, bytes and
   digest (`copy_unverified`). The program makes nothing before this check.
4. **Leftovers.** The program deletes the places of each earlier attempt of this application that did
   not end verified. It finds them only by the label of an attempt that it recorded. It never
   deletes a place without that label. It keeps the record of that attempt as failed, so that the
   ID stays used.
5. **Preflight disk measurement.** For each destination file system: the free bytes minus the bytes
   of the folders of `copies.json` that go there must be at least the own limit of the machine
   (`limit_disk`). A file system that the program cannot measure refuses the item
   (`copy_not_possible`). Nothing is made before this check.
6. **Record.** The program writes `restores/<attempt>.json` with the state `started`.
7. **Isolated destination.** For a volume: a new volume `anima-restore-<attempt>-<key>` with the
   label of the attempt; after the creation it must carry that label and hold no file
   (`name_taken`). For a bind folder: a new folder `restores/<attempt>/<key>` that was absent, checked
   without following a link (SF-016). No mount of a project can name `restores/`.
8. **Copy.** `docker container cp` of each folder of `copies/` into its destination, through a
   created container of the kept version that never starts. It uses the image digest of the kept
   version (SF-041), no network, no port and only the destination mounts. The path checks of 6.4.6
   apply. The program removes that container after the copy.
9. **Verification.** The program reads each destination back through the engine and compares it
   with `copies.json` (`restore_unverified`). It does not trust its own count of what it sent.
10. **End with no switch.** The record becomes `verified`, with the measures. The result has
    `restore`: `verified` true, entries and bytes. The live application runs as before.
11. **Fault, timeout or stop.** The program removes each place that this attempt made and that
    carries its label. The record becomes `failed`. The result has the cause. No exception to the
    rule of Section 7 is necessary: no live place changed, so nothing must be brought back. When
    the removal cannot finish (a crash, the end of the time), step 4 of the next attempt removes the
    leftovers. A place without a verified record is never offered for a switch.

The switch (increment 3A) is a different item with its own ruling. It must check the verified
destination again, prove its identity at attachment (H182), keep the replaced live places, and stop
and start the project. The hub file rules (Section 6.4.4) refuse `external` and `name` for a volume,
so the program must make the final form that names a restored volume. These are points for that
review, not for H175.

## 6. Refusal matrix

Each refusal of a container item is final. Neither the hub nor the machine tries it again by itself.
The person asks again, and that makes a new item with a new ID (K10 Section 5).

### 6.1 The copy step of `application_apply` (K10 6.4.6, accepted)

| Condition | When | Cause | Old app and volumes | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Free disk of the destination minus the sizes is below the limit | Before the stop | `limit_disk` | Not stopped, unchanged | Free disk, then ask again | Row 1 of `h175_a_failed_copy_step_restarts_the_earlier_version_with_its_volumes_and_copy_unchanged` |
| A volume has no size | Before the stop | `copy_not_possible` | Not stopped, unchanged | Not on this engine | Row 2 |
| Timeout during the copy | After the stop | `limit_seconds` | Earlier version started again, unchanged | Ask again; a copy longer than the limit cannot succeed | Row 3 |
| The copy command ends early | After the stop | `step_failed` | Earlier version started again, unchanged | Ask again | Row 4 |
| A different writer fills the disk during the copy | After the stop | `step_failed` | Earlier version started again, unchanged | Free disk, then ask again | Row 5 |
| The copy does not agree with its source | After the stop | `step_failed` | Earlier version started again, unchanged | Ask again once; then check the disk | Row 6 |
| A changed file of the same length | After the stop | With count and bytes: accepted (F3). With a digest: `step_failed` | With a digest: unchanged | As above | `k10_6_4_6_counts_and_bytes_accept_a_copy_with_a_changed_file_that_a_digest_refuses` |

### 6.2 The proposed `application_restore`

| Condition | Where | Cause or code | Old app and volumes | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| An API key or an MCP tool asks | Hub | `FORBIDDEN` | Unchanged | Use a login | Not built (T4) |
| The typed name is wrong | Hub | `INVALID` on `confirmName` | Unchanged | Type the name | Not built (T4) |
| The machine does not claim the type | Hub | `CONFLICT` | Unchanged | Update the machine | Not built (T4) |
| Managed applications are off | Machine | `applications_off` | Unchanged | Turn the setting on at the machine | Existing refusal |
| A different item changes Docker | Machine | `busy` | Unchanged | After that item ends | Existing refusal |
| No kept version, or the copy is of a different version | Machine | `nothing_kept` | Unchanged | Not until an update with `keep` 1 | Not tested |
| The ID of the attempt was used | Machine | `name_taken` | Unchanged | Never with the same ID; a new item | `h175_a_new_attempt_removes_the_leftovers_of_a_lost_one_and_a_replay_of_the_lost_one_is_refused` |
| `copies/` does not agree with `copies.json` | Machine, before any place | `copy_unverified` (proposed) | Unchanged; the copy is not deleted | Do not ask again; check the disk | Row 3 of `h175_each_fault_of_an_isolated_restore_leaves_the_running_application_and_its_volumes_unchanged` |
| Insufficient disk | Machine, before any place | `limit_disk` | Unchanged | Free disk, then ask again; the screen shows the needed and the free bytes | Row 1 |
| A file system cannot be measured | Machine, before any place | `copy_not_possible` | Unchanged | Not on this engine | Row 2 |
| Docker returns a volume that exists | Machine, at the creation | `name_taken` | Unchanged; that volume is not written or deleted | A new item, which has a new name | `h175_a_reused_volume_name_is_refused_and_that_volume_is_not_written` |
| Timeout | Machine, during the copy | `limit_seconds` | Unchanged; the destination is removed | A new item; a copy longer than the limit cannot succeed | Row 4 |
| The operator stops the item | Machine, during the copy | `stopped` | Unchanged; the destination is removed | A new item | Not modelled; the same path as row 4 |
| Partial data: the copy command ends early | Machine | `step_failed` | Unchanged; the destination is removed | A new item | Row 5 |
| Partial data: the disk fills during the copy | Machine | `step_failed` | Unchanged; the destination is removed | Free disk, then a new item | Row 6 |
| Partial data: the program stops during the copy | Machine | The hub: `orphan` | Unchanged; the leftovers carry the label | The next attempt removes them | `h175_a_new_attempt_removes_the_leftovers_of_a_lost_one_and_a_replay_of_the_lost_one_is_refused` |
| The destination does not agree with `copies.json` | Machine, after the copy | `restore_unverified` (proposed) | Unchanged; the destination is removed | A new item once; then check the disk | Rows 7 and 8 |
| Success | Machine | `verified` true | Unchanged; nothing switched | Not applicable | `h175_a_verified_isolated_restore_switches_nothing` |
| An apply while a verified restore waits | Machine | `restore_pending` (proposed) | Unchanged | Discard or switch first (Q6) | Not modelled |

A lost item is never queued again to learn its outcome. The claim of the machine reports each
restore record (attempt, state, bytes), and the hub shows that report beside the receipt.

## 7. Behaviour of the CLI, the MCP tool and the client (CMD-030), proposed

- **Hub (K1).** `queueApplicationRestore(input: { applicationId, confirmName })` returns
  `ApplicationRestoreRequest` (`id`, `applicationId`, `deviceId`, `state`, `reason`, `verified`,
  `entries`, `bytes`). A login or a browser session only. `applicationRestore(id)` reads it.
- **CLI.** `anima applications restore <application>` asks for the name, or takes
  `--confirm-name <name>`, and prints the receipt. `anima applications restore-status <id>` reads the
  same receipt. Both have the stable JSON, table and help output of the neighbouring commands. The
  help says that the running application does not change and that no switch occurs.
- **MCP.** `anima_application_restore_status` only: a read of the receipt with codes and numbers,
  no path and no text of a file. No tool queues a restore: R-689 keeps the restore of data away from
  keys and tools. The exclusion is recorded with the CLI command and the listing test of
  `crates/anima-cli/tests/it/mcp/listing.rs` at implementation.
- **Client.** A section beside "Image rollback": "Restore the copy into separate storage". Before
  the item it shows the version that the copy belongs to, the bytes needed, the free bytes of each
  file system, the time limit and these sentences: "The running application is not stopped or
  changed. The restored copy waits on this device. Switching to it is a separate step that is not
  available yet." After the item it shows the receipt, the state, the verified bytes or the cause in
  words with the retry rule of Section 6.

## 8. Proposed contract diff

This text is not in the contracts (CON-001). Each new name, label, cause and value below is a
proposal of this review. Section 9 asks the operator about the points that need a decision.

```diff
 K10 Section 6.4.5, Where the files are
+- `restores/` holds one folder `restores/<attempt>/<key>` for each bind folder of a restore, and
+  `restores/<attempt>.json` with the state of the attempt (`started`, `verified` or `failed`) and,
+  when verified, the measures of each destination. No mount of a project can name `restores/`.
-  `copies.json` with, for each folder, its source, the count of its entries and the bytes of its
-  regular files.
+  `copies.json` with the identity of the kept version and, for each folder, its source, the count of
+  its entries, the bytes of its regular files and the SHA-256 of each path and its bytes.

 K10 Section 6.4.6, `application_apply`
-  the free disk of the folder of the application minus that sum is below its own limit
+  the free disk of each destination file system minus the sum for it is below its own limit; a file
+  system that the program cannot measure refuses the item with `copy_not_possible`
-  Only then it replaces, in one rename, the old copy, `copies.json` and the kept Compose file,
-  environment file and digests.
+  Only then it replaces the old copy and `copies.json`, and records the kept version, through the
+  transition journal of the version records. A copy whose identity is not the kept version is absent.
+- The copy ends at <reserve> seconds before `limits.seconds`. (Q3)
+- When the program starts and finds an unfinished copy step, it deletes the new copy, does not start
+  the project, and reports the application as interrupted. (Q4)
+- The result adds `restarted`: true when the version that ran before started again after a failed copy.

 K10 Section 6.4.9, `application_back`
-  (each paragraph of `data` true: the in-place copy back)
+- The program refuses `data` true with `member_unknown`, and the hub makes no such item. A restore of
+  data is the type `application_restore` (the next free section of 6.4). A switch to a restored copy is a different
+  type with its own ruling.

+K10 Section 6.4.<next>, `application_restore` (new)
+  { "application": "<UUID>" }
+  The steps 2 to 11 of Section 5 of the H175 record. It never stops, changes or starts the project.

 K10 Section 6.4.12, Which actor may ask
+| `application_restore` | Yes, after the operator types the name of the application | No |

 K10 Sections 5 and 7
+  Causes: `copy_unverified`, `restore_unverified`, and `restore_pending` when Q6 is A.
+  `name_taken` also covers a restore place that exists and an attempt ID that was used.
+  `application_restore` adds `restore`: `verified`, `entries`, `bytes`. `limits.seconds` is at most 1,800.

 K10 Section 4, the claim
+  `types` can hold `application_restore`. `restores` lists, for each application, each restore record:
+  attempt, state and bytes.

 K1: queueApplicationRestore, applicationRestore and ApplicationRestoreRequest (Section 7).
 K2: the work type `application_restore` in the constraint of the work shape of the jobs, in a
     migration with the next free number at implementation.
```

## 9. Questions for the operator

- **Q1.** Do you replace the in-place copy back of K10 0.6 Section 6.4.9 with a restore into isolated
  storage that ends with no switch? A: yes, as a new type `application_restore`; `data` true stays
  refused until a switch has its own ruling (recommended). B: yes, but keep the name: `data` true
  becomes the isolated restore. C: no, keep the text of R-689.
- **Q2.** Do you add a digest of each path and its bytes to `copies.json` and to each check? A: yes
  (recommended). B: no, count and bytes as K10 0.6.
- **Q3.** How does the copy step end at a timeout? A: it ends at a reserve before `limits.seconds`,
  so that the earlier version starts inside the limit; the session proposes 300 seconds
  (recommended). B: keep the exception of 6.4.6, which can start after the end of the attempt.
- **Q4.** What does the program do when it restarts during a copy step? A: delete the new copy, leave
  the project stopped and report it; the operator starts it (recommended). B: start the earlier
  version by itself.
- **Q5.** Who may ask for `application_restore`? A: a login or a browser session with the typed name;
  no API key and no MCP tool; the setting "The hub may delete volumes" and the key of the operator
  are not necessary, because no live place changes (recommended). B: as A, and also the setting and
  the key, as for `data` true. C: also an API key.
- **Q6.** What happens to a verified restore that waits? A: one for each application; an apply or a
  new restore is refused with `restore_pending` until the operator discards it or switches
  (recommended). B: the next apply deletes it, as it deletes `copies/`.
- **Q7.** Which codes does a restore use? A: the existing `name_taken` also covers a restore place
  that exists and an attempt ID that was used, and two new codes, `copy_unverified` and
  `restore_unverified`, say which check failed (recommended). B: a new code for each case.

## 10. Tests

Disposable tests only. They are in
[isolated_recovery.rs](../../../crates/anima-applications/tests/isolated_recovery.rs) and its
folder. They run no part of the applications program and no Docker.

| Test | What it proves |
| --- | --- |
| `updating::h175_a_failed_copy_step_restarts_the_earlier_version_with_its_volumes_and_copy_unchanged` | Six faults of 6.4.6 (insufficient disk, no size, timeout, early end, disk full during the copy, a missing file): the earlier version runs again with the same digests and places; the old copy, `copies.json` and the kept version are unchanged; no new copy stays; a refusal before the stop stops nothing. |
| `updating::h175_a_checked_copy_replaces_the_old_copy_and_keeps_the_version_that_ran` | The control: with no fault the copy is made and the kept version is the one that ran. |
| `updating::k10_6_4_6_counts_and_bytes_accept_a_copy_with_a_changed_file_that_a_digest_refuses` | F3. |
| `restoring::k10_6_4_9_an_interrupted_copy_back_has_already_emptied_the_live_volume` | F1, for a timeout, an early end and a full disk. |
| `restoring::h175_each_fault_of_an_isolated_restore_leaves_the_running_application_and_its_volumes_unchanged` | Eight faults of the proposed restore: insufficient disk, no measurement, a bad copy, timeout, early end, disk full during the copy, a missing file and a changed file. The project was never stopped; each live place, the copy and the kept version are unchanged; no restore place stays. |
| `restoring::h175_a_verified_isolated_restore_switches_nothing` | The control: the restore is verified, the destinations hold the copy, and no mount of the project names them. |
| `restoring::h175_a_reused_volume_name_is_refused_and_that_volume_is_not_written` | F9. |
| `restoring::h175_a_new_attempt_removes_the_leftovers_of_a_lost_one_and_a_replay_of_the_lost_one_is_refused` | The retry rule and no replay. |

Mutations, each done by hand and then removed: a stop in the isolated restore; no removal of the
destination after a fault; acceptance of a reused name; admission of a used ID; no start of the
earlier version after a failed copy; no removal of the new copy; a digest check that compares only
count and bytes; no disk check of the restore; an in-place copy back that does not empty the
volume. At least one test failed for each.

Commands and results (2026-12-18, this computer, load 20 to 32):

- `cargo nextest run -p anima-applications --test isolated_recovery`: 8 tests run, 8 passed.
- `cargo clippy -p anima-applications --all-targets -- -D warnings`: no warning.
- `bun run gates:changed`: 10 of 10 pass (documents, fmt, clippy of `anima-applications`,
  `cargo nextest run -p anima-applications` with 156 passed and 19 skipped, deploy-maps,
  docker-patches, limits, names, imports, baseline). This run is not the gate: the workflow `gates`
  on GitHub is (R-254).
- `bun run quality:documents`: ok.

## 11. Proposed follow-up tasks

- **T1.** The K10 text of Section 8 after the answers to Q1 to Q6, with a read by a separate
  reviewer (CON-001). Owner: K10 and the storage owner.
- **T2.** The copy step of `application_apply` in the applications program, with the corrections
  F3 to F8. The scenarios of Section 6.1 become tests of the real plan and executor on synthetic
  folders in a disposable Linux container, as the import tests of this crate do.
- **T3.** `application_restore` in the applications program and the daemon (claim type, restore
  records, result member), with the scenarios of Section 6.2 as tests of the real code.
- **T4.** Hub K1 and K2 (a migration with the next free number at implementation), then the CLI, the
  MCP read and the client of Section 7, in the order of CMD-030.
- **T5.** Tries of `docker container cp` on Docker Desktop and on a rootless engine, and into a
  container that never started, with a human check (F10).
- **T6.** A unit test of the daemon refusal of `data` true (F11).
- **T7.** Increment 3A: the review of the switch to a verified restore: a new check, identity at
  attachment (H182), the final form that names a restored volume, recovery of the replaced data,
  and its own approval.
- **T8.** The discard of a verified restore that waits (Q6), with its confirmation.

## 12. What this review does not prove

- No production code ran. The model shows that the proposed order of steps keeps the live places
  unchanged under these faults. It does not show that a future implementation follows that order.
- No Docker ran. The reuse of a volume name, `docker container cp` into a container that never
  started, the behaviour of a full disk and the measurement of an engine in a virtual machine are
  from documentation and from the code of this repository, not tried here.
- The hub, the CLI, the MCP tool and the client of Section 7 are not built.
- The storage owner has not read this record. A security read of the final diff stays necessary
  (R-445).
- No human check is added now: T5 adds it with the code.
