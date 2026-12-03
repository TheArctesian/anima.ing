---
kind: Plan
state: Approved. R-NEW-bulkdata approves STO-001 to STO-015 as changed. The plan has task rows BDP1 to BDP8 and no task is started. R-NEW-offering approves the rules of hosted-offering.md that BDP4 to BDP6 use
evidence: Version 2, 2026-12-03, rewritten for the hosted offering. R-NEW-bulkdata (operator, 2026-12-03: "A: approve all") approves STO-001 to STO-015 as changed; a task that rests on a rule of hosted-offering.md waits for that rule. R-NEW-bulkdata decides OD-STO1 (one place for each hub), OD-STO2 (two copies in any place), OD-STO3 (an extra backup copy on own machines), OD-STO4 (own machines on paid plans only), OD-STO11 (a downgrade waits; a failed payment makes the files read-only), OD-STO9 (at the cap, deletes and repairs at home go on), OD-STO10 (the hub seals; the gateway encrypts again), OD-STO5 (a piece is 16 MiB), OD-STO6 (new copies after 24 hours with no contact), OD-STO7 (four work types) and OD-STO8 (a cache of a fixed size). Unparked for the hosted launch (R-NEW-offering, OD-OFR12 of hosted-offering.md, operator, 2026-12-03: "B: unpark it now"); R-161 had parked it on 2026-11-18. Its direction is decided (OD-W9). Each open decision is decided. Version 3 (2026-12-03): the document moves from `proposals/` to `plans/` with task rows BDP1 to BDP8 (PLN-018); the words of STO-001 to STO-015 and of OD-STO1 to OD-STO11 do not change.
---

# Plan: bulk data in encrypted pieces, in the places that the hosted offering gives

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: the planning session of 2026-11-12. The operator asked that data be spread to other
machines by their capacity, and that the VPS not carry the storage: "it also means a lot of
storage burden on the hub no which is a VPS which is expensive". The operator agreed this form:
"okay yeah lets do that".
Version: 3. Date: 2026-12-03.
Status: the header of this document holds the state (PLN-020). History: version 1 (2026-11-12) was
written when the self-hosted operator was the only user. Parked (R-161, operator, 2026-11-18:
"B: park both"). Unparked (R-NEW-offering, OD-OFR12 of [hosted-offering.md](hosted-offering-plan.md), operator,
2026-12-03: "B: unpark it now"): a hub keeps files on the person's own machines from the hosted launch.
Version 2 (2026-12-03) fits the proposal to the hosted offering. It changes the wording of STO-001 to
STO-004, STO-006 to STO-011, adds STO-012 to STO-015, and turns each real choice into an open decision
(OD-STO1 to OD-STO11). STO-005 keeps its words. R-NEW-bulkdata approves STO-001 to STO-015 as changed (2026-12-03).
Version 3 (2026-12-03) moves the document to `plans/` and adds the section Tasks (PLN-007, PLN-018). A task that rests on a rule of hosted-offering.md (OFR-016 to
OFR-018, OFR-027 to OFR-029, OFR-042, OFR-088) uses that rule; R-NEW-offering approves these rules (2026-12-03). This plan changes FIL-001 of the extensions plan (see "What this changes in other plans").
Identifiers: STO-001 to STO-015, OD-STO1 to OD-STO11.
Map: [work-plan.md](../work-plan.md), principles ETH-003 and ETH-005.
Related: [hosted-offering.md](hosted-offering-plan.md) (OFR-021 to OFR-030, OFR-088, OD-OFR9 to OD-OFR12),
[hosted-mode.md](../proposals/hosted-mode.md) (HMD-014, HMD-024), [jobs.md](../proposals/jobs.md) (USE-006),
[coordinator-standby.md](../proposals/coordinator-standby.md) for the live database.

This document holds no price, no cost and no supplier figure (R-434).

## Problem

