# Record: the contract text of step H327 a (storage places)

| Item | Value |
| --- | --- |
| Document | The list of the contract text that step H327 a of [hosting-storage-places.md](../../proposals/hosting-storage-places.md) (HOST-074) writes, and of each place where it differs from the design. It adds no requirement (PLN-010). |
| Version | 2 (version 1: the text as written; version 2: the answers to its review) |
| Date | 2026-12-20 |
| Status | Text written and changed after the read of a separate reviewer ([h327a-contract-review.md](h327a-contract-review.md), verdict: ready for the ruling after the listed changes). It is proposed by R-NEW-runtipidesigns (H327 a), not accepted. Next: the ruling (CON-001). Nothing is built. |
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
| K10 | 6.4.8 | `application_remove` with `volumes` true checks each place first, then deletes `<place>/<application>` with the walk of a place; a `missing` place refuses it | 9, 10.6 |
| K10 | 6.4.9 | `application_back` with `data` true reads the generation that `copies.json` names | None (Section 2, difference 18) |
| K10 | 6.4.15 | `storage` in `application_admission` and `catalogue_override_apply` | 5.2 |
| K10 | 7 | `place:<name>` in the output of a failed apply (R-819); the rule codes `storage_volume` and `media_target`; `removed.keptFolders` | 4.5, 10.7 |
| [catalogue-overrides.md](../../../contracts/catalogue-overrides.md) | Head | Version 1 stays in force; version 2 is proposed | 11 |
| catalogue-overrides.md | Version 2 | The slot kind `VOLUME_PLACE`; the recipes that it admits; the proof of a volume in a place; the plan digest and the device revision; admission and apply; who can choose; what stays refused | 5.2, 11 |
| K1 [h327-k1.graphql](../../../contracts/proposed/h327-k1.graphql) | New file | `HostingStoragePlace`, `hostingStoragePlaces`, `applicationVolumePlaces`, `VOLUME_PLACE`, `volumePlace`, the slot members `volume` and `media`, the value of a place, `mediaOwner` of a plan, two admission reasons, two outcomes, `RemovedParts.keptFolders` | 11 |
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
| 8 | K10 6.4.2 | The detail of a container gives as the source of a mount the folder `_data` of the volume in the engine for a volume in a storage place, and the real path of `data` for the media place; K1 `ContainerMount.source` does not change. A login of the hub that can use Docker can read each `device` | The design (4.5, 11) says that the machine reports `place:<name>/…`. The hub reads the detail itself with `docker container inspect` over its SSH login (HOST-017, `crates/hub/src/work/containers/detail.rs`), so no program of the machine can change it. The design takes this correction at its next version (review C11) |
| 9 | K10 6.4.4 | The text is a paragraph after step 6, not a sentence in step 5 | The branch `hosted/runtipi-apply` changes the last line of step 5. The content is the same |
| 10 | K10 6.4.5 | The record of the places is `storage.json`, beside `files/` | The design says "the records" and names no file. `files/` goes at each removal, and the record must stay after a removal with `volumes` false (design Section 9) |
| 11 | K10 6.4.5, 6.4.6 | Generations for each application, not only for an application with a place; a folder of a generation that `copies.json` does not name is deleted before the next copy. The kept version stays in `files/`; `copies.json` names the SHA-256 of the three kept files, which go in with `.next` files after the one rename | Task H61 is not built, and one layout is simpler. A stop of the machine between the rename and the deletion leaves old folders. The built program keeps the kept version in `files/` (review C2) |
| 12 | K10 6.4.6 | The order with `up --no-start` holds only when the member or `storage.json` names a place | The design says that "the order of an apply becomes" this. An apply with no place has nothing to check, and the accepted order stays |
| 13 | K10 6.4.6 | A recorded volume that a new version drops keeps its folders until a removal with `volumes` true | The design's rule ("each recorded volume its recorded place") would refuse each such update |
| 14 | K10 6.4.6 | The disk check is for each file system: free bytes minus the bytes to copy there | The design gives the rule for the file system of the place only |
| 15 | K10 6.4.6 | `storage` has at most 64 members | The limit of volumes of a file (Section 6.4.4) |
| 16 | K10 6.4.6 | After a failed check at an update, the program starts no version | The design does not say. The old version would write to a place that failed its check |
| 17 | K10 6.4.8 | The log of the machine names each folder that the walk keeps; the result counts them in `removed.keptFolders`, and `storage.json` keeps them | The design says "in the result". `result` holds fixed codes and numbers only (Section 7), so it gives a count (review C3) |
| 18 | K10 6.4.9 | A new point for `application_back` with `data` true | The design does not name it. The way back copies into a placed volume, so it must read the generation and check the places |
| 19 | K10 7 | `storage_volume` and `media_target` are added to the list of rule codes | The design names them in 10.5 only |
| 20 | Overrides 2 | `version` 2 in the canonical JSON only for a plan with a `VOLUME_PLACE` change | The digest of each other plan stays as in version 1 |
| 21 | Overrides 2 | The device revision also binds the `owner` of the media place | The owner fills `PUID` and `PGID`, which the approved environment hash binds. A later owner would otherwise get a library that the person did not review for it |
| 22 | Overrides 2 | Each top-level volume needs a slot and a value that is not `default`; a recipe with more than 16 volumes is not admitted | The design says that version 2 admits "a recipe whose volumes each have a place". `default` is a volume on the disk of the engine (OD-HOST-104), and a plan changes at most 16 slots |
| 23 | Overrides 2, K10 6.4.4 | No recipe with a `VOLUME_PLACE` slot is enabled, and the program refuses an item with a place, before the Docker facts D1, D3, D4 and D5 of the design pass on a real engine | The proof and the protection of a boot rest on them, and the design lists them as tests only (review C6) |
| 24 | K1 | Root fields `hostingStoragePlaces` (with `readAt`) and `applicationVolumePlaces`; `mediaOwner` of a plan; `freeBytes` of a value; two admission reasons and two outcomes; `RemovedParts.keptFolders` | K1 has no read of the hosting of a machine and no read of an application. A refusal of the probe needs a fixed reason |
| 25 | K10 6.4.2 | A storage place only on `ext4`, `xfs`, `btrfs` or `zfs`; the mount found by its mount identifier; the identity is the UUID (`XFS_IOC_FSGEOMETRY`, `BTRFS_IOC_FS_INFO`, or the superblock of `ext4`), the dataset with its `guid`, or the source, never `f_fsid` | The design names no list of types and permits `f_fsid` (review C4) |
| 26 | K10 6.4.2 | A media place on NFS only with `no_root_squash`, on SMB only with the POSIX extensions, and only after test D6 | The design permits network file systems with no condition (OD-HOST-132 B); rules 4 and 6 cannot hold otherwise (review C5) |
| 27 | K10 6.4.5, 6.4.6, 6.4.8 | One walk of a place, limited by the mount identifier, for each deletion and the count | The design limits the walk by "a different file system" (review C3) |
| 28 | K10 6.4.6 | The life of a first apply: `storage.json` with the state `first` before the first folder, `done` before the start, and the clean of a first apply that failed | The design does not say (review C8) |
| 29 | K10 6.4.6 | The start after `up --no-start` is the Compose command `start` | The design does not name the command (review C13) |
| 30 | K10 6.4.2 | A pool of FUSE (for example `fuse.mergerfs`) is not a media place, and no FUSE type is a storage place | The design permits FUSE with fixed inodes. Rule 11 needs a Unix owner and mode and fixed inodes, and no test tries a FUSE pool. With difference 26 this narrows OD-HOST-132 B, and the operator must know both narrowings at the ruling (review N6). A FUSE pool as the media place needs a test like D6 and its own change |

