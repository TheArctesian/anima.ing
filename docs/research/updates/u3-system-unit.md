# U3: the daemon update on systemd system units

Date: 2026-12-17. Host: framework, Linux x86-64, QEMU 11.1.3 with KVM.
Machine under test: a disposable VM, Debian 13 (trixie) `debian-13-genericcloud-amd64.qcow2`
(SHA-512 checked against the Debian `SHA512SUMS`), systemd 257 (257.13-1~deb13u1), kernel
6.12.122+deb13-cloud-amd64, 2 processors, 2 GiB.
Status: measured research evidence for task U3 on Linux system units. It is not a production
updater. The Mac part of U3 stays open.
Owner: [daemon and hub update plan](../../plans/daemon-and-hub-update-plan.md), task U3, rulings
R-139 and R-897. Requirements: ROL-015, ROL-016, ROL-017, ROL-024, ROL-030, ROL-032, WDG-030.
The record of the user services is [u3-linux.md](u3-linux.md).

## The question

ROL-015 and R-897 ask for a second unit that replaces the daemon program, never as a child of
`anima-daemon.service`, with no network. The daemon only asks for it. ROL-016 asks for one rename
to a path that only the second unit can write. ROL-030 asks for a rollback after 3 failed starts or
3 minutes with no good check, also after a restart of the machine, and the count must agree with
`Restart=`, `StartLimitBurst=` and `StartLimitIntervalSec=` of the daemon unit. This record says
what real systemd system units do with these rules.

## Threat and failure model

Written before the build.

- **The daemon is hostile to the second unit.** The daemon speaks to the network (MET-020), so a
  fault in it can give an attacker its account. It must then not be able to change a program file,
  the state of the second unit, or the second unit itself. Each file that the daemon writes (the
  request, the staged program, the check mark) is hostile input: the name can be a link or a FIFO,
  the size can be large, the text can be any bytes, and the file can change after a check (TOCTOU).
- **The new version is hostile to the decision.** A new version can exit at once with status 0,
  crash at each start, run and never pass its check, or be broken in each mode of the program. The
  decision to roll back must not run the new version (ROL-030).
- **systemd can act first.** `Restart=on-failure` does not start a program that exits with status 0.
  A start limit puts the unit in `failed`, and a unit at its start limit refuses a later start, also
  the start of the previous version. Each of these can leave the machine with no daemon.
- **The machine stops.** A reboot or a loss of power can come at each step: during the check, after
  the rename, before a state file is on the disk. A stop of the machine also stops the daemon, and
  that must not look like a stop by a person.
- **A person acts.** A person can stop the daemon during the check. The second unit must survive
  that, and must not start a daemon that the person stopped (as WDG-025).
- **The watchdog.** WDG-030: the watchdog does not watch `anima-daemon`. ROL-024: it restarts no
  program of Anima while a replacement runs. It needs one sign for "a replacement runs".
- **What must never be logged (LOG-007).** The fixture has no token, no key and no secret. The
  second unit writes only versions, digests of the request, counts, times and causes. It never
  writes the bytes of a request or of a program to a log. The SSH host key of the VM is made in
  the work folder of the harness, outside the repository, and pinned in a `known_hosts` file
  (SEC-006).

## Method

Run from the checkout, with a work folder and the image outside the repository:

```sh
curl -fLO https://cloud.debian.org/images/cloud/trixie/latest/SHA512SUMS
curl -fLO https://cloud.debian.org/images/cloud/trixie/latest/debian-13-genericcloud-amd64.qcow2
sha512sum -c --ignore-missing SHA512SUMS
python3 docs/research/updates/u3/system/trial.py <work folder> <image>          # each case
python3 docs/research/updates/u3/system/trial.py <work folder> <image> silent   # one case
python3 docs/research/updates/u3/system/trial.py fuzz                           # parser property test
```

The harness ([trial.py](u3/system/trial.py)) starts the VM with `snapshot=on`, so the image file
never changes. A reboot inside the VM keeps the changes; a new run starts from the clean image.
Cloud-init gets an SSH key and a host key from a local HTTP seed. The harness then installs the
three proposed units and the fixture with [install.sh](u3/system/install.sh), and runs each case
after `install.sh reset`. The results are in [results.json](u3/system/results.json), with the
events that the second unit wrote (times on `CLOCK_BOOTTIME` of the VM, and the boot identifier).

The fixture ([program.py](u3/system/program.py)) is one program with two modes, as ROL-015 says
("a second unit of the same program"): `run` is the daemon, `update` is the replacement. A
candidate is the same file with a different `VERSION` and `BEHAVIOUR`: `good`, `silent` (runs, never
passes its check), `exit0` (exits at once with status 0) or `crash` (`abort()` at each start). A
broken candidate is broken in each mode, also as the replacement.

