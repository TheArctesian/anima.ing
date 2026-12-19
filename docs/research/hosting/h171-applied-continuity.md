# Record: continuity of the applied repository commit (H171)

| Item | Value |
| --- | --- |
| Document | A review record. It adds no requirement (PLN-010). |
| Version | 1.1 |
| Date | 2026-12-18 |
| Status | Proposed design. It waits for the open decisions OD-HOST-78, OD-HOST-79, OD-HOST-80, OD-HOST-81 and OD-HOST-82 (Section 9). The read stays unavailable on ordinary Hubs (R-907). |
| Task | H171 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) |
| Reviewed | Branch `hosted/h171-continuity` from `dev` at `ba08c95e1`: the H87 read ([repository_source.rs](../../../crates/hub/src/work/jobs/repository_source.rs)), the H89 claim ([configuration.rs](../../../crates/hub/src/work/jobs/store/configuration.rs)), the claim path ([hosting.rs](../../../crates/hub/src/work/jobs/hosting.rs)), the report path ([reporting.rs](../../../crates/hub/src/work/jobs/reporting.rs)) and the restore test ([continuity.rs](../../../crates/hub/tests/it/projects/forge/code/compose_source/applied/continuity.rs)) |
| Update owner | [daemon-and-hub-update-plan.md](../../plans/daemon-and-hub-update-plan.md) (ROL-034, ROL-036, ROL-064 to ROL-070) and "Rollback history release check" in [releases.md](../../procedures/releases.md) |
| Language | ASD-STE100 Simplified Technical English (STE) |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It used synthetic fixtures and disposable PostgreSQL databases only.
The new tests are disposable. They test a model of the proposed check in the test crate, not
production code. No Hub runs the model. Section 11 gives each assumption of the model. Delete the
model and its tests when the tests of the real implementation (T3 of Section 8) land.

## 1. Result in short

- **The stale SHA is reproduced.** Restore the H89 claim and the H87 record after a Back. The
  current read shows the old commit again. The tests find two more routes to the same stale
  commit: a writer that writes neither record, and a late Done for an attempt that a restore
  brought back. A restore of the whole Hub database is the fourth route.
- **No check inside the Hub database can see a restore of that whole database.** The job ledger,
  the bindings, the H89 claim and the H87 record go back together.
- **The proposed check has two layers. Both must agree.** (L) The job ledger of the Hub: no host
  work of the installation is in progress, and no host work was claimed at or after the settled
  job. Each Hub writer keeps the ledger, also a writer older than H89. (M) A receipt from the
  machine: the machine keeps the last job that it ran for each application on its own disk, and
  sends it in each signed claim. The Hub keeps it in memory only. No backup of the Hub holds it.
- **The check can only withhold.** It never makes, keeps or brings back a result.
- **The read stays disabled.** `repository_source::ENABLED` is true only in test builds. This
  record does not change that.

## 2. What the current read checks

The read `applicationAppliedSource(applicationId, deviceId)` gives a commit only when each
condition is true. Each condition reads a row of the Hub database.

| Condition | Where it is kept | Who writes it |
| --- | --- | --- |
| A settled H87 record names the job, attempt, repository, path and commit | `jobs.application_repository_source` | The claim of an Apply in a build with the switch `ENABLED` (test builds only); a verified Done report settles it |
| The binding is installed and has the same history generation | `jobs.application_machines` | Claims and reports (from 1130) |
| The H89 claim names the same job, attempt and generation | `jobs.application_configuration` | The claim of an Apply, Back or Remove (from 1131) |
| The saved source has the same repository and path | `projects.application_sources` | The operator |

In a build with the switch, the claim of an Apply, Back, Remove or catalogue override removes the
H87 record of the installation. The switch, not migration 1133, controls this:
`repository_source::claimed` returns at once when `ENABLED` is false. Each shipped Hub has
migration 1133, but it neither writes nor removes an H87 record. The H89 claim fences each writer
that has migration 1131, but only for an Apply, Back or Remove (`affected()` in
[configuration.rs](../../../crates/hub/src/work/jobs/store/configuration.rs)): a later claim
replaces it, and the read then finds no match. A writer older than 1131 writes neither row. A
restore writes both rows back.

