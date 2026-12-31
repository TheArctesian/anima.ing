# Record: H61 recovery into isolated storage (task H175)

| Item | Value |
| --- | --- |
| Document | The review of task H175 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md). It adds no requirement (PLN-010). |
| Version | 2 (version 1, 2026-12-18: the first form; version 2: the corrections that an independent review asked for) |
| Date | 2026-12-18 |
| Status | Review done. Disposable tests only. The questions are the rows OD-HOST-75, OD-HOST-76 and OD-HOST-77 in the open decisions of the plan. The proposed contract text waits for them and for the read of the storage owner (task H189, CON-001). |
| Reviewed at | `origin/dev` at `ba08c95e1` |
| Needs of the row | H19 (built), R-689 (K10 version 0.6), HOST-054 of [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md), the storage owner. The storage owner has not read this record: that read is now a need of task H189 and of task H61. |
| Scope | R-906 and R-907: review and disposable tests. No live operation, no Docker, no contract change, no migration. |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Tests removed | 2026-12-30, by decision of the operator, before the real checks land: the whole model `isolated_recovery` and its tests. This record still cites them as the evidence of its review. Commit `ea201dfb4a` holds them. |

## 1. Result in short

- The accepted copy step of `application_apply` (K10 Section 6.4.6) writes only below `copies/`. It
  keeps the old copy and the kept version until its check passes. Under insufficient disk, timeout,
  partial data and failed verification, the model of that text starts the earlier version again
  with its volumes, its copy and its kept version unchanged. Six gaps remain (Section 4, F3 to F8).
- The accepted way back with data (K10 Section 6.4.9, `data` true) empties each live volume before
  it copies the old data back. A timeout, a stop, a failed copy or a full disk after that point
  leaves the live volume partly replaced and the application stopped. The data that the newer
  version wrote is then gone, and no copy holds it. A disposable test shows this in the model.
  R-689 accepted part of this text (F1), so the operator must decide the point again. The review
  recommends that H61 builds no copy back with `data` true until OD-HOST-75 is decided.
- The review proposes a restore into isolated storage: new volumes and folders that no container of
  the project uses, a check against `copies.json`, and then a stop. The restore sends no command to
  the project and writes no live place; Section 5 gives the limits of this statement. The switch to
  the restored copy is a different item with its own approval, as the handoff says. It is not in
  this task (increment 3A, task H192).
- Nothing of H61 is built on `dev`. The hub refuses `data` true, and the daemon refuses it with
  `member_unknown`. Thus no in-place restore can run today.

## 2. What was read

- Rulings: R-658 (HOST-054 as changed), R-689 (K10 version 0.6 as written), R-230 ("The hub may
  delete volumes"), R-445 (security read of install code), R-565 (tier `name`), R-906 and R-907.
- [work-route.md](../../../contracts/work-route.md) (K10): Sections 6.4.5, 6.4.6, 6.4.8, 6.4.9,
  6.4.10, 6.4.12 and 7, as version 0.6 changed them; Section 17 of the stage 2 proposal, with its
  separate read (Sections 17.7 and 17.8).
- The plan: the handoff paragraph "Changes" (H61 needs separate approval to switch verified copies;
  reconcile the K10 restore text before code; a timeout cannot undo emptying a live volume), the
  rows H19, H61, H91, H122, H182 and increment 3A.
- Code, in the order of CMD-030:
  - Hub: `queueApplicationBack` always sends `data: false`
    ([back.rs](../../../crates/hub/src/work/containers/graphql/back.rs)). The validation refuses
    `data` true (test `k10_6_4_9_a_way_back_with_data_or_outside_its_limits_is_not_queued` in
    [going_back.rs](../../../crates/hub/src/work/jobs/tests/going_back.rs)). K1 has no `data` input.
  - Daemon: `Work::read` refuses an item with `data` true as `member_unknown`
    ([back.rs](../../../crates/daemon/src/runtime/hosting/apply/back.rs)). No test that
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
application), one project with its run state and its mounts, the created containers that a restore
copies through, and injected faults. Three sequences run on it: the accepted copy step (6.4.6), the
accepted in-place copy back (6.4.9) and the proposed isolated restore. Each test takes a snapshot of
each live place, the project, `copies/`, `copies.json` and the kept version before the item, and
compares it after the item. The snapshot leaves out only the places of a restore attempt. The
comparison does not use the report of the sequence. Each deliberate break of a sequence made at
least one test fail (Section 10).

