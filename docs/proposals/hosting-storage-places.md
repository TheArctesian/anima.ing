---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-20) is the design of task H326 of hosted-applications-plan.md for HOST-074 (R-NEW-runtipi approves HOST-074 for a design first). It waits for its read by a reviewer separate from its writer. The K10 text of Section 10 is proposed, not contract (CON-001). Nothing is built. Its open decisions are OD-HOST-129 to OD-HOST-133 of the plan.
---

# Proposal: storage places for the volumes of applications (HOST-074, task H326)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-20.
From: task H326 of [hosted-applications-plan.md](../plans/hosted-applications-plan.md). R-NEW-runtipi approves
HOST-074 for a design first: "the build waits for the design and its review".
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it until its
review and the decisions of Section 14 (PLN-007).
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
2. **The media place.** One folder of the machine with a fixed layout. The media entries mount parts of it. The
   removal of an application never deletes it.

The rule that holds each part together: no path of the machine reaches the hub, an item or a Compose file. The hub
knows names, free bytes and total bytes. The applications program makes each folder and writes each path.

This design does not cover a change of the place of a volume after the install (OD-HOST-131), a volume on a
different machine, or a snapshot of a file system.

## 2. What exists

| Part | Today | Where |
| --- | --- | --- |
| Settings at the machine | One file that the identifier 0 owns. Only the settings writer `anima-hosting-settings` changes it. "Graphics processors" is the newest row | K10 Section 6.4.2 |
| Volumes in a file from the hub | A top-level volume has no member. A service mounts a volume of the file, or a bind `binds/<name>` of the application | K10 Section 6.4.4 |
| The folders of an application | `files/`, `binds/<name>`, `copies/`, below one folder that only the user of the program reaches | K10 Section 6.4.5 |
| The copy before an update | `docker container cp` of each mount into `copies/`. The disk check uses the free disk of the folder of the application | K10 Section 6.4.6 (version 0.6, task H61, not built) |
| Overrides of a recipe | Ports and environment values only. "No volume slot or choice is accepted", because the program cannot prove that a fresh volume belongs to the new installation | [catalogue-overrides.md](../../contracts/catalogue-overrides.md), R-856 |
| Identity at attachment | Docker gives a volume no identifier but its name. Compose uses a volume of that name that exists | [H182 record](../research/hosting/h182-storage-safety.md), OD-HOST-104 |
| The media entries | Sonarr has `config`, `tv`, `downloads`. qBittorrent has `config`, `downloads`. Jellyfin has `data-tvshows`, `data-movies`. Each is private | `crates/catalogue/entries/` |
| The kinds of copy | `files`, `sqlite`, `postgresql`, `cache` for each top-level volume | Section 13.4 of [hosted-applications-stage-2.md](hosted-applications-stage-2.md) |

R-816 (1) already permits typed named-volume overrides in H75 "where the recipe allows them". This design is the
form of that override.

## 3. The design in short

- The administrator adds a storage place with `anima-hosting-settings --storage-place hdd /mnt/hdd/anima`. The
  writer checks the folder, resolves it to its real path and records the file system that holds it.
- The daemon reports each storage place in the claim: its name, its free and total bytes, and whether its file
  system is a network file system. It reports no path.
- A recipe says which of its volumes may go in a storage place, and which may use a folder of the media place.
- A person chooses the place of a volume in the plan of H75 (the override `VOLUME_PLACE`), with the same review as
  each override. The default is the place of today: the disk of the engine.
- The item `application_apply` names, for each such volume, the name of the storage place, or a folder key of the
  media place. It names no path.
- The applications program makes `<place>/<application>/volumes/<volume>` and writes, in the final form only, a
  volume of the driver `local` whose options bind it to that folder. For the media place it writes a bind mount of
  one folder of the layout at the fixed target `/data/<folder>`.
- Directly before each start, the program checks each folder again: a real folder, the recorded file system, the
  owner, the rights, no link.
- A removal with `volumes` true deletes the folders of the application in its storage places. No item ever deletes
  a folder or a file of the media place.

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
- The writer records the real path, the device number of its file system, its mount point (from
  `/proc/self/mountinfo` on Linux) and the type of its file system.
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
- `--media-owner` gives the user and the group that own the folders of the layout (OD-HOST-130). Without it, the
  writer takes the owner and the group of the folder that the administrator named.