After the release that turns the read on (T8), the release before it is an old writer of this
kind. Its Apply, Back and Remove write the H89 claim, so the H89 claim fences them. Its
`catalogue_override_apply` writes no H89 claim and does not remove the H87 record. Today a
catalogue override binds a new application (`bind_fresh`), so it cannot follow a repository
Apply on the same installation. If that changes, only layer L fences it.

## 3. Reproduction

The tests are in [witness.rs](../../../crates/hub/tests/it/projects/forge/code/compose_source/applied/witness.rs).
The modelled check is in [candidate.rs](../../../crates/hub/tests/it/projects/forge/code/compose_source/applied/witness/candidate.rs).
Each test runs the real claim, report and read of a test Hub with the signed K10 harness. A
disposable schema `h171_backup` holds copies of the rows that a backup of the Hub holds.
"Records" means the H89 claim and the H87 record. "Ledger" means the host jobs and the bindings.

| Route | Test | What the test restores | Current read | Proposed check |
| --- | --- | --- | --- | --- |
| Restore of both records after a settled Back, claimed one second after the Apply | `h171_a_restore_revives_the_old_sha_and_only_the_receipt_sees_past_the_ledger`, first part | Records | Old commit | `LATER_WORK` (the ledger) |
| A writer without either stamp claims a Back at the same instant as the Apply (the tie case) | `h171_a_writer_without_either_stamp_shows_a_stale_sha_that_the_ledger_withholds` | Records, after the claim of the Back | Old commit while the Back is `claimed`, `finishing` and done | `WORK_PENDING` (`claimed`, then `finishing` with a `running` receipt), then `LATER_WORK` (equal claim times) |
| A late Done for an attempt that the restore brought back | `h171_a_late_done_for_a_restored_attempt_settles_a_sha_that_the_receipt_withholds` | Records and ledger from the time when the Apply was finishing | Null, then the old commit after the current Hub accepts the Done again | `MACHINE_DIFFERS`. The ledger alone accepts it. |
| Restore of the whole database after a settled Back | `h171_a_restore_revives_the_old_sha_and_only_the_receipt_sees_past_the_ledger`, second part | Records and ledger | Old commit | `MACHINE_DIFFERS` (the receipt). The ledger alone accepts it: this is the negative control. |
| The H87 record names a job that the ledger does not hold | Same test as the row above, third part | The row of the settled job is deleted | Old commit | `LATER_WORK` (fail closed) |
| Recovery, then a new repository Apply | `h171_after_recovery_only_a_new_settlement_with_its_own_receipt_qualifies` | Nothing; the recovery step retires both records | The commit, null, then the new commit | Before recovery: `MACHINE_UNCONFIRMED` (no receipt), then the commit (the receipt agrees). After: `NO_REPOSITORY_APPLY` (also with an old receipt), `WORK_PENDING` (`running` receipt), `MACHINE_DIFFERS` (old receipt), then the new commit. A further Apply that only waits in the queue does not withhold the new commit. |

The writer route shows that a Hub older than migration 1131 is a real risk: it changes the
machine and leaves a matching pair in place. Today only the release procedure keeps such a Hub away from
a newer database. ROL-070 lets an older Hub start on a newer database when the release is
ROL-034 compatible. The late Done route shows that the Hub accepts a second Done for a restored
attempt. A machine that lost the answer to its final report sends it again (K10 Section 7 and
`final_replay` in [reporting.rs](../../../crates/hub/src/work/jobs/reporting.rs)).

## 4. The proposed protected check

### 4.1 Layer L: the job ledger of the Hub

The read adds two conditions on `jobs.jobs`. They read only columns that each Hub writer keeps
since migrations 0980 to 0982: `kind`, `machine_id`, `parameters->>'application'`, `state`,
`attempt` and `claimed_at`.

1. No host job of the application and machine is `claimed`, `preparing`, `running` or
   `finishing`. Else the reason is `WORK_PENDING`. The tests prove it for `claimed` and
   `finishing` only.