The layout on the machine:

| Path | Owner, mode | Who writes it |
| --- | --- | --- |
| `/usr/local/lib/anima-daemon/anima-daemon` | root, 0755 | Only `anima-daemon-update.service` (`ReadWritePaths=`) |
| `/usr/local/lib/anima-daemon/anima-daemon.previous` | root, 0755 | The same. The previous version (ROL-017) |
| `/usr/local/lib/anima-daemon/anima-daemon.updater` | root, 0755 | The same. A hard link to the last version that passed its check |
| `/var/lib/anima-daemon/update/request`, `staged` | anima-daemon, 0600, in a 0700 folder | The daemon |
| `/var/lib/anima-daemon/check/good` | anima-daemon, 0600 | The daemon: its version and its `INVOCATION_ID` |
| `/var/lib/anima-daemon-update/` (state, pending, candidate, result, tries) | root; `result.json` 0644 | Only the second unit (`StateDirectory=`) |

The sequence:

1. The daemon stages the program file and renames a request (`{"version", "sha256", "size"}`) into
   its own folder. `anima-daemon-update.path` (`PathChanged=`) starts `anima-daemon-update.service`.
2. The second unit opens the folder and the files with `O_NOFOLLOW` and `O_NONBLOCK`, refuses a
   file that is not regular or is too large, and parses the request with exact fields. It copies
   the staged file into its own folder, then checks the size and the SHA-256 of the copy, so a later
   change of the staged file has no effect. It refuses a version that is not higher (ROL-012) and
   a version that rolled back two times (ROL-032). The prototype does not check a signature (U6
   uses `crates/release-record`, ROL-010).
3. It writes its state and a `pending` mark (each with `fsync` of the file and of the folder),
   links the current file to `anima-daemon.previous`, writes the new file beside the current
   file, and renames it over the current file (ROL-016). Then `systemctl reset-failed` and
   `systemctl restart --no-block anima-daemon.service`.
4. It watches `InvocationID`, `ActiveState`, `SubState` and `Result` of the daemon unit each 0.2 s. A
   new `InvocationID` is a start. A start that ends (`auto-restart`, `failed`, `dead`) with no good
   check is a failed start. It writes the counts to its state file at each change. It counts the
   time of the check on `CLOCK_BOOTTIME` and adds it across a restart of the machine (the time
   while the machine is off does not count).
5. Passed: the check mark names the new version and the current `InvocationID`. It links the new
   file to `anima-daemon.updater` and writes `result.json`. Rolled back: 3 failed starts, the unit
   in `failed`, or 180 s with no good check. It links `anima-daemon.previous` over the current file,
   runs `systemctl reset-failed` and a restart, and waits for the check mark of the previous version.
6. At the start of the machine, the second unit starts when `pending` exists, before the daemon
   (`Before=anima-daemon.service`, `Type=notify`). It decides from its own state on disk before it
   sends `READY=1`, and it runs `anima-daemon.updater`, never the file that it replaced.

## Results

Each time is in seconds on the clock of the VM. "Request to end" is from the time that the second
unit took the request to the time that it wrote `result.json`.

| Case | Daemon unit | Outcome | Starts, failed | Request to end | Previous passed its check | Daemon after |
| --- | --- | --- | --- | --- | --- | --- |
| A new good version | Proposed | Updated. Previous kept, `updater` is the new file | 1, 0 | 1.4 | — | Active, 2.0.0 |
| Exits at once with status 0 | Proposed (`Restart=always`) | Rolled back: 3 failed starts | 3, 3 | 22.7 | Yes, 1.5 after the rollback | Active, 1.0.0 |
| Exits at once with status 0 | `Restart=on-failure` (as shipped today) | Looks like "stopped by a person": files rolled back, daemon left stopped | 1, 1 | 2.5 | Not started | **Inactive** |
| Crashes at each start | Proposed (`StartLimitIntervalSec=0`) | Rolled back: 3 failed starts | 3, 3 | 22.1 | Yes, 1.3 | Active, 1.0.0 |
| Crashes at each start | Default limit (10 s, 5) | Rolled back: 3 failed starts. With `RestartSec=10`, systemd never reaches the limit | 3, 3 | 22.4 | Yes, 1.5 | Active, 1.0.0 |
| Crashes at each start | Tight limit (120 s, 2) | systemd gives up first (`failed`). Rolled back, `reset-failed`, previous starts | 2, 2 | 22.0 | Yes, 1.4 | Active, 1.0.0 |
| Crashes at each start | Tight limit, no `reset-failed` before the start of the previous | Files rolled back, the start is refused | 2, 2 | 81.0 | No | **Failed** |
| Runs, never passes its check | Proposed | Rolled back: no good check in 180 s | 1, 0 | 181.7 | Yes, 1.5 | Active, 1.0.0 |
| A person stops the daemon during the check | Proposed | The second unit stays active. Files rolled back, daemon left stopped | 1, 1 | 8.2 | Not started | Inactive (as asked) |
| Reboot (`systemctl reboot`) 36 s into the check of a silent version | Proposed | After the start of the machine the second unit resumes with 35.5 s, then rolls back at 180.0 s of check | 2, 1 | — | Yes, 1.2 | Active, 1.0.0 |
| Loss of power (QEMU `system_reset`) after the first failed start of a crashing version | Proposed | After the start of the machine, the count (1 failed) is on the disk. Rolled back after 2 more failed starts | 3, 3 | — | Yes, 1.3 | Active, 1.0.0 |
| The same loss of power, but the second unit runs the file that it replaces (negative control) | Proposed | The second unit runs the crashing version after the start of the machine and never decides. No rollback in 120 s; the daemon restarted 11 times | 1, 1 | none | — | **Crash loop** |

