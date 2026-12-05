# Record: G1, what the supervisors show (watchdog prototype)

Version: 4. Date: 2026-12-05.
Status: Partly measured. The Mac part is measured: launchd in the domains `gui` and `user` of one
user, and Docker in Docker Desktop. On Linux, systemd (the user manager) is measured. The Linux
items of Section 8 are open, the right of WDG-040 among them: they need root on a Linux machine.
Version 2 adds the cases that an independent review found missing, and runs both scripts again.
The reviewer accepted version 2. Version 3 adds the systemd results from the operator's Linux
machine (operator, 2026-11-16: "you can run it on my linux machine with the anima cli").
Version 4 (R-744 names G1) adds the second launchd part on macOS 27.3: the log of launchd, the
domain `user`, the throttle, and the right to restart from a job of the same user (Section 3.1).
It changes F-L1, F-L3 and F-L5, and it adds Section 8, what the Linux half still needs.

This document is a record (work plan, Section 9; PLN-010). It adds no requirement. Its Section 7
lists inputs for the owner of the requirements,
[watchdog.md](../../proposals/watchdog.md).

## 1. Purpose

Task G1 of [watchdog.md](../../proposals/watchdog.md) asks for measured answers to three
questions:

1. Which signs tell a stop by a person from a failure, for each supervisor (WDG-025)?
2. Which states mean that the supervisor starts the program again, so that the watchdog must
   wait (WDG-023)?
3. How does the second unit of a Linux system installation get the right to restart (WDG-040)?
   On a Mac, which jobs can a job of the user restart?

## 2. Method

- The watched program is `g1prog` ([g1/prog/main.go](g1/prog/main.go)). It is not part of Anima.
  The mode `serve` runs until SIGTERM and then exits 0. The mode `plain` catches no signal. The
  mode `crash` exits with a given code after a given time. The mode `health` is a health probe.
- Each supervisor has one script. Each script starts the program in each case, reads the state of
  the supervisor at intervals, and removes what it made at the end, also when the script stops.
- Each reading starts with the time since the step of the case, from the clock. launchd is read at
  intervals of about 1 s, and Docker and systemd at intervals of about 0.5 s. A time in this
  record is thus correct to about one interval.

| Supervisor | Script | Machine | Result |
| --- | --- | --- | --- |
| launchd | [g1/launchd.sh](g1/launchd.sh) | macOS 27.0.1 (26A434), Apple silicon, a job of the user domain `gui/501` | [launchd log](g1/results/launchd-macos-27.0.1.log) |
| Docker | [g1/docker.sh](g1/docker.sh) | Docker Engine 29.9.3 in Docker Desktop, linux/arm64, on the same Mac. The image is built from `scratch`; nothing is downloaded. | [Docker log](g1/results/docker-29.9.3-desktop-arm64.log) |
| systemd | [g1/systemd.sh](g1/systemd.sh) | Pop!_OS 24.04, x86_64, systemd 255 (255.4-1ubuntu8.15pop0), the user manager of user 1000. The files went up with `anima files put`, the script ran through `anima ssh`, and the log came back with `anima files get`. | [systemd log](g1/results/systemd-255-pop-os-24.04-user.log) |
| launchd, part 2 (version 4) | [g1/launchd-signs.sh](g1/launchd-signs.sh) | macOS 27.3 (26C5047e), Apple silicon, the same Mac. Jobs of the domains `gui/501` and `user/501`, read through `launchctl print` and the log of launchd (`log stream`). | [launchd part 2 log](g1/results/launchd-signs-macos-27.3.log) |

The scripts read the state as a watchdog can read it: `launchctl print` and the log of launchd
(`log show`), `docker inspect` and `docker events`, `systemctl show` and the journal. None reads
the process table (WDG-006).

## 3. Results: launchd

Cases L1 to L15 of the launchd log. "A person" is a command that a person types. "From a shell"
is a signal that the script sends with `kill`; a person and a crash can both cause it.

