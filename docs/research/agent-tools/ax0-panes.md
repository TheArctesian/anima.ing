# AX0: agent tools in a pane

| Item | Value |
| --- | --- |
| Task | AX0 of [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md), Section 10 |
| Version | 1.1 |
| Date | 2026-12-03; Hermes Agent rows 2026-12-04 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Record. It adds no requirement. Version 1.1 adds the run of Hermes Agent that R-NEW-hermesrun approved. |
| Machine | Stephens-MacBook-Pro.local (macOS 27.3, arm64). Linux rows: a Debian 13 container on this machine (arm64). Hermes Agent rows: a throwaway Ubuntu 22.04.5 container (`linux/amd64`, emulated on this machine), deleted after the run. |

## Result

Version 1.0 (2026-12-03): Hermes Agent was not installed and was not run. The permission check
of the coding agent refused the delegated step that was to install and run it. The `sshd` rows
were measured.

Version 1.1 (2026-12-04): the operator approved the run (R-NEW-hermesrun). Hermes Agent v0.23.6
was installed with the script of the vendor in a throwaway Linux container, with no model key, no
account and no sign-in. The install, the update check, the start, the loopback bind, the stop, the
`Host` and `Origin` guards, a WebSocket through a test relay, the frame headers and the terminal
kind were measured. The container was deleted after the run. The Tauri child web view, the
terminal pane and the two designs of AXT-011 need a build of the desktop application or of the
listener. They stay not tested.

## Rows

"Vendor says" is a fact from the documents of the vendor, read 2026-12-03. It is not a measurement
and it does not change the result.

| Row | Tool | Result | Version | Vendor says, or reason |
| --- | --- | --- | --- | --- |
| Install command | Hermes Agent | works | v0.23.6 | The script was downloaded to a file and run as `bash install.sh --non-interactive --skip-browser --skip-computer-use`: exit 0 after 4 min 41 s (emulated). It clones the git repository of the vendor and downloads uv, Python 3.14.9, Node.js 26.12.1 and ripgrep into `~/.hermes/tools`. It adds `~/.local/bin` to `PATH` in `.bashrc` and `.profile`. As a user that is not root, it can ask for `sudo` (for `libatomic`). It has `--manifest`, `--stage`, `--commit` and `--channel`. Vendor says: PowerShell script on Windows; PyPI and Homebrew are not supported. |
| Update command | Hermes Agent | works (check only) | v0.23.6 | `hermes update --check` gave "Up to date with the latest release (stable v0.23.6 (a6d60eda2aa6))". No update was run. `hermes update --plan` only shows the plan. Vendor says: a Docker install gets a new image instead. |
| Start command, web kind | Hermes Agent | works | v0.23.6 | `hermes dashboard --port 9119 --host 127.0.0.1 --no-open` wrote `HERMES_DASHBOARD_READY port=9119`. It needed no model key and no account. |
| Loopback bind option | Hermes Agent | works | v0.23.6 | Only `127.0.0.1:9119` listened (`/proc/net/tcp`). The default of `--host` is `127.0.0.1`. |
| Stop command, web kind | Hermes Agent | works | v0.23.6 | `hermes dashboard --stop` stopped the process in 4.7 s, and the port did not answer after it. It stops each Hermes web server of the machine, not one instance. `hermes dashboard --status` lists them. |
| Attach command, terminal kind | Hermes Agent | works | v0.23.6 | `hermes --tui` started in a pseudo-terminal (`script`, 100 by 30, `xterm-256color`) with the Node.js 26.12.1 of `~/.hermes/tools`. The first start asks one question: share metrics with Nous. The run chose "No thanks". Then the screen said "ready", with 18 tools, 39 skills and a default model. No prompt was sent. Vendor says: it needs Node.js 20 or later. |
| Sign-in of the dashboard | Hermes Agent | works (no sign-in on loopback) | v0.23.6 | The page sets `__HERMES_AUTH_REQUIRED__=false` and puts a session token of this run in the HTML of `/`. `/api/config` and `/api/sessions` answer 401 without that token (`X-Hermes-Session-Token`) and 200 with it. `/api/status` needs no token. The help says that a bind that is not loopback always needs a password or OAuth, and that `--insecure` does nothing. |
| Different `Host` header | Hermes Agent | refused | v0.23.6 | `Host: evil.example` gave 400, "Invalid Host header. Dashboard requests must use the bound hostname or the configured public hostname." The address of the container as `Host` gave 400. `localhost:9119` and `127.0.0.1` with a different port gave 200: the guard does not compare the port. |
| Different `Origin` header | Hermes Agent | refused (web origins) | v0.23.6 | WebSocket `/api/ws` with the token: no `Origin`, 101; the same origin, 101; `http://127.0.0.1:5555`, 403; `http://evil.example`, 403; `tauri://localhost`, 101; `null`, 101. The code trusts each `Origin` whose scheme is not `http` or `https`. The HTTP API sends no `Access-Control-Allow-Origin` for any origin. |
| WebSocket through a test relay | Hermes Agent | works, with a loopback `Host` | v0.23.6 | `socat` on `127.0.0.1:18119` to `127.0.0.1:9119`: 101 with the `Host` and `Origin` of the relay; 101 with both changed to `127.0.0.1:9119`; 403 with the `Origin` of a different local page (`http://localhost:1420`). A relay on `0.0.0.0` reached by the address of the container: 403; 101 when the relay sends `Host` and `Origin` of `127.0.0.1:9119`. `GET /` through the loopback relay: 200. |
| Frame refusal (`X-Frame-Options`, CSP) | Hermes Agent | works (no refusal) | v0.23.6 | `/` and the scripts under `/assets/` sent no `X-Frame-Options` and no `Content-Security-Policy`. The page loads fonts from `fonts.googleapis.com`; with no network it uses the system font. The code sets `frame-ancestors 'none'` only on other pages (the Webapp of the gateway, the HTML export of a session). |
| Tauri child web view, web kind | Hermes Agent | not tested | — | No desktop build ran. The dashboard ran, and the rows above give what a web view gets. |
| Terminal pane, terminal kind | Hermes Agent | not tested | — | No desktop build ran. `hermes --tui` works in a pseudo-terminal (row above). |
| AXT-011 design 1: loopback listener, one-time token, then cookie | Hermes Agent | not tested | — | Not built. The rows above show what the listener must do: send a loopback `Host` (any port), send an `Origin` that is the same as that `Host`, and keep the session token of the dashboard, which is in the HTML of `/`. |
| AXT-011 design 2: Tauri custom scheme with WebSocket | Hermes Agent | not tested | — | Not built. The WebSocket guard accepts `Origin: tauri://localhost` (101). The HTTP API sends no CORS header, so a page on a different origin cannot read its answers. |
| `direct-tcpip` to loopback, `sshd` on macOS | `sshd` | works | OpenSSH 10.5p1 | See below. |
| `direct-tcpip` with `AllowTcpForwarding no`, macOS | `sshd` | refused | OpenSSH 10.5p1 | The client reports "stdio forwarding failed". |
| `direct-tcpip` to loopback, `sshd` on Linux | `sshd` | works | OpenSSH 10.0p2 Debian-7+deb13u4 | See below. |
| `direct-tcpip` to a closed port, Linux | `sshd` | refused | OpenSSH 10.0p2 | "stdio forwarding failed". |
| `direct-tcpip` on Windows `sshd` | `sshd` | not tested | — | No Windows machine was used. |
| Supported versions | Hermes Agent | works | v0.23.6 | `hermes --version`: "Hermes Agent v0.23.6 (2026.9.24) · stable", git checkout `a6d60eda2aa6`. The default channel is the latest stable release; `--commit` pins one commit. |
| Licence | Hermes Agent | not tested | v0.23.6 | The `LICENSE` file of the checkout is the MIT licence, "Copyright (c) 2025 Nous Research". A person must still read it before AX13. |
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