The assumptions of the model:

- No live writer. The running application writes nothing while a copy or a restore runs. A full disk
  comes only from a fault that a test sets. Thus the tests do not show the risk of F12.
- One application, one engine, one copy, and a clock of one tick for each file.
- The Docker facts of F5, F9 and Section 5 step 4 are as the documentation says: Docker returns an
  existing volume for `docker volume create`, refuses `docker volume rm` while a container mounts
  the volume, and leaves a partial file when the disk is full. Task H191 tries them.
- The sequences are models of the text, not of the code that H61 and H190 will write.

Delete these tests when the tests of the real plan and executor land: H61 for the copy step, H190
for the isolated restore. The test file says the same.

## 4. Reconciliation of the K10 restore text with H61

| ID | Severity | Finding | Proposal |
| --- | --- | --- | --- |
| F1 | High | 6.4.9 empties each live volume and `binds/<name>` before the copy back. R-689 accepted two parts of this text: after a way back that succeeds, each change after the update is lost (stage 2 Section 17.7); after a way back that fails, the containers stay stopped, and the copy and the kept version stay so that the operator can ask again (Sections 17.4 and 17.8). F1 thus opens again a point that R-689 decided. The reasons: (a) after a failure the live place holds neither the data of the newer version nor the copy, so the operator cannot go back to the newer version; (b) K10 Section 7, "The end of a container item", says that a large volume can take more than the time of a way back with data "and that the item then ends with no change", but 6.4.9 empties the live place before that end; (c) a copy back that needs more than the 1,800 seconds of `limits.seconds` ends with `limit_seconds` each time: each new attempt empties the place again, so the application stays stopped with mixed data. Tests `k10_6_4_9_an_interrupted_copy_back_has_already_emptied_the_live_volume` and its control `k10_6_4_9_a_copy_back_that_succeeds_replaces_the_data_of_the_newer_version`. | Recommendation: H61 builds no copy back with `data` true until OD-HOST-75 is decided. The recommended answer is a restore into isolated storage (Section 5); `data` true then stays refused, as the code refuses it today. |
| F2 | High | After a way back with data that succeeded, 6.4.9 deletes the copy and the kept version, and the replaced data of the newer version is not kept anywhere. R-689 accepted this loss (stage 2 Section 17.7). Increment 3A names "separate switch with recovery of old data". | With an isolated restore the choice stays open until the switch. The switch review (task H192) decides if the replaced live places stay until the operator deletes them. |
| F3 | Medium | The check "count of the entries and bytes of the regular files" accepts a changed file of the same length. Test `k10_6_4_6_counts_and_bytes_accept_a_copy_with_a_changed_file_that_a_digest_refuses`. | Add a digest of each path and its bytes to `copies.json`, and use it for the copy and for the restore (Q2). |
| F4 | Medium | 6.4.6 replaces "in one rename" the old copy, `copies.json` and the kept Compose file, environment file and digests. Section 6.4.5 puts the kept files in `files/` and the copy in `copies/`: one rename cannot replace both. A rename over a folder that is not empty also fails on Linux. | Record in `copies.json` the identity of the kept version (the SHA-256 of its digests file). Commit through the existing transition journal of `version.rs`. A copy whose identity is not the kept version counts as absent (`nothing_kept`). Swap folders with an exchange rename, then delete the old one. |
| F5 | Medium | The program measures the free disk of the root folder of the engine. The copy step writes into the folder of the application, which can be on a different file system. On an engine in a virtual machine the host cannot measure the file system of the engine. | Measure each destination file system. Add the needs when two places are on the same device. When a file system cannot be measured, refuse with `copy_not_possible`. |
| F6 | Medium | After a timeout during the copy, 6.4.6 starts the earlier version after `limits.seconds`. The hub ends the attempt at `limits.seconds` and 5 minutes. A slow start can pass that time, and the machine then acts on an item that the hub shows as `orphan`. | End the copy at a reserve before `limits.seconds`, so that the start of the earlier version and its report are inside the limit (Q3). |
| F7 | Medium | K10 does not say what the program does when it restarts during a copy step: a partial new copy, and a project that the item stopped. | At its start the program deletes an unfinished new copy through the transition journal. It does not start the project by itself: a step is never done again after a restart. The claim reports the application as interrupted (Q4). |
| F8 | Low | After a failed copy, the start of the earlier version can also fail. "The application keeps running as it was" is true only for a refusal before the stop. | The result adds `restarted`, a truth value. The screen says when the earlier version did not start. |
| F9 | Medium | `docker volume create` returns a volume that exists under the name and changes nothing. A restore that writes into a volume of that name can write into a volume of a different owner. The plan says: "Docker can reuse a name. Prove volume ownership at attachment." Test `h175_a_reused_volume_name_is_refused_and_that_volume_is_not_written`. | Write only into a volume that carries the label of this attempt and holds no file after its creation. Else end with `name_taken`, and do not write or delete that volume. |
| F10 | Low | `docker container cp` is not tried on Docker Desktop or on a rootless engine (R-689 leaves it open). A copy into a volume of a container that never started is also not tried. | H61 tries `docker container cp` on Docker Desktop and on a rootless engine, with a human check (stage 2 Section 17.7). Task H191 tries the other Docker facts of this design. |
| F11 | Low | The daemon refusal of `data` true has no test that runs by default. | Task H190 adds a unit test at the daemon. |
| F12 | Medium | The restore takes free disk while the live application writes. The check before the copy keeps the own limit of the machine free only at the start. A large restore can bring the free disk down until the live application gets a full disk (`ENOSPC`). That changes the live application, although the restore writes no live place. The model has no live writer, so its tests do not show this. | The restore measures the free disk again after each file and ends with `limit_disk` when the free bytes come to the own limit of the machine (Q8). A burst of the live application can still pass that limit; the screen says so before the item. |
| F13 | Low | The created container of step 8 needs the images of the kept version. `docker_prune` never removes an image that `keep` holds (K10 Section 6.4.10), but a person or a program outside Anima can remove it. | Before any place, check that each image digest of the kept version is on the engine; else refuse with `nothing_kept`. No pull for it (SF-041) (Q7). |
| F14 | Low | `application_remove` (6.4.8) finds the volumes of a project by the kept final form or by the project label. A restore volume is not in the project, and `restores/` is not named. | `volumes` true also removes `restores/` and each volume with the restore label of this application; `volumes` false keeps them, as it keeps `copies/`. While a restore runs, a removal is refused with `busy`. |

