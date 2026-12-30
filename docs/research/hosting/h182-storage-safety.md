# Record: storage safety of H105 to H107 (task H182)

| Item | Value |
| --- | --- |
| Document | The review of task H182 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md). It adds no requirement (PLN-010). |
| Version | 1 |
| Date | 2026-12-18 |
| Status | Review done. Disposable tests only. The questions are the rows OD-HOST-104, OD-HOST-105 and OD-HOST-106 in the open decisions of the plan. The proposed contract text waits for them (CON-001). |
| Reviewed at | Branch `hosted/h182-storage-safety` from `origin/hosted/h178-delivery-revalidation` at `8ea4e6c44`, then merged with `170e964d7` (no change to the reviewed code) |
| Needs of the row | H79 inventory (the ordinary summary of `ab5099b7b`: no mounts), H88 preview (`anima applications remove-plan`: volume ownership `UNKNOWN`), the machine owner. The machine owner has not read this record. That read is a need of the follow-up tasks T1, T2, T3, T5 and T6 (Section 10). |
| Scope | R-906 and R-907: review and disposable tests. No Docker, no live operation, no contract change, no migration. |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Tests removed | 2026-12-30, by decision of the operator, before the real checks land: the tests of `attaching.rs` with the check P1, `h182_a_purge_refuses_a_volume_set_that_changed_after_the_preview_and_changes_nothing` and `h182_a_shared_volume_retained_by_a_second_installation_is_not_counted`. This record still cites them as the evidence of its review. Commit `ea201dfb4a` holds them. |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It ran no Docker command. The new tests are disposable: most of them
test a model of the proposed checks, not production code. Section 12 gives each assumption of the
model. Delete the model and its tests when the tests of the real checks land (T2, T3 and T6).

## 1. Result in short

- **Attachment identity is the name only, in each part.** Docker gives a volume no identifier but
  its name (D4). The H105 storage read joins a volume and its consumers by the exact name in the
  `.Mounts` text of `docker ps` (R-869). The applications program reads the volumes of a project
  by the project label and keeps the name and the label only (`Inventory`). The apply path has no
  check of an existing volume: Compose uses a volume of the name that exists (D1). Nothing compares
  a creation time or a mark. Thus the program cannot prove today that a container attaches the
  volume that this installation made. R-856 and the catalogue overrides contract already keep
  fresh-volume choices unavailable for this reason.
- **The cleanup preview freezes no ID, and no executor runs a cleanup.** `prune-plan` and the
  cleanup dialog show Docker estimates for the chosen classes only. The item holds classes only.
  The daemon claims `docker_prune` whenever it can apply, but the applications program has no
  executor for it and answers `type_unknown`. Thus no frozen ID is compared again, because none
  exists. The pure planner names networks by name, not by identifier.
- **The R-849 count leaves out a retained shared volume, but no test observes the count.** The
  count is the prior names that the read after the removal does not find. A volume that a second
  installation mounts stays (D2) and is not counted. The model test shows this. In the product,
  no test reaches `Measurement::count`: `Engine::open` needs root and the real Docker socket. Two
  mutants of `count` survive all 166 tests of `anima-applications` (Section 11). Before R-849 the
  count was the number of prior volumes (`inventory.volumes.len()`, line 168 of
  `control/removal.rs` at `40620974a`). HT-401 records that this worker reported two volumes when
  the purge removed one and the shared one stayed.
- **A purge compares no reviewed set.** The preview of H88 lists containers and routes only, and
  says that volume ownership is unknown. The item holds `volumes` true and nothing more. On the
  path by the project label, the real planner removes a volume that a different program made again
  under the same name after the preview. In the model, which takes Docker to refuse the one name
  and to remove the others (D3, not tried), it stops at a volume that a second installation
  mounts, after it removed the container of the application and the other volumes, so the removal
  ends `failed` with no count.
- **A retained volume has no Anima path to deletion.** After a removal with `volumes` false ends
  `done`, the Hub deletes the machine binding. A later purge of the same application is refused
  with `CONFLICT` ("Anima did not install this application"). K10 Section 6.4.8 says that `copies/`
  stays with the volumes "until a later `application_remove` with `volumes` true". The Hub cannot
  queue that removal.
- **Proposals.** P1: a creation mark on each volume, checked after the containers exist and before
  one starts. P2: the purge item carries the reviewed volume identities, and the machine refuses a
  changed or shared set before any step. P3: the cleanup item carries the IDs that a machine
  preview froze, and the machine refuses a stale frozen ID. The model tests show each rule. Each
  needs a decision first (Section 9). Each leaves a gap: P1 trusts a volume made before the change
  on its first apply, P2 narrows F3 and F4 but cannot close them, because Docker has no
  conditional volume delete, and the expiry of the P3 preview is a detail that this review chose
  (Section 6).

## 2. Terms

