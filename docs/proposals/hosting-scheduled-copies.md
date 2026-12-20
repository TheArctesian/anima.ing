---
kind: Proposal
state: Draft
evidence: Version 2 (2026-12-20) is the design of task H331 of hosted-applications-plan.md for HOST-075 and HOST-042 (R-NEW-runtipi approves HOST-075 for a design first, and says that OD-HOST-1 is not decided and that this design asks it). A reviewer separate from its writer read version 1 (docs/research/hosting/h331-design-review.md); version 2 answers each finding (Section 18). The K10 text of Section 13 is proposed, not contract (CON-001). Nothing is built. Its open decisions are OD-HOST-1 and OD-HOST-139 to OD-HOST-145 of the plan; they wait for the operator.
---

# Proposal: copies of the data of applications on a schedule, at another site (HOST-075, task H331)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 2. Date: 2026-12-20. Version 1 (2026-12-20) was the first form; version 2 has the changes of the review
([h331-design-review.md](../research/hosting/h331-design-review.md), Section 18).
From: task H331 of [hosted-applications-plan.md](../plans/hosted-applications-plan.md). R-NEW-runtipi approves HOST-075
for a design first, and says: "OD-HOST-1 is not decided; task H331 is a design that asks it."
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it until the
decisions of Section 16 and the ruling of its K10 text (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use, row 4.9 of the [priority order](../plan/priorities.md) (hosted
applications). It builds on [bulk-data-placement-plan.md](../plans/bulk-data-placement-plan.md) (STO-001 to STO-015,
approved, R-675) and on the copy of HOST-054 (task H61).
Identifiers: no new requirement. HOST-042 and HOST-075 are in the plan and its stage-2 proposal. OD-HOST-1 and
OD-HOST-139 to OD-HOST-145 are rows of its open decisions.
Language: STE (design specification Section 0).
Source of the idea: Runtipi (runtipi/runtipi@939168f, GPL-3.0) makes a backup of one application as one archive, on
the same disk, when the person asks. This design takes only the need: a copy of each application, which a person can
bring back. It copies no code.

## 1. What this design is for

The copy of HOST-054 (task H61) is on the same disk as its data. It protects an update. It does not protect against
a disk that fails, a machine that is stolen or a house that burns. HOST-042 asks for copies "at intervals", with a way
back, and with "a test at intervals that the way back works". It leaves where the copies go to OD-HOST-1.

This design gives:

1. A schedule for each application, which a person sets.
2. A copy of the data of the application, cut into sealed pieces, in the places of the bulk data plan. A copy is "at
   another site" only when its pieces, and a way to open them, are at a site that is not the site of the machine of
   the application (Section 6.4).
3. A way back: the pieces come back to the machine, or to a machine that replaces it, into new places that no live
   application uses (the restore of task H175), and then a switch with its own approval (task H192).
4. A test of the way back each month, and a report of each fault.

This design does not cover: a copy of an application that Anima did not install (an adopted project); a move of an
application to a different machine while the first one lives (HOST-006, OD-HOST-2); the replication of a database by
the database itself (OD-HOST-1, option B); the daily backup of the hub (STO-011, VPS-006), which is a different thing;
copies on an engine of a user (Section 6.2).

## 2. What exists

| Part | Today | Where |
| --- | --- | --- |
| The copy before an update | `docker container cp` of each mount of the stopped containers into `copies/` of the folder of the application; the kind `cache` is not copied; `copies.json` lists each copy with its bytes and digest. Accepted text, not built | HOST-054; K10 Sections 6.4.5 and 6.4.6 (version 0.6) |
| The kinds of copy | Each object of `anima.volumes` of a recipe has a kind: `files`, `sqlite`, `postgresql`, `stopped` or `cache`. The kind `stopped` (a database of its own kind, good only while stopped) comes with the catalogue format work of PR #122 | Section 13.4 of [hosted-applications-stage-2.md](hosted-applications-stage-2.md) |
| A restore into isolated places | `application_restore`: new volumes `anima-restore-<attempt>-<key>` and folders `restores/<attempt>/<key>`, a check against `copies.json`, an end with no switch. A design, not contract | [H175 record](../research/hosting/h175-isolated-recovery.md) Section 5; OD-HOST-75 to OD-HOST-77 |
| The switch to a restored copy | A different item with its own approval | Task H192 (increment 3A) |
| Bulk data | Sealed pieces of at most 16 MiB, each named by its content hash; at least two copies, at two sites when possible, in any place; three places (Anima.ing storage, the own bucket, own machines); checks at intervals; deletes in all places; a cache area of a fixed size on the hub; the hub seals | STO-001 to STO-015 (R-675); BDP1 to BDP8, none built |
| The backup key | A hosted hub: the key store of the pool holds the backup key, and only the restore job reads it; "No backup key is given to the owner". A hub that a person hosts: its backup goes to its store machines as pieces (STO-011); no rule says where its backup key is | OFR-017; STO-011 |
| A key that a person keeps | The vault is recovered with a printed recovery key (VLT-002). The hub shows a generated value one time after an install (H288) | [extensions-plan.md](../plans/extensions-plan.md); task H288 |
| Who may ask | "The hub makes no container item with no actor in this version". The actor "the hub by itself" goes into the text that a security review reads (R-249, item 4) | K10 Section 6.4.12; R-249 |
| Storage places | A volume of an application can be on a second disk; the media place is shared | [hosting-storage-places.md](hosting-storage-places.md) (task H326) |

## 3. The design in short

- A person turns copies on for an application, with a time of day and the days. The default is each day at 03:00 in
  the time zone of the machine. On a hub that a person hosts, copies turn on only after the person keeps a recovery
  key (Section 8.2).
- At that time the hub makes the item `application_copy` for the machine, with the actor "a schedule that a person
  set" (OD-HOST-140).
- The applications program reads each volume with the services that mount it stopped, unless the recipe marks the
  volume as safe to read while it runs (OD-HOST-139). It reads no volume of the kind `cache`.
- The program keeps an index of the files of each volume and reads again only the files that changed. It cuts each
  file into parts with a keyed cut, names each part with a keyed hash, seals and pads it, and gives the daemon only the
  pieces that the hub does not hold yet.
- The daemon sends each piece directly to Anima.ing storage or the own bucket, with an address that the hub signs for
  that one piece. Pieces for own machines go through the hub at a low priority.
- The hub marks the copy `off-site` when each piece has a checked copy at a different site, and a way to open it is
  at a different site too.
- The hub keeps a ladder of copies by the calendar (OD-HOST-141) and deletes each piece that no kept copy uses.
- A restore brings the pieces of one copy back into new places on the same machine, or on a machine that replaces it.
  A switch is a separate step. Each month a test restores one copy into new places, checks it, and deletes it.
- A copy that fails, a copy that did not run, and a test that fails each give a notification.

## 4. The schedule

- A person sets it on the page of the application: on or off, the time of day, the days of the week. The command line
  sets it with `anima application copies set <application> --at 03:00 --days all`.
- The time is in the time zone of the machine, as its claim gives it. A machine with no time zone in its claim uses
  UTC, and the page says so. When a change of the clock skips the time, the copy runs at the first minute after it.
  When the time occurs two times, the copy runs one time.
- The hub makes the item within 10 minutes after the time, at a minute that it picks from the ID of the application, so
  that many applications do not start in the same minute.
- An item that a machine does not take within 6 hours expires. The copy of that day is "missed". The hub does not make
  two items of one application at a time.
- The applications program runs one item that changes Docker at a time (K10 Section 6.4.1). A copy holds that slot only
  while it stops and starts services, not for the whole read, so that an apply does not wait for hours. A copy that
  needs the slot while an apply holds it waits up to 15 minutes, then gets `busy`. The hub then tries again after 15
  minutes, at most four times.
- A machine with an application that keeps no data (no volume of the kinds `files`, `sqlite`, `postgresql` or `stopped`) gets no
  copy. The page says: "Nothing to copy."
- On a hosted hub, the copies of the machines of the person need the hub to be awake. A free hub that sleeps (HMD-024)
  makes no copy, and cannot keep pieces on own machines (STO-013). Copies are thus on paid plans only, or on a hub that
  a person hosts.

## 5. What a copy holds

| Part | In the copy | Why |
| --- | --- | --- |
| Each top-level volume of the kinds `files`, `sqlite`, `postgresql` and `stopped` | Yes, as the files of the volume | The data of the application |
| Each `binds/<name>` of the application | Yes | The data of the application (K10 Section 6.4.5) |
| A volume of the kind `cache` | No | It can be made again (Section 13.4 of the stage-2 proposal) |
| A volume in a storage place (H326) | Yes, as each volume. The manifest names its place | It is data of the application |
| The media place (H326) | No; OD-HOST-144 | It is not the data of one application |
| The Compose file and the environment file as the hub gave them | Yes: the file and the environment file, sealed in the manifest | A restore after the loss of the hub record needs them. The environment file holds secrets, so it is sealed as each piece |
| The image of each service | No: only the digest of each image | An image comes again from its registry by its digest. The monthly test checks that the registry still has it (Section 10.2) |
| The entry ID, the recipe revision, the version of the application, the receipt of an override (H75) | Yes, in the manifest | The restore must use the same version, or a test must show that a newer one reads the data |
| Logs of the containers | No | Not data of the application (MCP-004) |

**The manifest.** For each copy, one manifest. It holds: the ID of the application; the ID of the copy; the time of the
start and of the end, and the time between the first and the last read of a volume; the device; the entry ID and its
recipe revision; the version; the digest of each image; the override receipt, if any; and, for each volume and each
bind, its name, its kind, its place name, the method of its read (stopped or live), and its list of files. Each file
has its path, its owner, its mode, its times, its size, and the ordered names of its parts. The manifest is sealed and
kept as pieces, as each other part. The hub also keeps a record of the copy with no secret: the time, the bytes, the
count of pieces, its state.

## 6. How a copy is made at the machine

### 6.1 The item

`application_copy` is a new container work type of K10 (Section 13). Its members: `application`, `copy` (a new UUID that
the hub makes), `known` (the address of a list of the names of the pieces that the hub holds for this application),
`keys` (the keys of Section 8, wrapped to the key of the program), and `targets` (Section 6.4). The daemon gets `known`
from the hub, as it gets a file of Section 8 of K10. The item names no path and no key that is not wrapped.

### 6.2 Where and how the program reads

- In the first version, copies are only on a system engine on Linux (K10 Section 6.4.1), as storage places are. There
  the program runs as the administrator and reads each folder on the host. On an engine of a user the volumes are in a
  virtual machine, or belong to subordinate identifiers; copies there are later work, with a full read by
  `docker container cp` each time.
- The program reads a volume of the engine from the folder that the engine gives for it (`Mountpoint` of
  `docker volume inspect`), after it checks that the folder is below the data folder of the engine. It reads a volume
  in a storage place from its folder (H326), and a `binds/<name>` from its folder.
- It opens each folder from its parent with no link, follows no link, and does not enter a different file system. It
  reads each volume at its own target only: a mount below that target is a different part, read on its own or not at
  all.
- It refuses to read a device file, and records a link as a link.

This is a change of method from HOST-054, which reads with `docker container cp` of each mount. The direct read lets
the program read only what changed (Section 6.3). The copy before an update keeps `docker container cp`.

### 6.3 The order, the stops and the index

1. **The order.** The program reads each volume of the kinds `sqlite` and `postgresql` first, then each other volume,
   so that the files hold each file that a database names. The manifest gives the time between the first and the last
   read.
2. **The stop.** The program stops the services of the project that mount a volume before it reads that volume, and
   starts them again after the read, unless the recipe marks the volume as safe to read live (the member `live` true of
   its object in `anima.volumes`). The kinds `sqlite`, `postgresql` and `stopped` are never live. A database of its own kind (a vector store, a search
   index, a document store) has the kind `stopped`, never `files`; the static test refuses `live` true on any kind but
   `files`, and at a known data folder of a database image (OD-HOST-139). The time of each stop is in the result.
3. **The index.** For each volume the program keeps an index of its files: the path, the size, the time of change of
   the content and of the entry, the inode, and the names of the parts of the file. The index is in
   `<application folder>/index/<volume>`, mode `0700`, readable only by the user of the program. A file whose entry in
   the index is the same keeps its parts, and the program does not read it again. A file that is new or changed is read
   again.
4. **The time.** The limit of a copy is `limits.seconds` of the item: 4 hours by default, and 24 hours for the first
   copy of an application. When the time ends while services are stopped, the program starts them again first and then
   reports `failed` with `limit_seconds`. The index keeps each file whose pieces the daemon took, so the next copy goes
   on from there.

### 6.4 From a file to pieces

1. **The cut.** Each file of 1 MiB or more starts its own parts. The program cuts it by its content (content-defined
   chunking): at least 1 MiB, about 4 MiB on average, at most 16 MiB. The table of the cut comes from the cut key of
   the application (Section 8.1), so that the sizes of the parts do not depend on the content alone. Files below 1 MiB
   go into packs of at most 4 MiB, in the order of their paths; a change of one small file changes one pack. A change
   in one large file changes only the parts near the change.
2. **The name.** Each part gets a keyed hash as its name: HMAC-SHA-256 with the name key of the application. The same
   part of the same application has the same name in each copy. A part of a different application has a different name.
3. **The seal.** The program seals each part with XChaCha20-Poly1305 and the data key of the application. The nonce of
   192 bits is a keyed hash of the part with the nonce key, so that the same part gives the same sealed piece and a
   nonce never repeats for a different part. The program pads each sealed piece to the next size of a fixed list of
   steps (the Padmé rule: at most 12 % larger), so that a place does not see the exact size of a part. A place holds
   only ciphertext (STO-002).
4. **What is sent.** The program leaves out each part whose name is in `known`. The hub leaves out of `known` each
   piece that a delete of the ladder waits to remove (Section 9).
5. **The hand-over.** The program gives the daemon each new sealed piece on the socket, one at a time, in frames of at
   most 1 MiB, with its name and its length. The daemon never gets a part that is not sealed, and never gets a key that
   is not wrapped.
6. **The end.** After the last volume, the program gives the sealed manifest and writes the index.

The program keeps no part on its disk after it gave the part to the daemon. A copy needs no free space of the size of
the volume on the machine: it needs room for one piece and the index.

### 6.5 From the daemon to the places, and `off-site`

- For Anima.ing storage and the own bucket, the daemon sends each sealed piece directly to the place, with an address
  that the hub signs for that one piece, for 10 minutes (the member `targets` of the item, given one piece at a time on
  request). The hub then checks the piece in the place (STO-007) and records it. Thus the bytes of a copy do not pass
  the link of a hosted hub, and do not count in its relayed bytes (OFR-015, OFR-043). For Anima.ing storage this needs
  the storage gateway (OFR-088) to take such an address: a request to the private plan of the cloud service.
- For own machines, the daemon sends each piece to the hub with the work type `send-piece` of the bulk data plan, and
  the hub keeps it in its area of transit (STO-014) until a store machine holds it. On a hosted hub this traffic has a
  lower priority than each other relayed traffic, and a cap of its own each day that the person can change. The page
  shows the time that the first copy needs at that cap.
- The hub keeps each piece in its place of bulk data, with the policy of STO-003 and STO-004. The pieces of copies are
  bulk data of the class of the application.
- When the hub holds the manifest and each piece that the manifest names, the copy is `complete`.
- The copy is `off-site` when both hold:
  1. Each piece of the copy has a checked copy (STO-007) at a site that is not the site of the machine of the
     application. Anima.ing storage and the own bucket are each a site that is not a site of the person.
  2. A way to open the pieces is at a site that is not that site: on a hosted hub, a daily backup of the hub that holds
     the keys of the application is complete, and the key store of the pool holds its backup key (OFR-016, OFR-017); on
     a hub that a person hosts, the recovery key of Section 8.2 is confirmed, and the key envelope of the application
     (Section 8.2) has a checked copy at a different site.
- A copy that never reaches `off-site` within 24 hours after `complete` gives a warning (Section 11).

## 7. Where the copies go

The copies go to the place of the files of the hub (OD-STO1: one place for each hub), with a second copy of each piece
by STO-004. For a copy of an application, the policy adds one rule: at least one copy of each piece is at a site that is
not the site of the machine of the application. Thus:

| Place of the files of the hub | Where the pieces of a copy are |
| --- | --- |
| Anima.ing storage (a paid hosted hub) | In Anima.ing storage. It is a different site, so a complete copy is soon `off-site` |
| The own bucket (OFR-028) | In the bucket of the person. It is a different site. The page recommends Object Lock (a bucket that refuses a delete until a date), so that a hub that is taken over cannot delete each copy |
| Own machines | On store machines at a different site from the machine of the application. When the person has only one site, no copy is `off-site`. The page says: "All copies are at this site. Add a machine at a different site, or a bucket." |

A copy on a store machine at the same site counts as one of the two copies of STO-004, but never as `off-site`. A
laptop or a phone holds no piece of a copy (STO-004: "Copies on a laptop or a phone are additional copies and do not
count").

## 8. Keys and sealing

### 8.1 The keys of an application

Each application with copies has one root key that the hub makes. Four keys come from it through HKDF-SHA-256, each
with its own label: the **data key** (the seal), the **name key** (the names of the parts), the **nonce key** (the
nonces) and the **cut key** (the table of the cut). The hub keeps the root key sealed, as the sealing keys of STO-002,
and it goes in the daily backup of the hub, sealed with its backup key (OD-OFR10, VPS-006).

How the program gets the keys is OD-HOST-142. The recommendation (A): the applications program has a key pair of its
own for copies, made at its install and readable only by the user that it runs as; the claim gives its public key,
`copyKey`. The hub wraps the root key of each application to that public key, and the daemon carries the wrapped key
with the item. The daemon can read neither the key nor a part. The hub can unwrap its own keys, as it can read each
file of bulk data today (STO-002, OD-STO10 A).

**The pin of `copyKey`.** The daemon makes the claim, and a program of the user of the daemon can make a claim with a
key of its own (R-236, R-246). The hub would then wrap each key to it, and that user could read the data of each
application, which R-226 keeps from it on a system engine. Thus:

- The hub records the first `copyKey` of a device, and refuses each different one: it wraps no key to it, and the page
  of the device says "The key of copies on this machine changed."
- A change needs a person at the machine and at the hub: `sudo anima-hosting-settings --show-copy-key` shows the
  fingerprint of the key of the program, and the person types that fingerprint at the hub, with a fresh second factor.
- The program refuses a wrapped key that was not made for its own key.

### 8.2 The recovery key of a hub that a person hosts

On a hub that a person hosts, the hub is often at the same site as the machine of the application (a home). A fire
then takes the machine, the hub and its backup key. The pieces at the other site stay, and no one can open them. Thus
such a hub needs a way to open the copies that is not on the hub:

- The hub makes one **recovery key** for its copies, and shows it one time, as the hub shows a generated value one time
  after an install (H288) and as the vault has a printed recovery key (VLT-002). The page says: "Write this key down
  and keep it away from this house. Without it, no one can open the copies after a fire."
- The person types the last 8 characters of the key again before copies turn on. Copies do not turn on without it.
- The hub wraps the root key of each application to the recovery key. The wrapped key is the **key envelope** of that
  application. The hub keeps each envelope as a piece in the places, beside the manifests, under a name that the
  recovery key gives (a keyed hash of the ID of the application), and one list of the applications and their newest
  manifests, under a name that the recovery key gives too. A new hub with the recovery key, and access to the place
  (the keys of the bucket, the account, or store machines that the person adds to the new hub), can find and open
  them with no record of the old hub (step "Copies 9" of Section 17).
- Each year, the monthly test asks the person to type the recovery key, and opens the newest envelope with it and with
  no key of the hub. A person who does not type it gets the warning "The recovery key of copies was not tested this
  year", and the copies stay `off-site`.
- A new recovery key wraps each envelope again; the old one stops working for new envelopes, and the page says that
  older envelopes still open with the old key until their copies end.

A hosted hub needs no recovery key: its backup is in Anima.ing storage, and the key store of the pool holds its backup
key (OFR-017). The recovery key is thus only on a hub that a person hosts.

### 8.3 What this means

- A store machine, Anima.ing storage and the bucket see only sealed and padded pieces with keyed names, cut with a
  keyed table.
- The keyed name lets a place see that two copies of one application share a part. It does not let it see that two
  applications, or two persons, have the same file.
- On a hosted hub the copies can be read again after the loss of the hub, through its backup. On a hub that a person
  hosts they can be read again with the recovery key.

## 9. How long copies stay

The hub keeps copies by a ladder of calendar buckets (OD-HOST-141, option B): the first complete copy of each of the
last 7 days, of each of the last 4 weeks, and of each of the last 6 months. A person can change the numbers within 1 to
30 for each step. A copy that a person marks "keep" stays until the person removes the mark.

- A copy that a person or a key asks for ("copy now") is kept apart, as the last 3 such copies. It never takes the
  place of a copy of a bucket.
- After each new copy that is `complete`, the hub finds the copies that the ladder no longer keeps, deletes their
  records, and deletes each piece that no kept copy names, with `delete-piece` in each place (STO-010). The delete
  checks again, in one transaction, that no copy names the piece.
- A copy that is not `complete` is never the reason that an older copy is deleted.
- When the warning "Most of the data changed" fires (Section 11), the hub holds each delete of the ladder of that
  application until a person reads the warning and says "Keep the deletes going". A ransomware that encrypts the data
  thus cannot push the good copies out.
- **A removed application.** The removal with `volumes` true asks: "Also delete the copies?" The default is no. The
  copies of a removed application, or of a removed device, make no new copy, so the ladder alone would keep them with
  no end. They end by the calendar instead: at the end of the longest step of the ladder (6 months by default), with a
  notification one week before. Until then a restore into a new installation can bring the data back (Section 10.1).
- An account that is deleted deletes its storage (STO-010, OFR-030).

## 10. The way back

### 10.1 A restore

What can come back:

| Case | Where the restore goes |
| --- | --- |
| The data of a live application is damaged or deleted | Beside the live data of that installation, on its machine |
| The application was removed | A new installation of the same entry on the same device |
| The machine is lost (a fire, a theft, a dead disk of the system) | A new installation of the same entry on a device that replaces the lost one. The person confirms the new home, as ETH-004 asks |
| A different machine while the first one lives | Not in this version: it is the move of HOST-006 (OD-HOST-143 B) |

The steps:

1. A person asks for a restore of one copy, with a login or a browser session, and types the name of the application
   (the tier `name`, R-565). An API key and an MCP tool cannot ask (Section 13.4).
2. For a new installation, the hub first makes it: the same entry, the recipe revision and the image digests of the
   copy, created with no start. A copy with an override receipt needs a new review of the override (H75), as each
   install with an override does.
3. The hub makes `application_restore` with a member `copy` (the copy ID) and the wrapped key. It is the item of the
   H175 record, Section 5, with one change: its source is the pieces of the copy, not `copies/`.
4. The program checks the machine (H175, step 2), and the free disk for the bytes of the copy (H175, step 5). Each
   image digest of the manifest must be on the engine, or the program pulls it by its digest only. A version that the
   recipe no longer offers is still pulled by its digest.
5. The daemon gets each piece of the manifest from the hub or from the place (STO-008), and gives it to the program on
   the socket. The program checks its keyed name, opens its seal, and writes each file into the new isolated places of
   H175, step 7, through a created container of the image of the copy that never starts. It refuses a device file, a
   path with `..`, an absolute path, and a link that leaves the volume. A piece that fails its check ends the item
   with `restore_unverified`; the hub then gets that piece from a different place and marks the bad one (STO-007).
6. The program reads each new place back and compares it with the manifest: the files, their sizes and the names of
   their parts (H175, step 9).
7. It ends with no switch (H175, step 10). The page shows: "Copy of 14 March restored beside the live data. Switch to
   it?"
8. The switch is task H192. Until H192 is decided and built, the restored places stay beside the live data, and a
   person can remove them. For a new installation the switch is also a step of H192, with no live data to keep.

### 10.2 The test of the way back

HOST-042 says that a copy function is built only with its way back and a test at intervals that the way back works.

- Each month, on the day after the first monthly copy, the hub makes a restore of the newest `off-site` copy of each
  application, with the actor of OD-HOST-140 and the member `test` true. It ends at step 6 of Section 10.1. The program
  then deletes the isolated places of its own attempt only. A test never switches.
- Before the test, the program checks the free disk for what the test restores. A machine with too little free disk
  gets no test, and the page says so.
- The test gets the pieces from a place at a different site, not from the store machine at the same site, so that it
  tests the copy that a fire would leave.
- The scope of the test is OD-HOST-145. The recommendation (B): the whole copy up to 50 GiB; above 50 GiB, the manifest,
  the volumes of the kinds `sqlite` and `postgresql` in full, and a sample of 2 GiB of the pieces of each other volume.
  The checks of STO-007 still check each piece in each place.
- Where the recipe has a test of the machine (HOST-047) for a service that mounts a database volume, the test starts
  that service one time on the isolated places, with no network and no published port, runs the test of the recipe,
  and stops it. A database that cannot open its files then fails the test. This adds a step to the H175 sequence, which
  needs its review.
- The hub asks the registry of each image of each kept copy whether it still has its digest (a request for the
  manifest of the image, with no pull), and warns when one is gone. A registry that needs a credential of the machine
  (HOST-043) is not asked, and the page says so.
- On a hub that a person hosts, one time each year, the test also opens the newest key envelope with the recovery key
  that the person types (Section 8.2).
- The result is in the record of the copy: the date, the bytes read, the time, and `passed` or the cause.

## 11. Faults and reports

| Event | What the person sees | How |
| --- | --- | --- |
| A copy fails | "Copy of Immich failed: disk full on hdd." with the cause of the result | A notification on the channels of the operator, as for a check that goes Down (NOT-001), and an event of the hub |
| A copy is missed (the machine was off, the item expired) | "No copy of Immich today: the machine was not on." | The same, one each day at most |
| No `off-site` copy for two times the interval | "The newest copy of Immich that is at another site is 3 days old." | A warning on the page of the application and in the overview of hosting; one notification |
| More than half of the bytes of a copy are new, or the copy is less than half the size of the last one | "Most of the data of Immich changed since the last copy. Deletes of old copies wait for you." | A warning on the page and one notification. The deletes of the ladder wait (Section 9). A ransomware that encrypts the data makes such a copy |
| The test of the way back fails | "The test of the copies of Immich failed." with the cause | A notification and an event; the state of copies of the application becomes "Not tested" |
| An image of a kept copy is gone from its registry | "An image of the copy of 14 March is no longer in its registry." | A warning on the page |
| The recovery key was not tested this year | "Type your recovery key to test it." | A warning on the page of copies |
| A copy took long or stopped services long | The time and the time of each stop, in the list of copies | The page only |

The overview of hosting shows, for each application with copies: the time of the newest `off-site` copy, the date of the
last passed test, and the total bytes. The command line shows the same with `anima application copies <application>`.

## 12. Costs

| Cost | Who pays it | Size |
| --- | --- | --- |
| Storage in Anima.ing storage | The account: GB-months (OFR-027), in the cap of the plan (OFR-042, STO-015) | The bytes of the pieces of all kept copies, plus the padding (at most 12 %). With the ladder, about the size of the data plus the changes of 17 copies and 3 asked copies |
| Storage in the own bucket | The person, to the provider of the bucket; nothing is billed by Anima (OFR-028) | The same |
| Storage on own machines | The disk of the store machines, within their storage limit (STO-005) | Two copies of each piece (STO-004) |
| Network from the machine | The internet link of the machine, to Anima.ing storage or to the bucket directly. For own machines on a hosted hub, the relayed bytes (OFR-043; for the relay allowance only, never billed), at a low priority and with a cap of its own (Section 6.5) | The first copy: all the data. Each later copy: the changed files |
| The area of transit of the hub | The disk of the hub (STO-014), for own machines only. A full area makes the daemon wait | At most a few pieces at a time for each copy |
| Work of the machine | Processor time to cut, hash and seal the changed files; a walk of each folder to compare the index | Each copy reads the entries of all files, and the content of the changed files only |
| Time with no service | The users of the application, for each volume that is not marked `live` | The time to read the changed files of those volumes, each day at the time of the schedule. The first copy can stop a service for hours |
| The test of the way back | The network and the disk of the machine, one time each month | Up to 50 GiB, or the sample (OD-HOST-145) |

The first copy of a large volume can take days on a slow link. The hub shows its progress, and a copy does not start
again from zero: the index keeps the files whose pieces the daemon took, and the next copy leaves them out.

## 13. The changes of contracts

### 13.1 K10 ([work-route.md](../../contracts/work-route.md)): the proposed text

This is proposed for the next free version at the merge. It needs a read by a reviewer separate from its writer, which
[h331-design-review.md](../research/hosting/h331-design-review.md) is for version 1 of this design, and a ruling
(CON-001). R-249, item 4, asks that the actor "the hub by itself" goes into a text that a security review reads; the
review is that read for copies only.

- **A new section after Section 6.4.15, the type `application_copy`.** Members: `application`, `copy`, `known`, `keys`
  (the root key of the application, wrapped to the key of the program), `targets`. The program refuses an application
  that Anima did not install, a member that it does not know, a wrapped key that was not made for its own key, and an
  engine of a user. It reads by Sections 6.2 to 6.4 of this design: the direct read with no link and on one file
  system, the order, the stop unless `live`, the index in `index/` of the folder of the application (mode `0700`), the
  cut with the cut key, the names with the name key, the seal XChaCha20-Poly1305 with a nonce of 192 bits from the
  nonce key, the padding, the four keys from the root key through HKDF-SHA-256 with separate labels. It holds the slot
  of Section 6.4.1 only while it stops and starts services. The result has the bytes read, the bytes of new pieces, the
  count of pieces, the time, and the time of each stop. Causes: `busy`, `nothing_to_copy`, `limit_seconds`,
  `step_failed`, `place_missing` (H326).
- **A new section after it, the type `application_restore`.** The text of Section 5 of the H175 record, with the member
  `copy` and the pieces from the socket as the source, the refusals of step 5 of Section 10.1, and the member `test`
  (true: delete the places of the attempt after the check; start a service with no network for the test of the
  recipe).
- **Section 6.4.1, the socket.** Two new requests: the program gives a sealed piece to the daemon (a copy), and the
  daemon gives a sealed piece to the program (a restore). A piece is in frames of at most 1 MiB. No request gives a key
  that is not wrapped, or a part that is not sealed.
- **Section 6.4.5, where the files are.** `index/<volume>` of the folder of the application: the index of a volume.
- **Section 4, the claim.** `copyKey`: the public key of the program for copies. The member `capabilities` names
  `application_copy` and `application_restore` when the program can do them. The hub pins the first `copyKey` of a
  device (Section 8.1).
- **Section 6.2 of the settings writer.** `--show-copy-key` shows the fingerprint of the key of the program. It
  changes no setting.
- **Section 6.4.12, a new column and two rows.** The column "A schedule that a person set" (OD-HOST-140). It may ask
  only for `application_copy` and for `application_restore` with `test` true. No later type uses the column without a
  ruling of its own. The sentence "The hub makes no container item with no actor in this version" becomes: "The hub
  makes no container item with no actor, apart from the two items of the column 'A schedule that a person set'. Such
  an item names the person who set the schedule and the time of that act." The row of `application_copy`: a login or a
  browser session, Yes; an API key or an MCP tool, Yes, at most one each hour for one application, and at most one
  each day that stops a service. The row of `application_restore`: a login or a browser session, Yes, with the tier
  `name`; an API key or an MCP tool, No.

### 13.2 The bulk data plan

- The pieces of copies are bulk data. BDP1 must take pieces of any size up to 16 MiB, padded, and a name that is a
  keyed hash, not only a content hash.
- The cut by content, with an average part of about 4 MiB, is a change of OD-STO5 B (16 MiB, R-675) and of STO-001,
  which cuts a file at each 16 MiB. The ruling of the K10 text must name it.
- A new rule of the policy of STO-003 for copies: one copy of each piece at a site that is not the site of the machine
  of the application.
- A piece that the daemon sends directly to a place, with an address that the hub signs, and that the hub then checks
  (Section 6.5). Today `send-piece` sends a piece to the hub.
- STO-002 says "The hub or the client must seal each piece". Under OD-HOST-142 A, the applications program seals. That
  is a change of STO-002 and needs a ruling.
- OD-STO10 must decide whether the key store of OD-OFR10 also holds the keys of copies (Section 14, row on staff).

### 13.3 K1, K2, the command and the MCP tools

- K1: `ApplicationCopySchedule` (`on`, `at`, `days`, the ladder), `ApplicationCopy` (`id`, `startedAt`, `endedAt`,
  `state`, `offSite`, `bytes`, `newBytes`, `keep`, `asked`, `test`), `setApplicationCopySchedule`,
  `markApplicationCopy`, `queueApplicationRestore(copy, device, confirmName)`, `queueApplicationCopy` (copy now),
  `confirmCopyRecoveryKey`, `acceptDeviceCopyKey(device, fingerprint, totpCode)`. No field holds a key or a piece name.
  The recovery key is shown one time by a page of the hub, and is not a field of K1 that a command can read.
- K2: the schedule, the records of copies, the manifest index (pieces of each copy), the wrapped keys, the key
  envelopes, the pinned `copyKey` of each device, the state of the recovery key (confirmed, last tested; never the
  key), and the records of tests.
- `anima application copies`, `anima application copies set`, `anima application copies now`, `anima application
  restore --copy <id> [--device <device>]`.
- MCP: `anima_application_copies` (read) and `anima_application_copy_now` (Section 13.4). No MCP tool sets a schedule,
  deletes a copy, asks for a restore, shows or confirms a recovery key, or accepts a `copyKey`: these are trust
  decisions or secrets (CMD-030).

### 13.4 Who may do what

| Act | A login or a browser session | An API key or an MCP tool | A schedule that a person set |
| --- | --- | --- | --- |
| Set, change or end a schedule; change the ladder | Yes | No | — |
| Copy now | Yes | Yes: at most one each hour, and at most one each day that stops a service. It adds an asked copy, which never takes the place of a copy of the ladder | — |
| A copy at the time of the schedule | — | — | Yes |
| Mark a copy "keep"; delete a copy | Yes, with the tier `name` for a delete | No | — |
| Let the deletes of the ladder go on after the warning of Section 11 | Yes | No | — |
| See the recovery key one time; confirm it; type it for the yearly test | A browser session only | No | — |
| Accept a new `copyKey` of a device | Yes, with the fingerprint and a fresh second factor | No | — |
| A restore beside the live data, or into a new installation | Yes, with the tier `name` | No | Only the test of Section 10.2 |
| The switch (H192) | Its own review | No | No |

## 14. The threat model

| Threat | What stops it, or what is left |
| --- | --- |
| A place or a store machine reads the data | Only sealed and padded pieces leave the machine, with keyed names and a keyed cut |
| Staff of Anima.ing read the data of a hosted hub | The hub that holds the keys runs on machines of Anima.ing (OD-STO10 A: the hub seals). Staff are stopped only as far as HM-R8 and the key store stop them. OD-STO10 must decide for the keys of copies too (Section 13.2) |
| The daemon, or a program of the user of the daemon, reads the data | The daemon gets only sealed pieces and wrapped keys. A different `copyKey` in a claim is refused (Section 8.1). On an engine of a user, each program of that user can read the volumes with no Anima (R-246); copies are not on such an engine in this version |
| A place learns which files a copy holds from the sizes of the pieces | The cut takes its table from a key, and each piece is padded (Section 6.4). Within one application, a place still sees that two copies share a part |
| A piece is changed or replaced in a place | The seal fails, or the keyed name does not match its content: the program refuses it, and the hub gets it from a different place |
| A piece of a different application is put in a copy | The keys are of one application: such a piece does not open |
| The hub is taken over | It holds the keys and can read each copy, as it can read the files of bulk data today. It can delete copies: a delete needs the person (Section 13.4), but a hub that is taken over can do it. Object Lock on the own bucket stops that delete. The test of Section 10.2 shows a missing copy within one month |
| An API key empties the ladder with "copy now", or stops databases many times | An asked copy never takes the place of a copy of the ladder; at most one each hour, and one each day that stops a service (Section 9) |
| A ransomware in the application encrypts its data, and the copies take the encrypted data | The ladder keeps older copies by the calendar. A copy that is much different from the last one gives a warning, and the deletes of the ladder wait for a person (Section 9) |
| A restore puts old data into the live application | A restore writes only new places (H175). The switch is a separate review (H192) |
| A restored stream writes outside its place | The restore refuses a device file, `..`, an absolute path and a link that leaves the volume (Section 10.1) |
| The hub of a hosted account is lost | Its backup in Anima.ing storage holds the keys, and the key store of the pool holds the backup key (OFR-017) |
| The hub that a person hosts, and its backup, are lost in one fire | The recovery key opens the key envelopes at the other site (Section 8.2). Without the recovery key the copies cannot be read; copies do not turn on until the person confirms it |
| A copy of a database is not consistent | The services that mount a volume stop during its read, unless the recipe marks it `live`; the static test refuses `live` at a known data folder of a database. The monthly test starts a restored database where the recipe has a test. A volume marked `live` can hold a file between two writes |

## 15. Tests

1. The program: the parts of a file are the same for the same content; a change of one large file changes only nearby
   parts; a change of one small file changes one pack; the names are keyed; two applications with the same file give
   different names and different cuts.
2. The program: a file whose index entry is the same is not read; a part in `known` is not sent; a copy of an unchanged
   volume sends only the manifest.
3. The program: the stops: a volume with no `live` stops the services that mount it, and they start again also when the
   time ends; a `live` volume stops nothing; `sqlite` and `postgresql` are read first; `cache` is not read.
4. The program: the read follows no link, enters no other file system, reads each volume at its own target, and refuses
   an engine of a user.
5. The socket: no request carries a key that is not wrapped, or a part that is not sealed (a test reads each frame).
6. The seal: XChaCha20-Poly1305 with the nonce of the nonce key; the padding gives only the sizes of the list; the four
   keys come from the root key with separate labels.
7. The hub: a copy is `complete` only with each piece; `off-site` only with checked copies at a different site and a
   way to open them at a different site (a backup with the keys on a hosted hub; a confirmed recovery key and a checked
   envelope on a hub that a person hosts); a store machine at the same site never makes it `off-site`.
8. The hub: the ladder keeps the first copy of each day, week and month on a calendar of 400 days; asked copies stay
   apart, the last 3; a piece that a kept copy names is never deleted; a copy that is not complete deletes nothing; the
   warning holds the deletes; copies of a removed application end after 6 months, with a notification one week before.
9. The hub: a different `copyKey` is refused; the change needs the fingerprint and a fresh second factor.
10. The hub: a missed item gives one notification; two missed intervals give the warning; a failed test changes the
    state; a digest that the registry no longer has gives the warning.
11. The restore: a changed piece is refused; a device file, `..`, an absolute path and a link out of the volume are
    refused; the restore writes only isolated places; the test deletes only the places of its own attempt and checks
    the free disk first; a restore into a new installation on a device that replaces the lost one asks for the
    confirmation of the new home.
12. The recovery key: a new hub with the recovery key and the keys of a bucket finds and opens the envelope and the
    newest manifest with no record of the old hub.
13. Actors: an API key cannot set a schedule, delete a copy, ask for a restore or accept a `copyKey`; the item of a
    schedule names the person and the time of the schedule; the column of the schedule refuses each other type.
14. The schedule: a time that the change of the clock skips runs at the first minute after it; a time that occurs two
    times runs one time.
15. A restore with a newer recipe revision than the copy pulls the image of the copy by its digest.

A human check on a machine with an application of each kind, a restore after the application was removed, a restore
on a second machine that replaces the first, the test of the way back, and a recovery with the recovery key on a new
hub, goes in [need-human-testing.md](../need-human-testing.md) with its task (PLN-014).

## 16. Open decisions

Each is a row of the open decisions of [hosted-applications-plan.md](../plans/hosted-applications-plan.md). Section 5
of the review gives the view of the reviewer on each. It agrees with each recommendation apart from OD-HOST-143,
where this version takes its view.

### OD-HOST-1: how a copy of the data of an application is made

The question for the operator: "How does Anima copy the data of an application to another site?"

- **A.** Anima copies the volumes of the application on a schedule, as sealed pieces in the places of the bulk data
  plan (this design). It works for each application of the catalogue, with no knowledge of the application.
- **B.** The application copies itself: replication that the application supplies (a PostgreSQL replica, the sync of
  Syncthing). Anima sets it up for each application that has it.
- **C.** A for each application, and B in addition for a database of level 2 of HOST-048 (a primary and a replica),
  when that level is built.

Recommendation: C, with A first. A covers each entry with one design, and the restore and its test are the same for
each. B needs the work of each application, and a replica copies a fault or a delete at once, so it is not a copy of an
earlier day. C keeps B for the case that needs a short loss window. It does not decide HOST-004 to HOST-007 (OD-HOST-2).
The reviewer agrees.

### OD-HOST-139: a copy of a volume while its application runs

- **A.** Stop the whole project for each copy.
- **B.** By the volume: the services that mount a volume stop during its read, unless the recipe marks the volume as
  safe to read while it runs (`live`); `sqlite` and `postgresql` are never `live`; `cache` is not copied.
- **C.** B, and for PostgreSQL a dump in the container (`pg_dump`) with no stop, when HOST-041 gives Anima the knowledge
  of PostgreSQL.

Recommendation: B now, C later for PostgreSQL. A stops a photo application for hours to copy files that need no stop.
B stops a service only for a volume that the recipe does not mark, so a database in a volume of the kind `files` (a
vector store) is safe by default. C needs a command in a container, which K10 Section 6.4.13 does not permit today, so
it waits for HOST-041. Version 1 of this design read each `files` volume live; the reviewer showed that some hold a
live database, and version 2 makes the stop the default, as the reviewer asks.

### OD-HOST-140: the actor of a copy at the time of a schedule

- **A.** A new actor of K10 Section 6.4.12, "A schedule that a person set". The item names the person and the time of the
  act. It may ask only for `application_copy` and the test of the way back, and no later type uses it without a ruling
  of its own.
- **B.** No item with no person. At the time, the hub sends a reminder, and the person starts the copy.

Recommendation: A. A copy that waits for a person is not made on the night before a fault. The actor only reads data
and adds copies; it changes no live data, and its stop of a service is the one the person accepted when they set the
schedule. It is "the hub by itself" of R-249, item 4, for copies only. It needs a ruling, as K10 Section 6.4.12 asks
for each new row. The reviewer agrees for these two items only.

### OD-HOST-141: how long copies stay

- **A.** The last 7 copies.
- **B.** A ladder of calendar buckets: the first copy of each of 7 days, 4 weeks and 6 months; each number can change.
  Asked copies are kept apart, the last 3, and never take the place of a bucket. After the warning of a large change,
  the deletes wait for a person.

Recommendation: B. A fault that a person finds after two weeks (a deleted album, a ransomware) needs a copy older than 7
days. Pieces that do not change are kept once, so the ladder costs only the changes. The reviewer agrees, with the
buckets and the hold that version 2 adds.

### OD-HOST-142: who seals the pieces

- **A.** The applications program seals each piece with keys that the hub wraps to a key pair of the program. The hub
  pins the first key of each device, and a change needs a person at the machine and at the hub. The daemon carries only
  sealed pieces and wrapped keys.
- **B.** The daemon gets the keys through Section 8 of K10 (as the environment file) and seals. The user of the daemon
  can then read the data.
- **C.** The hub seals (STO-002 as it is). Each part goes through the hub with no seal.

Recommendation: A. The daemon is the program that the hub reaches, and it has no right to the data of the applications
on a system engine (R-226). With C, the data of each application crosses the link with no seal of its own, and fills the
area of transit of a hub of 20 GiB. A changes STO-002 ("The hub or the client must seal each piece") and needs a ruling.
The reviewer agrees, with the pin of the key that version 2 adds.

### OD-HOST-143: where a restore goes

- **A.** The same entry on the same device, beside the live data or as a new installation after a removal; or a new
  installation of the same entry on a device that replaces a lost one, with the confirmation of the new home of ETH-004.
- **B.** Also a new installation on a different machine while the first one lives.

Recommendation: A now, B after OD-HOST-2. Version 1 of this design recommended a restore only to the same installation
on the same machine. The reviewer disagreed: after a removal there is no installation, and after a fire there is no
machine, so the copies at another site would then have no use. Version 2 takes that view. B is the move of HOST-006,
which is not approved, so it waits for OD-HOST-2.

### OD-HOST-144: the media place in copies

- **A.** Never in a copy.
- **B.** A copy set of its own, off by default, that a person turns on, with its own schedule and its own ladder.

Recommendation: B. A media library can be 10 TB, so a copy by default would surprise a person with the cost. Some
libraries cannot be found again (photos, home videos), so a person must be able to copy them. A daily copy of such a
library needs the index of Section 6.3, and the read follows no link in the media place (H326). The reviewer agrees.

### OD-HOST-145: how much the monthly test restores

- **A.** The whole copy of each application, each month.
- **B.** The whole copy up to 50 GiB. Above that: the manifest, each volume of the kinds `sqlite` and `postgresql` in
  full, and a sample of 2 GiB of the pieces of each other volume. The test checks the free disk first, and on a hub
  that a person hosts it opens the key envelope with the recovery key one time each year.

Recommendation: B. A full test of a library of 2 TB each month reads 2 TB through the link and needs 2 TB of free disk.
The checks of STO-007 already check each piece in each place, so the sample tests the way back, not each byte. The
reviewer agrees, with the disk check and the check of the keys.

## 17. Tasks

The plan has no build task for scheduled copies yet. When OD-HOST-1 is decided, this design splits into these tasks, in
the order of CMD-030. Each gets its row in the plan then (PLN-013).

| Step | Content | Needs |
| --- | --- | --- |
| Copies 1 | The K10 text of Section 13.1, the changes of STO-001, STO-002, STO-003, OD-STO5 and the direct send of Section 13.2, read by a reviewer separate from its writer, and their rulings | This version; OD-HOST-1, OD-HOST-139 to OD-HOST-145 |
| Copies 2 | The applications program: the key pair, `--show-copy-key`, the direct read, the index, the keyed cut, the keyed names, the seal and the padding, the read by the mark `live`, the socket frames; `application_copy` | Copies 1 |
| Copies 3 | The daemon: the item, the list `known`, the direct send to a place, and `send-piece` of the pieces of a copy for own machines | Copies 2; BDP2 |
| Copies 4 | The hub: the schedule, the actor of OD-HOST-140, the pin of `copyKey`, the records, the policy rule of Section 7, `complete` and `off-site`, the ladder and the deletes, the hold, the end of copies of a removed application, the notifications, the signed addresses | Copies 3; BDP1, BDP3, BDP4 |
| Copies 5 | The recovery key and the key envelopes of a hub that a person hosts | Copies 4 |
| Copies 6 | The restore from pieces: `application_restore` with `copy`, into the same installation or a new one, and the monthly test with the start of a database, the check of the registry and the yearly check of the recovery key | Copies 4; H175 accepted (OD-HOST-75 to OD-HOST-77) |
| Copies 7 | K1, `anima application copies`, `anima application restore --copy`, the MCP read and copy now | Copies 4 |
| Copies 8 | The page of copies of an application and the line in the overview of hosting, with the mockup (PLN-019); the human check | Copies 6, Copies 7 |
| Copies 9 | A new hub that finds and opens the copies with the recovery key | Copies 5; the restore of a hub that a person hosts (VPS-006, STO-011) |
| Copies 10 | The switch to a restored copy | H192 |
| Recipes | The member `live` of `anima.volumes`, the static test against the data folders of database images, and the correction of the entries whose volume of the kind `files` holds a live database | The recipe format (Section 13 of the stage-2 proposal) |

## 18. Review and changes

The record of the review is [h331-design-review.md](../research/hosting/h331-design-review.md) (version 1 of this
design, at `59ed1ca89`). Its verdict: accept after the listed changes. Version 2 answers each finding.

| Finding | Severity | What changed |
| --- | --- | --- |
| F1 | Blocker | `off-site` now needs the pieces and a way to open them at a different site (Section 6.5). A hosted hub has its backup and the key store of the pool (OFR-017). A hub that a person hosts gets a recovery key, shown one time and confirmed before copies turn on, with key envelopes in the places that a new hub can find and open (Section 8.2); the test opens an envelope with it each year (Section 10.2). Copies 5 and 9 |
| F2 | Important | The hub pins the first `copyKey` of each device; a change needs the fingerprint from `sudo anima-hosting-settings --show-copy-key` and a fresh second factor at the hub (Section 8.1, Section 13) |
| F3 | Important | The threat row is split: places and store machines read nothing; staff of a hosted hub are stopped only by HM-R8 and the key store, and OD-STO10 must decide for these keys (Sections 13.2, 14) |
| F4 | Important | The program keeps an index of the files of each volume and reads only the files that changed; each large file starts its own parts, and small files go into packs. The index is in `index/` of the folder of the application. The first copy has a limit of 24 hours, and the next copy goes on from the index. To read only what changed, the program reads the folders on the host, so copies are on a system engine on Linux only in this version (Sections 6.2, 6.3, 13.1) |
| F5 | Important | The ladder keeps calendar buckets; asked copies are kept apart, the last 3; the warning of a large change holds the deletes; a key may ask one copy now each hour and one each day that stops a service (Sections 9, 13.4) |
| F6 | Important | The daemon sends each piece directly to Anima.ing storage or the bucket with an address that the hub signs for that piece, and the hub checks it; for own machines the copy traffic has a low priority and a cap of its own, and the page shows the time of the first copy (Section 6.5, Section 12, Section 13.2) |
| F7 | Important | OD-HOST-143 A now includes a new installation of the same entry on the same device after a removal, and on a device that replaces a lost one, with the confirmation of ETH-004 (Section 10.1). Copies of a removed application or device end after the longest step of the ladder, with a notification one week before (Section 9) |
| F8 | Important | The cut takes its table from a cut key; each piece is padded (Padmé); the seal is XChaCha20-Poly1305 with a 192-bit nonce from a keyed hash; the four keys come from one root key through HKDF with separate labels (Sections 6.4, 8.1, 13.1) |
| F9 | Important | The stop is the default: a volume is read live only when the recipe marks it `live`; the static test refuses `live` at a known data folder of a database image; the monthly test starts a restored database where the recipe has a test (Sections 6.3, 10.2, OD-HOST-139). The three entries that the review names (qdrant, weaviate, open-notebook) are not changed here: their correction is the step "Recipes" of Section 17, on its own branch |
| F10 | Minor | Taken: the hub asks the registry for each digest of each kept copy each month, with no pull, and warns when one is gone (Sections 10.2, 11) |
| F11 | Minor | Taken, each point: the order of the read and the time between reads (Sections 5, 6.3); the slot only during a stop (Section 4); `known` leaves out pieces that wait for a delete, and the delete checks again (Sections 6.4, 9); each volume at its own target (Section 6.2); the refusals of a restore and the disk check of the test (Sections 10.1, 10.2); the change of the clock (Section 4); OD-STO5 named as changed (Section 13.2); the actor as "the hub by itself" of R-249, limited to two items (Section 13.1); Object Lock for the own bucket (Section 7) |
| Section 5 | — | OD-HOST-143 now recommends the reviewer's A; OD-HOST-139, 141, 142 and 145 have the conditions of the review in their options; the other rows keep their recommendation, with which the reviewer agrees |