- The writer makes each folder of the layout (Section 6.1) that is absent, with that owner and the mode `2775`. It
  keeps each folder of the layout that exists, with its files, and checks it as each other folder.
- The writer refuses `--not-media-place` while the records of the applications program name the media place for an
  application. `--not-media-place` removes the setting only. It never deletes a folder or a file.

### 4.3 What the writer checks, and what the program checks again

The settings writer checks these when it writes. The applications program checks each again when it reads the
settings file, and again directly before each item that names the place. A place that fails a check is reported as
`missing` (Section 4.4), and each item that names it is refused with `place_missing`.

1. The real path is a folder.
2. The real path is not `/`. It is not at or below `/proc`, `/sys`, `/dev`, `/run`, `/boot`, `/etc`, `/usr`,
   `/bin`, `/sbin`, `/lib`, `/lib64`, `/root`, `/var/lib/docker` or `/var/lib/containerd`. The program also refuses
   a place at or below the data folder of the engine, as the engine gives it (the writer starts no program of
   Docker, so only the program can read it).
3. It is not at or below the folder of the applications (K10 Section 6.4.5), the folder of the settings, the
   folder of the socket of the program, or the home folder of the accepted user of the daemon. It is not at,
   below or above a different storage place or the media place.
4. Its owner is the user that the applications program runs as. For the media place: Section 6.3.
5. Neither it nor a folder above it can be written by a user who is not the identifier 0, an administrator
   account or the user that the program runs as. "Can be written" is decided as in K10 Section 6.4.1 (SF-035).
6. It gives no right to the group or to others: the mode bits and the access list. For the media place: Section
   6.3 and OD-HOST-133.
7. The device number and the mount point of its file system are the recorded ones. When a disk is not mounted, its
   mount point is an empty folder on the system disk. This check stops an application that would then write its
   data to the system disk, or start with an empty library.
8. On an engine in a virtual machine (Docker Desktop on a Mac), the writer refuses each storage place and the
   media place in the first version, until Docker fact D2 of Section 13 is tried there.

The type of the file system decides `network` in the claim: true for `nfs`, `nfs4`, `cifs`, `smb3`, `9p` and each
type that starts with `fuse.`. OD-HOST-132 asks which volumes a network file system may hold.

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
- The hub shows the names and the numbers. It never gets a path, a device name or a mount point.

## 5. A volume of an application in a storage place

### 5.1 In the recipe

`entry.json` gets the member `storage`, an object with one member for each top-level volume that a person may
place:

```json
"storage": {
  "library": { "place": true },
  "tv": { "place": true, "media": "library/tv" },
  "config": { "place": false }
}
```

- `place` true: the person may put the volume in a storage place.
- `media`: the folder key of the media place that this volume may use (Section 6.2). Each mount of this volume in
  `compose.yaml` must have the target `/data/<key>` (`/data` for the key `all`). The static test checks it.
- A volume that `storage` does not name stays on the disk of the engine. A volume of the kind `cache` can have
  `place` true. A volume of the kind `postgresql` or `sqlite` can have `place` true; OD-HOST-132 limits it on a
  network file system.
- The static test refuses a volume name that the file does not have, a `media` key that is not in the layout, and a
  `media` volume that is mounted at a different target.

### 5.2 In the catalogue override (task H75)

[catalogue-overrides.md](../../contracts/catalogue-overrides.md) gets version 2 with a new slot kind,
`VOLUME_PLACE`:

- The manifest declares the slot from `storage` of the recipe: the volume, its kind of copy, and its `media` key or
  none.
- The values are `default` (the disk of the engine), the name of a storage place that the newest claim of the
  device reports with `state` `ok`, or `media` when the slot has a `media` key and the claim reports the media
  place.
- The plan names the place of each volume. The device revision that the plan digest binds includes the list of
  storage places with their states. A change of that list makes the person prepare the plan again.
- The admission check (`application_admission`) at the machine adds, for each placed volume: the place passes the
  checks of Section 4.3, and `<place>/<application>` does not exist.
- The plan shows, for the media place: "Shares the media place. The application can read and change each file
  below `/data/<key>`."
- Each other rule of the override stays: the grant `CATALOGUE_OVERRIDE_REQUEST`, the review in a separate signed-in
  browser with a fresh TOTP code, one use, and the refusal of a key or a tool that approves.