| Term | Meaning in this record |
| --- | --- |
| Attachment | The moment when a container of the installation exists and references a volume by name, before it starts. |
| Identity | What a read can compare for one volume: the name, `CreatedAt`, the project label and the mark. |
| Mark | A proposed label with a random value that the applications program writes when it makes a volume and records for the installation (P1). |
| Reviewed set | The identities of the volumes of the project that the operator saw in the preview of a purge (P2). |
| Frozen IDs | The container IDs, network identifiers and image IDs that a cleanup preview named (P3). |
| Retained | A volume that stays after a removal: by request (`volumes` false) or because Docker refuses to remove it. |
| Shared | A volume of the project that a container outside the project mounts, for example a container of an adopted project. |

## 3. What was read, and the Docker facts

Rulings and contracts: R-752 (`docker_prune`), R-849 (the measured count), R-856 and
[catalogue-overrides.md](../../../contracts/catalogue-overrides.md) (no fresh-volume choice until the
worker proves ownership through attachment), R-869 (consumer IDs), R-906, R-907, K10 Sections
6.4.3, 6.4.4, 6.4.8 and 6.4.10 and the R-849 text of Section 7
([work-route.md](../../../contracts/work-route.md) lines 741 to 811 and 1427 to 1443), and K1
`ContainerVolume`, `ApplicationRemoveInput` and `DockerPruneInput`. The plan: the rows H79, H88,
H105, H106, H107, H175 and H192, the handoff paragraph "Storage" and HT-399, HT-400 and HT-401.
The [H175 record](h175-isolated-recovery.md) gives the volume facts that H191 tries (its Section 3).

The model takes these Docker facts as true. They come from the Docker documentation, from the H175
record and from the code of this repository. None was tried here (T5).

| ID | Fact |
| --- | --- |
| D1 | `docker volume create <name>` returns a volume that exists under the name and changes nothing. Compose uses an existing volume of the name. (H175 F9.) |
| D2 | Docker refuses to remove a volume that a container mounts, running or stopped. (H175 Section 3.) |
| D3 | `docker volume rm a b`, when Docker refuses one name, removes the others and exits with an error. |
| D4 | A local volume has no identifier but its name. `GET /volumes/{name}` gives `CreatedAt`, `Labels` and `Mountpoint`. The labels of a local volume do not change after its creation. A volume made again under the same name gets a new `CreatedAt`; the precision of that time is not known. |
| D5 | `docker compose down --volumes` leaves a volume of the project that a container of a different project mounts. The H107 row says that the disposable worker "reported one absent name on purge while the shared volume survived", so the command ended well on that engine. Its exit status is not recorded. |
| D6 | `docker ps --format '{{.Mounts}}'` writes, for each mount, the volume name or the bind source path, joined with commas. |
| D7 | Compose writes the labels of a top-level volume of the file when it makes the volume. Recent Compose versions refuse, or ask, when the labels of an existing volume are different from the file. |

## 4. What the code does today (CMD-030 order)