2. The ledger holds the settled job, and no other host job of the application and machine has
   `attempt > 0` and a `claimed_at` at or after the `claimed_at` of the settled job. A missing
   time and an equal time count as later. Else the reason is `LATER_WORK`. The H87 record has no
   foreign key to `jobs.jobs`, so a settled job that the ledger does not hold also gives
   `LATER_WORK` (fail closed). T3 keeps this rule.

The read does these checks in the same `REPEATABLE READ READ ONLY` transaction as the
current conditions. A job that only waits in the queue does not change the machine; it does not
withhold the read. Each other host job that names the application counts, also a job that only
reads, such as `application_admission`: it gives `LATER_WORK` until a new repository Apply
settles (fail closed). Layer L needs no migration. It cannot see a restore of the whole database.

Layer L uses the order of `claimed_at`. The Hub writes it from its own clock at the claim
(`claimed` in [lifecycle.rs](../../../crates/hub/src/work/jobs/lifecycle.rs)). A step back of
that clock, or two Hubs with different clocks on one database, can put a later claim before the
settled job. Layer L then accepts it, and only layer M withholds the commit.

### 4.2 Layer M: the machine receipt

**What holds it.** The applications program of the machine keeps one receipt for each managed
application. It is a small file in the folder of the application (K10 Section 6.4.5), under the
application-store lock, beside the journal `.version-transition` that the program has now. A
backup or restore of the Hub never touches it.

**Who writes it.** Only the applications program writes it:

1. `running`, with the job ID and attempt, before the first Compose command of an Apply, Back,
   Remove or catalogue override.
2. `finished`, with the job ID, attempt, outcome and the SHA-256 of the applied Compose file,
   after the outcome is known and before the daemon sends the Done report.

The program writes each state to a new file, syncs it and renames it. A crash leaves the earlier
state or the new state.

**How it travels.** The daemon asks the program for the receipts and sends them in each claim
whose `applications` is `on`, as a new optional member beside `adopted` (K10 Section 7). The
claim is signed with the key of the device (K10 Section 15.5) and checked for replay (Section
15.6). The member is complete: an application with no receipt has none on the machine.

**How the Hub keeps it.** The Hub keeps the receipts of the last accepted claim of each device
in process memory only. It never writes them to the database, to a log or to a backup. Each
claim replaces them. A claim without the member clears them. The Hub also keeps in memory the
time of each claim reply that gave the device a host item of the application. A receipt counts
only when its claim came after the last such reply. A restart of the Hub clears both.

**What the read requires.** A `finished` receipt with the same job and attempt as the settled H87
record, the outcome `succeeded`, the same Compose SHA-256, and a claim signed by the same device
key as the settlement. The proposed migration keeps the signer of the settlement in the H87
record. Else the reason is `MACHINE_UNCONFIRMED` (no receipt), `WORK_PENDING` (`running`),
`MACHINE_DIFFERS` (another job, attempt or file) or `ENROLLMENT_CHANGED` (another key).

**What it does not prove.** The receipt shows what the applications program ran last. It does
not show that the containers still run that commit. A program that has the daemon token and key
can send a false receipt, as with the adopted list (R-236). The Done report has the same limit.
"A restore of the Hub" in this record means a restore of the Hub database from its backup. A
restore of the disk of the machine also restores the receipt; the receipt then agrees with the
restored folder of the application. A whole-disk or virtual machine snapshot of a computer that
runs both the Hub and the applications program restores the Hub and the receipt together. The
check cannot see that restore.

### 4.3 Old writers, supervisors, sessions and workers