| Case | KeepAlive | What happened | What `launchctl print` shows |
| --- | --- | --- | --- |
| L1 | true | `serve` gets SIGKILL from a shell. | `state = spawn scheduled` until about 8 s, then `running`. `runs` goes from 1 to 2. `last terminating signal = Killed: 9`. |
| L2 | true | A person: `launchctl kill SIGTERM`. `serve` exits 0. | `spawn scheduled` until about 6 s, then `running`. `runs` goes from 2 to 3. `last exit code = 0`. |
| L12 | true | A person: `launchctl stop`. | The same as L2: `spawn scheduled` until about 8 s, then `running`, `last exit code = 0`. |
| L13 | true | A person: `kill -TERM` from a shell. | The same as L2: `spawn scheduled` until about 6 s, then `running`, `last exit code = 0`. |
| L3 | true | A person: `launchctl disable`, then `launchctl bootout`. | After `disable`: no change, the job runs; `print-disabled` shows `=> disabled`. After `bootout`: `Could not find service`. The `disabled` mark stays after `bootout`. |
| L4 | `SuccessfulExit = false` | `crash` exits 1 after 2 s, each time. | `spawn scheduled`, then `running` for about 2 s. The starts are at intervals of about 10 s. The attempts did not stop in the 28 s of the case. |
| L5 | `SuccessfulExit = false` | A person: `launchctl kill SIGTERM`. `serve` exits 0. | `not running`, `last exit code = 0`. launchd does not start it again. |
| L6 | none | `crash` exits 3. | `not running`, `last exit code = 3`. |
| L7 | none | `serve` gets SIGKILL from a shell. | `not running`, `last terminating signal = Killed: 9`. |
| L8 | none | A person: `launchctl kill SIGTERM`. `serve` exits 0. | `not running`, `last exit code = 0`. |
| L14 | none | A person: `launchctl kill SIGTERM`. `plain` does not catch it. | `not running`, `last terminating signal = Terminated: 15`. |
| L9 | none | Not running: `launchctl kickstart -k`. | The command returns after about 15 s. Then `running`. `runs` goes from 1 to 3 and `last terminating signal = Terminated: 15`. |
| L10 | none | Not running: `launchctl kickstart` (no `-k`). | The command returns after about 7 s. Then `running`. `runs` goes from 1 to 2. `last exit code` does not change. |
| L11 | none | `serve` runs: `launchctl kickstart -k`. | The command returns after about 7 s. A new process runs; `runs` goes from 2 to 3. `last exit code = 0`, because `serve` exits 0 on SIGTERM. |
| L15 | none | `plain` runs: `launchctl kickstart -k`. | The command returns after about 8 s. A new process runs; `runs` goes from 1 to 2. `last terminating signal = Terminated: 15`. |

Findings:

- **F-L1.** While launchd waits to start a job again, `state` is `spawn scheduled` (L1, L2, L4,
  L12, L13). This is the state to wait for (WDG-023). An earlier run, which is not in the log,
  also showed `xpcproxy` for one reading during a start; this is not logged evidence. Version 4
  adds: `spawn scheduled` lasts only while launchd throttles a job that ran for less than 10 s
  (F-L8), and the log of launchd shows `xpcproxy` for less than 10 ms (F-L8).
- **F-L2.** launchd starts a job again about 10 s after its last start (L1, L2, L4). In L4 the
  attempts did not stop in 28 s. This record does not show if launchd stops its attempts later.
- **F-L3.** `launchctl print` does not show who stopped a job. After `launchctl kill SIGTERM`,
  `launchctl stop` or `kill -TERM`, a program that exits 0 on SIGTERM shows `last exit code = 0`
  (L2, L5, L8, L12, L13). A program that does not catch SIGTERM shows `Terminated: 15` (L14).
  A program that ends by itself with 0 shows the same as the first. Version 4: the log of launchd
  shows the sender (F-L9).
- **F-L4.** With KeepAlive true, a person cannot stop a job with `launchctl kill`,
  `launchctl stop` or `kill`: launchd starts it again (L2, L12, L13). In the cases measured, the
  stops that stay are a job that is not loaded (`bootout`) and a job that is disabled (L3).
- **F-L5.** `launchctl kickstart` returned only after 7 to 15 s (L9 to L11, L15). The waits are
  about the time left until 10 s after the last start (F-L2), but the log does not show the
  cause. The 15 s of L9, which added two runs, is not explained. Version 4 shows the cause: the
  throttle (F-L12).
- **F-L6.** `kickstart` without `-k` starts a job that is not running and adds one run (L10).
  `kickstart -k` on a job that is not running adds two runs and reports `Terminated: 15` (L9).
  `kickstart -k` on a running job reports the exit of the old process: `last exit code = 0` for
  `serve` (L11), `Terminated: 15` for `plain` (L15). A restart by the watchdog with `-k` can thus
  look the same as a person's `launchctl kill SIGTERM` (L15 and L14).

## 3.1 Results: launchd, part 2 (version 4)

