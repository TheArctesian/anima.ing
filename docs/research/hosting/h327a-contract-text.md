# Record: the contract text of step H327 a (storage places)

| Item | Value |
| --- | --- |
| Document | The list of the contract text that step H327 a of [hosting-storage-places.md](../../proposals/hosting-storage-places.md) (HOST-074) writes, and of each place where it differs from the design. It adds no requirement (PLN-010). |
| Version | 1 |
| Date | 2026-12-20 |
| Status | Text written. It is proposed by R-NEW-runtipidesigns (H327 a), not accepted. Next: a read by a reviewer separate from its writer, then a ruling (CON-001). Nothing is built. |
| Written at | Branch `hosted/runtipi-storage-contract`, from `origin/dev` at `5bfc82d17` |
| Decisions | OD-HOST-129 C, OD-HOST-130 B, OD-HOST-131 A, OD-HOST-132 B and OD-HOST-133 B of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md), as R-NEW-runtipidesigns decides them (branch `hosted/runtipi-decisions`) |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. The changes, by contract and section

Each change in a contract has the mark "proposed by R-NEW-runtipidesigns (H327 a)". K10 gets no version
number: the branch `hosted/runtipi-apply` proposes version 0.13, so the text says "the next version".

| Contract | Section | Change | Design |
| --- | --- | --- | --- |
| K10 [work-route.md](../../../contracts/work-route.md) | Head | One status paragraph: proposed, not accepted; the sections that change; what does not change | 10.8 |
| K10 | 4 | The claim member `storagePlaces`: names, states and bytes; `owner` of the media place; the check of the hub | 4.4, 10.1 |
| K10 | 5 | The causes `place_missing`, `place_changed` and `limit_count`; after `preparing` each is `failed` | 10.7 |
| K10 | 6.4.2 | Two rows of the table; the rules 1 to 11 of a place; the media place (OD-HOST-130 B, OD-HOST-132 B, OD-HOST-133 B); what this does not protect | 4.1 to 4.3, 10.2 |
| K10 | 6.4.4 | The final form of a volume in a place and of the volume in the media place; no `x-disposable`, no `--yes` | 5.4 step 4, 10.3 |
| K10 | 6.4.5 | Copies in folders of generations (OD-HOST-129 C); `storage.json`; the folders in a place; the layout of the media place | 6.1, 8.1, 10.4 |
| K10 | 6.4.6 | The item member `storage`; the first places; the order with `up --no-start`; the check of the places; the check of the disk and the count; the kind `media`; the one rename of `copies.json` | 5.3, 5.4, 8.1, 10.5 |
| K10 | 6.4.8 | `application_remove` with `volumes` true deletes `<place>/<application>`; a `missing` place refuses it | 9, 10.6 |
| K10 | 6.4.9 | `application_back` with `data` true reads the generation that `copies.json` names | None (Section 2, difference 18) |
| K10 | 6.4.15 | `storage` in `application_admission` and `catalogue_override_apply` | 5.2 |
| K10 | 7 | `place:<name>` in the output of a failed apply (R-819); the rule codes `storage_volume` and `media_target` | 4.5, 10.7 |
| [catalogue-overrides.md](../../../contracts/catalogue-overrides.md) | Head | Version 1 stays in force; version 2 is proposed | 11 |
| catalogue-overrides.md | Version 2 | The slot kind `VOLUME_PLACE`; the recipes that it admits; the proof of a volume in a place; the plan digest and the device revision; admission and apply; who can choose; what stays refused | 5.2, 11 |
| K1 [h327-k1.graphql](../../../contracts/proposed/h327-k1.graphql) | New file | `HostingStoragePlace`, `hostingStoragePlaces`, `applicationVolumePlaces`, `VOLUME_PLACE`, `volumePlace`, the slot members `volume` and `media`, the value of a place, `mediaOwner` of a plan, two admission reasons, two outcomes | 11 |
| [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) | Row H327 | "Step a written (2026-12-20); waits for its review" | 15 |

The K1 text is in `contracts/proposed/`, not in `schema.graphql`: a K1 change needs its code in the same
commit. It composes with `schema.graphql`; graphql-js 17.0.2 builds the extended schema with no error. Tasks
H327 d and H327 e move it with their code.

## 2. Where the text differs from the design, and why