| Actor | What it can do | Why the read stays safe |
| --- | --- | --- |
| A Hub older than 1131 on the same database | It claims and settles without either record | Layer L sees its claim and its later work. Layer M sees the job that the machine ran. |
| A shipped Hub without the switch (each release before T8) on the same database | It writes and removes no H87 record. Its Apply, Back and Remove write the H89 claim; its `catalogue_override_apply` writes neither | The H89 claim fences its Apply, Back and Remove. Layer L fences each of its host jobs, also a catalogue override. Layer M sees the job that the machine ran. |
| Two Hubs with different clocks, or a step back of the Hub clock | A later claim can have an earlier `claimed_at` | Layer L can accept it. Only layer M withholds the commit. |
| A Hub without layers L and M | It cannot give the result | `ENABLED` is false in each shipped build. Recommendation: only a build with L and M turns the read on, and the switch is a property of the build, not a setting that an older build reads. |
| Two Hubs at once (ROL-064, ROL-067) | Each Hub has its own memory | Only the Hub that gets the claims has receipts. The other Hub gives `MACHINE_UNCONFIRMED`. Recommendation: a Hub in hand-over mode gives `RECOVERY_HOLD`. |
| A supervisor that starts an old binary | The same as an old Hub | The same as an old Hub. The release procedure still applies. |
| A database session, pool or prepared transaction that commits late | It changes the ledger at its commit | Layer L reads the committed ledger in each read. A claim reply goes to the machine only after the commit. |
| A machine with an older daemon | It sends no receipts | `MACHINE_UNCONFIRMED`. The capability is negotiated, as `applicationConfigurationV1`. |
| A machine after a new enrollment | Its new key signs the claims | `ENROLLMENT_CHANGED`. The current invalidation also removes both records. |

The layers do not replace the release procedure. They change what an old writer can cause: with
L and M it can make the read unavailable, but it cannot make a stale commit visible.

Today the release procedure has one ROL-036 exception in this area: "Rollback history release
check" in [releases.md](../../procedures/releases.md). The first upgrade across migration 1134
(H128) is incompatible with the previous Hub, excludes automatic rollout and needs a second
confirmation. No exception covers the release that turns the H87 read on. OD-HOST-82 asks
whether that release needs one, after T6 has run.

### 4.4 Pending work and leases

- Work in progress withholds the read twice: layer L by its state, layer M by `running`.
- A lease that runs out does not end the work on the machine. The receipt stays `running` until
  the program has an outcome. The read stays unavailable.
- A late Done for an attempt that a restore brought back can settle the H87 record again (the late
  Done route). Layer M withholds it when the machine ran other work after it.
- The read asks for no replay. A replay of a Done report to a final job does not settle a record
  (the current `final_replay`). The tests replay no work to test recovery.

### 4.5 Recovery and reopening

**A known restore.** The owner follows the release procedure: drain work, exclude old processes,
check again after shutdown and verify before reopening. Before reopening, the owner runs one more
step for this read, as in the rehearsal of the restore test: lock the job tables with `NOWAIT`,
refuse when host work is not settled, then delete each H87 record and each queued source
association. A competing session keeps the hold. After the step, each read is unavailable until
a new repository Apply settles and its receipt arrives. The last test shows that sequence. An old
receipt cannot bring back a retired record.

**An undetected restore.** The check does not detect a silent restore of the whole Hub database
(as for Projects). It detects only a machine that differs: it withholds the commit when the
machine ran other work after the restored job. When the machine ran no work after it, the restored commit is the commit that the machine
applied, and the read can show it. OD-HOST-79 asks whether this is acceptable.

**A restart of the Hub.** The receipts are lost. The read gives `MACHINE_UNCONFIRMED` until the
next claim of the machine.

## 5. Refusal matrix

Each row is an answer of the read, not an error. The read never queues, replays or changes work.

| Condition | Proposed reason | Retry rule | Test |
| --- | --- | --- | --- |
| A shipped build without the switch | `NOT_ENABLED` | Wait for a release that has the switch | None: a compile-time property |
| No settled repository Apply for the exact installation, repository and path | `NO_REPOSITORY_APPLY` | Read again after a repository Apply settles | `h87_` tests; H171 recovery test |
| Host work of the installation is in progress | `WORK_PENDING` | Read again after the work ends | H171 writer and recovery tests |
| The receipt says `running` | `WORK_PENDING` | Read again after the next claim of the machine | H171 writer and recovery tests |
| Host work was claimed at or after the settled job | `LATER_WORK` | Read again after a new repository Apply settles | H171 restore and writer tests |
| No receipt since the start of the Hub, or a daemon without the capability | `MACHINE_UNCONFIRMED` | Read again after the next claim of the machine | H171 recovery test |
| The receipt names another job, attempt or Compose file | `MACHINE_DIFFERS` | Apply again. A replay of a report does not help. | H171 restore, late Done and recovery tests |
| The settlement or receipt came from another device key | `ENROLLMENT_CHANGED` | Read again after a new repository Apply settles | `h87_same_basename_and_replaced_enrollment_cannot_prove_source` (settlement only) |
| The Hub is in hand-over mode or a recovery step holds it | `RECOVERY_HOLD` | Read again after the owner reopens | None yet |

