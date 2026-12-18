# Give a legacy daemon the update function (U28)

Version 1, 2026-12-18. The owner of the requirements is
[daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) (task U28; R-897, ROL-044, ROL-018).
This procedure adds no requirement.

A daemon that was installed before the update function cannot update itself. The hub shows its machine
as "Needs a manual installation" (ROL-044, U29). This procedure installs the second unit of ROL-015 one
time, by hand, with no desktop application. After it, the hub can update the daemon.

The command does these steps. It stops at the first step that fails.

1. It finds the legacy system unit `anima-daemon.service`. That unit must start a program as
   `<program> run`, run as the account `anima-daemon` and use the folder `/var/lib/anima-daemon`.
2. It checks the signed release record, the version, the target and the program with the key that is
   in the program (ROL-010). A file that fails a check is not installed, and the legacy daemon does
   not restart (ROL-011).
3. It installs `/usr/local/lib/anima-daemon/anima-daemon` and its second name `anima-daemon.updater`,
   the units `anima-daemon-update.service` and `anima-daemon-update.path`, and a new
   `anima-daemon.service` that starts the new program. It keeps a copy of the legacy unit in
   `/var/lib/anima-daemon-bootstrap/`.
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
is rolled back by the next run, and then the next run starts again.

## Before you start

- The machine runs Linux on x86-64 with systemd, and the daemon runs as a system unit
  (`systemctl status anima-daemon.service` shows `/etc/systemd/system/anima-daemon.service`).
  A daemon in a user unit (`~/.config/systemd/user/anima-daemon.service`) is refused: see the open
  decision on user units in the plan.
- The release must hold the update function (task U6-daemon). The check waits for the mark that only
  such a daemon writes. With an older release, each run rolls back after 3 minutes.
- The machine can reach `https://releases.anima.ing`. The daemon itself never connects to it.
- You have a root shell on the machine. The command never calls `sudo` itself.

## Steps

1. Choose the version. It is the stable release that the hub runs, or a later one. Below it is
   `<version>`.
2. Get the files of the release into a new folder that only root can write:

   ```sh
   sudo install -d -m 0700 /root/anima-bootstrap
   cd /root/anima-bootstrap
   for name in anima-daemon release-record.json release-record.json.sig; do
     sudo curl -fsSL --proto '=https' -o "$name" "https://releases.anima.ing/linux-x86_64/<version>/$name"
   done
   ```

3. Compare the SHA-256 of `anima-daemon` with the value of the release from a second source, for
   example the release page on GitHub. This step is the trust of the first run: the program that you
   start as root checks the signed record itself, but only a program that you trust can do that check.

   ```sh
   sha256sum /root/anima-bootstrap/anima-daemon
   ```

4. Look at what the command will do. This changes nothing:

   ```sh
   sudo chmod 0755 /root/anima-bootstrap/anima-daemon
   sudo /root/anima-bootstrap/anima-daemon bootstrap --version <version> --plan
   ```

   The expected answer is `--plan, nothing changed: Begin { legacy_program: "..." }`. Any other answer
   is a refusal with its cause. Correct the cause, or stop here.
5. Run the bootstrap. It takes up to 3 minutes and 30 seconds. Do not stop it. If the connection is lost, connect
   again and run the same command at once: until then the new daemon can run without its check, and the next run
   rolls it back and starts again:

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
| A drop-in file that changes `ExecStart=`, `User=` or `ANIMA_DAEMON_HOME` | The effective unit decides; a form that is not one plain `<program> run` is refused |
| A unit of a package (`/usr/lib/systemd/system`) | Refused |
| A program in `/usr/local/lib/anima-daemon` that the unit does not start | Refused; it is not overwritten |
| Two runs at the same time | The second is refused ("another bootstrap runs") |

The command writes no token, no record, no signature and no file content to its output (LOG-007).