Other measured facts:

- **The daemon unit cannot write its program (ROL-016).** From inside the real daemon unit
  (uid 999, `ProtectSystem=strict`): open the program for write `EACCES`, make a file in the
  program folder `EROFS`, rename the previous file over the program `EROFS`, delete the previous
  file `EROFS`, make a file in the state folder of the second unit `EROFS`. Each barrier alone also
  holds: root with only `ProtectSystem=strict` gets `EROFS` for each; the daemon account with no
  sandbox gets `EACCES` for each. (A first probe renamed two hard links of one file; `rename(2)`
  then does nothing and succeeds, so the probe uses two different files.)
- **The daemon cannot start the second unit.** `systemctl start anima-daemon-update.service` as the
  daemon account with `NoNewPrivileges=yes` fails with status 1 (no polkit rule). Only the path unit,
  that is systemd, starts it.
- **The second unit has no network (ROL-015).** From inside the real second unit: IPv4 and IPv6
  sockets `EAFNOSUPPORT`, a netlink socket `EAFNOSUPPORT`, and `/proc/net/dev` shows only `lo`. Each
  barrier alone: `PrivateNetwork=yes` gives `ENETUNREACH` to an address of the VM and shows only
  `lo`; `IPAddressDeny=any` drops the packets (the connect times out after 3 s);
  `RestrictAddressFamilies=AF_UNIX` gives `EAFNOSUPPORT`. With no sandbox the same connect succeeds.
- **The second unit needs one capability.** As root with `CapabilityBoundingSet=CAP_DAC_READ_SEARCH`,
  `PrivateNetwork=yes` and `RestrictAddressFamilies=AF_UNIX`, `systemctl show`, `reset-failed` and
  `restart` work over the private socket of systemd, and the rename into the program folder works
  under `ProtectSystem=strict` with `ReadWritePaths=` of that folder.
- **The second unit survives a stop of the daemon.** After `systemctl stop anima-daemon.service`
  during the check, `anima-daemon-update.service` was `active`.
- **One sign for ROL-024.** `anima-daemon-update.service` is `active` for the whole replacement,
  also directly after the start of the machine (`active` in the reboot case, the power cases and the
  stop case). A watchdog can read that one state and restart no program of Anima while it is active.
- **The order at the start of the machine.** The second unit resumed at 25.2 s (reboot case) and
  17.6 s (power case) of the boot clock, and the daemon started after it (25.5 s and 18.1 s).
- **A stop for the reboot counts as a failed start.** The stop of the daemon at the reboot ended
  its start with no good check, so the count was 1 failed after the reboot. With the limit of 3, a
  version that needs more than one reboot to pass its check is rolled back. The shutdown is not
  taken for a stop by a person: the second unit asks `systemctl is-system-running` (`stopping`).
- **A file with no `fsync` is lost at a loss of power.** In two runs of the harness, files that the
  VM wrote with no `fsync` shortly before `system_reset` were not on the disk after the start: SSH
  did not start and cloud-init could not read a JSON file that it had written, and in the next run a
  drop-in of the harness had no effect. The state of the second
  unit, written with `fsync` of the file and of the folder, was complete after each of the three
  losses of power. The harness now runs `sync` after its own setup.
- **Hostile requests.** Each was refused and changed nothing: text that is not JSON, an extra field
  (`path`), a link to `/etc/shadow`, a FIFO, a request of 9000 bytes, a wrong digest, a lower
  version (ROL-012), and a third try of a version that rolled back two times (ROL-032).