## 5. The proposed sequence: restore into isolated storage

The item `application_restore` (proposed name, Q1) restores the one copy of one application into
new places. It sends no command to the project: it does not stop, change or start it. It writes no
live volume, no live `binds/<name>`, and no file of `copies/`, `copies.json` or the kept version.

The limits of this statement: the live application continues to run and to write during the
restore. The restore takes free disk, disk input and output, and time of the engine. The model of
Section 3 has no live writer, so it shows only that the restore writes no live place, not that the
live application cannot notice the restore. F12 gives the risk of a full disk and its proposal.

1. **Hub admission.** A login or a browser session, with the typed name of the application (tier
   `name`, R-565). The machine must say in its claim that it can do `application_restore`. The hub
   refuses an API key and an MCP tool (Q5).
2. **Machine checks.** Managed applications are on; no item that changes Docker runs (`busy`); a
   kept version exists, `copies.json` names it and each image digest of it is on the engine
   (`nothing_kept`, F13); the ID of the item was never used for a restore (`name_taken`).
3. **Check of the copy.** Each folder of `copies/` must agree with `copies.json`: entries, bytes and
   digest (`copy_unverified`). The program makes nothing before this check.
4. **Leftovers.** For each earlier attempt of this application that did not end verified, the
   program removes first its containers and then its places. It finds them only by the label of an
   attempt that it recorded. It never removes a container or a place without that label. Docker
   refuses to remove a volume that a container mounts, also a container that never started: thus
   the containers go first. It keeps the record of that attempt as failed, so that the ID stays used.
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
   created container of the kept version that never starts. The container has the label of the
   attempt, the image digest of the kept version (SF-041), no network, no port and only the
   destination mount. The path checks of 6.4.6 apply. After each file the program measures the free
   disk again (F12, Q8).
9. **Verification.** The program reads each destination back through the engine and compares it
   with `copies.json` (`restore_unverified`). It does not trust its own count of what it sent.
10. **End with no switch.** The program removes the containers of the attempt. The record becomes
    `verified`, with the measures. The result has the outcome `succeeded` and `restore`: `verified`
    true, entries and bytes. The project uses its own places as before.
