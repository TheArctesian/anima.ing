# Record: design review of copies on a schedule at another site (task H331)

| Item | Value |
| --- | --- |
| Document | The read of [hosting-scheduled-copies.md](../../proposals/hosting-scheduled-copies.md) (task H331, HOST-042, OD-HOST-1) by a reviewer separate from its writer, as item 5 of R-NEW-runtipi and CON-001 ask for a change of K10. It adds no requirement (PLN-010). |
| Version | 1 |
| Date | 2026-12-20 |
| Status | Review done. Verdict: accept after the listed changes (Section 6). The design file is not changed. The open decisions stay rows OD-HOST-1 and OD-HOST-139 to OD-HOST-145 of the plan; Section 5 gives the view of the reviewer on each. |
| Reviewed at | Branch `hosted/runtipi-designs` at `59ed1ca89` |
| Scope | The design text and its proposed K10 text (its Section 13.1). The kinds of copy in the catalogue entries were read. No code, no Docker command, no contract change. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Result in short

- **The shape is right.** A copy is read by the kind of each volume, cut into sealed pieces with keyed names, kept in
  the places of the bulk data plan, and tested each month by a restore into isolated places (H175). Only the program
  sees a part with no seal. The design asks OD-HOST-1 and does not decide it, as item 4 of R-NEW-runtipi asks.
- **On a hub that a person hosts, `off-site` does not mean that the copy survives a fire.** The keys exist only on the
  hub and in its backup, and nothing says where the key of that backup is. This is a blocker (F1).
- **The claim `copyKey` can be forged by the user of the daemon**, which removes the gain of OD-HOST-142 A on a system
  engine (F2).
- **Seven points need a change** before the K10 text goes to its ruling (F3 to F9): the threat row on staff, the time
  of a daily read of a large volume, the ladder and "copy now", the relay allowance, restores after a removal, the
  chunker and the seal, the images, and live databases in volumes of the kind `files`.

## 2. What was read

- The design, all sections.
- K10 [work-route.md](../../../contracts/work-route.md): Sections 4, 6.4.1, 6.4.6, 6.4.12, 6.4.13, 15.3.
- [bulk-data-placement-plan.md](../../plans/bulk-data-placement-plan.md): STO-001 to STO-015, OD-STO5, OD-STO10.
- [hosted-offering-plan.md](../../plans/hosted-offering-plan.md): OFR-015, OFR-017, OFR-043.
- [hosted-applications-stage-2.md](../../proposals/hosted-applications-stage-2.md): HOST-042, HOST-054, Section 13.4.
- [h175-isolated-recovery.md](h175-isolated-recovery.md), Section 5.
- [rulings.md](../../rulings.md): R-226, R-236, R-246, R-249, R-NEW-runtipi. [purpose.md](../../plan/purpose.md):
  ETH-004. [extensions-plan.md](../../plans/extensions-plan.md): VLT-002.
- The member `anima.volumes` (`volume`, `copy`) of each entry in `crates/catalogue/entries/`.

## 3. Findings

### F1 (blocker): the keys of a hub that a person hosts can burn with the machine

- **Finding.** Section 8 keeps the data key and the name key only on the hub and in the daily backup of the hub,
  "sealed with its backup key". OFR-017 holds the backup key in the key store of the pool, but only for a hosted hub,
  and "No backup key is given to the owner". For a hub that a person hosts, STO-011 sends the backup to the store
  machines as pieces, and no rule says where its backup key is. The hub is often at the same site as the machine of
  the application (a home). A fire then takes the machine, the hub and each key. The pieces at the other site stay,
  and no person can open them. The page still showed `off-site`, so the person believed the copy was safe. Section
  8 says "Copies need the backup of the hub to be read", but a backup that needs the hub to be opened does not help.
- **Evidence.** Design Sections 6.4 (`off-site`), 7 and 8; OFR-017; STO-011; VPS-006 (the backup of the hub of the
  operator, not of each hub).
- **Change.** (1) A copy is `off-site` only when its pieces and a way to open them are at a site that is not the site
  of the machine: on a hosted hub, the pool key store of OFR-017; on a hub that a person hosts, a recovery key. (2) Add a
  recovery kit: the hub wraps the keys of each application (or one key that wraps them) to a recovery key that it
  shows one time, as the printed recovery key of VLT-002 and the values shown one time of H288. The person confirms
  that the key is kept before copies turn on. (3) The monthly test (Section 10.2) also opens the newest wrapped keys
  with no key of the hub, from the kit that the person typed in once, at most each year.
- **Serves.** Predictable (`off-site` must mean what a person reads).

### F2 (important): a program of the user of the daemon can give its own `copyKey`

- **Finding.** OD-HOST-142 A keeps the data from the daemon because the hub wraps the keys to the `copyKey` in the
  claim. The daemon makes the claim. A program of the user of the daemon is an accepted risk (R-236, R-246) and can
  send a claim with a key of its own. The hub then wraps each key to it, and the pieces pass through the daemon. On a
  system engine that user then reads the data of each application, which R-226 keeps from it.
