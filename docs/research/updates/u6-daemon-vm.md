# U6-daemon: the real daemon replaces itself on systemd system units

Date: 2026-12-18. Host: framework, Linux x86-64, QEMU 11.1.3 with KVM.
Machine under test: a disposable VM, Debian 13 (trixie) `debian-13-genericcloud-amd64.qcow2` (the image
of the [U3 record](u3-system-unit.md), opened with `snapshot=on`), systemd 257 (257.13-1~deb13u1), kernel
6.12.122+deb13-cloud-amd64, 2 processors, 2 GiB.
Status: measured research evidence for task U6-daemon on Linux system units. It is not a release
acceptance: the programs hold a throwaway test key, and the hub is a fake.
Owner: [daemon and hub update plan](../../plans/daemon-and-hub-update-plan.md), task U6-daemon, rulings
R-897, R-899 and R-900. Requirements: ROL-010, ROL-012, ROL-015, ROL-016, ROL-017, ROL-018, ROL-030,
ROL-032, AOS-026. The human check is HT-NEW-u6daemon in [need-human-testing.md](../../need-human-testing.md).

## The question

Does the daemon of branch `updates/u6-daemon`, on the unit files that it ships, take the `update`
instruction of a hub, fetch and check the release, replace itself through the second unit, check the new
version, and roll back when the check fails? Does it keep the previous version and its state, and report
each step in the `update` member of the batch (K8 Section 8)? The unit tests prove each rule on files in a
temporary folder; this run proves them with the real program, the real systemd and the real link socket.

## Threat and failure model

Written before the run.

- **The hub answer and the files are hostile.** The record, the signature and the program come from the
  network. A record that no built-in key signed, a file whose size or SHA-256 differs from the record, a lower
  version (ROL-012) or a target of a different machine must not become a program. The unit tests prove
  each refusal; the VM proves that the real fetch over the link socket accepts the good release.
- **The new version is hostile to the decision.** It can exit at once, run and never pass its check, or be
  stopped by a person. The decision must not run the new version, and the previous version must survive
  each failed try (ROL-017, ROL-030).
- **The machine stops.** A loss of power in the check must not leave the machine with no daemon, and must
  not look like a stop by a person.
- **A person acts.** A stop by a person during the check puts the previous version back and leaves the daemon
  stopped, with no try counted (R-899).
- **The test key.** A program that holds the test key accepts records that the throwaway key signed. Release
  builds must never hold it (R-900): a compile error refuses the feature without debug assertions,
  `deploy/bin/daemon-build` refuses a program that holds its mark, and `deploy/test/daemon-test-key.test.ts`
  checks both.
- **Never logged (LOG-007).** The daemon token, the enrolment code and the secret half of the test key. The fake
  hub writes no token; the journal and the results hold none (a search for `anima_daemon_` and `anima_enrol_`
  finds none).

## Method

The harness is in [u6-daemon/vm/](u6-daemon/vm/). It uses the VM class of the U3 record (boot, pinned SSH
host key, copy, a loss of power through `system_reset` of the QEMU monitor).

1. A throwaway key pair is made outside the repository with the [signer](u6-daemon/vm/signer/src/main.rs)
   (`keygen`). The public half goes into the build through `ANIMA_DAEMON_TEST_RELEASE_KEY` and the feature
   `test-release-key` (R-900). The secret half never leaves the work folder of the run. It is not a production
   key, and no real key file was read.
2. The worktree at commit `8af5325b6` (U29 merged) is built three times, as 0.3.0, 0.4.0 and 0.5.0
   (`ANIMA_VERSION`, debug profile, the feature on). 0.6.0 is a shell script that exits with status 3.
3. The signer signs a release record (format of `release-record`) for each version with the test key.
4. [setup.sh](u6-daemon/vm/setup.sh) installs, in the VM: the user `anima-daemon` and its folders; 0.3.0 as
   the program and as `anima-daemon.updater`; the shipped units of `crates/daemon/units/` (only `ExecStart` points
   at `/usr/local/lib/anima-daemon`); the [fake hub](u6-daemon/vm/fakehub.py) on the link socket
   `/var/lib/anima-daemon/link.sock` as the user `anima-daemon`. It enrols with a random code and starts the
   daemon.
5. The fake hub answers the enrolment, the push (204, or 200 with `Accepted {update}` from `want.json`, or 503
   `UNAVAILABLE` for the version in `refuse.txt`, so that a version never passes its check), the record and the
   file of each release (404 `NO_RELEASE` for an unknown version). It writes each push, with its `update`
   member and the `updater` of the member `daemonBuild`, to `pushes.jsonl`.
6. [trial.py](u6-daemon/vm/trial.py) changes `want.json` and `refuse.txt`, waits for the push that proves each
   step, and writes [results.json](u6-daemon/vm/results.json) and [journal.txt](u6-daemon/vm/journal.txt)
   (the journal of the three units). It stops at the first case that fails.