11. **Fault, timeout or stop.** The program removes the containers of the attempt first, then each
    place that this attempt made and that carries its label. The record becomes `failed`. The result
    has the outcome `failed` (or `stopped`) and the cause. No exception to the rule of Section 7 is
    necessary: no live place changed, so nothing must be brought back. When the removal cannot
    finish (a crash, the end of the time), step 4 of the next attempt removes the leftovers. A place
    without a verified record is never offered for a switch.

A refusal in steps 1 to 5 has the outcome `refused` and makes nothing. From step 6 the item has
started: a fault has the outcome `failed`, also `name_taken` at step 7. A check before the creation
can find a name that exists earlier, but only the check after the creation counts, because a
different program can make the volume between the two.

The switch (increment 3A, task H192) is a different item with its own ruling. It must check the
verified destination again, prove its identity at attachment (H182), keep the replaced live places,
and stop and start the project. The hub file rules (Section 6.4.4) refuse `external` and `name` for
a volume, so the program must make the final form that names a restored volume. These are points
for that review, not for H175.

## 6. Refusal matrix

Each refusal and each failure of a container item is final. Neither the hub nor the machine tries it
again by itself. The person asks again, and that makes a new item with a new ID (K10 Section 5).
The `outcome` of K10 Section 7 is in the third column: `refused` before the item changed anything,
`failed` after it started.

### 6.1 The copy step of `application_apply` (K10 6.4.6, accepted)

| Condition | When | Outcome and cause | Old app and volumes | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Free disk of the destination minus the sizes is below the limit | Before the stop | `refused`, `limit_disk` | Not stopped, unchanged | Free disk, then ask again | Row 1 of `h175_a_failed_copy_step_restarts_the_earlier_version_with_its_volumes_and_copy_unchanged` |
| A volume has no size | Before the stop | `refused`, `copy_not_possible` | Not stopped, unchanged | Not on this engine | Row 2 |
| Timeout during the copy | After the stop | `failed`, `limit_seconds` | Earlier version started again, unchanged | Ask again; a copy longer than the limit cannot succeed | Row 3 |
| The copy command ends early | After the stop | `failed`, `step_failed` | Earlier version started again, unchanged | Ask again | Row 4 |
| A different writer fills the disk during the copy | After the stop | `failed`, `step_failed` | Earlier version started again, unchanged | Free disk, then ask again | Row 5 |
| The copy does not agree with its source | After the stop | `failed`, `step_failed` | Earlier version started again, unchanged | Ask again once; then check the disk | Row 6 |
| A changed file of the same length | After the stop | With count and bytes: accepted (F3). With a digest: `failed`, `step_failed` | With a digest: unchanged | As above | `k10_6_4_6_counts_and_bytes_accept_a_copy_with_a_changed_file_that_a_digest_refuses` |

### 6.2 The proposed `application_restore`

