# U28: the bootstrap of a legacy daemon on a disposable VM

Date: 2026-12-18. Host: framework, Linux x86-64, QEMU with KVM.
Machine under test: a disposable VM, Debian 13 (trixie) `debian-13-genericcloud-amd64.qcow2` (SHA-512 checked
against the Debian `SHA512SUMS`), systemd 257 (257.13-1~deb13u1), kernel 6.12.122+deb13-cloud-amd64, 2 processors,
2 GiB, `snapshot=on`. It is the VM of the [U3 system-unit record](u3-system-unit.md).
Status: measured research evidence for task U28. Run 2 (the same day) is the run after the fold of the bootstrap into
the code of U6-daemon (section "Run 2"). Run 3 (the same day) is the run after the corrections of the U11 review of
U28, with two more cases (section "Run 3"); `u28/results.json` holds run 3. The real check at a hub is HT-NEW-u28bootstrap.
Owner: [daemon and hub update plan](../../plans/daemon-and-hub-update-plan.md), task U28, rulings R-897 and R-900.
Requirements: ROL-044, ROL-018, ROL-010, ROL-011, ROL-015, ROL-029, ROL-030. The steps for the operator are in the
[procedure](../../procedures/daemon-bootstrap.md).

## The question

R-897 asks for one supported command and a procedure that give a daemon with no update function the second unit of
ROL-015, with no desktop application, and keep its enrolment, identity, configuration, token, buffer and workspaces.
This record says what the command `anima-daemon bootstrap` of branch `updates/u28-bootstrap` does on a real systemd
with a legacy install: refusals, a kept install, each kind of rollback, a run that is cut, a second run and a reboot.

## Threat and failure model

Written before the build.

- **The release files are hostile.** The folder of the release can hold a program that is not the program of the
  record, a record that a different key signed, a record of a different version or target, a link, a pipe, a folder
  or a very large file. Nothing may change before each check passes (ROL-010, ROL-011).
- **The machine is not the one the command expects.** The unit can come from a package, be a user unit, have drop-in
  files that change `ExecStart=`, `User=` or the home, or have lines that a person added. A program can already be at
  the new path. The command must refuse what it does not know, and never overwrite.
- **The new daemon fails.** It can crash at each start, exit with status 0, or run and never pass its check. The
  decision must not depend on it (ROL-030), and the way back is the legacy program, which never moves.
- **The run stops.** A kill, a lost SSH connection or a reboot can come at each step. A second run must find the state
  and finish or roll back; two runs at the same time must not both act.
- **The state of the daemon.** The token, the device key, the configuration, the buffer and the workspaces must keep
  their bytes, their owner, their mode and their inode. The command must not open them.
- **The account of the daemon is hostile (added for the U11 review).** A process of the account `anima-daemon` can
  signal, trace or stop each process of that account, and it writes the daemon's folder. The fetch process runs as
  that account while root waits with the lock held, and it starts from a root shell with a terminal. It must not
  reach the terminal of the operator, be traced, keep root waiting, or outlive root.
- **State from an earlier run.** A copy of the legacy unit, a journal or a folder of the bootstrap can be left by an
  earlier run or made by a different account. A rollback must put back only what this run kept, as it was (mode,
  owner, enabled state).
- **What must never be logged (LOG-007).** The command writes no token, no record, no signature and no file content to
  its output; for dropped lines of the legacy unit it writes only the directive names. The fixture holds no real
  secret: the token and the key are random bytes made in the VM. The SSH host key of the VM is made in the work folder,
  outside the repository, and pinned (SEC-006).

## Method

```sh
cargo test -p anima-daemon u28_vm_fixture -- --ignored        # with U28_FIXTURE and U28_PROGRAMS set
ANIMA_DAEMON_TEST_RELEASE_KEY="$(cat <fixture>/public.key)" \
  cargo build -p anima-daemon --features test-release-key --bin anima-daemon
python3 -I docs/research/updates/u28/trial.py <work folder> <image> <built anima-daemon> <fixture>
```

- The test `u28_vm_fixture` (`crates/daemon/src/bootstrap/tests/keys.rs`) makes a test key pair in memory, writes a
  release folder for each stand-in program, signed with `release_record::sign`, and writes only the public key. The
  folder `tampered` holds a program that changed after the signature; `foreign` is signed by a second key. The secret
  keys are never written.
- The bootstrapper is a debug build with the feature `test-release-key` (R-900 item 2). A release build refuses the
  feature.