- **Parser property test.** 20000 mutations of a valid request (seed 897) through `parse_request`:
  no exception, and each accepted value has the exact fields, a version of the form, and a size in
  range. Fixed cases: empty, invalid UTF-8, an array, `null`, capitals in the digest, a leading zero,
  `true` and `1e3` as the size.

## What the facts change

ROL-015 and ROL-030 change (version 2.16 of the plan). The reasons:

1. **The second unit must run the last version that passed its check.** If its `ExecStart=` names
   the file that it replaces, the new version makes the decision after a restart of the machine,
   and a version that is broken in each mode is never rolled back (the negative control). ROL-030
   says that the decision must not depend on the new version; this is how a unit obeys it.
2. **The daemon unit must start the daemon again after each exit, and systemd must not stop by
   itself.** With `Restart=on-failure` (the shipped unit), a new version that exits with status 0
   stays stopped and is the same, to the second unit, as a stop by a person: the machine is left
   with no daemon. With a start limit that systemd reaches first, the unit is `failed`, and without
   `reset-failed` the previous version does not start. Thus: `Restart=always`,
   `StartLimitIntervalSec=0`, and `reset-failed` before each start that the second unit asks for.
3. **The count of ROL-030 is kept by the second unit on disk.** The starts are the invocations of
   the daemon unit; the 3 minutes are counted while the machine runs and are added across a restart.

ROL-016 needs no change: the measured layout obeys it. ROL-017 needs no change: `anima-daemon.updater`
is a second name of one of the two kept versions, not a third version.

## The unit files that U6 ships

- [anima-daemon.unit](u3/system/anima-daemon.unit), installed as
  `/etc/systemd/system/anima-daemon.service`: the shipped unit
  (`crates/daemon/units/anima-daemon.system.unit`) with `ExecStart=/usr/local/lib/anima-daemon/anima-daemon run`,
  `Restart=always` and `StartLimitIntervalSec=0`. It has no `ReadWritePaths=`.
- [anima-daemon-update.unit](u3/system/anima-daemon-update.unit), installed as
  `/etc/systemd/system/anima-daemon-update.service`: `Type=notify`,
  `ExecStart=/usr/local/lib/anima-daemon/anima-daemon.updater update`, `Before=anima-daemon.service`,
  `ConditionPathExists=|` on `pending` and on the request, `ReadWritePaths=/usr/local/lib/anima-daemon`,
  `StateDirectory=anima-daemon-update`, `CapabilityBoundingSet=CAP_DAC_READ_SEARCH`,
  `PrivateNetwork=yes`, `IPAddressDeny=any`, `RestrictAddressFamilies=AF_UNIX`, and the sandbox of the
  daemon unit. `WantedBy=multi-user.target`.
- [anima-daemon-update.path.unit](u3/system/anima-daemon-update.path.unit), installed as
  `/etc/systemd/system/anima-daemon-update.path`: `PathChanged=/var/lib/anima-daemon/update/request`.

What U6 must build around them: the `update` mode in `anima-daemon` (Rust), the signature check of
ROL-010 with `crates/release-record`, the check mark after `anima-daemon doctor`, an accepted push
and the hub's view of the version (ROL-029), and the report of `result.json` to the hub. U28 moves an
installation from `/usr/local/bin/anima-daemon` to this layout. The installer's test of the rendered
unit (`met_019_the_rest_of_each_unit_is_left_as_it_was`) changes with the unit.

## Question for the operator

OD-ROL-25 of the plan: what the second unit does when a person stops the daemon during the check.
The prototype puts the previous version back and leaves the daemon stopped (the person-stop case
above). It counts that stop as a try of ROL-032; the recommendation is that U6 does not (as ROL-058).

## Not measured

- The Mac (launchd). U3 stays partly measured until it is done on a Mac.
- Real Anima programs: the fixture is Python. The `doctor` check, a push accepted by a hub and the
  hub's view of the version (ROL-029) are not in the check: the mark comes from the fixture. The
  machine cannot prove that a new version that writes a good mark is good; only the hub can see that.
- The signature of the release record (ROL-010): only the size and the SHA-256 are checked.
- A loss of power inside the rename sequence itself (between the link, the write and the rename).
  The losses of power were during the check.
- More than one restart of the machine during one check, and a machine whose clock jumps.
- Other systemd versions and distributions: systemd 257 on Debian 13 only. The shipped daemon unit
  already needs systemd 249 (`SocketBindDeny=`); an older systemd is not tested.
- A real watchdog (WDG tasks G2 to G8 are not built). Only the sign of ROL-024 is measured.
- A stop of the second unit by a person during the check. It then resumes only at the next start of
  the machine or the next request.
- Disks other than the ext4 root of the image, and SELinux or AppArmor profiles.