- **Evidence.** Design Sections 8, 13.1 (Section 4, the claim) and OD-HOST-142; K10 Section 6.4.1 (the two programs).
- **Change.** The hub records the first `copyKey` of a device and refuses a different one. A change needs a person:
  the writer of the settings at the machine (`sudo`) shows the fingerprint, and the person types it at the hub with a
  fresh second factor. The program refuses wrapped keys that were not made for its own key (it does this already).

### F3 (important): the threat row on staff is not true for a hosted hub

- **Finding.** The row "A place, a store machine or staff read the data" says that only sealed pieces leave the
  machine. On a hosted hub, the hub that holds and can unwrap each key runs on machines of Anima.ing (OD-STO10 A: the
  hub seals). OD-STO10 also says "Whether the key store of OD-OFR10 holds these keys is not decided". Thus staff are
  stopped only as far as HM-R8 and that key store stop them.
- **Change.** Split the row: a place and a store machine read nothing; staff of a hosted hub are limited by HM-R8 and
  the key store, which OD-STO10 must decide for these keys too.

### F4 (important): a daily read of the whole volume does not fit the limit for a large library

- **Finding.** Each copy reads each byte again with `docker container cp` (Section 12). 2 TB at the 150 MB/s of a
  disk of a NAS takes about 3.7 hours of reads, before the cut, the hash and the seal, in a limit of 4 hours (Section
  6.2). Immich, Nextcloud and the media entries have libraries of that size. A copy that ends at the limit sends no
  manifest, so no copy of that day is `complete`.
- **Change.** The program keeps, for each volume, an index of the files (path, size, change time, inode) and the names
  of their parts. It reads again only a file whose entry changed, and it starts a new part at each file, so that the
  parts of a file that did not change keep their names. The K10 text names the index and where it is (the folder of
  the application, mode `0700`). The time limit grows for the first copy.

### F5 (important): "copy now" by an API key can empty the ladder and stop databases

- **Finding.** An API key may ask for "copy now" once each hour (Section 13.4). Section 9 keeps "the last 7 daily
  copies" and deletes after each new complete copy. If each copy counts as a daily copy, seven copies in seven hours
  push out each daily copy. After a ransomware encrypts the data, a key can thus replace good copies with bad ones in a
  day, and the warning of Section 11 does not stop a delete. Each such copy also stops the services of the kinds
  `sqlite` and `postgresql`: 24 stops in each day.
- **Change.** Keep the ladder by calendar buckets: the first complete copy of each day, of each week, of each month.
  A copy that a person or a key asked for is kept apart, as the last 3 such copies, and never takes the place of a
  bucket. When the warning "Most of the data … changed" fires, the hub holds each delete of the ladder of that
  application until a person reads the warning. A key may ask at most one copy now each day that stops a service.

### F6 (important): the first copy uses the relay allowance of all the hub

- **Finding.** Section 12 says that each piece of a hosted hub goes through the link and counts in the relayed bytes.
  Above the allowance, OFR-015 slows all the relayed traffic of that hub, and the public names of its applications
  count in the same allowance. A first copy of 2 TB thus slows each public route and each session of the person for
  the rest of the month.
- **Evidence.** Design Section 12; OFR-015; OFR-043.
- **Change.** For Anima.ing storage and the own bucket, the daemon sends each sealed piece directly to the place, with
  an address that the hub signs for that one piece and a short time, and the hub then checks it (STO-007). Where the
  relay is the only path, copy traffic has a lower priority and a cap of its own, and the page shows the time that the
  first copy needs.

### F7 (important): a restore after a removal or after the loss of the machine is not possible under OD-HOST-143 A

- **Finding.** Section 9 says that "a removal by mistake can be undone with a restore", and that the copies of a removed
  device stay. OD-HOST-143 A restores "Only to the same installation on the same machine, beside its live data". After
  a removal there is no installation; after a fire there is no machine. Thus the copies that the test of Section 10.2
  keeps for "the copy that a fire would leave" cannot come back until OD-HOST-143 B. Also the ladder deletes only
  "after each new copy that is `complete`": an application that is removed makes no new copy, so its copies stay with
  no end, and storage in Anima.ing storage is paid in GB-months.
- **Change.** OD-HOST-143 A includes a new installation of the same entry on the same device (after a removal) and on
  a device that replaces the lost one, with the confirmation of a new home that ETH-004 asks for. Copies of a removed
  application or device end by the calendar, at the end of the longest step of the ladder, with a notification one
  week before. Section 9 says plainly what can come back.

### F8 (important): name the chunker key and the seal, and pad the pieces

- **Finding.** Section 6.3 cuts by content with no key and seals "with a nonce from the name". A cut with no key gives
  sizes that depend only on the content. Two papers of 2025 show that a place that sees the sizes of the pieces can then
  find which known files a copy holds, and in some products recover the parameters of the cut. The seal must also be
  safe with a nonce that repeats for the same part.