The script [g1/launchd-signs.sh](g1/launchd-signs.sh) ran on 2026-12-05 on the same Mac, now on
macOS 27.3 (26C5047e), as user 501 from a shell of the session `Aqua`. It loads only its own
jobs, `ing.anima.g1.watch` and `ing.anima.g1.helper`, and it never runs `enable` or `disable`.
It runs the cases K1 to K8 in the domain `gui/501` and then in the domain `user/501`. It reads
`launchctl print` each 0.2 s and writes a line only when the fields change. After each case it
reads the log of launchd with `log show` from the start of the case. The program `g1fault` is a
small C program that the script compiles: `segv` writes to address 0 after 2 s, `abort` calls
`abort()` after 2 s, and `hold` waits for a signal and catches none. The [log of the
run](g1/results/launchd-signs-macos-27.3.log) has each line. The table gives the lines that
matter; the two domains gave the same result in each case K1 to K8.

| Case | What happened | `launchctl print` | The log of launchd |
| --- | --- | --- | --- |
| P1 | `bootstrap` into `user/501` of a job file with no `LimitLoadToSessionType` | — | `Bootstrap failed: 5: Input/output error` |
| P2 | The label loaded in `user/501`, then `bootstrap` of the same label into `gui/501` | — | `Bootstrap failed: 5: Input/output error` |
| K1 | KeepAlive true, `serve` ran 11 s. A person: `launchctl kill SIGTERM`. | `running`, `runs = 2`, `last exit code = 0` at the first sample | `signal service: caller = launchctl[…]<-bash[…]<-zsh[…]<-…, value = 0xf`, then `exited due to exit(0)`. The new process ran 6 ms to 8 ms later. |
| K2 | KeepAlive true, `plain` (Go) ran 11 s. `kill -TERM` from a shell. | `running`, `runs = 2`, `Terminated: 15` | `exited due to SIGTERM \| sent by g1prog[…]`: the program itself |
| K2b | KeepAlive true, `g1fault hold` (C) ran 11 s. `kill -TERM` from a shell. | The same as K2 | `exited due to SIGTERM \| sent by bash[…]`: the shell of the script |
| K2c | The same as K2b, with `/bin/kill -TERM` | The same as K2 | `exited due to SIGTERM \| sent by kill[…]` |
| K3 | KeepAlive true, `plain` ran 11 s. `kill -KILL` from a shell. | `running`, `runs = 2`, `Killed: 9` | `exited due to SIGKILL \| sent by bash[…]` |
| K4 | KeepAlive true, `crash`: exit 1 after 2 s | `spawn scheduled`, `last exit code = 1` | `exited due to exit(1)`, `Service only ran for 2 seconds. Pushing respawn out by 8 seconds.` |
| K5 | KeepAlive true, `g1fault segv` | `spawn scheduled`, `Segmentation fault: 11` | `exited due to SIGSEGV \| sent by exc handler[…]`, `service has crashed 1 times in a row`, `Pushing respawn out by 8 seconds` |
| K6 | KeepAlive true, `g1fault abort` | `spawn scheduled`, `Abort trap: 6` | `exited due to SIGABRT \| sent by g1fault[…]`: the program itself; `service has crashed 1 times in a row` |
| K7 | KeepAlive true, `serve` ran 11 s: `launchctl kickstart -k` | The command returned in 0.02 s. `running`, `runs = 2` at the first sample. | `signaled service: Terminated: 15`, with no caller; `exited due to exit(0)`; the new process 5 ms to 10 ms later |
| K7b | The same as K7, after 3 s | The command returned after 7.03 s. | `Pushing respawn out by 7 seconds`, `launch already in progress`; the new process 7 s later |
| K8 | A person: `launchctl bootout` | The command returned in 0.02 s. `Could not find service` at the first sample. | `bootout initiated by: launchctl[…]<-bash[…]<-…`, `signaled service: Terminated: 15`, `exited due to exit(0)` |
| R1 | A helper job in `gui/501` (an `sh` script) acts on the watched job in `gui/501`: `print`, `kickstart -k`, `kill SIGTERM` | `print` exit 0. `kickstart -k` exit 0 in 0.02 s, and the job has a new process. `kill` exit 0. | `kickstart -k`: `signaled service: Terminated: 15`, with no caller. `kill`: `caller = launchctl[…]<-bash[…]`; the chain stops at the helper job. |
| R2 | The same, a helper job in `user/501` (session `Background`) on a job in `gui/501` | The same as R1 | The same as R1 |
| R3 | The same, a helper job in `gui/501` on a job in `user/501` | The same as R1 | The same as R1 |
| S | `launchctl print system/com.apple.logd`, by the shell of the script and by each helper | `state = running`, with no root | — |
| A | The oldest line of launchd that `log show` finds, at 15:24 | 07:14:36 of the same day: 8 h 10 min before. The oldest line of any process: 2026-11-20. The Mac started on 2026-11-29. | — |
| W1 | `gui/501`, `SuccessfulExit = false`, `crash`: exit 1 after 1 s, for 150 s | `spawn scheduled` for about 9 s, then `running` for about 1 s, again and again. `runs` reached 15. | `Service only ran for 1 seconds. Pushing respawn out by 9 seconds.` at each exit. No line says that launchd stops. |

