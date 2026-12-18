# U9: the gates that prove that two versions work together

Date: 2026-12-17. Machine: framework, Linux x86-64. Branch: `updates/u9-version-gates`.
Status: the record of a built gate and of its first results. It adds no requirement.
Owner: [daemon and hub update plan](../../plans/daemon-and-hub-update-plan.md), task U9, rulings R-636, R-895,
R-896 and R-897.

## What the gate proves

The gate `versions` (`bun deploy/bin/version-gates.ts`, through `quality/bin/with-postgres.ts`) runs the
previous release and this tree on one throwaway PostgreSQL 17 (R-009, R-019). It has seven checks. Each
message of a check starts with its requirements.

| Check | Requirements | What it does |
| --- | --- | --- |
| `rol-069` | ROL-069, ROL-064 | The previous hub serves with its daemon. The candidate runs `anima-hub migrate` on the same database. A loop asks the previous hub for its devices each 20 ms during the migration and for 1 s after it. It fails when one answer fails, when no answer comes, or when one answer waits more than 1 s. Then `anima-hub health` of the previous hub. |
| `rol-037-previous-hub` | ROL-037 | On the migrated database, the previous hub enrols a candidate daemon and shows its version from a push that it took. |
| `rol-034` | ROL-034 | The previous hub stops and starts again on the migrated database: `anima-hub health`, a read of the device made before the update, and the enrolment and the push of a new previous daemon. |
| `rol-037-candidate-hub` | ROL-037 | The candidate hub serves. The daemon that the previous hub enrolled before the update stops, the candidate hub marks it as stale, the daemon starts again with its token and the candidate hub shows its new push. A new previous daemon enrols on the candidate hub and pushes. |
| `rol-070` | ROL-070 | The previous hub runs `anima-hub migrate` on the migrated database, then starts. |
| `fnd-016-dump` | FND-016 | `backup.sh` of the previous release dumps its database while its hub serves. `restore.sh` of the candidate restores the dump into an empty setup of the Compose layout, with the vault key of the source. The candidate migrates, starts, signs in and reads the device of the source. |
| `fnd-016-copy` | FND-016, ROL-054 | The previous `anima-local-hub` makes a hub root, stops, and makes a copy (`copy`). The candidate `check-copy` passes it. The copy goes in place of the root and the candidate `anima-local-hub run` starts on it, then `status` and `anima-hub health`. |

A check that did not run is a failure: a fault of a fixture fails each check that needs it (CQ-024).

## How the previous release is chosen

The previous release is the newest tag `hub-X.Y.Z` (a stable version, R-183) whose commit is not the
commit under test. On the commit of a release, the release before it is the previous one. Today it is
`hub-0.8.39` (`2aaaf5b6b`).

The gate builds the previous programs from the source of that tag: `git archive` of the tag, then
`cargo build --locked` of `anima-hub`, `anima-daemon`, `anima-local-hub`, `anima-database` and
`anima-gateway`, with `ANIMA_VERSION` set to the version of the tag. It also keeps `deploy/backup` of the
tag, because FND-016 restores a dump that the previous release made with its own script.

The reasons:

- No secret and no download. The workflow `gates` holds no secret, and a fork or a branch cannot read
  the signed artifacts.
- The daemon has no published Linux artifact yet (HT-036 is open), and the hub image is a Docker archive
  whose programs are the same build of the same source.
- The tag is in each checkout of the job (`fetch-depth: 0`), so the choice needs no network and no state
  outside the repository.
- The source of a tag does not change, so the programs are kept by commit. The workflow `rust-cache`
  builds them under `main` and saves them with the key `versions-<commit>`. The job `versions` of
  `gates` only reads that cache; without it, it builds them (about 10 minutes more).

The candidate programs are built with the next patch version (`0.8.40` today). That version is a label
of the gate only: the hub shows the version that each daemon reports (`daemonVersion`), so a push of a
previous daemon and a push of a candidate daemon can be told apart.

## How a real daemon reaches a hub of either version

A daemon reaches a hub only by HTTPS on port 443 with web PKI, or by the link socket (`unix:<path>`).
The gate does not weaken either rule. It runs each hub in the link mode and puts a stand-in link
(`deploy/versions/link.ts`) between each daemon and the hub that serves. The stand-in listens on a
socket in the private folder of the daemon, and for each connection it writes the PROXY v2 header that
the link writes (a source in `fd41:4e49:4d41::/48`), then passes the bytes both ways. It reads nothing
that it passes. When no hub serves, it closes the connection, as the link does when the hub is down.

In the link mode the hub signs in an operator only with TOTP (FRN-007). The gate makes its operator with
`anima-hub operator totp <name> --new` and `operator create`, and computes each code (RFC 6238) with a
step that the hub has not used.

## Threat and failure model