The receipt and enrollment parts of the matrix are modelled or proposed. Only the current read
and the current settlement checks run in a Hub.

## 6. CLI, MCP and screen

**Today.** Each surface shows only that the result is unavailable. It gives no reason.

| Surface | Exact use | Answer when unavailable |
| --- | --- | --- |
| CLI | `anima containers apply-source <application> --device <machine>` (add `--json` for JSON) | "Applied repository commit: Unavailable"; JSON `null`; exit 0 |
| MCP | `anima_application_source` with `application_id` and `device_id` | `{"appliedSource": null}` |
| Screen | [AppliedSource.svelte](../../../apps/client/src/lib/hosting/source/AppliedSource.svelte) | "Unavailable". A failed read shows "The Hub could not read the applied commit." and "Read applied commit again". |

**Proposed, after OD-HOST-80.** The surfaces read the new status root (Section 7.1).

- CLI: "Applied repository commit: Unavailable" and one line "Reason: Work for this application
  runs on the machine." (one fixed sentence for each reason). JSON gives `state`, `reason`,
  `commit` and `settledAt`. An unavailable result exits 0. A failed read keeps the current failure.
- MCP: `{"appliedSource": {"state": "UNAVAILABLE", "reason": "WORK_PENDING"}}`. The reason is a
  fixed value, never text from the machine.
- Screen: "Unavailable" and the same fixed sentence. The button "Read applied commit again" stays
  only for a failed read. Recommendation: the panel offers no action that applies or replays work.
- Permission: the same as the current root. OD-HOST-80 asks whether a read key gets the
  reason.

## 7. Proposed contract diff (not applied, CON-001)

### 7.1 K1 (`contracts/schema.graphql`)

```graphql
enum AppliedSourceState { VERIFIED UNAVAILABLE }

enum AppliedSourceReason {
  NOT_ENABLED NO_REPOSITORY_APPLY WORK_PENDING LATER_WORK
  MACHINE_UNCONFIRMED MACHINE_DIFFERS ENROLLMENT_CHANGED RECOVERY_HOLD
}

"VERIFIED gives commit and settledAt. UNAVAILABLE gives one reason and no commit (H171)."
type AppliedSourceStatus {
  state: AppliedSourceState!
  reason: AppliedSourceReason
  commit: String
  settledAt: DateTime
}

# Query
"The applied commit with the reason when it is unavailable. The same rules as applicationAppliedSource."
applicationAppliedSourceStatus(applicationId: ID!, deviceId: ID!): AppliedSourceStatus!
```

`applicationAppliedSource` stays. It gives a value only when the status is `VERIFIED`. A null
cannot carry a reason, so the reason needs the new root.

### 7.2 K2 (`contracts/database.md`, migration: next free number at implementation)

- `jobs.application_repository_source` gains `settlement_signer text` (43 characters, the
  public part of the device key that signed the settled Done). Null until settlement.
- Optional: a trigger owned by the database owner on `jobs.jobs`. When a host job of an
  application becomes `claimed`, it deletes each H87 record of that application with another
  job. The runtime role cannot remove it, so it also fences a Hub binary that has no H87 code.
  It does not help against a restore. OD-HOST-81 asks for it.
- Layer L needs no schema change. The receipts are never stored (Section 4.2).

### 7.3 K10 (`contracts/work-route.md`, version number at the merge)

Proposed text for Section 7, after "The adopted list":