## 3. What this step does not change

- HOST-054 (R-658) and Section 13.4 of [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md):
  OD-HOST-129 C changes the place of each copy and adds the kind `media`. The requirement text changes with the
  ruling of this text.
- K8: nothing. Its report of containers holds numbers and identifiers only (R-820), no mount.
- K2: no migration. Version 2 of the overrides says what K2 records.
- The recipe format (`place`, `media` and `anima.mediaOwner` of `entry.json`): task H328.
- The design. Its Section 10 is the source of this text; Section 2 gives the differences.

## 4. Points for the reviewer

The reviewer answered each point in Section 6.5 of [h327a-contract-review.md](h327a-contract-review.md).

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

## Answers to the review

One answer for each finding of [h327a-contract-review.md](h327a-contract-review.md). Each change is in the text with
the mark "proposed by R-NEW-runtipidesigns (H327 a)".

| Finding | Taken? | Answer |
| --- | --- | --- |
| C1 (blocker) | Yes | K10 6.4.5: the recorded folders are `<place>/<application>`, `volumes/`, `copies/` and each `volumes/<volume>`. The first apply makes all four kinds (6.4.6; version 2, step 3). A folder of a generation is not recorded. The deletion of the copy deletes the folders of each generation and never `<place>/<application>/copies/` itself, which only a removal with `volumes` true deletes. Thus an apply with `keep` 0 and a way back with data leave `copies/`, and the check after `up --no-start` passes |
| C2 | Yes, as the coordinator directed | The kept version stays in `files/kept-*`, where the built program keeps it (E1); the `files/` sentence of K10 does not change. `copies.json` names the SHA-256 of the three kept files, so a copy belongs to the kept version only when they agree (else `nothing_kept`). The commit: new generation; `.next` kept files and a new `copies.json`; one rename of `copies.json`; then the renames of the `.next` files; an item finishes a commit that a stop cut. An existing installation (no `copies.json`) reads its kept version in `files/` as before. A removal with `volumes` false deletes `files/`, and with it the kept environment file (K10 6.4.8). Difference 11 has the change |
| C3 | Yes | K10 6.4.5 "The walk of a place": the limit is the mount identifier (`statx` with `STATX_MNT_ID`) of `<place>/<application>`, so it does not enter a bind mount of the same file system and it enters a subvolume of Btrfs. The walk is for each deletion in a place (removal, generations, the clean of a first apply) and for the count. It deletes a recorded folder only with its recorded inode. The removal checks each place and inode before it stops a container; a different inode gives `place_missing` and no change. A kept folder stays in `storage.json`, and the result counts it in `removed.keptFolders` (K10 7, K1 `RemovedParts.keptFolders`) |
| C4 | Yes | K10 6.4.2 rule 11: a storage place only on `ext4`, `xfs`, `btrfs` or `zfs`, with a named sentence; FAT and exFAT are refused (no owner, new inodes at each mount). The mount is found by the mount identifier of the opened folder. The record is the mount point, the type, the field `root` and the identity: the UUID from the superblock (`ext4`, `xfs`, `btrfs`), the dataset (`zfs`), or the source (a network media place). No `f_fsid`, because XFS gives it from the device number. Rule 9 asks for Linux 5.8 or later. "Not FUSE without fixed inodes" is gone. Section 4: `network` is true for `nfs`, `nfs4`, `cifs` and `smb3` only |
| C5 | Yes | K10 6.4.2, the media place: NFS only when the export maps the identifier 0 to 0 (`no_root_squash`), SMB only with the Unix or POSIX extensions. Each other case is refused with a named sentence. The writer reads the owner and the mode of `data` again after it sets them. "What this does not protect" says that with `no_root_squash` the root of each client has the rights of root on the export. Test D6 (both cases of each) gates the network media place. A NAS with `root_squash` needs a different owner rule and a decision of the operator; this text does not add it |
| C6 | Yes | The gate is D1, D3, D4 and D5, in version 2 and in K10 6.4.4; the program refuses an item with a place with `not_at_machine` until they pass. K10 6.4.4: "The program gives each command of Compose `/dev/null` as stdin." Version 2 adds to D3 that `_data` is unmounted before its removal, to D4 the question that is not answered with that stdin and the two records of the options, and to D5 the restart of the engine and the disk that comes later. The tests run again for each new major version of the engine, because `o: bind` is not in the documentation of Docker |
| C7 | Yes | Version 2: `deviceRevision` stays as in version 1. The canonical JSON of version 2 adds `storagePlaces` (a list of `{ "name", "state" }` in ASCII order of `name`) and `mediaOwner` (`{ "user", "group" }` or `null`). Preview, prepare and the approval read the newest claim of the last 30 seconds; with none, a place is refused and the approval is stale. The optional count of each set of a name is not taken: the text says that the digest does not see a name that is set again for a different folder, and that the probe and the worker check the place at the machine |
| C8 | Yes | K10 6.4.6 "The first apply": a first apply is an item with places for an application with no `storage.json`. `storage.json` is written with the state `first` before the first folder, each inode directly after its folder, and the state `done` directly before the start. A first apply that fails or stops before `done` is cleaned: the containers, the volumes in places that the program wrote, the folders (with the walk) and then `storage.json`; an item that finds the state `first` cleans first. After `done`, a failure keeps all. An apply after a removal with `volumes` false is a later apply and uses the kept folders. Version 2 says that this clean is the clean of "confirmed attempt-owned resources" |
| C9 | Yes | K10 6.4.6: each later `application_apply` carries the recorded place of each top-level volume of its file, and no other key. The kind is the kind of the recipe of that version; the program uses it and records it again. A dropped volume keeps its folders and its record until a removal with `volumes` true |
| C10 | Yes, on this branch | The five clashes with the current text of `hosted/runtipi-apply` and the fit (K10 6.4.6, "With the cancel of an `application_apply`"): (1) `starting` and the point of the cancel: the point is the first step that changes the project, the stop or `up --no-start`, which the current 0.13 text also says ("the first step that changes the project"); `starting` comes after the check of the disk and the count, and the check of the places after `up --no-start` is a check after the point that ends the item `failed`; (2) a cancel during the count ends the count as it ends the pull; (3) "No change" also holds for `storage.json` and the folders in each place; (4) the `files/` sentence: this text no longer changes it (C2), so the line that adds `subnets.json` stands alone; (5) step codes: `pull_and_start` holds the pull, the disk check and the count, and `start` holds each step from `starting`, as 0.13 writes `start` at the stop. A first apply with places is a `catalogue_override_apply`, which has no cancel. The branch that merges second writes one merged text, and a reviewer reads it |
| C11 | Yes, in K10 | K10 6.4.2 "What this does not protect": the detail gives the folder `_data` of the volume for a volume in a storage place and the real path of `data` for the media place, and a login of the hub that can use Docker can read each `device`; the K1 comment of `ContainerMount.source` says the same. K10 7: a path is replaced only as a whole part of the text, the longest first, so `/mnt/hdd` does not change `/mnt/hdd2`. The design (Sections 4.5 and 12) is not changed in this step, which changes no design (Section 3); its next version takes the correction |
| C12 | Yes | Version 2: the probe refuses with `storage_place_missing` or `storage_folder_exists`; the worker reports `place_missing` as `storage_place_missing` and `name_taken` of a place as `storage_name_taken`. The hub maps each to the K1 value of the same name in capital letters. The K1 descriptions name the codes |
| C13 | Yes, apart from item 11 | 1: the program applies the rules again for each answer about the places, so a lost disk is `missing` at the next claim. 2: `up --no-start --remove-orphans --pull never --no-build`, then the Compose command `start`. 3: the way back does the check directly after `up --no-start`, before the copy back. 4: the 300 seconds are for all the volumes of the item. 5: `/sys/fs/selinux/enforce`. 6: `mkdirat`, `fchmod` to `0700`, `O_NOFOLLOW` and the inode of the opened folder (K10 6.4.5, version 2 step 3). 7: the writer refuses a change of `--media-owner` while a record names the media place. 8: at most 16 changed slots in all. 9: version 2 quotes the four sentences of version 1 that it changes. 10: K10 6.4.6 says the two meanings of "media". 11 is not taken: how the program learns the kind of a volume that is not in a place is a gap of version 0.6 (`cache`), and it belongs to the contract text of task H61. A volume in a place carries its kind in `storage` |
| C14 | Yes | K10 6.4.2 "What this does not protect": the copy of the image into an empty volume of the same name during `up --no-start`, before the check (only a holder of the Docker right can make such a volume, for example an adopted project with the socket, R-232); and a boot with the disk not mounted: Anima does not start the container when the disk comes later, the person starts the application, and D5 records what the engine does |