The extensions plan keeps all files in a Docker volume on the hub (FIL-001). Photos, documents,
export archives, database backups and model files will become large. A hosted hub has a disk of
limited size (20 GiB in the mockup of the hub overview; not verified in a requirement). Since version 1, the
hosted offering gives a hub three places for files:

1. Anima.ing storage, behind the storage gateway of the pool service (OFR-021, OFR-088). It is included
   in a paid plan. A free hub has none.
2. The person's own S3-compatible bucket (OFR-028, OFR-073).
3. The person's own machines (this proposal). A hosted hub offers this place on a paid plan only (OD-STO4); a
   self-hosted hub can always use it.

Version 1 knew only the third place, and it said that the hub keeps no bulk data. The rules for copies, backups,
free hubs, checks and the cache must now work with all three places.

## Terms

| Term | Meaning |
| --- | --- |
| Bulk data | Files and backups. Not the rows of the live database. |
| Piece | One file, or one part of a large file, after it is sealed. Its name is its content hash. |
| Place | Where pieces are kept: Anima.ing storage, the person's own bucket, or the person's own machines |
| Store machine | A machine of the person that keeps pieces |
| The person | The owner of a hosted hub. Where this document says "operator", it means the self-hosted operator. |

## What E0-5 already builds

[E0-5](../work-items/engine/E0-5.md) owns the file store. R-145 (operator, 2026-11-18) decided that it keeps
sealed pieces, named by content hash, in a folder of the hub, behind one store interface, and that it does not
wait for this proposal. From the plan row of E0-5 in the extensions plan (state of 2026-11-18): built are the data
keys of K-E5 Section 1, the file store with sealed pieces, upload, download without the location of a JPEG, and
archives. Not built: a sweep of a piece or a staging copy that a failed upload left. E0-5 itself says that no
backend and no distributed copy design is selected. FIL-005 keeps the upload limit of 256 MB with streaming.
This proposal must fit this: the one store interface is the place to add the three places; the sealing is
already built; the sweep that is not built matters for the cache (OD-STO8). E0-5 has no code for the index, the
copies, the checks or the daemon work types. These are new work. I read the work item and the plan row, not the
code; the built state is not verified in code.

## Proposal

- **STO-001.** The hub must not keep bulk data on its own disk, apart from a bounded cache (OD-STO8).
  The hub keeps the index: which piece is in which place. The place of the files of a hosted hub is one of
  the three places of the Problem (OD-STO1). The hub cuts a file into pieces of 16 MiB; a smaller file, or the
  last part of a file, makes a smaller piece (OD-STO5). The size is not measured yet.
- **STO-002.** The hub or the client must seal each piece before it leaves (FIL-002, VLT-001).
  A place holds only ciphertext, and a store machine has no key. Thus a store machine needs no permission
  like FND-003. The hub seals each piece with the data key of its class (FIL-002) for every place; Class A stays
  sealed on the client (VLT-001). The gateway of OFR-088 encrypts again at rest in Anima.ing storage (OFR-029)
  (OD-STO10). The sealing keys go into the daily backup, sealed with the backup key of OD-OFR10; the key store holds
  only that backup key (OFR-017, R-NEW-offering, 2026-12-03).
- **STO-003.** A policy must select the store machines for each piece. It must be a pure function of the
  free space, the site and the share of time that each machine is on. The person does not select the
  machines of a piece. The person selects the place (OD-STO1).
- **STO-004.** Each piece must have at least two copies, at two different sites when that is possible.
  A copy may be in any place: when the place of the hub is the person's own machines, the second copy may be
  in Anima.ing storage, where it counts in the storage of the account (STO-015), or in the person's own bucket
  (OD-STO2).
  Copies on a laptop or a phone are additional copies and do not count.
- **STO-005.** The operator must be able to set a storage limit for each machine. The default
  must leave free space on the machine (as the disk share of CAP-010 does for model files).
- **STO-006.** When a store machine has had no contact with the hub for 24 hours (OD-STO6), or its disk becomes full,
  the policy must make the missing copies in other places. A hub that sleeps does not make copies (OD-STO4).
  At the cap (OD-OFR6) and after a failed payment (OD-OFR9), repair copies into Anima.ing storage stop and the
  client warns; repair copies between the person's own machines and deletes go on (OD-STO9).