| Workflow | Hub | CLI | MCP | Client | Identity that it uses |
| --- | --- | --- | --- | --- | --- |
| H105 storage read | `containerStorage(deviceId)`, guard `Authenticated`; a read key passes. One SSH line runs `docker system df -v`, `docker system df` and `docker ps -a --no-trunc` in sequence ([storage.rs](../../../crates/hub/src/work/containers/storage.rs) lines 12 to 35 and 111 to 125). | `anima containers volumes <device>`, `anima containers volume <device> <name>`: `Attached`, `ReportedUnused` or `Unknown` ([volume.rs](../../../crates/anima-cli/src/containers/storage/volume.rs) lines 32 to 45). | `anima_container_storage`, `anima_container_volume` (read). | Hosting, Storage, the volume page. | The name. A consumer is the full ID of the same `docker ps` row whose `.Mounts` text names the volume, split at commas ([consumers.rs](../../../crates/hub/src/work/containers/storage/consumers.rs) lines 7 to 45, `User::lists` at line 255 of storage.rs). No `CreatedAt`, no label. |
| H106 cleanup | `queueDockerPrune(input: {deviceId, what})`: a `Login` or `Browser` session only; an empty or repeated selection is `INVALID` ([prune.rs](../../../crates/hub/src/work/containers/graphql/prune.rs) lines 114 to 150). `dockerPrune(id)`: `Authenticated`. | `anima containers prune <device> [--containers] [--images] [--networks] [--yes]` asks first (CMD-024). `prune-plan <device> --class …` reads estimates only, `eligibility: "UNOBSERVED"` ([plan.rs](../../../crates/anima-cli/src/containers/apply/prune/plan.rs) lines 70 to 112). `prune-status <id>`. | `anima_container_prune_plan` (read). No queue tool and no status tool (R-752). | The cleanup dialog sends `{deviceId, what}` and compares the receipt with the device and the classes. | None. The item is `{ "what": [...] }`. The program has no executor: `HostingControl::run` answers `type_unknown` ([control.rs](../../../crates/anima-applications/src/control.rs) line 147; [dispatch.rs](../../../crates/anima-applications/src/control/dispatch.rs) line 202). The daemon claims the type when it can apply ([hosting.rs](../../../crates/daemon/src/runtime/hosting.rs) line 102). The pure planner names networks by name ([prune.rs](../../../crates/anima-applications/src/work/prune.rs) line 87). |
| H88 and H107 removal | `queueApplicationRemove(input: {applicationId, volumes, images})`: a `Login` or `Browser` session; the machine comes from the binding, else `CONFLICT` ([hosting.rs](../../../crates/hub/src/work/jobs/hosting.rs) lines 75 to 103). The claim checks the same binding generation. A `done` removal deletes the binding ([store.rs](../../../crates/hub/src/work/jobs/store.rs) lines 245 to 250). | `anima containers remove <application> [--volumes] [--images]` asks nothing ([removal.rs](../../../crates/anima-cli/src/containers/apply/removal.rs) lines 34 to 47). `anima applications remove-plan <application> --device <id>` reads containers and routes; volume ownership, bind folders and image ownership are `UNKNOWN`. `remove-status <id>`. | `anima_application_remove_plan`, `anima_application_remove_status` (read). No queue tool. | The removal dialog asks for the typed name and sends `{applicationId, volumes, images}`. It says "Exact purge ownership is unknown". | The project label and the name. The program reads `docker volume ls --filter label=com.docker.compose.project=<project>` and keeps the names ([control/removal.rs](../../../crates/anima-applications/src/control/removal.rs) lines 157 to 201). It plans again after Start with the facts of that moment (line 58) and compares nothing with the preview. |
| H107 count | The Hub drops a volume count that the item did not ask for. | "Reported volume count", "Unavailable". | `anima_application_remove_status`. | "Reported volume count" or "Volume count unavailable". | The prior names of a label read on one verified connection, then a read of those names after the removal; a name that the read finds counts as present ([measure.rs](../../../crates/anima-applications/src/control/removal/measure.rs) lines 23 to 71). |

## 5. Findings

| ID | Severity | Finding | Serves | Proposal |
| --- | --- | --- | --- | --- |
| F1 | High | The apply path does not check an existing volume. `project_checked` compares only the folder of the containers of the project ([apply.rs](../../../crates/anima-applications/src/work/apply.rs) lines 114 to 131). Compose then uses any volume of the name (D1): a volume that an earlier install retained, or one that a person or a program made. The program cannot prove ownership through attachment. | Predictable; R-856; the handoff "Prove volume ownership at attachment" | P1 (Section 6.1), after OD-HOST-104. |
| F2 | Medium | The inventory of the program holds a volume as name and project label only ([inventory.rs](../../../crates/anima-applications/src/inventory.rs) lines 35 to 39), and a container with no mounts (lines 9 to 21). No part of the program can compare a creation time, a mark or a consumer outside the project. | Domain-based (the type cannot say what the rule needs) | P1 and P2 add the identity and the mounts to the read of the program. |
| F3 | High | A purge compares no reviewed set. On the path by the project label the real plan removes a replacement that the operator never saw. Test `purging::h182_today_a_purge_removes_a_replacement_and_stops_at_a_shared_volume`. On the Compose path, Compose decides from the kept final form, by name. | Predictable; the handoff "H88 needs a fresh ownership check before any purge" | P2 (Section 6.2), after OD-HOST-105. |
| F4 | Medium | On the path by the project label, a volume that a second installation mounts makes the `volume rm` step fail after the container of the application and the other volumes are gone (D2, D3). The program then answers `failed` before the measurement ([control/removal.rs](../../../crates/anima-applications/src/control/removal.rs) lines 95 to 97), so the receipt has no count of what went. Same test as F3. | Predictable (the outcome does not say what changed) | P2 refuses before any step. |
| F5 | Medium | No test observes the R-849 count. `Measurement::count` needs an `Engine`, and `Engine::open` needs root and the real socket ([docker_peer.rs](../../../crates/anima-applications/src/control/docker_peer.rs) lines 47 to 66). The two tests of `measure` compute the difference in the test. Mutant A (count every prior name, line 70) and mutant B (accept names outside the prior set, line 67) survive all 166 tests of the crate. | Predictable; R-849 | T4: a test of the count through the real path. Mutants A and B are in Section 11. |
| F6 | Medium | The cleanup item holds classes only, and no executor exists. A dispatched cleanup is claimed and refused with `type_unknown`. The preview freezes no ID, so no set can be rejected when it changed. | Predictable; R-752; the handoff "Reject a changed set" | P3 (Section 6.3), after OD-HOST-106. |
| F7 | Low | The pure cleanup planner removes networks by name (`network rm -- <name>`). A network made again under the same name between a preview and the execution is a different network. Test row "a network made again under the same name" of `cleaning::h182_a_stale_frozen_id_refuses_the_whole_cleanup`. | Predictable | P3 freezes the network identifier. |
| F8 | Medium | After a `done` removal with `volumes` false the Hub deletes the binding ([binding.rs](../../../crates/hub/src/work/jobs/store/history/binding.rs) lines 148 to 166), and a later purge is refused with `CONFLICT`. The retained volumes and `copies/` then have no Anima path to deletion, against the text of K10 Section 6.4.8. Code reading; not tested here. | Predictable; K10 6.4.8 | T3 decides: keep a purge-only binding, or change the K10 sentence. |
| F9 | Medium | `anima containers remove --volumes` deletes data and asks nothing. CMD-024 asks for a confirmation or `--yes`, and the tier `name` of UI-033 asks for the exact name. The client asks for the typed name; `anima containers prune` asks. Code reading; not tested here. H179 also reviews H88 removal. | CMD-024; R-565 | T3, or H179 if it takes the CLI removal. |
| F10 | Low | The H105 read splits the `.Mounts` text at commas. A bind source path that holds a comma and then a volume name makes a false consumer of that volume (D6). The volume then shows as attached, which is the safe direction for a deletion, but the consumer ID is wrong. Code reading; not tested here. | Predictable; R-869 | T3 reads the mounts as structured data (`docker container inspect`), which R-869 must allow first. |
| F11 | Low | The `containers` and `networks` counts of a removal receipt are the counts of the inventory before the removal, not measured ([control/removal.rs](../../../crates/anima-applications/src/control/removal.rs) lines 205 to 228). K10 Section 7 says that each count is what "the engine says it freed". The CLI says "Containers removed" and "Networks removed" ([removal.rs](../../../crates/anima-cli/src/containers/apply/removal.rs) lines 93 to 97), and the dialog says "Removed 2 containers, 1 network" ([removal.ts](../../../apps/client/src/lib/hosting/removal/removal.ts)). R-849 does not cover these counts: its sentence on "reported counts without provenance" is about the volume counts of the workers from before the measurement (K10 Section 7). | Predictable | No change in H182. A later task measures these counts or names them as the counts before the removal; the record notes it. |