- An API key or an MCP tool that installs with no override gets the defaults: each volume on the disk of the
  engine (K10 Section 6.4.12).

Version 1 refuses each recipe that has a volume, because a fresh Docker volume cannot be proved to belong to the
new installation (OD-HOST-104). A volume in a storage place has its own proof: the folder must be absent before the
first apply, and the program compares the options of the Docker volume with the path that it wrote (Section 5.4,
step 5). Thus version 2 can admit a recipe whose volumes each have a place, or a media key. A recipe with a volume
that stays on the disk of the engine still waits for OD-HOST-104.

### 5.3 In the item

`application_apply` gets the member `storage`:

```json
{
  "application": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e",
  "fileSha256": "…", "environmentSha256": "…", "pull": true, "keep": 1,
  "storage": {
    "library": { "place": "hdd", "kind": "files" },
    "tv": { "media": "library/tv" }
  }
}
```

- An item with no `storage` member is an item as today.
- `place` is the name of a storage place. `kind` is the kind of copy of the volume in the recipe: `files`,
  `sqlite`, `postgresql` or `cache`.
- `media` is a folder key of Section 6.2.
- The item names no path, no device and no mount point.

### 5.4 What the applications program does

At an apply:

1. **Check the member.** Each key names a top-level volume of the file. Each `place` names a storage place of the
   settings that passes Section 4.3. Each `media` key is in the layout, the media place is set, and each mount of
   that volume has the target `/data/<key>`. Else the item is refused (Section 10.5).
2. **Fix the places at the first apply.** At the first apply of an application, the program records the place of
   each volume. A later apply must name the same place for each recorded volume (`place_changed`). A volume that a
   later version adds can get a place (OD-HOST-131).
3. **Make the folders.** At the first apply, `<place>/<application>` must be absent (`name_taken`). The program
   makes `<place>/<application>`, `<place>/<application>/volumes` and `<place>/<application>/volumes/<volume>`,
   each with the owner that the program runs as and the mode `0700`. It records the device number and the inode of
   each.
4. **Write the final form.** For a volume in a storage place, the top-level volume gets `driver: local` and
   `driver_opts` with `type: none`, `o: bind` and `device:` the real path of `volumes/<volume>`. For a volume of the
   media place, the program writes no top-level volume: each mount of it becomes `type: bind` with `source` the
   real path of the folder of the layout, the same `target`, the same `read_only`, and `bind.create_host_path:
   false`. These members are only in the final form. The Compose file of the hub still has none (K10 Section 6.4.4).
5. **Create, then check, then start.** The program creates the containers with no start (`up --no-start`). For
   each volume in a storage place, it reads the volume from the engine. The driver must be `local`, and the option
   `device` must be the path that the program wrote. Else `name_taken`: a volume of that name was there before,
   with a different folder. The program then removes the containers of the attempt and no volume that it did not
   make. It checks each folder of step 3 again, without following a link: a real folder, the recorded device and
   inode, the owner, the mode. Only then does it start the project.
6. **The disk check** of K10 Section 6.4.6 uses, for a volume in a storage place, the free bytes of the file system
   of that place and the bytes of `volumes/<volume>`, which the program counts itself without following a link. The
   engine may give no size for such a volume. The media place is not counted: no step copies it.

On an apply that is not the first, steps 3 and 5 check the folders that the program recorded. A folder that is
gone, or whose device or inode changed, is `place_missing`. The program does not make the folder again: a missing
folder is data that is gone, and the person must see it.

## 6. The media place

### 6.1 The fixed layout