- **STO-007.** The hub must check each copy against its hash at intervals, and replace a copy
  that is damaged or missing.
- **STO-008.** When the person opens a file, the hub must get the piece from a place that is available.
  If no place with the piece is available, the client must say which machine it waits for. A hub that
  sleeps wakes for a request from a device or a browser (HMD-024, HMD-064).
- **STO-009.** The client must show, for each place and each machine, the space that Anima uses, and the pieces
  that have fewer than two copies.
- **STO-010.** When the person deletes a record, the hub must delete its pieces in all places
  (FIL-004). When an account is deleted, its storage is deleted with its hub (OFR-030).
- **STO-011.** For a self-hosted hub, the daily database backup (VPS-006) is bulk data. It goes to the
  store machines as pieces. IOS-004 is one case of this. For a paid hosted hub, the daily backup goes to
  Anima.ing storage (OD-OFR10), and an extra copy goes to the person's own machines as pieces when the hub has
  store machines (OD-STO3). The restore drill (OFR-016 to OFR-018) uses the copy in Anima.ing storage. A free
  hosted hub has no backup (OD-OFR10).
- **STO-012.** A hosted hub must have a setting for the place of its files, with the choices of OD-STO1.
  The client must show the place and the use of it. A change of place must move the pieces, and the hub must
  not delete a piece before the new place holds a checked copy of it. The choice of the person's own machines
  is offered on a paid plan only (OD-STO4). When such a hub goes back to free (OD-STO11): a downgrade must wait
  until the files are in a different place, and the client must say what to move first; after a failed payment,
  the files become read-only, stay readable, and the client asks the person to move them, within the delete on
  day 30 of OD-OFR9.
- **STO-013.** The index must be a part of the database of the hub. A paid hub has it in the daily backup
  (OD-OFR10). A free hosted hub has no backup, so it cannot keep files on own machines (OD-STO4).
- **STO-014.** The hub must keep the cache and the pieces in transit in one area of a fixed size, set below the
  free disk. The least used piece leaves the cache first. When the area is full, the hub must refuse new uploads
  and the client must say why. It must not use the space of the database (OD-STO8). The size of the area is not set.
- **STO-015.** The pieces in Anima.ing storage must count in the storage of the account (OFR-027) and in its
  cap (OFR-042). Pieces on the person's own machines and in the own bucket must not count in them (OFR-028).

## What this changes in other plans

| Item | Change |
| --- | --- |
| Extensions plan FIL-001 | The file store has three places, not only a volume on the hub. [E0-5](../work-items/engine/E0-5.md) owns the file store. |
| [OD-E1](../work-items/decisions/OD-E1.md) (where Class B data lives) | A recommendation: sealed files live in the places above; the hosted hub holds the database rows and the index. The rows of Class B data stay on the hub. [OD-E1](../work-items/decisions/OD-E1.md) is closed by R-146 (operator, 2026-11-18): Class B records are on the hosted hub, each extension with its own data key, and there is no home hub. This recommendation does not change that. |
| Design specification VPS-006 | The backup goes to more than one site. For a hosted hub, OD-STO3 decides. |
| [hosted-offering.md](hosted-offering-plan.md) OFR-029 | Sealing follows STO-002; OD-STO10 asks how it works with the gateway. |

## Open points

- A store machine must receive and send pieces. That is new work for `anima-daemon`. OD-W10 is
  decided ([jobs.md](../proposals/jobs.md)): a machine with the daemon takes work by default, so it is a store
  machine by default, inside its storage limit (STO-005). The fixed list of work types (USE-006) must
  hold four work types: `store-piece`, `send-piece`, `check-piece` and `delete-piece` (OD-STO7). Each has its own
  limit. A `check-piece` hashes the piece on the machine and sends back only the result (STO-007).
