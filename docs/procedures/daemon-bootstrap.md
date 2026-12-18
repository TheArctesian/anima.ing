# Give a legacy daemon the update function (U28)

Version 4, 2026-12-18. Version 4 records the final U11 pass (B2, B3, B5): a run after a cut run only rolls back,
the printed SHA-256 is information only, a release lower than the legacy daemon is refused, step 3 names the
second source of the SHA-256, and the table of hostile cases has the new refusals.
Version 3 records the corrections of the U11 review of U28: `--plan` only reads and
fetches nothing, so step 4 no longer prints the SHA-256, and the table of hostile cases has the new refusals.
Version 2 records R-NEW-u28answers: the command fetches the release itself, from the hub
by default or from the release host, and the procedure confirms the form of the unit first. The owner of the requirements is
[daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) (task U28; R-897, ROL-044, ROL-018).
This procedure adds no requirement.

A daemon that was installed before the update function cannot update itself. The hub shows its machine
as "Needs a manual installation" (ROL-044, U29). This procedure installs the second unit of ROL-015 one
time, by hand, with no desktop application. After it, the hub can update the daemon.

The command does these steps. It stops at the first step that fails.

1. It finds the legacy system unit `anima-daemon.service`. That unit must start a program as
   `<program> run`, run as the account `anima-daemon` and use the folder `/var/lib/anima-daemon`.
2. It fetches the release (the program, its signed release record and the signature). By default it asks the
   hub of the machine, with the hub address and the token from the configuration of the daemon (K8 Section 8.3).
   With `--from-release-host` it fetches the release from `https://releases.anima.ing` and prints the SHA-256 of the
   program. The fetch runs as the account `anima-daemon`; the command never prints the hub address or the token.
   The same process runs the legacy program with `--version`. Then the command checks the signed release record,
   the version, the target and the program with the key that is in the program (ROL-010). The version must be at
   least the version of this program and the version that the legacy program printed (ROL-012). If the legacy
   program prints no version that the command can read, the command says that the version is unknown and checks
   only against its own version. A file that fails a check is not installed, and the legacy daemon does
   not restart (ROL-011).
3. It installs `/usr/local/lib/anima-daemon/anima-daemon` and its second name `anima-daemon.updater`,
   the units `anima-daemon-update.service` and `anima-daemon-update.path`, and a new
   `anima-daemon.service` that starts the new program. It keeps a copy of the legacy unit in
   `/var/lib/anima-daemon-bootstrap/`. It enables only `anima-daemon.service` here; it enables the two units of
   the update after the check of step 5 passes.
4. It does not move or change `/var/lib/anima-daemon`. The enrolment, the device identity, the
   configuration, the token, the buffer and the workspaces stay in place, with the same owner and
   the same modes (ROL-018). The command opens no file in that folder.
5. It starts the new daemon and checks it as the second unit does (ROL-029, ROL-030). The check
   passes when the new daemon writes the mark of its check after the hub accepts one push from it.
   It fails after 3 failed starts, after a stop, or after 3 minutes with no mark.
6. If the check fails, it puts the legacy unit back and starts the legacy program again. The legacy
   program stays in its place in each case.

The command is safe to run again. A run on a machine that has the second unit changes nothing. A run
that stopped before its end (a stop of the command, a lost SSH connection, a restart of the machine)
is rolled back by the next run. That run only rolls back: it fetches nothing and says that the legacy daemon
runs again. Run the command once more to start the bootstrap.

## Before you start

- The machine runs Linux on x86-64 with systemd, and the daemon runs as a system unit
  (`systemctl status anima-daemon.service` shows `/etc/systemd/system/anima-daemon.service`).
  A daemon in a user unit (`~/.config/systemd/user/anima-daemon.service`) is refused and nothing changes
  (R-NEW-u28answers item 2). The conversion of a user unit is deferred work.
- The release must hold the update function (task U6-daemon). The check waits for the mark that only
  such a daemon writes. With an older release, each run rolls back after 3 minutes.
- The machine can reach `https://releases.anima.ing`, for the program that starts the bootstrap.
- The fetch from the hub needs a hub release that holds U6-hub (R-908 item 4). A hub without it answers
  404 `NO_RELEASE`: the command changes nothing and says to run again with `--from-release-host`. Then use
  `--from-release-host` in steps 4 and 5.
- You have a root shell on the machine. The command never calls `sudo` itself.

## Steps

1. Before the rollout, on one machine, confirm the form of the daemon. Expected: the first command lists
   `anima-daemon.service`, and the second lists no unit of Anima:

   ```sh
   systemctl list-unit-files 'anima*'
   systemctl --user list-unit-files 'anima*'
   ```

   Run the second command as the user who installed the daemon, not as root. If it lists `anima-daemon.service`,
   that machine has a user unit: stop, and tell the owner of the plan.
2. Choose the version. It is the stable release that the hub runs, or a later one. It must be at least the
   version that the machine runs now: `<legacy program> --version`, with the program of the `ExecStart=` line of
   `systemctl cat anima-daemon.service`. The command refuses a lower version. Below it is `<version>`.