The script ran three times. The first run read the log with `log stream`, and its samples did not
run because of a fault in the script; this session stopped it after two cases. The second run, of
the corrected script, gave the same results as the third run in each case that both have. The
third run added K2b, K2c, K7b, A and the `kill` of the helper; its log is the result. One more
measurement is not in the script. In the first run the log part of each case was empty. Then,
from the same shell:

| Command | Result |
| --- | --- |
| `log stream --style compact --process 1`, for 8 s, with a `bootstrap` and a `bootout` of the test job | No line of launchd |
| `log stream --style compact`, for 5 s | 5,800 lines of other processes, no line of launchd |
| `log show --predicate 'process == "launchd"'` over the 40 s before the command | 753 lines of launchd |

Findings:

- **F-L7.** The domain `user/501` takes a job only when its job file has
  `LimitLoadToSessionType = Background` (P1). One label can be in only one of the two domains of
  a user (P2). In the cases K1 to K8, the two domains gave the same states, the same fields and
  the same lines of the log.
- **F-L8.** launchd starts a KeepAlive job again at once when the job ran for 10 s or more: the
  new process ran 4 ms to 10 ms after the exit (K1 to K3, K7), and no sample of 0.2 s showed
  `spawn scheduled`. When the job ran for less than 10 s, launchd waits for the rest of the 10 s
  (`minimum runtime = 10` in `launchctl print`). The state is then `spawn scheduled`, and the
  log says "Service only ran for N seconds. Pushing respawn out by 10 − N seconds" (K4 to K6, K7b,
  W1). The log also shows the states `spawning` and `xpcproxy` during a start; in the log each
  lasted less than 10 ms, and one sample of W1 (at 111.33 s) showed `xpcproxy`.
- **F-L9.** The log of launchd shows who stopped a job; `launchctl print` does not (F-L3). The log
  gives the chain of parent processes for `launchctl kill` (K1) and for `launchctl bootout` (K8).
  For a signal, it gives the process that sent it: `bash` (K2b, K3), `kill` (K2c),
  `exc handler` for a fault (K5). For an exit, it gives the code (K1, K4).
- **F-L10.** "sent by" names the last process that sent the signal. The Go program `plain`
  catches SIGTERM through the Go runtime, which sends the signal again to the program. Thus the
  log says "sent by g1prog" (K2), not the shell that sent it first (K2b). A program that calls
  `abort()` also sends its signal to itself (K6).
- **F-L11.** launchd writes "service has crashed N times in a row" after SIGSEGV (K5) and SIGABRT
  (K6). It did not write the line after an exit with 1 (K4), after SIGKILL or SIGTERM from a
  different process (K2b, K2c, K3), or after the SIGTERM that the Go runtime sent again (K2).
  This line and a nonzero exit code are the signs of a failure. A fault and `abort()` also wrote
  a crash report to `~/Library/Logs/DiagnosticReports` (four reports, `EXC_BAD_ACCESS` with
  `SIGSEGV` and `EXC_CRASH` with `SIGABRT`).
- **F-L12.** `kickstart -k` on a job that ran for 10 s or more returned in 0.02 s, and the new
  process ran at once (K7). On a job that ran for 3 s, it returned after 7.03 s, when the throttle
  ended (K7b). This is the cause of the waits of F-L5. The log of `kickstart -k` has no caller
  (K7, R1 to R3); `launchctl kill` and `bootout` have one.
- **F-L13.** A job of a user can read and restart each job of the same user, in its own domain and
  in the other one (R1 to R3). It needs no right other than the user ID. A job of the user and the
  shell can read the state of a system job with no root (S). This record did not try to change a
  system job.
- **F-L14.** The chain of parent processes tells a command from a terminal from a command of a
  job. A command from the shell of the script had the chain up to the application that started
  the shell (K1, K8). A command of the helper job had a chain that stops at the helper (R1 to R3),
  because launchd started the helper.