- Version 1 asked for an optional copy outside all sites of the operator (for example R2). The hosted offering
  gives it: Anima.ing storage and the own bucket. OD-STO2 asks if it counts as a copy.
- Model files are large and are not secret. They can use the same placement without sealing, or
  stay with the compute plan (PULL-001 to PULL-010). Decide with [C1](../work-items/compute/C1.md).
- The size of a piece is decided (OD-STO5: 16 MiB). The set time of STO-006 is decided (OD-STO6: 24 hours since
  the last contact).
- The question of the 20 GiB disk (a note of the orchestrating session of 2026-11-18, not words of the operator)
  is now OD-STO8.

## Needs

- A ruling number in `docs/rulings.md`.
- The work route of [jobs.md](../proposals/jobs.md).
- A change to FIL-001. [E0-5](../work-items/engine/E0-5.md) builds the file store in a folder of the hub (R-145) and
  does not wait for this proposal. The ruling must name how the store interface takes the other places.
- The storage gateway of OFR-088 (task OF4 of [hosted-offering.md](hosted-offering-plan.md)) before the first place
  that is not a machine.
- After approval: one work item in `docs/work-items/` (PLN-012), with a security review and a tier.

## Open decisions

R-NEW-bulkdata decides each row.

| Number | Decision | Recommendation | State |
| --- | --- | --- | --- |
| OD-STO1 | Who chooses the place of the files, and for what? (A) The person chooses one place for each hub; the choice covers all files of the hub. (B) The person chooses for each kind of data (files, archives, model files, backups). (C) The plan decides: paid plans use Anima.ing storage, and a free hub uses own machines. (D) The hub chooses by a policy over all three places. | A. It matches OFR-028, which moves a hub as a whole to its own bucket; the backup follows OD-STO3, so no second choice is needed. | Decided (R-NEW-bulkdata, 2026-12-03): A. The operator answered "A: one place per hub". |
| OD-STO2 | What is a copy for STO-004? (A) Keep version 1: two copies on always-on machines at two sites; with less, the hub warns and stays under-replicated. (B) Two copies in any place: Anima.ing storage or the own bucket counts as one copy, and the person with one home server meets the rule. (C) One copy is allowed, with a clear warning in the client. (D) The person needs two machines before the feature turns on. | B. The person with one home server can meet the rule, and a copy outside all sites is what version 1 asked for as optional. | Decided (R-NEW-bulkdata, 2026-12-03): B. The operator answered "B: two anywhere". |
| OD-STO3 | What does a copy of the daily backup on the person's own machines mean for a paid hosted hub (OD-OFR10: backed up daily to Anima.ing storage, counted in the storage)? (A) An extra copy, in addition to Anima.ing storage. (B) A replacement for it. (C) Not offered at launch for a hosted hub; STO-011 holds for a self-hosted hub only. (D) The person chooses between Anima.ing storage, the own bucket (OFR-028), or both. | C. It keeps OD-OFR10 as decided and the key store with the restore job (OFR-017), and an extra copy can be a later decision. | Decided (R-NEW-bulkdata, 2026-12-03): A. The operator answered "A: extra copy". |
| OD-STO4 | Can a free hosted hub (no included storage, no backup, sleeps: HMD-024) use own machines, and what happens to the piece checks (STO-006, STO-007) while it sleeps? (A) Yes. The checks run only while the hub is awake, and at each wake; the hub does not wake for a check. The client shows "not checked since" and warns that the index has no backup. (B) No. Own machines need a paid plan. (C) Yes, and the hub wakes on a schedule to run the checks. (D) Yes, and the daemon of each store machine checks its own pieces and reports at the next wake. | A, with the D check added later if the report is simple to build. Free hubs cannot be backed up (OD-OFR10), so the warning is needed; a wake for a check would make the hub run without a device (HMD-024). I did not verify the load of a wake on the pool. | Decided (R-NEW-bulkdata, 2026-12-03): B. The index and the keys of a free hub have no backup, and an unused free hub is deleted after 60 days (R-164), so files on own machines could become unreadable. The operator answered "B: paid plans only". |
| OD-STO5 | What is the size of a piece? (A) 4 MiB. (B) 16 MiB. (C) 64 MiB. (D) By the size of the file, within the 256 MB upload limit (FIL-005). | B, to measure first. A small piece means many requests to the gateway; a large piece means a long repair on a machine with a slow link. The sizes are not measured. | Decided (R-NEW-bulkdata, 2026-12-03): B. The operator answered "B: 16 MiB". |
| OD-STO6 | What is the "set time" of STO-006, after which the policy makes new copies? (A) 24 hours since the last contact of the machine. (B) 1 hour. (C) 7 days. (D) A time for each kind of machine (server, laptop). | A, counted from the last contact, and only while the hub is awake. A hub that sleeps cannot see a machine stop (OD-STO4), and a short time repairs for a machine that only restarts. The value is not measured. | Decided (R-NEW-bulkdata, 2026-12-03): A. Own machines need a paid plan (OD-STO4), so the hub is always on and counts the time. The operator answered "A: 24 hours". |
| OD-STO7 | Which work types does the daemon need (USE-006)? (A) Two: `store-piece` and `send-piece`, as in version 1. (B) One: `piece`, with a verb in its data. (C) Four: `store-piece`, `send-piece`, `check-piece`, `delete-piece`. | C. STO-007 and STO-010 need a check and a delete, and each work type can have its own limit in the fixed list. | Decided (R-NEW-bulkdata, 2026-12-03): C. The operator answered "C: four types". |
| OD-STO8 | How does the cache of STO-001 work against the 20 GiB disk of a hosted hub (not verified in a requirement)? (A) A cache and a staging area of a fixed size, set below the free disk; when it is full, new uploads are refused (STO-014); the least used piece goes first. (B) No cache: the hub streams each piece. (C) A staging area for pieces in transit only; no read cache. (D) No limit; the plan size is the limit. | A. A fixed area keeps the database from a full disk, and it covers the sweep of failed uploads that E0-5 has not built. The size of the area is not set. | Decided (R-NEW-bulkdata, 2026-12-03): A. The operator answered "A: fixed area". |
| OD-STO9 | At the cap (OD-OFR6) and at a failed payment (OD-OFR9), Anima.ing storage refuses new writes. What do repair copies (STO-006) and deletes (STO-010) do? (A) Both go on. (B) Deletes go on; repair copies in Anima.ing storage stop, and the client warns; repair on own machines goes on. (C) All writes stop. | B. A delete always frees space, and a repair copy would add stored use above the cap. | Decided (R-NEW-bulkdata, 2026-12-03): B. The operator answered "B". |
| OD-STO10 | The hub seals each piece (STO-002), and the gateway encrypts at rest again (OFR-029). Who holds which key, and what leaves the hub? (A) The hub seals with the data key of the class (FIL-002) for every place; the gateway encrypts again for Anima.ing storage only. (B) The client seals everything; the hub cannot read a piece. (C) As A, but the gateway does not encrypt a piece that is already sealed. | A. It keeps the sealing that E0-5 already builds and keeps staff from reading a file (HM-R8). Class A stays sealed on the client (VLT-001). Whether the key store of OD-OFR10 holds these keys is not decided. | Decided (R-NEW-bulkdata, 2026-12-03): A. The operator answered "A: hub seals". |
| OD-STO11 | A paid hosted hub keeps its files on the person's own machines (OD-STO4), then goes back to free: by a downgrade, or as a team member hub after a failed payment (OFR-047). What happens to the files? (A) The files become read-only; the client asks the person to move them to an own bucket, and the hub keeps the index until they are moved. (B) A downgrade is refused until the files are moved; a failed payment follows OD-OFR9 (the data is kept until day 30). (C) Both: A for a failed payment, B for a downgrade. | C. A person cannot be stopped from losing a card, but a downgrade can wait until the files are safe. | Decided (R-NEW-bulkdata, 2026-12-03): C. The operator answered "C: both". |

