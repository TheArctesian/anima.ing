---
kind: Proposal
state: Draft
evidence: Version 2 (2026-12-20) is the design of task H326 of hosted-applications-plan.md for HOST-074 (R-NEW-runtipi approves HOST-074 for a design first). A reviewer separate from its writer read version 1 (docs/research/hosting/h326-design-review.md); version 2 answers each finding (Section 16). The K10 text of Section 10 is proposed, not contract (CON-001). Nothing is built. Its open decisions are OD-HOST-129 to OD-HOST-133 of the plan; they wait for the operator.
---

# Proposal: storage places for the volumes of applications (HOST-074, task H326)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 2. Date: 2026-12-20. Version 1 (2026-12-20) was the first form; version 2 has the changes of the review
([h326-design-review.md](../research/hosting/h326-design-review.md), Section 16).
From: task H326 of [hosted-applications-plan.md](../plans/hosted-applications-plan.md). R-NEW-runtipi approves
HOST-074 for a design first: "the build waits for the design and its review".
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it until the
decisions of Section 14 and the ruling of its K10 text (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use, row 4.9 of the [priority order](../plan/priorities.md) (hosted
applications). The plan that this proposal changes is [hosted-applications-plan.md](../plans/hosted-applications-plan.md)
(tasks H327 and H328).
Identifiers: no new requirement. HOST-074 is in the plan. OD-HOST-129 to OD-HOST-133 are rows of its open decisions.
Language: STE (design specification Section 0).
Source of the idea: Runtipi (runtipi/runtipi@939168f, GPL-3.0): a folder for the data of all applications, and one
tree for media that several applications share. This text takes the idea only. It copies no code, no file layout and
no text.

## 1. What this design is for

Today each application keeps its data in Docker named volumes on the disk of the engine. A person with a second
disk cannot put the photos of Immich or the library of Jellyfin there. The media entries also cannot work together:
Sonarr, qBittorrent and Jellyfin each have private volumes, so Sonarr never sees a finished download, and Jellyfin
never sees the files that Sonarr moved.

This design gives two things:

1. **Storage places.** The administrator names folders at the machine, each with a short name. A named volume of
   an application can go in one, by that name.
2. **The media place.** One folder of the machine with a fixed layout, which the media entries mount at `/data`. The
   removal of an application never deletes it.

The rule that holds each part together: the hub never names a path, and the applications program makes each path.
An item and a Compose file from the hub name a place only by its name. The claim of the places holds names and bytes
only. Section 4.5 lists the reports that still carry a path to the hub, and what this design does with each.

This design does not cover a change of the place of a volume after the install (OD-HOST-131), a volume on a
different machine, a snapshot of a file system, or a place on an engine of a user (Section 4.3, rule 9).

## 2. What exists

| Part | Today | Where |
| --- | --- | --- |
| Settings at the machine | One file that the identifier 0 owns. Only the settings writer `anima-hosting-settings` changes it. "Graphics processors" is the newest row | K10 Section 6.4.2 |
| Volumes in a file from the hub | A top-level volume has no member. A service mounts a volume of the file, or a bind `binds/<name>` of the application | K10 Section 6.4.4 |
| The folders of an application | `files/`, `binds/<name>`, `copies/`, below one folder that only the user of the program reaches | K10 Section 6.4.5 |
| The copy before an update | `docker container cp` of each mount into `copies/`, then one rename of the old copy, `copies.json` and the kept Compose file. The disk check uses the free disk of the folder of the application | K10 Section 6.4.6 (version 0.6, task H61, not built); HOST-054 (R-658) |
| Overrides of a recipe | Ports and environment values only. "No volume slot or choice is accepted". Only `catalogue_override_apply` applies a reviewed override. Only a reviewed rootful Linux system Docker profile, Engine 28 or later, is supported, and the hosted review stays blocked | [catalogue-overrides.md](../../contracts/catalogue-overrides.md), R-856 |
| Identity at attachment | Docker gives a volume no identifier but its name. Compose uses a volume of that name that exists | [H182 record](../research/hosting/h182-storage-safety.md), OD-HOST-104 |
| The volumes of an entry | `anima.volumes` of `entry.json`: a list of objects with `volume` and `copy` (the kind of copy) | for example `crates/catalogue/entries/sonarr/entry.json` |
| The media entries | Sonarr has `config`, `tv`, `downloads`. qBittorrent has `config`, `downloads`. Jellyfin has `data-tvshows`, `data-movies`. Each is private | `crates/catalogue/entries/` |
| The kinds of copy | `files`, `sqlite`, `postgresql`, `cache` for each top-level volume | Section 13.4 of [hosted-applications-stage-2.md](hosted-applications-stage-2.md) |
| Paths that reach the hub today | The source of each mount in the detail of a container (`ContainerMount.source`), the end of the Docker output of a failed apply (R-819), the mount points of the drives (MET-029) | K1 [schema.graphql](../../contracts/schema.graphql); K10 Section 7 |

R-816 (1) already permits typed named-volume overrides in H75 "where the recipe allows them". This design is the
form of that override.

## 3. The design in short

- The administrator adds a storage place with `anima-hosting-settings --storage-place hdd /mnt/hdd/anima`. The
  writer checks the folder, resolves it to its real path and records the mount that holds it. A mount point itself,
  a network file system, an engine of a user and a host with SELinux enforcing are refused in the first version.
- The daemon reports each storage place in the claim: its name, its state, its free and total bytes. It reports no
  path.
- A volume object of `anima.volumes` in a recipe says whether the volume may go in a storage place, and whether it
  is the media volume of the entry.
- A person chooses the place of a volume in the plan of H75 (the override `VOLUME_PLACE`, catalogue overrides
  version 2), with the same review as each override. The default is the place of today: the disk of the engine.
- `catalogue_override_apply` names, for each such volume, the name of the storage place, or the media place. It
  names no path. Each later `application_apply` of that application carries the recorded places.
- The applications program makes `<place>/<application>/volumes/<volume>` and writes, in the final form only, a
  volume of the driver `local` whose options bind it to that folder. For the media place it writes a bind mount of
  `<media place>/data` at `/data`.
- After `up --no-start` and before each start, the program checks each place again: the mount that holds it, the
  owner and the rights of the folders that no container can change, and each folder by its inode with no link.
- A removal with `volumes` true deletes the folders of the application in its storage places, on their own file
  system only. No item ever deletes a folder or a file of the media place.

## 4. The setting at the machine

### 4.1 A storage place

The administrator adds, changes and removes a storage place with the settings writer, which runs as the
administrator, as for each setting of K10 Section 6.4.2:

```sh
sudo anima-hosting-settings --storage-place hdd /mnt/hdd/anima
sudo anima-hosting-settings --not-storage-place hdd
```

- The name has 1 to 32 characters of `a-z`, `0-9` and `-`, and starts with a letter. `default` and `media` are not
  names of a storage place. A machine has at most 16 storage places.
- The folder must exist. The writer makes no folder of the administrator.
- The folder must not be a mount point. The writer asks for a folder below it: "Name a folder on the disk, for
  example /mnt/hdd/anima, not /mnt/hdd." When the disk is not mounted, that folder is then absent, and nothing can
  write to the empty mount point by mistake.
- The writer records the real path, and the mount that holds it: its mount point (from `/proc/self/mountinfo`), the
  type of its file system, and, when the file system has one, its identity (the UUID of its source, or `f_fsid` of
  `statfs`). It does not record a device number: a device number of btrfs, NFS, CIFS, FUSE, a USB disk or an LVM
  volume can change at a new mount or a boot.
- The writer refuses `--not-storage-place` while the records of the applications program name the place for an
  application. It lists those applications. The administrator removes each first, with its volumes, or keeps the
  place.
- A change of the folder of a name is a removal and an add. It is refused for the same reason.

### 4.2 The media place

```sh
sudo anima-hosting-settings --media-place /mnt/hdd/media --media-owner 1000:1000
sudo anima-hosting-settings --not-media-place
```

- A machine has at most one media place. Its name in the claim is `media`.
- The folder that the administrator named obeys the rules of a storage place (Section 4.3), with one exception for
  its rights (OD-HOST-133). It holds one folder, `data`, and the layout below it (Section 6.1).
- `--media-owner` gives the user and the group that own `data` and the layout (OD-HOST-130). Without it, the writer
  takes the owner and the group of the folder that the administrator named, when that owner is not the identifier 0.
- The writer refuses the identifier 0 as the media owner: the images of LinuxServer.io would then run as root, and
  each file of the library would belong to root. It says when the owner is an account that can sign in (an account
  with a shell that is not `nologin` or `false`): "The files of the library will belong to <name>."
- The writer makes `data` and each folder of the layout that is absent, with the media owner and the mode `2775`. It
  keeps each that exists, with its files, and sets no owner on a file. On a network file system where it cannot set
  the owner (NFS with `root_squash`), it refuses and names the folders that the administrator must make.
- The writer refuses `--not-media-place` while the records of the applications program name the media place for an
  application. `--not-media-place` removes the setting only. It never deletes a folder or a file.

### 4.3 What the writer checks, and what the program checks again

The settings writer checks these when it writes. The applications program checks each again when it reads the
settings file, after `up --no-start`, and before each item that names the place. A place that fails a check is
reported as `missing` (Section 4.4), and each item that names it is refused with `place_missing`.

1. The real path is a folder.
2. The real path is not `/`. It is not at or below `/proc`, `/sys`, `/dev`, `/run`, `/boot`, `/etc`, `/usr`,
   `/bin`, `/sbin`, `/lib`, `/lib64`, `/root`, `/var/lib/docker` or `/var/lib/containerd`. The program also refuses
   a place at or below the data folder of the engine, as the engine gives it (the writer starts no program of
   Docker, so only the program can read it).
3. It is not at or below the folder of the applications (K10 Section 6.4.5), the folder of the settings, the
   folder of the socket of the program, or the home folder of the accepted user of the daemon. It is not at,
   below or above a different storage place or the media place.
4. Its owner is the user that the applications program runs as.
5. Neither it nor a folder above it can be written by a user who is not the identifier 0, an administrator
   account or the user that the program runs as. "Can be written" is decided as in K10 Section 6.4.1 (SF-035).
6. It gives no right to the group or to others: the mode bits and the access list. The media place: OD-HOST-133.
7. It is not a mount point.
8. The mount that holds the real path in `mountinfo` is the recorded one: the same mount point, the same type and,
   when one was recorded, the same identity. A place that was recorded on a file system that is not the root file
   system is `missing` when the root file system now holds its path.
9. The engine is a system engine on Linux (K10 Section 6.4.1). The first version refuses each place on an engine of
   a user: on rootless Docker each file that a container writes belongs to a subordinate identifier, so the program
   cannot count or delete it, and on Docker Desktop the engine is in a virtual machine. Version 1 of the overrides
   also supports only a system engine. Fact D2 of Section 13 tries rootless Docker later.
10. SELinux is not enforcing on the host. With SELinux enforcing, a container cannot use a bind source that has no
    container label, and K10 Section 6.4.4 permits no relabel (`:z`). The writer says: "Storage places do not work
    with SELinux enforcing in this version." A later version can set the label `container_file_t` one time with the
    writer (a file context rule and `restorecon`), never a relabel at each start.
11. A storage place is not on a network file system (OD-HOST-132). The media place may be.

The type of the file system decides `network` in the claim: true for `nfs`, `nfs4`, `cifs`, `smb3`, `9p` and each
type that starts with `fuse.`.

### 4.4 What the claim reports

The daemon gets the list from the applications program on its socket, in the same poll that makes `applications`
`on`, as for `graphicsProcessors` (K10 Section 4, version 0.12). Example:

```json
"storagePlaces": [
  { "name": "hdd", "state": "ok", "freeBytes": 1990000000000, "totalBytes": 4000000000000, "network": false },
  { "name": "media", "state": "ok", "freeBytes": 1990000000000, "totalBytes": 4000000000000, "network": false,
    "owner": { "user": 1000, "group": 1000 } },
  { "name": "usb", "state": "missing" }
]
```

- `freeBytes` is the space that the file system gives to a user that is not the identifier 0 (`f_bavail` of
  `statvfs`). `totalBytes` is the size of the file system.
- `owner` is only on the media place. The hub uses it to fill the variables of a recipe (Section 6.3).
- A place with `state` `missing` has no other member than `name`.
- The hub shows the names and the numbers. The claim holds no path, no device name and no mount point.

### 4.5 Paths that reach the hub by other reports

| Report | What it carries today | What this design does |
| --- | --- | --- |
| The detail of a container (HOST-017, `ContainerMount.source`) | The path on the device of each mount | The machine reports the source of a mount in a storage place as `place:<name>/<application>/volumes/<volume>`, and of the media place as `place:media/data`. The path above the place does not reach the hub |
| The output of a failed apply (R-819, 40 lines at most) | Lines of Docker, which can name the `device` path or a bind source | The program replaces each recorded path of a place with `place:<name>`, as it hides the values of the environment file |
| The drives of a machine (MET-029, `StorageReport`) | The mount points of the drives | No change. The hub can know that a disk is mounted at `/mnt/hdd`; it never learns which folder is a place |

The security property is thus: the hub never names a path, and no report tells it which folder is a place.

## 5. A volume of an application in a storage place

### 5.1 In the recipe

Each object of `anima.volumes` in `entry.json` gets two optional members, so that one object owns each fact of a
volume:

```json
"volumes": [
  { "volume": "config", "copy": "sqlite" },
  { "volume": "library", "copy": "files", "place": true },
  { "volume": "media", "copy": "files", "media": "all" }
]
```

- `place` true: the person may put the volume in a storage place.
- `media` `all`: the volume is the media volume of the entry. Each mount of it in `compose.yaml` must have the target
  `/data`. With no choice of the person it stays a private named volume on the disk of the engine. `all` is the only
  value in the first version (Section 6.2).
- A volume with no `place` and no `media` stays on the disk of the engine. A volume of the kind `postgresql` or
  `sqlite` can have `place` true.
- The static test refuses a `place` or `media` on a volume that the file does not have, a `media` value that is not
  `all`, more than one media volume, and a media volume that is mounted at a target that is not `/data`.

### 5.2 In the catalogue override (task H75)

[catalogue-overrides.md](../../contracts/catalogue-overrides.md) gets version 2 with a new slot kind,
`VOLUME_PLACE`:

- The manifest declares the slot from `anima.volumes` of the recipe: the volume, its kind of copy, and whether it is
  the media volume.
- The values are `default` (the disk of the engine), the name of a storage place that the newest claim of the
  device reports with `state` `ok`, or `media` for the media volume when the claim reports the media place.
- The plan names the place of each volume. The device revision that the plan digest binds includes the names and
  the states of the places. It does not include the bytes, so that the free space does not make each plan stale. A
  change of a name or a state makes the person prepare the plan again.
- The admission payload (`application_admission`) gets the member `storage` of Section 5.3. The probe at the machine
  checks each placed volume: the place passes the checks of Section 4.3, and `<place>/<application>` does not exist.
  Version 1 says "No environment or volume value is sent"; version 2 changes that sentence for `storage` only.
- `catalogue_override_apply` gets the member `storage`. It is the one item that gives an application its first
  places. Version 1 says "No fallback to `application_apply`"; this stays.
- The plan shows, for the media place: "Shares the media place. The application can read, change and delete each
  file of the media place." For a read-only mount: "… can read each file of the media place."
- Each other rule of the override stays: the grant `CATALOGUE_OVERRIDE_REQUEST`, the review in a separate signed-in
  browser with a fresh TOTP code, one use, and the refusal of a key or a tool that approves.
- An API key or an MCP tool that installs with no override gets the defaults: each volume on the disk of the
  engine (K10 Section 6.4.12).
- A hosted hub cannot choose a place while the hosted review of the overrides stays blocked. A machine of a hosted
  hub can set places, but the plan does not offer them until that review passes.

Version 1 refuses each recipe that has a volume, because a fresh Docker volume cannot be proved to belong to the
new installation (OD-HOST-104). A volume in a storage place has its own proof: the folder must be absent before the
first apply, and the program compares the whole definition of the Docker volume with what it wrote (Section 5.4,
step 5). Thus version 2 can admit a recipe whose volumes each have a place, or are the media volume in the media
place. A recipe with a volume that stays on the disk of the engine still waits for OD-HOST-104.

### 5.3 In the items

`catalogue_override_apply` and `application_apply` get the member `storage`:

```json
{
  "application": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e",
  "storage": {
    "library": { "place": "hdd", "kind": "files" },
    "media": { "media": "all" }
  }
}
```

- `place` is the name of a storage place. `kind` is the kind of copy of the volume in the recipe: `files`,
  `sqlite`, `postgresql`, `cache`, or `media` under OD-HOST-129 C.
- `media` `all` puts the volume in the media place.
- The items name no path, no device and no mount point.
- `catalogue_override_apply` gives the first places. Each later `application_apply` (an update by a login) carries
  the places that the hub recorded with the receipt of the override. An `application_apply` with `storage` for an
  application that has no recorded places, or with a place that is not the recorded one, is refused with
  `place_changed`. An item with no `storage` member for an application with no places is an item as today.

### 5.4 What the applications program does

At an apply:

1. **Check the member.** Each key names a top-level volume of the file. Each `place` names a storage place of the
   settings that passes Section 4.3. A `media` value is `all`, the media place is set and passes Section 4.3, and
   each mount of that volume has the target `/data`. Else the item is refused (Section 10.5).
2. **Fix the places at the first apply.** At the first apply of an application, the program records the place of
   each volume. A later apply must give the same place to each recorded volume (`place_changed`). A volume that a
   later version adds can get a place only through a new override (OD-HOST-131).
3. **Make the folders.** At the first apply, `<place>/<application>` must be absent (`name_taken`). The program
   makes `<place>/<application>`, `<place>/<application>/volumes`, `<place>/<application>/copies` and
   `<place>/<application>/volumes/<volume>`, each with the owner that the program runs as and the mode `0700`. It
   records the inode of each, on a file system whose inodes stay the same (not FUSE without fixed inodes).
4. **Write the final form.** For a volume in a storage place, the top-level volume gets `driver: local` and
   `driver_opts` with exactly `type: none`, `o: bind` and `device:` the real path of `volumes/<volume>`. For the
   media volume, the program writes no top-level volume: each mount of it becomes `type: bind` with `source` the real
   path of `<media place>/data`, the target `/data`, the same `read_only`, and `bind.create_host_path: false`, so
   that a source that is absent stops the start. The final form never has `x-disposable`, and the program never
   gives `--yes` to Compose. These members are only in the final form. The Compose file of the hub still has none
   (K10 Section 6.4.4).
5. **Create, then check, then start.** The program creates the containers with no start (`up --no-start`). For each
   volume in a storage place, it reads the volume from the engine: the driver must be `local`, and the options must
   be exactly `type` `none`, `o` `bind` and `device` the path that the program wrote, with no other option. Else
   `name_taken`: a volume of that name was there before (a `tmpfs` volume with the same `device` text fails too). The
   program then removes the containers of the attempt and no volume that it did not make. It then checks the
   folders again (step 6). Only then does it start the project.
6. **The check of the folders.** The engine copies the owner and the mode of the folder of the image into an empty
   volume, and many entrypoints change them again at each start. Thus the program checks the owner and the mode only
   of `<place>`, `<place>/<application>`, `volumes/` and `copies/`, which no container reaches. For
   `volumes/<volume>` it checks only: a folder, no link, and the recorded inode. It opens each folder from its checked
   parent with `O_NOFOLLOW | O_DIRECTORY`. For the media place, it checks the named folder by Section 4.3 and opens
   `data` from it in the same way.
7. **The disk check** of K10 Section 6.4.6 uses, for a volume in a storage place, the free bytes of the file system
   of that place and the bytes of `volumes/<volume>`. The program counts them itself, from opened folders, with no
   link and with no step into a different file system. It does not count a volume that the copy leaves out (the
   kinds `cache` and `media`). A count that takes more than 300 seconds ends the item with `limit_count`. The engine
   gives no size for such a volume, and `docker volume prune` skips it.

On an apply that is not the first, steps 5 and 6 check the folders that the program recorded. A folder that is
gone, or whose inode changed, is `place_missing`. The program does not make the folder again: a missing folder is
data that is gone, and the person must see it.

## 6. The media place

### 6.1 The fixed layout

```text
<media place>/          owner: the program user, mode 0700 (or 0750, OD-HOST-133)
  data/                 owner: the media owner, mode 2775; mounted at /data
    downloads/
      complete/
      incomplete/
      watch/
    library/
      movies/
      tv/
      music/
      books/
      audiobooks/
      podcasts/
      photos/
```

The layout is fixed in the applications program, not in a recipe and not in the hub. A new folder of the layout is
a change of K10.

### 6.2 One mount: `/data`

- In the first version an application mounts the media place only one way: `<media place>/data` at `/data`. Each
  application sees a file at the same path. A download client reports `/data/downloads/complete/x`, and Sonarr finds
  it there. No mapping of remote paths is needed.
- A download and its library folder are on one file system and in one mount, so Sonarr can make a hard link from
  `downloads/` into `library/` or move a file with one rename. A finished download takes no second copy of disk.
- The recipe sets `read_only` true for an application that only reads, for example Jellyfin.
- Example for task H328: qBittorrent, Sonarr and Radarr mount `/data`; Jellyfin mounts `/data` read-only.
- Why no narrower mount: a container that mounts `/data` sees `/data/library/tv` as a plain folder. It can replace it
  with a link to `/etc` or to the volume of a different application. A bind of `library/tv` for a second application
  would then follow that link at its next start, also at a boot with no check of the program (the attack of SF-016).
  `<media place>/data` cannot be replaced by a container: it is the root of its own mount, below a folder that only
  the program user can write.
- A later version can give narrower mounts (`downloads`, `library/tv`) only as `volume.subpath` (Engine 26 and
  later) of one local bind volume of `<media place>/data`. The engine opens each part of a sub-path with no link at
  each start. The final form may then write `subpath`; the file of the hub still may not.

### 6.3 The owner and the rights

- The folder that the administrator named belongs to the user that the program runs as, with the mode `0700`, or
  `0750` under OD-HOST-133. No container can change it.
- `data` and each folder of the layout belong to the media owner, with the mode `2775`: each file that an application
  makes takes the group of the folder. These folders are inside the mount of each media application, so each such
  application can change them. That is the cost of sharing (Section 12).
- Applications of LinuxServer.io take their user from `PUID` and `PGID`. The recipe names those variables with the
  member `anima.mediaOwner` of `entry.json` (`{ "user": "PUID", "group": "PGID" }`). When the person chooses the media
  place, the hub fills them from `owner` of the claim (OD-HOST-130). The recipe also sets `UMASK` to `002`.
- The program checks the named folder by Section 4.3 (rule 6 under OD-HOST-133), and `data` as a folder with no link
  that it opens from the named folder. It checks no owner or mode below `data`.

### 6.4 What never deletes it, and what never follows a link in it

- `application_remove` with `volumes` true never deletes a folder or a file of the media place. The media place is
  not a volume of the project and not a `binds/<name>`.
- `docker_prune` has no member for volumes, and a bind mount is not a volume.
- `--not-media-place` removes the setting and nothing else.
- A copy before an update (HOST-054) does not copy the media place: it is not the data of one application, and an
  update of one application does not change it.
- Each application that mounts the media place can make links in it. No program of Anima follows a link in the media
  place: not a count, not the copy of OD-HOST-144, not a check.

## 7. The checks at the machine, in one place

| Check | When | Cause when it fails |
| --- | --- | --- |
| The rules 1 to 11 of Section 4.3 | The writer writes; the program reads the settings | The writer refuses; the program reports the place `missing` |
| The rules 1 to 8 of Section 4.3 | After `up --no-start`, and before each item that names the place | `place_missing` |
| A first `storage` only from `catalogue_override_apply`; the same place for each recorded volume | Each apply | `place_changed` |
| The place exists; the media value is `all`; the target is `/data` | Each apply | `place_missing`; `file_not_permitted` with the rule `media_target` |
| `<place>/<application>` absent | The first apply | `name_taken` |
| The driver and the whole option map of each placed volume | After `up --no-start`, before the start | `name_taken` |
| Owner and mode of `<place>`, `<place>/<application>`, `volumes/`, `copies/`; each `volumes/<volume>` a folder with no link and the recorded inode | After `up --no-start`, before the start | `place_missing` |
| Free bytes of the place, minus the bytes to copy, above the own limit; the count within 300 seconds | Before the stop of an update | `limit_disk`; `limit_count` |
| The recorded identity of `<place>/<application>` | Before a removal with `volumes` true | `place_missing` |

## 8. Copies

### 8.1 The copy before an update (HOST-054, task H61)

A volume in a storage place is copied as each volume is, with a change of place, and each copy is in a folder of its
generation (OD-HOST-129, option A or C):

- The copy of a volume in a storage place goes to `<place>/<application>/copies/<generation>/<volume>`, on the same
  file system as its data. The copy of each other volume and bind goes to `copies/<generation>/<volume>` of the folder
  of the application, with the kept Compose file in `copies/<generation>/`.
- `copies.json` in `copies/` of the folder of the application names the generation and the folder of each copy. The
  program writes a new `copies.json` beside the old one and renames it over the old one. That one rename commits the
  copy. A rename cannot cross file systems, so the commit is never a rename of a folder of a place.
- After that rename, the program deletes the folders of the older generations in each place.
- The disk check reads the free bytes of the file system of each place.

This changes HOST-054 (R-658), which puts each copy in `copies/` of the folder of the application, and the sentence of
K10 Section 6.4.6 on the one rename. OD-HOST-129 names that change.

Without this, a library of 2 TB on a second disk would need 2 TB of free space on the system disk before each update,
and each update would fail with `limit_disk`. OD-HOST-129 also asks for a kind `media`: large files that an update
does not change, which the copy before an update leaves out (option C).

### 8.2 Copies at another site (task H331)

The scheduled copies of [hosting-scheduled-copies.md](hosting-scheduled-copies.md) read a volume in a storage place
as each other volume. The media place is not in the copy of one application. OD-HOST-144 asks whether it has a copy
set of its own.

## 9. Removal

- `application_remove` with `volumes` true: the program first checks the recorded identity of
  `<place>/<application>` (the mount of Section 4.3, rule 8, and the inode). After the engine removed the volumes,
  the program deletes `<place>/<application>` with each file in it, for each storage place that its records name.
- The delete walks from opened folders with `unlinkat`. It follows no link and removes a link as a link. It does not
  enter a folder on a different file system (a mount below `<place>/<application>`); it keeps such a folder and names
  it in the result.
- A local volume with the options of a bind keeps its folder when the engine removes it (Docker fact D3), so this
  step is the program's.
- A removal with `volumes` true of an application whose place is `missing` is refused with `place_missing`, and the
  records keep the place. The person mounts the disk, or removes the application with `volumes` false. The data on a
  disk that comes back thus keeps its owner in the records.
- `volumes` false keeps the folders, as it keeps each volume. The records keep the place, so a later purge can find
  them. (The H182 record, finding F5, says that the hub cannot queue that later purge today; this design does not
  change that.)
- The media place: Section 6.4.

## 10. The proposed text for contract K10

This is the proposed text of version 0.13 of [work-route.md](../../contracts/work-route.md), or of the next free
number at the merge. It is not contract. It needs a read by a reviewer separate from its writer, which
[h326-design-review.md](../research/hosting/h326-design-review.md) is for version 1 of this design, and a ruling
(CON-001; item 5 of R-NEW-runtipi).

### 10.1 Section 4, the claim: a new paragraph

**Storage places (version 0.13).** *Claim.*

- `Claim` gains the member `storagePlaces`: a list of at most 17 objects, one for each storage place and one for the
  media place of Section 6.4.2. Each has `name`, and `state` `ok` or `missing`. With `ok` it also has `freeBytes`,
  `totalBytes` (whole numbers of bytes) and `network` (a truth value). The media place has the name `media` and the
  member `owner`, `{ "user": <whole number>, "group": <whole number> }`.
- The daemon sends what the applications program answered on its socket in the same poll whose answer makes
  `applications` `on`, as for `graphicsProcessors`. The program answers only a request with the recorded pair while
  "Manage applications" is on. An older program refuses the message, and the daemon then sends no member.
- The hub reads the member of the newest committed claim of the device whose `applications` is `on`, for 30
  seconds. A device with no such claim has no storage place for the hub.
- The member never gives the machine a right. The machine checks each place again for each item (Section 6.4.5).
- The member holds no path, no device name and no mount point.

### 10.2 Section 6.4.2, the settings: two rows and one paragraph

New rows of the table:

| Setting | After the install | Meaning |
| --- | --- | --- |
| Storage places (version 0.13) | None | Folders of the machine, each with a name, in which a named volume of an application can be (Section 6.4.5). The administrator sets one with `anima-hosting-settings --storage-place <name> <folder>` and removes one with `--not-storage-place <name>`. The hub gets the names and the bytes only |
| Media place (version 0.13) | None | One folder whose folder `data`, with the fixed layout of Section 6.4.5, applications share at `/data`. The administrator sets it with `anima-hosting-settings --media-place <folder> [--media-owner <user>:<group>]` and removes it with `--not-media-place`. No item deletes a folder or a file in it |

New paragraph after "Public ports (version 0.8, R-828)":

**Storage places and the media place (version 0.13).**

- A name has 1 to 32 characters of `a-z`, `0-9` and `-` and starts with a letter. `default` and `media` are not the
  name of a storage place. There are at most 16 storage places.
- The writer refuses a folder that does not exist, and makes none. It records the real path, and the mount point, the
  type and, when the file system has one, the identity (the UUID of its source, or `f_fsid`) of the mount that holds
  it in `mountinfo`.
- The writer refuses, and the applications program at each read of the file reports as `missing`, a place whose
  real path: is not a folder; is `/`, or is at or below `/proc`, `/sys`, `/dev`, `/run`, `/boot`, `/etc`, `/usr`,
  `/bin`, `/sbin`, `/lib`, `/lib64`, `/root`, `/var/lib/docker` or `/var/lib/containerd`; is at or below the folder
  of the applications, the folder of the settings, the folder of the socket of the program or the home folder of the
  accepted user of the daemon; is at, below or above a different place; is a mount point; has an owner that is not
  the user that the applications program runs as; can be written, or has a folder above it that can be written, by a
  user who is not the identifier 0, an administrator account or the user that the program runs as (the rule of
  Section 6.4.1); gives a right to its group or to others; or is held by a mount that is not the recorded one (mount
  point, type, identity). The program also reports as `missing` a place at or below the data folder of the engine.
- The writer refuses each place on an engine of a user and when SELinux is enforcing on the host. It refuses a
  storage place on a file system of the type `nfs`, `nfs4`, `cifs`, `smb3` or `9p`, or of a type that starts with
  `fuse.`; for such a type `network` is true.
- The media place: its folder may give its group the rights to read and to enter under OD-HOST-133. It holds the
  folder `data` with the layout of Section 6.4.5; `data` and each folder of the layout belong to the media owner and
  have the mode `2775`. The writer makes each that is absent and keeps each that exists. It refuses the identifier 0
  as the media owner.
- The writer refuses `--not-storage-place` and `--not-media-place` while a record of the applications program names
  the place for an application, and names those applications.

*What this does not protect.* An application that mounts the media place can read, change and delete each file of
it, and can make links in it. A person who controls the hub can put the volume of an application of their choice in
a storage place, and fill that file system. Each program of the user of the daemon can ask for the same with no hub
(R-236).

### 10.3 Section 6.4.4, the rules of a file: one sentence in step 5

Added to step 5: "For a volume that the member `storage` of the item puts in a storage place, the top-level volume
of the final form has `driver: local` and `driver_opts` with exactly `type: none`, `o: bind` and `device:` the real
path of its folder (Section 6.4.5). For the volume that the member puts in the media place, the final form has no
top-level volume: each mount of that volume is `type: bind`, with the real path of `<media place>/data` as `source`,
the target `/data`, the same `read_only`, and `bind.create_host_path: false`. The final form never has
`x-disposable`, and the program never gives `--yes` to Compose. The Compose file of the hub has none of these
members."

### 10.4 Section 6.4.5, where the files are: two new list entries

- A storage place holds, for each application whose records name it, the folder `<place>/<application>`, with
  `volumes/<volume>` for each volume of that application in that place, and `copies/<generation>/<volume>` for its
  copies (HOST-054). `<application>` is the UUID of the application and `<volume>` the name of the volume in the file.
  The program makes each of these folders, with the owner that it runs as and the mode `0700`, and records the inode
  of each where the file system keeps inodes. Only an item of that application uses them.
- The media place holds the folder `data` with the layout: `downloads/complete`, `downloads/incomplete`,
  `downloads/watch`, `library/movies`, `library/tv`, `library/music`, `library/books`, `library/audiobooks`,
  `library/podcasts`, `library/photos`. An application mounts `data` at `/data`, and nothing else of the media place.
  No program of Anima follows a link below `data`.

### 10.5 Section 6.4.6 and Section 6.4.15: the member `storage`

Added after the list entry of `keep`, for `application_apply`, and to `catalogue_override_apply` of the overrides
version 2:

- The member `storage` is an object. Each key is the name of a top-level volume of the file. Each value is
  `{ "place": "<name>", "kind": "<kind>" }`, where `kind` is `files`, `sqlite`, `postgresql`, `cache` or `media`, or
  `{ "media": "all" }`. A missing member is `{}`.
- Only `catalogue_override_apply` gives an application its first places. An `application_apply` must give each
  recorded volume its recorded place, and no place to a volume with no record; else `place_changed`.
- The program refuses the item when a key is not a volume of the file (`file_not_permitted`, rule `storage_volume`);
  when a place is not set, or is `missing`, or the media place is not set (`place_missing`); and when a mount of the
  media volume has a target that is not `/data` (`file_not_permitted`, rule `media_target`).
- At the first apply `<place>/<application>` must be absent (`name_taken`). The program makes the folders of
  Section 6.4.5.
- The order of an apply becomes: get the two files and check them; pull; check the disk; stop the project; copy;
  create the new version with no start (`up --no-start`); check the places; start; wait for health.
- The check of the places: for each volume in a storage place, the engine gives the driver `local` and exactly the
  options `type` `none`, `o` `bind` and `device` equal to the path that the program wrote (else `name_taken`, and the
  program removes the containers of this attempt and no volume that it did not make); each place passes the rules of
  Section 6.4.2; `<place>`, `<place>/<application>`, `volumes/` and `copies/` have the recorded owner and mode; each
  `volumes/<volume>` and the `data` of the media place is a folder, opened from its checked parent with no link, with
  the recorded inode where one is recorded (else `place_missing`). The program never makes a recorded folder again.
- The check of the disk: for a volume in a storage place, the program uses the free bytes of the file system of
  that place, and the bytes of the regular files of its folder, which it counts itself from opened folders, with no
  link and within one file system. It counts no volume of the kinds `cache` and `media`. A count that takes more than
  300 seconds ends the item (`limit_count`). The rule `copy_not_possible` does not apply to such a volume.
- The copy (HOST-054): each copy is in a folder of its generation, `<place>/<application>/copies/<generation>/<volume>`
  for a volume in a storage place and `copies/<generation>/` of the folder of the application for each other part.
  The rename of a new `copies.json` over the old one, in `copies/` of the folder of the application, commits the
  copy; the program then deletes the older generations. No step copies a folder of the media place.

### 10.6 Section 6.4.8, `application_remove`: added to the entry of `volumes`

"`volumes` true also deletes, after the removal of the volumes, the folder `<place>/<application>` of each storage
place that the records of the application name, with each file in it. Before the delete, the program checks the
recorded identity of that folder. The delete walks from opened folders, follows no link, removes a link as a link,
and does not enter a folder on a different file system. When a place of the application is `missing`, the item is
refused with `place_missing`, and the records keep the place. No item deletes a folder or a file of the media place."

### 10.7 Sections 5 and 7: three causes and the output

- Added to the causes of a refusal of a container item: `place_missing` (a storage place or the media place that the
  item or the records name is not set, fails a check of Section 6.4.2, or has a recorded folder that is gone or
  changed), `place_changed` (an item gives a recorded volume a different place, or gives a first place outside
  `catalogue_override_apply`) and `limit_count` (the count of the bytes of a placed volume took more than 300
  seconds). A cause that the program finds after `preparing` is reported with the state `failed`, as `limit_disk` is.
- Added to the amendment R-819: in each `application_apply output:` line the program replaces each recorded path of a
  place with `place:<name>`.

### 10.8 What this text does not change

Section 6.4.3, which containers a type reaches. Section 6.4.12, which actor may ask: the place comes only from an
item that the hub makes from a reviewed override (H75), or from the defaults. Section 8, the secrets. The rules of a
file from the hub: it still names no path, no `driver`, no `driver_opts` and no `subpath`.

## 11. The other changes

| Where | Change |
| --- | --- |
| [catalogue-overrides.md](../../contracts/catalogue-overrides.md) | Version 2: the slot kind `VOLUME_PLACE` (Section 5.2), its values, the device revision with the names and states of the places, the member `storage` in the admission payload and in `catalogue_override_apply`, the probe of a place, no place on a hosted hub while its review is blocked |
| K1 ([schema.graphql](../../contracts/schema.graphql)) | `HostingStoragePlace` (`name`, `state`, `freeBytes`, `totalBytes`, `network`, `media: Boolean!`) on the hosting read of a machine; `VOLUME_PLACE` in `CatalogueOverrideKind`; `volumePlace: String` in `CatalogueOverrideValueInput`; `volume` and `media` on `CatalogueOverrideSlot`; the place of each volume in the read of an application. `ContainerMount.source` says that a place is given as `place:<name>`. No field holds the path of a place |
| K2 | The places in the record of the device revision and of the receipt of H75. No new table |
| K8 (the report of containers) | The source of a mount in a place as `place:<name>/…` (Section 4.5) |
| The recipe format (Section 13 of [hosted-applications-stage-2.md](hosted-applications-stage-2.md)) | The members `place` and `media` of each object of `anima.volumes`, and `anima.mediaOwner`, with their static checks |
| `anima` command | `anima hosting machine <device>` lists the places. `anima catalogue plan <entry> --device <device> --set library=hdd`. The command shows no path |
| MCP | `anima_hosting_machine` lists the places; `anima_catalogue_plan` takes the value. No tool approves an override (R-856) |
| Hosting | The machine page lists the places with their free space. The plan of an entry has "Where the data goes" for each volume that may move, and one switch "Use the media place" for the media volume |

Short screen words (operator, the memory of short copy): "Data on: hdd (1.8 TB free)"; "Shares the media place";
"Place not found: hdd. The disk may not be mounted."

## 12. The threat model

| Threat | Who can cause it | What stops it, or what is left |
| --- | --- | --- |
| A container reads or writes a folder of the machine outside its volumes | A person who controls the hub, a hostile recipe | The hub names a place name and the value `all`, never a path. The program makes each path from its settings, the UUID and the name of the volume. The rules of a file still refuse each bind that is not `binds/<name>` |
| The volume of one application lands in the folder of a different application | A fault of the hub, a replayed item | The path holds the UUID of the item's own application. A folder that exists at the first apply is `name_taken`. The places are fixed at the first apply, and only an override gives them |
| A user of the machine puts a link in place of a folder of a storage place between the check and the mount | A local user | Only the identifier 0, an administrator account and the user of the program can write the place and each folder above it (SF-035). Each folder below it is `0700`. A container sees `volumes/<volume>` only as the root of its own mount, which it cannot rename. The program checks again, with no link, after `up --no-start` |
| A container replaces a folder of the media place with a link that a second application then mounts | A hostile media application | Each application mounts only `<media place>/data`, which no container can rename or replace. No narrower bind is given (Section 6.2) |
| A disk is not mounted, and the application writes to the empty mount point | No one; a fault of the machine | A place is never a mount point, so its folder is absent on an empty mount point. A placed volume then fails its mount, and the bind of the media place fails because `bind.create_host_path` is false, also at a boot with no item (fact D5). The check of the mount gives `place_missing` at the next item |
| A volume of the same name exists before the first apply, bound to a different folder or of a different type | A program with the Docker right on the machine | The program reads the driver and the whole option map after `up --no-start` and refuses with `name_taken` before the start |
| Compose recreates a volume and loses its data | A changed definition | The program never gives `--yes`, and the final form never has `x-disposable` |
| The administrator names a folder of the system | A mistake | The list of rule 2 of Section 4.3, and the rule of the owner |
| A container makes a file with the setuid bit, which a user of the machine runs as root | A hostile image | The folders of a storage place give no right to others, so no other user reaches the file. The named folder of the media place gives none either, or only to its group on a mount with `nosuid` (OD-HOST-133) |
| One application of the media place deletes or encrypts the library, or makes links in it | A hostile or faulty media application | Not stopped: this is the cost of sharing. `read_only` mounts where the recipe permits. The plan says it. No program of Anima follows a link in the media place. A copy of the media place is the protection (OD-HOST-144) |
| A removal deletes data on a different disk | A mount below the folder of an application | The delete checks the identity of `<place>/<application>` first and does not enter a different file system |
| An application fills the disk of a place | A faulty application | It fills that file system, not the system disk. The disk check before an update. No quota in this version |
| The hub learns which folders are places | A person who reads the hub | The claim holds names and bytes. The detail of a container and the output of a failed apply give `place:<name>`. The hub can know the mount points of the drives (MET-029), not the folders of places |
| An API key or an MCP tool moves data to a disk of its choice | A key or a tool | Only a reviewed override (a browser, a fresh TOTP code) names a place |

What this design does not protect: a program of the user of the daemon, which can ask the applications program for
the same with no hub (R-236); a fault of a file system; a snapshot that the file system does not make; the data in
the media place against the applications that mount it.

## 13. Tests

Docker facts that the build tries first, each in a test that runs on a real engine (as H61 tries `docker container
cp`). The review gives the source of each fact from the code of Docker and Compose
([h326-design-review.md](../research/hosting/h326-design-review.md), Section 3); the tests prove them on the engines
that Anima supports.

- **D1.** A volume of the driver `local` with the options `type: none`, `o: bind` and `device` gets the content of the
  folder of the image at its first mount, as a volume with no options does. The test records the owner and the mode
  of `volumes/<volume>` after `up --no-start` and after the first start (they change; Section 5.4 step 6).
- **D2.** The same volume on rootless Docker, with the count and the removal of files that a subordinate identifier
  owns. Until it passes, each place on an engine of a user is refused (Section 4.3, rule 9).
- **D3.** `docker volume rm` of such a volume keeps the folder and its files. A restart of the engine while a
  container uses the volume, with and without live restore, keeps them. `docker system prune --volumes` skips the
  volume.
- **D4.** `docker volume inspect` gives the driver and the option map as the program wrote them. A `tmpfs` volume with
  the same `device` text is refused with `name_taken`. Compose with no `--yes` does not recreate a volume whose
  definition differs.
- **D5.** A boot with the disk of a place not mounted starts no container that mounts a placed volume or the media
  place.

Tests of behaviour:

1. The settings writer refuses each case of Section 4.3: a missing folder, `/`, each folder of the list, a folder
   below the folder of the applications, two places that overlap, a mount point, a wrong owner, a folder above that a
   user can write, a right for others, a network file system for a storage place, an engine of a user, SELinux
   enforcing, a used name, a 17th place, `default` and `media` as names, the identifier 0 as the media owner.
2. The program reports a place as `missing` when a different mount holds its path, and when the root file system
   holds the path of a place that was recorded on a different file system.
3. The claim member: the names and the bytes only. A test that the text of the claim, the detail of a container and
   the output of a failed apply hold no path of the settings.
4. The final form: a placed volume gets exactly the three options with the real path; the media volume becomes a bind
   of `<media place>/data` at `/data` with the `read_only` of the file and `create_host_path` false; the Compose file
   of the hub is not changed; no `x-disposable`, no `--yes`.
5. The first apply refuses with `name_taken` when `<place>/<application>` exists, and when a volume of the name
   exists with a different option map; in each case the program removes only what this attempt made.
6. An `application_apply` with a first `storage`, or with a different place, is `place_changed`. A recorded folder
   that is gone or has a different inode is `place_missing`, and the program does not make it again. A changed owner
   or mode of `volumes/<volume>` is not a fault.
7. The disk check reads the file system of the place; the count skips `cache` and `media`, stays on one file system,
   and ends with `limit_count` after 300 seconds; the copy of HOST-054 goes to a generation folder in the place, and
   the rename of `copies.json` commits it.
8. `application_remove` with `volumes` true deletes `<place>/<application>`, follows no link, keeps a folder on a
   different file system, and deletes no file of the media place. A `missing` place refuses the removal with
   `place_missing`. `volumes` false keeps both.
9. `--not-storage-place` and `--not-media-place` are refused while a record names the place.
10. The static test of the recipe format: `place` and `media` name volumes of the file; `media` is `all`; one media
    volume at most; each mount of it has the target `/data`.
11. The override: `VOLUME_PLACE` takes only a name that the claim reports with `ok`; a change of the names or states
    of the places changes the device revision, a change of the bytes does not; an API key with no override gets the
    defaults; a hosted hub gets no place.
12. The command and the MCP tool show the places and never a path.

A human check on a machine with a second disk: add a place, install Immich with its library there, unmount the disk,
see `place_missing`, boot with the disk unmounted, mount it again, update, remove with volumes. A second check: the
media place with qBittorrent, Sonarr and Jellyfin, a download that Sonarr moves by a hard link, and a removal of Sonarr
that keeps the library. Each goes in [need-human-testing.md](../need-human-testing.md) with its task (PLN-014).

## 14. Open decisions

Each is a row of the open decisions of [hosted-applications-plan.md](../plans/hosted-applications-plan.md). Section 5
of the review gives the view of the reviewer on each; it agrees with each recommendation apart from OD-HOST-132,
where this version takes its view.

### OD-HOST-129: the copy before an update of a volume in a storage place

- **A.** The copy goes into the same storage place, `<place>/<application>/copies/<generation>/<volume>`, and the disk
  check uses the free bytes of that file system.
- **B.** The copy goes into `copies/` of the folder of the application, on the system disk, as today.
- **C.** A, and a new kind of copy, `media`: large files that an update does not change (a photo library, a music
  folder). The copy before an update leaves such a volume out. The scheduled copies of H331 still copy it.

Recommendation: C. With B, a library on a second disk needs the same free space on the system disk before each
update. With A only, each update of Immich copies the whole library first, which can take hours and fails at the
limit of 1,800 seconds of an apply. A and C change HOST-054 (R-658), which puts each copy in `copies/` of the folder
of the application and lists the kinds that are not copied, and the one rename of K10 Section 6.4.6 (Section 8.1). C
also changes Section 13.4 of the stage-2 proposal. The reviewer agrees.

### OD-HOST-130: the owner of the folders of the media place

- **A.** A fixed owner, the user and the group 1000. Each media recipe sets `PUID` and `PGID` to 1000.
- **B.** The administrator names the owner (`--media-owner`, never the identifier 0); the claim reports it; the hub
  fills the variables that the recipe names in `anima.mediaOwner`.

Recommendation: B. The user 1000 is often a real person on the machine, and A would give that person each file of
the library with no question. B costs one member of the claim and one fill of the hub, as HOST-063 fills addresses.
The reviewer agrees.

### OD-HOST-131: a change of the place of a volume after the install

- **A.** Not in this version. The place is set at the first apply; a later apply that changes it is refused with
  `place_changed`. To move, the person removes the application with its volumes and installs it again.
- **B.** A move: copy into the new place, check, then a switch with its own approval, as task H192 designs the
  switch of a restore.

Recommendation: A now, B after H192. A move is a switch of live data, and H192 is the review of that switch. The
reviewer agrees.

### OD-HOST-132: a place on a network file system (NFS, SMB)

- **A.** Refused for each place.
- **B.** Permitted for the media place only. Refused for each storage place in the first version.
- **C.** Permitted for the media place, and for storage places that hold volumes of the kinds `files` and `cache`;
  refused for `sqlite` and `postgresql`.
- **D.** Permitted for each place and each volume.

Recommendation: B. Version 1 of this design recommended C: a NAS is a common place for a library. The reviewer showed
that a storage place on a network file system fails in three ways: NFS with `root_squash` refuses the change of owner
of the copy of the engine into a new volume, so the first start fails and rule 4 cannot hold; SMB with no Unix
extensions sets the owner from its mount options; and SQLite and PostgreSQL lock files in ways that many network file
systems do not keep. The media place needs no copy into a volume and holds no database, so it can be on a NAS. The
writer now agrees with the reviewer.

### OD-HOST-133: the rights of the folder of the media place

- **A.** No right for the group or for others, as a storage place. Only the administrator and the containers reach
  the files.
- **B.** As A after the install. The administrator may give the group of the named folder the right to read and to
  enter (`0750`), so that a file share or a user of the machine can read the library, but only when its file system
  is mounted with `nosuid` and `nodev`. The program checks the options of the mount at each read.
- **C.** Each right, with a warning.

Recommendation: B. People want to read their library from a different computer. A container can make a file with
the setuid bit, and `nosuid` stops a user of the machine from using it to become root. The right is on the named
folder, which no container can change (Section 6.1). The reviewer agrees.

## 15. Tasks

This design splits tasks H327 and H328 of the plan into these steps, in the order of CMD-030. The storage places can
be built before the media place.

| Step | Content | Needs |
| --- | --- | --- |
| H327 a | The K10 text of Section 10 and version 2 of catalogue-overrides.md, read by a reviewer separate from its writer, and their ruling (CON-001) | This version; OD-HOST-129 to OD-HOST-133 |
| H327 b | The settings writer: `--storage-place`, `--not-storage-place`, `--media-place`, `--media-owner`, `--not-media-place`, with the checks of Section 4.3 and the layout | H327 a |
| H327 c | The applications program: the checks at each read, the socket message, the item member `storage`, the folders, the final form, the check after `up --no-start`, the count, the removal, the paths in the output and the detail. The tries D1 and D3 to D5 | H327 b |
| H327 d | The daemon: the claim member `storagePlaces`. The hub: the read of the places (K1), `anima hosting machine`, `anima_hosting_machine` | H327 c |
| H327 e | The override `VOLUME_PLACE` in the hub, the CLI, the MCP plan tool and the browser review, with the probe and `catalogue_override_apply` | H327 d, the review of R-856 for version 2 |
| H327 f | Hosting: the places of a machine and the choice of a place in the plan, with the mockup (PLN-019), and the human check | H327 e |
| H327 g | The copy of HOST-054 in a storage place, in folders of generations (Section 8.1) | H61, OD-HOST-129 |
| H328 | The members `place`, `media` and `anima.mediaOwner` of `entry.json` and their static checks; the media entries (qBittorrent, Sonarr, Radarr, Jellyfin and the others that share files) with one media volume at `/data`; the human check of the media place | H327 e |
| Later | Narrower mounts of the media place as `volume.subpath` (Section 6.2); places on rootless Docker (D2); places with SELinux enforcing (a label set one time) | Each its own review |

## 16. Review and changes

The record of the review is [h326-design-review.md](../research/hosting/h326-design-review.md) (version 1 of this
design, at `59ed1ca89`). Its verdict: accept after the listed changes. Version 2 answers each finding.

| Finding | Severity | What changed |
| --- | --- | --- |
| F1 | Blocker | The media place has one mount only: `<media place>/data` at `/data` (Sections 5.1, 6.2, 10.4). The keys `downloads`, `library` and `library/<name>` are gone; narrower mounts come later only as `volume.subpath` (Section 6.2, Section 15 "Later"). Section 12 says that each media application can make links in the media place, and Section 6.4 that no program of Anima follows them. The rule 5 conflict is gone: rule 5 holds for the named folder, not for `data` (Section 6.3) |
| F2 | Blocker | The check after `up --no-start` checks the owner and the mode only of `<place>`, `<place>/<application>`, `volumes/` and `copies/`; `volumes/<volume>` is checked as a folder with no link and its inode, opened with `O_NOFOLLOW \| O_DIRECTORY` (Section 5.4 step 6, Sections 7 and 10.5). D1 records the owner and the mode (Section 13) |
| F3 | Important | Rule 9 of Section 4.3 refuses each place on an engine of a user; D2 tries rootless Docker later. A hosted hub gets no place while the hosted review of the overrides is blocked (Section 5.2) |
| F4 | Important | The first places come only from `catalogue_override_apply` and the admission payload of overrides version 2; a later `application_apply` carries the recorded places; the device revision holds names and states, not bytes (Sections 5.2, 5.3, 10.5) |
| F5 | Important | Section 1 states the rule as "the hub never names a path; the program makes each path". Section 4.5 lists the reports that carry paths: the detail of a container and the output of a failed apply give `place:<name>`; MET-029 stays. The threat row is corrected |
| F6 | Important | No device number: the writer records the mount point, the type and the identity of the mount, and the program finds the mount in `mountinfo` at each read (Sections 4.1, 4.3 rule 8). The inode check holds only where inodes stay the same (Section 5.4 step 3) |
| F7 | Important | A place is never a mount point (Section 4.1, rule 7). `create_host_path` stays false. D5 tests a boot with the disk not mounted |
| F8 | Important | The layout is below `<media place>/data`, owned by the media owner with `2775`, and `data` is the mount; the named folder stays `0700` (or `0750`) for the program user (Sections 6.1, 6.3) |
| F9 | Important | Rule 10 of Section 4.3 refuses places when SELinux is enforcing, with a named reason; a label set one time is later work |
| F10 | Important | The removal checks the identity of `<place>/<application>` first, walks with `unlinkat` from opened folders, and does not enter a different file system; a `missing` place refuses the removal with `place_missing`, and the records keep it. D3 adds a restart of the engine and `docker system prune --volumes` (Sections 9, 10.6, 13) |
| F11 | Important | Each copy is in a folder of its generation in each place; the rename of `copies.json` is the one commit; older generations are deleted after it. OD-HOST-129 names HOST-054 (R-658) as changed (Section 8.1, 10.5, 14) |
| F12 | Minor | Taken: the program compares the driver and the whole option map; no `--yes`, no `x-disposable`; D4 tests both |
| F13 | Minor | Taken: `place` and `media` are members of the objects of `anima.volumes`, not a new map (Section 5.1) |
| F14 | Minor | Taken: the count skips `cache` and `media` and has a limit of 300 seconds with the cause `limit_count` |
| F15 | Minor | Taken: the writer refuses the identifier 0 as the media owner and names an owner that can sign in (Section 4.2) |
| Section 5 | — | OD-HOST-132 now recommends B (the media place only), as the reviewer asks; OD-HOST-129 names HOST-054 as changed; the other rows keep their recommendation, with which the reviewer agrees |