- **F-L15.** In this shell of user 501, `log stream` gave no line of launchd. `log show` gave the
  lines. A watchdog must read the store at intervals with `log show`, or with the same interface
  that `log show` uses. This record did not try `log stream` as root.
- **F-L16.** At the time of case A, the store had the lines of launchd of the last 8 h 10 min
  only. It had lines of other processes from 2026-11-20. launchd writes many lines (753 in 40 s,
  most for the jobs of `mdworker`); this record does not show if that is the cause. A watchdog
  that reads the log some hours after an exit can find no sign of F-L9.
- **F-L17.** With `SuccessfulExit = false`, launchd started a job that fails after 1 s 15 times in
  150 s, one start each 10 s, and did not stop (W1). This record found no state that says that
  launchd stopped its attempts (WDG-024). It did not run longer than 150 s.

## 4. Results: Docker

Cases D1 to D13 of the Docker log. The events are from `docker events`.

| Case | Policy | What happened | `docker inspect` | Events |
| --- | --- | --- | --- | --- |
| D1 | `no` | `crash` exits 3 after 2 s. | `exited`, `exit=3` | `die exitCode=3` |
| D2 | `on-failure` | `crash` exits 1 after 1 s, each time. | `restarting` (`Restarting = true`) between the runs. The waits grow; the last two were about 3 s and 6.5 s. `ExitCode` is 0 while the program runs. `RestartCount` is 8 at about 22 s. | `die exitCode=1` and `start` for each run; no `kill` |
| D11 | `always` | `crash` exits 1 after 1 s, each time. | The same as D2: `restarting` between the runs, `RestartCount` goes from 0 to 4 in 5 s. | `die exitCode=1` and `start` for each run; no `kill` |
| D3 | `on-failure:2` | `crash` exits 1 after 1 s, each time. | After 2 restarts: `exited`, `exit=1`, `RestartCount = 2`, equal to `MaximumRetryCount`. | `die`, `start`, `die`, `start`, `die`. No event says that Docker stopped its attempts. |
| D4 | `always` | A person: `docker stop`. | `exited`, `exit=0`. Not started again. | `kill signal=15`, `stop`, `die exitCode=0` |
| D12 | `unless-stopped` | A person: `docker stop`. | `exited`, `exit=0`. Not started again. | `kill signal=15`, `stop`, `die exitCode=0` |
| D5 | `always` | A person: `docker kill` (SIGKILL). | `exited`, `exit=137`. Not started again. | `kill signal=9`, `die exitCode=137` |
| D6 | `always` | A person: `docker kill --signal TERM`. `serve` exits 0. | `exited`, `exit=0`. Not started again. | `kill signal=15`, `die exitCode=0` |
| D13 | `always` | A person: `docker kill --signal HUP`. `plain` does not catch it. | `exited`, `exit=129`. Not started again. | `kill signal=1`, `die exitCode=129` |
| D7 | `always` | The probe (interval 2 s, 2 retries) fails from 6 s. | `running`. `health` goes `starting`, `healthy`, then `unhealthy` at about 8 s. Not restarted. | `health_status: healthy`, `health_status: unhealthy` |
| D8 | `always` | A person: `docker pause`. | `paused` | `pause` |
| D9 | `no` | `docker restart` (the restart of WDG-021). | `running`. `RestartCount` stays 0. | `kill signal=15`, `stop`, `die`, `start`, `restart` |
| D10 | `no` | After `docker stop`: `docker start`. | `running` | — |

Findings:

- **F-D1.** While Docker waits to start a container again, the status is `restarting` (D2, D11).
  This is the state to wait for (WDG-023). The waits grow with each attempt. Docker documents
  that the delay doubles from 100 ms; the readings agree with this.
- **F-D2.** `ExitCode` is 0 while a container runs, also after failures (D2, D11). Only
  `RestartCount` keeps the count of the restarts by Docker.
- **F-D3.** When Docker stops its attempts under `on-failure:N`, no event and no status says so.
  The sign is `exited` with `RestartCount` equal to `MaximumRetryCount` (D3). This is the case of
  WDG-024.
- **F-D4.** In each case measured, a stop through the Docker API stopped the restart policy, also
  `always` and `unless-stopped`: `docker stop` (D4, D12) and `docker kill` with SIGKILL, SIGTERM
  and SIGHUP (D5, D6, D13).
