---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-20) is the design of task H331 of hosted-applications-plan.md for HOST-075 and HOST-042 (R-NEW-runtipi approves HOST-075 for a design first, and says that OD-HOST-1 is not decided and that this design asks it). It waits for its read by a reviewer separate from its writer. The K10 text of Section 13 is proposed, not contract (CON-001). Nothing is built. Its open decisions are OD-HOST-1 and OD-HOST-139 to OD-HOST-145 of the plan.
---

# Proposal: copies of the data of applications on a schedule, at another site (HOST-075, task H331)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-20.
From: task H331 of [hosted-applications-plan.md](../plans/hosted-applications-plan.md). R-NEW-runtipi approves HOST-075
for a design first, and says: "OD-HOST-1 is not decided; task H331 is a design that asks it."
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it until its
review and the decisions of Section 16 (PLN-007).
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
   another site" when each of its pieces has a checked copy at a site that is not the site of the machine of the
   application.
3. A way back: the pieces come back to the machine, into new places that the application does not use (the restore
   of task H175), and then a switch with its own approval (task H192).
4. A test of the way back each month, and a report of each fault.

This design does not cover: a copy of an application that Anima did not install (an adopted project); a move of an
application to a different machine (HOST-006, OD-HOST-2); the replication of a database by the database itself
(OD-HOST-1, option B); the daily backup of the hub (STO-011, VPS-006), which is a different thing and is already
designed.

## 2. What exists

| Part | Today | Where |
| --- | --- | --- |
| The copy before an update | `docker container cp` of each mount of the stopped containers into `copies/` of the folder of the application; the kind `cache` is not copied; `copies.json` lists each copy with its bytes and digest. Accepted text, not built | HOST-054; K10 Sections 6.4.5 and 6.4.6 (version 0.6) |
| The kinds of copy | Each top-level volume of a recipe has a kind: `files`, `sqlite`, `postgresql` or `cache` | Section 13.4 of [hosted-applications-stage-2.md](hosted-applications-stage-2.md) |
| A restore into isolated places | `application_restore`: new volumes `anima-restore-<attempt>-<key>` and folders `restores/<attempt>/<key>`, a check against `copies.json`, an end with no switch. A design, not contract | [H175 record](../research/hosting/h175-isolated-recovery.md) Section 5; OD-HOST-75 to OD-HOST-77 |
| The switch to a restored copy | A different item with its own approval | Task H192 (increment 3A) |
| Bulk data | Sealed pieces of at most 16 MiB, each named by its content hash; at least two copies, at two sites when possible, in any place; three places (Anima.ing storage, the own bucket, own machines); checks at intervals; deletes in all places; a cache area of a fixed size on the hub; the hub seals | STO-001 to STO-015 (R-675); BDP1 to BDP8, none built |
| The work types of pieces | `store-piece`, `send-piece`, `check-piece`, `delete-piece` | OD-STO7; task BDP2 |
| Who may ask | "The hub makes no container item with no actor in this version" | K10 Section 6.4.12 |
| Storage places | A volume of an application can be on a second disk; the media place is shared | [hosting-storage-places.md](hosting-storage-places.md) (task H326) |

## 3. The design in short

- A person turns copies on for an application, with a time of day and the days. The default is each day at 03:00 in
  the time zone of the machine.
- At that time the hub makes the item `application_copy` for the machine, with the actor "a schedule that a person set"
  (OD-HOST-140).
- The applications program reads each volume of the application by its kind of copy (OD-HOST-139): a volume of the kind
  `files` while the application runs; a volume of the kind `sqlite` or `postgresql` with the services that mount it
  stopped; no volume of the kind `cache`.
- The program cuts each volume into pieces by their content, names each piece with a keyed hash, seals it, and gives
  the daemon only the pieces that the hub does not hold yet. The first copy sends all; a later copy sends what changed.
