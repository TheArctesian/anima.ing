# U11: the security review of Stage B (final pass)

Date: 2026-12-18. Tree under review: commit `7543e3cf1` (`dev` at `6047e771c` with task U28, branch
`updates/u28-bootstrap`), that is, each part of Stage B as it lands on `dev`.
Status: review record of task U11 of the [daemon and hub update plan](../../plans/daemon-and-hub-update-plan.md). It
is a review of the source. It is not a run on a machine, and it is not the acceptance of the fleet (U8) or a human
check. Requirements: ROL-010, ROL-015 and ROL-030, and the requirements that they depend on (ROL-007 to ROL-018,
ROL-022, ROL-027 to ROL-032, ROL-041, ROL-044, ROL-050, LOG-007). Stage C (U10) is not in this review.

## Scope

- The hub: `crates/hub/src/fleet/rollout/` (the read of the release host, the folder of the kept releases, the update
  routes and their file turns, the rules of a rollout, the instruction, the store, the hub API), the push in
  `crates/hub/src/fleet/metrics/ingest/update.rs`, the command `anima-hub update fetch`, and the crate
  `release-record`.
- The daemon: `crates/daemon/src/update/` (the fetch of the daemon and the second unit `anima-daemon.updater`),
  `crates/daemon/src/hub/update.rs`, the units in `crates/daemon/units/`, the feature `test-release-key` with
  `deploy/bin/daemon-build` and `deploy/test/daemon-test-key.test.ts`.
- The bootstrap of U28: `crates/daemon/src/bootstrap/` and the [procedure](../../procedures/daemon-bootstrap.md).

## The passes before this one

| Pass | Findings | Where they are |
| --- | --- | --- |
| U6-daemon, commit `6f1afe877` | F1 to F6 corrected; F5 (a limit of "Try again") deferred | Plan section "The replacement of the daemon as built (task U6-daemon)"; [U6-daemon VM record](u6-daemon-vm.md) findings 6 to 8; `docs/deferred.md` |
| U6-hub, commit `c3edfe5bd` | F1 to F6 corrected | Plan section "The U11 review of the hub side (task U6-hub)" |
| U28 | S1 to S6 corrected | Plan section "The bootstrap of a legacy daemon as built (task U28)"; [U28 record](u28-bootstrap.md) run 3 |

## Method

Three reviewers read the three parts at the same time, each with the code, the requirements and the list of the
findings of the passes before, and no conclusion of the others: the hub side, the daemon side and the bootstrap. They
read only; they ran no build, no test and no machine. The coordinating session then read each finding that is
"must-fix" or "should-fix" in the code before it was accepted, and it gave each accepted finding a correction with a
test that fails on the reviewed code. The corrections are on two branches, `updates/u11-security-review` (the hub)
and `updates/u11-daemon-fixes` (the daemon and the bootstrap). The coordinating session read each correction before
the merge. Its review of the first corrections found two faults in them, which `be998f1a5` corrects: the first rule of
H3 stopped a new rollout for an older failed try of a different release, because the newest try of a machine stays
until its next try ends; and the first form of H4 kept a folder with a missing file for ever, so each check failed.

The folders `update/` and `bootstrap/` of the daemon are built only for Linux, so the gates on macOS do not compile
them. Their tests ran in a disposable Debian 13 arm64 VM (QEMU on the Mac of the session, without KVM), as an account
that is not root: 1368 tests, 1360 passed; the 8 that failed are tests of `threads::remote_code` that need root, and
each test of `update/` and `bootstrap/` passed. Each new test was run once with only its correction taken out, and
failed. The hub tests ran with a throwaway PostgreSQL 17: 210 tests of the rollout and the update routes passed. On
GitHub, the job `rust-test` of the workflow `gates` runs all of them on Linux.

Threat model: the account `anima-daemon` and each file that it can write are hostile to root, also a new version in
its check; the hub, the release host and the network are hostile to the daemon; the release host and the network are
hostile to the hub; a person can stop a unit; the power can go at each step.

## Result

No reviewer found a way for a compromised daemon, a compromised release host, a compromised hub or the network to
install a program that the release key did not sign, or a version lower than the installed one other than the
previous version of a rollback. The signature, the version, the target and the program name are checked before the
size and the SHA-256, by the hub and again by the second unit, which installs only the bytes that it copied and checked
into its own folder (ROL-010, ROL-011). The second unit has no network (ROL-015). The findings are about the tries of
ROL-032, about a rollback that cannot finish (ROL-030), and about the keeping of releases.