## 6. Proposals

### 6.1 P1: identity at attachment

1. At the first creation of each named volume of an installation, the program chooses a random
   mark. The final form gives the top-level volume the label `ing.anima.volume.mark` (a proposed
   name) with that mark. Each later final form writes the same mark (D7): a new mark would make
   Compose refuse, or ask to make the volume again.
2. The program makes the volumes, then reads each one. A volume whose mark is not the mark of this
   attempt existed before (D1). The program refuses with `name_taken` and removes only the volumes
   that carry the mark of this attempt.
3. The program creates the containers with no start (`up --no-start`).
4. For each mount of each container of the project, the volume of that name must have the
   identity that step 2 recorded: name, `CreatedAt` and mark. Else `name_taken`: the program
   removes the containers of the attempt first, then the volumes that still have the identity of
   this attempt. It never removes a volume without that identity.
5. Only then does the program start the project. From step 3 the containers reference the volumes,
   so Docker refuses to remove them (D2) until the program removes the containers.
6. The program records the identities in the records of the installation. A later apply, a way
   back and the H192 switch do steps 3 to 5 with the recorded identities. For the H192 switch the
   label of the restore attempt of H175 (Section 5 step 7) is the mark, and the record
   `restores/<attempt>.json` holds the identity.

A volume made before P1 has no mark. The first apply after the change records its name and
`CreatedAt` as its identity, and later checks compare those (OD-HOST-104).

Remaining gap of P1: for a volume made before the change, P1 is trust on first use. The first
apply records the volume that has the name at that moment, and nothing proves that this
installation made it. Thus the ownership of the volumes of each existing installation stays
unproven after the change. P1 proves only that a later apply, way back or switch attaches the
volume that the first apply after the change recorded. This matters for H192: a switch of an
installation from before the change compares with a recorded identity that nothing proved.

### 6.2 P2: the reviewed set of a purge

1. The H105 read (or a new read of the program) gives, for each volume of the project, the name,
   `CreatedAt`, the mark and each consumer outside the project. The H88 preview shows them.
2. The purge item carries the reviewed identities. The Hub keeps them in the immutable parameters.
3. Before any step, and again after Start, the program reads the volumes with the project label.
   The set must be the reviewed set, with the same identities, and no container outside the
   project may mount one of them. Else the item is refused with the proposed cause
   `storage_changed`, and nothing changes. The operator reads the preview again.
4. The R-849 measurement stays as accepted: the prior names are the reviewed names.

Remaining gap of P2: Docker has no conditional volume delete. `docker volume rm <name>` removes
the volume that has the name at that moment, and `compose down --volumes` does the same for the
volumes of the project. A volume that a different program replaces, or that a container outside
the project attaches, between the last check of step 3 and the `volume rm` step (or inside
`compose down --volumes`) still gives the outcome of F3 or F4. Thus P2 makes the window of F3
and F4 short, but it does not close them.