- The daemon sends the pieces to the hub. The hub keeps them in its place of bulk data with the policy of STO-003 and
  STO-004, and marks the copy "at another site" when each piece has a checked copy at a site that is not the site of
  the machine.
- The hub keeps a ladder of copies (OD-HOST-141) and deletes each piece that no kept copy uses.
- A restore brings the pieces of one copy back to the machine into new places. A switch is a separate step. Each month
  a test restores one copy into new places, checks it, and deletes it.
- A copy that fails, a copy that did not run, and a test that fails each give a notification.

## 4. The schedule

- A person sets it on the page of the application: on or off, the time of day, the days of the week. The command line
  sets it with `anima application copies set <application> --at 03:00 --days all`.
- The time is in the time zone of the machine, as its claim gives it. A machine with no time zone in its claim uses
  UTC, and the page says so.
- The hub makes the item within 10 minutes after the time, at a minute that it picks from the ID of the application, so
  that many applications do not start in the same minute.
- An item that a machine does not take within 6 hours expires. The copy of that day is "missed". The hub does not make
  two items of one application at a time.
- The applications program runs one item that changes Docker at a time (K10 Section 6.4.1). A copy that stops a
  service changes Docker, so it waits for an apply or a removal, and a second item gets `busy`. The hub then tries
  again after 15 minutes, at most four times.
- A machine with an application that keeps no data (no volume of the kinds `files`, `sqlite` or `postgresql`) gets no
  copy. The page says: "Nothing to copy."
- On a hosted hub, the copies of the machines of the person need the hub to be awake. A free hub that sleeps (HMD-024)
  makes no copy, and cannot keep pieces on own machines (STO-013). Copies are thus on paid plans only, or on a hub that
  a person hosts.

## 5. What a copy holds

| Part | In the copy | Why |
| --- | --- | --- |
| Each top-level volume of the kinds `files`, `sqlite` and `postgresql` | Yes, as one stream for each volume | The data of the application |
| Each `binds/<name>` of the application | Yes, as one stream for each | The data of the application (K10 Section 6.4.5) |
| A volume of the kind `cache` | No | It can be made again (Section 13.4 of the stage-2 proposal) |
| A volume in a storage place (H326) | Yes, as each volume. The manifest names its place | It is data of the application |
| The media place (H326) | No; OD-HOST-144 | It is not the data of one application |
| The Compose file and the environment file as the hub gave them | Yes: the file and the environment file, sealed in the manifest | A restore after the loss of the hub record needs them. The environment file holds secrets, so it is sealed as each piece |
| The image of each service | No: only the digest of each image | An image comes again from its registry by its digest |
| The entry ID, the recipe revision, the version of the application, the receipt of an override (H75) | Yes, in the manifest | The restore must use the same version, or a test must show that a newer one reads the data |
| Logs of the containers | No | Not data of the application (MCP-004) |

**The manifest.** For each copy, one manifest. It holds: the ID of the application; the ID of the copy; the time of the
start and of the end; the device; the entry ID and its recipe revision; the version; the digest of each image; the
override receipt, if any; and, for each volume and each bind, its name, its kind, its place name, the method of its read
(Section 6.2), its count of files and of bytes, the digest of its stream, and the ordered list of the names of its
pieces. The manifest is sealed and kept as pieces, as each other part. The hub also keeps a record of the copy with no
secret: the time, the bytes, the count of pieces, its state.

## 6. How a copy is made at the machine

### 6.1 The item

`application_copy` is a new container work type of K10 (Section 13). Its members: `application`, `copy` (a new UUID that
the hub makes), and `known`, the address of a list of the names of the pieces that the hub holds for this application.
The daemon gets that list from the hub, as it gets a file of Section 8 of K10. The item names no path and no key.

### 6.2 The read of each volume, by its kind

| Kind | The read (OD-HOST-139, option B) |
| --- | --- |
| `files` | While the application runs, `docker container cp` from the running container that mounts the volume. A file that changes during the read can be in the copy in a state between two writes |
| `sqlite`, `postgresql` | The program stops the services of the project that mount the volume, reads it with `docker container cp` from the stopped container, and starts them again. The time of the stop is in the result |
| `cache` | Not read |
| A `binds/<name>` | As `files` |