## Findings

Severity: must-fix, should-fix, information. "Corrected" names the commit of the correction and its test (paths below
`crates/hub/src/fleet/` for the hub and below `crates/daemon/src/` for the daemon).

### The hub

| Id | Severity | Requirement | Finding | State |
| --- | --- | --- | --- | --- |
| H1 | must-fix | ROL-032 | After one "Try again", a machine whose failure repeats with the same text tries again about once for each push for up to one hour: the daemon counts from 0 for each request with `again`, and the hub cannot see a new try in a text that is the same. | Corrected in `142b75ddb`: the request of the record spends the press (`rollout::spend_again`); tests in `metrics/ingest/tests/update/again.rs`. |
| H2 | should-fix | ROL-032, ROL-031, ROL-041 | "Try again" sends nothing when the failed try was a release on the way (ROL-041) or the previous version of a rollback. | Corrected in `ad5bb4b89`: the aims carry the version of the press; tests in `rollout/tests/instruction.rs`. |
| H3 | should-fix | ROL-027, ROL-050 | A failed try of a release on the way does not stop the rollout; the step waits for ever and nothing tells the operator. | Corrected in `ad5bb4b89` and `be998f1a5`: only the release between that the hub tells the machine now stops the rollout; tests in `rollout/tests/progress.rs`. |
| H4 | should-fix | ROL-008, ROL-017 | The check of the kept releases removes a release folder for each fault of input or output, and without the lock of the folder (F5 of U6-hub was not complete). | Corrected in `a25575e73` and `be998f1a5`: the check holds the lock, removes a refused folder or one with a missing file, and keeps a folder that cannot be read; tests in `rollout/tests/release/kept.rs`. |
| H5 | information | AOS-030 | Only the update routes leave out a machine of Anima OS; a daemon that sends `updater` `anima_os` with an `update` member can be put in a rollout, and its `fetch_failed` stops the rollout. | No change: it needs a daemon that breaks K8, and the operator sees the stop. |
| H6 | information (b: should-fix) | ROL-012 | The route of R-908 item 4: (a) each daemon token can make itself "legacy" and get the highest kept release, which is signed and public; (b) when the hub cannot read the newest release, a kept version not below the claimed version was served; (c) the versions that a device claims make the hub keep a release. | (b) corrected in `142b75ddb` (no release when the newest cannot be read; test in `metrics/ingest/tests/update.rs`); (a) and (c) no change. |
| H7 | information | ROL-007 | A program file of the same size, changed on the disk of the hub, is served until the next check of the folder; the second unit refuses it (`file_mismatch`), so the effect is a stop of the rollout. It needs the right to write the folder of the hub. | No change. |
| H8 | information | ROL-028, ROL-027 | After "Hold", "Stop" or "Roll back", the routes still serve the version that the hub told until the next push of the machine. | Corrected in `142b75ddb` for the version of the rollout: a hold, a stop and a rollback forget the told version; tests in `rollout/tests/store.rs`. A release between stays until the next push. |
| H9 | information | ROL-026 | A connected machine that stays busy keeps its step from being good, with no time limit. | No change (OD-ROL-17, R-733: a step waits for a busy machine). |
| H10 | information | ROL-022, ROL-006 | (a) A stop for a machine writes an event and no audit entry; (b) more than 256 missing releases made each read of the release host fail; (c) the wait for a file turn is as long as the time limit of the server; (d) a lock of a file is taken on the runtime; (e) ROL-036 asks for no second confirmation for a daemon release. | (a) and (b) corrected in `142b75ddb` (tests in `rollout/tests/halt.rs` and `rollout/tests/store.rs`); (c) to (e) no change. |

### The daemon and the second unit