> **The applied receipts.** A claim whose `applications` is `on` can have the member
> `appliedReceipts`: `{ "complete": true, "receipts": [ { "application": "<uuid>",
> "job": "<uuid>", "attempt": 1, "phase": "finished", "outcome": "succeeded",
> "composeSha256": "<64 hex>" } ] }`. `phase` is `running` or `finished`; `outcome` and
> `composeSha256` are present only for `finished`. At most 256 receipts, one for each
> application. The applications program writes a receipt in the folder of the application
> (Section 6.4.5) under the application-store lock: `running` before the first Compose command
> of a job, `finished` after its outcome and before the Done report. The daemon sends the member
> in each claim when the hub offered `appliedReceiptsV1`. The hub checks the form; else it
> answers `400 MALFORMED` and gives no item to that claim. The hub keeps the receipts in memory
> only and never writes them. It uses them only to withhold the applied commit. A program that
> has the daemon token can send a false list (R-236).

## 8. Proposed follow-up tasks

T1 to T8 are proposals. The coordinator gives the task numbers. Each task waits for the open
decision that it names.

1. **T1, K10 text** (OD-HOST-78). Write the applied receipts in K10 with a reviewer
   separate from the writer.
2. **T2, machine receipt** (OD-HOST-78, T1). The applications program writes the receipt
   with atomic writes. The daemon sends it in claims with the capability. Tests in
   `anima-applications` and `daemon` for crash order, a full list and an older Hub.
3. **T3, Hub check** (OD-HOST-78, T1). Accept and keep the receipts in memory with the time
   of the last host item. Add layer L and the receipt comparison to the read. Add
   `settlement_signer` (migration: next free number). Keep the fail-closed rules of Section 4.1:
   an equal or missing claim time and a settled job that the ledger does not hold withhold the
   commit. Replace the disposable model of this record with tests of the real check, and then
   delete the model.
4. **T4, status root** (OD-HOST-80). Add `applicationAppliedSourceStatus` to K1 and give
   the fixed reasons in the CLI, the MCP tool and the screen. Update the Hosting parity inventory.
5. **T5, owner recovery step** (OD-HOST-78). Add the retirement of the H87 records to the
   restore procedure in `releases.md` and to an owner command. It refuses with unsettled host work
   and holds on a competing session.
6. **T6, update owner case** (OD-HOST-82). Add a version-gate case to the update plan: an
   older Hub on a newer database (ROL-070) while the read is on. The older Hub is the release
   before T8: a shipped build without the switch, which writes no H87 record and, for a catalogue
   override, no H89 claim (Section 2). Expected result: the read is unavailable or correct.
7. **T7, optional trigger** (OD-HOST-81). Only if the answer is A.
8. **T8, turning the read on** (OD-HOST-82, T2 to T5). A separate ruling after an
   independent review of T2 to T5.

## 9. Questions for the operator

