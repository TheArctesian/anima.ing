# SC0: a prototype of the bridge for SSH programs

Version 0.6, 2026-12-31. Task SC0 of [cli-mcp-plan.md](../../plans/cli-mcp-plan.md) Section 19. This record adds no
requirement (PLN-010). It is not complete: the graphical programs of Claude Code and T3 Code are not run. The operator left them for later.

## 1. The test

A Linux laptop (OpenSSH 10.6) and an Intel Mac (macOS 15.8) of one hosted hub. The prototype is a script of about 120 lines
that does not merge. OpenSSH starts it as `ProxyCommand`. It answers SSH on its standard input and output, and it runs
`anima ssh DEVICE -- COMMAND` (RA-091) for each channel. The hub did not change. The SSH configuration was first in a separate
folder, then in `~/.ssh/config` of the laptop, which had none before.

| Function | How the prototype does it | Result |
| --- | --- | --- |
| A command, its exit status and standard error | One session with a command | Passed |
| Binary input, 300 kB | The same | Passed, the same bytes |
| SFTP, 1 MB in each direction | A command that starts the `sftp-server` of macOS | Passed, the same bytes, 21.6 s |
| A forward to a loopback port of the device | A command that starts `nc` | Passed |
| A forward to a different host | Refused in the bridge | Passed, refused |
| A forward from a port of the device to the laptop (`ssh -R`) | Refused in the bridge | Refused, as CMD-050 says |
| `ssh` with the short `PATH` of a desktop application | The full path of `anima` in the bridge | Passed |
| Five commands at the same time in one connection (`ControlMaster`) | Five sessions | Passed |
| A terminal with a command | An `anima ssh` terminal that types the command | A terminal opened. K4 has no command with a terminal |
| No question about a key or a password | Its own host key and file of known hosts | Passed |

## 2. The time

| Measurement | Time |
| --- | --- |
| `anima ssh DEVICE -- true`, with no bridge | 4.0 s |
| The same through the bridge | 4.1 s |
| One line to a session that is open, and its answer (median of 10, three runs) | 0.52 s |
| Five commands at the same time, each with a wait of 1 s | 5.0 to 5.4 s each |
| A ping between the two computers on their own network | 3 ms |

The bridge itself is not the cost. Each command opens a new session, and that needs many trips through the hub. The two
computers were on the same home network, but all bytes went through the hub in a different part of the world. The laptop
reached the hub through a relay. `ControlMaster` does not help, because each channel is a new session of the hub.

## 3. The programs

The Mac is in a region where, of the coding tools of the operator, only Grok works (operator, 2026-12-31). Codex was removed
from it. A second device, a PC with Pop!_OS 24.04, takes the tests of Codex and Claude Code. On it, SFTP passed (200 kB in each
direction, the same bytes, 9.4 s).

| Program | Result |
| --- | --- |
| Herdr 0.9.5 | Passed. `herdr --remote <name>` found the name, recognised the Mac, installed its server and opened its window. A command typed in it ran on the Mac, and its result came back in 0.46 s. The first connection needed 87 s, of which 35 s sent the server. The next one needed 25 s, for 7 commands one after the other. It gives its own `-F` file that includes the configuration of the person, and it uses `ControlMaster` and `/bin/sh -s` |
| Codex 0.180.0 | The part on the device passed. `codex app-server` started on the Mac through `ssh` and answered in 4.2 s, then in 0.6 s for each request. On the PC, which had Codex 0.117.0 and a sign-in, the server answered in 2.0 s, but a task ended with an error of the vendor: the model of its configuration is not available. With 0.180.0 and the same configuration, a task ran a command on the PC and gave the correct answer in 10 s. It needed `codex-code-mode-host` in the folder of `codex`: without that file the model answered, but no command ran. `codex app-server proxy`, which the graphical program uses, reached a server of Codex that ran on the PC, in 2.1 s. The graphical program connected to the PC through the bridge (approximately 10 s, with a new connection for each step). It runs `codex app-server proxy` on the device, waits for a `ProxyCommand` that needs the `PATH` of the shell, and turns off `ControlMaster` for a new connection. For its desktop tools it also opens a forward with `-R`, which the bridge refuses. It connected without it, and a task that the operator gave ran a command on the PC and gave the correct answer in 4 s (operator, 2026-12-31). The program also showed the projects and the threads that were on the PC. It does not list a name of the SSH configuration in its menu: a person adds or turns on each one in Settings, Connections. The vendor documents a link that adds one, `codex://settings/connections/ssh/add?name=<name>`. The link opened with no error, but the person also used the settings, so its effect alone is not proved |
| Claude Code | `claude` 2.1.346 started on the PC through `ssh`, but its sign-in had ended, so no task ran. The desktop application showed each name of `~/.ssh/config` in its menu, with no entry in `sshConfigs`. No session was opened. The code of its desktop application reads `ProxyCommand` and has two ways to connect: the `ssh` of the computer and its own SSH library |
| T3 Code | Not run. Its source (`packages/ssh`, read on 2026-12-31) reads `~/.ssh/config` with `Include`, runs the `ssh` of the computer, sends its script to `sh -s`, and connects to a server on a loopback port of the device. The bridge carries each of these |

## 4. What the build must do

1. Keep one session open for each connection of a program, with many channels. A command then costs approximately one trip
   (0.5 s here), not eight. This is an estimate from the second table.
2. Use the direct path between two devices (DRS-012). On one home network, a trip is then some milliseconds.
3. Carry a command with a terminal, which K4 does not have.
4. Write nothing of its own to standard error for a command that ends with a status. `anima ssh` writes a line, and Herdr
   showed it to the person.
5. Accept a command of more than 4096 bytes, or refuse it with a clear line. The longest here had 922 bytes.
6. Expect that a device connects correctly and a tool still does not work there: the region, an old version or a sign-in that
   ended. `anima ssh-config check` can say which of these it is.
7. End with a clear line when the keyring of the computer is locked. Here `anima` waited for the keyring with no message and
   no limit, and each `ssh` waited with it. CMD-051 says that the bridge must never wait for input.
8. Install a tool as the complete package of its vendor (CMD-059). The single file `codex` of the release starts and signs in,
   but it cannot run a command.
9. Find a start file of the shell that reads the input. On the PC, `~/.bashrc` started a second shell with no condition. The
   graphical program of Codex uses an interactive login shell, so that second shell took its data, and the program showed only
   "SSH connection failed" after 30 s. SSH without Anima fails in the same way. A test on the terminal (`[ -t 0 ]`) in that file
   corrected it. `anima ssh-config check` can find it: open an interactive login shell, keep the input open, and wait for a
   line.
10. For Claude Code, look again at CMD-053: an entry of the SSH configuration is sufficient to show the device. For Codex,
   give the link of the vendor for each device.