- [`u28/machine.sh`](u28/machine.sh) `setup` makes the legacy install as `anima-daemon install --system` leaves it: the
  account `anima-daemon`, the home `/var/lib/anima-daemon` (0700) with a token, `daemon.json`, a device key, a buffer
  and a workspace of 20 MB (each 0600), the legacy program at `/usr/local/bin/anima-daemon`, the unit of the template
  with one line added by hand (`Environment=SITE_NOTE=added-by-hand`), and a drop-in file `site.conf`.
  `state` gives a digest of the listing (path, mode, owner, group, inode, size) and of the bytes of each file of the
  home, without the folder `check/` of the mark.
- [`u28/programs/`](u28/programs) holds shell stand-ins: `legacy` reads its files and waits; `good` reads its files
  and writes the mark of U6-daemon after 3 s; `crash` exits with status 1; `exit0` exits with status 0; `silent` runs
  and writes no mark.
- [`u28/trial.py`](u28/trial.py) runs the cases in order on one VM and writes [`u28/results.json`](u28/results.json).

## Results

Each case started from the state of the case before it. "Home kept" means that the digest of the home was the same
before and after (9 entries each time).

| Case | Release | Answer of the command | Time | After | Home kept |
| --- | --- | --- | --- | --- | --- |
| plan | good, `--plan` | `--plan, nothing changed: Begin { legacy_program: "/usr/local/bin/anima-daemon" }` | 0.1 s | legacy runs, same invocation, no journal | yes |
| foreign_key | foreign | "the release was refused: the signature of the release record is not good" | 0.1 s | legacy runs, same invocation, no journal, no new folder | yes |
| changed_program | tampered | "the release was refused: the file is not the file that the release record names" | 0.1 s | legacy runs, same invocation, no journal, no new folder | yes |
| crashes | crash | `start_failed` (3 failed starts); "the legacy daemon runs again" | 32.9 s | legacy runs, new invocation; journal `rolled_back`; no program, no update units | yes |
| exits_with_0 | exit0 | run 1: `stopped`, 2.8 s; run 2: `start_failed` (3 failed starts), 30.9 s; "the legacy daemon runs again" | see answer | the same as crashes | yes |
| never_checks | silent | `no_check` (3 minutes); "the legacy daemon runs again" | 181.4 s | the same as crashes | yes |
| cut_then_good | silent, killed; then good | the run killed with SIGKILL in phase `checking`; then `--plan` said `RollBackFirst`; then "the run before had stopped; the legacy daemon is back" and "the daemon 0.9.0 runs with the second unit ... these lines of the legacy unit: Environment" | 4.8 s | new program runs (`/usr/local/lib/anima-daemon/anima-daemon`, and `anima-daemon.updater` the same inode), the path unit active and enabled, the update service enabled; journal `kept`; drop-in kept | yes |
| second_run | good | "this machine already has the second unit: nothing changed" | 0.1 s | the same invocation as before | yes |
| reboot | — | — | 16.4 s to SSH | the new daemon active, the path unit active; the update service ran once at boot | yes |

In each case the token kept mode 0600, owner 999 (`anima-daemon`) and inode 25514; the home kept 0700 and inode 46;
the legacy program kept inode 25521.

## Findings

1. **No change before the checks.** With a foreign key or a changed program the command stopped in 0.1 s, before any
   `systemctl` call that changes state: the legacy daemon kept its invocation, and no journal or folder was made (ROL-011). The first
   build checked the copy of the program after the journal; a test showed that a changed file then restarted the
   legacy daemon, and the build was changed (commit `5e6b7417f`).
2. **Each failure of the new daemon rolled back to the legacy program** with the home kept: 3 crashes in 33 s, an exit
   with status 0, and no mark in 3 minutes. In run 1 the exit with status 0 was `stopped` in 3 s, because the unit of
   the template had `Restart=on-failure`. U6-daemon changed the template to `Restart=always` (commit `cbb83366d`), so
   in run 2 the same exit is 3 failed starts, `start_failed`, in 31 s. Both roll back.
3. **A cut run waits for the next run.** After the kill in phase `checking`, the new daemon that had not passed its
   check kept running, and the legacy daemon did not run, until the command ran again. Then it rolled back first and
   started again. The path unit was not started before the check passed, so the second unit could not act on a version
   that had no check. The procedure says to run the command again after a lost connection. A run that a person never
   repeats leaves an unchecked daemon in place: see "Open points".
