# Record: the private job migration and restore guard (task A5f)

| Item | Value |
| --- | --- |
| Document | The review of task A5f of [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md): the K2 change for private automatic jobs, the migration plan and the restore guard (OD-W63, R-906) |
| Version | 1.1 |
| Date | 2026-12-18 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Review record with proposals. The contract text in Section 4 is a proposal. It waits for [OD-W-NEW-privatestore](../../plan/decisions.md#7-open-decisions). The restore guard waits for [OD-W-NEW-privaterestore](../../plan/decisions.md#7-open-decisions). |
| Kind | Record. It adds no requirement (PLN-010). |

## 1. Question and scope

R-906 allows private automatic job storage and restricted reads for OD-W63. It excludes these records from ordinary job readers and controls. It says to fence older readers before an upgrade. It allows no triggers, no dispatch, no agent grants and no provider writes.

This review answers three questions:

1. Which K2 text and which migration hold the A5e candidate store safely?
2. Which steps keep every private record closed from the start of a restore until the database opens again?
3. Can an ordinary client from before private jobs find, count, stop or export a private job after such a restore?

The review used the A5e candidate (`crates/hub/src/work/projects/store/private_builds.sql`, commits `893257681`, `6280f2498` and `35a6e663e`) and the A5c fixture (`2c9f54671`). It used only a scratch PostgreSQL 17.12 cluster and the throwaway test cluster (R-009). It used no live system, no real key, no real grant and no `anima` CLI or MCP call to a hub.

## 2. Conclusions

| Point | Result |
| --- | --- |
| Separate schema with no runtime right | Accepted. A complete restore into a new database keeps every A5e revocation, row security on the six tables and the owner's append-only rights. |
| Row security as the only guard | Not sufficient. A table restore drops row security, and a hub login then reads the private row (finding F2). Row security also does not stop the owner, a superuser, a BYPASSRLS role or TRUNCATE. |
| Private records only in the private schema | Accepted. No ordinary table (`jobs.jobs`, a job log, `events.event_log`, `events.audit_log`, placement) gets a private row. So the current hub, and each older hub, cannot address a private job. The tests in Section 9 prove this for the current clients. |
| Migration | Proposed (Section 5): one inert migration with no data and no grant. The current ROL-064 upgrade with two hubs on one database is safe for it. |
| Restore guard | Proposed (Section 6): fence, closed destination, complete restore, checks, hold with a new epoch, verification through a separate login, then reopening in two steps. |
| Hub start check | Proposed addition: it accepts every partial restore of finding F1 to F3 today (finding F9). |
| Current restore paths | Not changed. `deploy/backup/restore.sh` gives CONNECT on the new database to `anima_runtime` before the restore (finding F6). They need follow-up tasks T1 and T2 before a reader of the store exists. |

## 3. Findings

The probes ran on the scratch cluster with the roles `anima_owner`, `anima_runtime` and `anima_hub` and with the default privileges of migration `0001`. The tests in Section 9 repeat F1, F2, F3, F5, F8, F9, F13 and F15 on the throwaway cluster. F14 was seen in the first run of the tests.

| Finding | What was seen | Effect |
| --- | --- | --- |
| F1 | `pg_restore --schema=private_builds` into a migrated database, after the schema was made again, gives `anima_runtime` SELECT, INSERT, UPDATE and DELETE on all six tables, USAGE on the schema and EXECUTE on `summary`. `pg_dump` writes no ACL entry for an object whose rights equal the default, so no revocation follows. Row security stays on, so a hub login counts 0 rows. | A grant without a policy. A later policy or a lost row security exposes the rows. |
| F2 | The same restore with `--table=continuity --table=consumed` drops row security on both tables. The hub login reads the `continuity` row. | An actual read by an ordinary login. |
| F3 | `pg_restore --no-privileges` gives PUBLIC EXECUTE on `summary` and gives the owner UPDATE, DELETE and TRUNCATE on `consumed`, `settled` and `retired` again. | The append-only rule of A5e is lost. |
| F4 | A complete restore into a new database from `template0`, in one transaction by the owner, keeps all A5e rights. No ACL entry exists for the schema and three tables, because their rights equal the default. | Correct, because the new database has no default privileges before the restore. |
| F5 | `REVOKE CONNECT` stops new sessions with SQLSTATE 42501. A session that is already open keeps reading. | A fence that only revokes CONNECT is not sufficient. G2 also ends the sessions. |
| F6 | `restore.sh` restores into a new database `<name>_restoring_<stamp>`, and `create_database` in `deploy/backup/pg-access.sh` grants CONNECT on it to `anima_runtime` before `pg_restore` runs. A hub connects to the configured name, so it can connect only after the rename at the end of `restore.sh`. Each other login in `anima_runtime` can connect to the new database during the restore. `require_services_stopped` checks only the Compose services `hub` and `migrate`, before and after the restore, and is skipped with `ANIMA_PG_LOCAL=1`. | The destination is not closed to the runtime group. A hub that starts after the rename connects with no check of the store. |
| F7 | A login with no right on the store reads `pg_stat_all_tables.n_live_tup`, `n_tup_ins` and `pg_class.reltuples` of the private tables. The hub has no code that reads these values. | Approximate counts are visible to each database login (OD-W-NEW-privatecounts). |
| F8 | The archive restores the `continuity` row as it was. A store that was open at the backup is open again after the restore, and the owner's summary read returns the result. | G6 holds the store and replaces the epoch before any reader. |
| F9 | The current start check (`check_runtime_role`) accepts the hub login in each case of F1 to F3. It does not check the private schema, BYPASSRLS, REPLICATION, `pg_read_all_data` or `pg_write_all_data`. | Section 4 proposes an addition to the start check (T3). |
| F10 | `deploy/backup/backup.sh` writes the row count of each table into the `.counts` manifest, also of the private tables. | Exact counts in an owner-only file (OD-W-NEW-privatecounts). |
| F11 | After H128 clearance, `anima-hub migrate` applies each later migration with no person. | An inert private migration needs no person (Section 5). |
| F12 | `pg_terminate_backend` of a hub login session needs superuser, `pg_signal_backend` or membership in the hub login. The owner role has none of these by K2. | G1 stops the supervisors first. A way to end a remaining session is a question of OD-W-NEW-privaterestore. |
| F13 | `pg_dump --schema=private_builds` as the hub login stops with "permission denied for schema private_builds" and writes no private row. | A database export with the hub's own login fails closed. |
| F14 | The CLI sends the whole file `crates/anima-cli/src/jobs/work.graphql` with each job command. The file also holds `JobStop`, and `stopJob` is in `API_KEY_REFUSED_ROOTS`. The hub checks each operation of a document, so each API key, read or write, gets FORBIDDEN "This token cannot do that. Sign in to the hub to do it." for `JobList` and `JobDetail`. This is true before the private store exists. A document with only `JobList` or `JobDetail` and the fragment `JobView` is admitted. | `anima job list`, `anima job get`, `anima_job_list`, `anima_job_get` and `anima_project_build_list` fail today for each API key: defect [DEF-NEW-jobkeys](../../work-items/defects/DEF-NEW-jobkeys.md), outside A5f. The tests in Section 9 send the whole documents with the person login, and single-operation documents with a read key. |
| F15 | `pg_restore --exclude-schema=private_builds` still restores the empty schema itself, with its ACL from the archive. | An exclusion does not remove the schema. The restore check gives `missing_table` for each table of an empty schema, and also `missing_store` when the schema is absent. |

## 4. Proposed K2 change

This is the exact proposed diff of [contracts/database.md](../../../contracts/database.md). It is not applied (CON-001). It waits for OD-W-NEW-privatestore.

```diff
 ## Rules
@@
 - H82 (R-864) allows key issuance to lock ...
+- A5 (OD-W63, R-906). The domain work/projects also owns the schema `private_builds`. It holds
+  private automatic build decisions and their terminal results only. No other table holds a
+  private record: not `jobs.jobs`, a job log, `events.event_log`, `events.audit_log`, a placement
+  table or an export. A hub that does not know the schema cannot read or address a private job.

 ## Ownership and ranges
@@
 | 2224 (A2r, R-882) | work/jobs | `jobs` | ... |
+| Next free number in 2200–2299 at implementation (A5g, OD-W63) | work/projects | `private_builds` | `continuity`, `consumed`, `standing`, `settled`, `results` and `retired`, and the function `summary(actor, request_handle)`, as the A5e candidate. Row security is on for each table, with no policy. No right for PUBLIC or `anima_runtime` on the schema, a table, a column or the function. The owner has no UPDATE, DELETE or TRUNCATE on `consumed`, `settled` and `retired`, and only UPDATE of `consumed.fk_lock`. `summary` is SECURITY INVOKER with `search_path = pg_catalog, pg_temp`. No row, trigger, rule, view, policy, sequence or SECURITY DEFINER function. |

 ## Roles (R-016, LOG-006)
@@
 - **Exceptions are explicit.** ...
+- **Private store (OD-W63).** `anima_runtime` and its members get no right on the schema
+  `private_builds`. Its migration revokes the rights that the default privileges of `0001` give.
+  A later reader gets its own role through its own ruling.
+- **Restore of the private store (OD-W63).** A database that has the schema `private_builds` is
+  restored only as the restore guard of the A5f record (`docs/research/builds/a5f-private-restore.md`)
+  says: fence the old database, restore the complete archive into a new database that admits only
+  the owner, check the store, hold it with a new epoch, verify with a compatible hub through a
+  separate login, and then open the database to `anima_runtime`. The store stays held after that.
+  A restore of the schema, of a table or with no privileges is refused.
@@
 - **Start check.** At start the hub refuses to serve ... (R-023). The hub's database URL must not set `options=-c role=…`.
+  The hub also refuses to serve when its login has BYPASSRLS or REPLICATION, is a member of
+  `pg_read_all_data` or `pg_write_all_data`, or has any right on the schema `private_builds`, or
+  when the catalog of that schema fails the restore check (OD-W63).
```

## 5. Migration plan

Write one migration at implementation (task A5g). Its number is the next free number in the Projects range 2200–2299 at that time. The coordinator assigns it. This review adds no migration file.

1. Content: the A5e candidate SQL as it is, in one transaction, run by the owner. It makes the schema, the six tables, the function, the revocations and row security.
2. No data: no `continuity` row. An empty store has nothing to hold. A later writer task inserts the row with `held` true.
3. No grant to any role, no trigger and no lock on an existing table. So the migration is safe in the ROL-064 upgrade, where the previous hub serves beside the new hub on one database. The previous hub never names the schema (ROL-034, ROL-070).
4. H128 clearance makes later migrations run with no person (F11). This migration needs no person because it is inert.
5. Recommendation for R-906 "fence older readers before upgrading": the fence is necessary before a restore and before a later step that gives a reader any right on the store. The inert migration alone does not need a fence. This is a recommendation for OD-W-NEW-privatestore, not a rule.
6. Rollback: the previous binary on the upgraded database cannot read the store. ROL-036 and the release check "Rollback history release check" in [releases.md](../../procedures/releases.md) still apply to the rest of the database.

## 6. Proposed restore guard

Each step has a model in the tests of Section 9. The model uses test SQL and test code, not production code. The proposed command for steps G6 to G9 is a question of OD-W-NEW-privaterestore.

| Step | Action, command or tool | Permission or refusal | Structured reason | Retry rule | Supporting test |
| --- | --- | --- | --- | --- | --- |
| G1 | Stop every hub process, supervisor and restart policy of the old generation. Compose: stop the services `hub` and `migrate`. | Operator. No database right. | None in the database. The fence check of G2 finds a remaining session. | Stop again, then go to G2. | Not in the gates (proposed human check H1). |
| G2 | Fence the old database as the owner: `REVOKE CONNECT, TEMPORARY ON DATABASE <old> FROM PUBLIC, anima_runtime` and from each role with its own CONNECT. End each remaining non-owner session with `pg_terminate_backend` (needs F12). Then run the fence check. | A new hub session gets SQLSTATE 42501 "permission denied for database". | Fence check codes: `reader_connect`, `open_session`, `prepared_transaction`, `replication_slot`, `standby`. | End sessions again for up to 30 seconds. After that, stop and resolve each code by hand. | `a5f_private_jobs_stay_denied_from_the_fence_through_reopening` (step `fence`) |
| G3 | Make the archive as the owner after G2: `pg_dump --format=custom`, as `backup.sh` does with its snapshot. Keep the epoch of the store (`SELECT epoch FROM private_builds.continuity`) for G6. | Owner only. | `pg_dump` exit status. | Make the archive again. | Same test |
| G4 | Make the destination: `CREATE DATABASE <new> OWNER <owner> TEMPLATE template0`, then `REVOKE CONNECT, TEMPORARY ON DATABASE <new> FROM PUBLIC`. Give no CONNECT to `anima_runtime` (F6). | Each runtime login gets 42501 before, during and after the restore. | 42501 | Not applicable. | Same test (step `restore_closed`), with the restore stopped by a catalog lock |
| G5 | Restore the complete archive as the owner: `pg_restore --exit-on-error --single-transaction`. Use no `--schema`, `--table`, `--no-privileges`, `--no-owner`, `--use-list` or `--section`. | Owner only. | `pg_restore` exit status. | Drop the destination and go to G4. | Same test, and `a5f_restoring_the_store_alone_fails_the_restore_check` for F1 to F3 |
| G6 | Run the restore check as the owner, with the epoch of G3. Hold the store and replace its epoch: `UPDATE private_builds.continuity SET held = true, older_readers_fenced = false, epoch = gen_random_uuid()`. Run the check again. | Owner only. Runtime logins still get 42501. | Restore check codes (Section 7). `epoch_not_replaced` stays until the epoch is replaced, also for an archive taken while the store was held. | No repair in place. Drop the destination and go to G4. | Same test (step `hold`) |
| G7 | Verify with the compatible hub: give CONNECT on `<new>` to a separate verification login in `anima_runtime`. Run the hub start check and the read-only checks through it. Then revoke CONNECT and drop the login. | The hub login still gets 42501. The verification login gets 42501 for each private read. | `extra_connect` names the verification login while it exists. The start check returns its `Refusal`. | Fix the cause and repeat G7. Never start the previous binary on this database. | Same test (step `verify`) |
| G8 | Open the database: `GRANT CONNECT ON DATABASE <new> TO anima_runtime`. Run the restore check with the logins that will connect. Start the compatible hub. | Hub logins connect. Each private read gets 42501. | Restore check codes. | Revoke CONNECT and go to G6. | Same test (step `reopen`) |
| G9 | Open the store. Not part of A5f. No decision from before the restore is served again, because its epoch is old. | A separate later decision. | Not applicable. | Not applicable. | Same test: the summary stays empty after a later reopening of the store |

## 7. Role and grant checklist

`crates/hub/tests/fixtures/private_restore_check.sql` is the model of this checklist. It returns one row for each refusal. No row means pass. `$1` names the logins that the reopening admits, and `$2` is the epoch of the old database (G3). The check reads the `continuity` row only when its table exists, so a missing store is a refusal and not an error.

| Code | Refuses | Test |
| --- | --- | --- |
| `missing_store` | The schema is missing. | `partial.rs`: the installation with no store |
| `missing_table` | One of the six tables is missing. | `partial.rs` |
| `unexpected_object` | Any other table, view, sequence or function in the schema, a trigger or a rule on a store table, or an event trigger in the database. | `refusals.rs`: a trigger. Not tested: a view, a sequence, another function, a rule, an event trigger |
| `policy_present` | A row security policy on a store table. | `refusals.rs` |
| `foreign_owner` | The schema, a table or the function has an owner other than the database owner. | `refusals.rs`: a table. Not tested: the schema, the function |
| `row_security_off` | A store table without row security. | `partial.rs` |
| `non_owner_privilege` | Any right of any other role, PUBLIC included, on the schema, a table, a column or the function. This covers inherited and default grants, TRUNCATE, REFERENCES, TRIGGER and MAINTAIN. | `partial.rs`, `refusals.rs` |
| `owner_can_rewrite` | Owner UPDATE, DELETE or TRUNCATE on `consumed`, `settled` or `retired`, or an owner column right other than UPDATE of `consumed.fk_lock`. | `partial.rs` |
| `default_privilege` | A default privilege entry for the schema itself. | `refusals.rs` |
| `unsafe_function` | `summary` is SECURITY DEFINER or has no fixed `search_path`. | `refusals.rs`: SECURITY DEFINER. Not tested: no `search_path` |
| `continuity_not_held` | More than one `continuity` row, or a row that is not held or that says older readers are fenced. | `restore.rs`: step `hold` |
| `epoch_not_replaced` | The `continuity` row still has the epoch of the old database. | `restore.rs`, `partial.rs`, and `refusals.rs`: an archive taken while the store was held |
| `public_connect` | PUBLIC has CONNECT or TEMPORARY on the database. | `refusals.rs` |
| `extra_connect` | A role other than the owner and `anima_runtime` has its own CONNECT. | `restore.rs`: step `verify` |
| `privileged_reader` | `anima_runtime` or an admitted login is superuser, has BYPASSRLS, REPLICATION or CREATEROLE, is a member of the owner, or is a member of `pg_read_all_data`, `pg_write_all_data`, `pg_maintain` or a server file or program role. A selectable role counts as a member. | `refusals.rs`: BYPASSRLS, `pg_read_all_data`, superuser, member of the owner. Not tested: REPLICATION, CREATEROLE, the other roles |

The proposed production check names every member of `anima_runtime`, because one cluster serves one installation (K2). The model names only the test's own logins, because the shared test cluster holds the roles of other tests.

The fence check (`crates/hub/tests/fixtures/private_fence_check.sql`) has these codes:

| Code | Refuses | Test |
| --- | --- | --- |
| `reader_connect` | A role other than the owner, PUBLIC included, has CONNECT or TEMPORARY. | `restore.rs`: step `fence` |
| `open_session` | A client session of a role other than the owner is open. | `restore.rs`: step `fence` |
| `replication_slot` | A slot of this database, or a physical slot. | `restore.rs`: a physical slot for a moment |
| `prepared_transaction` | A prepared transaction of this database. | Not tested: the throwaway cluster has `max_prepared_transactions` 0 |
| `standby` | A standby that streams from the cluster. | Not tested: the throwaway cluster has no standby |

No row of the fence check does not mean that no role can connect. A superuser or a member of the owner role connects with no CONNECT right. G1 stops such programs, and `privileged_reader` refuses such a login among the readers that the reopening admits.

## 8. Ordinary readers after the reopening

The test makes a person login and a read key on the old database, through the hub login. The same token and key then ask the reopened database through the hub login. The test requires each answer to equal its answer from before the store existed. The login sends the CLI's own files whole, with their operation name, as the CLI sends them. The key sends one operation of `work.graphql` alone with the fragment `JobView`, as one document for each operation would (F14).

| Reader | Client document or call | Credential | Result |
| --- | --- | --- | --- |
| Pages | `JobList`, first 1, then `after` the end cursor, for the fixture's project | Login | The two ordinary jobs only. `hasNextPage` true, then false. |
| Export | `JobList`, first 100 (`anima job list --json`, MCP `anima_job_list`) | Login (whole document) and read key (`JobList` alone) | The two ordinary jobs only. |
| Counts | `anima-hub busy` counts (`builds::running_jobs`, `sessions::live_total`) | Hub login pool | Equal before and after. |
| Logs | `JobDetail` and `BuildJobLog` for the decision ID and the handle | Login, and read key (`JobDetail` alone) | `job` is null. The build log answer is equal before and after. |
| Placement | `ProjectBuildPlacementGet` for the fixture's project | Login | Equal before and after. |
| Cancellation | `JobStop` and `ReleaseCancel` for the decision ID and the handle | Login | `stopJob` is false. `cancelBuildJob` answers NOT_FOUND "No such build job.", before and after. |
| Status | `SourceBuildStatus` for the decision ID and the handle | Login | `sourceBuild` is null. |
| Database export | `pg_dump --schema=private_builds` | Hub login | Refused: "permission denied for schema private_builds" (F13). |

This proves the result for the hub's readers only. Each database login still reads approximate counts of the private tables (F7), and the backup manifest holds exact counts (F10).

## 9. Tests and gates

The tests exercise a model, not production code. The fence check, the restore check and each guard step are test SQL and test code. They act on actual LOGIN roles in `anima_runtime`, on a second database in the throwaway cluster, and on the PostgreSQL 17 `pg_dump` and `pg_restore`. Delete them when the tests of the guard's own implementation land (T1 to T4).

The model assumes:

- No live writer, trigger or dispatch for private jobs. The only private rows come from the A5e fixture.
- One installation in the cluster. The checklist names only the test's own logins (Section 7).
- Hub processes and supervisors are already stopped (G1). The test ends the remaining session as superuser.
- The test superuser is the database owner, and trust authentication is used.
- No standby or prepared transaction exists. The test makes one physical replication slot for a moment, in the step `fence` only, and no other test reads the fence check.

| Test | File | What it proves |
| --- | --- | --- |
| `a5f_private_jobs_stay_denied_from_the_fence_through_reopening` | `crates/hub/tests/it/projects/builds/privacy/restore.rs` | G2 to G9 in order. The old login cannot reconnect after the fence. Two runtime logins get 42501 before, during and after the restore. The restored store is open (F8) until the guard holds it. The verification login and then the hub login get 42501 for each private read. The old clients see what they saw before the store existed (Section 8). |
| `a5f_restoring_the_store_alone_fails_the_restore_check` | `crates/hub/tests/it/projects/builds/privacy/restore/partial.rs` | F1 to F3 and F9: the start check accepts each case, the restore check refuses it, and the hub login reads 0, 1 and 0 `continuity` rows. An installation with no store gives `missing_store`. |
| `a5f_the_restore_check_refuses_open_objects_and_privileged_readers` | `crates/hub/tests/it/projects/builds/privacy/restore/refusals.rs` | The codes of Section 7 that the other tests do not reach. Each change runs in a transaction that is rolled back. |

Commands and results:

All runs were on 2026-12-18, on a shared computer with a load of 40 to 120.

| Command | Result |
| --- | --- |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it a5c_ a5e_ a5f_ bundled` (first run) | The A5c, A5e and bundled tests passed. The two A5f tests failed for causes in the tests: the destination name was truncated to the 63 characters of the source name, the read key was refused (F14), and the exclusion restored the empty schema (F15). The tests were corrected. |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it a5f_` | 2 passed. |
| `CARGO_INCREMENTAL=0 bun run gates:changed` | Documents, format and Clippy (`anima-hub`, `anima-daemon`, `anima-cli`, `anima-app`) passed after two pedantic corrections in the test files. The hub tests stopped after 1861 of 5308 tests: 1859 passed, and two MET-017 timing tests failed with `PoolTimedOut`. |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub met_017_refusal_events_that_wait_hold_no_request_turn met_017_a_second_push_of_a_device_is_unavailable_at_once` | 2 passed. The two failures were load. The other 3447 hub tests did not run on this computer. |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it listening:: projects::builds:: --no-fail-fast` | 30 passed, both A5f tests included. 1 failed: `db_002_r_016_the_hub_migrates_and_serves_on_the_bundled_database`, "rollback history upgrade held" after `migrate`. It failed again when it ran alone. |
| `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:baseline -- --base origin/dev`, `quality:documents` | ok |

The bundled test failure is not in A5f. The test passed once in the first run. The probe `migrate --check-history` (`crates/hub/src/main/local_history.rs`) requires that `floor(extract(epoch FROM pg_postmaster_start_time()))` equals the start time in line 3 of `postmaster.pid`. PostgreSQL writes these two values at different times during start. On this computer, five starts of a scratch cluster gave a difference of 2 to 6 seconds each time. So the probe holds when a start takes one second or more: defect [DEF-NEW-historystart](../../work-items/defects/DEF-NEW-historystart.md). The change of A5f to `bundled.rs` only moves the search for the PostgreSQL folder into `postgres_folder()`.

The disk had less than 15 GB free at the end of version 1.0, so no further build or test ran then.

Version 1.1 corrects the findings of the independent review (2026-12-18). Its runs:

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/a5f_/)'` | 3 passed: the two tests above and `a5f_the_restore_check_refuses_open_objects_and_privileged_readers`. |
| The same command, with the clause `privileged_reader` deleted from `private_restore_check.sql` | `a5f_the_restore_check_refuses_open_objects_and_privileged_readers` failed at its first case (BYPASSRLS gave no refusal). The other two passed. The clause was restored with `git checkout --`. |
| `cargo fmt --check -p anima-hub` and `CARGO_INCREMENTAL=0 cargo clippy -p anima-hub --test it -- -D warnings` | Passed after two pedantic corrections. |
| `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:documents` | ok |