- **Evidence.** [ePrint 2025/532](https://eprint.iacr.org/2025/532) (Alexeev, Percival, Zhang); [ePrint
  2025/558](https://eprint.iacr.org/2025/558) (Truong and others, attacks on Borg, Restic, Tarsnap and others).
- **Change.** The cut takes its table from a key of the application. Each sealed piece is padded to a fixed step of
  size. The seal is named in the K10 text: XChaCha20-Poly1305 with a nonce of 192 bits from a keyed hash of the part,
  or AES-GCM-SIV. The data key, the name key, the nonce key and the key of the cut come from one key of the application
  through HKDF with separate labels.

### F9 (important): some volumes of the kind `files` hold a live database

- **Finding.** Section 6.2 reads a `files` volume while the application runs. The entries mark these database folders
  as `files`: `qdrant` `storage`, `weaviate` `data` and `open-notebook` `surreal-data`. A copy read while such a
  database writes can be one that the database cannot open. The restore check (count of files, bytes, digest) does not
  find it.
- **Evidence.** The member `anima.volumes` of `crates/catalogue/entries/qdrant/entry.json`,
  `weaviate/entry.json` and `open-notebook/entry.json`. Section 13.4 of the stage-2 proposal.
- **Change.** A volume is read with its services stopped unless the recipe marks it as safe to read live. Correct the
  kinds of these three entries. The static test of the recipes refuses a volume of the kind `files` at a known data
  path of a database image. The monthly test starts the restored database where the recipe has a test of the machine.

### F10 (minor): a digest that the registry no longer serves

- **Finding.** A restore pulls each image by the digest of the manifest. A registry can delete an old image, and an
  owner can delete a version. The copy then cannot come back with its version.
- **Change.** The monthly test asks the registry for each digest of each kept copy (a request for the manifest, no
  pull) and warns when one is gone.

### F11 (minor): smaller points

- Read each volume of the kinds `sqlite` and `postgresql` first, then the volumes of the kind `files`, so that the
  files hold each file that the database names. Give in the manifest the time between the first and the last read.
- The Docker slot of K10 Section 6.4.1 is held only while a service is stopped, not for the whole copy, so that an apply
  does not wait 4 hours.
- `known` leaves out each piece that a delete of the ladder waits to remove, and the delete checks again in one
  transaction that no copy names the piece.
- `docker container cp` of a target holds each mount below that target. The program reads each volume at its own target
  and leaves out the mounts below it.
- The restore refuses a stream with a device file, a path with `..`, an absolute path, or a link that leaves the volume.
  The test of Section 10.2 deletes only the places of its own attempt, and checks the free disk first (up to 50 GiB).
- The time of the schedule in a change of the clock: a time that does not exist runs at the first minute after it, and a
  time that occurs two times runs one time.
- An average part of 4 MiB is a change of OD-STO5 B (16 MiB, R-675). Section 13.2 must name it as such for the ruling.
- The new actor of OD-HOST-140 is the hub by itself. R-249 item 4 asks that such an actor goes into the text that a
  security review reads; this record is that read for copies only. The column must not let later work types use it
  with no new ruling.
- For the own bucket, recommend Object Lock (a bucket that refuses a delete until a date), so that a hub that is taken
  over cannot delete each copy.

## 4. What holds

- The read by `docker container cp` and no command in a container keeps K10 Section 6.4.13 and SF-041.
- No MCP tool sets a schedule, deletes a copy or asks for a restore (CMD-030, Section 7 of the plan of the command line).
- A restore writes only new places and never switches (H175, H192).
- The daemon gets only sealed pieces and wrapped keys, on the condition of F2.

## 5. The open decisions of the design

| Decision | Recommendation of the design | View of the reviewer |
| --- | --- | --- |
| OD-HOST-1 | C, with A first | Agree. A replica copies a delete at once, so it is not a copy of an earlier day. |
| OD-HOST-139 | B: by the kind of each volume | Agree, with F9: a stop is the default for each volume that the recipe does not mark as safe to read live. |
| OD-HOST-140 | A: a new actor "A schedule that a person set" | Agree for `application_copy` and the test restore only, with the ruling that K10 Section 6.4.12 and R-249 item 4 ask for. |
| OD-HOST-141 | B: a ladder of 7, 4 and 6 | Agree, with calendar buckets and the hold of F5. |
| OD-HOST-142 | A: the program seals | Agree, with the pin of F2 and the ruling on STO-002 that the design names. |
| OD-HOST-143 | A: only to the same installation | Disagree as written. Take A with the change of F7: a new installation of the same entry on the same device or on a device that replaces a lost one. Without it, the copies at another site have no use after a fire. |
| OD-HOST-144 | B: a copy set of its own for the media place, off by default | Agree. A daily copy of a library of 10 TB needs the index of F4 first. The read follows no link in the media place (H326 review, F1). |
| OD-HOST-145 | B: the whole copy up to 50 GiB, else a sample | Agree, with a disk check before the test and the check of the keys of F1. |

## 6. Verdict

Accept after the listed changes. F1 must change before copies are offered on a hub that a person hosts. F2 to F9
change the K10 text of Section 13.1 and must be in the design before its ruling. F10 and F11 can change in the build
tasks.

No finding goes to [security-findings.md](../../security-findings.md) before a ruling gives it a number. The reviewer
approved nothing and changed no contract.