- **Secrets.** The database passwords, the vault key, the operator password, the TOTP secret, the sign-in
  token and the enrolment codes are made by the gate at random. They go to files of mode 0600 in a private
  folder, or to a program on its standard input, never in an argument, a message or a log (LOG-007). An
  error message gives only the error messages of the hub API and the standard error of a program, never
  the variables of a request or the output of `operator totp --new`. A run of 2026-12-17 had no password
  in any log of its folder.
- **Hostile input.** The gate trusts no program that it starts: a hub or a daemon of a different version
  can give any answer. It reads JSON from the hub API and from `anima-local-hub status`, and a value of
  the wrong type is a failure, not a crash. The stand-in link parses nothing.
- **Hangs.** Each wait has a limit (`until`, with the clock as a parameter, CQ-021). Each program that
  serves gets SIGTERM, then SIGKILL after 15 s. At the end, each program that still serves is stopped,
  and each process whose command line names the folder of the run (the thread holder of a daemon) gets
  SIGTERM. The job has a limit of 120 minutes.
- **Shared state.** The gate needs a database server of its own: it makes the roles of
  `deploy/postgres/roles.sql`, which exist once for each server. `with-postgres.ts` gives each run its own
  server. Its folder is below the temporary folder, so that each socket path has fewer than 104 bytes.
- **A false pass.** A push counts only when the hub shows the version of the daemon that pushed and the
  device is not stale. A push of an earlier daemon on the same device does not count: each check uses a
  new device and a new daemon home, or waits for the hub to mark the device as stale first.

## Results of 2026-12-17

Local runs on framework, against a throwaway `postgres:17` container (trust authentication) in place of
`with-postgres.ts`, because this computer has no PostgreSQL 17 server program. The run took about 3
minutes with the programs built.

| Check | Result |
| --- | --- |
| `rol-069` | Pass: 41 answers of the previous hub during the migration from 0.8.39, the slowest 29 ms. |
| `rol-037-previous-hub` | Pass. |
| `rol-034` | Pass. |
| `rol-037-candidate-hub` | Pass. |
| `rol-070` | Fail (finding 1): "anima-hub: rollback history upgrade held. Follow ROL-036 in docs/procedures/releases.md before running migrate --review-history". |
| `fnd-016-dump` | Pass. |
| `fnd-016-copy` | Not proved here: this computer has no PostgreSQL 17 tree with `initdb`. The job `versions` on GitHub installs `postgresql-17` and runs it. |

GitHub, run 50237203665 of the workflow `gates` on `522f3f6dd` (merged with `dev`), job `versions`
(`ubuntu-24.04`, the PostgreSQL 17 of `gates-packages.sh`, no cache of the previous programs yet): the
gate passed in 608 s, and each job of the run passed. It built the programs of 0.8.39 in 4 min 11 s and the candidate in 3 min 59 s.

| Check | Result on GitHub |
| --- | --- |
| `rol-069` | Pass: 39 answers during the migration, the slowest 8 ms. |
| `rol-037-previous-hub` | Pass. |
| `rol-034` | Pass. |
| `rol-037-candidate-hub` | Pass. |
| `rol-070` | Fail, not required (finding 1), shown as a warning of the job. |
| `fnd-016-dump` | Pass. |
| `fnd-016-copy` | Pass. |

"versions: 6 of 6 required checks pass".

## Findings

1. **ROL-070 is not built.** `anima-hub migrate` of 0.8.39 refuses the ledger rows of the candidate
   (`1091_local_node_routes`, `1107_bots_local_model`, `2233_storage_folders`,
   `2234_storage_preferences`), as the U21 record (M13) said. ROL-070 is approved (R-896), but no task
   builds it. The check runs and reports in each run, and does not fail the gate (`WAITING` in
   `deploy/versions/gates.ts`), because it would fail each merge until a release of the hub holds the
   change. The operator decided (OD-W-NEW-rol070gate, A): the check stays a warning until U30 is released, then it becomes required.
2. **The previous hub serves on the migrated database (ROL-034).** `anima-hub` (serve) checks only that
   the schema holds what it needs, so a start with no `migrate` works. `anima-local-hub` runs `migrate`
   before each start, so a local hub cannot go back until ROL-070 is built.
3. **Not covered: the update messages.** ROL-037 also names the update messages (K8 Section 8). No hub and
   no daemon of today sends or acts on them (U6 is not built), so the gate checks the enrolment, the push
   and its acceptance only. When U6 is built, the two pairs of the gate must also send an update message
   and see it taken or refused.
4. **Not covered: the containers of the Compose layout.** The dump check uses the scripts and the roles of
   `deploy/` with `ANIMA_PG_LOCAL=1`, not the containers of `deploy/compose.yaml`. The hub image test
   (`smoke-hub-image`) starts the containers; it is of one version only.