### 6.3 P3: the frozen IDs of a cleanup

1. The program computes a preview with the rules of K10 Section 6.4.10 (the real planner
   `pruned`) and returns the exact container IDs, network identifiers and image IDs, and the
   exclusions. The Hub keeps the preview for a limited time. This review chose five minutes; that
   time is a detail of OD-HOST-106, not a given (CON-001).
2. The operator confirms the preview. The item carries the frozen IDs.
3. The program computes the plan again with the facts of now. Each frozen ID must be in it. Else
   the whole cleanup is refused with the proposed cause `cleanup_changed`, and nothing is removed.
4. The program removes only the frozen IDs, networks by identifier. A candidate that appeared after
   the preview stays, and the receipt says how many stayed.

Remaining gap of P3: the expiry of the preview is a detail that this review chose, not a fact of
K10 or of a ruling. OD-HOST-106 asks the operator for it.

### 6.4 The count

The R-849 rule already leaves out a retained shared volume. Keep it. A name that a different
program makes again before the read after the removal counts as present, so the count can be lower
than what went and never higher. P2 makes the case rare: the purge refuses a shared set before any
step.

## 7. Refusal matrix

Each refusal is final. Neither the Hub nor the machine tries it again by itself. The operator
asks again, which makes a new item with a new ID (K10 Section 5). A lost result is never queued
again to learn its outcome.

| Workflow | Condition | Where | Outcome, cause or code | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Storage read | Not signed in | Hub | `UNAUTHENTICATED` | Sign in | `api_003_each_query_refuses_a_caller_who_is_not_signed_in` |
| Storage read | An abbreviated, malformed or ambiguous consumer row | Hub | No identified consumer; the count stays separate (R-869) | Read again | `h105_volume_consumers_use_full_ids_from_the_same_exact_mount_rows` |
| Cleanup | An API key | Hub | `FORBIDDEN` | Use a login | `d_23_an_api_key_is_refused_each_listed_root_in_any_spelling` |
| Cleanup | A `CommandLine` token | Hub | `CONFLICT` (H64 table) | Use a login or the browser | Not tested here |
| Cleanup | An empty or repeated selection | Hub, CLI | `INVALID`; CLI `USAGE` | Choose each class once | `h106_cli_and_mcp_preview_selected_scope_without_queueing_cleanup` |
| Cleanup | Any dispatched cleanup today | Machine | `refused`, `type_unknown` | None until an executor lands (T6) | Not tested (daemon tests are ignored) |
| Cleanup (P3) | A frozen ID is absent or no longer eligible: removed, started again, used now, protected now, a network made again | Machine | `refused`, `cleanup_changed` (proposed); nothing removed | Preview again, then confirm | `cleaning::h182_a_stale_frozen_id_refuses_the_whole_cleanup` (model) |
| Cleanup (P3) | A new candidate after the preview | Machine | It stays; only the frozen IDs go | Preview again for it | `cleaning::h182_a_cleanup_removes_only_the_frozen_ids_and_leaves_out_a_new_candidate` (model) |
| Removal | An API key; a `CommandLine` token | Hub | `FORBIDDEN`; `CONFLICT` | Use a login | `d_23_an_api_key_is_refused_each_listed_root_in_any_spelling`; the token kind is not tested here |
| Removal | No binding (also after a `done` removal, F8) | Hub | `CONFLICT` | None through Anima today | Not tested |
| Removal | `volumes` true and "The hub may delete volumes" off | Machine | `refused`, `not_at_machine` | Turn the setting on at the machine | `k10_6_4_8_volumes_true_needs_the_hub_may_delete_volumes` |
| Purge today | A volume replaced after the preview, path by the label | Machine | `succeeded`; the replacement is removed (F3) | Not applicable | `purging::h182_today_a_purge_removes_a_replacement_and_stops_at_a_shared_volume` |
| Purge today | A volume that a second installation mounts, path by the label | Machine | `failed`, `step_failed`; the other volumes are gone; no count (F4) | Ask again; the shared volume stays | Same test |
| Purge (P2) | Replaced, attached to a container outside the project, added or gone | Machine, before any step | `refused`, `storage_changed` (proposed); nothing changes | Preview again | `purging::h182_a_purge_refuses_a_volume_set_that_changed_after_the_preview_and_changes_nothing` (model) |
| Purge (P2) | The reviewed set | Machine | `succeeded`; each reviewed volume goes; count 2 | Not applicable | `purging::h182_a_purge_of_the_reviewed_volumes_removes_them_and_counts_each` |
| Count | A volume that a second installation mounts stays | Machine | Not counted | Not applicable | `purging::h182_a_shared_volume_retained_by_a_second_installation_is_not_counted` (model of the rule) |
| Count | An unsupported engine, a lost connection, a changed worker, incomplete data | Machine | `removed.volumes` absent; the removal result stays | No retry on a new connection (R-849) | `h107_only_one_explicit_direct_listener_qualifies`, `h107_missing_or_unbounded_docker_inventory_yields_no_evidence` |
| Attachment (P1) | A volume of the name existed (with or without the project label) | Machine | `refused`, `name_taken`; that volume unchanged; the volumes of the attempt removed | A new item after the operator removes or renames that volume | `attaching::h182_a_volume_that_existed_under_the_name_is_refused_and_left_as_it_was` (model) |
| Attachment (P1) | A volume replaced between its creation and the creation of the container (with a copy of the mark or none) | Machine, before any start | `failed`, `name_taken`; the replacement unchanged; no container stays | A new item | `attaching::h182_a_volume_replaced_before_its_container_attaches_is_refused_before_any_start` (model) |

