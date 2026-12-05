# AX0: agent tools in a pane

| Item | Value |
| --- | --- |
| Task | AX0 of [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md), Section 10 |
| Version | 1.0 |
| Date | 2026-12-03 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Record. Most rows are not tested. It adds no requirement. |
| Machine | Stephens-MacBook-Pro.local (macOS 27.3, arm64). Linux rows: a Debian 13 container on this machine (arm64). |

## Result

Hermes Agent was not installed and was not run. The permission check of the coding agent
refused the delegated step that was to install and run it. The session did not do that step by a
different way. Thus each row about the behaviour of Hermes is **not tested**. The `sshd` rows were
measured.

The next measurement needs the approval of the operator to install and run Hermes Agent in a
throwaway container. A Tauri child web view also needs a build of the desktop application.

## Rows

"Vendor says" is a fact from the documents of the vendor, read 2026-12-03. It is not a measurement
and it does not change the result.

| Row | Tool | Result | Version | Vendor says, or reason |
| --- | --- | --- | --- | --- |
| Install command | Hermes Agent | not tested | — | A script from `hermes-agent.nousresearch.com/install.sh`, run by `bash`; PowerShell script on Windows. The vendor marks a PyPI install and Homebrew as unsupported. |
| Update command | Hermes Agent | not tested | — | `hermes update`. A Docker install gets a new image instead. |
| Start command, web kind | Hermes Agent | not tested | — | `hermes dashboard`, with `--port` (9119), `--host` and `--no-open`. |
| Loopback bind option | Hermes Agent | not tested | — | The default is `127.0.0.1`. `--host` changes it. |
| Stop command, web kind | Hermes Agent | not tested | — | Not found on the pages read. |
| Attach command, terminal kind | Hermes Agent | not tested | — | `hermes --tui`. It needs Node.js 20 or later and a terminal. |
| Sign-in of the dashboard | Hermes Agent | not tested | — | No sign-in on a loopback bind. A different bind needs a sign-in provider, or the start fails. |
| Different `Host` header | Hermes Agent | not tested | — | The vendor documents a guard against DNS rebinding. |
| Different `Origin` header | Hermes Agent | not tested | — | A WebSocket upgrade from a different local origin is refused. |
| WebSocket through a test relay | Hermes Agent | not tested | — | No server ran. |
| Frame refusal (`X-Frame-Options`, CSP) | Hermes Agent | not tested | — | Not found on the pages read. |
| Tauri child web view, web kind | Hermes Agent | not tested | — | No server ran and no desktop build ran. |
| Terminal pane, terminal kind | Hermes Agent | not tested | — | Not installed. |
| AXT-011 design 1: loopback listener, one-time token, then cookie | Hermes Agent | not tested | — | Not built. With the vendor guard, the listener must send a `Host` and an `Origin` that the dashboard accepts. |
| AXT-011 design 2: Tauri custom scheme with WebSocket | Hermes Agent | not tested | — | Not built. |
| `direct-tcpip` to loopback, `sshd` on macOS | `sshd` | works | OpenSSH 10.5p1 | See below. |
| `direct-tcpip` with `AllowTcpForwarding no`, macOS | `sshd` | refused | OpenSSH 10.5p1 | The client reports "stdio forwarding failed". |
| `direct-tcpip` to loopback, `sshd` on Linux | `sshd` | works | OpenSSH 10.0p2 Debian-7+deb13u4 | See below. |
| `direct-tcpip` to a closed port, Linux | `sshd` | refused | OpenSSH 10.0p2 | "stdio forwarding failed". |
| `direct-tcpip` on Windows `sshd` | `sshd` | not tested | — | No Windows machine was used. |
| Supported versions | Hermes Agent | not tested | — | The latest release is v0.23.6 (2026-12-01 in its text, 2026-12-02 on GitHub). |
| Licence | Hermes Agent | not tested | — | MIT. A person must read the licence file before AX13. |
| Name and logo rules | Hermes Agent | not tested | — | Not found on the pages read. |
| Herdr | Herdr | not tested | — | Withdrawn (R-389). |
| T3 Code server and web app | T3 Code | not tested | — | Withdrawn (R-389). |

## How `sshd` was measured

- Each server was a throwaway `sshd` with temporary keys and its own configuration, on
  `127.0.0.1`. The system service and Remote Login were not changed. Thus these rows do not prove
  what the default service of one installation does.
- The command was `ssh -W 127.0.0.1:<port>`, which opens one `direct-tcpip` channel. The target
  was the loopback address of the server, and the answer was the version line of an SSH server.
- On macOS, `/etc/ssh/sshd_config` has `#AllowTcpForwarding yes` (the default stays), and the one
  file in `sshd_config.d` does not set it. On Debian 13, `sshd -T` gives `allowtcpforwarding yes`
  and `permitopen any`.
- The hub today opens no `direct-tcpip` channel (Section 4 of the proposal). These rows measure
  the server only, not the path of AXT-009.

## Differences from the proposal

- AXT-020 names `hermes dashboard` on port 9119 and `hermes --tui`. The vendor documents agree.
- The proposal does not say that the install is a downloaded script. A recipe of bots.md must
  hold a program and a list of arguments (BOT-061). A piped script does not fit that form.
- AXT-007 needs a stop command. The vendor pages read give none for the dashboard.

## Sources

Read 2026-12-03: `github.com/NousResearch/hermes-agent` and its latest release; under
`hermes-agent.nousresearch.com/docs`: the pages installation, updating, platform support, web
dashboard, TUI and CLI commands. Some long pages were read in part or as a summary.