| Condition | Where | Outcome and cause, or code | Old app and volumes | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| An API key or an MCP tool asks | Hub | `FORBIDDEN` | Unchanged | Use a login | Not built (H190) |
| The typed name is wrong | Hub | `INVALID` on `confirmName` | Unchanged | Type the name | Not built (H190) |
| The machine does not claim the type | Hub | `CONFLICT` | Unchanged | Update the machine | Not built (H190) |
| Managed applications are off | Machine | `refused`, `applications_off` | Unchanged | Turn the setting on at the machine | Existing refusal |
| A different item changes Docker | Machine | `refused`, `busy` | Unchanged | After that item ends | Existing refusal |
| No kept version, or the copy is of a different version | Machine | `refused`, `nothing_kept` | Unchanged | Not until an update with `keep` 1 | Not tested |
| An image of the kept version is not on the engine (removed outside Anima, F13) | Machine, before any place | `refused`, `nothing_kept` (proposed) | Unchanged | Not until an update with `keep` 1; Anima pulls no image for it | Not modelled |
| The ID of the attempt was used | Machine | `refused`, `name_taken` | Unchanged | Never with the same ID; a new item | `h175_a_new_attempt_removes_the_leftovers_of_a_lost_one_and_a_replay_of_the_lost_one_is_refused` |
| `copies/` does not agree with `copies.json` | Machine, before any place | `refused`, `copy_unverified` (proposed) | Unchanged; the copy is not deleted | Do not ask again; check the disk | Row 3 of `h175_each_fault_of_an_isolated_restore_leaves_the_running_application_and_its_volumes_unchanged` |
| Insufficient disk | Machine, before any place | `refused`, `limit_disk` | Unchanged | Free disk, then ask again; the screen shows the needed and the free bytes | Row 1 |
| A file system cannot be measured | Machine, before any place | `refused`, `copy_not_possible` | Unchanged | Not on this engine | Row 2 |
| Docker returns a volume that exists | Machine, at the creation | `failed`, `name_taken` | Unchanged; that volume is not written or deleted | A new item, which has a new name | `h175_a_reused_volume_name_is_refused_and_that_volume_is_not_written` |
| Timeout | Machine, during the copy | `failed`, `limit_seconds` | Unchanged; the containers, then the destination, are removed | A new item; a copy longer than the limit cannot succeed | Row 4 |
| The operator stops the item | Machine, during the copy | `stopped` | Unchanged; the containers, then the destination, are removed | A new item | Not modelled; the same path as row 4 |
| Partial data: the copy command ends early | Machine | `failed`, `step_failed` | Unchanged; the containers, then the destination, are removed | A new item | Row 5 |
| Partial data: the disk fills during the copy | Machine | `failed`, `step_failed` | Unchanged; the containers, then the destination, are removed | Free disk, then a new item | Row 6 |
| The live application writes during a large restore, and the free disk comes to the own limit of the machine (F12) | Machine, during the copy | `failed`, `limit_disk` (proposed) | The restore writes no live place; a burst of the live application that passes the limit can still give it a full disk | Free disk, then a new item | Not modelled: the model has no live writer |
| Partial data: the program stops during the copy | Machine | The hub: `failed`, `orphan` | Unchanged; the leftover containers and places carry the label | The next attempt removes them, containers first | `h175_a_new_attempt_removes_the_leftovers_of_a_lost_one_and_a_replay_of_the_lost_one_is_refused` |
| The destination does not agree with `copies.json` | Machine, after the copy | `failed`, `restore_unverified` (proposed) | Unchanged; the containers, then the destination, are removed | A new item once; then check the disk | Rows 7 and 8 |
| Success | Machine | `succeeded`, `verified` true | Unchanged; nothing switched; no container stays | Not applicable | `h175_a_verified_isolated_restore_switches_nothing` |
| An apply while a verified restore waits | Machine | `refused`, `restore_pending` (proposed) | Unchanged | Discard or switch first (Q6) | Not modelled |
| `application_remove` while a restore runs | Machine | `refused`, `busy` | Unchanged | After the restore ends | Existing refusal |
| `application_remove` after a restore (F14) | Machine | As K10 6.4.8 | `volumes` true also removes `restores/` and the restore volumes of this application; `volumes` false keeps them with `copies/` | Not applicable | Not modelled |

A lost item is never queued again to learn its outcome. The claim of the machine reports each
restore record (attempt, state, bytes), and the hub shows that report beside the receipt.

## 7. Behaviour of the CLI, the MCP tool and the client (CMD-030), proposed

- **Hub (K1).** `queueApplicationRestore(input: { applicationId, confirmName })` returns
  `ApplicationRestoreRequest` (`id`, `applicationId`, `deviceId`, `state`, `reason`, `verified`,
  `entries`, `bytes`). A login or a browser session only. `applicationRestore(id)` reads it.
- **CLI.** `anima applications restore <application>` asks for the name, or takes
  `--confirm-name <name>`, and prints the receipt. `anima applications restore-status <id>` reads the
  same receipt. Both have the stable JSON, table and help output of the neighbouring commands. The
  help says that the restore does not stop or change the running application and that no switch
  occurs.
- **MCP.** `anima_application_restore_status` only: a read of the receipt with codes and numbers,
  no path and no text of a file. No tool queues a restore: R-689 keeps the restore of data away from
  keys and tools. The exclusion is recorded with the CLI command and the listing test of
  `crates/anima-cli/tests/it/mcp/listing.rs` at implementation.
- **Client.** A section beside "Image rollback": "Restore the copy into separate storage". Before
  the item it shows the version that the copy belongs to, the bytes needed, the free bytes of each
  file system, the time limit and these sentences: "The running application is not stopped or
  changed. The restore uses free disk while the application runs. The restored copy waits on this
  device. Switching to it is a separate step that is not available yet." After the item it shows
  the receipt, the state, the verified bytes or the cause in words with the retry rule of Section 6.