## 10. Open decisions

These rows are in [Section 7 of the work plan](../../plan/decisions.md#7-open-decisions):

- OD-W-NEW-privatestore: the K2 diff of Section 4 and the migration plan of Section 5. Task A5g waits for it.
- OD-W-NEW-privaterestore: the restore guard of Section 6, the epoch rule and who opens the database again. T1 to T4 and any later reader of the store wait for it.
- OD-W-NEW-privatecounts: the counts of F7 and F10.

## 11. Proposed follow-up tasks

The coordinator gives the numbers.

| Proposal | Content | Needs |
| --- | --- | --- |
| T1 | Make the Compose restore (`deploy/backup/restore.sh`, `pg-access.sh`) follow G2 to G8: a closed destination, the fence check, the restore check, the hold and a separate opening step. | OD-W-NEW-privaterestore |
| T2 | The same for the bundled restore (`anima-database` `backup::restore`) and the root copy of `anima-local-hub` (ROL-054). | OD-W-NEW-privaterestore |
| T3 | Add the start check addition of Section 4 and its refusals to the hub. | OD-W-NEW-privatestore |
| T4 | Give the owner a command that runs G6 to G8 with a typed confirmation, separate from the H128 command `migrate --review-history`. | OD-W-NEW-privaterestore |
| T5 | Make `restore-check.sh` and the version gates (U9) restore a database that has the private store and run the restore check. | T1 |
| T6 | [DEF-NEW-jobkeys](../../work-items/defects/DEF-NEW-jobkeys.md) (F14): let an API key run the job commands and tools, for example with one document for each operation, and test them with a key. Not part of OD-W63. | None |
| T7 | [DEF-NEW-historystart](../../work-items/defects/DEF-NEW-historystart.md): the H128 probe `migrate --check-history` compares `pg_postmaster_start_time()` with the start time of `postmaster.pid` to the second, so it holds on a slow start (Section 9). Not part of OD-W63. | None |

## 12. Proposed human checks

The gates cannot prove these. They need a real deployment, so they are not written as entries here.

- H1: on a Compose installation, stop `hub` and `migrate`, and confirm that no restart policy or other supervisor starts a hub during G2 to G8.
- H2: on the bundled local hub, confirm that the desktop application does not start its hub while a restore runs.

## 13. Assumptions shared with A2ae and A2ah

- Role names: `anima_owner` (owner), `anima_runtime` (group), `anima_hub` (hub login), as K2 writes them. Test logins are `anima_test_<UUIDv7>_<purpose>`.
- Restore epoch: the store has its own epoch in `private_builds.continuity.epoch`. The A2h staging fixture uses `staging_lab.identity.epoch`. This review does not decide if one installation epoch replaces both.
- Lock order: the fence (G2) comes before each migration and each restore. H128 locks `public._sqlx_migrations` and then `jobs.jobs`. The private migration locks no existing table.
- Migration number: the coordinator assigns the next free number in 2200–2299.