To run it again: build the signer (`cargo build` in `u6-daemon/vm/signer`), make a key, build the three
programs as in step 2, then
`python3 docs/research/updates/u6-daemon/vm/trial.py <work> <image> <programs> <signer> <key folder>`.
Keep the work folder short: the QEMU monitor socket path must be shorter than 108 bytes.

## Results

All 9 cases passed, in one boot and one loss of power (exit 0, 2026-12-18, 808 s). A first run of the
commit before the merge (`046da8b1c`) also passed its 9 cases; it had no check of the previous file.

| Case | Expected | Measured | Seconds |
|---|---|---|---|
| baseline | 0.3.0 pushes the `update` member and `updater` `unit` (U29) | `daemonVersion` 0.3.0, `updater` `unit`, `last` null | 10.7 |
| update | 0.4.0 installed after its check | `last` 0.4.0 `installed` tries 1; previous 0.3.0; `anima-daemon.updater` is 0.4.0 | 31.8 |
| rollback asked | 0.3.0 again | `daemonVersion` 0.3.0, `last` 0.4.0 `rolled_back` `asked` | 30.1 |
| no check, try 1 | no accepted push for 3 minutes: back to 0.3.0 | `last` 0.5.0 `rolled_back` `no_check` tries 1 (journal: 180 s after the replace) | 209.4 |
| no check, try 2 | the hub repeats the instruction; the same end | `last` 0.5.0 `rolled_back` `no_check` tries 2 | 200.5 |
| tries spent | no third try (ROL-032); the previous version is kept | after 90 s: 0.3.0 runs; `tries.json` 0.5.0 is 2; `anima-daemon.previous` is 0.4.0 | 90 |
| start failed | a program that exits at once: back to 0.3.0 | `last` 0.6.0 `rolled_back` `start_failed` (journal: 20 s after the replace) | 50.7 |
| person stop | `systemctl stop` in the check of 0.5.0: the previous version back, stopped, no try | 0.3.0 is the program; the unit is `inactive` after 20 s; `last` and `tries.json` unchanged | 53.0 |
| power cut in the check | `system_reset` 5 s into the check of 0.5.0: the trial continues after the boot | after the boot, 0.5.0 passes: `last` 0.5.0 `installed`; previous 0.3.0; no file `anima-daemon.older` | 58.1 |

The enrolment and the identity stayed through each replace (ROL-018): each of the 13 starts in the journal
names the same device, and the daemon enrolled once, in the setup. The VM does not prove the buffer and the
workspaces; the unit tests do.

## Findings

1. **A failed try lost the previous version (ROL-017). Corrected on the branch.** The first run showed that
   after a failed try of 0.5.0 from 0.3.0, `anima-daemon.previous` was 0.3.0, the same program as the current
   one: the version before it (0.4.0) was gone, so the hub could no longer ask for a rollback to it. The
   replace now keeps the old previous file as `anima-daemon.older` until the try ends; a rollback and a stop by
   a person put it back, and a passed check removes it. The unit test
   `rol_017_a_failed_try_keeps_the_previous_version_that_the_machine_had` and the checks of the case "tries
   spent" and "power cut" prove the correction.
2. **A loss of power counts as one failed start.** After the boot the state of the trial says `starts` 2,
   `failed` 1. The try continued and passed; with two more losses of power in one check the try would roll back
   as `start_failed`. This agrees with ROL-030 (the count is kept across a restart) and is noted for the
   operator.
3. **The asked rollback names the version that it left.** `last.version` is 0.4.0 with `rolled_back` `asked`,
   while `daemonVersion` is 0.3.0. This is the K8 Section 8.1 text ("the version that it tried"); a hub must
   read the pair, not only `last.version`.
4. **A program that fails at each start is tried twice.** The hub repeated the instruction before the harness
   cleared it, so `tries.json` says 0.6.0 is 2. This is ROL-032 (two tries), not a defect.
5. **The hub must serve the previous version.** A rollback asked by the hub fetches the record of the version
   to go back to; a hub that answers `NO_RELEASE` for it makes the rollback fail with `fetch_failed`. The K8
   contract says so; the U6-hub task must do it.

## Not proved

- A release build with the real stable and nightly keys, and a record that the release process signed.
- The real hub of U6-hub, over the real link (`anima-link`), with a real channel choice.
- The install of the units and the second unit by the installer of U28.
- A real machine with a real loss of power (the VM reset keeps the disk cache of the host).
- Anima OS: the detection of the distribution `anima` (`updater` `anima_os`, no `update` member) is proved
  by a unit test only.
- The Mac.

These are the steps of HT-NEW-u6daemon.