### Answers to the re-read (Section 9 of the review)

| Point | Taken? | Answer |
| --- | --- | --- |
| N1 | Yes | Version 2, "Admission and apply": "K2 records the places with the receipt. The canonical JSON of the plan binds their names and states (above)." No text now puts the places in `deviceRevision` |
| N2 (important) | Yes | K10 6.4.8: the hub keeps an application with places bound to the machine, with its places, after a removal with `volumes` false, a removal with `volumes` true whose `removed.keptFolders` is above 0, and a `catalogue_override_apply` with places that fails. K1 `queueApplicationRemove` with `volumes` true stays permitted for it. The administrator mounts the disk again (or removes the mount below `<place>/<application>`) and asks that removal; when it keeps no folder, `storage.json` goes, the hub drops the places, and the writer accepts `--not-storage-place`. Version 2 repeats this for a failed override apply |
| C8, residue | Yes | K10 6.4.6: the program cleans each record with the state `first` when it starts, before it answers the daemon, when no item runs; an item that finds one also cleans it first |
| C10, residue | Yes | K10 6.4.6: `starting` comes after the check of the disk and the count and, on Anima OS, after the admission of the maintenance lock, as version 0.13 says; the merged text keeps both conditions. This text matches the local branch `hosted/runtipi-apply` at `d0f2d994a`, not the head of PR #125 (`86510a052`). PR #125 carries `d0f2d994a` when it is pushed. The branch that merges second uses the pushed text of the other branch |
| C11, residue | Yes | (a) Difference 8 now says what K10 says. (b) K10 7: the character before a path is also checked (not a letter, a digit, `-`, `_`, `.` or `/`), so `/mnt/hdd` does not change `/srv/mnt/hdd`. (c) The design takes the correction at its next version |
| C5, residue | Yes | K10 6.4.2: the writer also gives the sentence of its type when an open or a set in a network media place is refused with `EACCES` or `EPERM`, also when `data` exists |
| C6, residue | Yes | K10 6.4.4: the program refuses with `not_at_machine` an item that names a place on an engine whose major version is not in the list that passed D1, D3, D4 and D5 |
| C12, residue | Yes | "these three codes" |
| N3 | Yes, to verify in H327 c | K10 6.4.2: `XFS_IOC_FSGEOMETRY` for `xfs` and `BTRFS_IOC_FS_INFO` for `btrfs` on the opened folder; for `ext4`, the superblock of the device of the field `major:minor` (not the source field, which can be `/dev/root`); for `zfs`, the dataset and its property `guid`. The program reads the identity again at each item that names the place and when the mount identifier changes; between items the claim can use the last read. Task H327 c verifies each read |
| N4 | Yes | K10 6.4.5: in `copies/` of the folder of the application, the walk uses the mount identifier of that folder |
| N5 | Yes | K10 6.4.5: a `copies.json` of version 0.6 names no generation and no SHA-256, so its copy is not of the kept version (`nothing_kept` for `data` true), and the next copy deletes it and its folders, as the next copy of 0.6 does. Of H189 and H327 a, the text that is ruled second holds both changes of the copy step in one text; row H189 of the plan says so |
| N6 | Yes, as a named narrowing | K10 6.4.2 rule 11 says that a pool of FUSE, for example `fuse.mergerfs`, is not a media place in this version. Difference 30 names it beside difference 26, so the operator knows both narrowings of OD-HOST-132 B at the ruling. A FUSE pool needs a test like D6 and its own change |
| N7 | Yes | K10 6.4.2 rule 9: `statx` of the opened place sets `STATX_MNT_ID` in `stx_mask`; Linux 5.8 stays as a note |
| C13 item 11 | Owner named | Row H189 of the plan now names the gap: how the program learns the kind (`cache`, and `media` of OD-HOST-129 C) of a volume that is not in a storage place |