## 8. Proposed contract diff

This text is not in the contracts (CON-001). Each new name, label, cause and value below is a
proposal of this review. Section 9 gives the points that need a decision.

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

 K10 Section 6.4.8, `application_remove`
+- `volumes` true also removes `restores/` and each volume with the restore label of the
+  application; `volumes` false keeps them, as it keeps `copies/`.

 K10 Section 6.4.9, `application_back` (only when OD-HOST-75 is A)
-  (each paragraph of `data` true: the in-place copy back)
+- The program refuses `data` true with `member_unknown`, and the hub makes no such item. A restore of
+  data is the type `application_restore` (the next free section of 6.4). A switch to a restored copy
+  is a different type with its own ruling.

+K10 Section 6.4.<next>, `application_restore` (new)
+  { "application": "<UUID>" }
+  The steps 2 to 11 of Section 5 of the H175 record. It sends no command to the project and writes
+  no live place. Containers with the label of an attempt are removed before its volumes.

 K10 Section 6.4.12, Which actor may ask
+| `application_restore` | Yes, after the operator types the name of the application | No |

 K10 Sections 5 and 7
+  Causes: `copy_unverified`, `restore_unverified`, and `restore_pending` when Q6 is A.
+  `name_taken` also covers a restore place that exists and an attempt ID that was used.
+  `nothing_kept` also covers an image of the kept version that is not on the engine.
+  `limit_disk` also ends a restore when the free disk comes to the own limit during the copy.
+  `application_restore` adds `restore`: `verified`, `entries`, `bytes`. `limits.seconds` is at most 1,800.

 K10 Section 4, the claim
+  `types` can hold `application_restore`. `restores` lists, for each application, each restore record:
+  attempt, state and bytes.

 K1: queueApplicationRestore, applicationRestore and ApplicationRestoreRequest (Section 7).
 K2: the work type `application_restore` in the constraint of the work shape of the jobs, in a
     migration with the next free number at implementation.