| No. | Where | Difference | Reason |
| --- | --- | --- | --- |
| 1 | K10 head | A status paragraph, and no version number | The task asks for "the next version": 0.13 is proposed on a different branch |
| 2 | K10 4 | The hub checks the member, and reads a member that breaks a rule as absent | Each claim member has a check (the adopted list). Read as absent, it gives no place and stops no other item |
| 3 | K10 4 | `owner.user` and `owner.group` are 1 to 2^31 − 1 | The design gives no range. K1 gives them as `Int` |
| 4 | K10 6.4.2 | The rules are a numbered list, 1 to 11, as Section 4.3 of the design | Section 10.2 has one long sentence. Section 6.4.6 cites "rules 1 to 8" |
| 5 | K10 6.4.2 | Without `--media-owner`, the writer takes the owner of `data` when it exists; else it refuses | The design takes the owner of the named folder. Rule 4 gives that folder to the user of the program, which is root on a system engine (rule 9), so that default is always refused |
| 6 | K10 6.4.2 | The writer refuses 0 as the user or the group of the media owner | The design says "the identifier 0". A group 0 gives the group root the write right on the library |
| 7 | K10 6.4.2 | `0750` permits no other entry in the access list; the program reads the options of the mount at each read of the settings | The design does not say how rule 6 and the access list apply to the exception |
| 8 | K10 6.4.2 | The detail of a container gives the real path; K1 `ContainerMount.source` does not change | The design (4.5, 11) says that the machine reports `place:<name>/…`. The hub reads the detail itself with `docker inspect` (HOST-017, `crates/hub/src/work/containers/detail.rs`), so no program of the machine can change it |
| 9 | K10 6.4.4 | The text is a paragraph after step 6, not a sentence in step 5 | The branch `hosted/runtipi-apply` changes the last line of step 5. The content is the same |
| 10 | K10 6.4.5 | The record of the places is `storage.json`, beside `files/` | The design says "the records" and names no file. `files/` goes at each removal, and the record must stay after a removal with `volumes` false (design Section 9) |
| 11 | K10 6.4.5, 6.4.6 | Generations for each application, not only for an application with a place; a folder of a generation that `copies.json` does not name is deleted before the next copy | Task H61 is not built, and one layout is simpler. A stop of the machine between the rename and the deletion leaves old folders |
| 12 | K10 6.4.6 | The order with `up --no-start` holds only when the member or `storage.json` names a place | The design says that "the order of an apply becomes" this. An apply with no place has nothing to check, and the accepted order stays |
| 13 | K10 6.4.6 | A recorded volume that a new version drops keeps its folders until a removal with `volumes` true | The design's rule ("each recorded volume its recorded place") would refuse each such update |
| 14 | K10 6.4.6 | The disk check is for each file system: free bytes minus the bytes to copy there | The design gives the rule for the file system of the place only |
| 15 | K10 6.4.6 | `storage` has at most 64 members | The limit of volumes of a file (Section 6.4.4) |
| 16 | K10 6.4.6 | After a failed check at an update, the program starts no version | The design does not say. The old version would write to a place that failed its check |
| 17 | K10 6.4.8 | A kept folder on a different file system is named in the log of the machine | The design says "in the result". `result` holds fixed codes and numbers only (Section 7) |
| 18 | K10 6.4.9 | A new point for `application_back` with `data` true | The design does not name it. The way back copies into a placed volume, so it must read the generation and check the places |
| 19 | K10 7 | `storage_volume` and `media_target` are added to the list of rule codes | The design names them in 10.5 only |
| 20 | Overrides 2 | `version` 2 in the canonical JSON only for a plan with a `VOLUME_PLACE` change | The digest of each other plan stays as in version 1 |
| 21 | Overrides 2 | The device revision also binds the `owner` of the media place | The owner fills `PUID` and `PGID`, which the approved environment hash binds. A later owner would otherwise get a library that the person did not review for it |
| 22 | Overrides 2 | Each top-level volume needs a slot and a value that is not `default`; a recipe with more than 16 volumes is not admitted | The design says that version 2 admits "a recipe whose volumes each have a place". `default` is a volume on the disk of the engine (OD-HOST-104), and a plan changes at most 16 slots |
| 23 | Overrides 2 | No recipe with a `VOLUME_PLACE` slot is enabled before the Docker facts D1, D3 and D4 of the design pass on a real engine | The proof rests on them, and the design lists them as tests only |
| 24 | K1 | Root fields `hostingStoragePlaces` (with `readAt`) and `applicationVolumePlaces`; `mediaOwner` of a plan; `freeBytes` of a value; two admission reasons and two outcomes | K1 has no read of the hosting of a machine and no read of an application. A refusal of the probe needs a fixed reason |

## 3. What this step does not change

- HOST-054 (R-658) and Section 13.4 of [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md):
  OD-HOST-129 C changes the place of each copy and adds the kind `media`. The requirement text changes with the
  ruling of this text.
- K8: nothing. Its report of containers holds numbers and identifiers only (R-820), no mount.
- K2: no migration. Version 2 of the overrides says what K2 records.
- The recipe format (`place`, `media` and `anima.mediaOwner` of `entry.json`): task H328.
- The design. Its Section 10 is the source of this text; Section 2 gives the differences.

## 4. Points for the reviewer

1. Difference 8: the hub can learn which folder is a place from the detail of a container. Is that acceptable, or does
   HOST-017 need a change?
2. A media place on NFS with `root_squash` (OD-HOST-132 B): the named folder belongs to root with `0700`
   (rule 4). Root of the machine is then mapped to an unprivileged user on the server, so the program and the
   engine may not enter it. This is not tried.
3. The branch `hosted/runtipi-apply` (version 0.13) also changes Sections 6.4.6 and 7. Its cancel point is
   before `up`, and the check of the places is after `up --no-start`, so the meanings agree. The texts need a
   careful merge.
4. R-NEW-runtipidesigns is on the branch `hosted/runtipi-decisions`. When that branch merges first, this
   branch must use the number that it gets, as `1aaa74c96` did for R-918.
5. The word "media" has two meanings: the kind of copy `media` (OD-HOST-129 C) and the media place
   (`{ "media": "all" }`).