## 8. Proposed contract diff (not applied, CON-001)

Each new name, label and cause below is a proposal of this review. Section 9 gives the points that
need a decision. The text does not close the gaps of Section 6: P1 is trust on first use for a
volume made before the change, P2 cannot make a volume delete conditional, and the expiry of the
cleanup preview (five minutes in this draft) is a detail that the operator decides in
OD-HOST-106.

```diff
 K10 Section 6.4.4, What the program adds
+- For each top-level volume, the label `ing.anima.volume.mark` with the mark that the program
+  recorded when it made the volume. A hub file still has no member for a top-level volume.

 K10 Section 6.4.6, `application_apply` (and 6.4.9 and the H192 switch)
+- The program makes the volumes, reads each one, and refuses with `name_taken` when a volume
+  does not carry the mark of this attempt. It creates the containers with no start. It refuses
+  with `name_taken` when a volume that a container of the project mounts has not the recorded
+  name, `CreatedAt` and mark. Then it removes the containers of the attempt first and the volumes
+  that still have the identity of this attempt. It starts the project only after this check.

 K10 Section 6.4.8, `application_remove`
-{ "application": "<UUID>", "volumes": false, "images": false }
+{ "application": "<UUID>", "volumes": false, "images": false,
+  "reviewed": [ { "name": "<volume>", "createdAt": "<RFC 3339>", "mark": "<mark or null>" } ] }
+- With `volumes` true, `reviewed` is required. Before any step and again after the start, the
+  program refuses with `storage_changed` when the volumes with the project label are not the
+  reviewed ones with the same identity, or when a container outside the project mounts one.
+- (F8, T3) The sentence "until a later `application_remove` with `volumes` true" changes, or the
+  Hub keeps a purge-only binding after a removal with `volumes` false.

 K10 Section 6.4.10, `docker_prune`
-{ "what": ["containers", "images", "networks"] }
+{ "what": [...], "frozen": { "containers": ["<64 hex>"], "networks": ["<64 hex>"], "images": ["sha256:<64 hex>"] } }
+- A preview item (`"preview": true`) computes the plan and returns the IDs; it removes nothing.
+- The program refuses with `cleanup_changed` when a frozen ID is not in the plan of now. It
+  removes only frozen IDs, a network by its identifier.

 K10 Sections 5 and 7
+  Causes `storage_changed` and `cleanup_changed`. `name_taken` also covers a volume without the
+  mark of the attempt at attachment.

 K1
+  ContainerVolume.createdAt: String, ContainerVolume.mark: String, and the consumers outside the
+  project (R-869 changes: a structured mount read in place of the comma split).
+  ApplicationRemoveInput.reviewed: [ReviewedVolumeInput!]
+  Query.dockerPrunePreview(deviceId, what) and DockerPruneInput.previewId: ID
 K2
+  A table for the cleanup preview (frozen IDs, expiry; the time is the answer of OD-HOST-106,
+  five minutes in this draft), in a migration with the next free number at implementation.
+  P1 and P2 need no Hub table.
```

## 9. Questions for the operator

The rows are in the open decisions of the plan.

- **OD-HOST-104.** How does the program prove which volume a container of an
  installation attaches? A: a random mark label at the first creation, recorded with `CreatedAt`,
  checked after the containers exist and before one starts; volumes made before the change use
  name and `CreatedAt` (recommended). B: name and `CreatedAt` only, no label. C: the name only;
  fresh-volume choices (R-856) and the H192 switch stay unavailable. Gap of A: for a volume made
  before the change, A is trust on first use, so the ownership of the volumes of an existing
  installation stays unproven, also for the H192 switch.
- **OD-HOST-105.** When the volumes of a purge changed after the preview (replaced, attached
  to a container outside the project, added or gone), what does the program do? A: the item
  carries the reviewed identities, and the program refuses the whole item before any step with
  `storage_changed` (recommended). B: it removes the rest and keeps the changed volumes, and the
  receipt names them as kept. C: no reviewed set; the program compares only with its own records.
  Gap of A and B: Docker has no conditional volume delete, so a change between the last check
  and `volume rm` (or inside `compose down --volumes`) still gives F3 or F4. A narrows F3 and F4;
  it does not close them.