```text
<media place>/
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

### 6.2 The folder keys and the targets

| Key | Folder | Target in the container |
| --- | --- | --- |
| `all` | The whole media place | `/data` |
| `downloads` | `downloads/` | `/data/downloads` |
| `library` | `library/` | `/data/library` |
| `library/<name>` | One folder below `library/` of Section 6.1 | `/data/library/<name>` |

- The target is fixed, so each application sees a file at the same path. A download client reports
  `/data/downloads/complete/x`, and Sonarr finds it there. No mapping of remote paths is needed.
- A download and its library folder are on one file system. An application that mounts `all` can make a hard link
  from `downloads/` into `library/`, so a finished download takes no second copy of disk.
- The recipe sets `read_only` true for an application that only reads, for example Jellyfin with `library`.
- Example for task H328: qBittorrent mounts `downloads`; Sonarr and Radarr mount `all`; Jellyfin mounts `library`
  read-only.

### 6.3 The owner and the rights

- The folder that the administrator named belongs to the user that the program runs as, with the mode `0700`, or
  with a right for its group under OD-HOST-133.
- Each folder of the layout belongs to the media owner, with the mode `2775`: each file that an application makes
  takes the group of the folder.
- Applications of LinuxServer.io take their user from `PUID` and `PGID`. The recipe names those variables with the
  member `mediaOwner` of `entry.json` (`{ "user": "PUID", "group": "PGID" }`). When the person chooses the media
  place, the hub fills them from `owner` of the claim (OD-HOST-130). The recipe also sets `UMASK` to `002`.
- The program checks each folder of the layout as Section 4.3 says, apart from rule 4 (owner) and rule 6 (rights),
  which are the rules of this section.

### 6.4 What never deletes it

- `application_remove` with `volumes` true never deletes a folder or a file of the media place. The media place is
  not a volume of the project and not a `binds/<name>`.
- `docker_prune` has no member for volumes, and a bind mount is not a volume.
- `--not-media-place` removes the setting and nothing else.
- A copy before an update (HOST-054) does not copy the media place: it is not the data of one application, and an
  update of one application does not change it.

## 7. The checks at the machine, in one place

| Check | When | Cause when it fails |
| --- | --- | --- |
| The rules 1 to 8 of Section 4.3 | The writer writes; the program reads the settings | The writer refuses; the program reports the place `missing` |
| The rules 1 to 7 of Section 4.3 | Directly before each item that names the place | `place_missing` |
| The place and the media key exist; the target is `/data/<key>` | Each apply | `place_missing`; `file_not_permitted` with the rule `media_target` |
| The same place for each recorded volume | Each apply after the first | `place_changed` |
| `<place>/<application>` absent | The first apply | `name_taken` |
| The driver and the `device` option of each placed volume | After `up --no-start`, before the start | `name_taken` |
| Each folder: real, the recorded device and inode, owner, mode, no link | After `up --no-start`, before the start | `place_missing` |
| Free bytes of the place, minus the bytes to copy, above the own limit | Before the stop of an update | `limit_disk` |

## 8. Copies

### 8.1 The copy before an update (HOST-054, task H61)

A volume in a storage place is copied as each volume is, with one change of place. Its copy is in
`<place>/<application>/copies/<volume>`, on the same file system as its data, and the disk check reads the free bytes
of that file system (OD-HOST-129, option A). The list of the copy stays in `copies/copies.json` of the folder of the
application, and names the folder of each copy.

Without this, a library of 2 TB on a second disk would need 2 TB of free space on the system disk before each
update, and each update would fail with `limit_disk`. OD-HOST-129 also asks for a kind `media`: large files that an
update does not change, which the copy before an update leaves out (option C).

### 8.2 Copies at another site (task H331)

The scheduled copies of [hosting-scheduled-copies.md](hosting-scheduled-copies.md) read a volume in a storage place
as each other volume. The media place is not in the copy of one application. OD-HOST-144 asks whether it has a copy
set of its own.

## 9. Removal

- `application_remove` with `volumes` true: after the engine removed the volumes, the program deletes
  `<place>/<application>` with each file in it, for each storage place that its records name. It follows no link and
  removes a link as a link. A volume of the driver `local` with the options of a bind keeps its folder when the
  engine removes it (Docker fact D3), so this step is the program's.
- `volumes` false keeps the folders, as it keeps each volume. The records keep the place, so a later purge can find
  them. (The H182 record, finding F5, says that the hub cannot queue that later purge today; this design does not
  change that.)
- The media place: Section 6.4.

## 10. The proposed text for contract K10

This is the proposed text of version 0.13 of [work-route.md](../../contracts/work-route.md), or of the next free
number at the merge. It is not contract. It needs a read by a reviewer separate from its writer and a ruling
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
| Media place (version 0.13) | None | One folder with the fixed layout of Section 6.4.5 that applications share. The administrator sets it with `anima-hosting-settings --media-place <folder> [--media-owner <user>:<group>]` and removes it with `--not-media-place`. No item deletes a folder or a file in it |

New paragraph after "Public ports (version 0.8, R-828)":

**Storage places and the media place (version 0.13).**

- A name has 1 to 32 characters of `a-z`, `0-9` and `-` and starts with a letter. `default` and `media` are not the
  name of a storage place. There are at most 16 storage places.
- The writer refuses a folder that does not exist, and makes none. It records the real path, the device number and
  the mount point of its file system, and the type of that file system.
- The writer refuses, and the applications program at each read of the file reports as `missing`, a place whose
  real path: is not a folder; is `/`, or is at or below `/proc`, `/sys`, `/dev`, `/run`, `/boot`, `/etc`, `/usr`,
  `/bin`, `/sbin`, `/lib`, `/lib64`, `/root`, `/var/lib/docker` or `/var/lib/containerd`; is at or below the folder
  of the applications, the folder of the settings, the folder of the socket of the program or the home folder of the
  accepted user of the daemon; is at, below or above a different place; has an owner that is not the user that the
  applications program runs as; can be written, or has a folder above it that can be written, by a user who is not
  the identifier 0, an administrator account or the user that the program runs as (the rule of Section 6.4.1); gives
  a right to its group or to others; or has a device number or a mount point that is not the recorded one. The
  program also reports as `missing` a place at or below the data folder of the engine.
- The media place has these exceptions: its folder may give its group the rights of OD-HOST-133; each folder of
  its layout belongs to the media owner and has the mode `2775`. The writer makes each folder of the layout that is
  absent, and keeps each that exists.
- On an engine in a virtual machine the writer refuses each place.
- The writer refuses `--not-storage-place` and `--not-media-place` while a record of the applications program names
  the place for an application, and names those applications.
- `network` is true for a file system of the type `nfs`, `nfs4`, `cifs`, `smb3` or `9p`, or of a type that starts
  with `fuse.`.

*What this does not protect.* An application that mounts the media place can read, change and delete each file of
the folders that it mounts. A person who controls the hub can put the volume of an application of their choice in
a storage place, and fill that file system. Each program of the user of the daemon can ask for the same with no hub
(R-236).

### 10.3 Section 6.4.4, the rules of a file: one sentence in step 5

Added to step 5: "For a volume that the member `storage` of the item puts in a storage place, the top-level volume
of the final form has `driver: local` and `driver_opts` with `type: none`, `o: bind` and `device:` the real path of
its folder (Section 6.4.5). For a volume that the member puts in the media place, the final form has no top-level
volume: each mount of that volume is `type: bind`, with the real path of the folder of the layout as `source`, the
same `target` and `read_only`, and `bind.create_host_path: false`. The Compose file of the hub has none of these
members."

### 10.4 Section 6.4.5, where the files are: two new list entries

- A storage place holds, for each application whose records name it, the folder `<place>/<application>`, with
  `volumes/<volume>` for each volume of that application in that place, and `copies/<volume>` for its copy
  (HOST-054). `<application>` is the UUID of the application and `<volume>` the name of the volume in the file. The
  program makes each of these folders, with the owner that it runs as and the mode `0700`, and records the device
  number and the inode of each. Only an item of that application uses them.
- The media place has the layout: `downloads/complete`, `downloads/incomplete`, `downloads/watch`, `library/movies`,
  `library/tv`, `library/music`, `library/books`, `library/audiobooks`, `library/podcasts`, `library/photos`. A
  folder key is `all` (the media place; target `/data`), `downloads`, `library`, or `library/<name>` for a folder of
  the layout (target `/data/<key>`).

### 10.5 Section 6.4.6, `application_apply`: the member `storage`

Added after the list entry of `keep`:

- The member `storage` is an object. Each key is the name of a top-level volume of the file. Each value is
  `{ "place": "<name>", "kind": "<kind>" }`, where `kind` is `files`, `sqlite`, `postgresql` or `cache`, or
  `{ "media": "<folder key>" }`. A missing member is `{}`.
- The program refuses the item when a key is not a volume of the file (`file_not_permitted`, rule
  `storage_volume`); when a place is not set, or is `missing`, or a media key is not of the layout, or the media
  place is not set (`place_missing`); when a mount of a media volume has a target that is not that of its key
  (`file_not_permitted`, rule `media_target`); and, under OD-HOST-132, when a volume of the kind `sqlite` or
  `postgresql` names a place whose file system is a network file system (`place_missing`).
- At the first apply of an application the program records the place of each volume. A later apply must give each
  recorded volume its recorded place; else `place_changed`. A volume that is new in the
  file can get a place.
- At the first apply `<place>/<application>` must be absent (`name_taken`). The program makes the folders of
  Section 6.4.5.
- The order of an apply becomes: get the two files and check them; pull; check the disk; stop the project; copy;
  create the new version with no start (`up --no-start`); check the places; start; wait for health.
- The check of the places: for each volume in a storage place, the engine gives the driver `local` and the option
  `device` equal to the path that the program wrote (else `name_taken`, and the program removes the containers of
  this attempt and no volume that it did not make); each folder that the program recorded is a real folder, with
  the recorded device number and inode, owner and mode, and is reached without a link (else `place_missing`). The
  program never makes a recorded folder again.
- The check of the disk: for a volume in a storage place, the program uses the free bytes of the file system of
  that place, and the bytes of the regular files of its folder, which it counts without following a link. The rule
  `copy_not_possible` does not apply to such a volume.
- The copy (HOST-054) of a volume in a storage place goes to `<place>/<application>/copies/<volume>`, and
  `copies.json` names that folder. No step copies a folder of the media place.

### 10.6 Section 6.4.8, `application_remove`: two sentences

Added to the list entry of `volumes`: "`volumes` true also deletes, after the removal of the volumes, the folder
`<place>/<application>` of each storage place that the records of the application name, with each file in it. The
program follows no link and removes a link as a link. No item deletes a folder or a file of the media place."

### 10.7 Sections 5 and 7: two causes

Added to the causes of a refusal of a container item: `place_missing` (a storage place or the media place that the
item names is not set, fails a check of Section 6.4.2, or has a recorded folder that is gone or changed) and
`place_changed` (an apply gives a recorded volume a different place). A cause that the program finds after
`preparing` is reported with the state `failed`, as `limit_disk` is.

### 10.8 What this text does not change

Section 6.4.3, which containers a type reaches. Section 6.4.12, which actor may ask: the place comes only from an
item that the hub makes from a reviewed override (H75), or from the defaults. Section 8, the secrets. The rules of a
file from the hub: it still names no path, no `driver` and no `driver_opts`.

## 11. The other changes

| Where | Change |
| --- | --- |
| [catalogue-overrides.md](../../contracts/catalogue-overrides.md) | Version 2: the slot kind `VOLUME_PLACE` (Section 5.2), its values, the device revision with the places, the admission check of a place |
| K1 ([schema.graphql](../../contracts/schema.graphql)) | `HostingStoragePlace` (`name`, `state`, `freeBytes`, `totalBytes`, `network`, `media: Boolean!`) on the hosting read of a machine; `VOLUME_PLACE` in `CatalogueOverrideKind`; `volumePlace: String` in `CatalogueOverrideValueInput`; `volume` and `mediaFolder` on `CatalogueOverrideSlot`; the place of each volume in the read of an application. No field holds a path |
| K2 | The places in the record of the device revision of H75. No new table |
| The recipe format (Section 13 of [hosted-applications-stage-2.md](hosted-applications-stage-2.md)) | The members `storage` and `mediaOwner` of `entry.json`, with their static checks |
| `anima` command | `anima hosting machine <device>` lists the places. `anima catalogue plan <entry> --device <device> --set library=hdd`. The command shows no path |
| MCP | `anima_hosting_machine` lists the places; `anima_catalogue_plan` takes the value. No tool approves an override (R-856) |
| Hosting | The machine page lists the places with their free space. The plan of an entry has "Where the data goes" for each volume that may move, and one switch "Use the media place" for the volumes with a media key |

Short screen words (operator, the memory of short copy): "Data on: hdd (1.8 TB free)"; "Shares the media place";
"Place not found: hdd. The disk may not be mounted."

## 12. The threat model

| Threat | Who can cause it | What stops it, or what is left |
| --- | --- | --- |
| A container reads or writes a folder of the machine outside its volumes | A person who controls the hub, a hostile recipe | The hub names a place name and a folder key, never a path. The program makes each path from its settings, the UUID and the name of the volume. The rules of a file still refuse each bind that is not `binds/<name>` |
| The volume of one application lands in the folder of a different application | A fault of the hub, a replayed item | The path holds the UUID of the item's own application. A folder that exists at the first apply is `name_taken`. The places are fixed at the first apply |
| A user of the machine puts a link in place of a folder between the check and the mount | A local user | Only the identifier 0, an administrator account and the user of the program can write the place and each folder above it (SF-035). Each folder below it is `0700`. The program checks again, with no link, after `up --no-start` |
| A disk is not mounted, and the application writes to the empty mount point | No one; a fault of the machine | The device number and mount point check: `place_missing`, and the application does not start. A disk that goes away while the application runs is not detected until the next item |
| A volume of the same name exists before the first apply, bound to a different folder | A program with the Docker right on the machine | The program reads the option `device` after `up --no-start` and refuses with `name_taken` before the start (Section 5.4, step 5) |
| The administrator names a folder of the system | A mistake | The list of rule 2 of Section 4.3, and the rule of the owner |
| A container makes a file with the setuid bit, which a user of the machine runs as root | A hostile image | The folders of a storage place give no right to others, so no other user reaches the file. The media place: OD-HOST-133 |
| One application of the media place deletes or encrypts the library | A hostile or faulty media application | Not stopped: this is the cost of sharing. `read_only` mounts where the recipe permits. The plan says it. A copy of the media place is the protection (OD-HOST-144) |
| An application fills the disk of a place | A faulty application | It fills that file system, not the system disk. The disk check before an update. No quota in this version |
| The hub learns the layout of the disks of the machine | A person who reads the hub | The hub gets names and bytes only |
| An API key or an MCP tool moves data to a disk of its choice | A key or a tool | Only a reviewed override (a browser, a fresh TOTP code) names a place |

What this design does not protect: a program of the user of the daemon, which can ask the applications program for
the same with no hub (R-236); a fault of a file system; a snapshot that the file system does not make; the data in
the media place against the applications that mount it.

## 13. Tests

Docker facts that the build tries first, each in a test that runs on a real engine (as H61 tries `docker container
cp`):

- **D1.** A volume of the driver `local` with the options `type: none`, `o: bind` and `device` gets the content
  and the owner of the folder of the image at its first mount, as a volume with no options does. If it does not, a
  recipe marks each volume that needs the content of the image, and such a volume gets `place` false.
- **D2.** The same volume works on rootless Docker and on Docker Desktop on a Mac. Until it is tried, the writer
  refuses each place on an engine in a virtual machine (Section 4.3, rule 8).
- **D3.** `docker volume rm` of such a volume keeps the folder and its files.
- **D4.** `docker volume inspect` gives the option `device` as the program wrote it.

Tests of behaviour:

1. The settings writer refuses each case of Section 4.3: a missing folder, `/`, each folder of the list, a folder
   below the folder of the applications, two places that overlap, a wrong owner, a folder above that a user can
   write, a right for others, a used name, a 17th place, `default` and `media` as names.
2. The program reports a place as `missing` when the file system at its path is a different one (a test with a
   recorded device number that is not the current one).
3. The claim member: the names and the bytes only. A test that the text of the claim holds no path of the settings.
4. The final form: a placed volume gets `driver_opts` with the real path; a media volume becomes a bind at
   `/data/<key>` with the `read_only` of the file; the Compose file of the hub is not changed.
5. The first apply refuses with `name_taken` when `<place>/<application>` exists, and when a volume of the name
   exists with a different `device`; in each case the program removes only what this attempt made.
6. A later apply with a different place is `place_changed`. A recorded folder that is gone is `place_missing`, and
   the program does not make it again.
7. The disk check reads the file system of the place; the copy of HOST-054 goes to the place.
8. `application_remove` with `volumes` true deletes `<place>/<application>` and follows no link; it deletes no file
   of the media place. `volumes` false keeps both.
9. `--not-storage-place` and `--not-media-place` are refused while a record names the place.
10. The static test of the recipe format: `storage` names volumes of the file; a media key is in the layout; each
    mount of a media volume has its fixed target.
11. The override: `VOLUME_PLACE` takes only a name that the claim reports with `ok`; a change of the places of the
    device changes the device revision and the plan digest; an API key with no override gets the defaults.
12. The command and the MCP tool show the places and never a path.

A human check on a machine with a second disk: add a place, install Immich with its library there, unmount the disk,
see `place_missing`, mount it again, update, remove with volumes. A second check: the media place with qBittorrent,
Sonarr and Jellyfin, a download that Sonarr moves by a hard link, and a removal of Sonarr that keeps the library.
Each goes in [need-human-testing.md](../need-human-testing.md) with its task (PLN-014).

## 14. Open decisions

Each is a row of the open decisions of [hosted-applications-plan.md](../plans/hosted-applications-plan.md).

### OD-HOST-129: the copy before an update of a volume in a storage place

- **A.** The copy goes into the same storage place, `<place>/<application>/copies/<volume>`, and the disk check uses
  the free bytes of that file system.
- **B.** The copy goes into `copies/` of the folder of the application, on the system disk, as today.
- **C.** A, and a new kind of copy, `media`: large files that an update does not change (a photo library, a music
  folder). The copy before an update leaves such a volume out. The scheduled copies of H331 still copy it.

Recommendation: C. With B, a library on a second disk needs the same free space on the system disk before each
update. With A only, each update of Immich copies the whole library first, which can take hours and fails at the
limit of 1,800 seconds of an apply. C needs a change of Section 13.4 of the stage-2 proposal and of K10 Section
6.4.6.

### OD-HOST-130: the owner of the folders of the media place

- **A.** A fixed owner, the user and the group 1000. Each media recipe sets `PUID` and `PGID` to 1000.
- **B.** The administrator names the owner (`--media-owner`); the claim reports it; the hub fills the variables that
  the recipe names in `mediaOwner`.

Recommendation: B. The user 1000 is often a real person on the machine, and A would give that person each file of
the library with no question. B costs one member of the claim and one fill of the hub, as HOST-063 fills addresses.

### OD-HOST-131: a change of the place of a volume after the install

- **A.** Not in this version. The place is set at the first apply; a later apply that changes it is refused with
  `place_changed`. To move, the person removes the application with its volumes and installs it again.
- **B.** A move: copy into the new place, check, then a switch with its own approval, as task H192 designs the
  switch of a restore.

Recommendation: A now, B after H192. A move is a switch of live data, and H192 is the review of that switch.

### OD-HOST-132: a storage place on a network file system (NFS, SMB)

- **A.** Refused.
- **B.** Permitted for the volumes of the kinds `files` and `cache` and for the media place; refused for `sqlite` and
  `postgresql`.
- **C.** Permitted for each volume.

Recommendation: B. A NAS is a common place for a media library. SQLite and PostgreSQL lock files in ways that many
network file systems do not keep, which can damage a database.

### OD-HOST-133: the rights of the folder of the media place

- **A.** No right for the group or for others, as a storage place. Only the administrator and the containers reach
  the files.
- **B.** As A after the install. The administrator may give its group the right to read and to enter (`0750`), so
  that a file share or a user of the machine can read the library, but only when its file system is mounted with
  `nosuid` and `nodev`. The program checks the options of the mount at each read.
- **C.** Each right, with a warning.

Recommendation: B. People want to read their library from a different computer. A container can make a file with
the setuid bit, and `nosuid` stops a user of the machine from using it to become root.

## 15. Tasks

This design splits tasks H327 and H328 of the plan into these steps, in the order of CMD-030:

| Step | Content | Needs |
| --- | --- | --- |
| H327 a | The K10 text of Section 10, read by a reviewer separate from its writer, and its ruling (CON-001). The version of catalogue-overrides.md with `VOLUME_PLACE`, read with it | This design read; OD-HOST-129 to OD-HOST-133 |
| H327 b | The settings writer: `--storage-place`, `--not-storage-place`, `--media-place`, `--media-owner`, `--not-media-place`, with the checks of Section 4.3 and the layout | H327 a |
| H327 c | The applications program: the checks at each read, the socket message, the item member `storage`, the folders, the final form, the check after `up --no-start`, the disk check, the removal. The tries D1 to D4 | H327 b |
| H327 d | The daemon: the claim member `storagePlaces`. The hub: the read of the places (K1), `anima hosting machine`, `anima_hosting_machine` | H327 c |
| H327 e | The override `VOLUME_PLACE` in the hub, the CLI, the MCP plan tool and the browser review, with the admission check | H327 d, the review of R-856 for version 2 |
| H327 f | Hosting: the places of a machine and the choice of a place in the plan, with the mockup (PLN-019), and the human check | H327 e |
| H327 g | The copy of HOST-054 in a storage place (Section 8.1) | H61, OD-HOST-129 |
| H328 | The members `storage` and `mediaOwner` of `entry.json` and their static checks; the media entries (qBittorrent, Sonarr, Radarr, Jellyfin and the others that share files) with the fixed targets; the human check of the media place | H327 e |
