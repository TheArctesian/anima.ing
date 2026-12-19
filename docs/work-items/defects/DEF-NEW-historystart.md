# DEF-NEW-historystart: the history probe holds when the start of PostgreSQL takes one second or more

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-historystart |
| Kind | Defect |
| Owner | [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) H128 (the probe `migrate --check-history`, commit `1bdd44ec0`); [daemon-and-hub-update-plan.md](../../plans/daemon-and-hub-update-plan.md) ROL-036 |
| Serves | Row 4.9 of the work plan (hosted applications) |
| Version | 1.0 |
| Date | 2026-12-18 |
| Origin | Found by task A5f ([a5f-private-restore.md](../../research/builds/a5f-private-restore.md), Section 9) when the test `db_002_r_016_the_hub_migrates_and_serves_on_the_bundled_database` failed three times on a loaded computer, and confirmed by its independent review. Not a GitHub issue (PLN-012). |

## Cause

Read in the code at `ba08c95e1`.

- `check` in `crates/hub/src/main/local_history.rs` requires that `floor(extract(epoch FROM pg_postmaster_start_time()))` equals line 3 of `postmaster.pid`.
- PostgreSQL reads the clock two times for these values, at different points of its start: the time in `postmaster.pid` first, and `pg_postmaster_start_time()` later. When the start between the two reads crosses a second, the values are not equal, and the probe gives `HistoryHold` ("rollback history upgrade held") with no real hold.
- On the computer of the operator under load (2026-12-18), five starts of a scratch PostgreSQL 17 cluster gave a difference of 2 to 6 seconds each time.
- The desktop supervisor (`crates/anima-local-hub/src/units/history/probe.rs`) reads no `history-1134-ready` line and gives `InstallError::HistoryHold`, so an install or update of the local hub stops. It fails closed.

## Correction

Not built. A possible correction: compare the two times with a tolerance of some seconds, with a test whose start of PostgreSQL crosses a second.

## Check

The test `db_002_r_016_the_hub_migrates_and_serves_on_the_bundled_database` passes on a loaded computer. No human check is necessary.
