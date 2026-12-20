# Record: review of the contract text of step H327 a (storage places and the media place)

| Item | Value |
| --- | --- |
| Document | The read of the proposed contract text of step H327 a of [hosting-storage-places.md](../../proposals/hosting-storage-places.md) (task H327, HOST-074) by a reviewer separate from its writer, as CON-001, item 5 of R-918 and item 7 of R-NEW-runtipidesigns ask for before the operator rules on a change of K10. It adds no requirement (PLN-010). |
| Version | 3 (version 1: the review at `f97952dbf`; version 2: the re-read after `6971e6bab`, Section 9; version 3: the confirmation after `541bfbba4`, Section 10; version 4: the confirmation after `d73f0e92a`, Section 11) |
| Date | 2026-12-20 |
| Status | Review done (verdict of version 1: Section 8). Re-read of the answers done (Section 9.4). Confirmations done; final verdict: Section 11.3. The reviewer changed no contract and approved nothing. |
| Reviewed at | Branch `hosted/runtipi-storage-contract` at `f97952dbf`, compared with `origin/dev` (`git diff origin/dev...HEAD`); re-read at `6971e6bab` (`git diff 82c8204f1..6971e6bab`); confirmed at `541bfbba4` (`git diff eb18c6ed7..541bfbba4`) and `d73f0e92a` (`git diff c28bd041b..d73f0e92a`) |
| Scope | The K10 text marked "proposed by R-NEW-runtipidesigns (H327 a)" in [work-route.md](../../../contracts/work-route.md), version 2 of [catalogue-overrides.md](../../../contracts/catalogue-overrides.md), [h327-k1.graphql](../../../contracts/proposed/h327-k1.graphql), and the account of the writer [h327a-contract-text.md](h327a-contract-text.md). Also the text of K10 version 0.13 on the branch `hosted/runtipi-apply` (PR #125). No Docker command was run. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Result in short

- **The main line holds.** The hub names a place, never a path. The program makes each path from its settings, the
  UUID and the name of the volume. The proof of a volume in a place is sound against a hostile container of a
  different application: such a container sees only the root of its own mount, and no program of Anima follows a
  link in a place. The proof is also sound against a volume of the same name that was there before, because the
  program reads the definition of the volume after `up --no-start` and before a start. Each Docker fact that the
  proof uses agrees with the source of Docker and Compose (Section 3).
- **One point breaks the normal path (C1, blocker).** The check after `up --no-start` asks for
  `<place>/<application>/copies/`, but the text deletes that folder with each deletion of the copy, and the program
  "never makes a recorded folder again". After an apply with `keep` 0, or after a way back with data, each later apply
  of the application ends `place_missing`, and nothing can repair it.
- **Nine points are not exact enough, or contradict K10, the built program or PR #125** (C2 to C10): where the kept
  version is, the limit of a walk in a place, the identity of a mount and of an inode, the media place on a network
  file system, the Docker facts that gate the enablement, the device revision of the plan, the life of a first apply,
  the places that an update carries, and the cancel of version 0.13.
- **Four points are minor** (C11 to C14).

## 2. What was read

- The change: `git diff origin/dev...HEAD` (5 files).
- K10 [work-route.md](../../../contracts/work-route.md) at that commit: Sections 4, 5, 6.4.1 to 6.4.9, 6.4.12, 6.4.15
  and 7 (the amendment R-819 and the end of a container item).
- [catalogue-overrides.md](../../../contracts/catalogue-overrides.md): version 1 and version 2.
- K1 [schema.graphql](../../../contracts/schema.graphql): `ContainerMount`, `CatalogueOverrideSlot`,
  `CatalogueOverrideValueInput`, `CatalogueOverrideAdmissionReason`, `CatalogueOverrideOutcome`.
- The design, all sections, and its review [h326-design-review.md](h326-design-review.md) (findings F1 to F15).
- R-NEW-runtipidesigns on `origin/hosted/runtipi-decisions` (`docs/rulings.md`).
- K10 version 0.13 on `origin/hosted/runtipi-apply` (`git diff 72416523e origin/hosted/runtipi-apply -- contracts/work-route.md`).
- Code, for the facts of the built system only: `crates/anima-applications/src/plan.rs` (`Folders::kept`),
  `crates/hub/src/work/hosting/catalogue_overrides/plan.rs` (the plan digest),
  `crates/hub/src/work/hosting/catalogue_overrides/view.rs` (the fixed reasons), and
  `crates/hub/src/work/containers/detail.rs` (the detail of a container).
- The Docker, Compose and Linux sources at the URLs of Section 3.

## 3. Facts that the findings use

| No. | Fact | Source |
| --- | --- | --- |
| Y1 | When an existing volume has a Compose configuration hash that is not that of the file, Compose asks "Recreate (data will be lost)?" with the default no. When the answer is no, Compose keeps the existing volume, plans nothing for it and returns no error. `x-disposable: true` recreates with no question | `reconcileVolumes` in [reconcile.go](https://github.com/docker/compose/blob/main/pkg/compose/reconcile.go) |
| Y2 | When stdin is not a terminal, Compose uses the prompt `Pipe`: it reads one line from stdin and does not use the default. Thus the answer depends on what the program gives Compose as stdin, not only on `--yes` | `Pipe.Confirm` in [prompt.go](https://github.com/docker/compose/blob/main/cmd/prompt/prompt.go); the default prompt in [compose.go](https://github.com/docker/compose/blob/main/pkg/compose/compose.go) |
| Y3 | A volume of the file that exists and that Compose did not make gets only a warning ("already exists but was not created by Docker Compose"), and Compose uses it. A bind with `create_host_path` false goes to the `Mounts` API of the engine, not to `Binds` | `warnUnmanagedVolumes`, `bindRequiresMountAPI` and `bindStringForMount` in [create.go](https://github.com/docker/compose/blob/main/pkg/compose/create.go) |
| Y4 | The local driver gives `device`, `type` and `o` to mount(2) unchanged. It makes no folder for `device` and resolves no path. `Mount` returns the folder `_data` below the root of the engine, and this is the source of the mount that a container reports. `Remove` refuses a volume with active mounts, unmounts `_data`, and removes `_data` with `os.RemoveAll` | `mount` and `needsMount` in [local_unix.go](https://github.com/moby/moby/blob/master/daemon/volume/local/local_unix.go); `Mount`, `Path` and `Remove` in [local.go](https://github.com/moby/moby/blob/master/daemon/volume/local/local.go) |
| Y5 | The options that `docker volume inspect` gives come from the metadata of the volume store, written at the create. The mount uses the copy of the driver (`opts.json`). They are two records of the same request | `create` and `getVolume` in [store.go](https://github.com/moby/moby/blob/master/daemon/volume/service/store.go); `volumeOptsFile` in [local.go](https://github.com/moby/moby/blob/master/daemon/volume/local/local.go) |
| Y6 | At each start of a container, `Setup` of a mount returns before it makes the source folder when `SkipMountpointCreation` is set. Else it makes a missing bind source with `MkdirAllAndChown` | `Setup` and `SkipMountpointCreation` in [mounts.go](https://github.com/moby/moby/blob/master/daemon/volume/mounts/mounts.go) |
| Y7 | The documentation says that the local driver "accepts options similar to the Linux `mount` command". Its examples are tmpfs, btrfs and NFS. It has no example with `o=bind` | [docker volume create](https://docs.docker.com/reference/cli/docker/volume/create/) |
| Y8 | XFS gives `f_fsid` from the device number: `huge_encode_dev(mp->m_ddev_targp->bt_dev)` | `xfs_fs_statfs` in [xfs_super.c](https://github.com/torvalds/linux/blob/master/fs/xfs/xfs_super.c) |
| Y9 | FAT gives the inode number with `iunique()` when it reads the inode. The number is not on the disk, so it does not stay across a mount. FAT and exFAT have no owner and no mode of a file on the disk | `fat_build_inode` in [fs/fat/inode.c](https://github.com/torvalds/linux/blob/master/fs/fat/inode.c) |
| Y10 | `root_squash`, the default of an NFS export, maps the requests of the identifier 0 to the anonymous identifier | [exports(5)](https://man7.org/linux/man-pages/man5/exports.5.html) |
| Y11 | With no Unix or POSIX extensions, CIFS gives each file the owner and the mode of the mount options `uid`, `gid`, `file_mode` and `dir_mode` | [mount.cifs(8)](https://man7.org/linux/man-pages/man8/mount.cifs.8.html) |
| Y12 | `statx` with `STATX_MNT_ID` gives the identifier of the mount of an open file (Linux 5.8 and later), the same number as the first field of `/proc/self/mountinfo` | [statx(2)](https://man7.org/linux/man-pages/man2/statx.2.html) |
| E1 | The built applications program keeps the kept version in `files/`: `kept-compose-as-it-came.yaml`, `kept-environment-of-the-application`, `kept-digests.json` | `Folders::kept` in [plan.rs](../../../crates/anima-applications/src/plan.rs) |
| E2 | The built hub writes `deviceRevision` in the plan digest as the time `updated_at` of the row of the device | `crates/hub/src/work/hosting/catalogue_overrides/plan.rs`, the plan (`device_revision: device.updated_at`) and the canonical JSON |
| E3 | The built hub maps fixed reason texts of the machine (`project_exists`, `host_port_in_use`, …) to the K1 reasons and outcomes. Each other text becomes `PROBE_FAILED` or `APPLY_FAILED` | `admission_reason` and `outcome` in `crates/hub/src/work/hosting/catalogue_overrides/view.rs` |
| E4 | The hub reads the detail of a container itself, with `docker container inspect` over its SSH login to the device | `command` in `crates/hub/src/work/containers/detail.rs` (`crate::fleet::ssh::FixedCommand`) |

## 4. Findings

### C1 (blocker): the check asks for a `copies/` that the text deletes

- **Finding.** K10 Section 6.4.6, the check of the places, asks that `<place>`, `<place>/<application>`, `volumes/`
  and `copies/` have the owner of the program and the mode `0700`, and says: "The program never makes a recorded folder
  again". Section 6.4.5 records the inode of "each of these folders", which includes each
  `copies/<generation>/<volume>`, and it says that "the deletion of `copies/` … also deletes
  `<place>/<application>/copies/`". That deletion comes with each apply that changes or deletes the kept version
  without a new copy (an apply with `keep` 0, or of a project with no copy), and after each way back with data that
  succeeded (Section 6.4.9). The check then fails in that same apply or in the next one, and each later
  `application_apply` and `application_back` of the application ends `place_missing`. The text also does not say that
  the first apply makes `copies/`: Section 6.4.6 says "make the folders of Section 6.4.5", and Section 6.4.5 lists
  `volumes/<volume>` and `copies/<generation>/<volume>`, which exist only after a copy. The design (Section 5.4 step 3)
  makes `<place>/<application>/copies` at the first apply; the text lost that.
- **Evidence.** [work-route.md](../../../contracts/work-route.md) Section 6.4.5 (the points "The deletion of `copies/`"
  and "A storage place holds"), Section 6.4.6 (the check of the places), Section 6.4.9 ("the copy and the kept version
  are deleted"). Design Section 5.4 step 3.
- **Change.** At the first apply the program makes `<place>/<application>`, `volumes/`, `copies/` and each
  `volumes/<volume>`. It records the inode of these four kinds of folder only, not of a folder of a generation. A
  deletion of the copy deletes each folder of a generation in `<place>/<application>/copies/`, never `copies/` itself.
  A folder of a generation is a folder that the program makes and deletes; "never again" is only for the recorded
  folders.

### C2 (important): the kept version leaves `files/`, which the built program and existing installations use

- **Finding.** Section 6.4.5 now puts the kept Compose file, the environment file and the digests in
  `copies/<generation>/`, "`files/` then does not hold them", and "a reader of the kept version reads the generation
  that `copies.json` names". Three cases have no rule:
  1. An existing installation. The built program keeps the kept version in `files/kept-*` (E1), and no machine has a
     `copies.json`, because task H61 is not built. After the update of the program, the text does not say where the
     way back reads the kept version. A literal reading gives `nothing_kept` for each such application.
  2. An application with `keep` 1 that gets no copy (no named volume and no bind mount, Section 6.4.6). The word
     "then" does not say whether its kept version stays in `files/`.
  3. A removal with `volumes` false. Section 6.4.8 says that the removal "deletes `files/` of the application in each
     case", and keeps `copies/`. With the kept environment file in `copies/<generation>/`, the secrets of the
     application now stay on the machine after a removal with `volumes` false. Difference 11 of the writer does not
     name this change.
- **Evidence.** Section 6.4.5 (first proposed point), Section 6.4.8, E1; the account of the writer, Section 2,
  difference 11.
- **Change.** Say where the kept version is in each case: in `copies/<generation>/` when `copies.json` names a
  generation, else in `files/` as in version 0.5 (this also reads each existing installation). Say that a removal with
  `volumes` false deletes the kept Compose file, environment file and digests in `copies/<generation>/` and keeps only
  the copies of the data. Add the change to the list of differences.

### C3 (important): "a different file system" is not the limit that the removal needs

- **Finding.** The delete of Section 6.4.8 and the count of Section 6.4.6 do "not enter a folder on a different file
  system (a mount below `<place>/<application>`)". A test by the device number of `stat` is the usual reading of "a
  different file system", and it fails in two ways. A bind mount of a folder of the same file system below
  `<place>/<application>` has the same device number, so the delete enters it and deletes data outside the
  application. That is the case of F10 ("made by the administrator, or a stale mount"). A subvolume of btrfs has a new
  device number but is in the same mount (X8 of the design review), and a container whose volume is on btrfs can make
  one: the delete then keeps it, and the count leaves it out. Also:
  - The deletions of the folders of a generation (old generations, a failed new generation, `copies/`) have no rule
    for links or mounts. They are deletions in a place as the removal is.
  - The removal checks the recorded identity "before the delete", which is after the removal of the volumes. The text
    does not say what an inode that differs gives, or that the check comes before the first change.
  - After it keeps a folder on a different mount, the program deletes `storage.json`, so the record of the kept folder
    is lost, and only the log of the machine names it.
- **Evidence.** Sections 6.4.6 (the check of the disk) and 6.4.8; Y12; F10 of the design review.
- **Change.** Define the limit as the mount: the walk does not enter a folder whose mount identifier (Y12) is not that
  of `<place>/<application>`. Apply the walk of Section 6.4.8 to each deletion in a place. Before the first change of
  the removal (before the stop of the containers), check each place and each recorded inode; an inode that differs
  gives `place_missing` and changes nothing. When a folder is kept, keep `storage.json` with the kept folders, and add
  a count of kept folders to `removed`, so that the hub can show it.

### C4 (important): the identity of a mount and of an inode is not exact, and some local file systems break it

- **Finding.** Rule 8 and Section 6.4.5 leave four choices to the implementer:
  1. "The UUID of its source, or `f_fsid`": the text does not say which comes first, or how the program reads the
     UUID. A fall back to `f_fsid` brings F6 back on XFS, where `f_fsid` is the device number (Y8).
  2. "The mount that holds the real path in `mountinfo`": a match of the path text against the mount points is not the
     mount of the folder when a mount is hidden below a later mount. Two folders of one file system that are mounted at
     the same point also pass, because `mountinfo` has a field "root" that the rule does not record.
  3. "Where the file system keeps inodes": each Linux file system gives an inode number, so a program cannot decide
     this. FUSE, which the text names, cannot be a storage place: rule 11 refuses each `fuse.` type.
  4. The list of `network` is a list of refused types. FAT and exFAT are not on it, and both are common on USB disks.
     With the mount options `uid=0` and `dmask=077`, such a disk passes rules 4 to 6. Its inode numbers change at each
     mount (Y9), so after the next boot each recorded folder is "changed", the place is `place_missing` for each item,
     and nothing can repair it. Its files have no owner (Y9), so the `chown` of an entrypoint (X2 of the design review)
     fails. Types such as `ceph`, `virtiofs`, `fuse` and `fuseblk` are also not on the list.
- **Evidence.** Section 4 (`network`), Section 6.4.2 (the writer, rules 8 and 11), Section 6.4.5; Y8, Y9, Y12; the
  claim example names a place `usb`.
- **Change.** Give a storage place a list of permitted file systems: those with Unix owners and modes and inodes that
  stay across a mount (for example `ext4`, `xfs`, `btrfs`, `zfs`), and refuse each other type with a named reason. Find
  the mount by the mount identifier of the opened folder (Y12). Record its mount point, its type, its field "root",
  and its identity: the UUID of the file system for a block device, read from its superblock; the name of the dataset
  for ZFS; and the mount source for a network file system of the media place. Do not use `f_fsid`. Delete "not FUSE
  without fixed inodes".

### C5 (important): the media place on NFS or SMB cannot pass rules 4 and 6 (writer's point 2)

- **Finding.** OD-HOST-132 B permits a media place on a network file system. Rule 4 gives the named folder to the user
  of the program, which is the identifier 0 on a system engine (rule 9), and rule 6 gives it `0700` or `0750`. With
  `root_squash`, the default of NFS (Y10), the identifier 0 of the machine is the anonymous user on the server. Thus the
  writer cannot make `data` in the named folder, the open of `data` by the program fails, and the engine, which runs as
  the identifier 0, cannot enter the folder to bind `data`. The group right of `0750` does not help, because the
  anonymous user is not in the group. With SMB and no Unix or POSIX extensions, each folder gets the owner and the mode
  of the mount options (Y11). Rule 4 for the named folder and the owner and mode of `data` (`2775`, the media owner)
  then cannot both hold, so the writer refuses. Thus, as written, a media place works on NFS only with `no_root_squash`.
  That gives each root of each client the rights of root on the export, and the text does not say it.
- **Evidence.** Section 6.4.2 (rules 4, 6, 9 and 11; the media place); Y10, Y11; OD-HOST-132 B.
- **Change.** Say in Section 6.4.2 which network file systems work and what each needs (for NFS, an export that maps
  the identifier 0 to the identifier 0), with the named reason that the writer gives for each other case. Add a test D6
  of NFS with and without `root_squash` and of SMB with and without POSIX extensions. If the operator wants a NAS with
  `root_squash`, that needs a different owner rule for a network media place and its own ruling.

### C6 (important): the gate of the enablement leaves out D5, and D4 does not name stdin

- **Finding.** Version 2 enables no recipe with a `VOLUME_PLACE` slot until D1, D3 and D4 pass on a real engine. The
  check of each fact against the source agrees with the text (Section 3): the local driver mounts `device` and nothing
  else (Y4); Compose uses a volume of that name that exists (Y3) and, when the definition differs, keeps it (Y1); so
  the read after `up --no-start` is the control. Three points are missing:
  - D5 (a boot with the disk not mounted starts no container) is not in the gate. The protection of F7 rests on two
    facts of the engine that only D5 tries: the engine does not make a missing bind source again at a restart, which
    rests on the mark `SkipMountpointCreation` of the mount (Y6); and the local driver makes no folder for a missing
    `device` (Y4). D5 must show that the mark stays with the container after a restart of the engine.
  - "The program never gives `--yes`" does not decide the answer of Compose. With no terminal, Compose reads the answer
    from stdin (Y2). The program must give Compose an empty stdin, for example `/dev/null`.
  - `type: none` with `o: bind` is not in the documentation of Docker (Y7). The fact rests on the source and the tests,
    and D4 is the only proof of it on each new engine.
- **Evidence.** [catalogue-overrides.md](../../../contracts/catalogue-overrides.md), "The proof of a volume in a storage
  place"; K10 Section 6.4.4 (the proposed paragraph); design Section 13; Y1 to Y7.
- **Change.** Name D1, D3, D4 and D5 in the gate, in version 2 and in K10 Section 6.4.4. Add to Section 6.4.4: "The
  program gives Compose `/dev/null` as stdin." Add to D4 the declined question of Y1 with that stdin. Add to D3 that
  `_data` is not a mount when `Remove` deletes it (Y4).

### C7 (important): "`deviceRevision` also binds" is not a formula

- **Finding.** In version 1 and in the built hub, `deviceRevision` is one time value, the `updated_at` of the device
  (E2). The member `storagePlaces` lives in a claim that counts for 30 seconds only (K10 Section 4). Version 2 says that
  `deviceRevision` "also binds" the names, the states and the owner, but not how. A second hub cannot compute the same
  digest. The text also does not say what the approval does when the hub holds no claim of the last 30 seconds.
  The digest also cannot see a name that the administrator removed and set again to a different folder while no
  application used it: the name and the state stay the same.
- **Evidence.** catalogue-overrides.md, version 1 ("The plan digest is lowercase SHA-256 …") and version 2 ("Plan,
  digest and device revision"); E2.
- **Change.** Keep `deviceRevision` as in version 1. Add to the canonical JSON of version 2 the member
  `storagePlaces`, a list of `{ "name", "state" }` in ASCII order of `name`, and the member `mediaOwner`,
  `{ "user", "group" }` or null. Say that preview, prepare and approval read the newest claim of the last 30 seconds,
  and that with no such claim the plan has no place and the approval is refused as stale. Optional: the writer counts
  each set of a name, the claim gives that count, and the digest binds it.

### C8 (important): the life of a first apply has no rule

- **Finding.** The text does not say:
  - What a "first apply" is at the machine. After a removal with `volumes` false, `storage.json` and the folders stay,
    but `files/` is gone. A new apply with the same UUID can be read as a first apply (`<place>/<application>` exists,
    so `name_taken`) or as a later apply (the recorded folders are used again).
  - When the program writes `storage.json`. If it writes the file after it makes the folders, a stop of the machine in
    between leaves folders in a place that no record names, and no removal can find them.
  - What a first apply that fails (`name_taken` after `up --no-start`, `place_missing`, a pull, health) leaves. Version
    1 permits the cleaning of "confirmed attempt-owned resources"; the text removes only "the containers of this
    attempt". The folders and `storage.json` stay, and the one-use override cannot be used again.
- **Evidence.** K10 Sections 6.4.5, 6.4.6 ("At the first apply …", the check of the places) and 6.4.8; version 1 of
  the overrides, "Only confirmed attempt-owned resources may be cleaned".
- **Change.** A first apply is an apply for an application whose folder has no `storage.json`. The program writes
  `storage.json` with the places before it makes the first folder, and adds each inode after it makes that folder.
  When a first apply fails, the program deletes the folders that this attempt made (each by its recorded inode, with
  the walk of Section 6.4.8) and then `storage.json`. Say whether an apply after a removal with `volumes` false uses
  the kept folders (as a named volume that a removal with `volumes` false keeps) or is refused.

### C9 (important): the hub carries the recorded places, which the machine can refuse

- **Finding.** Section 6.4.6 says that "each later `application_apply` of that application carries the recorded
  places", and that a recorded volume that the new file no longer has keeps its folders (difference 13). The same
  section refuses a key "that is not a top-level volume of the file" with `file_not_permitted` and `storage_volume`.
  Thus each update that drops a placed volume is refused, unless the hub leaves that key out, which the text does not
  say. The text also does not say whether `kind` comes from the record or from the new recipe. With `cache` or `media`,
  the kind decides whether a volume is copied before an update.
- **Evidence.** Section 6.4.6 (the second, third and fourth proposed points); difference 13 of the account of the
  writer.
- **Change.** "Each later `application_apply` carries the recorded place of each top-level volume of its file, and no
  other key." Say that the program uses the kind of the item and records it again, or that a kind that differs from
  the record is refused.

### C10 (important): the text clashes with version 0.13 of PR #125 (writer's point 3)

- **Finding.** Version 0.13 on `hosted/runtipi-apply` (the cancel of an `application_apply`, HOST-070) and this text
  change the same parts of Sections 6.4.5, 6.4.6 and 7. The writer says that the meanings agree. They agree on the main
  point: a cancel is not possible after the stop of the project, and the check of the places comes after it. Five
  points clash:
  1. Version 0.13 puts the point of the cancel at "the stop of the project: the start of the Compose command `up`", and
     the program sends `starting` "directly before the command `up`, after each other check of the item". With the copy
     of H61, the stop is a command before the copy, not `up`. With this text there are two `up` commands
     (`up --no-start` and the start), and the check of the places comes after the first one. "After each other check"
     is then false.
  2. The count of the bytes (up to 300 seconds) is before the stop, so a cancel can come during it. Version 0.13 says
     only that the program "ends the pull that runs".
  3. The list "No change" of version 0.13 names `binds/`, `copies/`, `pulled.json` and `subnets.json`, and not
     `storage.json` or the folders in a place.
  4. Version 0.13 adds `subnets.json` to the sentence of `files/` that still keeps the kept version in `files/`. This
     text takes the kept version out of `files/` (see C2). The two changes are in one sentence.
  5. Version 0.13 adds the step `start` and makes `pull_and_start` "the pull only". The count and the folders of this
     text have no step code: the count would be logged as `pull_and_start`.
- **Evidence.** `git diff 72416523e origin/hosted/runtipi-apply -- contracts/work-route.md`: "The cancel of an apply
  (version 0.13, proposed, HOST-070)", Section 6.4.5 (`files/`), Section 7 (the step codes); this text, Sections 6.4.5
  and 6.4.6.
- **Change.** Agree one text before the merge: the point of the cancel is the first command that changes the project
  (the stop); `starting` is sent directly before it; the check of the places after `up --no-start` is a check after
  that point, and a failure there ends the item `failed` as for each step after `starting`; a cancel before the point
  also ends the count; the list "No change" names `storage.json` and the folders in each place; and the step codes
  say where the count is. The branch that merges second writes the merged text, and a reviewer reads it.

### C11 (minor): the detail of a container, and the place names in the output (writer's point 1)

- **Finding.** Difference 8 is right on the main point: the hub reads the detail of a container itself, over its own
  SSH login, with `docker container inspect` (E4), so no program of the machine can put `place:<name>` there. HOST-017
  needs no change. But the sentence of the text is wrong in part. For a volume in a storage place, the engine gives the
  folder `_data` of the volume below the root of the engine as the source of the mount (Y4), not the real path of the
  place. Only the bind of the media place gives a real path. A login that can run `docker container inspect` can also
  run `docker volume inspect` and read each `device`. That login has the Docker right, which is the right of root on a
  system engine, so it is outside the property "the hub never names a path". Section 4.5 of the design and its threat
  row "The hub learns which folders are places" still say that the detail gives `place:<name>`.
  In the amendment R-819, a replacement of the text of a path is wrong when one path is the start of a different one:
  `/mnt/hdd` is the start of `/mnt/hdd2`.
- **Evidence.** K10 Section 6.4.2, "What this does not protect"; Section 7, the proposed point of the amendment R-819;
  E4, Y4; design Sections 4.5 and 12.
- **Change.** Write: "For a volume in a storage place, the detail gives the folder `_data` of the volume in the engine;
  for the media place, the real path of `data`. An SSH login of the hub that can use Docker can read each path." Replace
  only whole parts of a path, the longest recorded path first. Correct the design at the next version.

### C12 (minor): the K1 reasons and outcomes have no fixed code on the wire

- **Finding.** The hub maps fixed reason texts of the machine to the K1 values (E3). Version 2 names the K10 causes
  `name_taken` and `place_missing` for the override worker, but the worker of version 1 reports its own codes
  (`project_exists`, …). `name_taken` also means "a project of that name exists" (`PROJECT_EXISTS`). The text gives no
  code for `STORAGE_PLACE_MISSING`, `STORAGE_FOLDER_EXISTS` and `STORAGE_NAME_TAKEN`, so a second implementation maps
  them to `PROBE_FAILED` or `APPLY_FAILED`, or to a code of its own choice.
- **Evidence.** [h327-k1.graphql](../../../contracts/proposed/h327-k1.graphql); catalogue-overrides.md version 2, "The
  proof" and "Admission and apply"; E3.
- **Change.** Give the codes in version 2: the probe refuses with `storage_place_missing` or `storage_folder_exists`;
  the apply ends with `storage_place_missing` or `storage_name_taken`.

### C13 (minor): points that a second implementation must guess

1. When the program finds the state of a place for the claim: "each time it reads the settings file" does not say
   that the program reads the mounts again for each answer to the daemon. A disk that goes away must show as `missing`
   at the next claim.
2. The command of the start after `up --no-start`: `start`, or `up -d` again (which runs the checks of Compose again),
   and the command that gets `--remove-orphans`.
3. In `application_back` with `data` true, the check of the places must come directly after `up --no-start` and before
   the copy back, so that no data is copied into a volume that failed the check. The text says "before the start".
4. Whether the 300 seconds of `limit_count` are for each volume or for the item. Section 5 says "a volume"; with
   several volumes the sum can pass the 1,800 seconds of an apply.
5. How the program knows that SELinux is enforcing (the file `/sys/fs/selinux/enforce`).
6. The program makes each folder in a place with `mkdirat` from its opened parent, sets the mode `0700` itself (not
   through the umask), and opens it with `O_NOFOLLOW` to read the inode. Step 2 of the proof says this for the check
   only.
7. Whether `--media-owner` can change while a record names the media place. The text refuses a change of the folder,
   not of the owner. A new owner gives new values of `PUID` and `PGID` that no plan reviewed (difference 21).
8. A plan changes at most 16 slots in all, so the limit is 16 volumes and other slots together, not "more than 16
   volumes".
9. Version 2 changes the sentences "No volume slot or choice is accepted" and "Refuse volume-bearing recipes" of
   version 1 without quoting them, as it quotes the two others.
10. The word "media" has two meanings (writer's point 5). Add one sentence: the kind of copy `media` is of a volume;
    the media place is a folder; the volume in the media place has no kind.
11. The text says how the program learns the kind of a volume in a place (the item). It does not say how it learns the
    kind `cache` or `media` of a volume that is not in a place. The same gap is in version 0.6 for `cache`.

### C14 (minor): two limits to add to "What this does not protect"

- At the create of a container, during `up --no-start`, the engine copies the content of the image into an empty
  volume (X1 of the design review). That is before the check of the places. When a volume of the same name was there
  before with a different `device` that is an empty folder, the engine writes the content of the image into that folder
  before the program refuses the item with `name_taken`. Only a holder of the Docker right can make such a volume. An
  adopted project that holds the socket of the engine is such a holder (R-232). Step 5 of the proof stays sound for the
  start. This is a write before the check, and the text must say it.
- At a boot with the disk not mounted, a container that mounts a place fails to start (F7). The text does not say what
  happens when the disk comes later. D5 must record whether the engine starts the container then. When it does not,
  the screen must tell the person to start the application.

## 5. The fixes that the design review asked for

| Finding of H326 | Kept in the text? | Where, and what is left |
| --- | --- | --- |
| F1 (blocker) | Yes | One bind of `<media place>/data` at `/data` (K10 Sections 6.4.4, 6.4.5); the value is `all` only; `volume.subpath` stays refused (version 2); "What this does not protect" names the links. Nothing left |
| F2 (blocker) | Yes, in part | K10 Section 6.4.6 checks the owner and the mode only of `<place>`, `<place>/<application>`, `volumes/` and `copies/`, and `volumes/<volume>` by `O_NOFOLLOW \| O_DIRECTORY` and its inode. The `copies/` of that list breaks the normal path: C1 |
| F3 | Yes | Rule 9; version 2 offers no slot on a hosted hub |
| F4 | Yes, in part | `storage` in the admission payload and in `catalogue_override_apply` (K10 Section 6.4.15, version 2); `place_changed`; the device revision binds names and states. The formula is missing: C7. The places that an update carries: C9 |
| F5 | Yes, in part | The amendment R-819 gives `place:<name>`. The detail of a container gives paths (difference 8, accepted with a correction): C11 |
| F6 | Yes, in part | No device number; mount point, type and identity. The identity, the inode and the file systems are not exact: C4 |
| F7 | Yes, in part | Rule 7; `bind.create_host_path: false`. D5 is not in the gate: C6. A disk that comes later: C14 |
| F8 | Yes | `data` with the layout below the named folder, mounted at `/data` |
| F9 | Yes | Rule 10, with the named sentence. How the program reads it: C13 item 5 |
| F10 | Yes, in part | Identity check, `unlinkat`, no link, no different file system, `missing` refuses the removal. The limit of the walk, the order and the record: C3 |
| F11 | Yes, in part | Folders of generations; one rename of `copies.json`. The kept version and existing installations: C2. `copies/` deleted: C1 |
| F12 | Yes | The whole option map; no `--yes`; no `x-disposable`. The stdin of Compose: C6 |
| F13 | Yes, by reference | `place` and `media` of `anima.volumes` (version 2); the recipe format is task H328 |
| F14 | Yes | No count for `cache` and `media`; `limit_count` after 300 seconds. For each volume or the item: C13 item 4 |
| F15 | Yes | The writer refuses 0 as the user and as the group (difference 6, which goes further than the design) |

## 6. The questions of the task

### 6.1 Is the text exact enough, and does it agree with the rest of K10?

- The rules are numbered 1 to 11 in Section 6.4.2, and each cross-reference is right: "rules 1 to 8" in Sections
  6.4.2 and 6.4.6, "rule 8" in Section 6.4.8, "rules 1 to 10" for the media place. The three causes are in Section 5,
  and Section 7 permits each code of Section 5 as a `cause`. The two rule codes are in the list of Section 7, and the
  hub stores a code that it does not know as `unknown`, so an older hub does not break.
- `binds/<name>` and the rules of a bind mount do not change. A file from the hub still names only `binds/<name>`;
  only the final form has `driver_opts` and the media bind. The copies of `binds/` go to `copies/<generation>/`.
- The actors of Section 6.4.12 do not change: the hub sets `storage`, and the first places come only from
  `catalogue_override_apply`. An API key that installs with no override gets an item with no `storage`.
- The removal and the way back agree with K10 apart from C1, C3 and C13 item 3.
- An existing installation: an apply with no place keeps the accepted order (difference 12), and an application with
  no `storage.json` gets no `place_changed`. The one break is the kept version (C2).
- Not exact enough: C3, C4, C7, C8, C9, C12 and C13.

### 6.2 Links, races, image copy, device numbers, the boot, SELinux and removal

- **Links and `..`.** No part of a path in a place comes from the hub: the place is a recorded real path, and
  `<application>` and `<volume>` have no `.` (Section 6.4.4, rule 1). Rule 5 keeps each folder above a place for
  privileged users. The checks open from the parent with `O_NOFOLLOW`. Creation: C13 item 6.
- **Bind mounts inside the folder.** A mount at a place is refused (rule 7). A mount below `<place>/<application>`: C3.
- **The inode record.** Sound with the mount check, on file systems whose inodes stay across a mount: C4. A deleted
  folder that root makes again can get the same inode number. Only privileged users can do that, so the record does
  not need a generation number of the inode.
- **Before and after `up --no-start`.** The check after `up --no-start` reads the definition of the volume, and the
  containers that reference it keep it in place: the engine refuses to remove a volume that a container uses ("volume
  is in use"), and D3 tries it. The time between the
  check and the start is open only to privileged users. The write of the image copy before the check: C14.
- **The image copy and the entrypoint.** F2 is kept: the owner and the mode of `volumes/<volume>` are not checked.
- **Device numbers.** No device number is recorded (F6). XFS and the fall back to `f_fsid`: C4.
- **A boot with the disk not mounted.** The volume and the bind fail to mount (Y4, Y6), if D5 confirms it: C6, C14.
- **SELinux.** Rule 10 refuses enforcing hosts and the program reads it again at each read of the settings. C13 item 5.
- **Removal across file systems.** C3.

### 6.3 The proof of a volume in a place

- D1, D3 and D4 agree with the source (Y1, Y3, Y4, Y5). The weak points are the gate and stdin (C6). The options
  that `docker volume inspect` gives and the options that the driver mounts are two records of one request (Y5). Only
  the identifier 0 can make them differ, so the proof can stay as it is. D4 must try both.
- **A hostile container of a different application that can write into the place.** The proof stays sound. That
  container sees only the root of its own `volumes/<volume>`, which it cannot rename, below `volumes/` and
  `<place>/<other application>`, which only privileged users can write. It cannot reach `<place>/<application>` of the
  new installation, so it cannot make the folder of step 2 exist or change the folder of step 3. It can make links,
  device files, set-user-ID files and (on btrfs) subvolumes in its own volume. No program of Anima follows a link there,
  the copy refuses device files, and no other user can reach them (rule 6 and `0700`). The subvolume is C3. What it can
  do is fill the file system (the text says so).

### 6.4 Version 2 of the overrides

- **The refusals of version 1.** Each stays: the grant, the separate browser, TOTP, one use, the hosted review, 1 to 16
  changed slots, no default value, binds, implicit and unresolved volumes, external secrets, arbitrary values.
  Version 2 adds the refusal of a volume left at `default`, of an existing volume or folder (R-833), and of a place for
  an application that exists.
- **A path, an existing volume, or a place that is not `ok`.** An API key or an agent can prepare a plan with
  `VOLUME_PLACE`, as version 1 permits, but only a person in a separate browser with TOTP approves it. A value is a text
  that the hub compares with the names of the claim, and the machine compares it with its settings: a path cannot pass,
  because a name has only `a-z`, `0-9` and `-`. The name of the volume comes from the recipe and the fresh UUID, and the
  check after `up --no-start` refuses a volume of that name that was there before. A place that is not `ok` fails at the
  hub, at the probe and at the worker. The re-used name of C7 is the one gap.
- **The digest.** It binds the recipe (thus the kind, the media volume and `read_only`), the changes, the places and
  the owner. The formula is missing (C7).
- **Version 1 read the same way.** Yes: a plan with no `VOLUME_PLACE` change keeps `version` 1 and its digest. C13
  item 9 for the two sentences that version 2 does not quote.

### 6.5 The open points of the writer

1. Difference 8 (HOST-017): accepted. The hub cannot get `place:<name>` from its own `docker container inspect`, and
   HOST-017 does not need a change. Correct the facts (C11).
2. NFS with `root_squash`: it cannot work, and SMB with no POSIX extensions cannot either (C5).
3. PR #125: five clashes (C10).
4. The number of the ruling: no comment. The merge script gives it (PLN-021).
5. The two meanings of "media": C13 item 10.

## 7. What the reviewer did not do

- No Docker command was run. Each fact of Section 3 is from source or documentation. Tasks H327 c and D1 to D6 prove
  them on the engines that Anima supports.
- The K1 file was read for its content only. graphql-js was not run again.
- No finding goes to [security-findings.md](../../security-findings.md) before a ruling gives it a number.

## 8. Verdict

**Ready for the ruling of the operator after the listed changes.** C1 must change before the ruling: as written, the
normal life of a placed application ends `place_missing` with no repair. C2 to C10 change the K10 text and version 2
of the overrides before the ruling, and C10 needs one agreed text with the branch `hosted/runtipi-apply`. C11 to C14
can change in the same pass, or in H327 b and H327 c, with the agreement of the writer. No change needs a new design or
a new decision of the operator, apart from a different owner rule for a NAS with `root_squash` (C5), if the operator
wants one.

## 9. Re-read after 6971e6bab

The writer changed the text for C1 to C14 in commit `6971e6bab` and answered each finding under "Answers to the
review" in version 2 of [h327a-contract-text.md](h327a-contract-text.md). The same reviewer read
`git diff 82c8204f1..6971e6bab`: K10, version 2 of the overrides, the K1 file, the plan row H327 and the account of the
writer. For C10 the reviewer read two texts of K10 version 0.13: the head of PR #125 (`origin/hosted/runtipi-apply`
at `86510a052`) and the local branch `hosted/runtipi-apply` at `d0f2d994a`, which has 16 commits of its own after that head
(37 with a merge of `dev`) and is not pushed. For C4 the reviewer searched `docs/` and `contracts/` for the lowest kernel that Anima supports. No Docker
command was run.

### 9.1 The state of each finding

| Finding | State | Evidence | What stays |
| --- | --- | --- | --- |
| C1 (blocker) | Closed | K10 6.4.5: the recorded folders are `<place>/<application>`, `volumes/`, `copies/` and each `volumes/<volume>`, and a folder of a generation is not recorded. The deletion of the copy deletes the folders of each generation and never `<place>/<application>/copies/`. Step 3 of version 2 makes `copies/`. After a way back, the program deletes the folders of that generation only (6.4.9). Thus an apply with `keep` 0 and a way back with data keep each folder that the check after `up --no-start` asks for. | Nothing |
| C2 | Closed | The kept version stays in `files/kept-*`, as the built program has it (E1). `copies.json` names the SHA-256 of the three kept files. The `.next` files go in after the one rename, and each item first ends a commit that a stop cut (6.4.6). A stop before the rename leaves `.next` files with a hash that `copies.json` does not name, and the program deletes them. A stop after the rename leaves `.next` files with the named hash, and the program renames them. A removal with `volumes` false deletes `files/` and the kept environment file (6.4.8). | N5 |
| C3 | Closed | One walk (6.4.5) for each deletion in a place and for the count. Its limit is the mount identifier (`STATX_MNT_ID`) of `<place>/<application>`. It deletes a recorded folder only with its recorded inode. The removal checks each place and each inode before it stops a container (6.4.8). `storage.json` keeps the places of the kept folders, and `removed.keptFolders` counts them (Section 7, K1 `RemovedParts.keptFolders`). | N2, N4 |
| C4 | Closed, with residues | Rule 11 permits `ext4`, `xfs`, `btrfs` and `zfs` only. The program finds the mount by `STATX_MNT_ID` of the opened folder. The record holds the mount point, the type, the field `root` and the identity: the UUID from the superblock, the dataset or the source. It holds no `f_fsid` and no device number. Rule 9 asks for Linux 5.8. **The floor:** no document of `docs/` or `contracts/` names a lowest kernel. The shipped daemon unit needs systemd 249 (`SocketBindDeny=`, [u3-system-unit.md](../updates/u3-system-unit.md) lines 238 to 239), and Anima OS uses Linux 6.18 ([redesign-implementation.md](../spare-computer-os/redesign-implementation.md) line 1600). Each distribution with systemd 249 or later has Linux 5.14 or later (RHEL 9: 5.14; Ubuntu 22.04: 5.15; Debian 12: 6.1; release facts, not checked on a machine). Debian 11 and Ubuntu 20.04 are already below the floor of systemd. Thus the 5.8 floor refuses no host that the daemon supports. | N3, N7 |
| C5 | Closed, with one residue | K10 6.4.2: NFS only with `no_root_squash`, SMB only with the Unix or POSIX extensions, each other case refused with a named sentence. The writer reads the owner and the mode again after it sets them. The risk of `no_root_squash` is in "What this does not protect". Test D6 gates the network media place. | When `data` and its layout already exist, the writer sets nothing, so the second read does not occur. With `root_squash`, the open of the named folder then fails (others have no right), with no named sentence. Proposed change: the writer gives the NFS sentence when an open or a set in a network media place is refused with `EACCES` or `EPERM`. |
| C6 | Closed, with one residue | The gate is D1, D3, D4 and D5, in version 2 and in K10 6.4.4. Until they pass, the program refuses an item with a place (`not_at_machine`). Each command of Compose gets `/dev/null` as stdin. D3, D4 and D5 have the points of the review. The tests run again for each new major version of the engine. | No text makes the program check the major version of the engine. Proposed change: the program refuses a place on an engine whose major version is not in the list that passed D1 to D5, with `not_at_machine`, as before the first pass. |
| C7 | Closed | `deviceRevision` stays as in version 1. The canonical JSON of version 2 has the exact members `storagePlaces` and `mediaOwner` (RFC 8785). Preview, prepare and the approval read the newest claim of the last 30 seconds. The daemon sends a claim each 10 seconds while `applications` is `on`, also with no free slot (K10 Section 4, lines 201 to 203), so the 30 seconds also hold during a long item. | N1 |
| C8 | Partly closed | K10 6.4.6 "The first apply": `storage.json` with the state `first` before the first folder, each inode directly after its folder, and the state `done` directly before the start. A first apply that fails before `done` is cleaned. After `done`, a failure keeps all. An apply after a removal with `volumes` false is a later apply. | The clean after a stop of the machine occurs only when "an item finds `storage.json` with the state `first`". For a first apply that item does not come: only `catalogue_override_apply` gives first places, and version 1 says "The apply never retries an unknown boundary by scheduling a second application". The record then stays, and the writer refuses `--not-storage-place` while a record names the place (6.4.2). Proposed change: the program also cleans each record with the state `first` at its own start, before it answers the daemon. No item runs at that time. |
| C9 | Closed | K10 6.4.6: each later `application_apply` carries the recorded place of each top-level volume of its file, and no other key. The kind is the kind of the recipe of that version, and the program records it again. A dropped volume keeps its folders and its record. | Nothing |
| C10 | Closed against the local branch | The writer quotes "the first step that changes the project". That text is on the local branch at `d0f2d994a` (line 823), with "when the copy of this section is built (task H61), the stop of the project before the copy". It is not on the head of PR #125 (`86510a052`), which says "The point of the cancel is the stop of the project: the start of the Compose command `up`". The five points agree with the local text: the step `start` begins at the stop of the project, `pull_and_start` holds "the pull and the checks after it", "No change" holds, the `files/` sentence stands alone, and `catalogue_override_apply` has no cancel. | On Anima OS the local text sends `starting` "after the admission of the maintenance lock" (lines 853 to 856). The H327 a text says only "after the check of the disk and the count". The merged text must keep both conditions. The branch that merges second must use the pushed text of the other branch. |
| C11 | Partly closed | K10 6.4.2 and the K1 comment of `ContainerMount.source` now say: `_data` of the volume for a placed volume, and the real path of `data` for the media place. A login that can use Docker can read each `device`. K10 7 replaces a path only as a whole part of the text, the longest path first. | (a) Difference 8 of the account still says "The detail of a container gives the real path". (b) The rule checks the character after the path, not the character before it. When only `/mnt/hdd` is a place, `/srv/mnt/hdd/x` becomes `/srvplace:hdd/x`. Proposed change: the character before the path is also not a letter, a digit, `-`, `_`, `.` or `/`. (c) The design: Section 9.2. |
| C12 | Closed | Version 2 gives the fixed codes `storage_place_missing`, `storage_folder_exists` and `storage_name_taken`, and the hub maps each one to the K1 value. The K1 descriptions name the codes. | "these four codes" is followed by three codes. Write "these three codes". |
| C13 | Closed, apart from item 11 | Items 1 to 10 are in the text: the rules at each answer, the commands of the start, the check before the copy back, 300 seconds in all, `/sys/fs/selinux/enforce`, `mkdirat` with `fchmod`, `--media-owner`, 16 slots in all, the four sentences of version 1, and the two meanings of "media". | Item 11: Section 9.2. |
| C14 | Closed | K10 6.4.2 "What this does not protect" names the copy of the image before the check and the boot with the disk not mounted. | Nothing |

### 9.2 What the writer did not take

- **C11, the correction of the design.** Step a changes no design (Section 3 of the account), and difference 8 records
  the gap. This is acceptable when difference 8 says what K10 now says (residue a of C11). The next version of the
  design takes the correction.
- **C13 item 11, the kind of a volume with no place.** Accepted. It is a gap of version 0.6 (the kind `cache`), not of
  this text, and a volume in a place carries its kind in `storage`. The gap needs an owner. Task H189 writes "the
  corrections of the copy step of Section 6.4.6", so its row in the plan should name the gap.
- **C7, the optional counter.** Accepted. The text says that the digest does not see a name that is set again for a
  different folder. The probe and the worker check the place at the machine, and the person approves a name, not a
  folder.
- **A NAS with `root_squash`.** Accepted for this text. Difference 26 narrows OD-HOST-132 B: a media place on NFS
  needs `no_root_squash`, and the text says what that exposes. A ruling on this text accepts the narrowing, so the
  operator must know it. A different owner rule for `root_squash` is a new decision.

### 9.3 New points

**N1 (minor, change before the ruling): version 2 keeps a sentence of the old formula.** Version 2 says
"`deviceRevision` stays as in version 1" (catalogue-overrides.md line 299), and then "K2 records the places with the
receipt and in the device revision of the request" (line 356). An implementer of K2 can follow either sentence.
Proposed change: "K2 records the places with the receipt. The canonical JSON of the plan binds their names and states
(above)."

**N2 (important): an end that leaves a record in a place needs a hub that keeps the application.** After a removal
with kept folders, `storage.json` stays, and "A later `application_remove` with `volumes` true tries again" (6.4.8).
After a `catalogue_override_apply` that fails after the state `done`, "the application is installed" (6.4.6). No text
says that the hub keeps the application, bound to the machine, in these two cases. Version 1 keeps only "job state,
fixed cause and observed runtime health". When the hub drops the application, no item can reach its folders, and the
writer refuses `--not-storage-place` while `storage.json` names the place. Only a deletion by hand of the files of the
program then helps. For a first install that fails before its start, the local text of 0.13 already says that "the
hub keeps the application bound to the machine, with no version". Proposed change: K10 6.4.8 and version 2 say that
the hub keeps the application, bound to the machine with its places, after each end that leaves `storage.json`, and
that K1 permits a new `application_remove` with `volumes` true for it.

**N3 (minor): how the program reads the identity of a file system.** K10 6.4.2 reads the UUID "from the superblock of
the source device of the mount, as `blkid` does" (line 608), and the program applies the rules again for each answer
about the places, which is each claim, each 10 seconds. The text does not say how a second implementation finds the
device when the source field has no device node (the kernel writes `/dev/root` when it mounts the root file system with
no initramfs), or for Btrfs, whose device number in `mountinfo` is an anonymous number. It does not say the cost of a
read of a block device each 10 seconds. For `zfs`, the name of a dataset is not unique: a different pool with the same
name passes rule 8. Proposed change, to verify in H327 c: XFS gives the UUID with `XFS_IOC_FSGEOMETRY` and Btrfs with
`BTRFS_IOC_FS_INFO`, on the opened folder, with no read of a device. For `ext4`, the program finds the device by the
field `major:minor` of the line of `mountinfo` and reads the UUID there. For `zfs` it also records the property `guid`
of the dataset. The text says when the program reads the identity again.

**N4 (minor): the walk in `copies/` of the folder of the application.** The program "deletes the folders of each older
generation, in `copies/` and in each place, with the walk of a place" (6.4.6, line 1091). The limit of the walk is the
mount identifier of `<place>/<application>`. The folder `copies/` of the application is not in a place, and the text
gives no limit for it. Proposed change: in the folder of the application, the walk uses the mount identifier of that
folder.

**N5 (minor): a `copies.json` of version 0.6.** The text says "An application with no `copies.json`, which each
application has before this version" (line 876). Version 0.6 (R-689) already has `copies/copies.json`, with no
generation and no SHA-256. The sentence is true today only because H61 is not built (plan row H61: Not started; H175
recommends no way back with data before OD-HOST-75). If H61 ships the layout of 0.6 first, its copy fails the rule of
the SHA-256 (`nothing_kept`), and no rule deletes its folders, which are not folders of a generation. Task H189 also
changes the copy step (6.4.6), and maybe the way back (6.4.9), after OD-HOST-75 to OD-HOST-77. Proposed change: the
text says that H61 builds the layout of this text and that no layout of 0.6 ships, or it gives the rule for a
`copies.json` of 0.6. Of H189 and H327 a, the text that is ruled second contains both changes in one text.

**N6 (minor): rule 11 refuses a FUSE pool as the media place.** The media place must have one of the four types or NFS
or SMB (line 671). The reason of rule 11 is the inode, but the media place records no inode: the program checks
`data` and no owner or mode below the named folder (6.4.2). Thus the text refuses a media library on a pool of
mergerfs (`fuse.mergerfs`), which keeps a Unix owner and mode. The design said "not FUSE without fixed inodes", and the
account names the narrowing for storage places only (difference 25). Proposed change: name this narrowing as a
difference for the operator, or permit named FUSE types for the media place after a test like D6.

**N7 (minor): rule 9 checks a number.** Rule 9 asks for "Linux 5.8 or later". Distributions copy features into older
kernel numbers, so the number is not the fact that the walk needs. Proposed change: rule 9 asks that `statx` sets
`STATX_MNT_ID` in `stx_mask` for the opened place; the number 5.8 stays as a note.

### 9.4 Verdict

**Ready for the ruling of the operator after three small changes: N1, N2 and the residue of C8.**

- C1, the blocker, is closed. C2 to C7, C9, C12 to C14 are closed, and C10 is closed against the local text of
  `hosted/runtipi-apply`. No change needs a new design.
- N1 is one sentence that contradicts the formula of C7. N2 and the residue of C8 leave a record that names a place
  and that no item can clear: the administrator then cannot remove the place. Each change is one or two sentences and
  needs no decision of the operator.
- The other residues (C4, C5, C6, C11 and C12) and N3 to N7 are minor. They can change in the same pass, or go to H327 b
  and H327 c with the agreement of the writer.
- When the operator rules, the operator must know two narrowings of OD-HOST-132 B: difference 26 (NFS only with
  `no_root_squash`, SMB only with the POSIX extensions) and N6 (no FUSE pool as the media place), which the account
  does not name yet.
- C10 holds against `d0f2d994a`, which is not pushed, not against the head of PR #125. The branch that merges second
  writes one merged text, and a reviewer reads it.

## 10. Confirmation after 541bfbba4

The writer answered Section 9 in commit `541bfbba4`, under "Answers to the re-read" in
[h327a-contract-text.md](h327a-contract-text.md). The reviewer read `git diff eb18c6ed7..541bfbba4` only, and the
rule of the built hub for a removal (H182, [h182-storage-safety.md](h182-storage-safety.md) lines 49 to 53).

### 10.1 The state of each point

| Point | State | Evidence |
| --- | --- | --- |
| N1 | Closed | Version 2: "K2 records the places with the receipt. The canonical JSON of the plan binds their names and states (above)." No text now puts the places in `deviceRevision`. |
| C8 | Closed | K10 6.4.6: the program cleans each record with the state `first` when it starts, before it answers the daemon, when no item runs. An item that finds one also cleans it first. See N10 for one exactness point. |
| N2 | Partly closed | K10 6.4.8 (line 1200) and version 2: the hub keeps an application with places, bound to the machine, after a removal with `volumes` false, a removal with kept folders and a failed `catalogue_override_apply`, and permits a new removal with `volumes` true. That way out works when the disk can come back. It does not work in each case (N8, N9). |
| C5, C6, C10, C11, C12 residues | Closed | The `EACCES`/`EPERM` sentence; the refusal of an untested major version of the engine; the maintenance lock before `starting`; difference 8 and the character before a path; "these three codes". |
| N3 to N7, C13 item 11 | Closed | The ioctls for `xfs` and `btrfs`, `major:minor` for `ext4`, `guid` for `zfs`; the walk in `copies/` of the folder of the application; a `copies.json` of 0.6; difference 30 for FUSE; `STATX_MNT_ID` in `stx_mask`; row H189 names the kind of a volume with no place and the merge with H327 a. |

**Can a person always reach the end of N2?** No. The removal with `volumes` true first checks rules 1 to 8 of each
place that `storage.json` names, and a place that fails gives `place_missing` with no change (line 1189). The way out
of line 1200 therefore needs a place that passes rule 8 again. In these cases it never does:

- The disk of a storage place is gone for good (broken, lost), or its file system was made again: the new UUID breaks
  rule 8. The writer refuses `--not-storage-place` and a new folder for the name while a record names the place
  (6.4.2). The name and the record stay for ever, and only a deletion of `storage.json` by hand helps.
- The media place is named in `storage.json`, so the same check covers it, although no item deletes a file of the
  media place. A NAS that is gone, or whose source changed (a new address for a server that the mount names by
  address), blocks each removal with `volumes` true of each application that used it, and with it the storage places.
- The design accepted the refusal ("The data on a disk that comes back thus keeps its owner in the records",
  [hosting-storage-places.md](../../proposals/hosting-storage-places.md) Section 9), but no text gives an end for a
  disk that does not come back.

### 10.2 New points

**N8 (important): no end for a place that does not come back.** Evidence: Section 10.1. Proposed change: (a) the
writer accepts `--not-storage-place <name>` for a place that is `missing`, with a second option that says that the
data is gone, and it then removes the place from each `storage.json`. An apply of such an application is then refused
with `place_changed`, and a removal with `volumes` true checks and deletes only the places that stay. (b) The removal
does not check the media place, because it deletes nothing there; it removes the media place from `storage.json` with
the record. Add (a) as a difference for the operator, because it changes the rule of the design for a missing place.

**N9 (minor): the hub rule is a change of the built hub and of K1.** Line 1200 says that `queueApplicationRemove` with
`volumes` true "stays permitted". The built hub deletes the machine binding after a removal with `volumes` false that
ends `done`, and refuses a later removal with `CONFLICT` (H182). For an application with places this text changes that
rule. The K1 file `h327-k1.graphql` does not name the change. Also, after a failed first apply that the program
cleaned, the machine has no `storage.json`, so its removal gives no `keptFolders` (K1: null for an application with no
place). Proposed change: K1 names the change of `queueApplicationRemove` for an application with places, and the hub
drops the places when `keptFolders` is null or 0.

**N10 (minor): two small exactness points.** (a) The clean of a first apply at the start of the program: when a place
fails rule 8 (a boot with the disk not mounted), the text still says "then it deletes `storage.json`". It should keep
the record with the state `first` for a place that fails, so that a later start or item tries again, as the removal
keeps the places of kept folders. (b) Between items, the claim can use "its last read for the same mount identifier"
(line 619). Linux can give a freed mount identifier to a new mount, so the claim can show `ok` for a different disk at
the same mount point until the next item. Each item reads the identity again, so no item uses the wrong disk. Name
this in "What this does not protect", or also compare the field `major:minor`.

### 10.3 Final verdict

**Ready for the ruling of the operator on one condition: N8 changes first, or the ruling accepts N8 as a named limit
with the change in H327 b.**

- N1 and C8 are closed. Each residue of Section 9 and N3 to N7 are closed.
- N2 is closed for a disk that can come back. For a disk or a NAS that does not come back, the administrator can never
  remove the place or clear the record without a deletion by hand (N8). The change is short, but it changes a rule of
  the design, so the operator must see it.
- N9 and N10 are minor. They can change in the same pass or in H327 b.
- The operator must know at the ruling the two narrowings of OD-HOST-132 B (differences 26 and 30), and that C10 holds
  against `d0f2d994a` of `hosted/runtipi-apply`, which is not pushed.

## 11. Confirmation after d73f0e92a

The writer answered N8 to N10 in commit `d73f0e92a`. The reviewer read `git diff c28bd041b..d73f0e92a` only.

### 11.1 The state of each point

| Point | State | Evidence |
| --- | --- | --- |
| N8 | Closed | K10 6.4.2 (line 661): `--not-storage-place <name> --data-gone`, only for a place that breaks rule 1 or rule 8. The writer removes the place from each `storage.json` under the lock of the items, deletes no folder and no file, and removes the name. Then an apply is refused with `place_changed`, a removal with `volumes` true checks and deletes only the places that stay, and a copy with folders in that place is not of the kept version. K10 6.4.8: the removal does not check the media place and removes it from the record. Differences 31 and 32 say this for the operator. Thus each case of Section 10.1 now has an end: a disk that comes back (mount it), a disk that does not (`--data-gone`), and a NAS that is gone (no check). A place that is `ok` but whose application no hub knows can also reach the end: the administrator unmounts the disk, which breaks rule 8, and gives `--data-gone`. |
| N9 | Closed | The K1 file names the change of `queueApplicationRemove`: for an application with places the hub keeps the binding after the three ends of K10 6.4.8 and accepts a later removal with `volumes` true; the `CONFLICT` of the built hub (H182) stays for an application with no places. K10 6.4.8 (line 1229) says the same. A program of this version always sends `keptFolders` with `volumes` true, 0 also with no `storage.json` (K10 7), and the hub drops the places and the binding at 0 or null. |
| N10 | Closed | (a) K10 6.4.6 (line 1031): the clean deletes nothing for a place that breaks rules 1 to 8 or for a kept folder, and keeps `storage.json` with the state `first` for those places. (b) K10 6.4.2: the last read of the identity is used between items only for the same mount identifier and the same `major:minor`. The case that stays (a different file system at the same point with the same `major:minor`) is in "What this does not protect" (line 725): the claim can show `ok` until the next item that names the place, and each item, the probe and the worker read the identity again. That residual is exact and bounded. |

**Can `--data-gone` delete data, or skip a check that should hold?** No.

- It deletes no folder and no file. If the disk comes back later, its folders stay, with no record. No item deletes a
  folder that no record names, and the removal of the Docker volume of that place deletes only `_data` in the engine
  (fact D3, Y4).
- It skips no check that protects data. A forgotten place is never written again: each apply that names it is refused,
  the way back refuses its copy, and a removal does not walk it. The checks of the places that stay do not change.
- The writer accepts it only for rule 1 or rule 8, not for rules 2 to 7. A place that becomes writable by others
  (rule 5) is a fault of security, and `--data-gone` cannot hide it.

**Can a hostile program of the daemon's user trigger it?** No, and that holds. Each setting of K10 6.4.2 is in a file
that the identifier 0 owns, and only the administrator writes it: "The hub cannot set one, the daemon cannot, and a
request on the socket cannot (SF-007, SF-018)". `storage.json` is in the folder that only the user of the applications
program (root on a system engine) can reach, and rule 9 permits places only on a system engine. Such a program can at
most make a place `missing` where it can unmount the disk (for example a removable disk that it mounted itself through
udisks). That stops the applications that use the place, but it does not forget their data. The only remaining way is
the general risk of an administrator account that the program can use through `sudo`, which is the same for each
setting.

### 11.2 New points

- **N11 (minor): the sentence of the writer does not say what stays after it.** The applications that it names can
  then only be removed: the hub still gives the forgotten place, so each apply ends `place_changed`, also for the
  volumes in their other places. The forget cannot be undone. Proposed change, short: "Anima forgets the data of
  <applications> in <name>. It deletes nothing there. These applications can then only be removed."
- **N12 (minor): the word `missing`.** In the claim, `missing` means a break of any rule (Section 4), but
  `--data-gone` accepts rules 1 and 8 only. Write "only for a place that breaks rule 1 or rule 8", without "that is
  `missing`".

Both can change in the same pass or in H327 b.

### 11.3 Final verdict

**Ready for the ruling of the operator.** Each finding (C1 to C14) and each point (N1 to N10) is closed. N11 and N12
are minor wording. At the ruling the operator decides differences 31 and 32 (the forget of a disk that does not come
back, and no check of the media place at a removal). The operator must also know the two narrowings of OD-HOST-132 B
(differences 26 and 30). C10 holds against `d0f2d994a` of `hosted/runtipi-apply`, which is not pushed. The branch
that merges second writes one merged text, and a reviewer reads it.