| Id | Severity | Requirement | Finding | State |
| --- | --- | --- | --- | --- |
| D1 | should-fix | ROL-030, ROL-032 | A stop between the write of the mark `pending` and the save of the trial leaves `pending` for ever: the daemon then never asks for an update again, and the hub sees nothing. | Corrected in `e19441ea4`: a mark with no live trial is removed before the next take; test in `update/tests/final_review.rs`. |
| D2 | should-fix | ROL-030 | When the state of a rollback cannot be written (a full disk, no inodes), the previous program is not put back. | Corrected in `e19441ea4`: the rollback and the stop by a person put the previous program back, then report the failed write; tests in `update/tests/final_review.rs`. |
| D3 | should-fix | ROL-030, ROL-015 | The sources of `BindReadOnlyPaths=` are in the folder of the daemon and have no `-`: when the daemon removes one, the second unit cannot start, so a live trial is not continued or rolled back. (b) systemd follows a link in a source, so F6 of U6-daemon does not hold against the account. | (a) corrected in `e19441ea4` (`-` before each source; a missing folder is empty, a folder of root is refused; tests in `update/tests/final_review.rs` and `update/tests/layout.rs`); (b) open: the durable correction is a parent folder of root, a change of the layout and of U28. |
| D4 | information | ROL-029 | Each process of the account can write the check mark, because the invocation of systemd is not secret from it. Only signed programs run, and only one version down. | No change. |
| D5 | should-fix | ROL-029 | A failed write of the check mark is not tried again, so a good version rolls back as `no_check`. | Corrected in `e19441ea4`: the mark is written again at the next accepted push; test in `update/tests/final_review.rs`. |
| D6 | information | ROL-017, ROL-032 | Two steps that are not idempotent run before the state says `Done`; a stop between them can count one try two times or leave `installed.json` wrong. | No change in this pass. |
| D7 | information | ROL-030 | At a resume, the second unit says that it is ready before the rename that it owes, so a rejected version runs for some seconds. | No change in this pass. |
| D8 | information | ROL-015 | The second unit is root and reaches the private socket of systemd, so its limits of capability limit only what it does directly. The isolation from the network is complete. | No change. |
| D9 | information | R-900 | The mark of the test key is kept with `#[used]`, which the linker can remove, so the search of `deploy/bin/daemon-build` can miss it. A release profile refuses the feature two times. | Corrected in `e19441ea4` (`black_box` on the mark); no test. |
| D10 | information | ROL-028 | A hostile daemon can stop only its own updates (the start limit of the path unit, a request that is lost while the second unit runs). | No change. |

### The bootstrap (U28)

| Id | Severity | Requirement | Finding | State |
| --- | --- | --- | --- | --- |
| B1 | must-fix | ROL-015, ROL-030 | The install enables the path unit of the second unit before the check. After a loss of power, the second unit can act on a version that did not pass its check, and the next run cannot finish its rollback: no daemon runs. | Corrected in `e571f28e2`: the install enables only the daemon unit, and the units of the update are enabled after the check; the rollback also removes `.previous` and `.older`; tests in `bootstrap/tests/final_review.rs`. |
| B2 | should-fix | ROL-030 | A run after a cut run fetches before it rolls back, and then installs the same release again, so the operator cannot refuse a release and a hub that is down blocks the rollback. The comparison of step 5 of the procedure adds nothing. | Corrected in `e571f28e2` and `185cb29db`: a run after a cut run only rolls back, with no release; step 5 of the procedure changes; tests in `bootstrap/tests/final_review.rs`. |
| B3 | should-fix | ROL-012 | The bootstrap compares a release only with its own version, not with the version of the legacy daemon. | Corrected in `e571f28e2` and `2d87a5477`: the fetch process runs the legacy program with `--version`, and a release lower than it is refused; an unknown version keeps the check against this program; tests in `bootstrap/tests/legacy_version.rs`. |
| B4 | should-fix | S5 of U28 | (a) A continued line is read in a different way from systemd; (b) a drop-in file that systemd did not load yet is not read. Only a file that root wrote can do this. (c) The list of refused directives is not complete. | (a) and (b) corrected in `e571f28e2` (the line rules of systemd, also a lone carriage return, a NUL and the byte order mark; `NeedDaemonReload=yes` is refused; tests in `bootstrap/tests/final_review.rs`); (c) no change. |
| B5 | should-fix | ROL-010 | Step 3 of the procedure names a release page on GitHub that does not give the SHA-256 of the daemon. | Corrected in `185cb29db`: step 3 names the summary of `daemon-publish-linux` and uses `sudo sha256sum`. |
| B6 | information | S5 of U28 | The owner and the mode of a unit file and of a drop-in file are not checked. | Corrected in `e571f28e2`: a unit file or a drop-in file that is not of root, or that another account can write, is refused; test in `bootstrap/tests/final_review.rs`. |
| B7 | information | — | A mount of FUSE below a home, or a read with no time limit, can make the command wait. It needs `user_allow_other`. | No change. |
| B8 | information | S6 of U28 | The folders above the folder of the programs are not checked again after the command makes them. | Corrected in `e571f28e2`; no test (it needs a change of the umask of the process or a race). |
| B9 | information | S1 of U28 | The fetch process is "not dumpable" only through `fs.suid_dumpable`; its capability sets are not checked after the drop. | Corrected in `e571f28e2` (not dumpable, and no capability after the drop); the test reads only the parse, because the drop needs root. |
| B10 | information | LOG-007 | The names of the dropped lines of the legacy unit could print a secret on a line of its own. | Corrected in `e571f28e2`: only names of directives are printed; test in `bootstrap/tests/final_review.rs`. |