The program uses only the engine and the images of the application (SF-041). It starts no command in a container: the
read is `docker container cp`, as for HOST-054 (K10 Section 6.4.13 keeps "A scheduled command in a container" out). The
limit of a copy is `limits.seconds` of the item; the default is 4 hours. When the time ends while services are stopped,
the program starts them again first and then reports `failed` with `limit_seconds`.

### 6.3 From a stream to pieces

1. The program writes each volume as a stream of the tar format, with the files in the order of their names, and with
   the owner, the mode and the time of each file. It follows no link out of the volume (the path checks of K10 Section
   6.4.6).
2. It cuts the stream into parts by their content (content-defined chunking): at least 1 MiB, about 4 MiB on average,
   at most 16 MiB (OD-STO5). A change in one file changes only the parts near it.
3. It names each part with a keyed hash: HMAC-SHA-256 with the name key of the application (Section 8). The same part
   of the same application has the same name in each copy. A part of a different application has a different name.
4. It seals each part with the data key of the application (Section 8), with a nonce from the name, so that the same
   part gives the same sealed piece. A place holds only ciphertext (STO-002).
5. It leaves out each part whose name is in `known`.
6. It gives the daemon each new sealed piece on the socket, one at a time, in frames of at most 1 MiB, with its name
   and its length. The daemon never gets a part that is not sealed, and never gets a key.
7. After the last volume it gives the sealed manifest.

The program keeps no part on its disk after it gave the part to the daemon. A copy needs no free space of the size of
the volume on the machine: it needs room for one piece. This differs from the copy of HOST-054, which is a whole second
copy.

### 6.4 From the daemon to the places

- The daemon sends each piece to the hub with the work type `send-piece` of the bulk data plan, in its order, and waits
  for the answer of the hub before the next piece. The hub keeps the piece in its area of transit (STO-014) until a
  place holds it.
- The hub keeps each piece in its place of bulk data, with the policy of STO-003 and STO-004. The pieces of copies are
  bulk data of the class of the application.
- When the hub holds the manifest and each piece that the manifest names, the copy is `complete`.
- When each piece of the copy has a checked copy (STO-007) at a site that is not the site of the machine of the
  application, the copy is `off-site`. Anima.ing storage and the own bucket are each a site that is not a site of the
  person.
- A copy that never reaches `off-site` within 24 hours after `complete` gives a warning (Section 11).

## 7. Where the copies go

The copies go to the place of the files of the hub (OD-STO1: one place for each hub), with a second copy of each piece
by STO-004. For a copy of an application, the policy adds one rule: at least one copy of each piece is at a site that is
not the site of the machine of the application. Thus:

| Place of the files of the hub | Where the pieces of a copy are |
| --- | --- |
| Anima.ing storage (a paid hosted hub) | In Anima.ing storage. It is a different site, so a complete copy is soon `off-site` |
| The own bucket (OFR-028) | In the bucket of the person. It is a different site |
| Own machines | On store machines at a different site from the machine of the application. When the person has only one site, no copy is `off-site`. The page says: "All copies are at this site. Add a machine at a different site, or a bucket." |