- **OD-HOST-106.** Does a cleanup carry the IDs of its preview? A: the program computes
  the preview, the item carries those IDs (networks by identifier), and the program refuses the
  whole cleanup with `cleanup_changed` when one frozen ID is absent or no longer eligible; it never
  removes an ID that the preview did not hold (recommended). B: as A, but it removes the frozen IDs
  that are still eligible and reports the others. C: classes only, as K10 6.4.10 says now. With A
  or B: how long does the Hub keep a preview? This review chose five minutes; that is a question,
  not a given (CON-001).

## 10. Proposed follow-up tasks

The coordinator gives the numbers.

| Task | Content | Needs |
| --- | --- | --- |
| T1 | Write the K10, K1 and K2 text of P1 (Section 8). Read by the machine owner and the storage owner, then by a separate reviewer. | OD-HOST-104, machine owner, storage owner |
| T2 | Build P1 in the applications program for apply, way back and the H192 switch, with tests of the real plan and executor. Delete `attaching.rs` of the model then. | T1 ruling, T5 results (D1, D4, D7), machine owner |
| T3 | Build P2: the identity read for H105 (with the R-869 change for F10), the H88 preview of the volume set, the `reviewed` member, the check before any step, the CLI confirmation of F9, and the answer to F8. Delete `purging.rs` of the model then. | OD-HOST-105, T1, H179 (the removal binding), machine owner |
| T4 | A test that observes the count rule of `Measurement::count`, so that mutants A and B of Section 11 fail. For example, `count` calls a pure function over the two snapshots that a unit test reaches, and the reads stay on the verified connection. No test build may accept a different engine. | R-849 |
| T5 | Try D3 to D7 in a disposable engine, never on a machine in use, with H191. Write a human check for Docker Desktop and the rootless engine. | H191 or a disposable engine, machine owner |
| T6 | Build P3 and the `docker_prune` executor: the preview item, the frozen IDs, networks by identifier, the refusal, the receipt, then the Hub, the CLI, the MCP read and the dialog (CMD-030). Delete `cleaning.rs` of the model then. | OD-HOST-106, R-752 limits, K10 review, machine owner |

No human check is added now. T5 adds it with its tries. HT-399, HT-400 and HT-401 stay open.

## 11. Tests and commands

The tests are in [storage_safety.rs](../../../crates/anima-applications/tests/storage_safety.rs) and its
folder. They test the model of Section 12 with its assumptions, and they run the real pure planners
where Section 7 says so. They run no Docker and write no disk.

| Test | What it proves |
| --- | --- |
| `attaching::h182_a_fresh_volume_is_recorded_with_its_mark_and_its_container_starts` | Model, control of P1: the volumes carry the marks, the records hold the identities, the container starts, and the start log of the engine names it. |
| `attaching::h182_a_volume_that_existed_under_the_name_is_refused_and_left_as_it_was` | Model, P1 step 2, with and without the project label: `name_taken`, the old volume unchanged, the volume that the attempt made removed, no container, and the start log empty. |
| `attaching::h182_a_volume_replaced_before_its_container_attaches_is_refused_before_any_start` | Model, P1 step 4: a replacement with a copy of the mark or with none is refused, is not removed, and the start log is empty. The engine keeps the log after a container removal, so a start before the check is seen (M14). |
| `purging::h182_a_purge_refuses_a_volume_set_that_changed_after_the_preview_and_changes_nothing` | Model of P2 before the real plan: five changes after the preview (replaced with a copy of the mark, replaced with no mark, attached to a container of the second installation, a new volume, a volume gone). Each is `storage_changed`, and the engine is unchanged. |
| `purging::h182_a_purge_of_the_reviewed_volumes_removes_them_and_counts_each` | Control: the real plan runs, both reviewed volumes go, the count is 2, the volume of the adopted project stays. |
| `purging::h182_today_a_purge_removes_a_replacement_and_stops_at_a_shared_volume` | The negative control on the real planner: F3 and F4. |
| `purging::h182_a_shared_volume_retained_by_a_second_installation_is_not_counted` | Model of the R-849 rule: the shared volume stays (D2, D5) and the count is 1; a name made again counts as present. |
| `cleaning::h182_a_stale_frozen_id_refuses_the_whole_cleanup` | The real planner at the preview and at the execution, with P3: a removed container, a container started again, an image used now, a network made again under its name and a container protected now each give `cleanup_changed` with that one ID. |
| `cleaning::h182_a_cleanup_removes_only_the_frozen_ids_and_leaves_out_a_new_candidate` | Control of P3: the plan of today names the new candidate; the frozen set does not. |

Mutations. Each was made in place, the tests ran, and `git checkout -- <file>` restored the file.