4. **The drop-in file stayed and applied** after the bootstrap (`DropInPaths` the same). The line added by hand to the
   unit was not copied; the command named only `Environment` and kept the copy of the legacy unit.
5. **The layout survives a reboot.** After the reboot the new daemon and the path unit were active. The update service
   ran once at boot; in the VM that is the stand-in program, so the record shows only that systemd starts it.
6. **A second run changes nothing** and makes no `systemctl` call that changes state (the invocation did not change).

## Run 2: after the fold into the code of U6-daemon

The same harness, the same image and the same cases, on the tree after U6-daemon was merged and the bootstrap used
its code (the layout, the file reads and writes with the refusal of a file with a second name or of another owner
than its folder, the check mark, the stable, nightly and test keys, and the checked copy). The fixture was made
again with a new test key. Each answer was the answer of run 1, except the exit with status 0 (finding 2). The times:
plan, foreign key, changed program and second run 0.1 s each; crashes 32.9 s; never checks 181.4 s; cut then good
4.7 s; reboot 14.3 s to SSH. The home kept its digest (9 entries) in each case; the token kept mode 0600, owner 999
and inode 25514; the new program and `anima-daemon.updater` were one inode (25532), owner root, mode 0755.

## Run 3: after the corrections of the U11 review

The same harness and image, on the tree with the corrections S1 to S6 of the U11 review of U28, with a new test key
and two more cases. Each case of run 2 gave the answer of run 2. The times: plan, lower version, foreign key, changed
program and second run 0.5 s to 0.7 s each; crashes 31.3 s; exits with 0 33.5 s; never checks 182.1 s; cut then good
6.4 s; reboot 15.3 s to SSH. The home kept its digest (9 entries) in each case; the token kept mode 0600, owner 999
and inode 25518; the new program and `anima-daemon.updater` were one inode (25535), owner root, mode 0755.

- **The fetch process (S1).** The harness started `bootstrap --from-release-host` as root in a terminal (`script`),
  with `releases.anima.ing` set to a listener in the VM that never answers, so no packet left the VM and the fetch
  waited. Root read the fetch process: user and group of the account (999 and 989 for each of the four ids), no
  groups, `NoNewPrivs: 1`, a session of its own (its own process id), terminal 0, while the root process had the
  terminal 34816 (`pts/0`). The account could not read `/proc/<pid>/environ` of the fetch process ("Permission
  denied"): the process is not dumpable, so the account cannot trace it either. After root was killed (`SIGKILL`),
  no fetch process was left after 2 s: the kernel ended it (the signal at the end of root). The home kept its digest.
  The deadline of 15 minutes is proved by a unit test with a stopped process, not on the VM.
- **A lower version (S2).** A release of 0.0.7, signed with the test key, for a bootstrap of 0.1.0: "the release is
  lower than this program: the bootstrap never installs a version lower than its own (ROL-012)", exit 1, the legacy
  daemon kept its invocation, and no program was written. The other channel needs a record that the nightly key
  signed, which a trial cannot make; a unit test proves the rule.

## What this record does not show

- A real daemon. The new daemon is a stand-in that writes the mark of U6-daemon; the mark of a real daemon comes only
  after a hub accepts its first push (ROL-029). A real bootstrap passes only with a release that holds U6-daemon.
- A real hub, a real enrolment and the version that the hub shows after the bootstrap (U29).
- The stable key and the release host. The VM used a test key and a local folder (`--from`).
- A whole fetch of the release (R-NEW-u28answers item 1): the hub routes of K8 Section 8.3 and the real release host.
  Unit tests prove them with a fake hub and a fake release host in one process
  (`crates/daemon/src/bootstrap/tests/fetch.rs`); run 3 shows only the second process while it waits.
- A legacy daemon that writes its files during the check, and a rollback after a new daemon that wrote files in a
  new form (ROL-018).

## Open points

- A run that is cut and never repeated leaves the unchecked new daemon in place (finding 3). A timer that the command
  starts before the check (`systemd-run --on-active=`) could roll back by itself; it is not built.
- The fetch from the hub needs a hub release that holds U6-hub, which builds the change of K8 Section 8.3 of
  R-908 item 4. A hub without it answers 404 `NO_RELEASE`, and the command says to run again with
  `--from-release-host`. R-NEW-u28answers decides OD-W-NEW-bootstrapsource and OD-W-NEW-bootstrapuser, and R-908
  item 4 decides OD-W-NEW-bootstraproute.