```

## 9. Questions for the operator

The questions are rows of the open decisions of the plan: Q1 is OD-HOST-75, Q2 to Q4 are
OD-HOST-76, and Q5 to Q8 are OD-HOST-77. The rows are the owner; this list
gives the detail.

- **Q1.** Do you replace the in-place copy back of K10 0.6 Section 6.4.9 with a restore into isolated
  storage that ends with no switch? R-689 accepted the copy back, with the loss of each change after
  the update on success and with the stopped application after a failure (F1). A: yes, as a new
  type `application_restore`; `data` true stays refused until a switch has its own ruling
  (recommended). B: yes, but keep the name: `data` true becomes the isolated restore. C: no, keep the
  text of R-689; H61 builds 6.4.9 as written.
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
  that exists and an attempt ID that was used; the existing `nothing_kept` also covers an image of
  the kept version that is not on the engine; two new codes, `copy_unverified` and
  `restore_unverified`, say which check failed (recommended). B: a new code for each case.
- **Q8.** How does a restore protect the free disk of the live application? A: it measures the free
  disk again after each file and ends with `limit_disk` at the own limit of the machine; the screen
  says that a burst of the application can still fill the disk (recommended). B: as A, with a
  reserve for the live application above the own limit, which the operator sets for each machine.
  C: only the check before the copy.

## 10. Tests

Disposable tests only. They are in
`isolated_recovery.rs` and its
folder. They test the model of Section 3, with its assumptions. They run no part of the
applications program and no Docker. Delete them when the tests of the real plan and executor land
(H61, H190).

| Test | What it proves in the model |
| --- | --- |
| `updating::h175_a_failed_copy_step_restarts_the_earlier_version_with_its_volumes_and_copy_unchanged` | Six faults of 6.4.6 (insufficient disk, no size, timeout, early end, disk full during the copy, a missing file): the outcome is `refused` before the stop and `failed` after it; the earlier version runs again with the same digests and places; the old copy, `copies.json` and the kept version are unchanged; no new copy stays; a refusal stops nothing. |
| `updating::h175_a_checked_copy_replaces_the_old_copy_and_keeps_the_version_that_ran` | The control: with no fault the copy is made and the kept version is the one that ran. |
| `updating::k10_6_4_6_counts_and_bytes_accept_a_copy_with_a_changed_file_that_a_digest_refuses` | F3. |
| `restoring::k10_6_4_9_an_interrupted_copy_back_has_already_emptied_the_live_volume` | F1, for a timeout, an early end and a full disk: the outcome is `failed`, `dataRestored` is false, the application is stopped, and the live volume is neither its earlier data nor the copy. |
| `restoring::k10_6_4_9_a_copy_back_that_succeeds_replaces_the_data_of_the_newer_version` | The control of F1: with no fault the copy back succeeds, which is the loss that R-689 accepted (F2). |
| `restoring::h175_each_fault_of_an_isolated_restore_leaves_the_running_application_and_its_volumes_unchanged` | Eight faults of the proposed restore: insufficient disk, no measurement, a bad copy, timeout, early end, disk full during the copy, a missing file and a changed file. The outcome is `refused` before any place and `failed` after the record. The project was never stopped; each live place, the copy and the kept version are unchanged; no restore place and no container stays. |
| `restoring::h175_a_verified_isolated_restore_switches_nothing` | The control: the restore is verified, the destinations hold the copy, no container stays, and no mount of the project names them. |
| `restoring::h175_a_reused_volume_name_is_refused_and_that_volume_is_not_written` | F9. |
| `restoring::h175_a_new_attempt_removes_the_leftovers_of_a_lost_one_and_a_replay_of_the_lost_one_is_refused` | The retry rule and no replay: the leftover container goes before its volume. |

Deliberate breaks, each made by hand and then removed: a stop in the isolated restore; no removal of
the destination after a fault; acceptance of a reused name; admission of a used ID; no start of the
earlier version after a failed copy; no removal of the new copy; a digest check that compares only
count and bytes; no disk check of the restore; an in-place copy back that does not empty the volume;
removal of the places before the containers; no removal of the leftover containers. At least one
test failed for each.

Commands and results (2026-12-18, this computer, after the merge of `origin/dev`):

- `cargo nextest run -p anima-applications --test isolated_recovery`: 9 tests run, 9 passed.
- `cargo clippy -p anima-applications --all-targets -- -D warnings`: no warning.
- `bun run gates:changed`: 10 of 10 pass (documents, fmt, clippy of `anima-applications`,
  `cargo nextest run -p anima-applications` with 157 passed and 19 skipped, deploy-maps,
  docker-patches, limits, names, imports, baseline), load about 50. This run is not the gate: the
  workflow `gates` on GitHub is (R-254).
- `bun run quality:documents`: ok.

## 11. Follow-up tasks

The tasks are rows of the plan. The first form of this record named them T1 to T8.

- **H189** (T1). The K10 text of Section 8 after the decisions OD-HOST-75,
  OD-HOST-76 and OD-HOST-77, with the K1 and K2 changes. The storage owner
  reads it, then a separate reviewer (CON-001).
- **H61** keeps the copy step (T2): the corrections F3 to F8 after the ruling on the H189 text, with
  the scenarios of Section 6.1 as tests of the real plan and executor, and its own try of
  `docker container cp` (stage 2 Section 17.7).
- **H190** (T3, T4, T6). The isolated restore in the applications program and the daemon, then the
  hub (K1, K2), the `anima` command, the MCP read tool and the client in the order of CMD-030; the
  daemon test of the refusal of `data` true; the scenarios of Section 6.2 as tests of the real code,
  which replace the model tests.
- **H191** (T5). Tries in a disposable engine of the Docker facts that this design assumes, with a
  human check for Docker Desktop and the rootless engine.
- **H192** (T7, T8). The review of the switch to a verified restore in increment 3A, with the discard
  of a verified restore that waits.

## 12. What this review does not prove

- No production code ran. The model shows that the proposed order of steps writes no live place
  under these faults. It does not show that a future implementation follows that order.
- The model has no live writer. It does not show that the live application never gets a full disk
  during a restore (F12).
- No Docker ran. The reuse of a volume name, the refusal to remove a volume in use,
  `docker container cp` into a container that never started, the behaviour of a full disk and the
  measurement of an engine in a virtual machine are from documentation and from the code of this
  repository, not tried here (H191).
- The hub, the CLI, the MCP tool and the client of Section 7 are not built.
- The storage owner has not read this record; H189 and H61 wait for that read. A security read of
  the final diff stays necessary (R-445).
- No human check is added now: H191 adds it with its tries.