| Mutant | Change | Result |
| --- | --- | --- |
| M1 | Real [prune.rs](../../../crates/anima-applications/src/work/prune.rs): no `!container.running` | `h182_a_stale_frozen_id_refuses_the_whole_cleanup` fails |
| M2 | Real prune.rs: no `!image.used` | The same test fails |
| M3 | Real prune.rs: the protected check always passes | The same test fails |
| M4 | Real [removal.rs](../../../crates/anima-applications/src/work/removal.rs): `by_the_label` takes each volume, not only the project label | Two purge tests fail |
| M5 | Model: step 2 of P1 compares the name, not the mark | The test of the existing volume fails |
| M6 | Model: step 4 of P1 passes always | The test of the replacement fails |
| M7 | Model: step 4 of P1 compares name and mark, not `CreatedAt` | The test of the replacement fails (the row with a copy of the mark) |
| M8 | Model: the undo removes a volume of the name whatever its identity | The test of the replacement fails |
| M9 | Model: P2 does not check consumers outside the project | The test of the changed set fails (the row "attached") |
| M10 | Model: P2 compares names only | The test of the changed set fails (the rows "replaced") |
| M11 | Model: the count counts each prior name | The test of the shared volume fails |
| M12 | Model: P3 accepts a stale ID | The stale test fails |
| M13 | Model: P3 reads network names as identifiers | The stale test fails (the row of the network) |
| M14 | Model: `installed` starts the project before step 4 of P1 (the start moved above the `attached` check) | The test of the replacement fails ("nothing started"); 8 of 9 pass. Before the start log, all 9 tests passed with this mutant, because the undo removes the container |
| A | Real [measure.rs](../../../crates/anima-applications/src/control/removal/measure.rs) line 70: count every prior name | Survives: 166 tests of `anima-applications` pass (F5) |
| B | Real measure.rs line 67: no `is_subset` check | Survives: 166 tests pass (F5) |

Commands (2026-12-18, this computer, `DATABASE_URL` unset; no test of this task needs PostgreSQL):

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 cargo nextest run -p anima-applications --test storage_safety` | 9 tests run, 9 passed |
| `CARGO_INCREMENTAL=0 cargo nextest run -p anima-applications` (after the merge of `170e964d7`) | 166 passed (157 earlier tests and the 9 new ones), 19 skipped |
| `CARGO_INCREMENTAL=0 cargo nextest run -p anima-applications` with mutant A, then with mutant B | 157 passed before the new tests, and 166 passed with them; 19 skipped, each time |
| M14 in place in `proposal.rs`, `cargo nextest run -p anima-applications --test storage_safety --no-fail-fast`, then `git checkout -- crates/anima-applications/tests/storage_safety/proposal.rs` | 8 passed, 1 failed; after the restore 9 passed |
| `python3 -I <scratchpad>/mutate.py` (M1 to M13, one at a time, each restored), before and again after the start log of M14 | Each mutant made at least one test fail, each time |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-applications --tests -- -D warnings` | No warning |
| `cargo fmt -p anima-applications --check` | Passed |
| `bun run quality:limits`, `quality:names`, `quality:imports` | Each passed |
| `bun run quality:register`, then `bun run quality:documents` | With the placeholders, no generated file changed (the generator lists no row that waits for a number). With the numbers OD-HOST-104 to OD-HOST-106, `docs/operator-queue.md` lists the three rows (179 open decisions). Documents: ok |

## 12. The model and the limits of this review

- The engine of the model holds volumes (name, a creation tick, the project label and a mark),
  containers (name, project label, run state, the names of their mounts) and a log of the
  containers that it started, which a removal does not erase. It has no network and no
  image: the cleanup tests use the real `Inventory` with a map of network names to identifiers.
- Its rules are D1 to D3 and D5 of Section 3. D4 is assumed: the model gives a new creation tick
  to each creation, so a replacement made in the same second as the original is not modelled.
- It runs only the Docker commands `container rm --force` and `volume rm` of a real plan, in order,
  and a failed step stops the plan, as the executor of the program does. It cannot run Compose:
  the purge tests use the path by the project label (`has_files` false), and the Compose path
  (`down --volumes`) is not modelled.
- The checks P1 to P3 and the count are functions of the model, not of the program. The model of
  the count is the rule of K10 Section 7; the real `count` stays untested (F5).
- One machine, one engine, no concurrent writer. A different program acts only at the moments that
  a test chooses. The Hub, the daemon, the CLI, MCP and the client do not run in these tests.

What this review does not prove:

- No Docker ran. D1 to D7 are not tried (T5).
- No production code has P1, P2 or P3. The model shows that the proposed rules refuse the cases of
  Section 7. It does not show that a future implementation follows them.
- F8, F9 and F10 come from code reading and have no test.
- The machine owner and the storage owner have not read this record.
- HT-401 stays open: the purge and the count on a real disposable machine through the Hub, the CLI,
  MCP and Nightly.