- **F-D5.** `docker inspect` alone cannot tell a stop by a person from a failure. `exited` with
  `exit=0` is the same after `docker stop` (D4) and after `docker kill --signal TERM` (D6), and a
  program that ends by itself with 0 gives it too. `exit=137` after `docker kill` (D5) is the code
  of any SIGKILL.
- **F-D6.** The events tell a stop through the API. Each stop through the API wrote a `kill`
  event before the `die` (D4, D5, D6, D9, D12, D13). Each failure wrote a `die` with no `kill`
  (D1, D2, D3, D11). A `stop` event came only from `docker stop` and `docker restart` (D4, D9,
  D12). Not measured: a SIGKILL from a process outside the Engine, which is expected to write a
  `die` only.
- **F-D7.** One sign comes from `inspect` alone. With the policy `always`, a crash gives
  `restarting` (D11), and a stop through the API gives `exited` (D4, D5, D6, D13). Thus `exited`
  under `always` means a stop through the API. `unless-stopped` gave `exited` after a stop (D12);
  its result after a crash is expected to be the same as `always`, but it is not measured. With
  the policies `no` and `on-failure`, this sign does not apply.
- **F-D8.** Docker does not restart an `unhealthy` container (D7).
- **F-D9.** A paused container is `paused` (D8). This is a stop by a person, and Docker shows it
  in the status.
- **F-D10.** `docker restart` does not increase `RestartCount` (D9).

## 5. Results: systemd

Cases S1 to S7 of the systemd log. Each unit has `RestartSec=2`, `StartLimitIntervalSec=30` and
`StartLimitBurst=3`. The journal lines are from `journalctl --user-unit`. `ExecMainCode` 1 is an
exit and 2 is a signal.

| Case | Restart | What happened | `systemctl show` | Journal |
| --- | --- | --- | --- | --- |
| S1 | `no` | `crash` exits 3 after 2 s. | `failed`/`failed`, `Result=exit-code`, `ExecMainCode=1`, `ExecMainStatus=3` | not read |
| S2 | `on-failure` | `crash` exits 1 after 1 s, each time. | Between the runs: `activating`/`auto-restart` for about 2 s (`RestartSec`). `NRestarts` goes 0, 1, 2, 3. Then `failed`/`failed`, `Result=exit-code`, and no more starts. | not read |
| S3 | `always` | A person: `systemctl stop`. | `inactive`/`dead`, `Result=success`, `NRestarts=0`. Not started again. | A job of type `stop`: "Stopping …" (`MESSAGE_ID=de5b426a…`), then "Stopped …" with `JOB_RESULT=done` (`MESSAGE_ID=9d1aaa27…`). |
| S4 | `always` | A person: `systemctl kill --signal=TERM`. `serve` exits 0. | `activating`/`auto-restart` for about 2 s, then `active`/`running`, `NRestarts=1`. | "Sent signal SIGTERM to main process … on client request." Then "Scheduled restart job, restart counter is at 1." (`MESSAGE_ID=5eb03494…`). |
| S5 | `always` | `serve` gets SIGKILL from a shell. | `Result=signal`, `ExecMainCode=2`, `ExecMainStatus=9`, `activating`/`auto-restart` for about 2 s, then `running`, `NRestarts=1`. | not read |
| S6 | `always` | A person: `systemctl kill --signal=TERM`. `plain` does not catch it. | `Result=success`, `ExecMainCode=2`, `ExecMainStatus=15`, `auto-restart`, then `running`, `NRestarts=1`. | "Sent signal SIGTERM … on client request.", then "Scheduled restart job". |
| S7 | `no` | `systemctl restart` (the restart of WDG-021). | `active`/`running`. `NRestarts` stays 0. | "Stopping …" (`JOB_TYPE=stop`), "Stopped …" with `JOB_TYPE=restart`, "Started …". |

Findings:

- **F-S1.** While systemd waits to start a unit again, the state is `ActiveState=activating` with
  `SubState=auto-restart` (S2, S4, S5, S6). This is the state to wait for (WDG-023), as
  WDG-023 says.
- **F-S2.** When the start limit stops the attempts, the unit is `failed`/`failed` with
  `Result=exit-code` and `NRestarts` at its last value (S2). `Result` does not say
  `start-limit-hit` in this case. A `failed` unit with a restart rule other than `no` is thus the
  sign that systemd stopped its attempts (WDG-024). The journal of S2 was not read.
- **F-S3.** systemd shows a stop by a person in two ways. `systemctl stop` gives
  `inactive`/`dead` with `Result=success`, and the journal has a job of type `stop` (S3).
  `systemctl kill` writes "on client request" to the journal (S4, S6). A SIGKILL from a shell
  gives `Result=signal` (S5); its journal was not read.