Each question is a row of the "Open decisions" table of
[hosted-applications-plan.md](../../plans/hosted-applications-plan.md#open-decisions). The H87 row
names OD-HOST-78 for the activation of the read.

The plan rows are the owners of these questions. This list repeats them for the reader.

- OD-HOST-78. Is the protected check of R-907 the job ledger of the Hub (layer L) and a receipt that the machine keeps and sends in its signed claims (layer M, the K10 text of Section 7.3)? A: both layers; the Hub keeps the receipts in memory only. It does not detect a restore of the whole database; it withholds the commit when the machine ran other work after the restored job. B: both layers; the Hub also stores the receipts, which loses that protection. C: layer L and the owner recovery step only; a restore of the whole database is then not covered at all, so the read stays off. D: no more work; the read stays off. Recommendation: A.
- OD-HOST-79. After a restore that nobody detected, can the read show the restored commit when the machine receipt names the same job? A: yes; it is the commit that the machine applied. B: no; each restore needs the owner step first, and the Hub has no mark of a restore today. Recommendation: A.
- OD-HOST-80. Approve the K1 status root of Section 7.1, and does a read key get the reason? A: yes to both; the reasons are fixed values with no text from the machine. B: the root, with only VERIFIED or UNAVAILABLE for a read key. C: no root; the read stays null with no reason. Recommendation: A.
- OD-HOST-81. Add the trigger of the database owner that removes an H87 record at each claim of the application (Section 7.2)? A: yes, as more protection against an old writer. B: no; layers L and M are sufficient. Recommendation: A.
- OD-HOST-82. For the update owner: does the release that turns the read on (T8) need a ROL-036 exception? Today the only exception in this area is the first upgrade across migration 1134 (Section 4.3). A: no for this read, if the T6 case passes: with layers L and M an old writer can only make the read unavailable. B: yes. Recommendation: A, only after T6 passes.

## 10. Tests and commands

Run in the worktree with `DATABASE_URL` unset. `with-postgres.ts` starts a disposable cluster.

Version 1.1 (2026-12-18), with `CARGO_INCREMENTAL=0`:

| Command | Result |
| --- | --- |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --no-fail-fast -E 'test(/h87_\|h171_/)'` | Pass: 13 tests run, 13 passed |
| `cargo clippy -p anima-hub --tests -- -D warnings` | Pass |
| `cargo fmt --check -p anima-hub` | Pass |
| `bun run quality:limits` | `limits: ok` |
| `bun run quality:register`, then `bun run quality:documents` | `documents: ok`; the operator queue lists OD-HOST-78 to OD-HOST-82 |

Mutants of the model. Each was put in `candidate.rs`, run with
`bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --no-fail-fast -E 'test(/h171_/)'`,
and removed with `git checkout --`:

| Mutant | Result |
| --- | --- |
| `later.claimed_at >= settled.claimed_at` becomes `=` | Killed: 3 passed, 1 failed. The restore test gives `Verified` where the ledger must give `LATER_WORK` (a Back claimed one second later). |
| `AND later.attempt > 0` removed | Killed: 3 passed, 1 failed. The recovery test gives `LATER_WORK` where a queued Apply must not withhold the commit. |
| The `NOT EXISTS` clause for a settled job that the ledger does not hold removed | Killed: 3 passed, 1 failed. The restore test gives `Verified` where a missing settled job must give `LATER_WORK`. |

Version 1.0 (2026-12-18): `-E 'test(/h87_/)'` 9 passed; `-E 'test(/h171_/)'` 4 passed;
`-E 'test(/h87_\|h171_/)'` 13 passed. `bun run gates:changed` was not complete: `documents`,
`fmt` and `clippy` passed. The whole `anima-hub` suite did not finish on the shared machine. The
disk was full twice, and two timing tests failed at a load average above 40 and passed alone. No
failure was in a file of this task.

## 11. The model and the limits of this review

The tests run the real claim, report and read of a test Hub. The check that they add is a model.
It is in [candidate.rs](../../../crates/hub/tests/it/projects/forge/code/compose_source/applied/witness/candidate.rs).
Its assumptions:

- The machine receipt is an input of the test. No daemon or applications program writes it. The
  model takes it as correct and current, from the same device key, and from a claim after the
  last host item. It compares only the job and the attempt, not the Compose SHA-256 or the signer.
- No other writer runs while a test copies or restores rows.
- One Hub uses the database. Two Hubs at once, prepared transactions, pools and supervisors were
  reviewed, not run.
- The restore is a copy of tables in one database, not `pg_dump` and `pg_restore`. The restore of
  the ledger copies the host jobs and three columns of the bindings. A writer without either stamp
  is the current claim with both records restored after it; the binding keeps what that claim
  wrote.
- The test Hub has a test clock that does not go back. The restore test and the late Done test
  move it by one second before the claim of the Back. The recovery test moves it by one second
  before the claim of the new Apply. The writer test keeps the Back at the same instant as the
  Apply: the tie case, which counts as later work. No test moves the clock back.
- The model reads the ledger in its own query after the GraphQL read, outside the
  `REPEATABLE READ` snapshot of the read. T3 puts both in one transaction.
- `WORK_PENDING` from the ledger is tested for `claimed` and `finishing` only, not for
  `preparing` or `running`. No test has read-only host work such as `application_admission`.
- The owner recovery step is the rehearsal of the restore test, not an owner command.

Delete `witness.rs` and `candidate.rs` when the tests of T3 land.

No human check is added: nothing that a person can check is built. T3 can add one for a restore of
a test Hub with a real test machine.
