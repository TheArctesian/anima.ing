# SC0: a prototype of the bridge for SSH programs

Version 0.1, 2026-12-31. Task SC0 of [cli-mcp-plan.md](../../plans/cli-mcp-plan.md) Section 19. This record adds no
requirement (PLN-010). It is not complete: no graphical program is tested, and no tool ran on the device after its installation.

## 1. The test

A Linux laptop (OpenSSH 10.6) and an Intel Mac (macOS 15.8) of one hosted hub. The prototype is a script of about 120 lines
that does not merge. OpenSSH starts it as `ProxyCommand`. It answers SSH on its standard input and output, and it runs
`anima ssh DEVICE -- COMMAND` (RA-091) for each channel. The hub did not change. The SSH configuration was in a separate folder.

| Function | How the prototype does it | Result |
| --- | --- | --- |
| A command, its exit status and standard error | One session with a command | Passed |
| Binary input, 300 kB | The same | Passed, the same bytes |
| SFTP, 1 MB in each direction | A command that starts the `sftp-server` of macOS | Passed, the same bytes, 21.6 s |
| A forward to a loopback port of the device | A command that starts `nc` | Passed |
| A forward to a different host | Refused in the bridge | Passed, refused |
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

| Program | Result |
| --- | --- |
| Herdr 0.9.5 | Tested to its installation. `herdr --remote <name>` found the name, recognised the Mac and asked to install its server. The answer was no. It ran 6 commands one after the other: 25 s. It gives its own `-F` file that includes the configuration of the person, and it uses `ControlMaster` and `/bin/sh -s` |
| T3 Code | Not run. Its source (`packages/ssh`, read on 2026-12-31) reads `~/.ssh/config` with `Include`, runs the `ssh` of the computer, sends its script to `sh -s`, and connects to a server on a loopback port of the device. The bridge carries each of these |
| Codex, Claude Code | Not run. Both need their graphical program, an entry in the real SSH configuration of the person, and an installation and a sign-in on the device |

## 4. What the build must do

1. Keep one session open for each connection of a program, with many channels. A command then costs approximately one trip
   (0.5 s here), not eight. This is an estimate from the second table.
2. Use the direct path between two devices (DRS-012). On one home network, a trip is then some milliseconds.
3. Carry a command with a terminal, which K4 does not have.
4. Write nothing of its own to standard error for a command that ends with a status. `anima ssh` writes a line, and Herdr
   showed it to the person.
5. Accept a command of more than 4096 bytes, or refuse it with a clear line. The longest here had 922 bytes.