- **F-S4.** `systemctl kill` does not stop the restart rule: with `Restart=always`, systemd starts
  the unit again (S4, S6). Only `systemctl stop` keeps it stopped (S3).
- **F-S5.** systemd counts a SIGTERM exit as a success: `Result=success` with
  `ExecMainStatus=15` (S6).
- **F-S6.** `systemctl restart` does not increase `NRestarts` (S7), as `docker restart` does not
  increase `RestartCount` (F-D10).
- **F-S7.** The first run of the script failed: it wrote the unit files with a double suffix
  (`.service.service`), and systemd found no unit. The script is corrected; the log is of the
  second run. Both runs removed their units.

## 6. Not measured

| Question | Why | What is needed |
| --- | --- | --- |
| The Linux items of Section 8 | pop-os runs other work, and the session of version 4 did not connect to it. | Section 8. |
| Docker after a restart of Docker Desktop | To restart Docker Desktop stops the operator's other containers. | The Linux run of Section 8 replaces it. |
| A launchd system job (LaunchDaemon) | It needs root, and OD-WDG-10 (decided, R-162) keeps the jobs of the user only. A user can read a system job (F-L13); this record did not try to change one. | Only if OD-WDG-10 changes. |
| A stop of a launchd job by a person of a different user | It needs a second user on the Mac, which is a change of a setting of the Mac. | The security review (G8), if it needs the answer. |
| `log stream` as root | This record does not use `sudo`. | Only if the watchdog must stream the log of launchd (F-L15). |

## 7. Inputs for the owner (watchdog.md)

These are not requirements. They are inputs for the operator's decisions and for the next version
of [watchdog.md](../../proposals/watchdog.md).

1. **WDG-023:** The states to wait for are `spawn scheduled` for launchd (F-L1), `restarting`
   for Docker (F-D1), and `activating`/`auto-restart` for systemd (F-S1). WDG-023 names the states
   of systemd and Docker only; the state of launchd is not in its text. For launchd, the wait is at
   most 10 s, and only for a job that ran for less than 10 s (F-L8). The states `spawning` and
   `xpcproxy` are part of a start, not a stop (F-L8).
2. **WDG-025, launchd.** `launchctl print` does not show who stopped a job (F-L3), but the log of
   launchd does (F-L9), in both domains (F-L7):
   - A stop by a command of the user: the line `signal service: caller = …` (`launchctl kill`),
     `bootout initiated by: …` (`bootout`), or `sent by <process>` for a signal from a different
     process (`kill`, a shell). The chain of parent processes tells a command from a terminal from
     a command of a job (F-L14). It does not tell a person from a script that the person started.
   - A failure: the line `service has crashed N times in a row` (SIGSEGV, SIGABRT), or
     `exited due to exit(N)` with N not 0 (F-L11). A crash report is a second sign (F-L11).
   - Cannot tell: `exited due to exit(0)` with no `caller` line before it; a signal that the
     program sent to itself with no `crashed` line, as a runtime that sends SIGTERM again does
     (F-L10); and each exit older than the lines that the store keeps (F-L16).
   With KeepAlive true, launchd restarts the job in each of these cases (F-L4). A person keeps a
   job stopped with `bootout` or `disable` (F-L4), and `bootout` writes its caller (F-L9).
3. **WDG-040, Mac.** WDG-040 names the Linux system installation only. On a Mac, each process of
   the user can read and restart each job of the user, in the domains `gui` and `user` (F-L13). A
   second LaunchAgent of the same user thus has the same right as the first one, and a split into
   two parts gives no limit through launchd. This is an input for the security review (G8).
4. **G4, launchd.** To use the sign of F-L9, the daemon reads the store of the log (`log show`
   or its interface), because `log stream` gave no line of launchd to the user (F-L15), and it
   reads soon after an exit, because the store keeps the lines of launchd for some hours only
   (F-L16). The daemon's own `kickstart -k` writes no caller (F-L12): the log alone does not tell
   a restart by the daemon from a `kickstart -k` of a person, so only the daemon's own record of
   its restarts can tell them apart.
5. **WDG-025, Docker.** The events tell a stop through the API (F-D6). A watchdog needs to read the
   events while it runs to use this sign. After a restart of the agent, the sign of F-D7 is
   available for `always`, and is expected for `unless-stopped`; `docker events --since` is not
   measured.