## Tasks

Build in the order hub API (with its contract in `contracts/`), `anima` command, MCP tool, client (CMD-030). A task is built from its row (PLN-013). R-NEW-bulkdata approves STO-001 to STO-015, so no requirement is marked "Not approved". The piece size (16 MiB) and the size of the cache area are settings to measure in the task that builds them. A change of a contract in `contracts/` needs its own ruling before the build (CON-001, PLN-018).

| Task | Content | Requirements | Needs | State |
| --- | --- | --- | --- | --- |
| BDP1 | Hub API and contract: the index of pieces in the database, pieces of 16 MiB sealed with the data key of their class, the cache and transit area of a fixed size, and the places behind the one store interface. This task builds the place "the hub folder" only. | STO-001, STO-002, STO-013, STO-014 | [E0-5](../work-items/engine/E0-5.md): it builds the sealing and the file store with one store interface. It does not build the index, the sweep of failed uploads or the work types. A ruling for the contract change (CON-001). | Not started |
| BDP2 | Daemon: the four work types `store-piece`, `send-piece`, `check-piece` and `delete-piece` in the fixed list, each with its own limit, and the storage limit of a store machine. | STO-005, STO-007 | USE-006 and OD-STO7; the work route of [jobs.md](../proposals/jobs.md) (a Draft with direction decided: build only what a ruling names); BDP1 for the contract | Not started |
| BDP3 | Hub policy on own machines: the choice of store machines, two copies at two sites, repair after 24 hours with no contact, the check of each copy, the read of a piece with the message that names the machine, the delete of pieces. | STO-003, STO-004, STO-006, STO-007, STO-008, STO-010 | BDP1, BDP2 | Not started |
| BDP4 | The places of the hosted offering: Anima.ing storage behind the storage gateway, and the own S3-compatible bucket, as places of the store interface. Copies in any place count (OD-STO2). Pieces in Anima.ing storage count in the storage and the cap of the account. At the cap and after a failed payment, repair into Anima.ing storage stops and deletes go on. The gateway encrypts again at rest. | STO-002, STO-004, STO-006, STO-010, STO-015 | BDP1; OFR-027 to OFR-029, OFR-042 and OFR-088 of [hosted-offering.md](hosted-offering-plan.md) (approved, R-NEW-offering), and its tasks OF4 and OF5 | Not started |
| BDP5 | The setting for the place of the files of a hosted hub: one place for each hub, own machines on a paid plan only, the move of pieces with no delete before a checked copy exists in the new place, the wait of a downgrade, read-only files after a failed payment. A hub that sleeps wakes for a request. | STO-008, STO-012 | BDP3, BDP4; OFR-042, OD-OFR9 and OFR-047 of [hosted-offering.md](hosted-offering-plan.md) (approved, R-NEW-offering); HMD-024 and HMD-064 of [hosted-mode.md](../proposals/hosted-mode.md) | Not started |
| BDP6 | Backups as pieces: for a self-hosted hub, the daily database backup (VPS-006) goes to the store machines; for a paid hosted hub, an extra copy goes to own machines, and the restore drill uses the copy in Anima.ing storage. | STO-011 | BDP3; VPS-006; OFR-016 to OFR-018 and OD-OFR10 of [hosted-offering.md](hosted-offering-plan.md) (approved, R-NEW-offering) | Not started |
| BDP7 | The `anima` command and the MCP tool: the place and its use, the use of each machine, the pieces with fewer than two copies, the setting of BDP5. The MCP tool takes and returns no secret (CMD-030). | STO-009, STO-012 | BDP3, BDP5 | Not started |
| BDP8 | The client: the screen of places and machines with their use and the pieces with fewer than two copies, the setting of the place, the message at the cap and at a downgrade, and the entry in [need-human-testing.md](../need-human-testing.md) for the check on real machines (PLN-014). The mockup changes in the same commit if the screen has one (PLN-019). | STO-009, STO-012, STO-014 | BDP7 | Not started |