3. Get the program that runs the bootstrap into a new folder that only root can write, and compare its SHA-256
   with the value of the release from a second source. This step is the trust of the first run: the program that
   you start as root checks the signed record itself, but only a program that you trust can do that check.
   The second source is one of these:
   - The SHA-256 values in the summary of the release run on GitHub: the job `daemon-publish-linux`
     ([releases.md](releases.md), "The daemon alone", the paragraph after the targets).
   - The check by hand of [releases.md](releases.md): first the signature of the record with the public updater
     key (`anima-hub release check-record`, the check of the publish jobs), then the SHA-256 of the program
     against the `sha256` of the program in the record ("To check the files of a release by hand").

   ```sh
   sudo install -d -m 0700 /root/anima-bootstrap
   sudo curl -fsSL --proto '=https' -o /root/anima-bootstrap/anima-daemon \
     "https://releases.anima.ing/linux-x86_64/<version>/anima-daemon"
   sudo chmod 0755 /root/anima-bootstrap/anima-daemon
   sudo sha256sum /root/anima-bootstrap/anima-daemon
   ```

4. Look at what the command will do. This reads the units and the journal only: it takes no lock, makes no folder
   and fetches nothing:

   ```sh
   sudo /root/anima-bootstrap/anima-daemon bootstrap --version <version> --plan
   ```

   The expected answer is `--plan, nothing changed: Begin { legacy_program: "..." }`. Any other
   answer is a refusal with its cause. Correct the cause, or stop here.
5. Run the bootstrap. It takes up to 3 minutes and 30 seconds after the fetch. Do not stop it. With
   `--from-release-host` the command first prints the SHA-256 of the program that it fetched. That line is
   information only: the command installs only the program that matches the signed release record, from the same
   check. If the connection is lost, connect again and run the same command at once: until then the new daemon can
   run without its check. That run only rolls back and says that the legacy daemon runs again; then run the same
   command once more to start the bootstrap:

   ```sh
   sudo /root/anima-bootstrap/anima-daemon bootstrap --version <version>
   ```

6. Read the answer:
   - `the daemon <version> runs with the second unit; it can update itself`: done.
   - The same answer with a list of lines of the legacy unit: those lines were in the legacy unit and
     are not in the new one. The copy is in `/var/lib/anima-daemon-bootstrap/anima-daemon.service.legacy`.
     Put each line that you need in a drop-in file, for example
     `/etc/systemd/system/anima-daemon.service.d/site.conf`, then run `systemctl daemon-reload` and
     `systemctl restart anima-daemon.service`. Drop-in files that were there before stay and apply.
   - `start_failed`, `no_check` or `stopped`, and "the legacy daemon runs again": nothing of the
     daemon's folder changed. Look at `journalctl -u anima-daemon.service` for the cause.
   - "the run before had stopped before its end: it is rolled back": the legacy daemon runs again. Run the
     same command again to start the bootstrap.
7. In the client, open the Device page of the machine. The About card shows the new version, and the
   update shows as possible (the `updater` of K8 is `unit`).
8. You can delete `/root/anima-bootstrap`. Keep the legacy program until the new daemon has run for
   one day; then you can delete it.

## Hostile cases and how the command answers

| Case | Answer |
| --- | --- |
| A file of the release that is not the file of the record | "the release was refused: the file is not the file that the release record names"; nothing changed and nothing restarted |
| A record that a different key signed, or a different version or target | "the release was refused: the signature of the release record is not good", or a different reason of the record; nothing changed |
| A link, a pipe or a folder in place of a file of the release, the mark or the journal | Refused; the command follows no link |
| The daemon's folder is a link, belongs to a different account or is open to others | Refused before any change |
| A drop-in file that sets `ExecStart=`, `User=`, `Group=`, `DynamicUser=`, an empty `Environment=`, `UnsetEnvironment=` or `EnvironmentFile=` | Refused by the name of the file: a drop-in file stays and would change the new unit too. Move the line, then run again |
| A release lower than the program that runs the bootstrap | "the release is lower than this program ..."; nothing changed |
| A release lower than the legacy daemon that runs on the machine | "the release is lower than the legacy daemon ... that runs on this machine"; nothing changed. A legacy program that prints no version that the command can read: the command says that the version is unknown and checks only against its own version |
| A unit file or a drop-in file of the daemon, or its folder, that is not of root or that another account can write | Refused by the name of the file, before any change |
| A unit or a drop-in file that changed on the disk since systemd loaded it (`NeedDaemonReload=yes`) | Refused: run `systemctl daemon-reload`, look at `systemctl cat anima-daemon.service` again, then run again |
| A line of a unit that a comment line or a backslash at the end of the line before seems to hide | Read as systemd reads it: a comment line never continues a line, only an odd number of backslashes does, and `\r` ends a line |
| A release of the other channel (a nightly for a stable program, or the reverse) | "the release is of the other channel than this program ..."; nothing changed |
| `/var/lib/anima-daemon-bootstrap` open to other accounts, or a folder above `/usr/local/lib/anima-daemon` that another account can write | Refused before any change |
| A copy of the legacy unit that is not the copy of the run that the journal names | The rollback stops at "its copy is not the one of this run"; nothing is put back from it |
| A fetch that does not end, or that the account of the daemon stops | Stopped after 15 minutes; nothing changed |
| A unit of a package (`/usr/lib/systemd/system`) | Refused |
| A program in `/usr/local/lib/anima-daemon` that the unit does not start | Refused; it is not overwritten |
| Two runs at the same time | The second is refused ("another bootstrap runs") |
| A hub that gives no release to this machine | "the hub does not give this release to this machine (404 NO_RELEASE) ..."; nothing changed |
| A redirect of the release host | Not followed; "the release could not be fetched"; nothing changed |
| A daemon with no configuration or token | "is the daemon enrolled?"; nothing was sent |

The command writes no token, no hub address, no record, no signature and no file content to its output (LOG-007).