## Checked and found sound

- The check of a record: the limit of size, the prehashed signature of minisign, the version and the file name one
  time each in the trusted comment, then the version, the target and the program of the record
  (`release-record/src/check.rs`, `updater-signature/src/signature.rs`). The keys are constants in the programs.
- The read of the release host by the hub: an address made from the target, the strict version and the checked file
  name as path segments; no redirect; a limit on each body; the file read only after the record passes and checked as
  it is written; the deadline leaves nothing (`rollout/release/fetch.rs`).
- What a device sends never reaches a path, an address or a statement of SQL with no check: the list of targets, the
  strict version, the folder made from the two, each value of SQL bound.
- ROL-009: the answer of a push holds only a version and `again`.
- The mutations of the hub API refuse an API key and write their audit entry in their transaction; the automatic start
  is audited with the actor Hub; one rollout is open at a time.
- The second unit: hostile files opened with no link followed, one name, the owner of the folder, a limit of size;
  the program hashed as it is copied into the folder of root, and only that copy installed; ROL-012 from
  `installed.json` of root; the updater only rises (F2); each write made with `O_EXCL`, fsync, rename and fsync of the
  folder; the rollback across a stop (F1); the count of starts and of time across a restart; no network
  (`PrivateNetwork=yes`, `IPAddressDeny=any`, `RestrictAddressFamilies=AF_UNIX`).
- The daemon unit: `Restart=always`, `StartLimitIntervalSec=0`, and `reset-failed` before each start that the second
  unit asks for (ROL-030, R-899); no right to write the programs.
- The fetch of the daemon: the signature checked before the file is read, the version and the target from the
  instruction, the file streamed through the check, no redirect.
- The test key: off by default, refused by a release profile at compile time and by `build.rs`.
- The bootstrap: the folder of the release made by root and then given to the account; the files of the account read
  as hostile; one check of the release used for the install; the order of the drop of the account (S1); the journal,
  its lock and its writes; root never opens the token; no message holds a token, an address of the hub or an
  enrolment code (LOG-007).

## Points that stay

- H1: the record request of a try that started from an answer with no `again` also spends the press.
- H8: after a stop, a machine that the hub told a release between can fetch it until its next push.
- D3b: systemd follows a link at the source of a bind, so the account can bind another folder there. The second unit
  refuses a folder of root or one that others can write, and reads each file as hostile. The durable correction is a
  parent folder of root for the two folders, a change of the layout and of U28.
- B3: with `--from <folder>` the version of the legacy daemon is not known, and a legacy daemon of a development build
  says `0.1.0`. The bootstrap of a nightly release on a machine of the stable channel is now refused (ROL-012).
- D2: on a disk that stays full, the rollback happens, and the state on the disk is written only when there is space.
- The corrections also make two files of the daemon build on macOS with Clippy again (`units/render.rs`,
  `push/batch.rs`); the gates on GitHub did not run the macOS job.

## What this pass does not prove

The reviewers ran nothing, and the corrections are proved by unit tests with temporary folders and a fake systemd.
The behaviour of systemd (a bind source with `-`, `NeedDaemonReload`, the continued lines) is from its source and its
manual, not from a run. The VM trials of U6-daemon and U28 ran on the code before the corrections, on x86-64 with KVM,
and must run again on the corrected code: HT-NEW-u11rerun. The fleet acceptance of U8 is a different check.
