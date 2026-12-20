# Record: design review of storage places and the media place (task H326)

| Item | Value |
| --- | --- |
| Document | The read of [hosting-storage-places.md](../../proposals/hosting-storage-places.md) (version 1, task H326, HOST-074) by a reviewer separate from its writer, as item 5 of R-NEW-runtipi and CON-001 ask for a change of K10. It adds no requirement (PLN-010). |
| Version | 1 |
| Date | 2026-12-20 |
| Status | Review done. Verdict: accept after the listed changes (Section 5). The design file is not changed. The open decisions stay rows OD-HOST-129 to OD-HOST-133 of the plan; Section 4 gives the view of the reviewer on each. |
| Reviewed at | Branch `hosted/runtipi-designs` at `59ed1ca89` |
| Scope | The design text, its proposed K10 text (its Section 10), and the contracts and rules that it names. No code, no Docker command, no contract change. Docker facts come from the source of Docker and Compose, with the URL of each. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Result in short

- **Storage places are sound in their main line.** The hub names a place, never a path. The program makes each path
  from its settings, the UUID and the volume name. Only the administrator, root and the program user can write a
  place and each folder above it, and no container can reach `<place>/<application>/volumes/`: a container sees
  `volumes/<volume>` only as the root of its own mount, which it cannot rename. Thus the link and race attacks on a
  storage place need a privileged user. The claim holds names and bytes only.
- **The media place re-opens SF-016.** Its keys below `all` mount a sub-folder that a different running container
  (the one that mounts `all` or `library`) can replace with a symbolic link. Docker follows the link at the next start
  of the application that mounts that key, also at a boot, with no check of the program. This is a blocker (F1).
- **The check after `up --no-start` refuses most entries.** Docker copies the owner and the mode of the folder of the
  image into an empty volume at the creation of the container, and many entrypoints change them again. The recorded
  owner and mode of `volumes/<volume>` thus change at the first apply. This is a blocker (F2).
- **Seven points of the text conflict with a contract or with a fact of Docker** (F3 to F11): the work type of an
  override, the engines that an override supports, the paths that already reach the hub, the device number, the boot,
  the root folder of the media place, SELinux, the removal and the copy across file systems.

## 2. What was read

- The design, all sections.
- K10 [work-route.md](../../../contracts/work-route.md): Sections 6.4.1, 6.4.2, 6.4.4 to 6.4.6, 6.4.8, 6.4.12, 7 (the
  amendment R-819), 15.3.
- [catalogue-overrides.md](../../../contracts/catalogue-overrides.md) (version 1, R-856), all sections.
- K1 [schema.graphql](../../../contracts/schema.graphql): `ContainerMount`, `ContainerDetail`, `Mount`, `Drive`,
  `StorageReport`.
- [security-findings.md](../../security-findings.md): SF-016. [rulings.md](../../rulings.md): R-054, R-226, R-236,
  R-246, R-658, R-819, R-856, R-NEW-runtipi.
- [h182-storage-safety.md](h182-storage-safety.md) (OD-HOST-104). The entry [sonarr](../../../crates/catalogue/entries/sonarr/entry.json)
  and the entry `immich` (its volume `pgdata` at `/var/lib/postgresql/data`).
- The Docker and Compose source at the URLs of Section 3.

## 3. Docker facts that the findings use