## How Hermes Agent was measured

- The container was `ubuntu:22.04` (`linux/amd64`, emulated on the arm64 Mac), with no folder of
  the host mounted. It got `curl`, `git`, `socat` and `python3` from the Ubuntu packages. The run
  set no model key, made no account and signed in nowhere. The run deleted the container at the
  end. The image `ubuntu:22.04` was on the machine before the run and stays.
- The script was downloaded to a file in the container (69,661 bytes, SHA-256
  `8d965a522cc93defb2690c3928591fb0a2a8b85e8ed727efe385cf868a89068a`), read, and then run. The
  times are of an emulated `amd64` machine and are not a measure of a real one.
- The `Host`, `Origin` and WebSocket rows used `curl` with an upgrade request (`Upgrade:
  websocket`) and the session token of the run in `?token=`. 101 means that the server took the
  upgrade; 403 means that it refused it. The relay was `socat`, which changes no header: a changed
  `Host` or `Origin` was sent by `curl`. This record does not write the session token.

## Differences from the proposal

- AXT-020 names `hermes dashboard` on port 9119 and `hermes --tui`. Both work (version 1.1).
- The proposal does not say that the install is a downloaded script. A recipe of bots.md must
  hold a program and a list of arguments (BOT-061). The run shows that the script can be a file
  and run as `bash install.sh --non-interactive --skip-browser --skip-computer-use`, which is a
  program and a list of arguments. But the file must be downloaded first, and the script then
  downloads more (the git repository, uv, Python, Node.js and ripgrep). The run does not decide
  if that fits BOT-061.
- AXT-007 needs a stop command. Version 1.0 found none in the vendor pages. The run found
  `hermes dashboard --stop`, which works. It stops each Hermes web server of the machine, not one
  instance.
- AXT-011 must keep a loopback `Host`: the dashboard refuses a different host name with 400 on
  HTTP and 403 on a WebSocket. A relay that a client reaches by a different name must change the
  `Host` and the `Origin` to the loopback address of the dashboard.
- The session token of the dashboard is in the HTML of `/` for each request with a loopback
  `Host`. Thus a person or a program that reaches the forwarded port gets the token. The
  `Origin` check of the WebSocket refuses a page on a different web origin.
- The first start of `hermes --tui` asks if the person shares metrics with the vendor. A pane
  that starts the terminal kind shows that question to the operator.

## Sources

Run 2026-12-04: Hermes Agent v0.23.6 (`a6d60eda2aa6`), its `install.sh`, its help texts, and the
files `hermes_cli/web_server_boundary.py`, `hermes_cli/web_routers/chat_ws.py` and `LICENSE` of the
checkout.

Read 2026-12-03: `github.com/NousResearch/hermes-agent` and its latest release; under
`hermes-agent.nousresearch.com/docs`: the pages installation, updating, platform support, web
dashboard, TUI and CLI commands. Some long pages were read in part or as a summary.