A copy on a store machine at the same site counts as one of the two copies of STO-004, but never as `off-site`. A
laptop or a phone holds no piece of a copy (STO-004: "Copies on a laptop or a phone are additional copies and do not
count").

## 8. Keys and sealing

Each application with copies has two keys that the hub makes: a **data key**, which seals each piece, and a **name
key**, which names each piece. The hub keeps both sealed, as the sealing keys of STO-002, and they go in the daily
backup of the hub, sealed with its backup key (OD-OFR10, VPS-006).

How the program gets them is OD-HOST-142. The recommendation (A): the applications program has a key pair of its own
for copies, made at its install and readable only by the user that it runs as; the claim gives its public key. The hub
wraps the two keys of each application to that public key, and the daemon carries the wrapped keys with the item. The
daemon can read neither the keys nor a part. The hub can unwrap its own keys, as it can read each file of bulk data
today (STO-002, OD-STO10 A).

What this means:

- A store machine, Anima.ing storage and the bucket see only sealed pieces of at most 16 MiB with keyed names.
- The keyed name lets a place see that two copies of one application share a part. It does not let it see that two
  applications, or two persons, have the same file.
- The copy is only as safe as the backup of the hub: with no backup of the hub and its keys, no piece can be read
  again. The page of copies says: "Copies need the backup of the hub to be read." A hub that a person hosts needs the backup
  of VPS-006 before copies are on. When the hub cannot show a backup of itself that is less than two days old, the page
  of copies says so.

## 9. How long copies stay

The hub keeps copies by a ladder (OD-HOST-141, option B): the last 7 daily copies, the last 4 weekly copies (the first
copy of each week), and the last 6 monthly copies (the first copy of each month). A person can change the numbers within
1 to 30 for each step. A copy that a person marks "keep" stays until the person removes the mark.

- After each new copy that is `complete`, the hub finds the copies that the ladder no longer keeps, deletes their
  records, and deletes each piece that no kept copy names, with `delete-piece` in each place (STO-010).
- A copy that is not `complete` is never the reason that an older copy is deleted.
- The removal of an application with `volumes` true asks: "Also delete the copies?" The default is no. Copies of a
  removed application stay until their ladder ends, so a removal by mistake can be undone with a restore.
- The removal of the device keeps the copies of its applications, with the same rule.
- An account that is deleted deletes its storage (STO-010, OFR-030).

## 10. The way back

### 10.1 A restore

1. A person asks for a restore of one copy, with a login or a browser session, and types the name of the application
   (the tier `name`, R-565). An API key and an MCP tool cannot ask (Section 13.4).
2. The hub makes `application_restore` with a member `copy` (the copy ID) and the wrapped keys. It is the item of the
   H175 record, Section 5, with one change: its source is the pieces of the copy, not `copies/`.
3. The program checks the machine (H175, step 2). Each image digest of the manifest must be on the engine, or the
   program pulls it by its digest only. A version that the recipe no longer offers is still pulled by its digest.
4. The daemon gets each piece of the manifest from the hub (STO-008) and gives it to the program on the socket. The
   program checks its keyed name, opens its seal, and writes the stream into the new isolated places of H175, step 7,
   through a created container of the image of the copy that never starts. A piece that fails its check ends the item
   with `restore_unverified`; the hub then gets that piece from a different place and marks the bad one (STO-007).
5. The program reads each new place back and compares it with the manifest: count of files, bytes and digest of the
   stream (H175, step 9).
6. It ends with no switch (H175, step 10). The page shows: "Copy of 14 March restored beside the live data. Switch to
   it?"
7. The switch is task H192. Until H192 is decided and built, the restored places stay beside the live data, and a
   person can remove them.

### 10.2 The test of the way back

HOST-042 says that a copy function is built only with its way back and a test at intervals that the way back works.

- Each month, on the day after the first monthly copy, the hub makes a restore of the newest `off-site` copy of each
  application, with the actor of OD-HOST-140. It ends at step 5 of Section 10.1, and then the program deletes the
  isolated places of that restore. A test never switches.
- The test gets the pieces from a place at a different site, not from the store machine at the same site, so that it
  tests the copy that a fire would leave.
- The scope of the test is OD-HOST-145. The recommendation (B): the whole copy up to 50 GiB; above 50 GiB, the manifest,
  the volumes of the kinds `sqlite` and `postgresql` in full, and a sample of 2 GiB of the pieces of each other volume.
  The checks of STO-007 still check each piece in each place.
- The result is in the record of the copy: the date, the bytes read, the time, and `passed` or the cause.

## 11. Faults and reports

| Event | What the person sees | How |
| --- | --- | --- |
| A copy fails | "Copy of Immich failed: disk full on hdd." with the cause of the result | A notification on the channels of the operator, as for a check that goes Down (NOT-001), and an event of the hub |
| A copy is missed (the machine was off, the item expired) | "No copy of Immich today: the machine was not on." | The same, one each day at most |
| No `off-site` copy for two times the interval | "The newest copy of Immich that is at another site is 3 days old." | A warning on the page of the application and in the overview of hosting; one notification |
| The test of the way back fails | "The test of the copies of Immich failed." with the cause | A notification and an event; the state of copies of the application becomes "Not tested" |
| More than half of the bytes of a copy are new, or the copy is less than half the size of the last one | "Most of the data of Immich changed since the last copy." | A warning on the page and one notification. A ransomware that encrypts the data makes such a copy |
| A copy took long or stopped services long | The time and the time of the stop, in the list of copies | The page only |

The overview of hosting shows, for each application with copies: the time of the newest `off-site` copy, the date of the
last passed test, and the total bytes. The command line shows the same with `anima application copies <application>`.

## 12. Costs

| Cost | Who pays it | Size |
| --- | --- | --- |
| Storage in Anima.ing storage | The account: GB-months (OFR-027), in the cap of the plan (OFR-042, STO-015) | The bytes of the pieces of all kept copies. With the ladder, about the size of the data plus the changes of 17 copies |
| Storage in the own bucket | The person, to the provider of the bucket; nothing is billed by Anima (OFR-028) | The same |
| Storage on own machines | The disk of the store machines, within their storage limit (STO-005) | Two copies of each piece (STO-004) |
| Network from the machine | The link of the machine. On a hosted hub each piece goes through the link to the hub, and counts in the relayed bytes (OFR-043; for the relay allowance only, never billed) | The first copy: all the data. Each later copy: the changed parts |
| The area of transit of the hub | The disk of the hub (STO-014). A full area makes the daemon wait | At most a few pieces at a time for each copy |
| Work of the machine | Processor time to read, cut, hash and seal; disk reads | Each copy reads all the data again: a copy cannot know what changed without a read |
| Time with no service | The users of the application, for each volume of the kind `sqlite` or `postgresql` | The time to read those volumes, each day at the time of the schedule |
| The test of the way back | The network and the disk of the machine, one time each month | Up to 50 GiB, or the sample (OD-HOST-145) |

The first copy of a large volume can take days on a slow link. The hub shows its progress, and a copy does not start
again from zero: the pieces that the hub got stay, and the next copy leaves them out.

## 13. The changes of contracts

### 13.1 K10 ([work-route.md](../../contracts/work-route.md)): the proposed text

This is proposed for the next free version at the merge. It needs a read by a reviewer separate from its writer and a
ruling (CON-001).

- **A new section after Section 6.4.15, the type `application_copy`.** Members: `application`, `copy`, `known`, `keys` (the keys of
  Section 8, wrapped to the public key of the program). The program refuses an application that Anima did not install,
  a member that it does not know, and keys that do not open with its key. It reads each volume and each `binds/<name>`
  by its kind (Section 6.2 of this design), runs the steps of Section 6.3, and gives the pieces on the socket. The result
  has the bytes read, the bytes of new pieces, the count of pieces, the time, and the time of each stop of a service.
  Causes: `busy`, `nothing_to_copy`, `limit_seconds`, `step_failed`, `place_missing` (H326).
- **A new section after it, the type `application_restore`.** The text of Section 5 of the H175 record, with the member `copy` and the
  pieces from the socket as the source, and the member `test` (true: delete the places after the check).
- **Section 6.4.1, the socket.** Two new requests: the program gives a sealed piece to the daemon (a copy), and the
  daemon gives a sealed piece to the program (a restore). A piece is in frames of at most 1 MiB. No request gives a key
  or a part that is not sealed.
- **Section 4, the claim.** `copyKey`: the public key of the program for copies. The member `capabilities` names
  `application_copy` and `application_restore` when the program can do them.
- **Section 6.4.12, a new column and two rows.** The column "A schedule that a person set" (OD-HOST-140): `Yes` for
  `application_copy` and for `application_restore` with `test` true; `No` for each other type. The row of
  `application_copy`: a login or a browser session, Yes; an API key or an MCP tool, Yes, at most one each hour for one
  application. The row of `application_restore`: a login or a browser session, Yes, with the tier `name`; an API key or
  an MCP tool, No. The sentence "The hub
  makes no container item with no actor in this version" becomes: "The hub makes no container item with no actor,
  apart from the items of the column 'A schedule that a person set'. Such an item names the person who set the schedule
  and the time of that act."

### 13.2 The bulk data plan

- The pieces of copies are bulk data. BDP1 must take pieces of any size up to 16 MiB, and a name that is a keyed hash,
  not only a content hash (STO-001 cuts a file each 16 MiB; this design cuts by content).
- A new rule of the policy of STO-003 for copies: one copy of each piece at a site that is not the site of the machine
  of the application.
- STO-002 says "The hub or the client must seal each piece". Under OD-HOST-142 A, the applications program seals. That
  is a change of STO-002 and needs a ruling.

### 13.3 K1, K2, the command and the MCP tools

- K1: `ApplicationCopySchedule` (`on`, `at`, `days`, the ladder), `ApplicationCopy` (`id`, `startedAt`, `endedAt`,
  `state`, `offSite`, `bytes`, `newBytes`, `keep`, `test`), `setApplicationCopySchedule`, `markApplicationCopy`,
  `queueApplicationRestore(copy, confirmName)`, `queueApplicationCopy` (copy now). No field holds a key or a piece name.
- K2: the schedule, the records of copies, the manifest index (pieces of each copy), the wrapped keys, and the records
  of tests.
- `anima application copies`, `anima application copies set`, `anima application copies now`, `anima application
  restore --copy <id>`.
- MCP: `anima_application_copies` (read) and `anima_application_copy_now` (Section 13.4). No MCP tool sets a schedule, deletes a copy or asks for a restore: a restore is a trust decision on live data
  (CMD-030).

### 13.4 Who may do what

| Act | A login or a browser session | An API key or an MCP tool | A schedule that a person set |
| --- | --- | --- | --- |
| Set, change or end a schedule; change the ladder | Yes | No | — |
| Copy now | Yes | Yes: it reads data and adds a copy; it deletes nothing and stops a service only as a schedule does | — |
| A copy at the time of the schedule | — | — | Yes |
| Mark a copy "keep"; delete a copy | Yes, with the tier `name` for a delete | No | — |
| A restore beside the live data | Yes, with the tier `name` | No | Only the test of Section 10.2 |
| The switch (H192) | Its own review | No | No |

## 14. The threat model

| Threat | What stops it, or what is left |
| --- | --- |
| A place, a store machine or staff read the data | Only sealed pieces leave the machine. The keys are on the hub and in the program |
| The daemon, or a program of the user of the daemon, reads the data | The daemon gets only sealed pieces and wrapped keys. On an engine of a user, each program of that user can read the volumes with no Anima (R-246); this design gives it nothing more |
| A place learns which files are the same | Only within one application, by the keyed names |
| A piece is changed or replaced in a place | The seal fails, or the keyed name does not match its content: the program refuses it, and the hub gets it from a different place |
| A piece of a different application is put in a copy | The name key and the data key are of one application: such a piece does not open |
| The hub is taken over | It holds the keys and can read each copy, as it can read the files of bulk data today. It can delete copies: a delete needs the person (Section 13.4), but a hub that is taken over can do it. The test of Section 10.2 shows a missing copy within one month |
| An API key fills the storage with copies | "Copy now" adds a copy only when no copy of that application runs, and at most one each hour |
| A restore puts old data into the live application | A restore writes only new places (H175). The switch is a separate review (H192) |
| The hub and its backup are both lost | The copies cannot be read. This is the cost of keys that only the hub holds; the page says it |
| A copy of a database is not consistent | The services that mount it stop during the read (OD-HOST-139 B). A volume of the kind `files` can hold a file between two writes |
| A ransomware in the application encrypts its data, and the copies take the encrypted data | The ladder keeps older copies; a copy that is much larger or much smaller than the last one gives a warning |

## 15. Tests

1. The program: the stream of a volume is the same, byte for byte, for the same files; a change of one file changes
   only nearby parts; the names are keyed; two applications with the same file give different names.
2. The program: a part in `known` is not sent; a copy of an unchanged volume sends only the manifest.
3. The program: the kinds: `cache` is not read; `sqlite` and `postgresql` stop only the services that mount them, and
   start them again also when the time ends; `files` stops nothing.
4. The socket: no request carries a key or a part that is not sealed (a test reads each frame).
5. The hub: a copy is `complete` only with each piece; `off-site` only with checked copies at a different site; a store
   machine at the same site never makes it `off-site`.
6. The hub: the ladder keeps the right copies on a calendar of 400 days; a piece that a kept copy names is never
   deleted; a copy that is not complete deletes nothing.
7. The hub: a missed item gives one notification; two missed intervals give the warning; a failed test changes the
   state.
8. The restore: a changed piece is refused; the restore writes only isolated places; the test deletes them.
9. Actors: an API key cannot set a schedule, delete a copy or ask for a restore; the item of a schedule names the
   person and the time of the schedule.
10. A restore with a newer recipe revision than the copy pulls the image of the copy by its digest.

A human check on a machine with an application of each kind, a restore after the volumes were deleted, and the test of
the way back, goes in [need-human-testing.md](../need-human-testing.md) with its task (PLN-014).

## 16. Open decisions

Each is a row of the open decisions of [hosted-applications-plan.md](../plans/hosted-applications-plan.md).

### OD-HOST-1: how a copy of the data of an application is made

The question for the operator: "How does Anima copy the data of an application to another site?"

- **A.** Anima copies the volumes of the application on a schedule, as sealed pieces in the places of the bulk data
  plan (this design). It works for each application of the catalogue, with no knowledge of the application.
- **B.** The application copies itself: replication that the application supplies (a PostgreSQL replica, the sync of
  Syncthing). Anima sets it up for each application that has it.
- **C.** A for each application, and B in addition for a database of level 2 of HOST-048 (a primary and a replica),
  when that level is built.

Recommendation: C, with A first. A covers each entry with one design, and the restore and its test are the same for
each.
B needs the work of each application, and a replica copies a fault or a delete at once, so it is not a copy of an
earlier day. C keeps B for the case that needs a short loss window. It does not decide HOST-004 to HOST-007 (OD-HOST-2).

### OD-HOST-139: a copy of a database that runs

- **A.** Stop the whole project for each copy.
- **B.** By the kind of each volume: `files` while it runs; `sqlite` and `postgresql` with the services that mount them
  stopped; `cache` not copied.
- **C.** B, and for PostgreSQL a dump in the container (`pg_dump`) with no stop, when HOST-041 gives Anima the knowledge
  of PostgreSQL.

Recommendation: B now, C later for PostgreSQL. A stops a photo application for hours to copy files that need no stop. B
stops only the database, for the time to read it. C needs a command in a container, which K10 Section 6.4.13 does not
permit today, so it waits for HOST-041.

### OD-HOST-140: the actor of a copy at the time of a schedule

- **A.** A new actor of K10 Section 6.4.12, "A schedule that a person set". The item names the person and the time of the
  act. It may ask only for `application_copy` and the test of the way back.
- **B.** No item with no person. At the time, the hub sends a reminder, and the person starts the copy.

Recommendation: A. A copy that waits for a person is not made on the night before a fault. The actor can only read data
and add copies; it changes no data, and its stop of a database is the one the person accepted when they set the
schedule. It needs a ruling, as K10 Section 6.4.12 asks for each new row.

### OD-HOST-141: how long copies stay

- **A.** The last 7 copies.
- **B.** A ladder: 7 daily, 4 weekly, 6 monthly; each number can change.

Recommendation: B. A fault that a person finds after two weeks (a deleted album, a ransomware) needs a copy older than 7
days. Pieces that do not change are kept once, so the ladder costs only the changes.

### OD-HOST-142: who seals the pieces

- **A.** The applications program seals each piece with keys that the hub wraps to a key pair of the program. The daemon
  carries only sealed pieces and wrapped keys.
- **B.** The daemon gets the keys through Section 8 of K10 (as the environment file) and seals. The user of the daemon
  can then read the data.
- **C.** The hub seals (STO-002 as it is). Each part goes through the hub with no seal.

Recommendation: A. The daemon is the program that the hub reaches, and it has no right to the data of the applications
on a system engine (R-226). With C, the data of each application crosses the link with no seal of its own, and fills the
area of transit of a hub of 20 GiB. A changes STO-002 ("The hub or the client must seal each piece") and needs a ruling.

### OD-HOST-143: where a restore goes

- **A.** Only to the same installation on the same machine, beside its live data.
- **B.** Also to a new installation on a different machine.

Recommendation: A now, B after OD-HOST-2. B is the move of HOST-006, which is not approved. A covers the disk that fails
when the person changes the disk and keeps the machine.

### OD-HOST-144: the media place in copies

- **A.** Never in a copy.
- **B.** A copy set of its own, off by default, that a person turns on, with its own schedule and its own ladder.

Recommendation: B. A media library can be 10 TB, so a copy by default would surprise a person with the cost. Some
libraries cannot be found again (photos, home videos), so a person must be able to copy them.

### OD-HOST-145: how much the monthly test restores

- **A.** The whole copy of each application, each month.
- **B.** The whole copy up to 50 GiB. Above that: the manifest, each volume of the kinds `sqlite` and `postgresql` in
  full, and a sample of 2 GiB of the pieces of each other volume.

Recommendation: B. A full test of a library of 2 TB each month reads 2 TB through the link and needs 2 TB of free disk.
The checks of STO-007 already check each piece in each place, so the sample tests the way back, not each byte.

## 17. Tasks

The plan has no build task for scheduled copies yet. When OD-HOST-1 is decided, this design splits into these tasks, in
the order of CMD-030. Each gets its row in the plan then (PLN-013).

| Step | Content | Needs |
| --- | --- | --- |
| Copies 1 | The K10 text of Section 13.1 and the change of STO-002 and STO-003, read by a reviewer separate from its writer, and their rulings | This design; OD-HOST-1, OD-HOST-139 to OD-HOST-145 |
| Copies 2 | The applications program: the key pair, the stream of a volume, the cut by content, the keyed names, the seal, the read by kind, the socket frames; `application_copy` | Copies 1; H61 (the read with `docker container cp`) |
| Copies 3 | The daemon: the item, the list `known`, `send-piece` of the pieces of a copy | Copies 2; BDP2 |
| Copies 4 | The hub: the schedule, the actor of OD-HOST-140, the records, the policy rule of Section 7, `complete` and `off-site`, the ladder and the deletes, the notifications | Copies 3; BDP1, BDP3, BDP4 |
| Copies 5 | The restore from pieces: `application_restore` with `copy`, and the monthly test | Copies 4; H175 accepted (OD-HOST-75 to OD-HOST-77) |
| Copies 6 | K1, `anima application copies`, `anima application restore --copy`, the MCP read | Copies 4 |
| Copies 7 | The page of copies of an application and the line in the overview of hosting, with the mockup (PLN-019); the human check | Copies 5, Copies 6 |
| Copies 8 | The switch to a restored copy | H192 |