| No. | Fact | Source |
| --- | --- | --- |
| X1 | At the creation of a container, the engine copies the content of the folder of the image into a volume of the type `volume` when the mount asks for a copy (the default) and the volume folder is empty. It has no check of the driver or of the options, so a local volume with `type: none` and `o: bind` gets the copy too. The copy changes the mode of the existing root folder of the volume and copies the owner and the times of the folder of the image to it. | `CopyImagePathContent` and `copyExistingContents` in [container_unix.go](https://github.com/moby/moby/blob/master/daemon/container/container_unix.go); `populateVolumes` in [create_unix.go](https://github.com/moby/moby/blob/master/daemon/create_unix.go); `copyDirectory` (the `os.Chmod` of an existing destination, then `copyFileInfo` of the root) in [continuity fs/copy.go](https://github.com/containerd/continuity/blob/main/fs/copy.go) |
| X2 | The entrypoint of the PostgreSQL image runs `chmod 00700 "$PGDATA"` and `find "$PGDATA" \! -user postgres -exec chown postgres '{}' +`, which includes the folder itself. | [docker-entrypoint.sh](https://github.com/docker-library/postgres/blob/master/docker-entrypoint.sh) |
| X3 | The engine computes no size for a local volume that has options, and `docker volume prune` skips such a volume. | `LocalVolumesSize` and `Prune` in [service.go](https://github.com/moby/moby/blob/master/daemon/volume/service/service.go) |
| X4 | `docker volume rm` of a local volume refuses a volume with active mounts, unmounts it, and then removes its `_data` folder below the root of the engine. It never removes the `device` folder. The count of active mounts is held in memory. | `Remove` in [local.go](https://github.com/moby/moby/blob/master/daemon/volume/local/local.go) |
| X5 | For `volume.subpath` (Engine 26 and later) the engine opens each part of the sub-path with `openat2` or an `openat` loop, refuses each symbolic link, and mounts the opened file, so a later swap of a link has no effect. | `Join` and `safeOpenFd` in [safepath/join_linux.go](https://github.com/moby/moby/blob/master/daemon/volume/safepath/join_linux.go); [Mount a volume subdirectory](https://docs.docker.com/engine/storage/volumes/#mount-a-volume-subdirectory) |
| X6 | When an existing volume has a Compose config hash that is not the hash of the file, Compose asks "Recreate (data will be lost)?" with the default no, and recreates it with no question when the volume has `x-disposable: true`. | `reconcile.go` of [docker/compose at 051fa5e](https://github.com/docker/compose/blob/051fa5e1c71ba3e3e97d99b890c2620ef40b4f0c/pkg/compose/reconcile.go) |
| X7 | A container on a host with SELinux enforcing cannot use a bind source that has no container label. Docker relabels only with `:z` or `:Z`. | [Configure the SELinux label](https://docs.docker.com/engine/storage/bind-mounts/#configure-the-selinux-label); R-054 (SELinux stays off on the VPS because it breaks bind mounts) |
| X8 | btrfs gives each subvolume its own anonymous device number in `stat`, which is not the number of `/proc/<pid>/mountinfo`. NFS, CIFS and FUSE also get an anonymous device number at each mount. | [Red Hat bug 711881](https://bugzilla.redhat.com/show_bug.cgi?id=711881); [LWN 895444](https://lwn.net/Articles/895444/) |
| X9 | Rootless Docker maps the users of a container to subordinate IDs of the user. A file that a container writes belongs to such an ID on the host. | [Rootless mode](https://docs.docker.com/engine/security/rootless/) |

## 4. Findings

### F1 (blocker): the keys of the media place below `all` re-open SF-016

- **Finding.** Section 6.2 mounts `downloads`, `library` and `library/<name>` as separate bind sources, and Section 6.2
  gives `all` to Sonarr and Radarr. A container that mounts `all` sees `/data/library/tv` as a plain folder, not as a
  mount point. It can remove it and put a symbolic link to `/etc`, `/root` or the volume of a different application in
  its place. The next start of an application with the key `library/tv` (Jellyfin, or an application with a write
  mount) then mounts the target of the link: the engine follows a link in a bind source. The check of Section 5.4
  step 5 does not stop it: the running container can make the swap after the check, and at a boot Docker starts each
  container by its restart policy with no item and no check. The threat row 3 of Section 12 says that only privileged
  users can write each folder above; for the layout folders this is false (the containers, and the media owner with
  `2775`). The text also contradicts itself: Section 6.3 keeps rule 5 of Section 4.3 for the layout folders, and a
  folder that the media owner can write fails rule 5. Thus the program refuses each media place, or rule 5 does not
  hold there and the attack is open.
- **Evidence.** Design Sections 6.2, 6.3 and 12. SF-016 (High) is the same attack with `binds/`; K10 Section 6.4.5
  closed it only because no container can reach `binds/`.
- **Change.** In the first version, one key only: `all`, a bind of one folder that no container can rename (the root of
  its own mount, below a folder that only root can write), read-only for each application that only reads. Give the
  narrower keys later only as `volume.subpath` of a local bind volume of the media folder (X5), which the engine
  resolves with no link at each start. The final form may then write `subpath`; the file of the hub still may not.
  Add to Section 12 that each application with the media place can make links in it, and that no program of Anima
  follows a link in the media place (the count, a copy of OD-HOST-144).
- **Serves.** Predictable.

### F2 (blocker): the owner and the mode of `volumes/<volume>` change at the first apply

- **Finding.** Section 5.4 step 5 and the K10 text of Section 10.5 check, after `up --no-start`, that each recorded
  folder has the recorded owner and mode. X1 changes the owner and the mode of an empty `volumes/<volume>` to those of
  the folder of the image during `up --no-start`. X2 and the entrypoints of LinuxServer.io (`PUID`) change them again
  at each start. Thus the check gives `place_missing` at the first apply of each entry whose image has the target
  folder, and at the first update of Immich (`pgdata`).
- **Evidence.** Design Sections 5.4 (steps 3 and 5), 7 (row "Each folder") and 10.5. X1, X2.
- **Change.** Check the owner and the mode only of `<place>`, `<place>/<application>`, `volumes/` and `copies/`. For
  `volumes/<volume>` check only: a folder, no link, the recorded inode, opened from the checked parent with
  `O_NOFOLLOW | O_DIRECTORY`. Make D1 also record the owner and the mode after `up --no-start`.
- **Serves.** Predictable.

### F3 (important): storage places on an engine of a user cannot work, and no override can choose them

- **Finding.** Rule 8 of Section 4.3 refuses places only on an engine in a virtual machine. On rootless Docker each file
  that a container writes belongs to a subordinate ID (X9). The program runs as the user there, so it cannot count the
  bytes of Section 5.4 step 6, nor delete `<place>/<application>` at a removal (Section 9). Also, version 1 of the
  overrides contract supports only "a reviewed rootful Linux system Docker profile with Engine 28 or later", and
  "Hosted review remains blocked". A place on a different engine is thus a setting that no item can use.
- **Evidence.** Design Sections 4.3, 5.4, 9 and 13 (D2). [catalogue-overrides.md](../../../contracts/catalogue-overrides.md),
  "Admission, approval and worker recheck" and "Recipe, plan and receipt". K10 Section 6.4.1, the table of the two kinds of engine.
- **Change.** The writer refuses each place on each engine of a user in the first version. D2 tries rootless Docker
  later, with the count and the removal. The plan of H75 says that a hosted hub cannot choose a place while the hosted
  review stays blocked.
- **Serves.** Predictable.

### F4 (important): the place goes in the wrong work type

- **Finding.** Section 5.3 puts `storage` in `application_apply`, and Section 5.2 adds the place to the admission check.
  The overrides contract applies a reviewed override only with `catalogue_override_apply`, says "No fallback to
  `application_apply` or reinterpretation of any old work type is permitted", and says of the admission payload "No
  environment or volume value is sent".
- **Evidence.** Design Sections 5.2, 5.3 and 10.5. catalogue-overrides.md, "Admission, approval and worker recheck".
- **Change.** Version 2 of the overrides contract adds `storage` to the admission payload and to
  `catalogue_override_apply`; the probe checks that `<place>/<application>` is absent. A later `application_apply` (an
  update by a login) carries the recorded `storage` from the record of the receipt in the hub. The device revision of
  the plan digest holds the names and states of the places, not the bytes, so that the free space does not make each
  plan stale.
- **Serves.** Predictable; Composable (one apply path for an override).

### F5 (important): paths of the machine already reach the hub

- **Finding.** Section 1 says "no path of the machine reaches the hub", and the threat row "The hub learns the layout
  of the disks" says that the hub gets names and bytes only. Three reads give paths today: (1) the container detail of
  HOST-017 has `ContainerMount.source`, "The path on the device", which is the real path of each media bind; (2) the
  R-819 amendment sends up to 40 lines of the Docker output of a failed apply, and a failed mount names the `device`
  path or the bind source; (3) the metrics already report each mount point (`Mount.path`, MET-029) and the folders of
  `StorageReport`.
- **Evidence.** K1 `ContainerMount`, `Mount`, `StorageReport`; K10 Section 7, amendment R-819.
- **Change.** Write the rule as the security property that holds: "the hub never names a path; the program makes each
  path". In the R-819 `Output`, the program replaces each recorded path of a place with `place:<name>`, as it hides the
  values of the environment file. Either do the same in the container detail, or say that the detail shows the path.
  Correct the threat row.
- **Serves.** Predictable (names tell the truth).

### F6 (important): the device number of a file system is not stable

- **Finding.** Rule 7 of Section 4.3 compares the device number and the mount point with the recorded ones at each read.
  On btrfs the number of a subvolume in `stat` is not the number of `mountinfo`; NFS, CIFS and FUSE get a new anonymous
  number at each mount; a USB disk or an LVM volume can get a different number after a boot (X8). A place on such a
  file system becomes `missing` after a boot or a new mount, and each item of its applications is refused. OD-HOST-132
  B wants NFS for the media place. The inode of Section 5.4 step 3 is also not stable on FUSE without fixed inodes.
- **Evidence.** Design Sections 4.1, 4.3 (rule 7) and 5.4. X8.
- **Change.** Record the mount point, the type and, when the file system has one, its identity (the UUID of its source,
  or `f_fsid`). At each read, find the mount that holds the real path in `mountinfo` and check that it is the recorded
  mount point and not the root file system. Keep the inode check only for file systems with stable inodes; on the
  others, use the walk from the checked parent with no link (F2).
- **Serves.** Predictable.

### F7 (important): a boot with a disk that is not mounted starts the media applications on the system disk

- **Finding.** Section 12 says that a disk that goes away is "not detected until the next item". At a boot Docker starts
  the containers by their restart policy with no item. A placed volume is safe: its `device` folder is absent on an
  empty mount point, so its mount fails. The key `all` binds the media folder itself. When the administrator names the
  mount point itself (`/mnt/hdd`), the empty folder is there, and qBittorrent writes downloads to the system disk.
- **Evidence.** Design Sections 4.2, 4.3 (rule 7), 6.2 and 12 (row 4).
- **Change.** The writer refuses a place or a media place whose real path is a mount point, and asks for a folder below
  it. Keep `bind.create_host_path: false` (Section 5.4 step 4), so that an absent source fails the start, and add a D
  test that a boot with the disk not mounted starts no media container.
- **Serves.** Predictable.

### F8 (important): the key `all` mounts a folder that the containers cannot enter

- **Finding.** Section 6.3 gives the named folder of the media place to the program user with the mode `0700`, and
  Section 6.2 mounts that folder at `/data` for `all`. In the container the root of the mount keeps that owner and mode,
  so Sonarr and Radarr, which run as `PUID` 1000, cannot list or enter `/data`.
- **Evidence.** Design Sections 6.1 to 6.3.
- **Change.** Put the layout below `<media place>/data`, which belongs to the media owner with `2775`, and mount that
  folder for `all`. The named folder stays `0700` and owned by root (or `0750` under OD-HOST-133 B), so that no user of
  the machine reaches a file of the layout and no setuid file is reachable.
- **Serves.** Predictable.

### F9 (important): SELinux stops each place

- **Finding.** On a host with SELinux enforcing, a container cannot read a bind source or a bind volume folder that has
  no container label (X7). K10 Section 6.4.4 permits no `:z`. A named volume of today is below the folder of the
  engine, which has a label that containers can use. R-054 already records that SELinux breaks bind mounts.
- **Evidence.** X7; R-054; K10 Section 6.4.4.
- **Change.** In the first version the writer refuses a place when SELinux is enforcing, with a named reason. A later
  version can set the label `container_file_t` once with the writer (a file context rule and `restorecon`), never a
  relabel at each start. The profile `docker-default` of AppArmor needs no change.
- **Serves.** Predictable.

### F10 (important): the removal can cross into a different file system, and it has no rule for a missing place

- **Finding.** Section 9 deletes `<place>/<application>` and follows no link, but a mount below it (made by the
  administrator, or a stale mount) is not a link. Section 9 does not check the recorded device and inode of
  `<place>/<application>` before the delete. It does not say what happens when the place is `missing` at the removal:
  the records then lose the place, and the data on the disk that comes back has no owner. The count of Section 5.4
  step 6 can also cross a mount.
- **Evidence.** Design Sections 5.4 step 6, 9 and 10.6. X4.
- **Change.** The delete and the count stay on one file system, walk from opened folders (`unlinkat`, no link), and
  check the recorded identity of `<place>/<application>` first. A removal with `volumes` true of an application whose
  place is `missing` is refused with `place_missing`, and the records keep the place. D3 also tries a restart of the
  engine while a container uses the volume (with and without live restore), and `docker system prune --volumes` (X3 says
  that prune skips such a volume).
- **Serves.** Predictable.

### F11 (important): the copy before an update cannot replace its parts in one rename

- **Finding.** K10 Section 6.4.6 makes the copy beside the old one and then "replaces, in one rename, the old copy,
  `copies.json` and the kept Compose file". With OD-HOST-129 A or C the copy of each placed volume is in its own place,
  on a different file system. A rename across file systems fails (`EXDEV`), and one rename cannot switch folders in
  several file systems. HOST-054 (R-658) also says that the copy goes into `copies/` of the folder of the application.
- **Evidence.** Design Sections 8.1 and 10.5; K10 Section 6.4.6; HOST-054 in
  [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md);
  [rename(2)](https://man7.org/linux/man-pages/man2/rename.2.html).
- **Change.** Write each copy in a folder of its generation (`copies/<generation>/<volume>`) in each place.
  `copies.json` in the folder of the application names the generation and is the one rename that commits the copy.
  Delete the old generations after that rename. Name HOST-054 as changed in OD-HOST-129.
- **Serves.** Predictable.

### F12 (minor): the check of `name_taken` reads one option only

- **Finding.** Section 5.4 step 5 compares the driver and the option `device`. A volume made before the first apply with
  `type=tmpfs` and the same `device` text passes, and the data of the application is then in memory. Compose also asks
  to recreate a volume whose config hash differs (X6).
- **Evidence.** Design Section 5.4 step 5; X6;
  [docker volume create, driver options](https://docs.docker.com/reference/cli/docker/volume/create/#driver-specific-options).
- **Change.** Compare the whole option map (`type` `none`, `o` `bind`, `device`, and no other option) and the driver.
  The program never passes `--yes` to Compose, and the final form never has `x-disposable`. Add both to the D tests.

### F13 (minor): the recipe already has a list of volumes

- **Finding.** Section 5.1 adds a new map `storage` keyed by the volume name. Each entry already has `anima.volumes`, a
  list of objects with `volume` and `copy` (for example the entry `sonarr`).
- **Evidence.** [sonarr/entry.json](../../../crates/catalogue/entries/sonarr/entry.json).
- **Change.** Add `place` and `media` to the objects of `anima.volumes`, so that one object owns each fact of a volume.
- **Serves.** Domain-based; Composable.

### F14 (minor): the count before an update walks each file of a library

- **Finding.** Section 5.4 step 6 counts the bytes of each placed volume before each update. For a photo library with a
  million files that walk can take minutes inside the 1,800 seconds of an apply, for a volume that OD-HOST-129 C does
  not copy.
- **Change.** Skip the count for a volume that the copy leaves out (the kinds `cache` and `media`), and give the count a
  time limit with its own cause.

### F15 (minor): the media owner can be root

- **Finding.** Section 4.2 takes any `--media-owner`, and the owner of the named folder when the option is absent (often
  root). LinuxServer.io images then run as root, and each file of the library belongs to root.
- **Change.** The writer refuses the identifier 0 as the media owner, and says when the owner is an account that can
  sign in.

## 5. The open decisions of the design

| Decision | Recommendation of the design | View of the reviewer |
| --- | --- | --- |
| OD-HOST-129 | C: the copy in the place, and a kind `media` that the copy before an update leaves out | Agree, with F11. The row must also name HOST-054 (R-658) as changed, because HOST-054 names `copies/` of the folder of the application and lists the kinds that are not copied. |
| OD-HOST-130 | B: the administrator names the owner, the hub fills `PUID` and `PGID` | Agree, with F15 and the layout of F8. |
| OD-HOST-131 | A: no move in this version | Agree. A move is a switch of live data, which H192 owns. |
| OD-HOST-132 | B: network file systems for `files`, `cache` and the media place | Agree only for the media place. Refuse storage places on a network file system in the first version: NFS with `root_squash` refuses a change of owner by root, so the copy of X1 fails and rule 4 cannot hold ([exports(5)](https://man7.org/linux/man-pages/man5/exports.5.html)); SMB with no Unix extensions sets the owner from its mount options; and F6 makes such a place `missing` after each mount. |
| OD-HOST-133 | B: `0750` for the group, only with `nosuid` and `nodev` | Agree, on the layout of F8: the group right is on the named folder, which no container can change. |

## 6. Verdict

Accept after the listed changes. F1 and F2 must change before the K10 text of Section 10 goes to its ruling (step
H327 a). F3 to F11 change that K10 text and version 2 of the overrides contract. F12 to F15 can change in H327 b to
H328. The storage places can be built before the media place: F1 and F8 change only the media place.

No finding goes to [security-findings.md](../../security-findings.md) before a ruling gives it a number. The reviewer
approved nothing and changed no contract.