6. **WDG-025, systemd.** systemd tells a person: the journal has the job of type `stop`, or "on
   client request" for `systemctl kill` (F-S3). Unlike Docker, the journal stays, so a watchdog
   can read it after a restart of the agent. Only `systemctl stop` keeps a unit with a restart
   rule stopped (F-S4).
7. **WDG-021, launchd.** `kickstart` without `-k` starts a job that is not running (F-L6).
   `kickstart -k` restarts a running job, but its result can look like a person's stop (F-L6).
   `kickstart -k` returns in 0.02 s on a job that ran for 10 s or more, and waits for the end of
   the throttle on a job that ran for less (F-L12). This wait is not a failure of the command.
8. **WDG-024:** For Docker, "the supervisor stopped its own attempts" is `exited` with
   `RestartCount` equal to `MaximumRetryCount` under `on-failure:N` (F-D3). For systemd, it is a
   `failed` unit with a restart rule other than `no` (F-S2). For launchd, the attempts did not
   stop in 150 s, one start each 10 s (F-L17); no state for it was found.
9. **WDG-029:** A restart by the watchdog through `docker restart` is not in `RestartCount`
   (F-D10), and one through `systemctl restart` is not in `NRestarts` (F-S6). A check that counts
   restarts from these counters does not count the watchdog's restarts. This record does not
   check how CHK-014 counts.
10. **WDG-007:** Docker reports `unhealthy` and does nothing more (F-D8). The probe kind "Docker
    health" does not conflict with the supervisor.
11. **WDG-018 and WDG-025, Docker.** `paused` is a stop by a person that the status shows (F-D9).

## 8. What the Linux half still needs

G1 stays In progress until a Linux machine gives these results. The session of version 4 did not
connect to pop-os, because pop-os runs other work. Each item needs one run on pop-os, or on a
different Linux machine with systemd and Docker Engine.

| Item | For | What to do | Needs |
| --- | --- | --- | --- |
| The right of the second unit (OD-WDG-2) | WDG-040 | The manual steps at the end of [g1/systemd.sh](g1/systemd.sh): a test system unit, a test user that is not root, and a polkit rule for the verb `restart` of that one unit. Record three results: `restart` with the rule, `stop` with the rule, and `restart` of a second unit with the rule. | Root on the machine, from the operator. |
| systemd system units | WDG-023, WDG-025 | Run [g1/systemd.sh](g1/systemd.sh) against the system manager (`systemctl` without `--user`) and compare with F-S1 to F-S6. | Root. |
| The sender of a signal in the journal | WDG-025 | For S5 (SIGKILL from a shell) and S2 (the start limit), read the journal. Record if the journal names the process that sent the signal, as the log of launchd does (F-L9). | The user manager is sufficient. |
| The journal of a system unit, read by the test user | WDG-025, WDG-040 | As the test user of the first item, run `journalctl -u <unit>` with and without the group `systemd-journal`. This shows if the second unit can read the signs of F-S3 without root. | Root, to make the test user. |
| Docker Engine on Linux | WDG-023, WDG-025 | Run [g1/docker.sh](g1/docker.sh). Add three cases: a SIGKILL to the process of a container from the host, `docker events --since` after the reader stops and starts again, and the restart of the Docker daemon with `always` and `unless-stopped` containers. | A machine where a restart of the Docker daemon stops no container of the operator, or the operator's approval. |

## 9. Cleanup

The scripts removed the launchd job, all `g1-*` containers, the image `g1-watch:local` and the
`g1-watch-*` units. The files in `/tmp` of the Linux machine were deleted through `anima ssh`.
`launchctl enable` in case L3 left one line `"ing.anima.g1.watch" => enabled` in the launchd
override list of user 501. It has no effect: no job has that label. No command to remove the line
was tried.

Version 4: the script [g1/launchd-signs.sh](g1/launchd-signs.sh) ran three times (Section 3.1).
Each run removed its two jobs from both domains at the end, also the first run, which this session
stopped after two cases. The script never ran `enable` or `disable`: the override list of user 501 had one line for
`ing.anima.g1` before and after each run. It removed the four crash reports of `g1fault` that its
faults wrote. After the runs, no job `ing.anima.g1.*` was in `gui/501` or `user/501`, no test
process ran, and no crash report of `g1fault` was left. The test program and the work folder
were in a temporary folder of the session, outside the repository. No job of the operator was
touched; the jobs `ing.anima.daemon`, `ing.anima.hub` and `ing.anima.link` of this Mac were only
seen in a list.
