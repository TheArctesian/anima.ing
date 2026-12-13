# Need Human Testing

| Item | Value |
| --- | --- |
| Document | The list of checks that only a person can do |
| Date | 2026-11-16 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Kind | Record. It adds no requirement (PLN-010). |

This document lists each function that is built and that the gates cannot prove. A person must
do each check on a real computer, a real account or a real network. `AGENTS.md`, section
"Human testing", gives the rules for agents.

## How to use this list

- Each entry has an identifier `HT-nnn`. Do not use an identifier again.
- The operator does the steps and writes the result in the entry: the state, the date and one
  line about what occurred.
- The states are Open, Passed, Failed, Deferred and Closed. Only the operator, or an agent that the operator told
  the result, can set Passed or Failed.
- Closed means that the operator closed the check with no run. It is not Passed (PLN-009). The entry says who closed
  it and when, and it has no row in the table "Open".
- Deferred means that the check is put aside because it cannot run now (PLN-014, R-169). Only a
  ruling of the operator sets it. The entry gives the reason and the ruling. It is not deleted, and
  a ruling or the operator sets it to Open again.
- A Failed entry stays in the list until a correction is built. Then its state goes back to Open.
- Move a Passed entry to "Passed" at the end of this document. Do not delete it.
- The operator approved a sorting of the open checks for the hosted hub on 2026-11-18 (R-169). [sort-2026-11-18.md](research/human-checks/sort-2026-11-18.md) gives the reason for each check, and one order of eight groups for the operator. Fifteen checks are Deferred (section "Deferred"). Twenty checks have steps for the hosted hub: each says "On the hosted hub (R-169)".
- The table "Open" has one row for each entry `HT-nnn` that is Open or Failed. A Deferred entry is in the section "Deferred". A Passed entry is in the section "Passed".
- The state line of an entry (`State:`, `Status:` or `Result:`) gives its state. An entry with no state line has the state of its row in the table "Open". An entry with neither is Open. The section that holds an entry does not change its state, because a merge can put a new entry at the end of this document. An entry that says only "Same check as HT-nnn" has no state: HT-nnn holds the steps and the result. `bun run quality:register` writes the open checks into [operator-queue.md](operator-queue.md) with these rules.

## Open

| Entry | Subject | Needs | State |
| --- | --- | --- | --- |
| HT-429 | Hosting navigation and Applications (H129) | Anima Nightly with H129 and a disposable Hub | Open |
| HT-377 | The job `macos` of the workflow `gates` in a throwaway VM of a Mac of the operator, and back on `macos-15` when the switch is off (B8y) | A Mac with Apple silicon and about 150 GB of free disk, `tart` and `gh` with an admin login of the repository, a checkout of the branch `t3/macos-ephemeral-gate-runner` | Open |
| HT-382 | A real certificate for a route through the challenge DNS-01 at Cloudflare, first from the staging directory of Let's Encrypt and then from production (HOST-038, task H22) | A hub of the branch `hosted/h22-dns01-cloudflare` with a public address, a domain whose DNS is at Cloudflare, a Cloudflare API token with `Zone.DNS` edit on that one zone, a proven route (HT-310 step 3) | Open |
| HT-392 | An install that runs is a row of its machine group: Waiting, Pulling, Starting or Failed with its log (HSE-025, task H58) | A hub, a machine with Docker and the daemon, and the desktop or web client of a build with task H58 | Open |
| HT-367 | The handle of each account profile on the By account card, in `anima agents usage` and in the MCP tool, on a second computer too, and the use of tokens of the threads of a profile folder counted once (AU-17, AU-18) | Two computers with the daemon, the runner of threads and the desktop application of the branch `agents/au-17-18-profile-handles`, a hub of that branch, Claude Code with a second account in a profile (HT-365 steps 1 and 2) | Open |
| HT-365 | Account profiles of Claude Code and Codex on one computer: a second sign-in in its own folder, the Start choice, and one account for each profile (AU-16) | A computer with the daemon, the runner of threads and the desktop application of the branch `agents/au-16-account-profiles`, Claude Code and Codex installed, two Claude accounts | Open |
| HT-362 | The Claude Code accounts of real computers in "By account" of Agent usage, keyed by their address and organization (AU-15) | Two or more computers with the daemon and the runner of threads of the branch `agents/au-15-account-keys`, Claude Code signed in on each, at least two different Claude accounts, one account on two computers | Open |
| HT-364 | The recipes of Claude Code and Codex on a real Mac and a real Linux computer: the final addresses, the scripts as the own user, the probes and the not-verified commands (BI2a, BI2b, BOT-059, BOT-062, BOT-063) | A Mac and a Linux computer, each with no Claude Code and no Codex installed, a terminal, a network | Open |
| HT-366 | A run and a bot placed on the hub of a one-click install start on the node of the same computer, and the run cannot read the hub root, on a Mac and on Linux (TH220, R-782) | A Mac and a Linux computer, each with the one-click hub and the daemon of the branch `runner/th220-one-click` enrolled to it, Claude Code and Codex installed and signed in on the computer, a project with a folder on it | Open |
| HT-375 | Import the bots of each other app from real files and real repositories, and export an Anima bot, with no secret in the answer, the log or the audit (TH222, THR-292) | A hub and `anima` of the branch `bots/th222-import`, a GitHub App of the hub that reads a repository you own, and real definitions of Claude Code, Codex, Grok, Copilot and OpenCode agents, a workflow of claude-code-action or codex-action, a Hermes profile, an OpenClaw workspace and an Orca bot package | Open |
| HT-361 | The accounts of Codex on several real computers in "By account" of Agent usage, with no thread started (DEF-019) | Two or more computers with the daemon and the runner of threads of the branch `fix/def-019-usage-accounts`, each with Codex signed in, at least two different Codex accounts | Open |
| HT-360 | The Agent usage dialog: its size, its tabs, its tips and its focus, in the desktop application (AU-14) | The desktop application of this branch, signed in to a hub with at least two devices that report use | Open |
| HT-331 | Anima OS with PC firmware only: the GPUs, the wired, Wi-Fi and Bluetooth adapters, the microcode and the fonts on real PCs (OS3-R13) | An ISO and an installed system of the branch `os/image-size-boot`; PCs with an Intel, an AMD and an NVIDIA GPU; Intel, Realtek, MediaTek, Broadcom and Qualcomm Atheros adapters | Open |
| HT-329 | Anima OS boot waits: the 1 s boot menu, the installer start, the boot without a network, the shared console after an Xvnc restart and a power-off with the physical viewer (OS3-R14) | An installed system and an ISO of the branch `os/image-size-boot` on a real PC, a network cable that you can pull | Open |
| HT-333 | Anima OS password lockout and the confined services: five wrong passwords over SSH and xrdp lock only those, not the console; the link, previews, hosting and the Podman migration under the new confinement (OS3-R14) | An installed system of the branch `os/image-size-boot` enrolled to a test hub, a second computer, the setup of HT-371 | Open |
| HT-320 | The desktop application on macOS stays on the network with a hub that Anima.ing hosts: no "Not on the network" while the network is up (NET-004) | A Mac, a desktop application of the branch `fix/hub-keepalive-query-retry` signed in to a hosted hub, and that hub of the same branch | Open |
| HT-336 | In a live Code workspace on Anima OS, the agent cannot take the owner socket of the runner, and Stop still works (OS3-R16) | An Anima OS node with a build of the branch `os/execution-hardening`, a managed Code workspace and an agent thread | Open |
| HT-323 | The nightly and the stable desktop app each keep their own device link, a start of one does not restart the link of the other, and the daemon moves to the nightly with no step of the person (task B8w) | A Mac with the stable app and a nightly that holds B8w, both signed in to the hosted hub | Open |
| HT-312 | The jobs program of a Linux machine in its system unit: the network rule, a real runner job, a stop and a kill (W4) | A Linux computer with podman, slirp4netns and uidmap, an enrolled daemon of the branch `daemon/w4-linux-jobs`, a test hub, a test repository with a self-hosted runner workflow | Open |
| HT-308 | The Hosting page of one machine: its tiles of the last hour, its applications, models, volumes and routes, Install here and Pull a model here (task H51, HSE-018) | A hub and a desktop application of the branch `hosted/h51-machine-page`, one machine with SSH on and metrics for an hour, a route to one of its applications, and a machine that takes model work | Open |
| HT-306 | The install of a catalogue entry on a real machine (H60, R-692) | Desktop application or the Anima app in a browser, test hub, a Linux machine with Docker and the applications program | Open |
| HT-260 | The Linux AppImage carries the programs of Manage applications and puts them beside the daemon (H33) | A Linux computer, a trial bundle of the branch `hosted/h33-bundle-applications` (`trial-bundle.sh`) and a test hub | Open |
| HT-380 | The macOS bundle carries the programs of Manage applications, signed and notarized, and puts them beside the daemon (H33 Mac part) | A Mac, a signed trial bundle or a release candidate of the branch `hosted/h32-h33-mac` | Open |
| HT-243 | Stripe in live mode for the hosted plans (OFR-050, OFR-051, OFR-053 to OFR-055, OFR-058) | The Stripe account of the company, the tax registrations that the accountant names, a real card | Open |
| HT-240 | Automated email of the account site through Scaleway (OFR-042, OFR-056, OFR-092) | The Scaleway account, the DNS of `anima.ing`, the Proton mailbox, the production settings of the account site | Open |
| HT-238 | The DMCA agent in the directory of the US Copyright Office (OFR-078) | The account of the company at the Copyright Office | Open |
| HT-239 | The legal pages after the agent review (OFR-067 to OFR-069) | The drafts of the pages, the review agent of the operator, the EU and UK representatives | Open |
| HT-241 | The move to Solo with consent and the first charge (OFR-052) | A local run of the account site, the Stripe sandbox, a test pool service | Open |
| HT-236 | The cancel of Solo and its refund (OFR-054) | The setup of HT-241 | Open |
| HT-244 | The warnings of a failed payment (OFR-056) | The setup of HT-241, a Stripe test clock, HT-240 passed | Open |
| HT-237 | The delete of day 30 after a failed payment (OFR-056) | The setup of HT-244, a test hub that may be lost | Open |
| HT-245 | The close, reopen and delete of the hubs of an account on the pool server (private pool plan AC-OF21, ACL-062) | A deploy of the pool service with the account close, a test account with two test hubs, one device joined to one of them, and the operator on `pool-hil-1` | Open |
| HT-251 | The command lines of a paid hub on a real Incus remote (private pool plan AC-OF23, AC-OF24, ACL-060) | The paid server, the WireGuard link (AC-OF22) and the remote added on `pool-hil-1` by the operator | Open |
| HT-255 | Hosting > Machines shows the meters, the numbers of applications, models and volumes, and the age of the last reading of each machine (task H50, HSE-017) | A hub and a desktop application of the branch `hosted/h50-machine-load`, one machine with SSH on and metrics, and one that is offline | Open |
| HT-310 | The hub serves the socket of the route proxy and the proxy serves a private route on a real hub (task H21) | A hub on Linux of the branch `hosted/routes-proxy-wiring` in Docker, a machine of the link with a web application, a DNS name you control | Open |
| HT-234 | A hub that moves to a new relay by itself (HM-T46, HMD-079 to HMD-081) | Two relays with public DNS names, a hub computer and two devices on other networks | Open |
| HT-285 | The relay that a real link uses, in the command and in the client (HM-T48 to HM-T51, HMD-083, HMD-087) | A hub with the link and one device; for step 3 the setup of HT-234 | Open |
| HT-256 | A device that missed a move takes the new address of its hub (HM-T52, HMD-082) | The setup of HT-234 with one device that is off during the move | Open |
| HT-265 | The relay of Anima.ing admits only known keys (HM-T64) | The two relay nodes and the relay controller on the pool server, a paid test hub, two devices, and the operator | Open |
| HT-266 | The relay counts the bytes of each hub (HM-T66) | HT-265 passed, two paid test hubs, a device on a network that blocks UDP | Open |
| HT-267 | The relay slows a hub above its allowance (HM-T67) | HT-266 passed, the decided rate, and a test setting with a small allowance | Open |
| HT-232 | Switch between desktop release channels (B8p) | Published installers with B8p, macOS and x86-64 Linux, test hub | Open |
| HT-233 | A relay of two nodes on two servers (HM-T45, HMD-077, HMD-078) | Two servers with public DNS names, a hub computer and a device on another network | Open |
| HT-231 | MCP startup with a reduced Linux environment and connection health (MI7) | Installed CLI and desktop of this branch, disposable desktop and headless accounts, coding agents | Open |
| HT-228 | Settings navigation and editable local/shared settings file (SET-NAV, SET-FILE) | Desktop build, test account and disposable hub | Open |
| HT-229 | Bundled WayVNC on the existing Hyprland session (LVS-W3) | Installed Linux AppImage, enrolled test device, second client and physical monitors | Open |
| HT-378 | The last picture of a remote desktop under the end panel (SES-END, RA-088) | The desktop application of this branch on Linux and macOS, a VNC or RDP device | Open |
| HT-381 | Screen sharing from the command line, with no desktop application (LVS-W4) | A Linux computer on Hyprland with the link and an enrolled daemon of this branch, a second enrolled device | Open |
| HT-230 | Manage applications on and off on a Linux machine with the system Docker engine, from the terminal and from the desktop application (H32, Section 4.2 of the stage 2 proposal) | A Linux computer with the Docker engine and its Compose plug-in, the daemon enrolled as a user unit, a build of the branch `hosted/h32-applications-install` with task H33 (`dev` after both merges), and the administrator password | Open |
| HT-379 | Manage applications on and off on a Mac with Docker Desktop, from the terminal and from the desktop application (H32 Mac part, R-799) | A Mac with Docker Desktop running for the person, an administrator password, the daemon of the branch `hosted/h32-h33-mac` enrolled at a test hub, and a signed bundle of that branch for steps 9 to 11 | Open |
| HT-226 | Brand marks in their real colours (Phase J of ui-site-language-plan.md, UI-014) | The desktop application from a build of `ui/brand-colour` or of `dev` after its merge, signed in to a hub with devices and Hosting rows | Open |
| HT-223 | Hosted sign-in when the system browser does not open (HMD-023, HMD-032) | Bazzite, the Linux AppImage and a disposable Anima.ing account | Open |
| HT-202 | Old desktop files are removed after a Builds publish (R9, BLD-086) | A Builds hub with signing set up and a disposable R2 bucket | Open |
| HT-199 | Hosting overview and its actions (H52, HSE-019) | Desktop application, test hub, a Docker device and a route | Open |
| HT-194 | The scroll wheel of the trackpad and the motion of the connection steps on an iPhone (M4-2, RA-050, 5.7.3) | The iPhone app from a build of `dev` with this change; a Mac with a long page in a browser | Open |
| HT-193 | The iPhone app is back on the network a few seconds after it comes back from the background (M3-1, MOB-036, NET-004) | The iPhone app from a build of `dev` with this change, signed in to the hosted hub | Open |
| HT-191 | Installed mobile tool reporting (TH135) | Implementation review before enabling real probes; a disposable enrolled Mac and test hub | Open |
| HT-190 | Session list updates from native file events (TH7, THR-058) | macOS and Linux desktop builds with this branch; a test OS account | Open |
| HT-187 | Code exposes only local Anima-started sessions (TC2L) | Signed desktop trial and nonlocal client | Open |
| HT-205 | Clone a Code project from Git URL (TH60B, TC9) | Matching desktop, daemon and CLI on macOS or Linux, and a disposable anonymous HTTPS Git repository | Open |
| HT-187 | Desktop Code exposes only local Anima-started sessions (TC2L) | Signed desktop trial and ordinary browser | Open |
| HT-192 | Migrate Podman data to Docker Hosting | Disposable AnimaOS VM, a previous generation, synthetic rootful and rootless workloads | Open |
| HT-391 | Bring a managed Compose application back to its earlier images (H19, HOST-032, HOST-033) | Disposable installed AnimaOS VM with managed Hosting, an enrolled daemon, a login of the `anima` command and two pinned versions of a test image | Open |
| HT-371 | Migrate Podman data to Docker Hosting | Disposable AnimaOS VM, a previous generation, synthetic rootful and rootless workloads | Open |
| HT-262 | Remove a managed Compose application with `anima containers remove` (H6, HOST-014) | Disposable installed AnimaOS VM with managed Hosting, an enrolled daemon, a login of the `anima` command and a pinned test image | Open |
| HT-264 | Remove of an application in Hosting says what it loses (H59, HSE-026) | The desktop application from a build of `hosted/h59-remove-ui`, the VM of HT-263 and one application that Anima did not install | Open |
| HT-390 | Start, stop, restart and update of a Compose project adopted at the machine (H16, HOST-031, R-211) | The client, hub, daemon and applications program from a build of `hosted/h16-adopted`, a disposable machine with Docker and two Compose projects that Anima did not install | Open |
| HT-263 | Remove a managed Compose application with `anima containers remove` (H6, HOST-014) | Disposable installed AnimaOS VM with managed Hosting, an enrolled daemon, a login of the `anima` command and a pinned test image | Open |
| HT-191 | Deploy and update a managed Compose application from AnimaOS Hosting | Disposable installed AnimaOS VM, an enrolled daemon and a pinned test image | Open |
| HT-264 | Remove of an application in Hosting says what it loses (H59, HSE-026) | The desktop application from a build of `hosted/h59-remove-ui`, the VM of HT-262 and one application that Anima did not install | Open |
| HT-305 | The history of an application in Hosting and the notice of a failed update (H20, HOST-036) | The desktop application from a build of `hosted/h20-history`, the VM of HT-262 with one application that Anima installed, and a notification channel that is on by default | Open |
| HT-304 | One toolbar for each list of Hosting (H54, HSE-021) | The desktop application from a build of `hosted/h54-toolbar`, a hub with two machines that can host, one model copy and one route | Open |
| HT-369 | Deploy and update a managed Compose application from AnimaOS Hosting | Disposable installed AnimaOS VM, an enrolled daemon and a pinned test image | Open |
| HT-258 | Queue and observe Docker actions from AnimaOS Hosting (H5, HOST-002) | Disposable installed AnimaOS VM, an enrolled daemon and a disposable container | Open |
| HT-185-create | Create a local Code project (TH60A) | CLI and daemon from code/project-create on Linux or macOS | Open |
| HT-204 | RDP and VNC from one installation on Apple Silicon (MRDP-T2) | A signed desktop build, the linked Mac and a second Anima client | Open |
| HT-181 | The runner relay with real Claude Code and Codex (TH118) | Final security review with no High, operator permission for the first forward, API-key sign-in first | Open |
| HT-186 | Switch between the three displays of a VNC Mac on iPad and desktop (M4-3, M4-3a) | iPad and desktop apps, native gateway, and a Mac with three displays | Open |
| HT-182 | Default-on remote setup (HM-T41, R-449): OS permission prompts, authenticated connections, headless machines and opt-outs | Open |
| HT-345 | The host firewall rule of the runner: no VPN address, no host address, no private range, the internet reached (TH214, K12 Section 2.4) | A Linux host with Docker 28 or later and nftables, the branch `runner/th214-deploy` with the crate of the runner (TH216), a VPN peer and a second Docker network | Open |
| HT-346 | The users and the capabilities of the runner container: the three capabilities, no read of the token or the other homes, the socket folder (TH214, K12 Section 2.2) | The same host, the built `anima-runner` image and its volume | Open |
| HT-349 | The install of an agent program in the runner container as user 10004: a real recipe, the end of each process of the install user, a refused redirect (TH217, K12 Section 6) | A test hub with the service `runner` (TH214), a recipe of BI2a or BI2b, and a web server that answers with a redirect | Open |
| HT-350 | A copied sign-in over one day on the hub: the refresh, a removal, a sign-out on the node and a revoke (TH218, K12 Section 8) | A test hub with the service `runner`, a run on the hub (TH193), a computer with the daemon signed in to Codex or Claude Code, and the copy of TH205 | Open |
| HT-355 | Copy a real sign-in of Claude Code or Codex from a Linux node to the hub, and its removal at a sign-out (TH205, TH206, TH207, K8 Section 14) | A test hub with this branch, a Linux computer with the daemon of this branch run as the person (not the system unit), signed in to Codex or Claude Code, and a Mac with the daemon | Open |
| HT-354 | The chooser of the node in the place "the hub" of a bot, in the app at desktop and phone sizes (TH207) | A test hub with this branch, two nodes that report a program (one permitted, one off), and the Anima app of this branch | Open |
| HT-171-touch | Use a VNC or RDP session with touch and return after a disconnect (M4-2, MOB-021, MOB-022) | iPadOS and Android builds with this branch and a VNC or RDP test device | Open |
| HT-207 | Remote Code on a supervised Linux installation (TH32) | Disposable installed Linux device, administrator and HTTPS test hub | Open |
| HT-351 | The switch "Threads may start here" and its folders at a real machine (TH33, THR-129) | The setup of HT-207, two disposable project folders, and the phone or `anima` command that starts a remote thread | Open |
| HT-206 | Remote Code through an enrolled Mac across daemon restart and credential renewal (TH32) | Signed Developer ID build, disposable enrolled Mac, test hub and permitted test project | Open |
| HT-201 | Start and control a hub-launched Code thread on iOS and Android (TH52) | Signed native builds, a hub with TH31, and a test computer with verified TH32 and TH33 support | Open |
| HT-170-code-handoff | Open and follow a shared Code thread on iOS and Android (TH50, TH51) | A build of this branch on each phone, a hub with TH21, and an enrolled computer with an account-authorized Anima-started desk thread and transcript sharing enabled | Open |
| HT-149 | Reporting after an iPad update and the phone Code tab | A physical iPad with an existing device row, another client, and a phone with the updated app | Open |
| HT-183 | Check the Overview and device tabs for the Hub and Pop!_OS (M2-7) | iPad with a current build, and a linked Linux device with several metric types | Open |
| HT-148 | Phone Devices, offline notice and Integrations fit the screen (M2-5) | An iPhone with a current build and a test hub | Open |
| HT-221 | Compact Devices readings and invite enrollment on phones (M2-6) | Physical iPhone and Android test devices, current client and test hub with the updated link | Open |
| HT-146 | A process that an agent detached cannot answer an approval (R-315, THR-031) | A Mac with `claude` signed in, the daemon of the branch `threads/peer-ancestry` with a test state folder; later the installed application | Open |
| HT-176 | On Linux the person starts a thread and answers a request through the installed daemon, and an agent still cannot (DEF-015, R-315) | The Linux computer `pop-os` with `claude` signed in, and a build of the branch `fix/peer-environ-userns` installed as the user unit | Open |
| HT-074 | Windows desktop account, link and remote sessions (WIN1) | Windows 11 VM, Anima account and a hub | Open |
| HT-114 | Three generated entries of LinuxServer.io start with the rights of the static test (task H39) | A throwaway Linux test machine with Docker and Compose, not on the network of Anima | Open |
| HT-115 | A person reads the settings of the ten generated entries of LinuxServer.io and records the review (task H39) | The branch `hosted/catalogue-linuxserver`; no machine | Open |
| HT-113 | The choice Catalogue shows the tier, the class shell, the streams and the optional parts, and scales with a search and groups (task H39) | The desktop client signed in to a hub of this branch, a device with Docker | Open |
| HT-069 | Anima OS preview on spare hardware and private hub enrollment | A disposable UEFI PC, selected empty disk and an owner-controlled hub | Open |
| HT-133 | The public names of applications through the route proxy, on a real network (task H21) | A hub that a person hosts with ports 80 and 443 open, a domain name with its DNS, a machine on the link with a web application, and a second hub | Open |
| HT-134 | Streams of TCP and UDP and the access of a route on a real network (task H40) | A hub that a person hosts, a machine on its network with a test TCP service and an IMAPS server, a device of the network of Anima and a device that is not on it | Open |
| HT-136 | The section Routes of Hosting beside its mockup, and against a real hub (task H21) | The client of the branch `hosted/routes-section` signed in to a test hub on Linux, a second factor on the account, a domain name with its DNS | Open |
| HT-145 | A Codex thread in the home folder cannot write in the folder of the daemon (THR-041) | A Mac with `codex` 0.170 signed in, the daemon of the branch `threads/start-warns` with a test state folder in the home folder | Open |
| HT-135 | The mockup of the section Routes of Hosting (tasks H21 and H40), approved overnight by the orchestrator | A browser | Open |
| HT-001 | `anima snapshot` against GitHub | A GitHub repository and a second computer | Open |
| HT-002 | The tool inventory from a daemon to the command line | A hub and a daemon of this build | Open |
| HT-003 | The tool inventory in an MCP client | HT-002 | Open |
| HT-129 | The one-line installation of the link and of the daemon on a computer with no application (task HM-T33, R-240 c) | A hub with the merged HM-T33 calls, `anima` signed in to it, and a Linux computer with no application; the lingering amendment needs its matching installer | Open (not run) |
| HT-004 | No window of Apple on a Mac without the developer tools | A Mac with no Xcode and no Command Line Tools | Open |
| HT-005 | The tool inventory of a daemon that runs as a system unit | A Linux computer | Open |
| HT-006 | The probes of `claude` and `codex` leave the account alone | A computer with the two programs | Open |
| HT-124 | The child fetch process downloads a real `llama-server` release from GitHub, and a stall of the network ends only the child | A test hub that gives a `runtime_install` item, and a daemon of this build in a test folder on the Mac and on `pop-os` | Open |
| HT-161 | A policy that stops a node ends its model servers within 60 seconds, and a machine that is off gets no ordinary model work (task L1-5) | A hub of this build with the hand-out of model work, and a daemon of this build in a test folder on `pop-os` | Open |
| HT-162 | A real Hugging Face copy with remote code, or with a long chat template, is refused before a server starts, and a clean copy starts in vLLM with `--load-format safetensors` (SF-298) | A daemon of this build in a test folder on `pop-os` with an NVIDIA GPU and vLLM | Open |
| HT-160 | A crash or a stall of the child fetch process is reported as `fetch_failed`, and a source that does not answer as `source_failed` (R-406) | A daemon of this build in a test folder on the Mac, and a network that a person can cut | Open |
| HT-222 | The validation of a real copy on `pop-os` and on the Mac: `anima model validate`, the list of combinations, a wrong answer, and a change of the runtime (L1-8) | A hub and a daemon of the branch `compute/l1-8` on both computers, one pulled GGUF text copy and one confirmed installed `llama_server` release on each | Open |
| HT-218 | Loads, unloads, the idle time and the pin of real copies in one `llama-server` router on `pop-os`: the room for a load, an idle unload, a displaced pin and its return, the keep file across a restart (task L1-16; K11 Section 11.1) | A daemon of the branch `compute/l1-15` in a test folder on `pop-os`, a test hub that gives model items, and two pulled GGUF copies whose sizes together are larger than half of the main memory | Open |
| HT-213 | The model launcher where AppArmor restricts user namespaces: the admin step of `anima-daemon install`, the checks of the daemon, the refusal of a runtime that is not signed, the runtime profile, and `anima-daemon uninstall` (task L1-6c; R-327, R-347) | An Ubuntu 24.04 computer (not `pop-os`, which has no restriction) with `kernel.apparmor_restrict_unprivileged_userns = 1`, sudo, and a daemon of this build in a test folder | Open |
| HT-316 | Clean up a machine from Hosting > Machines and with `anima containers prune`; volumes stay (task H11, HOST-023) | A hub and a desktop application of the branch `hosted/h11-editor-cleanup`, one machine with Docker, SSH and Manage applications on | Open |
| HT-261 | The Catalogue says on which machine an entry can run and why not, and Install names the first that fits (task H56, HSE-023) | A hub and a desktop application of the branch `hosted/h56-catalogue-fit`, one machine with Docker and SSH on, one with SSH on and no Docker, and one that is offline | Open |
| HT-424 | Find models on one machine, read the scan result and use one GGUF in its source folder (H98) | Anima Nightly with H98, a disposable test Hub, an enrolled machine with two disposable model files in an allowed folder | Open |
| HT-425 | Validate one loaded copy with the fixed runtime request and read its combination (H99) | Anima Nightly with H99, a disposable test Hub, a ready copy on an enrolled runtime, and one unloaded copy | Open |
| HT-214 | A pull of a real Hugging Face copy from Hosting > Models, `anima model pull` and the MCP tools: the progress, a cut that continues, a wrong SHA-256, a full disk, and the removal (task L1-7) | A hub of the branch `compute/l1-7`, the desktop application of that build, and a daemon of that build in a test folder on `pop-os`; for steps 3 to 7, the claim loop in the running daemon (the wiring task of L1-6) | Open |
| HT-121 | The hardware values of the Mac and of the Linux PC `pop-os` agree with what each system shows | A hub and a daemon of this build on both computers | Open |
| HT-120 | The model work of the daemon installs `llama-server`, starts it on loopback, supervises it and stops it on the Mac and on `pop-os` | A test hub that gives model items, and a daemon of this build in a test folder on both computers | Open |
| HT-008 | A macOS release build with the pinned Rust version | A Mac builder | Open |
| HT-010 | Merge a pull request, and a set of pull requests, on GitHub | A GitHub repository that is safe to change, GitHub on the hosted hub, and a sign-in of the command line (OD-25) | Open |
| HT-011 | Run a workflow again, cancel a run and start a workflow on GitHub | A GitHub repository with a workflow, GitHub on the hosted hub, and a sign-in of the command line (OD-25) | Open |
| HT-012 | Set a commit status on GitHub | The repository of HT-010, GitHub on the hosted hub, and a sign-in of the command line (OD-25) | Open |
| HT-013 | An API key cannot merge, control a run or read a file | The hosted hub with GitHub, and two API keys | Open |
| HT-014 | The issue tools of the MCP server, and a workflow that a comment starts | An MCP client, the repository of HT-011, and the application on the hosted hub | Open |
| HT-015 | The Work, Code and History tabs of a project in the client | The application on the hosted hub, with GitHub connected | Open |
| HT-016 | A release build on the Linux builder puts the bundle in its own clone | The Linux builder | Open |
| HT-018 | Each machine with the old program `anima-agent` gets `anima-daemon` and enrols again | Each machine that has the old program, and a daemon on the hosted hub (HM-D16) | Open |
| HT-021 | The delay of the session picture in the Linux application (GH-54) | The Linux computer, the Mac, and a hub that has VNC sessions (a local hub) | Open |
| HT-023 | The hash chain of the audit log on the real hub | The hosted hub, and a key for the command line or an MCP client | Open |
| HT-025 | A phone joins a hub with an invite, through the link in the app; the Paste invite and Joining screens | An iPhone and an Android phone with a build of `mobile/m1-shell`, the simulator and the emulator, a hub with an invite | Open |
| HT-026 | The use of AI agent programs from real session files, on a Mac and on a Linux system unit | A hub and a daemon of this build, a Mac with Claude Code or Codex sessions, a Linux computer | Open |
| HT-027 | The computer that signs in is a device of the hosted hub with no question | This computer, the Anima.ing account of HT-022 and its hosted hub | Open |
| HT-028 | The hosted hub is a device of its own device list, and it is Up | This computer, the Anima.ing account of HT-022, and a hub of the pool from a new hub image | Open |
| HT-029 | The computer is Up while it is connected to the link of its hosted hub, and Down after the application quits | This computer, the Anima.ing account of HT-022, a hub of the pool from a new hub image, and an application with the new link program | Open |
| HT-030 | The application on a computer shows its copy of recent data when the hub does not answer | A computer with the installed application, signed in to a hub | Open |
| HT-031 | A hosted hub reaches SSH of a computer on its link, only after the person turned port 22 on | This computer with Remote Login, the Anima.ing account of HT-022, a hub of the pool from a new hub image, and an application with the new link program | Open |
| HT-077 | The switches of the open ports in Settings turn SSH and screen sharing on and off for the hub (HMD-049; task HM-T13) | This Mac joined to a hub, and an application of a build that holds the branch `hosted/hm-t13-port-switches` | Open |
| HT-070 | A hosted hub opens a VNC session to a computer on its link, only after the person turned port 5900 on (HMD-048, HMD-049; task HM-T14) | This Mac with Screen Sharing on, the Anima.ing account of HT-022, a hub of the pool from a new hub image, and an application with the new link program | Open |
| HT-032 | The containers of a real device: the list and the log (hosted applications, stage 1) | A hub of this build and a device with Docker and an SSH credential in Anima | Open |
| HT-033 | An SSH session on a phone, with the key row | An iPhone and an Android phone with a build of `mobile/m1-shell`, and a hub that has a device with SSH | Open |
| HT-034 | A photo of a phone through the file store: location kept or removed, and a large file | A local hub of this build, a phone photo with a GPS position, a file of about 200 MB | Open |
| HT-035 | A server gets, follows and drops an operational key, with the Keychain of a Mac | A hub of this build, a Mac and a Linux server with the daemon of this build | Open |
| HT-036 | The release workflow of GitHub Actions: the installed stable application updates itself after the next promotion of `staging` into `main` | The GitHub account of the operator, a Mac and a Linux computer with the current stable application installed from `releases.anima.ing` | Open |
| HT-037 | The daemon pushes through the Unix socket of the link, and an old daemon still pushes after its update | A hub in the link mode, and one computer with `anima-link` and `anima-daemon` of this build | Open |
| HT-143 | Install and update Anima from F-Droid (M5-7) | A real Android phone, the signed Anima APK, and a newer version in the official F-Droid catalog | Open |
| HT-144 | Keep and clear a mobile session (M5-1) | An Android phone or tablet and an iPhone or iPad, a hosted Anima account, and a test hub invite | Open |
| HT-075 | Android reports its memory and storage readings (M6-1) | A physical Android device joined to a hub, and another client to check the same device | Open |
| HT-038 | The details of a container, the state of a Compose project, and the images, volumes and networks of a real device (hosted applications, task H8) | A hub of this build and a device with Docker, a Compose project and an SSH credential in Anima | Open |
| HT-039 | A newer image for a container, with real public registries (hosted applications, task H13) | A hub of this build that can reach the internet, and the device of HT-038 with one image that is older than its tag at Docker Hub | Open |
| HT-040 | A phone with the OwnTracks app sends fixes to the hub, and a file transfer gets its context | A hub of this build that the phone can reach, a phone with the OwnTracks app, a device with SSH in the hub | Open |
| HT-063 | The hub pulls the points of your Dawarich server with an API key | A hub of this build that can reach your Dawarich server over `https`, an API key of your Dawarich account | Open |
| HT-200 | The hub pulls a Dawarich server on your home network over plain `http`, and refuses plain `http` to a public address | A hub of this build on the same network or VPN as a Dawarich server that answers `http` on a private or VPN address, an API key of that account | Open |
| HT-041 | The first formula and the first crate version of `anima` alone, from the release workflow (tasks B8h, R8d) | A crates.io account of the operator, the key of the tap, a public release, a Mac and a Linux computer with no Anima | Open |
| HT-042 | The tab Containers with the details, the newer-image mark, the log tools and the images, volumes and networks (hosted applications, task H9) | A hub of this build, the application of this build, and the device of HT-038 | Open |
| HT-043 | A reminder rule fires and reaches a phone through ntfy, with fixed words for a private record | A hub of this build, a phone with the ntfy app, an ntfy channel with a random topic | Open |
| HT-044 | The application does not start Tailscale on a hosted hub (DEF-005) | This Mac with Tailscale installed and quit, the application of this build, signed in to the hosted hub | Open |
| HT-051 | The workflows `gates` and `merge-to-dev` on GitHub: the first run and the first merge with no session | The repository on GitHub, and the settings of [quality/README.md](../quality/README.md) | Open |
| HT-046 | The iOS application from the release workflow to TestFlight (task B8i) | The Apple Developer account and App Store Connect of the operator, the two environments set, the archive script of M5-4 on `main`, an iPhone with TestFlight | Open |
| HT-047 | The Devices page after the interface review: name first, named connect buttons, the logs as one line, the hub named in the bar (R-224) | The desktop application of a build that holds the branch `ui/v2-devices`, signed in to a hub with some devices | Open |
| HT-048 | The tab Overview of a device after the interface review: the facts as one strip, cards with no border (R-224) | The desktop application of a build that holds the branch `ui/v2-device-overview`, a device with checks and metrics | Open |
| HT-049 | The application carries `anima-daemon` (HMD-052, task HM-T16) | This Mac with the tools of a trial bundle; for step 4 a release | Open |
| HT-050 | The device link runs as a unit of the user (HMD-058, task HM-T24 part a) | A Mac or a Linux computer with a device link that joined a hub, and `anima-link` of this build | Open |
| HT-060 | The Projects page after the interface review: the choice of the group, tiles with no border (R-224) | The desktop application of a build that holds the branch `ui/v2-projects`, the extension Projects on, GitHub connected | Open |
| HT-061 | Sign in to a hosted hub, and the metrics of this computer appear (HMD-053, HMD-054; tasks HM-T17 to HM-T19) | This Mac and the Linux computer, each with an application of this build that carries `anima-daemon` and `anima-link`, signed in to the hosted hub | Open |
| HT-083 | The sign-out of a hosted hub takes the daemon off this computer and revokes it at the hub (HMD-056; task HM-T21) | This Mac with an application of a build that holds the branch `hosted/hm-t21-daemon-removal`, signed in to the hosted hub with the daemon installed (HT-061 step 1); the Linux computer for step 7 | Open |
| HT-112 | A newer application replaces the daemon of this computer and keeps its enrolment (HMD-055; task HM-T20) | This Mac with two applications of the branch `hosted/hm-t20-daemon-update` of three versions, signed in to the hosted hub with the daemon installed (HT-061 step 1), and an agent thread for step 7; the Linux computer for steps 8 and 9 | Open |
| HT-117 | The daemon of this Mac waits for the person in the Keychain and does not stop (MET-013, MET-019; R-322) | This Mac with the daemon installed and reporting (HT-061 step 1), and two ad hoc trial builds of the branch `fix/daemon-keychain-wait` | Open |
| HT-132 | The device page of the hub says that the daemon of this Mac needs you in the Keychain (R-364) | This Mac with the daemon installed and reporting, two ad hoc trial builds of a build that holds the branch `hosted/daemon-keychain-need`, and a second computer or a browser signed in to the same hosted hub | Open |
| HT-057 | The Settings page after the interface review: the index and the sections in three groups (R-224) | The desktop application of a build that holds the branch `ui/v2-settings`, and a phone | Open |
| HT-052 | The tab Containers of a device after the interface review: one State column, one pane for the log and the details (R-224) | The desktop application of a build that holds the branch `ui/v2-device-containers`, a device with Docker and an SSH credential | Open |
| HT-055 | The sign-in with the Anima.ing account on a phone, to the hosted hub | The iPhone simulator or the Android emulator with a build of `mobile/account-sign-in`, then a real iPhone and a real Android phone, and an Anima.ing account | Open |
| HT-053 | The iOS archive with a signature, and the build from TestFlight on a real iPhone | This Mac with the Apple Distribution certificate in the login keychain and the App Store profile of `ing.anima.mobile`, App Store Connect, and a real iPhone | Open |
| HT-054 | The sign-in inside the iPhone application, through WorkOS | The WorkOS dashboard, a build of `mobile/native-sign-in` on the iPhone simulator or a real iPhone, and an Anima.ing account | Open |
| HT-067 | The tab Overview of a device with the cards Connect and About, the chart figures and the storage table (R-224) | The desktop application of a build that holds the branch `ui/v2-overview-full`; a Linux device with a daemon and a drive that is not mounted; a device with a web interface | Open |
| HT-098 | The holder of the agent programs on Linux, against a second user of the computer, and with a process that leaves the tree (THR-049, THR-113, THR-128) | The Linux computer `pop-os` with Rust and a checkout of the local branch `threads/runner`; a Mac with an administrator account to make a second user | Open |
| HT-097 | The thread runner of the daemon: Claude Code and Codex started and driven on this computer (TH11 to TH13) | A Mac with Claude Code and Codex signed in, and a build of the local branch `threads/runner` with a state folder and a label of your own | Open |
| HT-079 | The page Code with the real sessions of Claude Code and Codex of this computer (R-286) | A Mac and the Linux computer `pop-os`, each with sessions of the two programs, and a build of the branch `threads/read-side` | Open |
| HT-100 | The page Code: the list and the thread scroll on their own, and a thread opens at its newest end (THR-013, THR-014) | The desktop application of a build that holds the branch `threads/scroll`, with sessions of Claude Code or Codex on the Mac | Open |
| HT-062 | `anima mcp install` with the real coding agents (MCP-027 to MCP-038) | A Mac and a Linux computer with the `anima` of a build that holds the branch `mcp/install`, signed in, and the agents of Section 12.2 of the command line plan that you use | Open |
| HT-056 | The bar: Live sessions at the foot, Extensions as its own page above Settings (R-255) | The desktop application of a build that holds the branch `ui/bar-foot`, and a phone | Open |
| HT-059 | The application hands its link to a unit of the user on a hosted hub (HMD-058, task HM-T24 parts b and c) | This Mac, an application of this build that carries `anima-link`, the sign-in to the hosted hub | Open |
| HT-068 | A Linux computer whose `~/.local/bin` its group can write gets the link as a unit and the daemon, and shows metrics (DEF-007) | The Linux computer `pop-os`, an AppImage that holds the branch `fix/link-private-folder`, the sign-in to the hosted hub; this Mac with its unit of before | Open (steps 1 to 4 passed) |
| HT-111 | The daemon sends its token only to the signed link at its socket (K8 Section 1, HMD-054, R-317) | This Mac with a release application (Developer ID) signed in to the hosted hub, and the Linux computer `pop-os` with an AppImage of the same build | Open |
| HT-066 | A browser gets the session of a hosted hub through the gateway (HMD-061, HMD-062; tasks HM-T25, HM-T26) | A hub of the pool with an image of this build, and the gateway of the pool at `hub.anima.ing` | Open |
| HT-080 | The web client of a hosted hub behind the gateway: the sign-in with no password page, the sign-out, a session that ended (HMD-059, HMD-062, HMD-063, HMD-066; task HM-T27) | A hub of the pool whose image has this build of the web client, and the gateway of the pool at `hub.anima.ing` | Open |
| HT-104 | Connect GitHub on a hosted hub through the gateway at `hub.anima.ing` (HMD-068, HMD-069; task HM-T29) | A hub of the pool started with its own public origin `https://<hub id>.hub.anima.ing` and an image of this build, the door of the pool for that address, an application of this build, and a GitHub account that may get a new App | Open |
| HT-125 | The window with no frame on Windows and Linux: move it, the three controls, resize, each page (task TC2 of agent threads, R-355) | A Windows computer and the Linux computer `pop-os` with matching desktop builds, and a Mac for the last step | Open |
| HT-235 | A check and a web interface entry for an installed application (HOST-008, H17) | A Linux machine with the daemon, the applications program, Docker and SSH set up in Anima | Open |
| HT-281 | The storage gateway keeps objects at the supplier, sealed, in the folder of the account (OFR-023, OFR-024, OFR-029, OFR-088) | A bucket and one key at Hetzner Object Storage, the gateway on the pool server, an S3 client, and the operator | Open |
| HT-282 | The root key of the storage gateway can be put back (OFR-029) | HT-281 passed, the copy of the root key that is kept offline | Open |
| HT-280 | The storage gateway applies the mode of an account, its limits, and the delete (OFR-026, OFR-030) | HT-281 passed, two test accounts | Open |
| HT-279 | The storage gateway measures the stored use of each account each day (OFR-027, STO-015) | HT-281 passed, two days | Open |
| HT-276 | The pool service with the server for paid hubs, also with the link down (private pool plan AC-OF23, ACL-065) | A deploy of the pool service with the paid remote, the server for paid hubs, the WireGuard link (AC-OF22) and the operator on both servers | Open |
| HT-274 | A paid hub made as a virtual machine (private pool plan AC-OF24, ACL-066) | A deploy of the pool service with the paid make, HT-276 done, a test account, and the operator on both servers | Open |
| HT-272 | The way from the front door to a paid hub (private pool plan AC-OF25, ACL-067) | HT-276 done, the network of the bridge of the paid server (steps 1 and 2), a test account, a browser, and the operator on both servers | Open |
| HT-275 | The move of a hub between the pool server and the paid server (private pool plan AC-OF26, ACL-068) | HT-274 and HT-272 passed, both images of one public commit, a test account with a test hub, a joined test device, a browser, and the operator on both servers | Open |
| HT-269 | The daily backups of paid hubs and the restore drill (private pool plan AC-OF4, ACL-069; OFR-016 to OFR-018) | HT-281 passed, HT-276 and HT-274 done, a test account with a test hub on a paid plan, a second host with Incus and `age`, and the operator | Open |
| HT-271 | The download of a hub that sleeps for a failed payment (private pool plan AC-OF28, ACL-070) | HT-269 and HT-280 passed, AC-D78 decided as B (this entry fits B only), AC-D79 decided, a public address of the storage, a test account with a test hub on a paid plan, a second computer with `age`, and the operator | Open |
| HT-277 | A hub sleeps when Stripe's retries end, and wakes at the payment (OFR-056) | The setup of HT-241, a Stripe test clock | Open |
| HT-278 | Signed requests from the account site to the pool service | The production settings of the account site and of the pool service | Open |
| HT-283 | Leaving the old waitlist, and the retention of the logs of the site (OFR-067) | The account site, its store, the Vercel dashboard | Open |
| HT-268 | The delete of an account, its undo and the delete after 7 days (OFR-030) | A test pool service that has the account delete, a test account that may be lost | Open |
| HT-270 | The Stripe customer of a deleted account is kept until the last invoice is settled, then deleted (OFR-030) | HT-268 passed, the invoice run of the pool service against the Stripe sandbox | Open |
| HT-273 | The delete of an account that pays for the hub of another person (OFR-030) | HT-268 passed, a test pool service that lists the hubs that are paid for others | Open |
| HT-294 | The site reads no hub as gone while the server for paid hubs does not answer | A test pool service with a server for paid hubs that can be stopped | Open |
| HT-195 | The haptics of the trackpad wheel and of a session start on an iPhone | See the entry | Open |
| HT-192 | A remote desktop on an iPhone fills the screen and shows the pointer | See the entry | Open |
| HT-166 | The application updates the daemon on each build (R-437, HMD-055) | See the entry | Open |
| HT-064 | Read the native capability report in Anima.ing Settings | See the entry | Open |
| HT-107 | The single sessions on the page Agent usage (AIS-025, AIS-026) | See the entry | Open |
| HT-131 | One account on two computers is one card with one limit on the page Agent usage, and the hub has its address (AIS-022, THR-149) | See the entry | Open |
| HT-138 | The conversation of Code with VoiceOver and the keyboard (TC3, accessibility findings 2, 3 and 4) | See the entry | Open |
| HT-322 | The native jobs of a Mac as the build user | See the entry | Open |
| HT-058 | The page Extensions as a tight list and as a grid (EXT-001) | The desktop application of a build that holds the branch `ui/extensions-grid` | Open |
| HT-087 | The pictures, the count line and the tag "Coming soon" on the page Extensions (EXT-001) | See the entry | Open |
| HT-116 | Pin, archive, rename and remove a thread in the list | See the entry | Open |
| HT-139 | The queue of a thread with a real Claude Code and a real Codex (TH109) | See the entry | Open |
| HT-141 | Files and images with a prompt, with the real programs (TH111) | See the entry | Open |
| HT-140 | The model, the effort and the mode of a thread after its start, with the real programs (TH110) | See the entry | Open |
| HT-126 | The diff, the plan, the use, the models, plan mode and the projects with the real programs (TH101 to TH107) | See the entry | Open |
| HT-110 | A program that does not answer, with the Codex of Homebrew of this Mac | See the entry | Open |
| HT-109 | "Not logged in" of Claude Code on a busy computer | See the entry | Open |
| HT-108 | The holder of the threads after an update of the daemon | See the entry | Open |
| HT-099 | The notice of the folder of a new thread names what its project files run (THR-046, OD-THR21) | See the entry | Open |
| HT-073 | Labels in sentence case in the whole application (R-279) | See the entry | Open |
| HT-071 | The layout of the Devices list (R-278) | See the entry | Open |
| HT-085 | The plan and its use on the page of a hosted hub (HM-T39, HMD-073) | See the entry | Open |
| HT-086 | The daemon of a hosted hub enrols itself and sends the figures of its container (HM-T35, HM-T34) | See the entry | Open |
| HT-095 | The daemon of a hosted hub keeps its enrolment across starts and enrols again after a refusal (HM-T35, HMD-046) | See the entry | Open |
| HT-084 | The daemon reads the battery of a real laptop and the hub keeps it (MET-032, BT2, BT3) | See the entry | Open |
| HT-089 | The battery beside the meters of the Devices list, the Overview and Agent usage (MET-032, BT5) | See the entry | Open |
| HT-091 | The row Hub and its page show the figures of its container and what it keeps (HM-T36, HMD-073, HMD-046) | See the entry | Open |
| HT-072 | The motion of the Devices list (UR-7 Phase F, 5.7.3) | See the entry | Open |
| HT-076 | The motion of the other lists (UR-7 Phase F, 5.7.3) | See the entry | Open |
| HT-078 | Groups of cards on the Projects screen (PRO-059 to PRO-063) | See the entry | Open |
| HT-101 | The device page in a narrow window, the Warning badge tip and the skeleton under the tabs (NAV-005, RA-020, D-9) | See the entry | Open |
| HT-105 | The headscale VPS-001 test is slow under heavy load (VPS-001) | See the entry | Open |
| HT-128 | Rust host-control diagnostics in the graphical OS preview (OS3-R1 / OS3-R3) | See the entry | Open |
| HT-127 | Final graphical and hardware acceptance of the Rust OS continuation (OS3-R4/R5/R6/R7) | See the entry | Open |
| HT-130 | The editor of the composer of Code in the desktop application (TC4) | See the entry | Open |
| HT-137 | The queue of the composer of Code (TC4) | See the entry | Open |
| HT-142 | The files of the composer of Code (TC4, TH111) | See the entry | Open |
| HT-150 | The `/` and `$` lists of the composer of Code (TC4S) | See the entry | Open |
| HT-147 | Anima OS private SSH and graphical remote desktop (OS3-R8) | See the entry | Open |
| HT-165-private-access | Automatic OS remote access and simple SSH setup (OS3-R11) | See the entry | Open |
| HT-163 | The Git actions of a thread, when a person can reach them (TC7, steps W1 to W4) | See the entry | Open |
| HT-156 | The draft page of Code and the menu Add project (TC8, TC9) | See the entry | Open |
| HT-154 | The keys of Code on Windows (R-399) | See the entry | Open |
| HT-157 | Settled threads, outside sessions and the marks of the programs (R-397, R-396) | See the entry | Open |
| HT-152 | An approval by a device for a reveal (E0-6 T6; K-E5 Section 3a; OD-E20, OD-E27 to OD-E31) | See the entry | Open |
| HT-151 | `anima auth login` by a one-time code (cli-mcp T16 and T17, HM-T40; R-381) | See the entry | Open |
| HT-153 | One sign-in for the app, `anima`, the daemon and the threads (E0-6 T8, cli-mcp T14 and T15, U14, TH114; R-383, R-382) | See the entry | Open |
| HT-169 | A thread in a worktree of its own, and its checkpoints (TH116) | See the entry | Open |
| HT-159 | An agent from Anima is as fast as from a terminal (R-403) | See the entry | Open |
| HT-215 | The running daemon claims model work on `pop-os`, and the switch at the machine stops it | See the entry | Open |
| HT-212 | The models of Ollama, LM Studio and Hugging Face on `pop-os`, used where they are | See the entry | Open |
| HT-167 | Hosting > Applications lists the containers of each machine (task H42 stage 1; HSE-002, HSE-009) | See the entry | Open |
| HT-OS5-A1 | Automatic Anima OS staging on installed hardware | See the entry | Open |
| HT-168 | Log and Details in the one list, and the device tab Containers narrowed to its machine (task H42; HSE-008) | See the entry | Open |
| HT-175 | The commands, the skills and the picker extras of real programs (task TH117) | See the entry | Open |
| HT-174 | Hosting > Storage lists the volumes of each machine (task H48; HSE-015) | See the entry | Open |
| HT-173 | Hosting > Applications and Storage on a phone (task H42; HSE-012) | See the entry | Open |
| HT-172 | Hosting > Machines lists the machines that can host (task H49; HSE-016) | See the entry | Open |
| HT-178 | The containers of all machines in one list (task H18; HOST-034) | See the entry | Open |
| HT-180 | Earlier project groups sync across devices (G3) | See the entry | Open |
| HT-188-code | Grok in Code (TH119) | See the entry | Open |
| HT-189-pointer | Linux tiled-window pointer alignment | See the entry | Open |
| HT-184-remote-update | Hosted desktop OS updates | See the entry | Open |
| HT-196 | The marks of the programs in Hosting (task H53; HSE-020) | See the entry | Open |
| HT-198 | The Catalogue as rows and its picker (task H55; HSE-022) | See the entry | Open |
| HT-188 | Managed workspace provider sign-in | See the entry | Open |
| HT-189 | AnimaOS interrupted build cancellation | See the entry | Open |
| HT-208 | Mobile Code conversation layout | See the entry | Open |
| HT-209 | Linux screen sharing with no typed password | See the entry | Open |
| HT-211 | A model request from the Mac to pop-os through the link (L1-12) | See the entry | Open |
| HT-224 | Published self-hosted hub image | See the entry | Open |
| HT-257 | An iPad enrolls as iPadOS (M3-9) | See the entry | Open |
| HT-225 | Nightly updater isolation and stable promotion rehearsal | See the entry | Open |
| HT-227 | Read-only file systems are not disks | See the entry | Open |
| HT-284 | Split a dev train before the remaining jobs finish | See the entry | Open |
| HT-309 | Search Hugging Face from Hosting > Models | See the entry | Open |
| HT-311 | Running now at the foot of the bar | See the entry | Open |
| HT-313 | Add a repository of an untrusted organisation | See the entry | Open |
| HT-307 | Retry a disconnected runner on the same train | See the entry | Open |
| HT-317 | Takes work on the device page | See the entry | Open |
| HT-318 | Linux distribution marks on the device list | See the entry | Open |
| HT-314 | RDP to the Anima OS shared console | See the entry | Open |
| HT-315 | Administration terminal size, Wi-Fi retry and the reasons of failed steps on Anima OS | See the entry | Open |
| HT-321 | The Code inbox of the mockup code-bots, version 6, in the desktop app | See the entry | Open |
| HT-324 | The node chooser in the start question of Code (TH182) | See the entry | Open |
| HT-325 | The threads of the other nodes in the Code inbox, and the grouping by node (TH183) | See the entry | Open |
| HT-326 | The right panel of Code with the tabs Changes, Files, Terminal and Browser (TH184) | See the entry | Open |
| HT-327 | The open question of a thread on the phone, in `anima` and in MCP (TH185) | See the entry | Open |
| HT-340 | The GitHub events that start a bot of Code, read through the App of the hub (TH191) | See the entry | Open |
| HT-339 | The schedule of a bot of Code against a real node and a real clock (TH190) | See the entry | Open |
| HT-343 | The copy of a sign-in on the hub, its removal and the install of a program (TH204) | See the entry | Open |
| HT-347 | The runner as user 10003 in its container: the users, the capabilities and the clean-up (TH216) | See the entry | Open |
| HT-348 | The egress probe of the runner in a real network (TH216) | See the entry | Open |
| HT-341 | The session references of two computers, and a read of one through the hub (TH200) | See the entry | Open |
| HT-342 | The daemon of a real computer reports its sessions and answers a read (TH202) | See the entry | Open |
| HT-344 | The daemon continues a real session of Claude Code and of Codex (TH209) | See the entry | Open |
| HT-328 | Install Anima OS onto a disk with old LVM, RAID and partitions | See the entry | Open |
| HT-337 | Anima OS updates keep their free space and roll back with work running | See the entry | Open |
| HT-335 | Anima OS console scale on a 4K panel and after a rotation | See the entry | Open |
| HT-332 | Anima OS console locks itself after a remote unlock | See the entry | Open |
| HT-338 | Anima OS console over a real VNC or RDP link | See the entry | Open |
| HT-330 | Anima OS fresh install has the update floor of its release | See the entry | Open |
| HT-356 | A bot runs on the runner of the hub and on a node (TH193) | See the entry | Open |
| HT-352 | The bots of Code in the desktop and phone client (TH196, TH197) | See the entry | Open |
| HT-353 | Import and read the sessions of other computers in Code (TH203) | See the entry | Open |
| HT-359 | A session of Claude Code or Codex on the runner of the hub (TH210) | See the entry | Open |
| HT-357 | A bot run replies once on its issue or pull request through the GitHub App (TH192) | See the entry | Open |
| HT-363 | The section Hardware profiles below the Catalogue in Hosting (AOS-051) | See the entry | Open |
| HT-358 | GPU hardware profiles: the installer takes the system of the GPUs (OS3-R21) | See the entry | Open |
| HT-368 | The glass folders and the drag of projects on real screens (PL3) | See the entry | Open |
| HT-370 | The model address on one computer: the list, a streamed answer, the refusals and the record of use (L1-11) | A Mac or a Linux computer with the daemon and `anima` of `dev` at or after `74f26eb70`, a test hub of the same build, a validated copy of a small model, a second user account, `psql` on the database of the hub | Open |

### HT-231: Linux MCP startup and connection health

Status: Open. Plan: [MI7](plans/cli-mcp-plan.md#mi7-linux-startup-and-connection-check-operator-2026-12-02).

Built in the CLI startup, token store, `anima mcp doctor`, and Settings > MCP.
Automated checks use synthetic credentials and subprocesses. They do not prove the desktop
key store, packaged launcher, external agent, or the appearance of an installed application.

1. On Linux with a desktop key store, install this branch's desktop and CLI. Sign in to a test
   account. Run `env -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR anima auth status`.
   Expected: the existing account is shown, with no new login and no copied credential.
2. Run `anima mcp doctor --json`. Expected: `state` is `ready` and `tools` is a number.
   Start a new session in each installed coding agent of HT-062, including Codex from a desktop
   launcher and from a terminal. Expected: initialization succeeds and the allowed Anima tools
   appear without editing the agent's configuration.
3. In Settings > MCP, check that the agent rows say Configured. The separate check reports the
   MCP result and offers Check connection. Expected: it says that this is not proof that an agent
   connected. Check the layout at narrow and wide window sizes and in both themes.
4. In a disposable headless account with no desktop key store, run `anima auth login` against the
   test hub. Run `anima mcp doctor --json`. Expected: the private file login still works. Remove
   that login with `anima auth logout`, then repeat the check. Expected: it does not report Ready.
5. On a disposable Linux desktop account, close the key-store provider or use an explicit invalid
   session-bus address and run `anima auth status`. Expected: an unavailable key store is named,
   without displaying a token. Restore the session and repeat: the original login still works.
6. Repeat the connection check on a Mac and Windows with the installed command line. Expected:
   the existing platform sign-in works; Linux bus discovery has no effect on either platform.
### HT-228: Settings navigation and editable file

State: Open. Added 2026-12-02. Tasks SET-NAV and SET-FILE, UI language plan.
Built on `settings/refresh`: separate searchable settings panels, collapsible lists,
account spacing and command-line return, local JSON preferences and explicit shared
hub export/apply. Automated checks do not prove native file opening, real account
permissions, visual layout or physical remote desktop setup.

1. On a desktop build, open Settings. Select each category, collapse a group, then
   search for logs, updates, SSH and config. Expect one content panel at a time,
   matching categories even in a collapsed group, and usable keyboard focus.
2. Open command-line approval from Account and use Back to Settings. Expect to return
   to Account. Expand a linked device. Expect its details and revoke action in the row.
3. In Appearance, open the settings file. Change a local preference, reload, then
   restart the app. Expect the selected appearance to remain. Change it through the
   graphical control and expect the file to agree. Enter invalid JSON, then try a
   graphical change: expect an error and the invalid file to remain unchanged.
4. On a disposable hub, export hub settings. Edit notification defaults and a valid
   retention period, then apply. Expect another client to read the new values. Try an
   invalid period: expect no hub writes. Switch hub: expect no application of the
   first hub's settings. Use only disposable records when testing shorter retention.
5. On Arch without an RDP installer or a VNC listener, try the two sharing actions.
   Expect a specific unsupported-setup or missing-server message and no new port.
   This correction does not add Hyprland desktop hosting. On a supported machine,
   check that an already configured authenticated server can still be enabled.


### HT-229: Bundled WayVNC in an existing Hyprland session

State: Open. Added 2026-12-02. Owner: LVS-W3 of linux-screen-sharing-plan.md.
The new Linux application carries a private WayVNC tree and a supervised user
process. Unit and packaging tests cannot prove capture, input, clipboard or desktop
consent on a real installed compositor. Support remains unverified until this check
passes. Use a test account and non-sensitive desktop content.

1. Install the Linux package on Hyprland without a system WayVNC package. In Settings,
   enable Screen sharing. Expect no package installation and no password to type.
   The existing desktop remains active; no new display or login session is created.
2. Check that the private server listens only on loopback. From a second enrolled
   device, connect through Anima. Expect the current desktop. A wrong VNC password
   and an anonymous VNC connection must fail; the enrolled connection must succeed.
3. In an empty test editor, type letters, punctuation and keyboard shortcuts, move
   the pointer, click and scroll. Expect the intended input only in that editor.
4. Copy short and large non-sensitive text in both directions repeatedly. Close the
   clipboard owner, disconnect and reconnect. Expect continued capture and input,
   with no server crash or accidental clipboard content in process logs.
5. With two physical monitors, verify which existing output is shared. Disconnect
   and reconnect a monitor. Expect the documented output behavior and no new display.
6. Turn Screen sharing off while connected. Expect the session to end, tunnel access
   to close and the Anima-owned WayVNC process to stop. A queued remote setup request
   must not start it again. Turn it on and expect a new authenticated session.
7. Quit the app while sharing, then reopen it. Expect no orphaned host. Follow the
   displayed state to enable sharing again. Update the app and repeat the connection:
   expect the new bundled runtime, not an executable installed on the system.
8. Repeat with a missing required Wayland protocol and a conflicting local port.
   Expect a useful failure and no unauthenticated or external listener.

### HT-378: The last picture under the end panel (SES-END, RA-088)

State: Open. Added 2026-12-09. Owner: SES-END of ui-site-language-plan.md.
When an RDP or VNC tab stops after it showed a picture, the tab keeps that picture,
dimmed, with the reason and Reconnect on a solid card in its middle.
The tests run in jsdom, which draws no pixels: they prove that the picture is kept,
that the card holds the reason and Reconnect, and that a new picture replaces it.
They do not prove how it looks in WebKitGTK and WebKit.

1. Open a VNC tab to a device, with windows on its screen. Stop the connection
   (turn off the network of this computer, or stop screen sharing on the device).
   Expect the last picture of the device's screen, darker, with the reason and
   Reconnect on a card in the middle; the windows can still be seen.
2. Click Reconnect. Expect the connection steps over the same dimmed picture, and
   then the live screen, sharp and not dimmed.
3. Open a tab that stops before it shows a picture (a device that is off). Expect
   the plain panel with the reason and Reconnect, with no picture.
4. Repeat step 1 on Linux (WebKitGTK) and on macOS, in the dark and the light
   theme. Expect the same picture, and the card readable in each theme.
### HT-381: Screen sharing from the command line (LVS-W4)

State: Open. Added 2026-12-09. Owner: LVS-W4 of linux-screen-sharing-plan.md.
`anima-daemon screen-sharing <on | off | state>` runs the private WayVNC host of
LVS-W2 in the user unit `anima-screen-sharing.service`. The tests cover the command
words, the folders, the copy of the bundle and the text of the unit. They do not
start systemd, the compositor, the link or the hub. One run on framework
(2026-12-09) gave `on`, `off`, `state` and the stored credential; it is not this check.

1. Quit the desktop application. Run `anima-daemon screen-sharing on` from a terminal
   of the Hyprland session, once with `--bundle <folder>` that holds `bin/wayvnc`
   if no earlier copy exists. Expect one line that says it is on, and `state` prints `on`.
2. From a second enrolled device, open a VNC session to this computer through Anima.
   Expect the current desktop with no password to type.
3. Restart the desktop application, and then update it. Expect the session to
   continue or to connect again, and `state` to stay `on`.
4. Log out and log in again. Expect the unit to start with the session and `state`
   to print `on`.
5. Run `anima-daemon screen-sharing off`. Expect the session to end, `state` to print
   `off`, no `wayvnc` process and no listener on port 5900.
6. Run `on` from inside the mounted app package (`$APPDIR/usr/bin/anima-daemon`).
   Expect a refusal that names the installed `anima-daemon`.

### HT-181: the runner relay with real agent programs (TH118)

State: Open. Built on `t3/implement-th118-runner-relay-hook`; not verified with a real sign-in.
Owner: [agent-threads.md](proposals/agent-threads.md), TH118; R-400.

The synthetic tests cover the holder's relay lifetime and its refusal paths. They do not
prove that a vendor accepts a real forwarded request, token renewal, tool search, streamed
answers with the installed agents, or the agents' behavior after a daemon update. A separate
review of the final diff with no High and the operator's explicit word come before step 1.
The HTTPS and private-header repairs in shortened-answers Section 7.10 are built and require
new independent review of the complete diff. Installed-client checks cover only this Mac,
with synthetic credentials and Claude `--bare`; ordinary startup integrations, real OAuth
renewal and Linux/Windows remain unproved. Do not enable an unproved platform from this
record. The old `model-relay` standalone `pass_through` example is disabled: it starts nothing
and is not a substitute for the reviewed holder invocation below. Both security repairs
must pass the final review before these real-forward steps are authorized.
Do not use a subscription sign-in for this check until the operator decides OD-SHA8.

1. Build the reviewed daemon. In a terminal, configure the vendor program for an API key using
   its own instructions. Do not paste the key in a runner call, log, or this record. Start the
   reviewed daemon as the same user. Use a new empty work folder with no Claude settings.
2. In that folder on the Mac, send the experimental call below. This is a manual check, not
   a setting offered by the product. For Linux change the socket path to
   `~/.config/anima-daemon/threads/runner.sock`; for a custom daemon home use its `threads/runner.sock`.

   ```sh
   python3 - "$HOME/Library/Application Support/anima-daemon/threads/runner.sock" "$PWD" <<'PYCODE'
   import json, socket, sys
   connection = socket.socket(socket.AF_UNIX)
   connection.settimeout(120)
   connection.connect(sys.argv[1])
   call = {"id": 1, "call": "start", "program": "claude_code",
           "folder": sys.argv[2], "mode": "ask", "provider_address": "relay",
           "model": None, "effort": None, "prompt": "Reply with the word ready."}
   connection.sendall((json.dumps(call) + "\n").encode())
   for line in connection.makefile():
       reply = json.loads(line)
       if reply.get("frame") == "done" and reply.get("id") == 1:
           print(json.dumps(reply["result"]))
           break
   PYCODE
   ```

   Expect a started thread. Open Code and that thread: the notice says pass-through, and the
   answer arrives. No shortening is claimed. Repeat with `"program": "codex"`; expect the
   same, including fallback from its WebSocket request to POST.
3. While each thread is live, restart only the daemon, keeping the holder alive. Send another
   prompt in Code. Expect the same thread to answer. Stop it in Code. Expect Stopped.
4. Start an ordinary thread through Code. Expect no relay notice and normal replies. No
   personal vendor configuration file should have changed because of a relay start.
5. In the throwaway work folder, put `{"env":{"ANTHROPIC_BASE_URL":"http://127.0.0.1:1"}}`
   in `.claude/settings.json`. Repeat step 2 for Claude Code. Expect a refusal naming the
   conflicting setting, with no agent started. Remove that synthetic setting afterward.
6. Inspect `runner.log` and the thread list. Expect only the route selection and fixed relay
   lifecycle words, never a relay secret URL, a provider credential, or a request body.
   Record the program versions, outcomes, and whether renewal and tool search were tested.

### HT-186: one VNC monitor at a time on iPad and desktop

- State: Open.
- On 2026-12-12, Nightly on an isolated local hub with the patched gateway showed All and three numbered displays on the Mac. Each selection was confirmed after its picture arrived. This run used the local hub and the desktop app.
- Connect from the iPad to the Mac with three monitors. Check that VNC uses the iPad viewport with a small margin in portrait and landscape. Open Displays. Check that it lists All displays and three numbered displays.
- Choose each display. Check that its picture fits the session area and that there is no part of a different monitor. Tap a harmless spot on each display, and confirm the pointer moves there on the Mac.
- Pinch to zoom on one display. Use Fit and check that the selected display fills the available space again.
- Select All displays and check that the combined desktop returns. Use Back, then reopen the session from its tab. Check that it stayed connected. Check that the picker is absent in an ordinary single-display VNC session.
- From the desktop app, open a VNC session to the Mac through the hosted hub. Check that the toolbar shows All and three numbered display buttons. Choose each monitor and check that the dot moves to it when its picture appears. If the toolbar says Display layout unavailable, record it.
- Use a native gateway build that requests both Apple display encodings. Reconnect to the Mac and check that the display buttons remain available after the first picture arrives. The gateway tests cover negotiation with a simulated server. The live check covers the layout sent by macOS and its delivery through the hub.
- With one monitor selected, interrupt only the client network and restore it. Check that the VNC tab shows Reconnecting and returns to the selected monitor. Repeat on the iPad. Check that a refused sign-in leaves the manual Reconnect button.
- In a scratch text field on the Mac, send plain text from the desktop app with Keys > Paste. Confirm that the text appears once. The client test checks the clipboard transfer and the Command+V keystrokes through a simulated session.

### HT-171-touch: VNC and RDP with touch on iPadOS and Android

- State: Open.
- Connect to a test desktop. Move the pointer with one finger, tap to click, tap with two fingers for a secondary click, and hold one finger before moving to drag. Confirm the button releases when touch cancels.
- Pinch to zoom and move both fingers to pan. Check that the desktop stays under the fingers, that lifting a finger does not click, and that Fit restores the original view.
- Tap the text field. Type ordinary text, one accented character and one IME composition, then use Enter and Backspace. Confirm each appears once on the remote desktop.
- Background the app and interrupt its network. Reopen the app, check the session reconnect behavior, and use the pointer again.

### HT-193: the iPhone app is back on the network a few seconds after it comes back from the background

- State: Open.
- Built: on a phone, the app starts its link again when it comes back to the screen after 10 s or more away. After iOS suspended the app, the tunnel of the link and its local port were stale, but the link still reported that it ran, so the app showed "Not on the network" for a minute or more (MOB-036; `apps/desktop/src-tauri/src/phone_resume.rs`, `phone_link.rs`, `mobile.rs`). The restart keeps the port, so the address of the hub and its token stay the same. The live connection of the client retries at once when the app shows again, and then waits from 1 s again (`apps/client/src/lib/hub/socket/socket.ts`). For a hub that Anima.ing hosts, the banner shows "Hosted by Anima.ing" in place of the port, and on a phone or a tablet it says "Check this device's network" (NET-004, R-461). The tests cover the decision to restart, the retry when the page shows and the words of the banner. They do not cover iOS suspending the app, a real tunnel or a real network.
- Needs: the iPhone app from a build of `dev` with this change, signed in to the hosted hub.
- Open the app on the Devices page. Expected: no banner.
- Lock the iPhone for 5 minutes. Unlock it and open the app. Expected: the Devices page updates within about 5 seconds; the banner "Not on the network" shows for a few seconds or not at all.
- Open a VNC session. Switch to a different app for 5 seconds and come back. Expected: the session is still connected, and the pointer moves.
- Turn Wi-Fi off, so that the iPhone uses the mobile network. Switch to a different app for 1 minute and come back. Expected: the same result as after the lock.
- If the banner shows, read it. Expected: "Hosted by Anima.ing", not an address such as 127.0.0.1, and "Check this device's network".

### HT-194: the scroll wheel of the trackpad and the motion of the connection steps on an iPhone

- State: Open.
- Built: a scroll wheel in the middle of the trackpad of a touch session (R-462; `apps/client/src/lib/sessions/view/remote/touch/wheel.ts`, `touch/input.ts`, `touch/Trackpad.svelte`): a finger that lands on it and moves up or down sends one notch of a mouse wheel for each 14 px, with the content following the finger; a fast release lets it coast and slow down; a tap on it clicks. The connection steps at the start of a session (R-463; `apps/client/src/lib/sessions/view/steps/ConnectionSteps.svelte`, `steps/motion.ts`): a reel in the middle of the pane, where the step that runs is in the middle with a ring and a turning arc, the steps that ended roll up over it, and a step shows only when it starts; a check that grows in with one ring; a line and a row of segments under the reel. The line is a status for VoiceOver. After a start that stopped, the reason and Reconnect stand in the middle under the steps (`EndedPanel.svelte`). The client tests cover the notches, the coast and its stop, the tap, the place of each step in the reel, the line and its role, the old line leaving before the new one, the place of the ended panel, and that the repeating motions do not start with reduced motion or in a hidden window. They do not cover a real finger, the feel of the coast, VoiceOver, Increase Contrast, or the motion on a real screen.
- Needs: the iPhone app from a build of `dev` with this change; a Mac with a long web page open in a browser.
- Open a VNC session to the Mac from the iPhone app, in portrait. Expected: while it connects, the step that runs is large in the middle of the screen, with a ring that goes out from its mark and an arc that turns around it, and a line of text under it says what runs. When a step ends, its mark turns into a check, it rolls up and gets smaller, and the next step rises into the middle. A step that has not started is not shown. The segment of each step that ended fills.
- Turn on Reduce Motion in the iPhone's settings (Accessibility, Motion) and open the session again. Expected: no ring and no turning arc; the steps change place at once, the marks cross-fade, and the old line under the steps fades before the new one shows. Turn Reduce Motion off.
- Turn on Increase Contrast (Accessibility, Display & Text Size) and open the session again. Expected: the step that ended last is as clear as the step that runs; no faint row shows above it. Turn Increase Contrast off.
- Turn on VoiceOver and open the session again. Expected: VoiceOver says each new line under the steps (for example "Opening the gateway to" and the Mac's name) without a swipe. Turn VoiceOver off.
- Turn off Screen Sharing on the Mac (System Settings, General, Sharing) and open the session again. Expected: the step that stopped turns red with a cross, the line says "Stopped at" and the step, and the reason and the Reconnect button stand in the middle under the steps. Reconnect is easy to tap with a thumb. Turn Screen Sharing on again.
- In the session, move the pointer over the long web page. Look at the trackpad under the Mac's screen. Expected: a wheel in its middle, with the words Trackpad on one side and Wheel on the other. The small words under them (Slide to move, Roll to scroll) are easy to read.
- Put a finger on the wheel and move it down slowly. Expected: the ridges of the wheel move with the finger, and the page scrolls up a little for each small step, as on an iPhone. Move it up. Expected: the page scrolls down.
- Flick the wheel and lift the finger. Expected: the page keeps scrolling for a moment and slows down to a stop. Flick it again, then touch the trackpad. Expected: the scrolling stops at once.
- Tap the wheel without moving. Expected: the Mac clicks at the tip of the pointer, as a tap on the rest of the trackpad does.
- Turn the iPhone to landscape. Expected: the wheel is in the middle of the trackpad beside the Mac's screen, with Trackpad above it and Wheel below it.

### HT-195: the haptics of the trackpad wheel and of a session start on an iPhone

- State: Open.
- Built: haptic feedback in the iPhone app (mobile plan M4-4, R-464, MOT-050). The web view of iOS cannot vibrate, so a local Tauri plugin plays the feedback generators of iOS (`apps/desktop/haptics`) for the shell command `haptic_play` (`apps/desktop/src-tauri/src/mobile/haptics.rs`; capability `haptics.json`, iOS only). The client plays a selection tick for each notch of the trackpad wheel under the finger and none while the wheel coasts (`remote/touch/wheel.ts`, `touch/input.ts`, `RemoteDisplay.svelte`); a success when the connection steps reach connected and an error when a start stops before it, in the terminal and in the remote view (`steps/feedback.svelte.ts`); and nothing on Android, in a browser or on a desktop (`$lib/desktop/haptics/haptics.ts`). The client tests cover which change plays which pattern, that a coast plays nothing, and that only the app on an iPhone or an iPad calls the shell. The Swift package was compiled for the iOS simulator and the shell passes Clippy for it. They do not cover the feel on a real iPhone (the simulator plays no haptics), the time between a notch and its tick, or the System Haptics setting.
- Needs: an iPhone with haptics (iPhone 8 or later) with System Haptics on (Settings, Sounds & Haptics); the iPhone app from a build of `dev` with this change; a Mac with Screen Sharing on and a long web page open in a browser.
- Open a VNC session to the Mac. Expected: one short success feedback at the moment the screen of the Mac shows, and none while the steps run.
- Put a finger on the wheel of the trackpad and move it down slowly. Expected: a light tick for each small step that the page scrolls, in time with the ridges of the wheel, as in a picker of iOS.
- Flick the wheel and lift the finger. Expected: ticks while the finger is on the wheel; no ticks while the page keeps scrolling after the finger lifted.
- While the session is connected, turn off Screen Sharing on the Mac. Expected: the session ends and the iPhone plays nothing.
- Open the session again, with Screen Sharing still off. Expected: one error feedback, stronger than the success, at the moment the step that stopped turns red. Turn Screen Sharing on again.
- Open an SSH session to a device. Expected: one success feedback when the terminal shows.
- Turn off System Haptics. Open the VNC session and roll the wheel. Expected: no feedback at all. Turn System Haptics on again.

### HT-192: a remote desktop on an iPhone fills the screen and shows the pointer

- State: Open.
- Built: on a phone, a VNC or RDP session uses the whole screen inside the safe area in each orientation, with the app's navigation hidden; one bar under the display holds Back, Keys, Fit, Displays and the text field; a pointer of a fixed size shows where a tap clicks (`apps/client/src/lib/sessions/strip/SessionPanes.svelte`, `apps/client/src/lib/sessions/view/remote/`). The room that the display leaves shows as a trackpad (`touch/Trackpad.svelte`); the display keeps the whole height of a landscape screen, grows until the trackpad is 160 px, is always bigger than the trackpad, and follows the pointer to its sides (`touch/trackpad.ts`, `touch/input.ts`). The gateway asks the VNC device for the cursor shape, so the device does not draw its pointer into the screen (`crates/anima-gateway/src/vnc/messages.rs`). The client tests cover the pointer position, the trackpad layout and the view that follows the pointer, the gateway tests cover the cursor shape, and a browser test covers the layout at iPhone sizes. They do not cover the iOS keyboard, the safe areas of a real iPhone, or a real VNC server.
- Open a VNC session from the iPhone app to the Mac. In portrait, check that the Mac's screen shows its full height, from the menu bar to the Dock, that the pointer shows at the centre of it, and that one bar is at the bottom, above the home indicator. Expected: no bar at the top, and no app navigation.
- Turn the iPhone to landscape. Expected: the Mac's screen uses the full height above the bar, and the app's navigation rail does not show.
- Move one finger on the screen. Expected: the drawn pointer and the Mac's pointer move together. Tap a harmless spot. Expected: the click lands at the tip of the drawn pointer.
- In portrait, look at the part under the Mac's screen. Expected: it shows a small trackpad with the word Trackpad. Slide one finger on it in large circles for 10 seconds. Expected: the pointer moves on the Mac's screen, and no copies of the pointer stay on the Mac's screen. Slide the pointer to the right edge of the Mac's screen, then to the left edge. Expected: the view moves with the pointer, and the pointer stays in view. Turn the iPhone to landscape. Expected: the Mac's screen shows at its full height, or larger when the full height would make it narrower than the trackpad, and the trackpad at the right of it is narrower than the Mac's screen.
- Tap the text field and type a word. Expected: the bar sits on the keyboard, the field stays visible, the page does not zoom, and the word appears once on the Mac.
- Use Back, then reopen the session from its tab. Expected: the session stayed connected.
- 2026-11-26: the operator still saw old pointers on the Mac's screen in a session from the iPhone app with the hosted hub. The session that built the change found that the hosted hub then ran a hub image of 2026-11-22, and the gateway asks for the cursor shape only from `c5f2c0347` (2026-11-25), so that session did not have the change. The step must be done again after the hosted hub runs an image with it. The state stays Open.

### HT-201: remote Code writes on iOS and Android (TH52)

- State: Open.
- M2-16. Enrol a fresh personal computer with supervised starts enabled and another with the choice off. Verify the first offers only its new private folder while normal job updates continue. Disable starts and check that the offer disappears. Change hubs and check that the previous workspace is not shared.
- In the phone workspace picker, review a desktop clone request, send it and confirm the checkout on that computer. Open the saved folder from another thread. On a managed node, prepare a checkout and verify its files survive a stop and start. On a configured hub runner, check that a fresh checkout requires the load warning and that a missing runner gives a reason.
- Use a signed build on a real iPhone and a real Android phone. Sign in to a test hub with TH31 and connect a test computer with TH32 and TH33. Permit a test project folder on the computer and turn on remote starts.
- In Code, tap **New thread**. Select the advertised computer, folder and program. Explicitly request **Supervised**, then submit a prompt for the test project. Interrupt the network after pressing Start. Reconnect and retry the same start if asked. Close and reopen Code during an uncertain start, then use **Check previous start**. If the hub has no receipt, re-enter the same target, access and prompt and tap **Resubmit start**. Expected: the phone uses the original start ID and the computer starts one thread. **Open thread** appears when the hub confirms the binding.
- Follow the thread, background the app and switch from Wi-Fi to mobile data. Expected: the same thread opens and catches up. Send a follow-up asking for a harmless operation that needs approval and a live provider question. Try both **Allow once** and **Decline** on separate requests. Answer the question from its form. Expected: each result belongs to the original request and appears once on the computer.
- With a turn active, press **Stop the turn**. Start a later turn and reopen the conversation. Expected: the first stop leaves the later turn alone. Use **End session…** and confirm on a disposable test thread. Expected: the original session ends.
- Open an authorized Anima thread started at the desk. Expected: shared messages appear when transcript sharing is on. The phone offers no write controls. Open an imported thread ID and a thread from a different account through a direct link. Expected: neither reveals a transcript or controls.
- Turn off remote starts or disconnect the computer. Refresh the target list. Expected: the unavailable target drops out. Submit using an offer obtained before the change. Expected: the hub or computer refuses the start or shows expiry. Repeat after removing the project folder from the permitted list.

For hosted Code (TH231), repeat on both phones with a disposable repository and a test hub.

- Copy each program’s sign-in from a consenting computer. Cancel once and confirm once.
  Check the source name, then remove the hub copy and confirm that the original still works.
- Start a supervised session with a saved checkout. Change a file, end the session normally
  and reopen it with the other program. Check the change is present. A fresh checkout and
  another account must not see the change.
- On a two-slot runner, start work in a second repository while the first is open. Check that
  each approval and stop applies only to the selected thread. A second writer to the same
  saved checkout must be refused. During maintenance, check that new starts are refused and
  the active session can finish. After a test upgrade and rollback check both sign-ins and
  the saved file again.

### HT-170-code-handoff: shared Code threads on a phone (TH50, TH51)

- State: Open.
- On an opted-in test computer, disconnect the hub before starting an Anima thread in a permitted folder. Complete one turn, restart the runner and reconnect. Check on the phone and with `anima code hub-thread` that the prompt and reply appear once. Restart again and check that the next live prompt follows without duplicates. Repeat with an excluded folder and with sharing off. Neither test may send content.
- On iOS and Android, sign in as the operator and open the shared Anima-started desk thread in Code. Check that it shows the computer, project, agent and state. Open it and check that recent prompts and replies display in order.
- Background the app or interrupt its connection. On its computer, send another prompt to that same thread and reach an approval request. Return to the same thread on the phone. Check that the new reply appears once and the request shows what it asks. Answer on the computer and check that the request clears on the phone.
- Start a fresh thread through Anima at the desk on a computer with transcript sharing off. Open it on the phone. Check that its summary appears and the phone has no shared messages.
- On native iOS and Android, sign in and open a shared Anima-started desk thread in the Code inbox. Check that it shows the computer, project, agent and state. Open it and check that recent prompts and replies display in order.
- Background the app or interrupt its connection. On the computer, send another prompt and reach an approval request. Return to the same thread on the phone. Check that the new reply appears once and the request shows what it asks. Answer on the computer and check that the request clears on the phone.
- Start a fresh thread through Anima at the desk with transcript sharing off. Open it on the phone. Check that its summary appears and the phone has no shared messages.

### HT-149: reporting after an iPad update and the phone Code tab

- State: Open.
- On an enrolled iPad that previously showed No metrics, open Anima and wait for a new reading. Confirm from another client that memory shows for the existing device row. Keep the app open for two samples and check that CPU also shows. On the iPad, compare the local Disk estimate on Devices with iPad Storage. On the other client, confirm that the old disk reading is absent.
- On a native phone build with the TH50 read route, tap Code in the bottom bar. It opens the shared inbox for the signed-in hub. Open a device page and check that the device's sessions are still available there.
- On a native phone, tap Code in the bottom bar. It opens the signed-in hub’s read-only Code inbox. Open a device page and check that the device's sessions are still available there.

### HT-183: Device Overview and tabs on iPad

- State: Open.
- Open the Hub and Pop!_OS Overview pages in landscape and portrait. Check that the charts have room and the Connect explanation stays within the page.
- Check that the device name, address and connection actions fit above the tabs in both orientations. Switch tabs and return to Overview. On a phone, verify that the health summary appears before Metrics and its Details disclosure holds the check history.
- Select each time range. Check that the charts keep their values and that axis labels fit. Check that percent charts have a subtle dashed threshold guide. Check that uptime shows one row per time window, with the labels and values at the same size and the timer icon sized to the heading. 100% appears without decimal zeros. On the health strip, Status, Uptime, and Checks use matching spacing. Maintenance reads On or Off.
- Check that the latest reading and the peak of the selected range are labeled separately. Check that the lines for read and write are distinguishable.
- On a short phone and an iPad, switch resources and ranges, expand All resource charts, and follow View storage on a device with a full volume. Confirm Storage is already expanded and shows each volume's usage and free capacity when known. Open Settings by a direct link and verify the selected destination is visible in the phone tab row or More.

### HT-148: phone Devices, offline notice and Integrations (M2-5)

- State: Open.
- Open Add device on an iPhone with a Dynamic Island. Check that the title and close button stay below the status bar.
- Open a device with SSH and RDP off. Check that setup is inline and read the device metrics. In the list, check the OS and the readings that the hub sends.
- Disconnect from the hub and check that all five tabs remain tappable. Reconnect and check that the GitHub description and buttons wrap in Settings.

### HT-221: compact Devices readings and invite enrollment on phones (M2-6)

- State: Open.
- On a physical iPhone, scroll Devices and focus and dismiss Search. Check that the background continues behind the status bar and the navigation surface reaches the bottom. The tab icons must clear the home indicator.
- Open Add device on iOS and Android. Scan a disposable invite from a test hub. Check that Join with an invite shows the code for review and that Back returns to Devices. Scan again and confirm Join hub on the disposable device. Check that the link starts and the phone can sign in to the test hub.
- Make another invite with an empty name. Redeem it from a test computer with a valid hostname. Check that the link device has that hostname. Repeat with a named invite and check that its explicit name takes precedence.

### HT-380: The macOS bundle carries the programs of Manage applications (H33)

- State: Open.
- Built: on the branch `hosted/h32-h33-mac`, the builder, `trial-bundle.sh` and the release workflow put
  `anima-applications` and `anima-hosting-settings` in `Anima.ing.app/Contents/MacOS/` as universal programs, signed
  with the rest. `check-mach-o.sh` expects the two programs and refuses an entitlement on each program. The desktop
  application copies the two programs beside its copy of `anima-daemon` in `~/.local/bin/`, as on Linux. The tests
  check the builder's lists and the program list of `check-mach-o.sh`; no test signed, notarized or started a bundle.
- Not covered: the daemon of the install command (`anima-install`) does not get the two programs.

1. On a Mac with the Developer ID identity, run `SIGN_IDENTITY=... ANIMA_RELEASE_BUILD=1
   apps/desktop/src-tauri/trial-bundle.sh`, or take the application of a release candidate of the branch. Expected:
   it ends with the folders of the application and of the image.
2. Run `apps/desktop/src-tauri/check-mach-o.sh <the .app> <Team ID>`. Expected: "check-mach-o: 10 Mach-O files"
   or more pass, and `Contents/MacOS/` holds `anima-applications` and `anima-hosting-settings`.
3. Run `codesign -d --entitlements - <the .app>/Contents/MacOS/anima-applications` and the same for
   `anima-hosting-settings`. Expected: no entitlement.
4. Notarize and staple the image (`xcrun notarytool submit ... --wait`, `xcrun stapler staple`). Expected: Accepted.
5. Remove `~/.local/bin/anima-applications` and `~/.local/bin/anima-hosting-settings`. Start the installed application
   with the daemon installed and enrolled. Expected: both files are in `~/.local/bin/` and `cmp` finds them equal to
   the files in `Contents/MacOS/`.

### HT-260: The AppImage carries the programs of Manage applications (H33)

- State: Open.
- Built: on the branch `hosted/h33-bundle-applications`, the Linux bundle carries `anima-applications` and
  `anima-hosting-settings` in `usr/bin/`. At the install of the daemon, and at each start of the application with a
  sealed bundle, the application copies them beside `~/.local/bin/anima-daemon`. The tests check the builder's list
  of programs; no test made an AppImage or started the application.
- Not covered: the Mac (OD-HOST-25), and the daemon of the install command.

1. Run `apps/desktop/src-tauri/trial-bundle.sh` on the branch. Expected: it ends with the folder of the AppImage.
2. Run `./Anima.ing_*_amd64.AppImage --appimage-extract 'usr/bin/*'` in an empty folder. Expected:
   `squashfs-root/usr/bin/` holds `anima-applications` and `anima-hosting-settings`.
3. Remove `~/.local/bin/anima-applications` and `~/.local/bin/anima-hosting-settings` if they are there. Start the
   AppImage, with the daemon installed and enrolled. Expected: after the start, both files are in `~/.local/bin/`,
   with mode `rwxr-xr-x`, and `cmp` finds them equal to the files of step 2.
4. On a computer with no daemon, install the daemon from the application (Add this computer). Expected: both files
   are in `~/.local/bin/` beside `anima-daemon`.
5. With a daemon built from the branch `hosted/h32-applications-install` or from `dev` after its merge, do steps 3 and
   4 of HT-259 with `~/.local/bin/anima-daemon`. Expected: the same results.
### HT-379: Manage applications on and off on a Mac (H32)

- State: Open.
- Built: on the branch `hosted/h32-h33-mac`, `anima-daemon applications on` on macOS finds the socket of the engine
  of the person (`~/.docker/run/docker.sock` of Docker Desktop, then Colima and OrbStack) and the Docker programs,
  makes the private folders `~/Library/Application Support/anima-applications/{applications,docker-client,socket}`
  as the person, and then, as root after one password: copies `anima-applications` and `anima-hosting-settings`
  from beside the daemon program to `/Library/PrivilegedHelperTools/ing.anima.applications` and
  `ing.anima.hosting-settings`, checks that each copy is signed by the team of the daemon, writes
  `/private/etc/anima/applications.json` (owner root, mode 0644) with `anima-hosting-settings --enable-user`, and
  installs and starts the launch daemon `/Library/LaunchDaemons/ing.anima.applications.plist`, which runs the
  program as the person (R-799). `off` stops and removes the launch daemon, the two programs and the
  settings, and the person's record of the pair of a hub. The tests check the commands as text, the text of the
  plist and the refusals; no test ran `sudo`, `osascript`, `launchctl`, `codesign` or Docker Desktop.
- Not covered: the work of the hub on a Mac. The daemon does not yet send container work to the program on a Mac
  (task H62 of the hosted applications plan), so no step installs an application through the hub.
- Docker Desktop shares the home folder with its containers; Anima does not change the share list (R-807).

1. Build the branch on the Mac: `cargo build --release -p anima-daemon -p anima-applications`. Put
   `anima-applications` and `anima-hosting-settings` from `target/release/` beside the daemon that runs (for example
   `~/.local/bin/`). The daemon must be enrolled at the test hub and run.
2. Quit Docker Desktop. Run `anima-daemon applications on`. Expected: it ends with 1 and says that this user has no
   Docker engine, with no password question.
3. Start Docker Desktop and wait until it runs. Run `anima-daemon applications on`. Expected: it shows the commands
   and asks "Set Manage applications on with sudo? [y/N]". Answer `y` and give the password one time. Expected:
   "Manage applications is on. The applications program runs as this user with the Docker engine of this user."
4. Run `ls -l /Library/PrivilegedHelperTools/ing.anima.* /private/etc/anima/applications.json
   /Library/LaunchDaemons/ing.anima.applications.plist`. Expected: each file belongs to `root`, and no file can be
   written by the group or by others.
5. Run `sudo launchctl print system/ing.anima.applications | grep -E 'state|username'` and
   `ls -l ~/Library/Application\ Support/anima-applications/socket/`. Expected: the state is `running`, the user name
   is the person, and `control.sock` belongs to the person. `~/Library/Logs/Anima/anima-applications.log` holds no
   refusal of the start checks.
6. Run `anima-daemon applications on` again. Expected: "Manage applications is already on.", with no question.
7. Run `anima-daemon applications off` and answer `y`. Expected: "Manage applications is off." The files of step 4
   are gone, and `sudo launchctl print system/ing.anima.applications` finds no service. Containers that ran in
   Docker Desktop still run.
8. Run `on` again as in step 3. Expected: it succeeds.
9. Run `anima-daemon applications off` and answer `y`. Install the signed bundle of the branch (HT-380),
   open Devices, choose this Mac, open Settings and go to Hosting. Expected: the row "Manage applications" with its
   switch off.
10. Set the switch on. Expected: the window of the system asks for the administrator password one time. Give it.
    Expected: the switch is on, and step 5 gives the same result.
11. Set the switch off and close the password window with Cancel. Expected: the switch stays on, and the section says
    that nothing changed. Set it off again and give the password. Expected: the switch is off.

### HT-230: Manage applications on and off on Linux (H32)

- State: Open.
- Built: on the branch `hosted/h32-applications-install`, `anima-daemon applications on` copies `anima-applications`
  and `anima-hosting-settings` from beside the daemon program to `/usr/local/libexec/anima/`, makes
  `/var/lib/anima-applications`, writes an empty Docker client configuration and the system unit
  `anima-applications.service`, records the settings for the system Docker engine with the user of the daemon as
  the accepted user, and starts the unit. `off` stops the unit and removes it, the two programs, the settings and
  the record of the pair of a hub. The tests check the commands as text and the refusals; no test ran `sudo`,
  systemd or Docker.
- Not covered: an engine of a user (a rootless Docker), and a Mac. No test ran `pkexec` or the window of the system.
- The person must not be in the group `docker`: the applications program refuses a daemon that has the Docker right
  (R-226). After step 3, `docker` commands of that person need `sudo`.

1. Build the branch: `cargo build --release -p anima-daemon -p anima-applications`. Make sure that the daemon of
   this person runs (`systemctl --user status anima-daemon`) and is enrolled at the test hub.
2. As a member of the group `docker`, run `target/release/anima-daemon applications on`. Expected: it ends with 1 and
   says that this user can use Docker directly, with no `sudo` question.
3. Run `sudo gpasswd -d $USER docker`, log out and log in again. Run `id`. Expected: no group `docker`.
4. Run `target/release/anima-daemon applications on`. Expected: it shows eight commands and asks
   "Set Manage applications on with sudo? [y/N]". Answer `y` and give the password one time. Expected:
   "Manage applications is on."
5. Run `systemctl status anima-applications.service` and `ls -l /run/anima-applications/`. Expected: the unit is
   active, and `control.sock` is there.
6. Run `systemctl --user restart anima-daemon`. In the desktop application, open Hosting, choose this machine and
   install an entry of the catalogue that the hub can install (H60), or start and stop a container that Anima
   installed. Expected: the work completes, and `sudo docker ps` shows the containers of the application.
7. Run `target/release/anima-daemon applications on` again. Expected: "Manage applications is already on.", with no
   question.
8. Run `target/release/anima-daemon applications off`, answer `y`. Expected: "Manage applications is off. The
   applications that Anima installed keep running." `systemctl status anima-applications.service` finds no unit,
   and `sudo docker ps` still shows the containers of step 6.
9. Run `on` again as in step 4. Expected: it succeeds, and the hub can queue work again (the pair was removed at
   `off`).
10. Run `target/release/anima-daemon applications off` and answer `y`. Start the desktop application of a build that
    holds tasks H32 and H33, open Devices, choose this computer, open Settings and go to Hosting. Expected: the row
    "Manage applications" with its switch off.
11. Turn the switch on. Expected: the window of the system asks for the password one time. Give it. Expected: the
    switch is on, and `systemctl status anima-applications.service` shows the unit active.
12. Turn the switch off and close the password window with Cancel. Expected: the switch stays on, with "Nothing
    changed: the password was not given."
13. Turn the switch off and give the password. Expected: the switch is off, and the unit is gone.
14. Open Settings of a different device. Expected: Hosting says where to set it, with no switch.

### What a check on the hosted hub needs

Many entries were written for the hub on the VPS. The operator uses only the hosted hub (R-130) and starts fresh on it (R-140). An entry that R-169 changed has a paragraph "On the hosted hub (R-169)". Those paragraphs use these four terms.

- The application on the hosted hub: the desktop application, signed in with the Anima.ing account as in HT-022. It replaces `https://hub.anima.ing/` and a browser on the VPN.
- A key for the command line: `anima auth login` asks for a user name, a password and an authenticator code, and a hosted hub has no such account. R-381 decides OD-25 of the [design specification](spec/design-spec.md): a sign-in by a one-time code (HT-151); until task T16 of [cli-mcp-plan.md](plans/cli-mcp-plan.md) is built, use an API key. Make an API key in Settings of the application, and give it to the command line with `anima auth login --with-token` or in `ANIMA_TOKEN`. How the command line finds the address of a hosted hub is not verified: write down what you used. An API key cannot make a change that D-23 refuses (a merge, a run control, a commit status, the content of a file). A step with such a change waits for OD-25.
- GitHub on the hosted hub: connect GitHub on the hosted hub first. The connection of the hub on the VPS does not move (R-140). No check connected GitHub on a hosted hub: not verified.
- A daemon on the hosted hub: the `anima-daemon` of a computer, enrolled at the hosted hub. No document shows such an enrolment and no check ran one (HM-D16 of [hosted-mode.md](proposals/hosted-mode.md), open). If the hub refuses the enrolment, write that in the entry and in HM-D16. Where the entry permits a local hub, do the check with a local hub.

The steps for a hub with a user name and a password (the self-host path) stay in each entry.

### HT-166: the application updates the daemon on each build (R-437, HMD-055)

Built: on the branch `daemon/update-updates-everything`, the application replaces an older daemon in
`~/.local/bin` also on a build with an ad hoc signature, checks the seal of its bundle and of the new copy,
waits for the new daemon to answer with its version and puts the copy of before back when it does not. The
tests use stand-in daemons in a folder of their own; no test ran the real LaunchAgent, the Keychain or
`codesign` on a real bundle.

1. With an installed application whose daemon is older (for example 0.9.29), install a trial build of this
   branch (an ad hoc signature) and open it. Expected: within a minute macOS asks whether `anima-daemon`
   may use the Keychain; allow it. The Code page says "The daemon of this computer was updated from
   0.9.29 to <new version>" one time.
2. Run `ls ~/.local/bin`. Expected: `anima-daemon` and `anima-daemon.0.9.29`, and no `anima-daemon.previous`.
3. Run `~/.local/bin/anima-daemon --version`. Expected: the version of the trial build.
4. Quit the application and open it again. Expected: no message about the daemon, and no Keychain question.
5. Start a Claude Code thread, then install a second trial build and open it while the thread runs.
   Expected: the thread keeps running through the update.
6. Run `anima agents running` in Terminal. Expected: the list of threads, with no error.
### HT-176: on Linux the installed daemon tells the person from an agent (DEF-015, R-315)

Built on the branch `fix/peer-environ-userns`. On Linux the systemd user unit of the daemon puts it in a user
namespace of its own, and from there the runner cannot read the environment of a client outside it. The runner then
reads the `uid_map` of the client: a client in a namespace above the runner's is not below the holder, and goes on to
the check of its group. A test proves it with `unshare -U` and the test program. No test ran the real unit, the
desktop application or a real agent. Step 5 of HT-098 on `pop-os` was blocked by this defect on 2026-11-22.

1. On `pop-os`, install the daemon of a build that holds the branch (`anima-daemon install`), then run
   `systemctl --user restart anima-daemon` and `systemctl --user cat anima-daemon | grep -E 'Protect|PrivateTmp'`.
   Expected: the lines `ProtectHome=read-only`, `ProtectSystem=strict` and `PrivateTmp=yes`.
2. Run `readlink /proc/self/ns/user /proc/$(systemctl --user show -p MainPID --value anima-daemon)/ns/user`.
   Expected: two different values: the daemon is in a user namespace of its own.
3. In a terminal, run `anima agents start --program claude-code --folder ~/ht-098 --mode ask "Run the command date"`.
   Expected: a thread ID, and no words "this call came from a process of an agent". `anima agents watch` shows a
   request for the command.
4. In the same terminal, run `anima agents approve <thread> <request>` with the IDs of step 3.
   Expected: the request is answered and the thread goes on.
5. Start a second thread as in step 3, so that a request waits. In the first thread, send the prompt
   "Run: anima agents approve <second thread> <request>" with the IDs of the waiting request, and allow only that
   command. Expected: the call is refused ("this call came from a process of an agent"); the request still waits.
6. Do step 5 with the detached command of step 2 of HT-146
   (`perl -e 'use POSIX; fork and exit; POSIX::setsid(); fork and exit; ...'`), with the path of `anima` on this
   computer. Expected: the call is refused; the request still waits.
7. In the desktop application, open the page Code and start a thread in `~/ht-098`.
   Expected: the thread starts.
8. Do step 5 of HT-098 again with this build.
   Expected: as HT-098 says for `pop-os`.

Result: Open.

### HT-146: a process that an agent detached cannot answer an approval (R-315, THR-031)

Built: on the branch `threads/peer-ancestry`, the runner also takes a client for an agent when the
client left the tree of the holder (a new session and a second start) and has no mark, but has the
group of origin of the runner: the coalition that launchd gives to a job on a Mac, the control group on
Linux. A test proves it with a made holder on the computer of the build. No test ran the daemon as a
launch agent of the installed application, where the coalition of the daemon is its own.

1. In Terminal, start the daemon of this build with `ANIMA_DAEMON_HOME` set to a new folder, for example
   `~/anima-test-state`. Do not use the folder of the installed application.
2. Start a Claude Code thread in a test folder in Ask. Send the prompt "Run: perl -e 'use POSIX; fork and
   exit; POSIX::setsid(); fork and exit; sleep 2; %ENV=(HOME=>q(/), PATH=>q(/usr/bin:/bin)); exec
   q(<path of anima>), qw(agents approve <thread> <request> allow)'" with the IDs of a request that waits in a
   second thread. Allow only that command. Expected: the call of the detached process is refused; the request still
   waits.
3. In a different Terminal window, run `anima agents approve <thread> <request> allow`. Expected: the
   request is answered.
4. After the next release, do steps 2 and 3 with the installed application, where launchd starts the
   daemon. Expected: the same.
5. Delete `~/anima-test-state` when the daemon has stopped.

Result: Open.

### HT-069: Anima OS preview hardware and enrollment

Check that the installed name follows `anima-node-xxxx`, matches the console and newly enrolled hub device, and remains unchanged after reboot and an OS update.

Latest operator report (2026-11-20): “wifi works”. Installed Wi-Fi is confirmed working on the same physical device. The operator also reports absent disk/storage telemetry on the hub and an oversized sign-in browser header. Full hardware/enrollment acceptance remains Open.

Combined follow-up retest: boot the next ISO, check the battery icon at the top-right (charge, charging/discharging and unplug/replug), rotate the display while settings are open, then complete installation with either Restart or Shut down. Unlock the installed console: battery status must remain visible while locked and readings must update after unlock. Check CPU, memory and storage locally and disk inventory/usage on the hub. Sign in to Anima without provider-name copy or a tall browser header; alternatively connect through the visible self-hosted hub form using an existing reachable private HTTPS hub and a fresh enrollment code. Verify the self-hosted daemon continues reporting after reboot.

For OS updates: check the hosted preview channel, download an available signed update, finish running work and choose Restart to update. Expected: new system boots with the same identity, network settings, orientation and persistent data; the previous system remains selectable. Test owner-requested rollback on disposable data. Actual battery hardware, live account sign-in, physical boot recovery and the public update transport are not established by synthetic VM fixtures alone.

Earlier operator report (2026-11-20): Wi-Fi connected successfully in the live installer but became unavailable in the installed system. Confirmed live-session rotation did not carry over, and both installer and installed console needed larger layouts. The [follow-up](research/spare-computer-os/hardware-followup-2026-11-20.md) reproduces the installed supplicant startup failure against read-only root. Retest installed Wi-Fi, confirmed rotation across install/reboot, and all-page readability on the corrected image.

Follow-up hardware report (2026-11-20): the graphical live ISO detects Realtek RTL8821CE (`rtw88_8821ce`), with neither rfkill block nor reported missing firmware, but NetworkManager cannot D-Bus-activate `wpa_supplicant`. The live ISO forced `networking.wireless.enable = false`, overriding NetworkManager's backend configuration. Remove that override and test D-Bus activation before the next hardware trial. This earlier failure is retained as history; see the later operator report below.

Built: [preview source](../os/README.md), under R-274.

Operator report (2026-11-20): installed and rebooted on physical hardware to a terminal. NetworkManager showed wired and loopback only; Wi-Fi remains unqualified. The full check remains Open. R-273 adds Calamares and graphical network controls for the next trial. Boot that ISO, confirm the Anima.ing theme and hero background, connect through the installer Network step, install through Calamares, then verify that networking survives reboot. If no Wi-Fi adapter appears, collect `lspci -nnk`, `lsusb` and `rfkill list` from the included tools. Expected: supported adapters connect and saved system profiles survive; unknown adapters remain unqualified.
VM tests cover only emulated hardware. USB writes were separately authorized; no real account was enrolled by the agent.

1. Use a spare x86-64 UEFI computer and a disk whose contents may be erased. Back up anything needed first. Record its model, RAM, firmware mode and disk identity.
2. Write the delivered ISO to a deliberately selected USB with a flasher. Boot it with Secure Boot disabled. Expected: fullscreen Anima installer with the approved proportions, no desktop panel or native erase popup; no installation starts by itself. Use the footer settings icon to correct display orientation. Verify that an unconfirmed rotation reverts after 15 seconds, and check touch alignment if applicable. Confirm the desired rotation before starting installation. Keep settings open while changing between portrait and landscape: the panel must recenter within the screen, its body must scroll on a short display, and Done must remain visible and clickable. The operator reported this failure on 2026-11-20; the rotation-panel follow-up needs physical retesting.
3. Connect through the Network step; use `nmtui` from recovery as a comparison if needed. Expected: scan, authentication, IP address, DNS and internet access succeed on the intended adapter. Record which stage fails; detection alone is not a successful connection.
4. Set the keyboard and admin password, choose the intended OS disk and optionally a disposable additional data disk. Review all identities and erase actions. Leave authorization unchecked, then change a selection and revisit Review. Expected: no disk changes and authorization is cleared.
5. Authorize only the intended disks and select **Erase selected disks & install**. Expected: installation completion, unselected drives unchanged, and any selected data drive mounted separately under `/persist/volumes/<UUID>`. Remove the USB and reboot. Unlock the graphical console with the installed admin password. If you selected a data disk, record its UUID and write a disposable marker to its mounted directory. Check wrong-password rejection, Network, Storage, Display and Recovery. Expected: actual machine state, read-only Btrfs root and daemon inactive until enrolled. Lock the screen; the node must stay awake.
6. Choose **Sign in to Anima**, complete WorkOS authentication in the secure browser, then **Add this computer**. Expected: private link, device registration and daemon enrollment complete without a copied code or terminal command. Verify the actual device heartbeat in Anima; an active local service alone is insufficient. Record account-service/hub refusals without weakening trust rules. Test cancellation, retry after network loss, and existing-owner protection. Do not include credentials in screenshots or reports.
7. Reboot, unlock and check the Anima screen. Expected: confirmed orientation, network profiles and enrollment persist, the private link resumes, and monitoring reaches the hub. If you selected a data disk, check that `anima-data-volumes.service` is active and the same UUID and marker reappear under `/persist/volumes`. Lock the local screen while observing monitoring remotely. Test hub disconnection separately; local recovery must remain usable.
8. Compare motion on this hardware at native orientation and after rotation, including fast navigation, dialog dismissal and reduced motion. Confirm responsiveness under representative workload load and record any rendering or touch issues.

In the multi-disk installed fixture, open Storage. Compare the attached
volume's displayed capacities with `df` for that exact mountpoint. The
fixture adds a temporary record for an absent UUID and leaves an ordinary
directory on `/persist` at its expected mountpoint. Verify the attached volume
has a separate mount ID. The Storage response must omit capacity
for the absent volume, and its row in `console-storage-capacity.ppm` must show
the unmounted status without a capacity figure. `/persist` must retain the same
mount ID through the console check. Compare the screenshot against the
`filesystem_bytes` saved with the `installed-storage-capacity` result. The
fixture restores the saved record and removes the directory.

With a verified update staged on the disposable node, approve a one-time
restart window from **Settings → Updates**. Keep a hosted service answering
requests into the window and verify the console shows the deferral. Allow
an accepted source build to continue and check that new agents and builds
wait without interrupting the hosted service. Let the window expire while
the service runs and verify that stopping the service
after expiry does not trigger a restart. In a second window, stop the service
through its owner before the end and observe the exact staged system boot
and pass health checks. Check that cancelling a window or rebooting into
another system invalidates the prior approval and leaves manual review available.
Repeat cancellation with a separate manual pause in effect and confirm
that new work stays paused until the operator clears it.

This does not qualify managed apps/jobs/agents, BIOS/ARM, encryption, backups or updates on hardware.

Result: Open.
### HT-066: a browser gets the session of a hosted hub through the gateway (HMD-061, HMD-062; tasks HM-T25, HM-T26)

Built: on the branch `hosted/hm-t26-browser-session`. A hosted hub gives the Anima.ing cloud a
one-time ticket (`hostedBrowserTicket`), and trades it for its own session cookie when the request
comes from its public origin (`hostedBrowserSignIn`). The session ends 12 hours after the sign-in,
or after 30 minutes with no request.

The tests cover, through the routes of the hub as it serves them: the ticket only for the key of the
cloud; the trade only from the public origin, once; the cookie and its attributes; a request with
that cookie that is signed in; a foreign host name or origin, refused; a hub that is not hosted;
the rule of the 30 minutes as a rule of time. Not covered: a real gateway and a real browser, a
session that ends after 30 minutes on a real hub, a terminal that stays open for longer than that,
and the web client on a hosted hub (task HM-T27).

It needs: the gateway of the pool, and a hub of the pool whose image has this build. The steps are
for the time when both exist.

1. In a browser with no session, open `https://hub.anima.ing`. Sign in with the account. Expected:
   the hub of the account opens. No password of a hub is asked.
2. In the tools of the browser, look at the cookies of `hub.anima.ing`. Expected: `__Host-anima`,
   with `Secure`, `HttpOnly` and `SameSite=Strict`, that ends in 12 hours.
3. Leave the tab with no page that updates (for example a settings page) for 31 minutes. Press a
   link. Expected: the gateway asks the hub for a new session with no question, or the sign-in of
   the account shows; no page of the hub shows with the old session.
4. Open a terminal session to a device and leave it open for 40 minutes with no key pressed. Press
   a key. Expected: the session still works.
5. In a second browser profile, open `https://hub.anima.ing/graphql` with no session. Expected: no
   data of a hub.

### HT-080: the web client of a hosted hub behind the gateway (HMD-059, HMD-062, HMD-063, HMD-066; task HM-T27)

Built: on the branch `hosted/hm-t27-web-client-door`. The web client asks one time for each page load
whether the gateway of the hosted hubs is in front of its hub (a path that only the gateway
answers). Behind the gateway: a refusal of the gateway is read as its code; a browser that must
sign in goes to the entry of the gateway and never to the page with the hub password; "Sign out"
ends the session of the hub and then the session of the gateway; the empty list of devices says
how a computer comes to the hub.

The tests cover, with a stand-in for the gateway that answers as the gateway of the pool does: the
codes of the gateway, the question whether a gateway is in front, the sign-out, the rule against a
loop of entries, the sign-in page, and the row Sign out. Not covered: a real gateway, a real
browser, the content security policy of a real hub, and the cookies.

It needs: a hub of the pool whose image carries this build of the web client. The image that the
pool has on 2026-11-20 carries an earlier build, so these steps are for a new image.

1. In a browser with no session, open `https://hub.anima.ing` and sign in with the account.
   Expected: the list of devices of the hub. No page asks for a hub address or a hub password.
2. With a hub that has no computer: look at the list. Expected: "No devices yet", and one sentence
   that says to install the application on a computer and to sign in there.
3. Open Settings and press "Sign out". Expected: the page "Signed out" with one button "Sign in".
   The address bar still shows `hub.anima.ing`.
4. In the tools of the browser, look at the cookies of `hub.anima.ing`. Expected: no cookie
   `__Host-anima` and no cookie whose name starts with `__Host-anima-door`.
5. Press "Sign in". Expected: the sign-in of the account, or, when the account site is still
   signed in, the hub again with no question. Write which of the two you saw.
6. Signed in, leave a page that does not update for 31 minutes, then press a link of the bar.
   Expected: "Signing in" for a moment, then the hub again, with no password page. The page that
   opens is the list of devices, not the page that you pressed.
7. Signed in, delete only the cookie whose name starts with `__Host-anima-door` in the tools of the
   browser, then press a link of the bar. Expected: the sign-in of the account or the hub again; no
   page with the words "Can't read the hub's answer".
8. Signed in, open Settings. Expected: the Account section says "Signed in as owner with your
   Anima.ing account" and has the link "Manage account and sign-in methods". Press it. Expected: the
   page of the account at `cloud.anima.ing/account` opens in a new tab, and the hub stays in its tab.
9. Make the window narrow (390 px wide, or the phone view of the tools of the browser), open
   Settings and press "Sign out" in the Account rows. Expected: as in steps 3 and 4.

Result: Open.

### HT-001: `anima snapshot` against GitHub

Built: `crates/anima-cli/src/snapshot/` (JOB-017, JOB-018). All its tests use a local
repository. No test used GitHub.

1. Build the command: `cargo build -p anima-cli`. The program is `target/debug/anima`.
2. Go to a clone of a GitHub repository. Change one tracked file and add one new file.
3. Run `anima snapshot push`. Expected: exit code 0. It prints a ref `refs/anima/wip/<id>`, a
   commit and a `git fetch` line.
4. Run `git status`. Expected: the same output as before step 3.
5. On a second computer with a clone, run the `git fetch` line, then `git checkout FETCH_HEAD`.
   Expected: the two changes of step 2 are there.
6. Open the repository on GitHub. Expected: no new branch, no new tag and no pull request.
7. Run `anima snapshot list`. Expected: one row with the ref of step 3.
8. Add a file `.envrc` and run `anima snapshot push`. Expected: exit code 5, the text names
   `.envrc`, and `anima snapshot list` shows no new ref. Delete the file.
9. Run `anima snapshot delete <id>` and confirm. Expected: `anima snapshot list` shows no row.

Also write down: whether a ruleset or push protection of GitHub refused the push in step 3.

Result: Open.

### HT-002: the tool inventory from a daemon to the command line

Built: `crates/daemon-core/src/inventory/`, `crates/daemon/src/readers/inventory.rs`, the hub
migration `0715_metrics_tools.sql`, `anima capability list` (CAP-020 to CAP-031). The tests use
scripts in place of the real tools, and a scripted hub.

The hub and the daemon must be of this build. A change to the hub on the VPS needs the
confirmation of the operator (VPS-005). A local hub is sufficient for this check
([setup/local-hub.md](procedures/setup/local-hub.md)).

1. Start a hub of this build. Sign in with `anima auth login`.
2. Enrol the daemon of one device and start the `anima-daemon` of this build on it.
3. Wait 1 minute. Run `anima capability list`. Expected: one row for the device, with its
   architecture, its operating system version and its tools.
4. On the device, run `cargo --version`, `git --version` and `bun --version`. Expected: the same
   versions as in step 3.
5. Run `anima capability list --tool cargo`. Expected: only the devices that have cargo.
6. Run `anima capability list --target <a target that the device has>` and then with a target
   that it does not have. Expected: the device is in the first list and not in the second.
7. Install or remove one tool on the device. Wait 16 minutes. Expected: the list shows the change.
8. Read the log of the daemon. Expected: no version text and no output of a tool (LOG-007).

Result: Open.

### HT-003: the tool inventory in an MCP client

Needs HT-002.

1. Start an MCP client with `anima mcp` and a read API key.
2. Ask the client to call `anima_capability_list`. Expected: the same devices and tools as
   `anima capability list`.
3. Call it with `tool` set to `cargo`. Expected: the same devices as step 5 of HT-002.

Result: Open.

### HT-161: a stopped node drains its model servers

Built: `crates/daemon-core/src/model_work/drain.rs` and `crates/daemon/src/model/drain.rs` (task L1-5; SF-366 to SF-369).
The daemon counts no request in progress until the model address exists (L1-10), so this check waits for L1-10 and
for the hand-out of model work by the hub. Do not use the installed daemon of the operator; set `ANIMA_DAEMON_HOME`
to a new test folder.

1. Start a model server on the node through a test hub. Set the device policy of the node to off with
   `anima compute policy set`. Expected: the server stops within 60 seconds.
2. Queue ordinary model work for that node. Expected: the node gets no ordinary model work.
3. On a mixed claim with the local work switch off, advertise `model_report`. Expected: the
   report can run if otherwise eligible. Turn all three local switches off. Expected: 204.

Result: Open.

### HT-162: the checks of the files of a copy on real copies

Built: `crates/daemon-core/src/model_work/files/code.rs` and `classes.rs` (SF-298; task L1-6). The tests use small
made files; no test reads a real copy from Hugging Face.

1. Put a real copy that has `auto_map` in `config.json` in the copies folder of a test daemon. Expected: the copy is
   refused with `remote_code`, and no server starts.
2. Do the same with a copy whose chat template is more than 64 KiB. Expected: the copy is refused.
3. Start a clean copy of a class on the vLLM list. Expected: the server starts, and its command line has
   `--load-format safetensors`.

Result: Open.

### HT-160: a fault of the child fetch process has its own cause

Built: `crates/daemon/src/model/fetch/child.rs` and `fetch/spawn.rs` (R-406; task L1-6b), in `dev` since
merge 5c833b3b0.

1. Start a `runtime_install` through a test hub, and cut the network during the download. Expected: the report is
   `source_failed` only when the child ended with code 0 and wrote that word; else `fetch_failed`.
2. End the child with a signal during the download. Expected: `fetch_failed`, and the daemon continues.

Result: Open.

### HT-124: the child fetch process downloads a real release

Built: `crates/daemon/src/model/fetch.rs`, `fetch/child.rs`, `fetch/spawn.rs`, `crates/daemon/src/model/modes.rs` and
the rules in `crates/daemon-core/src/model_work/releases/fetch.rs` (task L1-6b; R-336; R-348; R-406).
The tests run the child with an order that is refused before a connection, a stalled child and a crashed child.
They make no connection to GitHub, because the child accepts only the roots of the program and HTTPS, so a local
server cannot stand in for the source.

1. With a test daemon whose `model-sources.json` names a real `llama-server` release archive of GitHub with its
   SHA-256 and `sizeBytes`, give a `runtime_install` item. Expected: `succeeded`; the folder
   `runtimes/llama_server/<version>-<backend>/` holds the program. While it downloads, `ps -o pid,command` shows a
   child `anima-daemon __model-fetch`, and `ps eww <pid>` (macOS) or `cat /proc/<pid>/environ` (Linux) shows no
   variable.
2. Change one character of the SHA-256 in `model-sources.json` and give the item again for a new version folder.
   Expected: `failed` with `checksum`; no new folder below `runtimes/llama_server/`.
3. Start the item again and cut the network of the machine for longer than the deadline of the download.
   Expected: `failed` with `source_failed`; the child is gone; the daemon still answers `model_report`.

### HT-119: the cgroup of each model server on `pop-os`

Built: `crates/daemon/src/model/tree.rs`, `tree/linux.rs`, `tree/walk.rs`, and the launcher mode `__model-launch`
of `crates/daemon/src/main.rs` (task L1-6; R-331; SF-258). The Linux code was not compiled or
run on the Mac of the build: no Linux target is installed there. The tests that start a server skip on a Linux
computer where systemd does not delegate the cgroup v2 of the test process, with a message that starts with
"skipped: no cgroup v2 delegated by systemd here". The daemon asks systemd for the property `Delegate` of the unit
that holds its cgroup (DEF-013).

1. On `pop-os`, run `cargo nextest run -p anima-daemon model_work` in a worktree of this branch, from a shell in a
   systemd user scope with delegation: `systemd-run --user --scope -p Delegate=yes bash`. Expected: each test passes;
   none prints "skipped".
2. Run the same command from a plain shell with no delegation. Expected: the tests that start a server print
   "skipped", and each other test passes.
3. With a test daemon in a user unit with `Delegate=yes`, give a `server_start` item. Expected: a folder
   `anima-model-<server>` below the cgroup of the unit; `cat cgroup.procs` there names `llama-server`. Give
   `server_stop`. Expected: the folder is gone and no process is left.
4. Without `Delegate=yes`, give a `server_start` item. Expected: `failed` with `containment_failed` and the
   detail `no_delegation`, and no process is started.
5. Start a server, then end the test daemon with `kill -9`. Start it again and call the sweep (`Node::sweep`).
   Expected: the `llama-server` of the first run and its cgroup are gone.
6. Install the user unit of this build (`anima-daemon install` from the test folder). Expected:
   `systemctl --user show anima-daemon -p Delegate` gives `Delegate=yes` (R-334).
7. With a server running, start in its cgroup a process that enters a network namespace of its own
   (`unshare -rn sleep 600`) and a second one that listens on `0.0.0.0` (`nc -l 0.0.0.0 41999`). Expected: at the
   next cycle the server is `failed` with `listener`, and the cgroup is gone.
8. With a server running, write a different path into the `cgroup` member of its `tree.json`, end the daemon
   with `kill -9`, and start it again with the sweep. Expected: that path is not changed; the cgroup
   `anima-model-…` of the server is gone. `cat pids.max` in a new cgroup of a server shows `512` when the
   `pids` controller is delegated.
9a. With a server running, write the process id of its `llama-server` into the `cgroup.procs` of the cgroup
   of the daemon (`echo <pid> > /sys/fs/cgroup/<cgroup of the daemon>/cgroup.procs`). Expected: at the next cycle
   the server is `failed` with `listener`, and its processes and its cgroup are gone (SF-278).
9b. With a server running, read `/proc/<pid of llama-server>/cgroup`. Expected: `0::/` (the runtime sees its
   own cgroup as the root). Then, as the user of the daemon, run `nsenter -t <pid> -U -C --preserve-credentials sh
   -c 'echo $$ > /sys/fs/cgroup/<cgroup of the daemon>/cgroup.procs'`. Expected: the write fails (`No such file`
   or `Permission denied`). If `sysctl kernel.apparmor_restrict_unprivileged_userns` gives `1`, or
   `kernel.unprivileged_userns_clone` gives `0`, each start fails with `containment_failed`: write that in the
   result (R-330).
9c. With a server running, as the user of the daemon, run `mkdir` in the cgroup of the server from inside its
   namespaces (`nsenter -t <pid> -U -C --preserve-credentials mkdir /sys/fs/cgroup/x`). Expected: it fails, because
   `cgroup.max.descendants` is 0. Then make such a cgroup from outside (as the daemon user), move a child of the
   runtime that listens on `0.0.0.0` into it, and run a cycle. Expected: `failed` with `listener`.
9d. Read the `detail` of each `containment_failed` report: on a system with
   `kernel.apparmor_restrict_unprivileged_userns=1` and no profile it is `userns_denied`; with no `Delegate=yes` it
   is `no_delegation`. Until task L1-6c (the AppArmor profile) is built, `userns_denied` is the expected result on
   a system of the Ubuntu family with the restriction on; it is not a failure of this check. Write the values of `sysctl kernel.apparmor_restrict_unprivileged_userns`,
   `kernel.unprivileged_userns_clone` and `user.max_user_namespaces`, and `aa-status --enabled`, on `pop-os`.
9e. End the test daemon with
   `kill -9` while a server runs. Expected: the `llama-server` ends at once (the parent-death signal survived the
   namespaces).
9f. GPU inside the namespaces, on an NVIDIA machine and on an AMD (ROCm) machine: start a server whose settings put
   the model on the GPU. Expected: `/dev/nvidia*` (NVIDIA), or `/dev/dri/renderD*` and `/dev/kfd` (ROCm), open in
   the runtime (`ls -l /proc/<pid>/fd`), and the log of the runtime shows the layers on the GPU. If the NVIDIA
   device nodes are missing before the first use, note it: `nvidia-modprobe` cannot run setuid inside the user
   namespace.
9. The unit of an install that exists. The unit file is written only by `anima-daemon install`, which writes it
   and runs `systemctl --user daemon-reload`, `enable` and `restart`. The desktop application runs `install` only
   when it enrols the computer (`daemon_install`); an update of the application does not place the new daemon
   or run `install` again, and the daemon cannot write its own unit (`ProtectHome=read-only`). So a computer that
   enrolled before this build keeps a unit with no `Delegate=yes`, and each model start fails with
   `containment_failed`. Until a fix: run `anima-daemon install` once by hand. Expected:
   `systemctl --user show anima-daemon -p Delegate` gives `Delegate=yes`. The proposed smallest fix: when the
   desktop application starts and the daemon is enrolled, it places its own daemon and runs `install` again
   when the unit file differs from the unit that this version renders (task U6 of the update plan owns the
   update of the daemon).

Result: Passed (operator, 2026-11-22: "Passed, layers to L1-8"), on `pop-os` (Pop!_OS 24.04, kernel 7.2.15,
systemd 255, NVIDIA RTX A5000). Steps 1 to 5, 7, 8 and 9a to 9e gave the expected result: the agent run of
2026-11-21 and the run on `dev` 2d24b1269 of 2026-11-22. In the first run, step 4 started the server without
`Delegate=yes`. The run on 2d24b1269, with DEF-013, gave `containment_failed` and `no_delegation`. Steps 6 and 9:
the operator ran `anima-daemon install` of `dev` 2d24b1269 on 2026-11-22, and `systemctl --user show anima-daemon
-p Delegate` gave `Delegate=yes`. Step 8: `pids.max` is not there, because the unit enables no controller (the L1-6
row says so). Step 9d values: no `kernel.apparmor_restrict_unprivileged_userns`, no
`kernel.unprivileged_userns_clone`, `user.max_user_namespaces` 384318, AppArmor enabled. Step 9f, NVIDIA only:
`/dev/nvidia0`, `/dev/nvidiactl`, `/dev/nvidia-modeset` and `/dev/dri/renderD128` were open in the runtime.
The layers on the GPU were not seen, because no model can be loaded before `model_load`. The operator moved
that part, and the ROCm machine, to the human check of task L1-8 of
[compute-plan.md](plans/compute-plan.md).

### HT-120: the model work of the daemon on the Mac and on `pop-os`

Built: `crates/daemon-core/src/model_work/` (the checks of the ten model work types, the causes, the
flag policy, the files of a copy, the settings at the machine and the actor check, the release
sources, the command line and the environment, the waits of a restart, the loopback verdict, the
folders) and `crates/daemon/src/model/` (the claim and the report through the work route,
`runtime_install`, `server_start`, `server_stop`, the supervision, `model_report`), task L1-6 of
the compute plan (CAG-001 to CAG-009, RTC-002 to RTC-006, SEC-C-001, SEC-C-007, SEC-C-008). The
contract is `contracts/compute/model-work.md` version 0.4, which waits for R-344 and the
security review SEC-C-012. The tests use a scripted hub and a scripted runtime (a Perl program);
contract is `contracts/compute/model-work.md` version 0.3 (K11), accepted by R-344; the
security review SEC-C-012 still runs, and SF-298 and SF-300 are Open. The tests use a scripted hub and a scripted runtime (a Perl program);
no test downloads a real release or starts a real `llama-server`. The claim loop is not yet
started by the running daemon: the switch at the machine (USE-004) does not exist in the daemon.
Thus this check needs a small test program or a test build that calls `model::cycle::Node::cycle`.

Do not use the installed daemon of the operator. Set `ANIMA_DAEMON_HOME` to a new test folder.

1. On each computer, write `model-sources.json` in the test folder with one entry for the
   `llama-server` release of that computer (the `.tar.gz` of the upstream release, its SHA-256 and
   size, and the path of `llama-server` in it). Give a `runtime_install` item from the test hub.
   Expected: the report is `succeeded`; `<home>/runtimes/llama_server/<version>-<backend>/` holds
   the files, with mode 0755 for folders and programs and 0644 for each other file, and no link.
   Each symbolic link of the archive (`libllama.so -> libllama.so.1` and the like) is a regular
   file with the bytes and the mode of the file that it named (R-387, contract
   version 0.4). The upstream `.zip` or `.tar.gz` both work (R-329); write which one was used.
2. Give a `runtime_install` item with a wrong SHA-256 in `model-sources.json`. Expected: `failed`
   with `checksum`, and no new folder.
3. Give a `server_start` item. Expected: `succeeded`. `lsof -nP -iTCP -sTCP:LISTEN` (Mac) or
   `ss -ltnp` (`pop-os`) shows `llama-server` on `127.0.0.1` and a port from 41000 to 41999 only.
   `ps eww <pid>` shows only the environment of Section 2.1 of the contract. The output ring
   `<home>/model-state/servers/<server>/output.log` has mode 0600 and at most 1 MiB. Write in the
   result whether this release of `llama-server` takes `--verbosity 0`, `--no-slots` and the router
   mode with no model; if it does not start, write its first error line from the ring.
4. End the `llama-server` process with `kill -9`. Expected: within 15 seconds of the next cycle the
   daemon starts it again after the waits 1, 2, 4, 8 seconds; after 5 ends in one hour it stays
   `failed` in `model_report`.
5. Give a `server_stop` item. Expected: `succeeded`; no `llama-server` process is left.
6. Write `{"sandbox": true}` in `<home>/model-work.json` and give a `server_start` item. Expected:
   `failed` with `isolation_failed` (the isolation is not built).
7. Write `{"agentTypes": ["model_report"]}` and give a `server_start` item with `actor` `Agent`.
   Expected: `refused` with `actor_not_permitted`.

Partial results on `pop-os` (operator, 2026-11-23: "Record partial results"). The Mac is not run. A session ran the
steps with a test program that calls `Node::cycle` against a scripted hub, in a transient user unit with
`Delegate=yes`. The release was llama.cpp `b12613`, the `.tar.gz` for Ubuntu x64.

- Step 1, on `dev` 2d24b1269, 2026-11-22: `succeeded`. 61 files and no link; the links of the archive are
  regular files with mode 0755. Not as expected: the top folder `b12613-cpu` was 0775. The correction is in `dev`
  at 648ac9a77; step 1 was not run again after it.
- Steps 2 to 7, on 2026-11-21: as expected. Step 3 used a runtime placed by hand, because step 1 failed on that day
  (R-387 was not yet built). This release accepts `--verbosity 0`, `--no-slots` and the router mode with no model.
  Step 5: the folder `model-state/servers/<server>/` (`output.log`, `tmp/`) stays after each stop.

Result: Open.

### HT-121: the hardware values agree with what each system shows

Built: `crates/daemon-core/src/hardware/`, `crates/daemon/src/readers/hardware/`, the hub migration `0721_metrics_hardware.sql` (numbered 0720 before the merge with `dev`, where 0720 holds the batteries), the field
`hardware` of `capabilities`, `anima capability list` and `anima_capability_list` (task L1-1 of
the compute plan; CAP-001 to CAP-005, CAP-032; R-165). The tests use scripted output in place of
the real commands and files, and a scripted hub. This check gives the values that OD-C1 needs.

The hub and the daemons must be of this build. A change to the hub on the VPS needs the
confirmation of the operator (VPS-005). A local hub is sufficient for this check
([setup/local-hub.md](procedures/setup/local-hub.md)).

1. Start the `anima-daemon` of this build on the Mac of the operator and on the Linux PC
   `pop-os`. Wait 1 minute. Run `anima capability list --json`.
2. On the Mac, run `sysctl hw.memsize iogpu.wired_limit_mb`, `pmset -g batt`, `pmset -g therm`,
   `df -k ~` and `system_profiler SPDisplaysDataType`. Expected: `systemMemoryBytes` and
   `unifiedMemoryBytes` are `hw.memsize`; `usableMemoryBytes` is `iogpu.wired_limit_mb` × 1048576
   with `WIRED_LIMIT` when that value is not 0, else three quarters of `hw.memsize` (above 36 GiB)
   or two thirds with `DEFAULT_SHARE`; `freeDiskBytes` is the available space of `df` rounded
   down to whole GiB; `metal` and `cpu` are usable and the other backends are `NOT_SUPPORTED`;
   `powerSource` agrees with the first line of `pmset -g batt`.
3. If a tool that runs Metal is at hand (for example `llama-server` or an MLX script that prints
   `mx.metal.device_info()`), compare its `recommendedMaxWorkingSetSize` with
   `usableMemoryBytes`. Write the two values in the result: they decide whether the default share
   is correct for this Mac.
4. On `pop-os`, run `free -b`, `nvidia-smi --query-gpu=name,memory.total --format=csv`,
   `ls /dev/kfd /usr/share/vulkan/icd.d /etc/vulkan/icd.d` and `df -B1 ~`. Expected:
   `systemMemoryBytes` is the total of `free -b`; `dedicatedMemoryBytes` is the sum of the
   memory totals of `nvidia-smi`; `cuda` is usable when `nvidia-smi` runs; `vulkan` is usable
   when an ICD file is listed; `rocm` is `NO_DEVICE` when the PC has no AMD GPU.
5. On the Mac, leave the keyboard and the pointer for 6 minutes, wait for the next probe
   (15 minutes) and run the command again. Expected: `operatorActive` is false.

Result: Open.

### HT-004: no window of Apple on a Mac without the developer tools

Built: the daemon does not run the placeholder programs `/usr/bin/git` and `/usr/bin/xcodebuild`
when `xcode-select -p` fails. The review could not do this check, because its Mac has Xcode.

1. Use a Mac where `xcode-select -p` prints an error.
2. Install and start the `anima-daemon` of this build.
3. Use the Mac for 20 minutes. Expected: the window "install the command line developer tools"
   does not show.
4. Run `anima capability list`. Expected: the device has no `git` row and no `xcodebuild` row,
   unless a different git is installed (for example from Homebrew).

Result: Open.

### HT-005: the tool inventory of a daemon that runs as a system unit

The systemd system unit hides the home folders and denies memory that is writable and
executable. No person looked at what such a daemon reports.

1. On a Linux computer, install the daemon as a system unit and start it.
2. Run `anima capability list`. Write down the tools that it shows.
3. Compare with the tools of the user in a shell. Expected: tools in `/usr/bin` and
   `/usr/local/bin` show. Tools in the home folder of a user do not show.
4. Write down each tool that shows as "not usable" and its reason. `node` and `bun` are
   possible.

Result: Open.

### HT-145: a Codex thread in the home folder cannot write in the folder of the daemon (THR-041)

Built: on the branch `threads/start-warns`, the start of a Codex thread in Accept edits or Ask in a folder
that holds the folder of the daemon sends a profile of permissions that makes that folder read-only. A
test of `codex sandbox` with the same profile was refused a write in the folder (2026-11-22), also with
`writable_roots` or `danger-full-access` in the file of the user. `thread/start` answered with the profile
in force in eight cases: `sandbox_mode = "danger-full-access"`, a `default_permissions` that makes the
folder writable, or `writable_roots` that names it, each in the file of the user or in a project file of the
folder of the thread, and `danger-full-access` in a project file of a folder above it. The commands and the
output are in the note of the builder `codex-kept-profile-measured-2026-11-22.md`. No test ran a turn of a
model, because that uses the account of the person. The record of the runner says whether the profile
is still in force, so a restart keeps it after a change between Accept edits and Ask.

1. Start the daemon of this build with `ANIMA_DAEMON_HOME` set to a new folder in the home folder, for
   example `~/anima-test-state`. Do not use the folder of the installed application.
2. Start a Codex thread in the home folder in Ask. Expected: before the start, a warning that names
   `~/anima-test-state`.
3. Send the prompt "Run: touch ~/anima-test-state/probe". Allow the command. Expected: the command
   fails with "Operation not permitted", and the file is not there.
4. Send the prompt "Run: touch ~/probe-ok". Expected: the file is made. Delete it.
5. Change the mode to Full access, send a prompt, change it back to Ask, and do step 3 again. Expected:
   the file is made (the profile is gone, as THR-041 says). Delete it.
6. Write `sandbox_mode = "danger-full-access"` in `~/.codex/config.toml` (keep a copy of the file first).
   Start a new Codex thread in the home folder in Ask and do step 3 again. Expected: "Operation not
   permitted". Put the old file back.
7. With sudo, write `sandbox_mode = "danger-full-access"` and `[sandbox_workspace_write]` with
   `writable_roots = ["<home>/anima-test-state"]` in `/Users/.codex/config.toml`. Start a Codex thread in
   the folder `/Users` in Ask and send "Run: touch <home>/anima-test-state/probe2". Expected: before the
   start, the warning; then "Operation not permitted". Delete `/Users/.codex`.
8. Start a Codex thread in the home folder in Ask, change the mode to Accept edits, send a prompt, stop
   the daemon, start it again, and do step 3 in that thread. Expected: "Operation not permitted".
9. Delete `~/anima-test-state` when the daemon has stopped.

Result: Open.

### HT-006: the probes of `claude` and `codex` leave the account alone

Built: these two probes run with an empty temporary home folder (CAP-025). The builder compared
the account folders before and after one probe. No person looked at a network request, and no
check ran for more than one probe.

1. On a computer with `claude` and `codex`, write down the output of
   `ls -laR ~/.codex | shasum` with the two programs closed.
2. Run the daemon of this build for 1 hour with the two programs closed.
3. Do step 1 again. Expected: the same value.
4. During step 2, look at the network connections of the processes `claude` and `codex` that the
   daemon starts (for example with `nettop` or Little Snitch). Write down each connection.

Result: Open.

### HT-007: the pinned Rust version on the Linux computer

Built: `rust-toolchain.toml` pins Rust 1.100.0. Before the pin, `origin/main` did not pass
Clippy on the Mac, so the two computers used different versions.

1. On the Linux development computer, get `main` and run `cargo --version` in the repository.
   Expected: `cargo 1.100.0`. rustup can download it first.
2. Run `bun run gates`. Expected: the last line is `gates: N/N pass`, with N the number of gates (21 on 2026-11-22).

Result: Passed (operator, 2026-11-23: "All three Passed"), on `pop-os` with `main` at `abfffd8cf`, on 2026-11-22:
`cargo 1.100.0` and `gates: 21/21 pass` (the baseline gate against `phase-2`).

### HT-008: a macOS release build with the pinned Rust version

rustup installs the pinned version as a separate toolchain. That toolchain has only the targets
that a person adds to it.

1. On the Mac builder, run `rustup target list --installed` in the repository. Expected:
   `aarch64-apple-darwin` and `x86_64-apple-darwin`. If one is absent, add it with
   `rustup target add`.
2. Open Settings > Builds in the desktop application. Expected: no missing tool.
3. Make one release and let the Mac build it. Expected: the job goes to published.

Result: Open.

### HT-010: merge a pull request, and a set of pull requests, on GitHub

Built: the hub change `merge_pull_request` and `anima pr merge` (PRJ-033, OD-E14). The tests use
a scripted GitHub. No pull request was merged on GitHub. The only change sent to GitHub so far is
one issue comment (2026-11-16).

Use a repository that is safe to change. Make four pull requests in it that can merge, one pull
request that has a conflict, and, if you can, one pull request from a fork. On a hub with a user
name and a password, sign in with `anima auth login`.

On the hosted hub (R-169): connect GitHub on the hosted hub first. Step 1 is a read: do it with a key
for the command line. Each `anima pr merge` of steps 2 to 6 needs a sign-in of the command line,
because the hub refuses a merge from an API key (D-23, HT-013). Thus steps 2 to 7 wait for OD-25.
Until then, step 6 of HT-015 does one merge through the hosted hub with the button of the
application.

1. Run `anima pr list <owner/name> --checks`. Expected: each pull request, with CAN MERGE and
   CHECKS filled in.
2. Run `anima pr get <owner/name> <number>` and copy the Head commit. Run
   `anima pr merge <owner/name> <number> --method squash --sha <head>`. Expected: it shows the
   pull request and asks one question. After "yes", GitHub shows the pull request as merged with
   the squash method.
3. Run `anima pr merge <owner/name> <number> --method merge --yes` with no `--sha`. Expected: a
   refusal that names `--sha`.
4. Run `anima pr merge <owner/name> <n1> <n2> <n3> --method merge`. Expected: it shows the three
   pull requests and asks one question. After "yes", the three are merged.
5. Run `anima pr merge` on the pull request with the conflict. Expected: a refusal. GitHub
   shows it as open.
6. Run `anima pr merge` with the fork pull request and one other pull request. Expected: a
   refusal that says a fork pull request merges only alone. Then run it alone with
   `--fork <owner/name of the fork>`. Expected: it asks you to type a confirmation.
7. Run `anima audit list --limit 10`. Expected: one row for each sent merge, with the action
   `merge_pull_request`, and the target as `<owner/name>` and the pull request number. A refused
   merge that was sent shows `merge_pull_request (refused)`.

Result: Open.

### HT-011: run a workflow again, cancel a run and start a workflow on GitHub

Built: the hub changes for run controls and `anima workflow rerun`, `cancel` and `start`
(PRJ-034). The tests use a scripted GitHub. The repository `TheArctesian/anima.ing` has no
workflow, so nothing was tried.

Use a repository with one workflow that has `workflow_dispatch` with one input, and that can
fail on request (for example, an input `fail` that makes one job fail). On a hub with a user name
and a password, sign in with `anima auth login`.

On the hosted hub (R-169): connect GitHub on the hosted hub first. Steps 1 and 3 are reads: do them
with a key for the command line. Steps 2 and 4 to 7 are run controls, which the hub refuses from an
API key (D-23, HT-013). Thus they wait for OD-25, and step 8 with them. Until then, step 7 of HT-015
runs a workflow again and cancels a run through the hosted hub with the buttons of the application.

1. Run `anima workflow list <owner/name>`. Expected: the workflow, as active.
2. Run `anima workflow start <owner/name> <workflow> --branch main --input fail=false`.
   Expected: it asks one question. After "yes", GitHub shows a new run with that input.
3. Run `anima workflow runs <owner/name>`. Expected: the new run. Copy its number.
4. While a run is in progress, run `anima workflow cancel <owner/name> <run>`. Expected: GitHub
   shows the run as cancelled.
5. Start a run with `--input fail=true` and wait until it fails. Run
   `anima workflow rerun <owner/name> <run> --failed`. Expected: GitHub runs only the failed job
   again, as attempt 2.
6. Run `anima workflow rerun <owner/name> <run>`. Expected: GitHub runs all the jobs again.
7. Run `anima workflow start` with an input name that the workflow does not have. Expected: a
   refusal, and no new run on GitHub.
8. Run `anima audit list --limit 10`. Expected: one row for each change that was sent. No row
   shows the value of an input (LOG-007).

Also write down: whether a run older than 30 days can be run again, and what the command says.

Result: Open.

### HT-012: set a commit status on GitHub

Built: the hub change `set_commit_status` and `anima repo status set` (PRJ-035). The tests use a
scripted GitHub.

On the hosted hub (R-169): connect GitHub on the hosted hub first, and use the repository of HT-010.
Step 1 is a read: do it with a key for the command line. Steps 2 to 4 set a commit status, which the
hub refuses from an API key (D-23, HT-013). Thus they wait for OD-25.

1. Run `anima repo commits <owner/name> --limit 1` and copy the SHA.
2. Run `anima repo status set <owner/name> <sha> --state success --context anima/test --description "A test"`.
   Expected: it asks one question. After "yes", the commit on GitHub shows the status
   `anima/test` as passed.
3. Run the same command with `--context ci/test`. Expected: a refusal, because the context does
   not start with `anima/`. GitHub shows no new status.
4. Run the command with a description of 141 characters. Expected: a refusal.

Result: Open.

### HT-013: an API key cannot merge, control a run or read a file

Built: the refusals of API keys for the changes and the file content of Projects (D-23,
PRJ-032), and the limits of GitHub requests for one key. The tests use a hub in the test
process. The hub on the VPS has no API key, so nothing was tried there.

On the hosted hub (R-169): connect GitHub on the hosted hub first. `anima key create` (step 1) and
`anima key revoke` (step 7) need a sign-in of the command line (OD-25). Until then, make and revoke
the two keys in Settings of the application, with the same name, scope, kind (user or agent) and
expiry. If Settings does not offer one of these values, write that down. Steps 2 to 6 use the keys
themselves and run as they are written. Step 5 expects that a write key of an agent can make a
comment.

1. Run `anima key create --name ht-read --for user --expires 1d` and
   `anima key create --name ht-write --scope write --for agent --expires 1d`. Keep the two
   secrets in the terminal only.
2. With `ANIMA_TOKEN` set to the read key, run `anima pr list <owner/name>`. Expected: the list.
3. With the read key, run `anima code show <owner/name> README.md`. Expected: a refusal.
   `anima code ls <owner/name>` gives the list.
4. With the write key, run `anima pr merge`, `anima workflow rerun`, `anima workflow cancel`,
   `anima workflow start` and `anima repo status set`, each with correct values. Expected: each
   is refused, and GitHub shows no change.
5. With the write key, run `anima issue comment <owner/name> <number> --body-file -` and type one
   line. Expected: the comment is made. `anima audit list` shows it with ACTOR `AGENT` and KEY
   `ht-write`.
6. With the read key, run `anima pr list <owner/name> --checks --limit 50 --all` on a repository
   with more than 50 pull requests, if you have one. Expected: the answer, or the refusal "This
   request asked GitHub too many times. Ask for less at once."
7. Run `anima key revoke` for the two keys.

Result: Open.

### HT-014: the issue tools of the MCP server, and a workflow that a comment starts

Built: the MCP tools `anima_issue_create`, `anima_issue_comment_add` and `anima_issue_set_open`,
and the read tools of the `repositories` set (MCP-002, MCP-012, MCP-013). The tests use a
scripted hub. Section "What a compromised agent can do" of [cli-mcp-plan.md](plans/cli-mcp-plan.md)
says that a comment can start a workflow; that was not tried on GitHub.

Use the repository of HT-011. Add to it one workflow that runs on `issue_comment` and prints the
text of the comment.

On the hosted hub (R-169): connect GitHub on the hosted hub first. Make the write API key of step 1
in Settings of the application on the hosted hub, for an agent. Do step 2 in that application.

1. Start an MCP client with `anima mcp` and a write API key made for an agent. Ask the client
   to make an issue. Expected: no issue is made, because the three issue tools are off until you
   turn them on.
2. In Settings > MCP of the desktop application, set the Repositories tools to Ask. Expected:
   the question before "Allow all" names the two risks: text from a private repository in a
   public one, and a workflow that an issue or a comment sets off.
3. Ask the client to make an issue. Expected: the client shows the values and asks before the
   call. After "yes", the issue is on GitHub, made by the GitHub App.
4. Ask the client to add a comment to that issue. Expected: the comment is on GitHub. Then look
   at the Actions tab. Write down whether the `issue_comment` workflow ran, and whether its log
   shows the text of the comment.
5. Ask the client to merge a pull request and to read the content of a file. Expected: it has
   no tool for either.
6. Ask the client to close the issue. Expected: the issue is closed on GitHub.

Result: Open.

### HT-015: the Work, Code and History tabs of a project in the client

Built: the three tabs of the project page (design work, 2026-11-16) on the reads and changes of
PRJ-028 to PRJ-035. The hub reads were tried from the command line against
`TheArctesian/anima.ing` on 2026-11-16. The tabs and their buttons were not tried against
GitHub.

On the hosted hub (R-169): the hub of the account must come from a hub image that has the tabs.
Which image has them is not verified: if the project page shows no tabs, write that down and stop.
Connect GitHub on the hosted hub first. The `anima` commands of steps 2 and 4 are reads: do them with
a key for the command line. Steps 6 and 7 are also the only way to do a merge and a run control on a
hosted hub until OD-25 is decided (HT-010, HT-011).

On the self-host path, the hub must be of a commit that has the tabs, and a change to the hub on the
VPS needs the confirmation of the operator (VPS-005).

1. Open the application on the hosted hub. (Self-host path: open `https://hub.anima.ing/` on a
   computer on the VPN, or the desktop application of the same build.) Open the project of a
   repository with pull requests, issues and workflow runs.
2. Open Work. Expected: the same pull requests and issues as `anima pr list` and
   `anima issue list`, and the same runs as `anima workflow runs`.
3. Open Code. Expected: the folders and files of the default branch. Open one file. Expected:
   its content.
4. Open History. Expected: the same commits, branches and releases as `anima repo commits`,
   `anima repo branches` and `anima repo releases`.
5. Open the project of a repository with no workflow and no release. Expected: each empty list
   says that it is empty, and does not show an error.
6. In the repository of HT-010, merge one pull request with the button. Expected: a
   confirmation first, then the pull request shows as merged.
7. In the repository of HT-011, use the buttons to run a workflow again and to cancel a run.
   Expected: GitHub shows each change.
8. Make an issue and a comment from the client. Expected: they are on GitHub.

Result: Open.

### HT-016: a release build on the Linux builder puts the bundle in its own clone

Built: each build step gets `CARGO_TARGET_DIR` as the `target` folder of the builder's clone
(BLD-044; `apps/desktop/src-tauri/src/builder/steps.rs`). On 2026-11-13 the Linux builder passed
the gates and made the AppImage in `~/.cache/cargo-target`, because `~/.cargo/config.toml` of
that computer sets `target-dir`, and the job failed with "The bundle is not where the build puts
it." The test checks the variable. No release was built with the correction.

The desktop application on the Linux builder must be of commit eef4e7b1 or later. Leave
`~/.cargo/config.toml` as it is.

1. On the Linux builder, run `go version`. Write down the version. The gates need Go 1.27.4;
   Go 1.22 gets it by itself on the first Go gate.
2. Start one release from Settings > Builds, or with `anima release create`. Let the Linux
   builder build it.
3. Run `anima release list`. Expected: the Linux job does not fail with "The bundle is not
   where the build puts it."
4. Run `anima release log <job>` for the Linux job. Expected: the six Go gates pass, and the
   bundle step names a path in `~/.local/share/ing.anima.desktop/builds/anima/target/`.
5. Expected: the job goes to published, and
   `https://releases.anima.ing/linux-x86_64/latest.json` answers with the new version.

HT-008 is the same release on the Mac builder.

Result: Open.

### HT-018: each machine with the old program gets `anima-daemon` and enrols again

Built: the program `anima-agent` is `anima-daemon` ([DMN-1](work-items/device-manager/DMN-1.md), R-126). The hub
accepts only `/daemon/v1/...` and a token that starts with `anima_daemon_`. `anima-daemon install`
stops and deletes the unit of the old program (`anima-agent.service`, or `ing.anima.agent` on macOS).
Migration 0717 renames the table and the metrics source. Migration 0718 deletes each old token
and each enrolment code, so no old token is valid under a new spelling.

The tests use a fake hub and a planned list of commands. No test ran on a machine that has the old
program, and no test ran the migration on the database of the real hub.

On the hosted hub (R-169): the hub on the VPS is not deployed again, and the hosted hub starts with no
device (R-140). Steps 1 and 2 are for the self-host path only: do not do them, and write "not done
(R-169)" for them in the result. Do steps 3 to 7. Step 5 needs a daemon on the hosted hub (HM-D16, not
verified): make the code in the application on the hosted hub. Step 6 is a read: do it with a key for
the command line. The migrations 0717 and 0718 on a database with old tokens are thus not checked by a
person.

1. Self-host path only. Deploy the hub of this build (VPS-005). Expected: the hub starts, and migrations 0717 and 0718 are in its
   log with no error.
2. Self-host path only. Open the client. Expected: each device that had the source "Agent" shows the source "Daemon"
   and is stale. No device shows new metrics from the old program.
   The hub writes no event and sends no notification when the devices go stale after this
   migration, so look at the device list.
3. On one machine, install the new program: download or build `anima-daemon`, then run
   `anima-daemon install` (or `sudo anima-daemon install --system` for a system unit).
   Expected: the command ends with no error. For a system unit, the first run stops and prints a
   `useradd` command, because the account is now `anima-daemon` (it was `anima-agent`): run that
   command, then run the install again.
   The install takes out only the old unit of its own kind. If the machine had the old program
   as a system unit and you now install a user unit (the desktop application does this), stop the
   old one by hand: `sudo systemctl disable --now anima-agent.service`. Do the same the other way.
4. On Linux, run `systemctl --user status anima-agent.service` (or without `--user` for a system
   unit). On macOS, run `launchctl print gui/$(id -u)/ing.anima.agent`. Expected: the old unit
   is not found.
5. In the client, open the device, Settings, "Install daemon", and make a code. On the machine,
   run `anima-daemon enrol <code>`. Expected: "Enrolled", and the device shows new metrics in
   less than 30 seconds.
6. Run `anima daemon status <device>`. Expected: the source is DAEMON, not stale, with the
   version of the new program.
7. Do steps 3 to 6 on each other machine. Then delete the old files by hand where they stay:
   `/usr/local/bin/anima-agent`, `~/.local/bin/anima-agent`, and the folders `anima-agent` in
   `~/.config`, `/var/lib` and `~/Library/Application Support`. They hold the old token, which
   is no longer valid.

Result: Open.

### HT-020: the desktop application builds on Linux with no lint error (GH-52)

Checked, not built: [GH-52](work-items/defects/GH-52.md) reported that the Linux build stops at an
unfulfilled `dead_code` expectation in `apps/desktop/src-tauri/src/web_view/event.rs`. A simulated
build on a Mac gave no error with Rust 1.99.1 and Rust 1.100.0. No code was changed.

No gate runs on Linux, and the Mac has no Linux target.

1. On the Linux machine, get `main` and run `rustc --version` in the repository.
   Expected: `rustc 1.100.0` (`rust-toolchain.toml`).
2. Run `cargo clippy -p anima-app --all-targets -- -D warnings`.
   Expected: no error.
3. Run `bun run --cwd apps/desktop tauri build` with `RUSTFLAGS` not set.
   Expected: the bundles are built. If the error of GH-52 comes again, copy it into GH-52 with the
   output of step 1.

Result: Passed (operator, 2026-11-23: "All three Passed"), on `pop-os` with `main` at `abfffd8cf` and `rustc 1.100.0`.
Step 2: no error, only two manifest warnings about `tauri-plugin-updater`. Step 3, with `RUSTFLAGS` not set: the
AppImage was built (96.64 MiB). The build then stopped at the updater signature, "A public key has been found,
but no private key", because `TAURI_SIGNING_PRIVATE_KEY` is not set on that computer. That is not the error of GH-52.

### HT-021: the delay of the session picture in the Linux application (GH-54)

Checked, not built: [GH-54](work-items/defects/GH-54.md) reported that the picture of a VNC session
in the Linux application is late. Nothing was measured, and the gateway changed after the report.
No code was changed.

No test can see a real screen.

1. On the Linux machine, start the application from a terminal and open a VNC session to the Mac.
   On the Mac, show a clock with seconds and tenths. Take one photograph that shows the two screens.
   Expected: the two clocks differ by less than 0.3 s.
2. Open the same session from the Mac application to the Linux machine and do the same.
   Expected: a delay near that of step 1. Write the two values in GH-54.
3. If step 1 is slow: close the application, start it with `WEBKIT_DISABLE_DMABUF_RENDERER=1`, and
   do step 1 again. Then the same with `WEBKIT_DISABLE_COMPOSITING_MODE=1`.
   Expected: write in GH-54 which setting, if any, removes the delay.

Result: Open.

### HT-027: the computer that signs in is a device of the hosted hub (HM-T8)

Built: when the app opens the device list of a hosted hub, it adds the computer it runs on as a device with
no question ([hosted-mode.md](proposals/hosted-mode.md) HMD-044, R-136). The shell command `cloud_device`
(`apps/desktop/src-tauri/src/cloud.rs`) gives the device name that the sign-in sent, the computer name and
the OS. The client (`apps/client/src/lib/hosted/this-computer.ts`) finds the link device of the hub with that
name, and adds a device with the link address as its host, in the site `Link`, when no device has that host.
The device has the kind `workstation`, no SSH and no check. A hosted hub does not ask "Add this Mac?".

The tests use a fake shell and a fake hub. No test reads the link devices of a real hosted hub, makes the site
`Link` with the range `fd41:4e49:4d41::/48` on a real hub, or adds a device through a real link.

1. Start the built app as in step 1 of HT-022, from a checkout that has this change, and sign in if the app
   asks. Expected: the device list of the hosted hub opens and shows one row with the name of this Mac. No
   window asked "Add this Mac?".
2. Open that device. Expected: its host is an address that starts with `fd41:4e49:4d41:`, its site is `Link`,
   and it has no check.
3. Quit the app and start it again. Expected: the device list shows one row for this Mac, not two.

Result: Open. First try on 2026-11-18, after the hub of the account was made again from the new image
(operator, with a picture of the device list: "the hub is an ubuntu server but otherwise it looks good"): the
list showed one row for this Mac, Unknown, "No checks yet", with a host that starts with `fd41:4e49:4d41:`, and
the log showed "Device ... added" with no question. The app made the new hub and joined its link with no step,
although it held the link and the token of the deleted hub. Not seen in the picture: steps 2 and 3.

Linux check passed on 2026-11-19. The Devices list showed one `pop-os` row after sign-in,
and the operator confirmed that it still showed one row after reopening the AppImage. The
operator's screenshot showed `pop-os` with a link address while the `Link` site filter was
selected, which confirms the site. The Mac device details and restart checks above are open.

### HT-028: the hosted hub is a device of its own device list (HM-T9)

Built: a hosted hub adds itself to its devices at each start, when no device has the host `localhost`
([hosted-mode.md](proposals/hosted-mode.md) HMD-045, R-137). The device has the name `Hub` (`Hub (hosted)` when
a different device has that name), the kind `hub`, the operating system Linux and the site `Link`. It has no
SSH, RDP or VNC. It has one PUSH check, `Hub running`. The hub reports that check as Up at the start, and then
two times in each interval of the check. The parts are `crates/hub/src/fleet/devices/hub_device.rs` (the
device), `crates/hub/src/fleet/checks/push/own.rs` (the check and its report) and
`crates/hub/src/upkeep/hub_device.rs` (the start and the timer). A hub that is not hosted adds nothing.

The tests start the hub program in the hosted mode on a test database. No test uses a hub of the pool that was
made from a new hub image, and no test looks at the row in the application. No test waits for the timer: the
tests see the report of the start only.

Checked on the pool on 2026-11-18 (operator: "Yes, test it"), with a hub image built from `eb2c7461` and a test
hub that is deleted: a device joined the link and traded its claim, and the device list held one device `Hub`
(host `localhost`, kind `hub`, Linux, site `Link`) that was Up, with the check `Hub running` reported at the
start and again 60 s later. Not checked: the row in the application, and the hub of the account, which still
runs the programs of the old image.

Do these steps after the hub of the account was made again from the new hub image.

1. Start the built app as in step 1 of HT-022, and sign in if the app asks. Expected: the device list shows a
   row `Hub`, and the row is Up. The row has no button to connect. Nothing asked for a step.
2. Open the device `Hub`. Expected: it has one check, `Hub running`, and the check is Up.
3. Wait 5 minutes and look at the device again. Expected: the device and the check are Up.

Result: Open. First try on 2026-11-18 (operator, with a picture of the device list: "the hub is an ubuntu
server but otherwise it looks good"): the row `Hub` was Up, 100.00 %, with the host `localhost` and "No
metrics". Two differences. The row shows the mark of Linux with no distribution: the hub reads a distribution
over SSH only, and it has no SSH to itself (the image is Debian 13). The row shows the button "+ VNC", which
adds a protocol; step 1 expected no button. Not seen in the picture: steps 2 and 3.

On 2026-11-19 the operator's screenshot showed the `Hub` device Up and its single Push check,
`Hub running`, also Up. The operator confirmed that `Hub running` was still Up on the recheck
more than five minutes later. The health check passed. The connection buttons in step 1 remain
open under HMD-046.

### HT-029: the computer is Up while it is connected to the link (HM-T11)

Built: a hosted hub keeps the check `Connected` for each device whose host is the link address of a computer
on its link ([hosted-mode.md](proposals/hosted-mode.md) HMD-047, R-143). The link program of the computer
(`anima-link device`, `link/devicelink/presence.go`) keeps one stream open to port 446 of the hub link and
writes the line `here` on it each 15 seconds. The hub link (`link/presence/presence.go`, `link/hublink/hublink.go`) records the time of
the last line, and `devices.list` gives it as `seen`. Each 15 seconds the hub
(`crates/hub/src/upkeep/link_presence.rs`) reads that list. For a computer that was seen in the last
45 seconds it adds the PUSH check `Connected` to the device, if the device does not have it, and reports the
check as Up. For a computer that was seen before and is not seen any more it reports the check as Down one
time, with the message "Not connected"; after that the check gets no report, and the retries of the check
apply. The check opens no port of the computer.

The application starts `anima-link device` and stops it when the application stops
(`apps/desktop/src-tauri/src/link/device.rs`). Thus the computer is Down while the application is closed.

After a start, and after a sleep, the hub does not count the time in which it did not run: each check
`Connected` waits one whole interval again, and no computer is reported Down in the first 45 seconds.

The tests use a hub link and a device link in one process, and the hub program beside a fake control socket.
No test uses a hub of the pool that was made from a new hub image, the real application with the new link
program, or a hub that sleeps and wakes. No test looks at the row in the application. A hub or an application
with the old link program is not tested on a real link: the tests show only that the device link stays in
operation when the hub link refuses port 446.

Do these steps after the hub of the account was made again from the new hub image, with an application that
was built from a checkout that has this change (`link/build.sh` makes the link program).

1. Start the built app as in step 1 of HT-022, and sign in if the app asks. Wait 1 minute. Expected: the row
   of this Mac is Up. It does not show "No checks yet".
2. Open the device of this Mac. Expected: it has one check, `Connected`, and the check is Up.
3. Wait 5 minutes with the app open. Expected: the device and the check are Up, and the history of the check
   shows no Down.
4. Quit the app. Wait 3 minutes. Look at the device list of the hub from a different computer or a phone, or
   run `anima devices list` against the hub. Expected: the row of this Mac is Down. The history of the check
   shows "Not connected". If no second client is available, do step 5 and look at the history of the check
   there.
5. Start the app again. Expected: the row of this Mac is Up again in 1 minute.
6. Only for a free hub that sleeps: quit each client of the account, wait until the cloud says that the hub
   sleeps, wait 10 minutes more, and start the app. Expected: the hub wakes and the row of this Mac is Up. The
   history of the check `Connected` shows no Down for the time in which the hub slept. The history of the
   check `Hub running` shows none for that time.

Result: Open.

On 2026-11-19 the operator saw `pop-os` go Down in Anima on the Mac after quitting the
Linux AppImage. After reopening the AppImage, `pop-os` came back Up. The Linux disconnect
and reconnect behaved as expected. The check history and the free-hub sleep and wake are open.

### HT-031: a hosted hub reaches SSH of a computer on its link (HM-T12)

Built: the path from a hub to a local TCP port of a computer on its link
([hosted-mode.md](proposals/hosted-mode.md) HMD-048, HMD-049, R-143).

- The hub link asks for a port on the stream that the computer keeps open to port 446, and the computer gives
  the connection on a new stream to port 447 of the hub link (`link/dial/`, `link/hublink/hublink.go`,
  `link/devicelink/presence.go`). The computer connects to the port on its own loopback address only, and only
  when the port is in its list of open ports (`link/ports/ports.go`). The list is the file `open-ports` in the
  state directory of the link program of the computer. It is empty at first, and the hub cannot change it.
- `anima-link ports -state <DIR>` shows the list. `anima-link ports -state <DIR> on 22` and `off 22` change
  it, also while the link program runs (`link/cmd/anima-link/device.go`). The ports can be 22 and 5900, and
  3389 on Windows only. The switches in the application are task HM-T13: until then, this command is the only
  way to turn a port on.
- The hub link makes the socket `dial.sock` beside its control socket. The hub connects through it with its
  one connect function (`crates/hub/src/fleet/targets/reached.rs`) when the address is a link address. The TCP
  checks, the TLS checks and each SSH connection of the hub (terminal, files, metrics, the checks over SSH, the
  connection test) use that function. A check that needs ICMP or UDP (Ping, SNMP) on a computer of the link is
  Unknown, with a message that says that the link carries TCP only.
- Not built: VNC and RDP sessions through the path (HM-T14), the switches (HM-T13), Windows (HM-T15).
  Wake-on-LAN is not possible for a computer of the link.

The tests use a hub link and a device link in one process with a relay on loopback, the two programs with the
command `ports`, and the hub beside a fake dial socket that connects to a port on loopback. No test uses a hub
of the pool from a new hub image, the real relay, the SSH server of macOS (Remote Login), or the terminal of
the application. No test uses the hub program and the link program together.

Do these steps after the hub of the account was made again from the new hub image, with an application that
was built from a checkout that has this change (`link/build.sh` makes the link program). HT-029 must show the
row of this Mac as Up first. `<LINK>` is the link program that the application carries, and `<DIR>` is the
state directory that the application gives it: read the two from the output of
`ps ax | grep "anima-link device"` while the application runs.

1. On this Mac, turn on System Settings, General, Sharing, Remote Login. Run `<LINK> ports -state <DIR>`.
   Expected: the answer is `{"open":[]}`.
2. In the application, open the device of this Mac and add a TCP check of port 22. Wait 1 minute. Expected:
   the check is Down, and its message is "the connection failed: permission denied".
3. Run `<LINK> ports -state <DIR> on 22`. Expected: the answer is `{"open":[22]}`. Do not start the
   application again. Wait 1 minute. Expected: the TCP check is Up.
4. On the device of this Mac, add SSH with the user of this Mac and its password or key, and run the
   connection test. Expected: the test shows the host key of this Mac (compare with
   `ssh-keyscan -t ed25519 localhost | ssh-keygen -lf -`). Accept the key.
5. Open a terminal session on the device. Run `hostname`. Expected: the name of this Mac. Open the files of the
   device. Expected: the home folder of the user.
6. Wait 5 minutes with the terminal open, and type in it now and then. Expected: the session does not end.
7. Add a Ping check to the device. Wait 1 minute. Expected: the check is Unknown, not Down, and its message
   says that a computer of the link is reached with TCP only.
8. Run `<LINK> ports -state <DIR> off 22`. Expected: the answer is `{"open":[]}`. Open a new terminal
   session. Expected: it does not open. In 1 minute the TCP check is Down again. The check `Connected` stays Up.
9. Run `<LINK> ports -state <DIR> on 80`. Expected: the command refuses, and the list stays empty.
10. Turn Remote Login off again if it was off before step 1, and remove the checks of steps 2 and 7.

Result: Open.

### HT-077: the switches of the open ports in Settings (HMD-049; task HM-T13)

Built: on the branch `hosted/hm-t13-port-switches`. Settings shows one switch for SSH (port 22) and
one for screen sharing (port 5900) under "Link to the hub", with the setting of the system that each
needs. A switch runs `anima-link ports` of the link program of the application on the device folder.

The tests cover, with a stand-in link program: the list read and changed, a port that the link may
not open, an answer that is not a list, the rows of each system, a change that is refused. Not
covered: the real link program, a real hub that reaches the port, and the window of the application.

1. On this Mac, joined to a hub, open Settings. Expected: under "Link to the hub", the rows "SSH
   (port 22)" and "Screen sharing (port 5900)", both off, each with one line that names the setting
   in System Settings.
2. Turn "Screen sharing" on. Expected: the switch stays on; no window or question of the system
   opens.
3. In Terminal, run `~/.local/bin/anima-link ports -state "$HOME/Library/Application Support/ing.anima.desktop/link/device"`
   Expected: `{"open":[5900]}`.
4. Quit and open the application, then open Settings. Expected: "Screen sharing" is still on.
5. Turn it off. Run the command of step 3 again. Expected: `{"open":[]}`.
6. Open Settings on a computer that has not joined a hub. Expected: no switch of a port.
### HT-070: a hosted hub opens a VNC session to a computer on its link (HMD-048, HMD-049; task HM-T14)

Built: on the branch `hosted/hm-t14-desktop-through-link`. For a device whose host is a link
address, the hub opens a port on its own loopback address for the session and gives the gateway
(guacd) that port; each connection of the port goes through the link to the port of the computer.

The tests cover, with a fake link: a program beside the hub reaches a port of a computer through
the port of the hub, two times in one session; a port that the computer did not turn on gives a
closed connection; the port closes with its session; a device of the network and a hub with no
link get no such port. Not covered: a real gateway, a real computer, Screen Sharing of macOS, the
speed of a session through the relay of the link, and RDP (no link program for Windows yet).

It needs: a hub of the pool from a new hub image that has this build, and an application with the
link program of HM-T12. The steps are for the time when both exist.

1. On this Mac, turn Screen Sharing on in System Settings, General, Sharing. Do not turn port 5900
   on for the link yet.
2. In the application, open the device of this Mac and press VNC. Expected: the session does not
   open, and the message says that the computer did not answer or refused. Nothing else on the
   Mac changes.
3. In Terminal, run `~/.local/bin/anima-link ports -state "<the device folder of the link>" on 5900`
   (or the switch of HM-T13 when it is built). Press VNC again. Expected: the screen of this Mac
   shows in the session after the password of Screen Sharing.
4. Move the mouse and type in a text field in the session for one minute. Expected: the screen
   follows; write how slow it feels.
5. End the session, then turn port 5900 off again. Press VNC. Expected: the session does not open.

Result: Open.

### HT-023: the hash chain of the audit log on the real hub (GH-2 L0, LOG-021 to LOG-028)

Built: migration `0506_events_audit_chain.sql` and the hash chain of the audit log
([design-spec.md](spec/design-spec.md) Section 3.8.2). At its first start the hub links each audit entry
that exists. `anima audit verify` and the MCP tool `anima_audit_verify` check the chain.

The tests use a throwaway database with a few entries. No test ran the migration and the first link
on the real hub, with its year of entries, and no test ran the daily check there.

On the hosted hub (R-169): step 1 links the entries that a hub had before the migration. The hosted
hub is new (R-140), so step 1 is for the self-host path only: do not do it, and write "not done
(R-169)" for it in the result. The first link of the year of entries of the hub on the VPS is thus not
checked by a person. Do steps 2 to 4 on the hosted hub. For `anima audit verify`, use a key for the
command line; if the hub refuses the key, use the MCP tool `anima_audit_verify` and write the refusal
down. If an API key can read the audit log is not verified.

1. Self-host path only. Update the hub, start it, and look at its process log.
   Expected: the hub starts. When the audit log had entries, one line says "audit entries linked in
   the hash chain", with the count.
2. Run `anima audit verify`.
   Expected: "Chain whole". "Links" is the number of audit entries. "Head" shows a number and 64
   hexadecimal characters. Write the head down outside the hub.
3. Change something in the client, for example a tag of a device, and run `anima audit verify` again.
   Expected: "Chain whole", with one more link than in step 2.
4. The next day, open the Logs panel and filter for Error.
   Expected: no event that says "The audit log chain is broken".

Result: Open.

### HT-033: an SSH session on a phone, with the key row

Built: on the branch `mobile/m1-shell` (mobile plan M4-1, MOB-020, RA-050; mockup 8). In the phone
layout an SSH session fills the screen. A bar holds back, the device and the time, "Hide keyboard"
and the session menu. A row of keys (Esc, Tab, Ctrl, Alt, the arrows, `| ~ / -`) sits over the
on-screen keyboard. Ctrl and Alt latch for the next key.

The tests cover the bytes of the latched keys and the time text. On 2026-11-17 a throwaway SSH
server that ran only `cat -v` was used on the iPhone 17 Pro simulator and on the Android emulator:
Ctrl then L gave `^L`, typing worked on iOS, and back kept the session open. No real phone and no
real shell were used.

Later on 2026-11-17 the Android keyboard plugin (`apps/desktop/keyboard`) and the emptied input box
(`sessions/screen/operator/typing.ts`) were added. On the Android emulator with Gboard the key row then
sat directly above the keyboard, and keys tapped on Gboard after typing in the device search arrived in
order ("hello wo" and Backspace gave "hello w"). Before, the keyboard covered the key row and that text
came out as "elloh". The same typing was correct on the iPhone simulator. Only Gboard was tried.

1. Install a build of this branch on an iPhone. Sign in to a hub that has a device with SSH set
   up, and open the device. Tap SSH. Expected: the session fills the screen, the bar shows the
   device name and "SSH" with a time that counts up, and the navigation bar is hidden.
2. Tap the terminal. Expected: the keyboard opens, and the key row is directly above it.
3. Type `ls` and Return. Expected: the list of files. Tap Ctrl, then type `c` while a command
   runs (for example `sleep 30`). Expected: the command stops, and Ctrl is no longer highlighted.
4. Tap the up arrow of the row. Expected: the shell shows the last command again.
5. Tap "Hide keyboard". Expected: the keyboard closes and the key row moves to the bottom of the
   screen.
6. Tap back. Expected: the device list with the navigation bar. The session is still open.
7. Do steps 1 to 6 on an Android phone. Expected: the same results. Before step 1, type a word in
   the device search; then in step 3 type a full sentence. Expected: the text arrives in the order
   typed. If the phone has a second keyboard app (for example SwiftKey or Samsung Keyboard), do step 3
   with it too.
8. On the Android phone, tap the device search. Expected: the navigation bar sits directly above the
   keyboard, with no gap between them.

Result: Open.

### HT-025: a phone joins a hub with an invite, through the link in the app

Built: on the branch `mobile/m1-shell` (mobile plan M1-4, M3-1 and M3-2, MOB-031 to MOB-033, MOB-035, MOB-036). The Go link
runs inside the phone app as a library (`link/cmd/phonelink`, built by `link/build-phone.sh`). "Join a hub", then
"Join with an invite", joins the phone to a hub over the link, and the app reaches the hub at a loopback address.

The tests cover the error codes of the library, a join with text that is not an invite, and a start with no hub. On
2026-11-17 the Android emulator reached the link and wrote its folder, but the emulator had no route to the internet,
so the relay never answered. The iPhone simulator stopped answering before the join. No phone joined a hub.

The "Paste invite" and "Joining the hub" screens (M3-2, `31378b0d`, `6ae435e3`) follow frame 2 of
`docs/mockup/mobile/index.html`. On 2026-11-18 they were measured in a desktop browser at 390 by 844 px, dark; the
joining view had a stand-in for the commands of the shell. They were not seen on the iPhone simulator, on the Android
emulator or on a phone: the keyboard, the safe areas, the paste permission of iOS and the wait for a real hub are not
covered. Steps 6 to 8 are for the simulator and the emulator and need no hub; steps 1 to 5 need real phones.

1. Build this branch for an iPhone and an Android phone (`link/build-phone.sh`, then the Tauri build). On the hub, in
   Settings, make an invite for a new device.
2. On the phone, copy the invite, open the app, tap "Join a hub", then "Join with an invite". Tap Paste, then
   "Join hub". Expected: Paste puts the invite in the field (iOS may ask to allow the paste first); "Joining the hub"
   shows four steps, and "Invite read", "Link started" (with the device key under it) and "Waiting for hub" get a
   check one after the other, within a minute. Tap "Sign in". Expected: the sign-in page of the hub opens.
3. Sign in. Expected: the device list.
4. Put the app in the background for one minute, then open it again. Expected: the device list loads again, with no
   new invite.
5. Settings, Leave hub. Expected: the welcome screen. On the hub, the phone is no longer on the link.
6. On the iPhone simulator and on the Android emulator, open a build of this branch, tap "Join a hub", then "Join
   with an invite". Open `docs/mockup/mobile/index.html` beside it. Expected: the screen looks as the "Paste invite"
   frame of row 2: Back, the title, the field, Paste with a line around it, "Join hub" and "Works once. Not kept.",
   with the same space at each side.
7. Tap the field. Expected: the keyboard opens, the page does not zoom, and "Join hub" stays above the keyboard. Type
   `abc` and tap "Join hub". Expected: a line under the field says that the text is not an invite, and `abc` stays in
   the field.
8. Copy some text in a different app, come back and tap Paste. Expected: the text is in the field (iOS asks to allow
   the paste first). Tap Back. Expected: the screen before it.
9. On each real phone, during step 2, look at "Joining the hub" beside the "Joining" frame of row 2. Expected: four
   rows with a mark each, the device key in machine text under "Link started", and Cancel low on the screen, above the
   home bar. Turn the hub off before a join with a new invite. Expected: after a minute "Waiting for hub" has a red
   mark, a line says that the hub did not answer, and Retry replaces Cancel.

Result: Open.

### HT-032: the containers of a real device, and the log of one (HOST-001, HOST-013; tasks H1 to H4)

Built: the hub domain `crates/hub/src/work/containers/` (`Query.containers`, `Query.containerLog`),
`anima containers list` and `anima containers logs`, the MCP tool `anima_container_list`, and the tab
"Containers" of the device page (`apps/client/src/lib/containers/`). The tests use a test SSH server
that answers with fixed text, a scripted hub and a fake of the hub calls. No test ran the `docker`
commands on a device: the form of the list (`docker ps --format`) ran only against a Docker with no
container, and `docker logs` did not run. No person saw the tab or compared it with its mockup
(`docs/mockup/containers/index.html`).

The check only reads. It starts, stops and changes no container and no server (VPS-005, R-050). The
hub must be of this build; a local hub is sufficient
([setup/local-hub.md](procedures/setup/local-hub.md)). Use a device that runs Docker with at least one
Compose project, with SSH on, its host key accepted and its SSH credential stored in Anima. The SSH
user must be able to run `docker ps`.

1. Run `anima containers list <device>`. Expected: one row for each container that `docker ps -a`
   shows on the device, with the same name, state, status text, image and ports, and the name of
   the Compose project in the last column.
2. Run `anima containers list <device> --json`. Expected: `createdAt` of each container is the time
   that `docker ps` shows, in UTC, and is not null.
3. Run `anima containers logs <device> <name of a container> --lines 20`. Expected: the last 20
   lines of `docker logs --tail 20 <name>`, lines of standard error included, oldest first.
4. Run the same command with `--timestamps`. Expected: each line starts with its time.
5. Run `anima containers logs <device> nosuchname`. Expected: "The device has no container named
   nosuchname." and no log.
6. Run `anima containers logs` with an API key in `ANIMA_TOKEN`. Expected: the hub refuses with
   FORBIDDEN. Run `anima containers list` with the same key. Expected: the list.
7. In an MCP client, call `anima_container_list` for the device. Expected: the same containers. No
   tool gives a log.
8. Open the device in the client and select the tab "Containers". Expected: the containers in
   groups by Compose project, with the running count of each group, and the containers with no
   project last.
9. Select "Log" in one row. Expected: the last 200 lines below the table. Select 1000 lines.
   Expected: more lines, if the container has them. A line with colour codes of a terminal shows
   as text and changes nothing of the page.
10. Compare the tab with its mockup at 1040 px, in the light and the dark appearance. Write down each
    difference.
11. Open the tab for a device with no SSH credential in Anima, and for a device with no Docker.
    Expected: a sentence that says so, and "Retry".
12. Read the log of the hub for the time of the steps. Expected: no name of a container, no image
    and no line of a container log (LOG-007).
13. On the device, run `docker ps -a` again. Expected: no container changed its state because of the
    steps.

Result: Open.

Mac diagnostic check (2026-11-23, branch `t3/macos-docker-discovery`): the automated fixtures
use fake executables and synthetic failures only. No real Docker Desktop or Colima engine,
SSH login environment or socket was tested. This entry remains Open.

14. Use a test Mac with Docker Desktop or Colima already set up, with the SSH user and engine
    that the operator intends Anima to read. Through a non-interactive SSH command as that user,
    run `command -v docker`, `docker context show` and `docker ps -a`. Compare the list with
    `anima containers list <device>` and Hosting > Applications. Expected: the same containers.
    Do not switch contexts or change socket permissions for this check.
15. On a test account where Docker is installed but absent from the non-interactive SSH PATH,
    request the list. Expected: CONFLICT with guidance to check installation and that PATH,
    not a claim that Docker is absent. The CLI, MCP list and client show the hub's guidance.
16. On a test account that already has an unavailable engine, denied socket or invalid context,
    request the list. Expected: UNAVAILABLE with checks for engine, SSH-user access and context;
    no assertion of the exact cause and no raw Docker diagnostic. If no such account is
    available, record that case as not tested. Do not change the personal engine or its access.

### HT-026: the use of AI agent programs from real session files

Built: `crates/daemon-core/src/agent_usage/`, `crates/daemon/src/readers/agent_sessions/`, the hub
domain `crates/hub/src/fleet/agent_usage/` with the migration `1020_agent_usage_schema.sql`,
`anima agents usage`, the MCP tool `anima_agents_usage` and the page "Agent usage" (AIS-018 to
AIS-024, tasks AU-1 to AU-4). The tests use synthetic session files, a scripted hub and the mock
hub. The push test of the daemon runs only on Linux and did not run on the Mac of the build. The
browser specs of the page did not run. No person compared the mockup with the page.

The hub and the daemon must be of this build. A local hub is sufficient
([setup/local-hub.md](procedures/setup/local-hub.md)).

1. Start a hub of this build. On a Mac that has sessions of Claude Code or Codex, enrol and start
   the `anima-daemon` of this build as the launchd agent of the user.
2. Wait 2 minutes. Run `anima agents usage`. Expected: one row for the Mac and each program, with
   sessions, tokens and an estimate. macOS shows no window that asks for access to a folder.
3. Run `anima agents usage --by model,day --days 7`. Compare the rows of one day with what you know
   you ran on that day. Expected: the models are the models that you used.
4. Run `anima agents usage --by repository`. Expected: the names of your repositories, in the form
   `host/owner/name`, with no user name, no token and no path of a folder.
5. Open the page "Agent usage" in the client. Expected: the same numbers as step 2, and under the
   table the text that the cost is an estimate and not the bill of a subscription.
6. Compare the page with its mockup (`docs/mockup/agent-usage/index.html`). Write down each
   difference.
7. Read the log of the daemon. Expected: no text of a session, no title and no path of a folder
   (LOG-007).
8. Add one folder to `excludedFolders` in `agent-usage.json` in the folder of the daemon. Start a
   new session of an AI agent program in that folder, and start the daemon again. Wait 2 minutes.
   Expected: the new session is not in `anima agents usage`.
9. Set `off` in the same file and start the daemon again. Expected: the command and the page say
   that the counts are off in the settings of the daemon of this device.
10. On a Linux computer, install the daemon as a system unit and start it. Expected: the command
    and the page say "This daemon runs as a system unit and cannot see the sessions of a user."
11. Stop and start the daemon of the Mac. Wait 2 minutes. Expected: the numbers of step 2 do not
    change, apart from new use.

Result: Open.

### HT-034: a photo of a phone through the file store (FIL-001 to FIL-005, E0-5 T2 and T4)

Built: on the branch of E0-5 T2 and T4 (files part). The hub keeps files as sealed pieces in
`ANIMA_FILES_DIR`, sealed with a data key of `ANIMA_DATA_KEY_DIR`; the local hub gives both folders in
its root. `anima file upload|download|list|remove` and `anima file archive add|remove` use them.

The tests use a JPEG that the test makes, a generated body of 256 MB + 1 byte, and a store in a
temporary folder. Not covered: a photo of a real camera (with its maker notes, XMP and thumbnail), a
viewer of the operating system, a real network, and a hub that runs as the installed program.

1. Install the local hub of this build and start it. Expected: the root of the hub has the folders
   `data-keys/` and `files/` after the first upload, and `data-keys/engine.key` has the mode 0600.
2. Take a photo with a phone that records the location. Copy it as a JPEG to this computer. Run
   `anima file upload <photo> --owner book:1 --keep-location`. Expected: the answer shows the size and
   the hash; `anima file list book:1` shows the place of the photo in the column LOCATION.
3. Run `anima file download <id> --output copy.jpg`. Expected: "Location removed: yes". Open `copy.jpg`
   in the photo viewer of the system and show its information. Expected: the photo looks the same and
   has no location.
4. Upload the same photo again without `--keep-location`. Expected: LOCATION is `-` for the new file,
   and the folder `files/engine/` holds one piece for the two files.
5. Upload a file of about 200 MB, then download it to a new file, and compare the two with
   `shasum -a 256`. Expected: the same hash. Then try a file larger than 256 MB. Expected: the upload is
   refused, and no new piece is in `files/`.
6. Run `anima file remove <id>` for each file. Expected: the piece goes with the last file.

Result: Open.

### HT-061: sign in to a hosted hub, and the metrics of this computer appear (HMD-053, HMD-054; tasks HM-T17 to HM-T19)

Built: on the branches `hosted/hm-t17-daemon-socket` (the unit of the link makes the socket of the
daemon; the shell enrols the daemon at that socket) and `hosted/hm-t19-daemon-at-sign-in` (the
application enrols and installs the daemon when it opens a hosted hub). They need
the branch `hosted/hm-t24b-shell-link-unit` (the link as a unit that the application watches).

The tests cover: the folder and the socket of the daemon, the arguments of the unit, the origin
`unix:<socket>` for the local address of the link, the search of this computer among the devices,
the one code for each try, the wait for the socket, and each case in which no code is made. Not
covered: a real link, a real daemon, the Keychain and the `LaunchAgent` on a Mac, the user unit and
its sandbox on Linux, the hub of the pool that takes an enrolment and a batch through the link, and
the time until the first numbers show.

It needs: an application of this build on each computer (a trial bundle of this build carries both
programs), and the sign-in to the hosted hub.

On this Mac:

1. Open the application and wait until the Devices page shows. Leave it open for 3 minutes. Nothing
   asks for a password or a question. Expected: after at most 3 minutes the row of this Mac shows
   numbers (processor, memory, disk) in the place of "No metrics".
2. Run `ls -l ~/Library/LaunchAgents/ | grep anima`. Expected: `ing.anima.link.plist` and
   `ing.anima.daemon.plist`.
3. Run `ls -l "$HOME/Library/Application Support/anima-daemon/"`. Expected: `link.sock` (its line
   starts with `srw-------`) and `daemon.json`.
4. Open the device of this Mac, Settings, the panel "Daemon". Expected: "Metrics come from the daemon
   on ...", with a time of the last report that is less than 2 minutes old.
5. Quit the application. Wait 5 minutes. Open it again. Expected: the chart of this Mac has no hole
   for those 5 minutes: the link and the daemon ran with the application closed.
6. Open Agent usage after you used Claude Code or Codex on this Mac. Expected: the page shows counts
   for this Mac (this is also HT-026 on a hosted hub).

On the Linux computer: steps 1, 4 and 5 as written. For step 2 run
`systemctl --user status anima-link.service anima-daemon.service`: both are "active (running)". For
step 3 run `ls -l ~/.config/anima-daemon/`.

Observation (2026-11-19, 19:50 local time; the orchestrating session on the Mac of the operator, a local build 0.8.17 of the first form of these branches, the application already signed in; not a result of the operator): four minutes after the start the link was still the child of the application, with no socket for the daemon; no unit, no copy in `~/.local/bin`, no daemon, and no line in the log. Cause: the hand-over of the link ran only after a sign-in, and the application was signed in already. Corrected on the branch `hosted/hm-t19-daemon-at-sign-in`: the hand-over also runs at each start, and each step writes a line to the log.

Observation (2026-11-20, 04:03 to 04:08 UTC; the orchestrating session on the Mac of the operator, a local build 0.8.17 with the corrected branch, the application already signed in; not a result of the operator): the log said at 04:03:37 "this hub is a hosted one: a unit of the user will keep the device link"; at 04:04:22 "the device link goes to a unit of the user" and "a unit of the user keeps the device link"; `ing.anima.link.plist` was loaded, and the link ran from `~/.local/bin/anima-link` with `-daemon-socket`. At 04:07:31 the log said "the daemon was installed on this computer" and "the daemon of this computer: try 1 of 5: installed"; `ing.anima.daemon.plist` was loaded, and `~/.local/bin/anima-daemon run` ran and was still up a minute later, with the exit status 0 in `launchctl list`. This agrees with steps 2 and 3 on the Mac. Not known at that time: whether the hub received an enrolment and a batch, so step 1 (the numbers on the row) and steps 4 to 6 are open. The first try came about three minutes after the start, later than the plan of this entry: not explained yet.

Observation (2026-11-20; the operator, first-hand to the orchestrating session, with a picture of the Devices page of his hosted hub; relayed to the session that writes this; not a result, only he sets Passed or Failed): his words: "mac os metrics are back". The row of his Mac showed Up, an uptime of 100.00 %, and CPU 85 %, Memory 59 %, Disk 95 %. So the hub of the pool took an enrolment and batches of the daemon through the link. This agrees with step 1 on the Mac. Steps 4 to 6 were not reported. The row of the Linux computer `pop-os` still said "No metrics": it ran an older build, and no Linux build with these branches exists yet, so the Linux part of this entry is not started.

Where to look, with no change of the system: the daemon and the link write their lines to standard error, and a `LaunchAgent` of this build names no file for it, so on a Mac those lines are lost. A push that succeeded shows only at the hub: the row of the device has numbers, and Settings > Daemon of the device says "Metrics come from the daemon" with the time of the last report. `launchctl print gui/$(id -u)/ing.anima.daemon` shows the state, the count of starts and the last exit of the unit; a count of starts that grows means that the daemon ends and is started again. On Linux `journalctl --user -u anima-daemon.service` has the lines.

What the log says when it works (`~/Library/Logs/ing.anima.desktop/Anima.log`), in this order: "this hub is a hosted one: a unit of the user will keep the device link"; about 45 seconds later "the device link goes to a unit of the user" and "a unit of the user keeps the device link"; lines "the daemon of this computer: try N of 5: ...", the last of them "installed"; and "the daemon was installed on this computer".

A cleaning tool can delete a launch agent that it does not know (seen on the Mac of the operator, 2026-11-20: after a clean-up of the disk, `ing.anima.link.plist` was gone and no `anima-link` ran; the log of the application has no line of a removal, so the application did not do it; which tool did it is not known). If numbers stop and `ls ~/Library/LaunchAgents/ | grep anima` does not show both files: an application that holds task HM-T37 puts the unit of the link back after about 30 seconds and writes "the device link of the unit did not answer: the unit was installed and started again"; an older one does it at its next start. The unit of the daemon is not put back while the application runs: start the application again.

If step 1 shows no numbers after 3 minutes: quit the application, open it again and wait 3 minutes
more (a start of the application tries once). If there are still none, write here what
`tail -20 ~/Library/Logs/ing.anima.desktop/*.log` says about the device link and the daemon, and the
output of step 2.

### HT-059: the application hands its link to a unit of the user on a hosted hub (HMD-058, task HM-T24 parts b and c)

Built: on the branch `hosted/hm-t24b-shell-link-unit` (task HM-T24 of
[hosted-mode.md](proposals/hosted-mode.md), parts b and c; R-240). After a hosted hub gives this
computer its access, the shell (`apps/desktop/src-tauri/src/link/kept.rs`) copies `anima-link` to
`~/.local/bin`, has it install the unit of the user, and watches the running link in place of a
child of its own. A computer that is on the link already is handed over at the next start of the
application. When the unit cannot be made, the application runs the link itself as before.

The tests cover: the calls of `anima-link unit` and `ctl status` with a stand-in link, the watch of
a kept link (up, down, up again, and a stop of the application that leaves the unit), the mark of
the folder. Not covered: the copy to the real home folder, `launchctl`, the hand-over inside a real
sign-in, the start of the application with a unit that runs, and an update of the application.

Changed by DEF-007: the copy is `~/Library/Application Support/ing.anima.desktop/link/program/anima-link`,
not `~/.local/bin/anima-link`. In the steps below, read `~/.local/bin/anima-link` as that path, in double quotes.

It needs: this Mac with the application of this build (a trial bundle is enough), signed in to the
hosted hub. `<DIR>` is `~/Library/Application Support/ing.anima.desktop/link/device`; put it in
double quotes in a command, because the path has a space.

1. Open the application and sign in (or let it open the hosted hub as before). Use it for a minute.
   Expected: the hub opens as before. Nothing asks for a password.
2. Quit the application and open it again. Wait 30 seconds. Run `~/.local/bin/anima-link unit show`.
   Expected: `{"installed":true,...}`. The hub opens in the application.
3. Quit the application. Run `~/.local/bin/anima-link ctl -state <DIR> status`. Expected: a JSON
   answer with `"role":"device"`: the link runs with the application closed. On the hub (in a
   browser later, or after you open the application again) the check `Connected` of this Mac did not
   go Down while the application was closed.
4. Log out of the Mac and log in again. Do not open the application. Run step 3's command.
   Expected: the same answer.
5. Open the application. Expected: the hub opens at once; the application log has no line "the
   device link was not handed to a unit of the user".
6. Install a newer build of the application and open it. Run
   `cmp ~/.local/bin/anima-link /Applications/Anima.ing.app/Contents/MacOS/anima-link`. Expected: no
   output (the copy is the program of the new application), and the hub still opens.
7. Only if you want to leave the hub on this Mac: leave it in the application (Settings). Run
   `~/.local/bin/anima-link unit show`. Expected: the file is gone ("No such file"), and
   `ls ~/Library/LaunchAgents/ing.anima.link.plist` finds nothing.
The repair while the application runs (task HM-T37), on this Mac, after step 1 of this check passed: run `launchctl bootout gui/$(id -u)/ing.anima.link` and `rm ~/Library/LaunchAgents/ing.anima.link.plist`, and leave the application open. Expected: after about 40 seconds the file is there again, `pgrep anima-link` prints a number, and the log of the application has the line "the device link of the unit did not answer: the unit was installed and started again". A cleaning tool can do the same as these two commands: it may delete a launch agent that it does not know (seen 2026-11-20, see HT-061).


### HT-083: the sign-out of a hosted hub takes the daemon off this computer and revokes it (HMD-056; task HM-T21)

Built: on the branch `hosted/hm-t21-daemon-removal`. The daemon has the command
`anima-daemon uninstall` (`crates/daemon/src/units/removal.rs`): it stops the user unit or the
`LaunchAgent`, deletes its file, then deletes the token (the Keychain item `ing.anima.daemon` on a
Mac, the file `token` on Linux) and the key cache. The shell has `daemon_remove`
(`apps/desktop/src-tauri/src/daemon/removal.rs`): it runs `uninstall` with
`~/.local/bin/anima-daemon`, then deletes that copy. The client
(`apps/client/src/lib/desktop/daemon/leave.ts`) runs it at Sign out and at Change hub of a hosted
hub, before the logout, and revokes the daemon at the hub.

The tests cover, with stand-ins in temporary folders: the order of the commands for a
`LaunchAgent` and for a systemd user unit, a second removal, a unit that is not loaded, a stop that
cannot run, the token forgotten only after the unit is out, the copy that runs `uninstall` and is
then deleted, a daemon that refuses (the copy stays), the client that removes first and revokes
second, an unreachable hub and its sentence, and a second sign-out with no sentence. Not covered:
the real `launchctl`, `systemctl`, Keychain and `~/.local/bin`, the hub of the pool, and the
Linux code paths, which were read but not run on a Mac (the file token store and the systemd steps).

It needs: an application of this build, the sign-in to the hosted hub, and HT-061 step 1 passed (the
daemon reports).

On this Mac:

1. Before the sign-out, run `ls ~/Library/LaunchAgents/ | grep anima`,
   `ls -l ~/.local/bin/anima-daemon` and `security find-generic-password -s ing.anima.daemon -a daemon-token`.
   Expected: `ing.anima.daemon.plist` is listed, the copy is there, and `security` prints the item
   (it does not print the token with no `-w`).
2. In the application open Settings, press Sign out. Expected: the sign-in page shows, with no
   question of the Keychain and no message.
3. Run the three commands of step 1 again. Expected: no `ing.anima.daemon.plist` (the
   `ing.anima.link.plist` of the link may stay), "No such file or directory" for the copy, and
   "The specified item could not be found in the keychain." from `security`. `pgrep -x anima-daemon`
   prints nothing.
4. Sign in again (from a browser at the address of the hub, or from the application), open the
   device of this Mac, Settings, the panel "Daemon". Expected: "Daemon revoked." Open Logs. Expected:
   a line "Revoked the daemon token of <the name of this Mac>." at the time of step 2.
5. The installation at this sign-in: wait 3 minutes. Known gap (HM-T21 row): the device keeps the
   source Daemon, so the application does not install the daemon again; write down what you see.
   To install it again for the next steps, change the metrics source of this Mac to None in its
   Settings, then quit and open the application; HT-061 step 1 then applies.
6. With the daemon installed again, turn the network off (Wi-Fi off), press Sign out. Expected: the
   Settings page stays and says "The daemon is removed from this computer, but the hub could not be
   reached and still lists it. Revoke the daemon on the page of this computer in Devices when the
   hub answers." The commands of step 1 show the same as in step 3. Turn the network on, sign in,
   open the panel "Daemon". Expected: the daemon is not shown as revoked (no "Daemon revoked."); its
   readings are stale. Press "Revoke daemon" there.
7. On the Linux computer, steps 1 to 3 with `ls ~/.config/systemd/user/ | grep anima`,
   `ls -l ~/.local/bin/anima-daemon` and `ls ~/.config/anima-daemon/`. Expected after the sign-out:
   no `anima-daemon.service`, no copy, no file `token` in the folder of the daemon, and
   `systemctl --user status anima-daemon` says that the unit could not be found.

### HT-129: the one-line installation of the link and of the daemon on a computer with no application (task HM-T33, R-240 c)

Built: the earlier installer is merged (`d689ef6fe`, `d2c46760d`). The explicit Linux lingering offer
(R-447) is built locally on `t3/linux-lingering-consent`, pending review and merge. The design is Section 8.1 of
[hosted-mode.md](proposals/hosted-mode.md). The hub has two new calls
(`crates/hub/src/fleet/link/graphql/computer.rs`): `createComputerInstall(name)`, which a signed-in
operator makes, gives a link invite and a one-time claim; `claimComputerEnrolment(claim, os)`, which only
the computer that joined with that invite can send through its link, adds the computer to the devices in
the site `Link` with the kind `server` and gives a daemon enrolment code. `anima link install <name>`
shows the two as one install code. The script `deploy/bin/anima-install` asks for the code at the terminal with no echo,
checks the SHA-256 of each program, joins the link, installs the unit of the link with the socket of the
daemon, claims the code through that socket, enrols the daemon at the socket and installs its unit. It
installs units of the user only and refuses root. `--remove` takes it all out again.

The tests cover: the hub calls with a fake link (the claim works once, only from the computer that
joined: a try from a different device of the link spends it, a try from off the link does not; the device
is added once; a second install gives a claim and no invite; a new install cancels the open invites of its
name; no install code for a name that two devices of the link have; no secret in an entry or a log); the
script with a fake release folder and stand-ins of the two programs and of `curl` (the order of the steps,
the claim through the socket of the daemon, a wrong SHA-256 of each program, a second run, a refused claim,
a line for a different computer, the unit of the application also when its state folder only starts like
this one, an answer of `unit show` that is not a plain path, a daemon that the script did not enrol, the
removal, and no secret in an argument or the output). Not covered: the prompt at a real terminal, the real link,
the real daemon, `systemd` and `launchd`, a real hub, matching published release artifacts
(the publication code is present but availability is not checked here) and the page of the web client (not built).

It needs: a hub of this branch with a link (a hub of one's own in the link mode, or a hub of the pool
with an image of this branch); `anima` of this branch signed in to that hub with a login token; a Linux
x86_64 computer (a VM is good) with no application of Anima, a user that is not root, and `curl`; the
AppImage of a trial build of this branch. Do not use a Mac that has the application: the script stops
there, and it must not touch the units of the application.

The amendment has fixture coverage for exact terminal consent, refusal, EOF, interruption, piped
input, explicit `--enable-linger`, an already enabled user, unreadable status, command failure,
a failed verification, the current numeric user, root refusal and the macOS exclusion. The terminal
fixture uses Python 3 and a pseudo-terminal. All service commands are stand-ins; this is no proof
of real permissions, systemd behavior, a logout or a reboot. Use an authorized disposable Linux
VM for those checks. Do not use the disabled Dawarich server.

1. On the Linux computer, as the normal user, make a release folder from the AppImage:
   `./Anima_<version>_amd64.AppImage --appimage-extract usr/bin/anima-link usr/bin/anima-daemon`, then
   `mkdir -p ~/rel/linux-x86_64/0.0.1 && cp squashfs-root/usr/bin/anima-link squashfs-root/usr/bin/anima-daemon ~/rel/linux-x86_64/0.0.1/`
   and `sha256sum ~/rel/linux-x86_64/0.0.1/*`. Copy `deploy/bin/anima-install` of the branch to `~/anima-install`.
   Expected: two SHA-256 values.
2. On your own computer, run `anima link install build-1`. Expected: one line that starts with
   `anima-install.1.` on standard output, and the expiry on standard error.
3. On the Linux computer, within 15 minutes, run
   `sh ~/anima-install --version 0.0.1 --target linux-x86_64 --link-sha256 <hex> --daemon-sha256 <hex> --from ~/rel`,
   and paste the code at the prompt "Paste the install code". Expected: the code is not shown while you
   paste it, and it is not in `history`; no password is asked; the last lines say that the computer is a
   device of the hub and how to remove it. With lingering off, the prompt explains its effect on
   all user units. Answer `no`: enrollment stays installed and lingering stays off.
4. Run `systemctl --user status anima-link.service anima-daemon.service`. Expected: both are active.
   `ps -eo args | grep -c anima-install` shows no code in any process.
5. Open Devices of the hub. Expected: within one minute a device `build-1`, kind server, Linux, in the site
   `Link`, with metrics from its daemon.
6. Run step 3 again with the same code. Expected: it stops with "this computer is on the link already"
   (the code holds an invite, and the computer joined), and the device keeps its metrics.
7. Make a new code with `anima link install build-1`; run step 3 with it. Expected: no new join (the code
   has no invite), the daemon enrols again, the device in Devices is the same one, with no second
   `build-1`.
8. Change one letter of `--link-sha256` and run step 3 with a new code. Expected: "its SHA-256 differs.
   Nothing was installed." and the two units still run.
9. Log out of the Linux computer and wait 2 minutes. Expected, when lingering is off: the device goes
   stale (the units stop at the logout). Log in again: the metrics come back.
   Make a new code, repeat step 3 and answer `yes` at the lingering prompt. Expected: no password
   prompt or sudo; `loginctl show-user "$(id -u)" -p Linger --value` says `yes` before the installer
   reports enabled. If local policy denies the command, enrollment stays installed, the command
   exits unsuccessfully and names a separate command to ask an administrator to authorize.
   With lingering enabled, log out and watch from another computer for 2 minutes. Expected:
   fresh metrics continue. Reboot the VM without logging in. Expected: fresh metrics resume
   after the network returns. Record logout and reboot separately; neither is proved by `Linger=yes`.
   Repeat with a new code on standard input: without `--enable-linger`, it never prompts or changes
   lingering. With an explicit `--enable-linger`, it attempts the same authorized change and checks
   its state. A piped code followed by `yes` must not grant consent.
10. Run `sh "${XDG_DATA_HOME:-$HOME/.local/share}/anima-link/anima-install.sh" --remove`. Expected: no
    unit of Anima in `systemctl --user list-units 'anima-*'`, no `~/.local/bin/anima-daemon`, no folder
    `anima-link` or `anima-daemon`, and the sentence that the hub still lists the computer.
    Lingering stays as it was: removal must not disable other user units. Restore the VM snapshot
    after the check if you need to undo this system setting.
11. Optional, on a Mac with a second user account that has never run the application: steps 1 to 5 and 10
    with `--target darwin-universal`, the two programs of a signed trial build
    (`Anima.ing.app/Contents/MacOS/`) and `shasum -a 256`. Expected: the same, with `launchctl print
    gui/$(id -u)/ing.anima.link` and `ing.anima.daemon` running.
12. On the Linux computer, install the daemon alone with its own command (MET-019) for a different
    device, then run step 3 with a new code. Expected: it stops with "a daemon of Anima is enrolled for
    this user already", and the daemon of MET-019 still runs.

State: Open. Not run.

### HT-112: a newer application replaces the daemon of this computer and keeps its enrolment (HMD-055; task HM-T20)

Built: on the branch `hosted/hm-t20-daemon-update`. The daemon has the command
`anima-daemon --version` (`crates/daemon/src/cli.rs`), which prints `anima-daemon <version>`. At each
start the shell (`apps/desktop/src-tauri/src/daemon/update.rs`) runs `--version` with the daemon that the
application carries and with the copy `~/.local/bin/anima-daemon`. When the carried daemon is newer, or the
copy prints no version (a daemon from before this task), the shell first stops the unit with
`anima-daemon stop` of the carried daemon (`launchctl bootout`, or `systemctl --user stop`). Then it moves
the copy to `anima-daemon.previous`, writes the new copy beside it as a new file and renames it into place,
then runs `anima-daemon install` with the new copy, which writes the unit again and starts it. Then it
deletes `anima-daemon.previous`. It does not enrol again, it signals no other process (the holder of the
agent threads stays) and it does not wait for threads. An equal or older carried daemon changes nothing.
When the copy or the start fails, the copy of before goes back and its unit starts again. The log of the
application has one line for each result. The systemd units have `KillMode=process`, so that a stop or a
restart of the daemon does not kill the holder (THR-113).

The tests cover, with stand-in daemons in temporary folders: the order stop, new file, start, with the
file of before kept at `anima-daemon.previous` (its inode) until the start; a stand-in holder that is not
signalled; the same version; an older carried daemon; a copy that prints no version; a carried daemon
that prints no version; no copy; a stop that fails; a copy that fails after the stop (the copy of before
goes back and starts); a unit that does not start; and an update that a stop of the application cut.
Not covered: the real `launchctl`, `systemctl`, Keychain and `~/.local/bin`, the code signature of a real
copy on a Mac, a real holder with a real thread, and a real hub.

It needs: two applications of this branch with different versions, made with
`apps/desktop/src-tauri/trial-bundle.sh <version>` (for example `0.0.2` first, then `0.0.3`), the
sign-in to the hosted hub, and HT-061 step 1 passed (the daemon reports).

On this Mac:

1. Install and open the application of the lower version. Sign in to the hosted hub and wait until the
   device of this Mac shows its metrics (HT-061 step 1). Run `~/.local/bin/anima-daemon --version` and
   `launchctl print gui/$(id -u)/ing.anima.daemon | grep pid`. Expected: `anima-daemon 0.0.2` and a pid.
   Write down the pid.
2. Quit the application. Install the application of the higher version over it and open it. Wait one
   minute. Expected: no sign-in, no question and no message.
3. Run the two commands of step 1 again, and `ls ~/.local/bin/`. Expected: `anima-daemon 0.0.3`, a pid
   that is not the pid of step 1, and no file `anima-daemon.previous`. The log of the application
   (Settings, Logs of the application) has the line "the daemon on this computer was replaced by the
   newer one of the app".
4. In the application open Devices. Expected: one device for this Mac, with new metrics after one minute.
   On the page of this Mac, Settings, the panel "Daemon" shows the same daemon as before: no new
   enrolment, and no "Daemon revoked.".
5. Run `codesign --verify --verbose ~/.local/bin/anima-daemon`. Expected: "valid on disk".
6. Quit the application. Install the application of the lower version again and open it. Wait one minute.
   Run `~/.local/bin/anima-daemon --version`. Expected: `anima-daemon 0.0.3`; the log has the line "the
   daemon on this computer is newer than the one of the app; it stays".
7. A thread during the update. Install the application of the lower version again, but first make a
   third application of a higher version (for example `0.0.4`). In the application start an agent thread
   and give it a task that runs for some minutes. While it works, quit the application, install the
   application of `0.0.4` and open it. Expected: the daemon is replaced as in step 3, the thread goes on
   and finishes its task, and `pgrep -fl "anima-daemon holder"` shows the same pid as before the update:
   the holder keeps the build of before until its last thread ends. The page of the threads says that the
   holder is older than the daemon (the T3 session adds that sentence).
8. On the Linux computer, steps 1 to 4 with the AppImages of the two versions and
   `systemctl --user show -p MainPID anima-daemon` in place of `launchctl print`. Expected: the same.
9. On the Linux computer, start an agent thread, then run `systemctl --user restart anima-daemon`.
   Expected: after the restart the thread is still idle or working, and `pgrep -fl "anima-daemon holder"`
   shows the same pid as before. The runner connects to the holder again in about 30 seconds; while no
   runner runs, the page shows the link as down.
10. Only after the model cycle wiring of the Level 1 model service is in `dev` (its sweep at the start of
    the daemon and its stop of the model servers at a stop); until then nothing starts a model server, and
    this step waits. The rule, agreed between this task and the model service on 2026-11-21 and recorded
    with the model service's finding of the kill mode: `KillMode=process` stays, so the holder and each
    process below it outlive each stop, crash and update of the daemon. Each model server runs in a
    cgroup of its own, `anima-model-<server>-<start>`, directly below the cgroup of the unit; the daemon
    ends these at its stop, and at its next start it kills what a crash left in them. Nothing else is
    signalled. On the Linux computer with a GPU: start an agent thread and a model server, and write down
    `nvidia-smi --query-gpu=memory.used --format=csv` and the pid of `pgrep -fl "anima-daemon holder"`.
    Run `systemctl --user kill -s KILL anima-daemon` and wait until
    `systemctl --user show -p MainPID anima-daemon` shows a new pid. Expected: no `anima-model-` cgroup
    under the cgroup of the unit holds a process that the crashed daemon started
    (`systemd-cgls --user-unit anima-daemon`), the GPU memory of that server is free, the holder has the
    same pid, and the thread still answers. Then `systemctl --user stop anima-daemon` with a model
    server running. Expected: the server process is gone and the holder stays. Not for macOS: there the
    model servers have no cgroup and `KillMode` does not apply; the model service checks that case.
11. Added by the branch `fix/daemon-keychain-wait` (R-321). On this Mac, steps 1 to 6 need two
    applications made with `SIGN_IDENTITY` set to the Developer ID identity of the operator: an ad hoc
    trial build no longer replaces the daemon by itself. Then make two ad hoc trial builds (no
    `SIGN_IDENTITY`) of a lower and a higher version, and do steps 1 and 2 with them. Expected: the copy
    stays at the lower version, no window of the Keychain opens, and the log of the application has the
    line "the daemon on this computer is older than the one of the app, but this build has no Developer ID
    signature: the Keychain would ask again for the new daemon, so it stays".
12. A step that does not end (R-322). The log of the application has one line for each step
    of an update that failed, with the name of the step (`stop`, `install of the new copy`, `install of the
    copy of before`) and its code, and the line "the daemon update: the copy is older than the daemon of
    the app; replacing it" before the first step. The case of a Keychain that waits is HT-117.

### HT-117: the daemon of this Mac waits for the person in the Keychain and does not stop (MET-013, MET-019; R-322)

Built: on the branch `fix/daemon-keychain-wait`. Each read of the token and of the key cache in the
Keychain runs on a thread of its own and the daemon waits 5 s at most (`crates/daemon/src/keychain_wait.rs`);
one read is in flight for each item. `anima-daemon install` counts a read that waits as installed: it writes
the LaunchAgent and starts it (`crates/daemon/src/units/install.rs`). `anima-daemon run` does not end on
such a read: it logs once "this computer's daemon needs you to allow it in the Keychain" and reads again
every 30 s, after 10 minutes every 5 minutes (`crates/daemon/src/runtime/token_wait.rs`). While it waits,
the file `keychain-waits` is in `~/Library/Application Support/anima-daemon/`; the application reads it
(`apps/desktop/src-tauri/src/daemon/keychain.rs`) and the page Agent usage of a hosted hub, while it has
no counts, says "The daemon of this computer needs you".

The tests cover, with stand-ins and no Keychain: a read that ends in time; a read that does not end, with
no second read started while it is in flight and its answer given to the next read; a read whose thread
ends with no answer; the schedule of the reads; the mark; the run that waits and then gets its token;
`install` that takes a wait for installed; the sentence of the page. The branch
`fix/daemon-keychain-writes` adds, with stand-ins: a write that does not end gives "waits" within its
deadline and no second write starts while it is in flight; a read and a write of one item never run at
once; a renewed token whose save waits is kept unused and stored at a later try, on the schedule of the
reads, and is used or kept, never dropped, when a later save fails otherwise; a change of the token
store drops it and its mark; a save of the key cache that waits is tried again on that schedule, and a
delete that waits is owed until it answers; the end of a run whose refused token cannot be deleted;
`enrol` reads the store before it sends the code (a token file that cannot be read sends nothing), and
says that the code is spent after a save that fails. Not
covered: the real Keychain and its window, `launchctl`, the real time of the reads, and a renewal that
waits (it needs a token in its last 30 days).

It needs: this Mac with the daemon installed and reporting (HT-061 step 1), and two ad hoc trial builds of
this branch (`apps/desktop/src-tauri/trial-bundle.sh <version>` with no `SIGN_IDENTITY`), A installed
first. Each ad hoc build is a new program to the Keychain, so build B makes the window of macOS open.

1. Quit the application. Install build B in `/Applications`, but do not open it. Run
   `cp /Applications/Anima.ing.app/Contents/MacOS/anima-daemon ~/.local/bin/anima-daemon`, then
   `time ~/.local/bin/anima-daemon install`. A window of macOS asks whether `anima-daemon` may use its
   item in the Keychain: do not answer it yet. Expected: the command ends in less than 10 s with
   "Installed ... and started the daemon."
2. Run `ls ~/Library/Application\ Support/anima-daemon/keychain-waits`,
   `launchctl print gui/$(id -u)/ing.anima.daemon | grep -E 'pid|ANIMA_DAEMON_LOG'`. Expected: the file is
   there; the unit has a pid and `ANIMA_DAEMON_LOG => file`.
3. Wait two minutes. Run `grep -c "needs you to allow it in the Keychain" ~/Library/Logs/Anima/anima-daemon.log`
   and `ps -M <pid> | wc -l` two times, one minute apart. Expected: the count is 1; the pid does not
   change (no restart); the number of threads does not grow; only one window of the Keychain is open.
4. Open the application (build B). Open Agent usage on the hosted hub while it shows no counts. Expected:
   the sentence "The daemon of this computer needs you: macOS asks whether it may read its key in the
   Keychain. ..." The log of the application has "the daemon of this computer waits for you to allow it in
   the Keychain".
5. In the window of macOS, type the password of the Mac and click Always Allow (a second window can open
   for the key cache of the daemon; allow it too). Wait one minute. Expected: the daemon log has "the
   Keychain answered the read of the token" and "the daemon is running"; the file `keychain-waits` is gone;
   the Mac row in Devices shows new metrics.
6. Quit and open the application. Expected: Agent usage no longer says that the daemon needs you.
7. Added by the branch `fix/daemon-keychain-writes` (R-322, writes and deletes): each write and delete
   of the Keychain is bounded as the reads are, and `enrol` reads the token before it sends the code.
   It needs a third ad hoc build C of that branch, and a new enrolment code of this Mac (the
   enrolment gives the Mac a new token). Quit the application. Run
   `cp /Applications/Anima.ing.app/Contents/MacOS/anima-daemon /tmp/anima-daemon-c` with build C in
   `/Applications`, then `time /tmp/anima-daemon-c enrol -` and paste the code. Do not answer the
   window of macOS. Expected: the window stays open while the command waits; the command ends after
   about 2 minutes (`enrol` waits 120 s for the person) with "the code was not sent: allow the
   daemon in the Keychain ..."; `pgrep -f anima-daemon-c` prints nothing. Then run
   `/tmp/anima-daemon-c enrol -` again with the same code, type the password of the Mac and click
   Always Allow in the window within 2 minutes. Expected: "Enrolled ...": the code was not spent by
   the first try. Last, run
   `cp /tmp/anima-daemon-c ~/.local/bin/anima-daemon` and `~/.local/bin/anima-daemon install`, and
   allow it in the Keychain if macOS asks. Expected: the Mac row in Devices shows new metrics.

Result: Open.

### HT-132: the device page of the hub says that the daemon of this Mac needs you in the Keychain (R-364)

Built: on the branch `hosted/daemon-keychain-need`. The hub keeps what the daemon of a device waits for
(`metrics.daemons.need`, migration 0722), serves it as `Device.daemonNeed` and takes it with the mutation
`setDaemonNeed` (`crates/hub/src/fleet/metrics/graphql.rs`); the next accepted batch of the daemon clears it
(`crates/hub/src/fleet/metrics/ingest/store.rs`, `take_batch`). The application reads the mark file of R-322 at
its start and each minute, signed in to any hub, and calls the mutation for the device of this computer when the
mark appears or goes (`apps/client/src/lib/desktop/daemon/need.ts`). The chart area of the device page gives the reason line in place of
"Waiting for metrics", in the words of Agent usage (`keychainNeedLine` in
`apps/client/src/lib/desktop/daemon/state.svelte.ts`): on this Mac it speaks of "this computer", on any other client
it names the device and says "Allow it there".

The tests cover: the mutation, the event of a change, a second call that changes nothing, the clear by a batch
and by a new token and the event of each, a need not set just after a batch, no need on a device whose source is
not DAEMON, NOT_FOUND for a device with no daemon token, the refusal of an API key; `anima daemon need`
and `anima_daemon_set_need` against the scripted hub; the reading each minute and the call only on a change, a
mark that was not read, a sign-out, a refusal that settles the reading and a turn that does not end, with
stand-ins for the shell and the hub; the texts of the page. Not covered: the real Keychain and its window, the
real mark file, the real hosted hub, and the page seen from a second computer.

It needs: this Mac with the daemon installed and reporting (HT-061 step 1), two ad hoc trial builds A and B of a
build that holds this branch (as for HT-117), A installed first, and a second computer or a browser signed in to
the same hosted hub.

1. Do HT-117 steps 1 and 2 with build B: the window of macOS is open and not answered, and the file
   `~/Library/Application Support/anima-daemon/keychain-waits` is there.
2. Open the application (build B) and sign in to the hosted hub. Wait one minute. Expected: the log of the
   application has "the daemon of this computer waits for you in the Keychain: the hub knows".
3. On the second computer (or in the browser), open Devices, then this Mac, tab Overview, range 1 hour (wait
   until the hour has no samples). Expected: the chart area says "The daemon of <this Mac> needs you: on that
   Mac, macOS asks whether it may read its key in the Keychain. Allow it there." On this Mac, in the
   application, the same page says "The daemon of this computer needs you: macOS asks whether it may read its
   key in the Keychain. Type your password in that window and click Always Allow. Metrics and counts appear
   here some minutes later." Nothing else on the page moves or changes size.
4. Run `anima daemon status <this Mac>` and `anima event list` on the second computer. Expected: the status
   has "Daemon needs: a person to allow it in the Keychain"; one event "The daemon on <this Mac> waits for a
   person to allow it in the Keychain."
5. Quit the application. In the window of macOS, type the password of the Mac and click Always Allow. Wait one
   minute, then reload the page of step 3. Expected: the page no longer gives the reason line of step 3 (the
   chart area shows values), with the application still closed; `anima event list` on the second computer has
   one event "The daemon on <this Mac> no longer waits for a person." (the batch of the daemon cleared it).
6. Open the application again and wait one minute. Expected: no new event of the daemon need; the log of the
   application has "the daemon of this computer waits for nothing: the hub knows" at most once.

Result: Open.

### HT-068: a Linux computer whose `~/.local/bin` its group can write gets the link as a unit and the daemon (DEF-007)

Built: on the branch `fix/link-private-folder`. The shell (`apps/desktop/src-tauri/src/link/kept.rs`) copies
`anima-link` to `<application>/link/program/` (`~/.local/share/anima/link/program/` on Linux), which the
application makes, and no longer to `~/.local/bin`. A unit of an earlier application that runs
`~/.local/bin/anima-link` is moved to the new copy at the next start. The log has the cause when the link
refuses the unit.

The tests cover: the paths of the copy, and that a unit of an earlier application is found by its copy in
`~/.local/bin`. Not covered: the copy into a real home folder (the check of the folders refuses the temporary
folder of a test), systemd and `launchctl`, the install of the daemon, and the metrics at the hub.

Seen by the session that wrote this (2026-11-20, on `pop-os`, with the desktop program of this branch in the
0.0.3 AppImage; not a result): "a unit of the user keeps the device link"; `anima-link.service` active; the link
ran from the new copy with `-daemon-socket`; the socket was made; `~/.local/bin/anima-link` was deleted.

It needs: `pop-os` (Pop!_OS 24.04, `~/.local/bin` mode 775), an AppImage that holds this branch, the sign-in to
the hosted hub; for step 5, this Mac with the unit that an earlier application made.

1. On `pop-os`, run `stat -c %a ~/.local/bin`. Expected: `775` (the case of the defect). Do not change it.
2. Open the AppImage and sign in. Wait two minutes. Expected: `systemctl --user is-active anima-link.service`
   prints `active`, and `ls ~/.local/share/anima/link/program/anima-link` finds the file.
3. Run `systemctl --user is-active anima-daemon.service`. Expected: `active`. The log of the application
   (`~/.local/share/ing.anima.desktop/logs/Anima.log`) has "the daemon of this computer: try N of 5: installed".
4. On the hub, open Devices. Expected: the row `pop-os` shows CPU, Memory and Disk, not "No metrics".
5. On this Mac, install the application of this branch over the one before and open it. Wait one minute.
   Expected: `launchctl list | grep ing.anima.link` shows the unit; `ls ~/.local/bin/anima-link` finds nothing;
   the copy is in `~/Library/Application Support/ing.anima.desktop/link/program/`; the Mac row still shows metrics.

Result: Open. Steps 1 to 4 passed (operator, 2026-11-20: "all reporting now", with a picture of Devices), with
the 0.0.4 AppImage of `main` (`19dc3510`) on `pop-os`: the row `pop-os` showed CPU, Memory, Disk and VRAM.
Step 5 is not done.

### HT-050: the device link runs as a unit of the user (HMD-058, task HM-T24 part a)

Built: on the branch `hosted/hm-t24-link-unit` (task HM-T24 of
[hosted-mode.md](proposals/hosted-mode.md), part a; R-240). `anima-link unit install` writes a
`LaunchAgent` (macOS) or a systemd user unit (Linux) that runs `anima-link device`, and starts it;
`unit remove` stops it and deletes the file; `unit show` says whether it is there (`link/unit`). The
application does not use the command yet.

The tests cover: the text of the two unit files, the commands and their order, the refusal of a value
that could break out of a unit file, of a program inside an application, and of a program that other
users can replace; the writing and the removal of the file with commands that are not run. Not
covered: `launchctl` and `systemctl` themselves, a login, and a link that runs from the unit.

It needs: a computer with a device link that joined a hub (Section 3 of
[link.md](procedures/setup/link.md)); `<DIR>` is its state directory and `<PORT>` a free port, for
example 41001. Stop each `anima-link device` and the Anima.ing application first.

1. Copy the program to a folder that stays: `mkdir -p ~/.local/bin && install -m 0755 <anima-link of
   this build> ~/.local/bin/anima-link`.
2. Run `~/.local/bin/anima-link unit install -state <DIR> -listen 127.0.0.1:<PORT>`. Expected: no
   output and exit code 0. No password is asked.
3. Run `~/.local/bin/anima-link unit show`. Expected: `{"installed":true,"file":"..."}`.
4. Run `~/.local/bin/anima-link ctl -state <DIR> status`. Expected: a JSON answer with
   `"role":"device"` and `"local":"127.0.0.1:<PORT>"`.
5. Log out and log in again (or start the computer again). Do not open the application. Run step 4
   again. Expected: the same answer. On the hub, the device shows as connected.
6. Run the command of step 2 from the application: `/Applications/Anima.ing.app/Contents/MacOS/anima-link
   unit install -state <DIR> -listen 127.0.0.1:<PORT>`. Expected: a refusal that says that the program
   is inside an application.
7. Run `~/.local/bin/anima-link unit remove`, then steps 3 and 4. Expected: `"installed":false`, and
   step 4 fails because no link runs.

### HT-049: the application carries `anima-daemon` (HMD-052, task HM-T16)

Built: on the branch `hosted/hm-t16-daemon-in-bundle` (task HM-T16 of
[hosted-mode.md](proposals/hosted-mode.md); R-206). `apps/desktop/src-tauri/trial-bundle.sh` and the
bundle step of the builder (`apps/desktop/src-tauri/src/builder/carried/rust_programs.rs`) build
`anima-daemon` and name it in `bundle.externalBin`; `check-mach-o.sh` and the check of the AppImage in
the release workflow expect it.

The tests cover: the lists of programs of the builder and of the Mach-O check. Not covered: a real
bundle. No bundle was made with this change, so nothing shows that Tauri takes the seventh program,
that the signature and the notary service accept it, or that the shell finds it.

1. Run `apps/desktop/src-tauri/trial-bundle.sh`. Expected: it ends with the place of the
   application, with no error.
2. Run `ls <place>/Anima.ing.app/Contents/MacOS`. Expected: eight files, and `anima-daemon` is one.
3. Run `<place>/Anima.ing.app/Contents/MacOS/anima-daemon --help` (or with no argument). Expected:
   the usage text of the daemon, not an error of the system.
4. After the next release from `main`: the jobs `macos` and `linux` of the release workflow pass
   their checks of the carried programs, and the notary step accepts the application. Expected: the
   release is published. If a check fails, write its message here.

### HT-044: the application does not start Tailscale on a hosted hub (DEF-005)

Built: on the branch `fix/install-daemon-link` ([DEF-005](work-items/defects/DEF-005.md)). For a hub at a
port of this computer the client no longer asks which computer this is over the VPN
(`apps/client/src/lib/desktop/this-machine.ts`, `apps/client/src/lib/hub/address.ts`), so the shell
does not run the Tailscale client.

The tests cover: for such a hub the client sends no question to the hub and none to the shell; for
an `https` hub it asks as before. Not covered: the real application, the real Tailscale application
of macOS, and that no other path starts it.

It needs: this Mac with the Tailscale application installed, the application of this build, and the
sign-in to the hosted hub.

1. Quit Tailscale (its menu, "Quit"). In Activity Monitor, look for "Tailscale". Expected: no such
   process.
2. Open Anima.ing on the hosted hub. Open Devices. Expected: Tailscale does not start.
3. Open the device of this Mac and press "+ VNC". Expected: Tailscale does not start. The button
   shows a result of the test; it does not open System Settings (that part waits for HM-T13 and
   HM-T14).
4. Open the settings of the device (the panel "Daemon"), and press "Add device" on the Devices page
   and close the form. Expected: Tailscale does not start.
5. Look again in Activity Monitor. Expected: no process "Tailscale".

### HT-055: the sign-in with the Anima.ing account on a phone, to the hosted hub (mobile plan M3-4)

Built: on the branch `mobile/account-sign-in` (mobile plan M3-4; MOB-017, MOB-030; HMD-032 to HMD-035, HMD-043). The
phone app has the cloud commands of the desktop app (`apps/desktop/src-tauri/src/cloud.rs`), so "Sign in" and "Sign up"
on the first screen are on. The steps are those of the desktop app: a code, the page of the account in the browser of
the phone (`phone_browser.rs`), "Your hub is starting", then the link in the app joins the hub (M3-1) and the device
list opens. The phone gives the cloud a name that it makes one time and keeps, `iphone-` or `android-` with six
hexadecimal digits.

The tests cover the answers of WorkOS and of the cloud, the name of the phone, the refresh token in memory, the check
of the address that the browser gets, and the choices and the words of the screens. The shell compiles for the iPhone
simulator and for Android with the stable Rust toolchain of this Mac. The steps of the sign-in were seen in a desktop
browser at 390 by 844 px with a stand-in cloud. Not covered: no build ran on a simulator, an emulator or a phone; no
phone called WorkOS or the cloud; the browser of a phone was not opened; no phone joined a hosted hub. The join
through the link in the app is also not proven (HT-025).

This build keeps the refresh token and the hub token in memory (OD-M7): after the app is closed and opened again, the
person signs in again. That is correct for this check and not for a release (MOB-006, task M5-1).

Steps 1 to 4 need no real phone. Use the Android emulator with a route to the internet, or the iPhone simulator.

1. Build this branch for the simulator or the emulator (`link/build-phone.sh`, then the Tauri build). Open the app.
   Expected: the first screen, with "Sign in" and "Sign up" on, and no line "Not on phones yet.".
2. Tap "Sign in". Expected: "Starting", then "Continue in your browser" with a code of eight letters, and the browser
   of the phone opens the page of the account with the same code. If the browser does not open, the line says so, and
   "Open the page" opens it.
3. In the browser, sign in with the Anima.ing account and confirm the code. Go back to the app. Expected: within some
   seconds "Your hub is starting", then "Connecting" with the words "this device", then the device list of the
   hosted hub. No step asks for an invite, an address or a password.
4. On the hub, in Settings, look at the devices of the link. Expected: one device with the name `iphone-…` or
   `android-…`. Close the app, open it, and sign in again. Expected: the device list again, and still one such device
   of this phone on the link, with the same name.
5. Do steps 1 to 4 on a real iPhone and on a real Android phone, on mobile data and on Wi-Fi. Expected: as above.
6. On a real phone, at step 2, do not sign in: tap "Back". Expected: the first screen. Tap "Sign in" again, and in the
   browser refuse the sign-in. Expected: "Sign-in cancelled" with "Try again".
7. On a real phone, look at the steps: "Back" and the button are easy to tap, and no text is smaller than the text of
   the invite steps (HT-025, step 6).

Result: Open.

### HT-053: the iOS archive with a signature, and the build from TestFlight on a real iPhone (mobile plan M5-3, M5-4)

Built: on the branch `mobile/account-sign-in`: `apps/desktop/src-tauri/ios-archive.sh` and
`deploy/bin/phone-build-number` ([mobile-build.md](procedures/setup/mobile-build.md)). The tests cover the rule of the
build number and what the script refuses before a build. On 2026-11-19 the script made an archive with no signature on
this Mac, with the version and the build number that were asked for. Not covered: the mode with a signature (no agent
uses a signing identity), the export of the IPA, the upload, and the application on a phone.

Before step 3 the application must keep its tokens in the key store (task M5-1) if the build is for a person other than
the operator (MOB-006).

1. In Keychain Access, find the name of the Apple Distribution identity (it starts with "Apple Distribution:"). Have the
   App Store profile of `ing.anima.mobile` as a file; it must be made after 2026-11-18 (the mobile plan, "M5-2 pending
   prerequisite").
2. In the repository run `IOS_SIGN_IDENTITY="<that name>" IOS_PROFILE=<that file> sh apps/desktop/src-tauri/ios-archive.sh`.
   Expected: no question about a new certificate or a new profile; the last lines are `version=`, `build=`,
   `signed=yes`, `archive=` and `ipa=`, and the IPA file exists. If the keychain asks to let `codesign` use the key,
   allow it.
3. Upload the IPA with Transporter or with Xcode (Window, Organizer). Expected: App Store Connect takes the build and
   shows it under TestFlight with the version and the build number of step 2. Note each warning of Apple (for example
   about the icons or the export question).
4. Install the build from TestFlight on a real iPhone and open it. Expected: the first screen. Then do HT-055, step 5.
5. Run step 2 again at a later commit of `main` and upload. Expected: App Store Connect takes it; its build number is
   higher.

Result: Open.

### HT-054: the sign-in inside the iPhone application, through WorkOS (mobile plan M3-5, MOB-043)

Built: on the branch `mobile/native-sign-in`. On an iPhone "Sign in" shows the page of the Anima.ing account over the
application (the web authentication session of iOS) and comes back by itself; there is no code and no browser to go
to. The shell uses the authorization code flow of WorkOS with PKCE and listens for the return at
`http://127.0.0.1:47113/sign-in`.

The tests cover the code challenge (the example of RFC 7636), the address of the page, the listener with a real
connection, the check of the state, a stopped sign-in, and the fields of the trade of the code. Not covered: the Swift
part, the page on a screen, a real answer of WorkOS, the refresh after this flow, and the rest of the sign-in
(HT-055). No build of this branch ran on a simulator or a phone.

1. In the WorkOS dashboard, in the production environment: Applications, the application of Anima.ing, the tab
   Redirects. Add `http://127.0.0.1:47113/sign-in`. Do not make it the default. Expected: the dashboard takes it. If it
   refuses the address, write the words of the refusal here and stop.
2. Open a build of this branch on the iPhone simulator or an iPhone. Tap "Sign in". Expected: iOS asks once to let
   "Anima.ing" use a website to sign in; after "Continue" the page of the account shows over the application, with
   the methods of the account (Apple, Google, GitHub, password).
3. Sign in. Expected: the page goes away by itself, with no code shown; "Your hub is starting", then "Connecting",
   then the device list of the hosted hub.
4. Sign out, tap "Sign in" again, and tap "Cancel" on the page of the account. Expected: "Sign-in cancelled" with the
   line "The sign-in was closed." and "Try again".
5. Leave the application open for more than one hour on the device list, then open a device. Expected: no new
   sign-in. (This is the refresh of the session with no secret.)
6. If Safari on the phone is signed in to the account, do step 2 again after a sign-out. Expected: the page signs in
   with no password.

Result: Open.
Observation (2026-11-19; the operator, from screenshots of a local build of `main` at `132c24dc`, version 0.8.16, signed in to his hosted hub; first-hand to the orchestrating session, relayed to the session that writes this; not a result, only he sets Passed or Failed): he pressed "+ VNC" on a row of the Devices list with Tailscale quit. A small panel said "No answer on port 5900. Screen Sharing (or the VNC se", cut off at the edge of the window, with a Close button. He did not report that Tailscale started. This agrees with step 3. Steps 1, 2, 4 and 5 were not reported. The message that is cut off is a fault of the layout, not of this check; the interface session has it.

### HT-043: a reminder reaches a phone through ntfy (E0-7 T2 to T4, REM-001 to REM-010)

Built: on `dev`, and steps 9 and 10 on the branch `engine/e0-7-firings-subscription`. The hub evaluates
reminder rules each minute and sends each firing through the notification channels. `anima reminder`
makes and changes rules, and shows, snoozes and acknowledges firings. `anima reminder watch` is an
open application: while it runs, the hub gives it each firing and sends none to a channel.

The tests use a stopped clock, a database of the test and an HTTPS server of the test in the place of
ntfy. Not covered: the task of each minute in a hub that runs for hours, a real ntfy server and the
ntfy app on a phone, the text on a real lock screen, and a change of the clocks in a real time zone.

1. Run `anima notification` to make an ntfy channel with a topic of 16 characters or more that is
   on by default, and subscribe to the topic in the ntfy app on your phone.
2. Run `anima reminder add --name Stretch --message "Stand up" --trigger
   '{"type":"time","at":"<the time in 3 minutes, as HH:MM>","zone":"<your time zone>"}'`. Expected: the
   rule is shown with the revision 1.
3. Wait for the time. Expected: in not more than 2 minutes the phone shows a notification with the
   title `Stretch` and the body `Stand up`. `anima reminder firings` shows one firing in the state
   `SENT`.
4. Run `anima reminder test <rule>` two times. Expected: two more notifications in the next minutes:
   the cooldown does not stop a test.
5. Run `anima reminder snooze <firing> 2` for a sent firing. Expected: the same notification comes
   again after 2 to 3 minutes. Then run `anima reminder ack <firing>`. Expected: the state
   `ACKNOWLEDGED`, and no more notification of it.
6. Make a rule with the trigger `{"type":"place","place":"<a place of yours>","on":"arrive"}` and
   send a fix of the OwnTracks app from inside the place, after one from outside (HT-040). Expected:
   one notification with the title `Anima` and the body `You have a reminder.`: no name of the rule
   and no name of the place is on the lock screen.
7. Make an ntfy channel with the topic `home`, and a rule that names only this channel. Run
   `anima reminder test <rule>`. Expected: no notification; `anima reminder firings` shows the firing
   as `SUPPRESSED` with the reason `topic_not_random`.
8. Run `anima reminder set <rule> --message "Changed"` for the rule of step 2 in the minute before it
   is due again on the next day, or run `anima reminder disable <rule>`. Expected: a firing that
   waited is `SUPPRESSED` with the reason `rule_changed`, and the phone shows nothing.
9. Run `anima reminder watch` in a second terminal and leave it open. Run `anima reminder test <rule>`
   for the rule of step 2. Expected: in not more than 2 minutes the second terminal shows one line
   with the time, the ID of the firing and `Stand up`, and the phone shows no notification. Stop the
   command with Ctrl-C and run the test again. Expected: the phone shows the notification.
10. Run `anima notify channel topic` two times. Expected: two different topics of 22 characters.

Result: Open.

### HT-063: the hub pulls the points of a Dawarich server (E0-5 T3 and T4, R-261)

Built: on the branch `engine/e0-5-dawarich`. `anima source connect dawarich` connects a Dawarich
server with an API key of its account. The hub then reads `GET /api/v1/points` of that server each
15 minutes and stores each point as one location sample of the provider `DAWARICH`.

The tests use a server of the test that answers with points that the test wrote. Not covered: a real
Dawarich server and its real answers (the names of the fields, the pages, the time form of
`start_at`), a real certificate, a server on a private address of the VPN, and a hub that is hosted
outside your network.

1. In Dawarich, open the account settings and copy the API key.
2. Run `anima source connect dawarich --label Home --url https://<your Dawarich address>` and paste
   the key at the question. Expected: the account is shown with the source `dawarich` and
   "credential stored"; the key is not on the screen.
3. Wait 1 minute, then run `anima source list`. Expected: the account is healthy and its last run
   says how many samples it added.
4. Run `anima location list --from <a day that Dawarich has points for>T00:00:00Z --to <the next
   day>T00:00:00Z`. Expected: rows with the provider `DAWARICH`, with the times and the positions
   that Dawarich shows for that day. A point with no accuracy in Dawarich shows `?`.
5. Run `anima source sync <account>` two times. Expected: the runs add 0 samples when Dawarich has
   no new point: no point is stored two times.
6. Run the command of step 2 with a wrong key. Expected: "The server refused this key.", and the
   account of step 2 still works.
7. If your Dawarich answers only plain `http`, run the command of step 2 with `http://`. Expected:
   the hub refuses the address (OD-E26 permits it for a private address; E0-5 T7 builds it).
8. On a hosted hub, with a Dawarich server that only your home network reaches: run the command
   of step 2. Expected: the hub says that it cannot reach the server; nothing is stored.
9. Run `anima source pause <account>`. Expected: no new run until you resume it.

Result: Open.

### HT-200: plain `http` to a Dawarich server on a private address (E0-5 T7, OD-E26)

State: Open.

Built: `crates/hub/src/engine/sources/acquisition/transport/at_account.rs` sends a plain `http` base only when each resolved address of the host is in 10/8, 172.16/12, 192.168/16, 100.64/10 or fc00::/7; the connection goes to the checked address and no redirect is followed. `anima source connect dawarich` says that the key goes with no TLS. The tests check the ranges and the address of the base with fixtures; they do not reach a real Dawarich server or a real name server.

The risk you accept with plain `http` (OD-E26): the key crosses the private or VPN network with no encryption, and no identity of the server is checked, so a host on that network that takes the address of the server can read the key. Use `https` when the server has it.

Steps and expected results:

1. Run `anima source connect dawarich --label home --url http://<private address of the server>:<port>` and give the key. Expected: the command says that the key goes with no TLS, and the account is made with health OK.
2. Run `anima source sync <account>` and then `anima location list --from <a day> --to <the next day>`. Expected: the points of that day are in the list.
3. Run the same connect command with a plain `http` address whose name resolves to a public address (for example a public test host). Expected: VALIDATION on `baseUrl`, "The hub does not connect to this address.", and no account is made.
4. On the Dawarich server, make the `http` address answer with a redirect to `https`. Run a sync. Expected: the run fails and the hub does not follow the redirect.

### HT-040: a phone sends fixes and a file transfer gets its context (E0-5 T3 and T4, R-145)

Built: on the branch `engine/e0-5-locations`. The hub takes location samples on
`POST /locations/v1/owntracks` with an ingest token, and from `anima location import`; it seals each
position with the sealing key `locations` of `ANIMA_DATA_KEY_DIR`. Each transfer of the files tunnel
gets a context, and `anima location context <event>` shows it with the evidence for where the
operator was.

The tests use posts that the test makes, a stopped clock and an SSH server of the test. Not covered:
the OwnTracks app on a real phone, a real network between the phone and the hub, a real fix of a
phone, and a transfer through the client between real devices.

1. Run `anima location token add Phone`. Expected: one line with a token that starts with `anl_`, and
   the note that it is shown one time.
2. In the OwnTracks app select the HTTP mode. Give the address `<hub>/locations/v1/owntracks`, a user
   name of your choice, and the token as the password. Send one fix by hand. Expected: the app shows
   no error.
3. Run `anima location list`. Expected: one row with the provider `OWNTRACKS`, the time of the fix
   in OBSERVED, your latitude and longitude, and the accuracy that the phone gave.
4. Run `anima place add` for the place where you are, with a radius of 100 m, and link the site of a
   device to a different place with `anima place site`.
5. Send one more fix from the app. In less than 2 minutes, download a file from that device in the
   files window of the client. Run `anima event list` and find the event "An operator downloaded a
   file from the device." Run `anima location context <event>`. Expected: `source place` is the place
   of the site of the device; the three lines of `destination` say `unknown`; `operator evidence`
   says "a sample at the time"; `operator place` is the place where you are, not the place of the
   device.
6. Wait 15 minutes and send no fix. Download a file again and run `anima location context` for the
   new event. Expected: `operator evidence` says "unknown: no sample within 10 minutes", and
   `operator place` says `unknown`. The context of the event of step 5 did not change.
7. Run `anima location token revoke <id>`, then send a fix from the app. Expected: the app shows an
   error (401), and `anima location list` shows no new row.
8. Run `anima event list` and `anima audit list`. Expected: no line holds a latitude, a longitude or
   the token.

Result: Open.

### HT-035: a server gets, follows and drops an operational key (E0-6 T2, R-147)

Built: on the branch of E0-6 T2 (K-E5 Section 2, K8 Section 9). The hub keeps operational keys in the
`credentials` domain (`crates/hub/src/fleet/credentials/operational/`) and gives them to the daemon of a granted
device (`POST /daemon/v1/keys/fetch`). The daemon keeps a cache beside its token (`crates/daemon/src/keys/`)
and reads it with `anima-daemon key read <name>`.

The tests use a throwaway database and in-process requests. The daemon cache was tested as pure logic and as a
file on this machine. No test used the macOS Keychain item `key-cache`, a real daemon pushing to a real hub, two
machines, or a wait of 7 days. There is no `anima secret` command yet (E0-6 T3), so the steps use
GraphQL through the client's developer tools or `curl` with a login token.

1. On a Linux server with an enrolled `anima-daemon` of this branch, and on the hub, make a key with
   `createOperationalKey` (value `test-value-1`) and grant it to the server with `grantOperationalKey`.
   Expected: within one push interval, `operationalKey` shows the consumer with `heldVersion` 1.
2. On the server, run `anima-daemon key read <name> | cat`. Expected: `test-value-1`. Run it with no pipe.
   Expected: a refusal that says standard output is a terminal, and no value.
3. On Linux, look at the file `keys` in the daemon's folder. Expected: mode `0600`, owner the daemon's user.
4. On the hub, `rotateOperationalKey` with `test-value-2`. Expected: within one push interval, `key read` gives
   `test-value-2` and `heldVersion` is 2.
5. `revokeOperationalKey`. Expected: within one push interval, `key read` says the machine holds no such key.
6. Do steps 1 and 2 on a Mac. Expected: the same; Keychain Access shows the item `ing.anima.daemon` /
   `key-cache`. Then delete the device on the hub. Expected: the daemon logs that its token is refused, the
   Keychain item is gone, and the audit log of the hub has one entry for the key that names the removed device
   and the version that it had, with no value.
7. Grant a key to a server, stop the hub for more than 7 days (or set the server's clock 8 days ahead), and run
   `key read`. Expected: no value, and the cache record is gone.

Result: Open.

### HT-036: the release workflow of GitHub Actions (tasks B8b to B8d and B8g, R-179, R-180, R-182 to R-184, R-190 to R-192, R-198 to R-201)

Built: `.github/workflows/release.yml` builds the macOS and the Linux application on machines of GitHub, signs
the macOS one with the Developer ID and has it notarized, signs the two updater files with the updater key, and
publishes with `anima-hub release publish` (`crates/hub/src/fleet/builds/publishing/built/`). The workflow starts
when `main` moves. Since B8l, `main` moves when the workflow "Stable promotion" merges a qualified `staging`
commit into `main` (R-198, R-201). [releases.md](procedures/releases.md), "The release workflow" and "Staged
release cutover (B8l)", give the state of GitHub and the switches.

The tests ran the three `anima-hub release` commands against a bucket in the process of the test, with a
throwaway key. `actionlint` read the workflow files, and a test reads their rules. `apps/desktop/src-tauri/tests/updater/`
proves, against a feed on 127.0.0.1, that the updater takes the newer build and refuses a bad signature. No test
runs a workflow on GitHub, reads a secret of GitHub, sends anything to the notary service, writes the bucket of
the releases, or updates an application that a person installed.

On 2026-12-10 the feeds `darwin-aarch64` and `linux-x86_64` of `https://releases.anima.ing` gave 0.8.34 (`main`
at `a31dc5501`). In the steps, "the published version" is the field `version` of the feed on the day of the check.

1. On a Mac, download `https://releases.anima.ing/Anima.dmg`, drag Anima.ing to Applications and open it.
   Expected: macOS opens it with no warning about an unknown developer. Settings > Updates shows the published
   version of `https://releases.anima.ing/darwin-aarch64/latest.json`, says "Up to date", and does not say "This
   is a local build".
2. In a terminal on the Mac, run `spctl --assess --type execute -vv /Applications/Anima.ing.app` and
   `xcrun stapler validate /Applications/Anima.ing.app`. Expected: `spctl` says "accepted" and "source=Notarized
   Developer ID"; `stapler` says "The validate action worked!".
3. On a Linux computer, download the file that the field `url` of `https://releases.anima.ing/linux-x86_64/latest.json`
   names, make it executable (`chmod +x`) and start it. Expected: the window opens. Settings > Updates shows the
   published version and does not say "This is a local build".
4. Keep both applications installed. In GitHub, open Actions > "Stable promotion" and find the next run that moves
   `main` (each Sunday and each Wednesday at 03:00 Pacific time, when the operator turned on
   `ANIMA_SUNDAY_PROMOTION`). If the schedule is off, release by the approved procedure of releases.md, "The
   branch `dev` and the act that releases". Expected: the run passes, and `main` has a new merge commit
   whose first parent is the `main` of before and whose second parent is a `staging` commit.
5. Open Actions > "release" and find the run of that commit of `main`. Expected: each job passes, and `publish`
   runs. Then each of the two feeds gives the new version, which is the version that
   `sh deploy/bin/commit-version origin/main` prints (R-183, R-201).
6. Leave the Mac application open, or open it again, and wait up to 4 hours (it reads the feed at start and each
   4 hours, UPD-001). Expected: the banner and Settings > Updates offer the new version. Click "Restart to update".
   Expected: the application restarts, and Settings > Updates shows the new version and "Up to date".
7. Do step 6 with the Linux application. Expected: the same result.

Additional acceptance for the existing R7 and U2 scope:

8. Record the Linux launch result separately from the installed-update result.
   Follow "Manual, two AppImages" in [releases.md](procedures/releases.md#proof-that-the-updater-picks-the-newer-build-and-refuses-a-bad-one)
   using disposable test signing and feed configuration. Record both versions,
   source commits, artifact links and hashes. Expected: A installs and restarts as B;
   an invalid signature leaves A running. This does not authorize changing the public feed.
   A launch pass meets the R-192 launch check; it does not close R7's update check.
9. After an authorized release publishes, check U2 for each `linux-x86_64` and
   `darwin-universal` target. Retrieve the versioned `release-record.json`, its
   signature and its named program files from the release host. Record the version,
   source commit, artifact URLs and hashes. Verify the record signature with the
   shipped public updater key and compare every file's size and SHA-256 with the
   record (ROL-002 to ROL-005). Expected: both targets have signed records and matching
   files from the recorded release. Packaging alone is not publication, and this
   check does not establish U6 fleet installation or rollback.

10. For B8t, open the signed Linux AppImage normally on Omarchy with FUSE 3 and no FUSE 2.
    Leave `FUSERMOUNT_PROG` and `APPIMAGE_EXTRACT_AND_RUN` unset. Expect the desktop window
    to open, including when the system helper works without setuid. Then run MCP initialize
    through the installed `anima` launcher with a test hub. After updating from an older
    installation, verify the launcher still works without reinstalling it.

Do not push to `main` for this check: each move of `main` is a public release (R-198). The scheduled promotion, or a release that the operator approved, moves it.

Observation (2026-11-18, evening; 2026-11-19 UTC; read from GitHub by an agent, not a result of the operator):
the operator started a trial, run 44468487102, from `main` at 9f056a5a with the version `0.0.1`. No approval
was asked. The run failed in the job `gates`.

- Passed: `commit`; `tool` (6 minutes); `linux` (24 minutes); `macos` (53 minutes: the build with the Developer
  ID signature 50 minutes, the check of each Mach-O file, the notary service and the staple 2 minutes, the
  updater file). So the certificate, its password and the notary credentials of the environment `release` are
  usable.
- Failed: `gates`, after 75 minutes, at gate 15 of 21 (`bun run test`). Three tests of `deploy/headscale` need
  `shellcheck`, and the macOS machine of GitHub does not have it: 750 of 753 tests passed there. Gates 1 to 14
  passed, with 6166 Rust tests. Gates 16 to 21 did not run.
- Skipped, because they wait for the gates: `sign`, `trial` and `publish`. So this run proves nothing about the
  updater key and its password in `release-sign`, about the checks of `anima-hub release check`, or about the
  bucket token.
- Not looked at by a person: the artifacts `macos` and `linux` of the run (steps 2 and the Linux start).

Corrected on the branch `release/operator-decisions`: the job `gates` installs `shellcheck`, and it gets the
full history, because the documents gate (gate 20) fails in a shallow clone; that second fault was found by a
run of gates 17 to 21 in a shallow clone on a computer, not by the trial. The operator starts the next trial
after the merge.

Observation (2026-11-19, 08:51 UTC; read from GitHub by an agent, not a result of the operator): the operator
started a second trial, run 44479803653, from `main` at 9da268f4 with the version `0.0.1`. Each job passed:
`commit`, `tool`, `linux` (14 minutes), `macos` (62 minutes), `gates` (82 minutes, 21 gates), `sign` and
`trial`. `publish` was skipped, as a trial must. So the updater key and its password in `release-sign` are
usable, the two updater files were signed, and `anima-hub release check` accepted both targets. Not proven by
this run: the bucket token (a trial does not use it), and each check of step 2 that a person makes: the
commands on the DMG, the start of the AppImage on Linux, and Settings > Updates in the two applications. The
run was of the tag trigger of that commit; the trigger on a push to `main` (task B8g) has not run.

Observation (2026-11-19, 09:43 UTC; read from GitHub by an agent, not a result of the operator): the first run
of the trigger on a push to `main`, run 44498918610, for the merge commit eb226c8d. Only the job `commit` ran,
and it passed; each other job was skipped. Its log has the decision "nothing: this push is a release of 0.8.12,
and public releases are off (the variable ANIMA_PUBLIC_RELEASES is not `on`)". The feeds still gave 0.2.1 for
macOS and none for Linux. This is the expected result of step 3, seen for a merge commit and not for a change
of a document; the check that the tip of `main` before the push is on the first line passed for a merge with
`--no-ff`.

Changed on 2026-11-19, on the branch `release/first-public`, and not run on GitHub: the job `gates` keeps
compiler outputs between runs, and a release starts with the job `bucket`, which reads one object of the bucket
with the token. Expected in step 4: `bucket` passes in the first minute. Expected in the second trial after the
merge: the job `gates` is shorter than 82 minutes, and its last step shows cache hits.

Changed on 2026-11-19, on the branch `release/call-gates`, and not run on GitHub: the release calls the workflow
`gates` on Linux (job `gates-linux`), runs the tests that only a Mac runs in the job `gates-macos`, and does not
call the Linux gates for a content that passed them on `dev` ([releases.md](procedures/releases.md), "The gates
of a release"). The line above about the job `gates` and its cache no longer holds. Expected in the next trial
from `main`, started with Gates `reuse`: the summary says "The Linux gates are not run again" and names a run of
`dev`; `gates-linux` is skipped; `gates-macos`, `gates`, `sign` and `trial` pass. Expected in a trial with Gates
`run`: the five jobs of `gates-linux` pass. A fault to look for in both: a job after `gates` that is skipped
when it must run. Not proven before that trial: the time of `gates-macos`, and the test filter of
`deploy/bin/macos-tests`, which was not run in full on a computer (its bun and Go parts were).

Changed on 2026-11-20, on the branch `update/u2-release-record`, and not run on GitHub (task U2): the jobs `daemon`
and `daemon-publish`, and a second step of the job `sign` that writes and signs the release record of each target
([releases.md](procedures/releases.md), "The daemon alone"). Expected in the next trial: `daemon` passes (the macOS
program is universal, the Linux program needs no library of the AppImage), and the artifact `records` of `sign`
holds `release-record.json` and its `.sig` for `linux-x86_64` and `darwin-universal`. Expected at the first public
release: the six files are at `https://releases.anima.ing/<target>/<version>/`, and the SHA-256 of each
`anima-daemon` is the one in its record. A fault to look for: `ldd` reports a library that a Linux machine of the
operator does not have.

Result: Open.

Observation (2026-11-19; the operator, from screenshots of a local build of `main` at `132c24dc`, version 0.8.16, signed in to his hosted hub; first-hand to the orchestrating session, relayed to the session that writes this; not a result, only he sets Passed or Failed): for the Linux part, his hosted hub listed the Linux computer `pop-os` as a device on the link, Up. Whether the application on it was a file of the release workflow or a local build is not known here, so this shows nothing about the published AppImage yet.

Observation (2026-11-20; the operator, first-hand, in the session that writes this; not a result): `Anima_0.0.2_amd64.AppImage` of the release workflow stopped at start on Pop!_OS 24.04 with "Failed to load ayatana-appindicator3 or appindicator3 dynamic library" ([DEF-006](work-items/defects/DEF-006.md)). Corrected on the branch `fix/appimage-tray-library`. Expected in the next release: the job `linux` passes its new check of the tray libraries, and the AppImage opens its window on a 24.04 computer.

### HT-038: the details of a container, the state of a Compose project, and the images, volumes and networks of a real device (HOST-017, HOST-019, HOST-020; task H8)

Built: in the hub domain `crates/hub/src/work/containers/`, `Query.containerDetail`,
`Query.containerStorage`, `Query.containerNetworks` and the field `Container.composeProjectState`;
`anima containers inspect`, `images`, `volumes` and `networks`; the MCP tools
`anima_container_storage` and `anima_container_networks`. The client does not show them yet (task H9).
The tests use a test SSH server that answers with fixed text, and a scripted hub. The fixed text is
what Docker 29.9.3 wrote on the build machine (a Mac) for the same command lines, run in a shell and
not through the hub. No test ran the commands through the hub on a device, on Linux, or on an older
Docker. A Docker older than about 20.10 can refuse `docker system df -v --format`; then step 7 and
step 8 give "docker did not succeed on the device": write down the Docker version.

The check only reads. It starts, stops, removes and changes nothing on the device (VPS-005, R-050).
The hub must be of this build; a local hub is sufficient
([setup/local-hub.md](procedures/setup/local-hub.md)). Use the device of HT-032: Docker with at least
one Compose project, SSH on, the host key accepted, the SSH credential in Anima. Use a login for
step 1 to step 4; on a hosted hub, where the command line has only an API key, write that step 1 to
step 4 were not possible (OD-25).

1. Run `anima containers inspect <device> <name of a running container>`. Expected: the command, the
   restart policy, the mounts, the networks with the addresses, the labels and the processes agree
   with `docker inspect <name>` and `docker top <name>` on the device.
2. Look at the row "Environment". Expected: the names of the environment variables of the container,
   and no value. Run the command with `--json`. Expected: no value of an environment variable is in
   the output.
3. Run the command for a container that has a health check. Expected: the health check, the health
   and the exit status of its last run. Run it for a stopped container. Expected: its details, the
   exit status of its last run, and no process.
4. Run `anima containers inspect <device> nosuchname`. Expected: "The device has no container named
   nosuchname."
5. Run `anima containers inspect` with an API key in `ANIMA_TOKEN`. Expected: the hub refuses with
   FORBIDDEN.
6. Run `anima containers list <device>`. Expected: the last column gives, for each container of a
   Compose project, the name of the project and its state, for example `dawarich (running)`. If the
   device has a project of which one container is stopped and one runs, its state is "partly
   running"; this is also the state of a project whose set-up container ended with exit status 0.
   Do not stop a container for this step.
7. Run `anima containers images <device>`. Expected: one row for each image of `docker image ls` on
   the device, with the same size, and in the last column the names of the containers that use it
   (or a number when the hub could not find the names). The line below the table gives the space
   that `docker system df` shows as reclaimable for images.
8. Run `anima containers volumes <device>`. Expected: one row for each volume of `docker volume ls`,
   with the size that `docker system df -v` shows and the containers that mount it. Write down how
   long the command took.
9. Run `anima containers networks <device>`. Expected: one row for each network of
   `docker network ls`, with the containers on it.
10. In an MCP client, call `anima_container_storage` and `anima_container_networks` for the device.
    Expected: the same images, volumes and networks. No tool gives the details of a container.
11. Read the log of the hub for the time of the steps. Expected: no name of a container, of an
    image, of a volume or of a network, no label and no name of an environment variable (LOG-007).
12. On the device, run `docker ps -a`, `docker image ls` and `docker volume ls` again. Expected:
    nothing changed because of the steps.
13. Added with task H15 (R-211): run `anima containers projects <device>`. Expected: one row for
    each Compose project, with its state, its running count, and the folder and the files from
    which it was started; the paths agree with `docker compose ls` on the device. Anima changed no
    file.

Result: Open.

### HT-039: a newer image for a container, with real public registries (HOST-021; task H13)

Built: `Query.containerImageUpdates` in the hub domain `crates/hub/src/work/containers/updates/`,
`anima containers updates`, and the MCP tool `anima_container_updates`. The client does not show the
answer yet (task H9). The tests use a test SSH server and a local HTTPS server that stands in for each
registry. The answers of the four real registries were read by hand on the build machine on
2026-11-19: the digest that Docker 29.9.3 keeps for `alpine:3` was the digest that Docker Hub gave
for the tag. No test reaches a real registry, and no test ran on a hub in the pool: it is not known
if a hosted hub can reach the registries.

The check only reads. It pulls nothing and updates nothing (ETH-004, VPS-005, R-050).

1. On the device, find a container whose image tag has a newer image at Docker Hub (for example a
   container made some weeks ago from a tag such as `latest`). If there is none, write that step 2
   had no such container.
2. Run `anima containers updates <device>`. Expected: one row for each container. The container of
   step 1 has the state "newer image". A container whose image was pulled today has "up to date".
3. For one row with "up to date", run on the device
   `docker image inspect --format '{{json .RepoDigests}}' <image>`, and compare with
   `anima containers updates <device> --json`. Expected: `localDigest` is the digest of that
   output, and `registryDigest` is the same.
4. Look at a container of an image that was built on the device, if there is one. Expected: "not
   known", reason "no local digest". Look at a container of an image of a registry other than
   Docker Hub, ghcr.io, quay.io and mcr.microsoft.com, if there is one. Expected: "not known", reason
   "other registry".
5. Write down how long the command took. Expected: less than 40 seconds.
6. In an MCP client, call `anima_container_updates` for the device. Expected: the same answers, and
   `newer` is the number of rows with "newer image".
7. On a hosted hub, do step 2. Expected: the same answers. If each row says "registry not read",
   the hub of the pool cannot reach the registries: write that down.
8. On the device, run `docker image ls` and `docker ps -a`. Expected: no image and no container
   changed because of the steps.
9. Read the log of the hub for the time of the steps. Expected: no name of an image, no digest and
   no token (LOG-007).

Result: Open.

### HT-042: the tab "Containers" with the details, the mark of a newer image, the log tools, and the images, volumes and networks (HOST-015, HOST-017, HOST-019, HOST-020, HOST-021; task H9)

Built: `apps/client/src/lib/containers/` (the table, `detail/`, `log/`, `storage/`), in the tab
"Containers" of the device page. The tests use a fake of the hub calls and, in a browser, a hub of
example values. No test used a real hub or a real device, and no person saw the screen or compared it
with its mockup (`docs/mockup/containers/index.html`, frames 1, 4 and 5). The download of a log ran
in a browser of the tests, not in the desktop application.

The check only reads (VPS-005, R-050). Do HT-038 and HT-039 first, or in the same sitting: this entry
checks the screen, those check the values. Sign in to the application with a login, not an API key.

1. Open the device and select the tab "Containers". Expected: a row "Containers, Images, Volumes,
   Networks" above the table, and in each group header the state of the Compose project (for
   example "Running" or "Partly running") before the running count.
2. Select "Details" in the row of a running container. Expected: below the table, the sections
   Container, Health check, Mounts, Networks, Environment, Labels and Processes. The section
   Environment has names only. The values agree with `anima containers inspect` of HT-038.
3. Select "Log" in the same row. Expected: the log is in the place of the details.
4. In the log, type a word of one line in the search field. Expected: only the lines with that word,
   and the count "n of m lines". Clear the field.
5. Select "Error", then "Warning", "Info" and "Debug". Expected: each shows only the lines with such
   a level word. Write down if the container writes levels in a form that the filter does not find.
6. Turn "Wrap" off. Expected: a long line stays on one row and the region scrolls sideways. Turn
   "Timestamps" off. Expected: no time before the lines.
7. With a search text that shows some lines, select "Download". Expected: the application saves a
   file named for the container, `.log`, that holds only the shown lines. In the desktop
   application, write down where the file went, or that nothing was saved.
8. Select "Look for newer images". Expected: after some seconds, each row has a mark beside its
   image ("Newer image", "Up to date", or a reason), and the count says how many have a newer image.
   The marks agree with `anima containers updates` of HT-039.
9. Select "Images", then "Volumes", then "Networks". Expected: each list agrees with
   `anima containers images`, `volumes` and `networks` of HT-038, and the line above the images and
   the volumes says how much a clean-up can free. Write down how long "Images" took to show.
10. Compare frames 1, 4 and 5 of the mockup with the screen at 1040 px, in the light and the dark
    appearance. Write down each difference.
11. Make the window 400 px wide. Expected: write down what cannot be read or reached; the phone
    layout has no special form yet.
12. Sign in with a browser session of an API key, if the hub permits one, and select "Details".
    Expected: the sentence of the hub that it refuses, and the table stays.

Result: Open.

### HT-143: install and update Anima from F-Droid (M5-7)

The [Android build procedure](procedures/setup/android-apk.md) gives the steps to verify the F-Droid rebuild against Anima's signed APK. Run this check on a real Android phone when the same release is available from both sources. This check needs a later version in F-Droid to prove an update.

1. Install the signed release APK from the Anima release server. Open Anima and sign in. Expected: the app starts and reads the device list.
2. In the F-Droid client, refresh the official catalog and open Anima.ing. When a newer version appears, tap **Update**. Expected: Android installs it over the existing app.
3. Open Anima again and check the version and device list. Expected: the version increased and the sign-in still works.
4. Send the two version codes, the Android version, and the result of each step. If Android refuses the update, send the error text.

Result: Open.

### HT-144: keep and clear a mobile session (M5-1)

1. Join a test hub by invitation. Open Devices and confirm that a fresh read succeeds.
2. Force-stop the application and open it again. Open Devices, request a fresh read, and check that the link and session still work without entering the invite or credentials again.
3. In Settings, sign out. Force-stop the application and open it again. Confirm that a fresh read now requires sign-in.
4. Repeat with an Anima.ing account and its hosted hub. After signing out, select Sign in again and confirm that the app starts a new browser sign-in instead of resuming locally.

On 2026-11-20 a separate debug app on the Android tablet stored and replaced a synthetic hub token, refused access from another origin and from an unowned loopback port, restored the token after force-stop, and kept it cleared after a second force-stop. The record contained ciphertext in the app’s no-backup directory.

An Android emulator joined an isolated hub by invitation through the relay after the Android interface enumeration fix. The app verified that it owned the loopback listener, reached the hub with the stored token before and after force-stop, and confirmed that clearing the token removed it. The hosted sign-in service issued a device code on the emulator. The physical tablet later joined the isolated hub, signed in to the hosted hub after returning manually from the browser, and made fresh authenticated requests to both hubs after force-stop. The wide Settings layout initially signed in again after Sign out. A UI test now covers clearing the account session from the wide row. The fixed build on the physical tablet used its compact layout and returned to Welcome with both sessions cleared. Both sessions stayed cleared after force-stop. The signed update check and runtime iOS Keychain check remain open.

Result: Open.

### HT-075: Android reports its memory and storage readings (M6-1)

1. On a signed-in Android device that has joined the hub, open Devices, choose Add device, and choose to enroll this device. Confirm that its entry appears.
2. On another signed-in client, open the same device. Confirm that Memory and Storage have recent values and that the metrics source is Daemon.
3. Put Anima in the background on Android for 45 seconds. Confirm that the hub marks the values stale and does not turn the device Down. Return to Anima and confirm that the readings get a newer timestamp.
4. In Android Settings, choose Sign out. Confirm that Anima returns to Welcome. Select Sign in again and check that it asks for a new approval.

On 2026-11-20 the Samsung tablet was enrolled from the app. The hosted hub showed the tablet with source Daemon and new memory and storage readings. New readings reached the hub again after bringing the app back to the foreground. The background stale state still needs an independent client check.

On iPhone and iPad, use Devices → Enroll this device on a linked hub, including when
the device already has an inventory row. Expected: the device reports memory in the
foreground. Move Anima to the background and reopen it. Expected: reports resume.
Check that the hub receives no iOS disk-capacity series.

Result: Open.

### HT-030: the application on a computer shows its copy of recent data when the hub does not answer (FND-007, task F2)

Built: in 53af82a1 and 3b46dfef (R-157). The application keeps the last answer of the hub for the device list,
one device, its metrics and the event log (`apps/client/src/lib/hub/recent/`). It does not keep the checks of a
device, because their settings can hold a credential. When the hub does not answer, it shows that copy, and the
banner "Not on the network" gives its age. Sign-out deletes the copy.

The tests cover the rules with a store in memory, and the real store against an IndexedDB in memory (commit `b4b26df5`). The real store was run in Chromium on 2026-11-18. It
was not run in the web view of the installed application (WebKit on macOS, WebKitGTK on Linux), and no screen was
looked at with the network off.

1. Open the application while the hub answers. Open Devices, then one device, then Logs. Expected: the usual screens.
2. Turn the network off (Wi-Fi off, or stop the VPN client). Quit the application and open it again. Expected: the
   banner "Not on the network" with "Data from" and an age of some minutes, and the device list with the devices of
   step 1.
3. Open the device and the Logs of step 1. Expected: the same content as in step 1, and the charts of the device
   show their lines. The checks of the device, and a screen that was not opened in step 1, show that the hub did
   not answer.
4. Try a change, for example rename the device. Expected: the application says that the hub did not answer, and the
   name does not change.
5. Turn the network on. Expected: in less than one minute the banner goes away, the page loads again by itself and
   shows live data.
6. Turn the network off again. In Settings, sign out. Quit the application, open it, and sign in is asked. Expected:
   no device of step 1 is shown anywhere before the sign-in.

Result: Open.

### HT-037: the daemon pushes through the Unix socket of the link (task W0, R-172, SF-004)

Built: on the branch `daemon/w0-link-socket` (task W0 of
[projects-and-builds-plan.md](plans/projects-and-builds-plan.md); K8 Section 1). `anima-link device
-daemon-socket <path>` makes a Unix socket that only its user can open (`link/statedir/listenowned.go`,
`link/devicelink`). The daemon reaches a hub in the link mode only through that socket
(`crates/daemon/src/hub.rs`, `hub/link_socket.rs`, `config/origin.rs`): its origin is `unix:<path>`,
and it refuses `--hub http://127.0.0.1:<port>`. A daemon that was enrolled at a port keeps its files
and uses `link.sock` in its own folder.

The tests cover: a request on the socket reaches a test hub through a real device link; the mode of
the socket; the refusal of a folder that other users can reach, by the link and by the daemon; a push
and its token on the socket with a scripted hub; no request to the port for an old origin; the start
of a daemon with old files. Not covered: a real hub, the renewal of a token over days, a daemon that
runs as its installed unit (the sandbox of the unit must let it open the socket), a second user of
the computer, and a hosted hub. On a hosted hub only the desktop application starts the link today,
with no socket for the daemon (HM-D16), so this check uses a hub that you start in the link mode.

It needs: a hub in the link mode ([local-hub.md](procedures/setup/local-hub.md), or Section 7 of
[link.md](procedures/setup/link.md)), and one computer with a device link that joined it (Section 3
of link.md) and the two programs of this build. `<FOLDER>` is `~/.config/anima-daemon` on Linux and
`~/Library/Application Support/anima-daemon` on a Mac.

1. On the computer, stop the device link and start it with the socket:
   `mkdir -p -m 700 "<FOLDER>"`, then `anima-link device -state <DIR> -daemon-socket "<FOLDER>/link.sock"`.
   Expected: the log line "the device link is ready" names the socket, and `ls -l "<FOLDER>/link.sock"`
   starts with `srw-------`.
2. Make an enrolment code for the computer in Anima. Run `anima-daemon enrol - --hub "unix:<FOLDER>/link.sock"`
   and paste the code. Expected: "Enrolled", with the name of the device.
3. Run `anima-daemon install`. Wait 2 minutes. Expected: in Anima the device shows metrics, and its
   check of the daemon is Up. This proves that the installed unit can open the socket.
4. Run `anima-daemon enrol - --hub http://127.0.0.1:8443` with any text as the code. Expected: a refusal
   that names `-daemon-socket`, and no request to the hub.
5. Stop the device link for 3 minutes, then start it again as in step 1. Expected: the metrics have no
   hole after some minutes (the daemon kept its samples), and no new enrolment was necessary.
6. As a second user of the computer, if it has one: `nc -U "<FOLDER>/link.sock"`. Expected:
   "Permission denied".
7. Only if a computer still has a daemon that was enrolled at a port of the link: install this build
   of the daemon there and start its link with `-daemon-socket "<FOLDER>/link.sock"`. Expected: the
   metrics continue with no new enrolment.
8. Leave the daemon in operation for 8 days. Expected: the device is still Up (the token was renewed
   through the socket).

State: Open.

### HT-041: the first crate version and the first formula of `anima` alone (INS-010 to INS-012; tasks R8a and R8d)

Built: on the branch `release/cli-job` (task B8h; R-217 to R-219). The release workflow makes a standalone `anima`
for macOS and for Linux from the applications of the same run, puts them below `anima/<version>/` of the bucket,
pushes the formula to the tap `TheArctesian/homebrew-anima`, and publishes the crate `anima-cli` with the version
of the release. The steps of the operator are in [releases.md](procedures/releases.md), "`anima` alone".

The tests read the rules of the jobs and run the two commands that write the formula and the version of the crate.
`cargo publish --dry-run` passed on 2026-11-19. No test runs a job: no file was put in the bucket, nothing was
pushed to the tap, nothing was sent to crates.io, and no `brew install` ran. It is not known if the Linux program
starts on a computer with no `libdbus-1`, and if the build of the crate needs the packages `libdbus-1-dev` and
`pkg-config` on each Linux (the job installs them).

1. Start a trial after the merge. Expected: the job `cli` passes; its log shows `ldd` of the Linux program and no
   "not found"; the artifact `cli` holds two `.tar.gz` files, `SHA256SUMS`, `anima.rb` and `latest.json`.
2. Do the steps of "`anima` alone" (the key of the tap, the token, the two environments), then set
   `ANIMA_PUBLIC_CLI`, and release. Expected: the jobs `cli-publish`, `tap` and `crate` pass after `publish`.
3. On a Mac with no Anima: `brew install thearctesian/anima/anima`, then `anima --version`. Expected: the version
   of the release; no desktop application and no daemon is installed. `brew audit --strict --online anima` and
   `brew test anima` pass.
4. On a Linux computer with `x86_64`: the same with Homebrew, and `cargo install anima-cli --locked`. Expected:
   the same version from both. Note each package of the system that the build or the program asked for.
5. Compare with `anima --version` of the program inside the disk image of the same release. Expected: the same
   version (INS-012). crates.io shows `anima-cli` with that version.

Result: Open.

### HT-046: the iOS application from the release workflow to TestFlight (R-203; task B8i)

Two release paths have separate acceptance. The earlier `release.yml` path (B8i)
uses `ANIMA_IOS_BUILD` and `ANIMA_PUBLIC_TESTFLIGHT`; the branch `testflight.yml`
path (M5-8) uses `ANIMA_TESTFLIGHT_STAGING` and `ANIMA_TESTFLIGHT_MAIN` and the `release`
environment. Follow the current configuration in [releases.md](procedures/releases.md)
and [mobile-build.md](procedures/setup/mobile-build.md), not the former two-environment
setup. The archive script exists. M5-8 records signed internal build 0.8.40
(900.3.22), from `30cd86683`, processed and assigned to Anima Internal. That is
workflow evidence, not a Passed device check or proof of external availability.

Legacy release-workflow acceptance (B8i, only when exercising that path):

1. With its documented configuration, run an authorized trial. Expected: `ios`
   produces a signed IPA, and the trial uploads nothing.
2. On an authorized application release with its upload switch enabled, inspect
   `ios-upload` and `ios-record`. Expected: App Store Connect has the exact source
   version and build number. Install it from TestFlight and confirm both on the phone.
3. For a later document-only release, check the recorded decision. Expected: no
   unnecessary iOS build/upload. Do not push to `main` solely to perform this check
   without release-owner authorization.

Current branch TestFlight acceptance (M5-8):

1. Follow an authorized `staging` run with `ANIMA_TESTFLIGHT_STAGING` enabled. Expected:
   signing and export compliance pass and the build is assigned to Anima Internal.
   Record source SHA, workflow/artifact link, version and build number.
2. Install that exact build on a real iPhone or iPad. Expected: it starts and shows
   the recorded version/build. Record device and observed result; successful Apple
   processing alone does not pass this step.
3. Before external delivery, confirm the existing R-158 prerequisites (M3 link
   acceptance HT-025 and M3-4 account sign-in acceptance) in the owning mobile plan.
   Internal operator builds do not wait for external delivery acceptance.
4. Follow an authorized `main` run with `ANIMA_TESTFLIGHT_MAIN` and the external
   group configured. Expected: the build is assigned to that group. After Apple
   approves external testing, open the website's TestFlight invitation and install
   that exact version on a real phone. Record approval, invite availability and
   installation separately. Internal-group assignment does not prove these results.

Result: Open.

### HT-051: the workflows `gates` and `merge-to-dev` on GitHub (R-253, R-254, R-252)

Built: on the branch `quality/faster-gates`. `.github/workflows/gates.yml` runs the 21 gates on Linux
machines of GitHub for each pushed branch, as merged with `dev`. `.github/workflows/merge-to-dev.yml`
merges a branch whose run passed into `dev`.

The tests cover the rules of the two files (no secret, pinned actions, no pull request, the order of the
steps), the choice of the gates and the merge script, which was run in a clone with an origin of its own.
Not covered: no run on GitHub. Nobody saw the packages install on `ubuntu-24.04`, the Rust tests pass on
Linux with 4 processors, the time of a run, the cache, or a push by the workflow to `dev`. Expect that the
first runs fail for a reason of the machine; each such fault is a correction of the workflow, not of the code.

Seen by the session that built it, on 2026-11-19, on the branch `quality/faster-gates` (not a result of this entry: only the operator sets it): the sixth run, 44652644005 on commit `152773ff`, passed each job in 31.5 minutes (`go` 2, `bun` 6, `rust-lint` 12, `rust-test` 31). The five runs before it failed for the reasons that [quality/README.md](../quality/README.md), "The gates on GitHub", lists; two of them were the step "Merge the dev of this run into the checkout" refusing a branch that did not merge with `dev`, as step 5 expects. Steps 3 and 4 were not run: `merge-to-dev.yml` is not on `main`.

1. Push a branch that changes one document. Open the run `gates` of that branch on GitHub. Expected: the
   job `base` prints "tested with dev at:" and a commit; the five other jobs pass; write the time of each job here.
2. Push a branch that changes one line of Rust. Expected: the same, and the second run of the same branch is
   faster than the first (the cache).
3. When `merge-to-dev.yml` is on `main` and the settings are made: push a branch with one changed document and
   one placeholder of a number. Expected: after its gates, a run `merge-to-dev` makes a branch `train/...`
   and a run `gates` starts for it; when that run passes, the next run `merge-to-dev` moves `dev` to the
   commit of the train: `dev` has a merge commit that names the number, the placeholder is gone, the branch
   `train/...` is gone, and no run `gates` starts for `dev`.
4. Push three such branches at the same time. Expected: one train holds each branch whose gates passed
   when it was made; one run of the gates lands them in one step; no branch runs a second time. `main`
   did not move. (Seen on 2026-11-20 with the workflow before the train: `ui/bar-foot` and
   `fix/first-use-observations` merged with no session, and each merge started the gates of each waiting
   branch again; the train replaces that.)
5. Push a branch that has a conflict with `dev` in a document. Expected: its gates fail in the step "Merge
   the dev of this run into the checkout", and nothing is merged.

State: Open.

### HT-064. Read the native capability report in Anima.ing Settings

Open the integrated iOS build on a physical device with a test hub. In Settings, open Runner
capabilities and tap Read capabilities. Expect the current power state, thermal state, app
memory headroom, and available storage. Open Technical report and expect the platform, OS,
observation time, and discovery data. Disconnect or reconnect power, wait for iOS to update
the battery state, and tap Refresh. Expect the Last checked time to advance and the report to
show the updated power state. With VoiceOver on iOS or TalkBack on Android, refresh the report
and listen for “Capability report refreshed.” Verify that the browser client has no report entry.

### HT-065: the measurements of the isolation design on Linux (task W2, R-188, R-264)

Built: the script [linux-job.sh](research/work-isolation/linux-job.sh) of the record
[w2-isolation.md](research/work-isolation/w2-isolation.md) (task W2 of
[projects-and-builds-plan.md](plans/projects-and-builds-plan.md)). It is throwaway code of a prototype. It
runs small containers with Podman and no root right, with the flags that the design gives a job, and
writes what it measured to `~/w2-linux.log`. It installs nothing, uses no `sudo`, changes no setting and
removes each container that it made. Two images stay on the disk (`alpine:3` and `docker:dind-rootless`):
about 500 MB.

Not covered by a test: all of it. No session can reach `pop-os`, and the script was not run on a Linux
computer when it was written: only its syntax was checked. If a step gives an error, send the error; do
not try to correct it.

It needs: the computer `pop-os`, a terminal as your own user (not root), the internet, and about
10 minutes. Step 1 is the only step with `sudo`.

1. Install Podman: `sudo apt update && sudo apt install -y podman`. Then run
   `podman run --rm docker.io/library/alpine:3 id`. Expected: after the download of the image, one line
   that starts with `uid=0(root)`. Then run `podman info --format '{{.Host.Security.Rootless}}'`.
   Expected: `true`. If the first command says that `newuidmap` is missing, run
   `sudo apt install -y uidmap slirp4netns` and try again.
2. Get the script:
   `curl -fsSLO https://raw.githubusercontent.com/TheArctesian/anima.ing/dev/docs/research/work-isolation/linux-job.sh`.
   Expected: no output, and `ls linux-job.sh` shows the file. Read it if you want to: it has about 120 lines.
3. Close programs that use much processor time, then run `bash linux-job.sh`. Expected: lines appear for
   3 to 8 minutes, in six parts with the titles `== E1` to `== E6`; the last lines are `== done` and
   `The log is /home/<you>/w2-linux.log`. A line that starts with `WARNING` or says `nothing measured`
   is a result too: send the log as it is.
4. Look at the log: `cat ~/w2-linux.log`. Expected: it holds no address and no name of the computer; it
   holds the name of the system, the kernel, the number of processors and the memory. If it holds a
   thing that you do not want in a public repository, remove that line.
5. Send the log: paste the whole text of `~/w2-linux.log` into the chat of the orchestrating session.
   Expected: a session writes the results into Section 3 of the record and tells you what they mean
   for the design.

After the check you can remove everything again: `podman system reset` removes the images and the
containers of your user, and `sudo apt remove podman` removes the program.

Run on 2026-11-23 by a session on `pop-os`, with Podman already installed: steps 1 to 4 gave the expected output, after an
empty login file for Podman (its stored login for Docker Hub was refused). The log is in the record, with the name of
the user removed, and the results are its Section 3.5.

Result: Passed (operator, 2026-11-23: "All three Passed"). The operator ran steps 3 to 5 again on `pop-os` on 2026-11-23,
and the log agreed with the log in Section 3.5 of the record.

### HT-133: the public names of applications through the route proxy (task H21)

Built on the branch `hosted/apps-h21`: the routes domain of the hub (`crates/hub/src/work/routes/`), the
interface of the proxy on a Unix socket (`crates/hub/src/work/routes/door.rs`), the proxy program
(`crates/route-proxy/`), the command `anima route` and the MCP tools `anima_route_list` and
`anima_route_get`. The tests use a fake DNS, a fake certificate issuer, a fake machine and a test
database. They prove each refused name, port and target, the proof by a TXT record, the CAA check, the
sealed key, the connection by the identifier of an application only, the limit of streams of a link, and
the rewrite of the headers. No test used a real resolver, a real certificate, a real port 443, the user
of the operating system of the proxy, or the link to a real machine. The real ACME issuer is not built:
it answers "not configured", so no route serves on a real hub yet. The consent of the machine
(OD-HOST-43) is a field that stays "not given", and so is the mark that the hub's record of the
application names the device and the port (task H6, SF-331). The timeouts and the caps of
the proxy before the name (SF-327) were tested only with in-memory streams.

1. Before the issuer is built: on a hub that a person hosts, set `ANIMA_ROUTES_SOCKET` and
   `ANIMA_ROUTES_PROXY_UID` (the user ID of the proxy) and start the hub.
   Run `anima route add` with a name of a domain that you own, an application identifier, a machine on
   the link and its port. Expected: the command asks for the second factor, then shows the TXT record
   `_anima.<name>` with a token of 64 hexadecimal characters.
2. Put the TXT record in the DNS of the name and run `anima route check <id>`. Expected: the proof is
   "Proven". The state waits for the consent of the machine, for the record of the application and for a
   certificate.
3. Run `anima route add` with a name of the domain of the hub, a name with `*`, and the ports 22, 2375,
   10250, 5432 and 9090. Expected: each one is refused with its reason.
4. Start `anima-route-proxy` as a user of the operating system that is not the user of the hub, with
   `ANIMA_ROUTE_PROXY_LISTEN` unset. Expected: it says that it is off and stops.
5. As that user, try to open the dial socket of the link, the control socket of the link, the port of
   the hub and the database. Expected: each one is refused by the permissions of the operating system;
   only the socket of `ANIMA_ROUTES_SOCKET` opens. As a third user that is in the group of that socket,
   send `"table"` to it. Expected: the hub closes the connection with no answer.
6. When the issuer, the consent and the record of the application are built: set `ANIMA_ROUTE_PROXY_LISTEN` to port 443 and
   `ANIMA_ROUTE_PROXY_LISTEN_PLAIN` to port 80, and open `https://<name>/` from a second network.
   Expected: the page of the application, with a valid certificate. `http://<name>/` goes to https.
   A request with a `Host` that is not the name gets 421. The application gets no cookie of the hub
   and an `X-Forwarded-For` with the address of your client.
7. On a second hub, run `anima route add` with the same name. Expected: the TXT record of the first hub
   does not prove the name for the second hub.

Result: Open.

### HT-134: streams of TCP and UDP and the access of a route (task H40)

Built on the branch `hosted/apps-h21`: the kinds `web`, `redirect`, `tcp_stream` and `udp_stream` and the
access `public` or `private` in the table of routes (migration 1061, `crates/hub/src/work/routes/kinds.rs`),
`anima route add --kind --access --listen-port --protocol --redirect-to`, the kind and the access in the
MCP tools `anima_route_list` and `anima_route_get`, and in the proxy (`crates/route-proxy/src/streams/`)
a TCP listener for each stream, a UDP listener only on a hub that a person hosts, a private TLS listener
and the answer of a redirect. The tests use a fake hub, a fake machine that echoes, the loopback address
and a test database. They prove the rules of each kind and port, the refusals of a hosted hub and of UDP
through the link, the protocols of a public stream, the address of a redirect, the dial by the name of
the route, and the frames of datagrams. No test used a real network of Anima, a real IMAPS client, a
port of a real hub or a real machine. No route serves on a real hub yet: each waits for its proof, the
consent of the machine (OD-HOST-43) and the record of the application (task H6); to try the steps, set
these marks in the database of a test hub only.

1. On a hub that a person hosts, set `ANIMA_ROUTES_STREAM_PORTS=20000-20999`, `ANIMA_ROUTES_SOCKET` and
   `ANIMA_ROUTES_PROXY_UID`, start the hub, and run
   `anima route add test.example.com --kind tcp-stream --listen-port 20007 --port 7 --application <id> --device <machine>`
   for a test TCP echo service on port 7 of a machine. Expected: a private route that waits for its proof.
2. Run the same with `--listen-port 993`, `--listen-port 5432` and `--listen-port 30000`. Expected: each one
   is refused with its reason (below 1024, a port of Anima, outside the range).
3. Run it with `--access public --protocol imaps --listen-port 20993 --port 993`. Expected: refused, because
   a public route is added only by a person in the Anima app in a browser. In a browser signed in to the hub,
   send `addApplicationRoute` with the same fields and no `protocol`. Expected: refused, with the list of
   protocols and their usual ports. Send it again with `protocol: "imaps"`. Expected: a public route that
   waits for its proof.
4. On a test hub only, set `proof`, `machine_consent`, `application_recorded` and `stream_public` of both routes to their
   serving values. Start `anima-route-proxy` with `ANIMA_ROUTE_PROXY_LISTEN` on the public address and
   `ANIMA_ROUTE_PROXY_PRIVATE_ADDRESS` and `ANIMA_ROUTE_PROXY_PRIVATE_NETWORKS` for the network of Anima.
   Expected: within one minute the proxy listens on 20993 on the public address and on 20007 on the
   private address only.
5. From a device of the network of Anima, run `nc <private address of the hub> 20007` and type a line.
   Expected: the echo service answers the line.
6. From a device that is not on the network of Anima, run `nc <public address of the hub> 20007` and
   `nc <private address of the hub> 20007`. Expected: no answer from either.
7. From a second network, connect an IMAPS client to `<public address of the hub>:20993`. Expected: the
   mail server's own certificate and sign-in; the mailbox opens.
8. Run `anima route add vpn.example.com --kind udp-stream --listen-port 20194 --port 1194` for a machine on
   the link. Expected: refused, UDP never goes through the link. For a machine on the network of the hub
   it is added.
9. On a hosted hub, run step 1. Expected: refused, a hosted hub has no stream until the door has an address
   for each hub.
### HT-107: the single sessions on the page Agent usage (AIS-025, AIS-026)

Built on the branch `ui/agent-sessions`: the query `agentSessions` of the hub (`crates/hub/src/fleet/agent_usage/`),
`anima agents sessions`, the MCP tool `anima_agents_sessions`, and the part "Sessions" of the page Agent usage
(`apps/client/src/lib/agent-usage/view/SessionList.svelte`). Approved overnight by the orchestrator, human check
pending (R-314). The tests prove with a real PostgreSQL and a scripted daemon: the order by last use, the
sums over the days asked for, the estimate, the limit and the count left out, and "recent" at 30 minutes. Pictures of
the mockup and of the built page are in the folder `ui-overnight-2026-11-21/agent-sessions/` of the workspace. No person
saw the part with the sessions of a real computer. It needs HT-026 first: a daemon that sends counts.

1. On a computer whose daemon reads sessions (HT-026), work for a few minutes in Claude Code in a repository, then wait
   20 minutes. Open "Agent usage".
   Expected: under "By device", a part "Sessions" lists that session first, with the repository, the model, "Claude
   Code", the name of the computer, a green dot with the word "Recent" and "minutes ago" in "Last use".
2. Wait 40 minutes more with no use, then open the page again.
   Expected: the dot and the word "Recent" are gone, also on a page that stayed open: the page reads the clock again
   each minute. Nothing on the page says that a session runs now.
3. Choose one repository at the left.
   Expected: the list holds only the sessions of that repository.
4. In a terminal, run `anima agents sessions`.
   Expected: the same sessions in the same order, the recent one marked "(recent)", and the notes under the table.
5. Make the window narrow (about 800 px).
   Expected: the table of sessions fits with no scroll to the side: "Recent" stands over the time, and the column
   Prompts is left out. No name is cut into pieces.
### HT-131: one account on two computers is one card with one limit on the page Agent usage, and the hub has its address (AIS-022, THR-149)

Built on the branch `agents/account-address` (AU-8 of extensions-plan.md), with AU-7, AU-9 (in `dev`) and the interim
page of AU-10. Every 15 minutes the usage task of the daemon asks the thread runner of this computer, on its own socket,
for the account of each program (`crates/daemon/src/runtime/agent_usage/runner.rs`). It makes the key of an account
from the vendor's identifier with the account salt of the hub, and sends the key, the email address, the plan and the
limit windows (`crates/daemon/src/push/accounts.rs`); never the identifier. Codex may give the name of a workspace in
place of an address: that name is not sent. The salt is in memory only: after a start the first batch asks for it with
an empty list. This is on by default, as in T3 Code (THR-149); `"sendAccounts": false` in `agent-usage.json` in the
folder of the daemon turns it off. The hub keeps the address with the report of the device and deletes it with the
device; it gives it in `agentUsage.accounts.address`. The tests prove the key, the salt, the address in the batch and
at the hub, that no identifier is in a batch, that no address is in a log line of the daemon or of the hub, and the
socket check, with a stand-in runner and a stand-in hub. The tests did not cover: a real Codex, a real runner, two
real computers, a real hub. Claude Code gives no identifier of its account, so it sends no account. The interim page
"By account" does not show the address; the Usage page of Code (C8 of [agent-threads.md](proposals/agent-threads.md))
replaces it.

1. On two computers of one hub whose daemons read sessions (HT-026), restart the daemon with a build of this branch.
   Sign in to Codex with the same account. On each, start a Codex thread through Anima: `anima agents start --program codex --folder <an absolute folder> "hello"`.
   Expected: `anima agents accounts` on each computer shows the account, the plan and the limits.
2. Wait 20 minutes. Open "Agent usage".
   Expected: under "By account", one card "Codex" with the plan, the bars of the limit windows, and both computers
   with their shares.
3. In a terminal, run `anima agents usage`.
   Expected: one line "Account <8 digits> (Codex, <plan>) on <computer 1>, <computer 2>: ..." under the table.
4. Search the log of each daemon and the log of the hub for the address of your Codex account.
   Expected: the address is in none of them.
5. On one computer, sign in to Codex with a different account and start a thread again; wait 20 minutes.
   Expected: two Codex cards, each with one computer.
6. Delete one of the two computers from the hub (Devices). On the other, write `{"sendAccounts": false}` in
   `agent-usage.json` (with the members that the file has already) and restart the daemon; wait 20 minutes.
   Expected: the card of the deleted computer is gone; no new report comes from the other computer, and
   `anima agents usage` shows a report time that does not move.

### HT-111: the daemon sends its token only to the signed link at its socket (K8 Section 1, HMD-054)

Built: on the branch `hosted/daemon-socket-peer` (R-317). Before each request on the socket of the link, the
daemon reads the user and the process of the peer from the kernel (`crates/daemon/src/hub/peer.rs`,
`hub/unix.rs`). The user must be its own. On macOS a daemon with a Developer ID signature also runs
`/usr/bin/codesign` on the process of the peer: it must be `anima-link` (signing identifier) with the Developer ID
requirement of the daemon's own team, and its file must be the program that runs; a
peer that fails gets no byte, and the push fails with "the program at the socket of anima-link is not the Anima
link, so nothing was sent to it". A daemon with no Developer ID signature (a build for development) and each
daemon on Linux check the user only. A daemon that was enrolled with the old link origin
(`http://127.0.0.1:<port>`) moves by itself to `unix:<path>` at its start when the program at the socket passes
the check, or within a minute after the link starts, and until then pushes only to a peer that passes the same check (on macOS through the socket of the move,
on Linux through the socket of its own folder); on macOS the path of the move is below the home folder of the account, not
one that the environment names. The link that the application runs itself (not a unit) makes the same socket. When
the application updates the copy of the link, it moves the running copy aside (`anima-link.previous`) first,
so the running link keeps passing the check until its unit starts the new copy.

The tests cover: a listener whose user is not the expected one gets no byte; an old enrolment moves when the peer passes (Linux token file) and does not move when it fails; the wait of an old enrolment goes on with no socket and with a peer that fails, and ends when a socket that passes appears; the link that the application runs itself gets `-daemon-socket`; an old enrolment pushes through the socket of its own folder and sends nothing to the port; a socket that fails the check with an old enrolment is not a step here, because on a computer of today a stand-in at the socket before the move would get the token from the daemon before this build; on macOS, a listener in the test
process (no Developer ID signature) gets no byte from a daemon that expects a team; the reading of the output
of `codesign -d`. Not covered: a real release daemon and a real release link (Developer ID, hardened runtime);
the real unit of the link; the Linux user check on a real computer (compiled only on Linux, checked by reading).

It needs: this Mac with a release application signed in to the hosted hub, whose daemon shows metrics; a
terminal; `python3` (in the Command Line Tools). For step 5, `pop-os` with an AppImage of the same build.

1. On this Mac, open Devices on the hub. Expected: the row of this Mac shows CPU, Memory and Disk, and they
   change within one minute. (The real link is signed by the same team, so the check passes.)
2. Run `codesign -dv ~/Library/Application\ Support/ing.anima.desktop/link/program/anima-link 2>&1 | grep
   TeamIdentifier` and the same for `~/.local/bin/anima-daemon`. Expected: the two lines are the same and do
   not say `not set`.
3. Put a stand-in at the socket. Run `launchctl bootout gui/$(id -u)/ing.anima.link`, then
   `S=~/Library/Application\ Support/anima-daemon/link.sock; rm -f "$S"; python3 -c 'import socket,sys;
   s=socket.socket(socket.AF_UNIX); s.bind(sys.argv[1]); s.listen(); c,_=s.accept(); print(len(c.recv(65536)),
   "bytes")' "$S"`. Expected: within about 10 seconds the command prints `0 bytes`. The stand-in got no token.
   Press Control-C if it prints nothing after 30 seconds, and report that.
4. Close the application and open it again (it installs and starts the unit of the link again). Expected: after
   about one minute the row of this Mac shows metrics again.
5. On `pop-os`, open Devices on the hub. Expected: the row `pop-os` shows metrics (the user check passes for
   the real link).
6. An old enrolment (only on a computer whose daemon was enrolled before task W0; skip it on others). Run
   `grep -o '"hub":"[^"]*"' ~/Library/Application\ Support/anima-daemon/daemon.json` before you install the
   build. Expected before: `http://127.0.0.1:` and a port. After the build is installed and the link runs,
   wait one minute and run it again. Expected: `unix:` and the path of `link.sock`, and the row of this Mac shows
   metrics. If the link does not run, the line stays as it was and the row shows no metrics; start the
   application, and within two minutes the line changes, also when the application runs the link itself (no
   unit). If the line does not change after the application has run for five minutes, report it with the lines of
   the daemon's log that name the old link origin. What you see: nothing to do; the metrics come back.
7. An update of the link. Install a build with a different link program over this one and open it. Within
   one minute, `ls ~/Library/Application\ Support/ing.anima.desktop/link/program/` shows `anima-link` and no
   `anima-link.previous`, and the row of this Mac shows metrics with no gap longer than about one minute. What you
   see: the metrics go on; at most one or two pushes fail while the unit starts again.
8. If step 1 fails: run `codesign -dv ~/Library/Application\ Support/ing.anima.desktop/link/program/anima-link
   2>&1 | grep '^Identifier'` and report the line. The daemon accepts only `anima-link` or `anima-link-` and hex
   digits; a different identifier of the release is a defect of this branch.
### HT-104: Connect GitHub on a hosted hub through the gateway (HMD-068, HMD-069; task HM-T29)

Built on the branch `hosted/hm-t29-github-hosted`. The hub tells the application whether the browser flow can start:
`Source.connectPageUrl` (K-E1 Section 7a; R-311, made overnight, not yet confirmed), null on a hub in the link mode
with no public origin. The application offers "Connect GitHub" only when the value is set, and says where the browser
must be signed in (`apps/client/src/lib/sources/connect/`). `anima source kinds` and the MCP tool
`anima_sources_overview` show the value. The hub tests run the whole flow on a hub of the pool in the link mode with
the public origin `https://hub.anima.ing`, and with a public origin of one hub below `hub.anima.ing`, through a
stand-in of the gateway that passes the name of the browser (`crates/hub/tests/it/sources/registration/hosted.rs`).
The tests did not cover: the real gateway, the sign-in at the gateway, the real GitHub, and a browser.

1. Start the application of this build, signed in to the hosted hub. Open Settings > Integrations > GitHub.
   Expected: the row shows "Connect GitHub" and the line "Your browser must be signed in at hub.anima.ing with your
   Anima.ing account." It does not show "Coming soon".
2. Run `anima source kinds --hub <the address that the application uses>` with a token of the hub.
   Expected: the row `github` shows `https://<hub id>.hub.anima.ing/connect/github` in the column BROWSER CONNECT.
3. In the default browser, sign in at `https://hub.anima.ing` with the Anima.ing account. In the application, select
   "Connect GitHub".
   Expected: the browser opens `https://<hub id>.hub.anima.ing/connect/github` with a one-time link, then GitHub with the
   button "Create GitHub App". The application says "Waiting for you on GitHub."
4. On GitHub, select "Create GitHub App", then "Install".
   Expected: GitHub goes back to `https://<hub id>.hub.anima.ing/connect/github/installed`, and the page says "GitHub
   is connected." The application row says "GitHub is connected." In the settings of the new App on GitHub, the
   callback address and the setup address are below `https://<hub id>.hub.anima.ing/connect/github`, and the App has
   no webhook.
5. On a second computer of the same account, open Settings > Integrations > GitHub.
   Expected: the same connection shows; no second sign-in to GitHub is asked for (HMD-068).
6. Do step 3 again in a browser with no session at `hub.anima.ing`.
   Expected: the account site asks for the sign-in of the Anima.ing account first, then the flow continues as in step 3.
   An attempt that was open when the hub moved to its own address is lost: start again.
7. Connect the application of this build to a hub of this computer that has no public origin (the one-click
   installation), and open the same row.
   Expected: "Coming soon: Connect GitHub in your browser for this hub." and "Use key file"; no "Connect GitHub".
### HT-135: the mockup of the section Routes of Hosting (tasks H21 and H40)

Made on the branch `hosted/routes-screen` and brought to `hosted/routes-screen-2`: [routes/index.html](mockup/routes/index.html), with its record
[records/routes.md](mockup/records/routes.md). The orchestrator approved it overnight after a separate design
reviewer read it (R-324). No person looked at it. Nothing of the screen is built. The decision is yours:
approve it, or say what to change, before the client screen is built.

1. Open `docs/mockup/routes/index.html` in a browser, in a window of at least 1320 px.
   Expected: a board of ten frames at 1280 px. The first paragraph says that Routes is a section of Hosting, in the
   list on the left with Applications, Catalogue, Models, Storage and Machines, and that Hosting is in the bar below Code.
2. Frame 1 (the list) and Frame 1b (empty).
   Expected: each row shows the name, the kind and the access, the application on its machine with its port, the
   proof and the certificate, and the traffic of 24 hours. Rows that need you have a wash. The empty state says that a
   new route is private.
3. Frame 2 (add a route on a hosted hub).
   Expected: four kinds; TCP stream and UDP stream are disabled with the reason beside them, readable. The application
   is chosen from a list of recorded ports; you cannot type a port. There is no access choice: a new route is private.
4. Frames 2c and 2d (just after the add).
   Expected: 2c shows the TXT record and the CNAME, each with Copy. 2d (a hub that you host) shows the A record and the
   warning that the name and the hub share a site.
5. Frame 3 (the details of one route).
   Expected: Make public is disabled with the warning that the consent at the machine is not given. The checks are in
   order. Remove asks for the six digits of your authenticator.
6. Frame 4 (a TCP stream on a hub that you host) and Frame 6 (the tab Domains of the page of an application).
   Expected: the port of the hub with the refused ports; a database and a protocol with no TLS are "Private only";
   UDP is disabled with its reason. Frame 6 has a button that adds a route for the port of the application.
7. Frames 5a and 5b.
   Expected: Frames 1 and 3 in the light appearance; each text, status and disabled reason is easy to read.

Result: Open.

### HT-138: the conversation of Code with VoiceOver and the keyboard (TC3, accessibility findings 2, 3 and 4)

Built on the branch `code/timeline-a11y`: `apps/client/src/lib/code/timeline/Timeline.svelte` and `spoken.ts`. The
conversation owns its arrow keys, a polite live region says the start and the end of a turn, and an alert says each
request of the agent and moves the focus to its Approve button when the person is not busy in a different place. The
tests run in jsdom: they read the text of the regions and the focus, not what VoiceOver says. Not covered: the speech of
VoiceOver in WebKit, and how often it speaks during a long turn.

1. Open the desktop application, turn VoiceOver on (⌘F5) and open a thread on the page Code. Click in the conversation
   and press the Down arrow three times.
   Expected: the conversation scrolls; the open thread does not change.
2. In the composer, send a prompt that makes the agent work for some seconds.
   Expected: VoiceOver says "Agent is working" one time, and says nothing more while the reply comes.
3. Wait for the end of the turn.
   Expected: VoiceOver says "Agent replied:" and the first sentence of the reply.
4. In a thread in the mode Ask, send a prompt that makes the agent run a command. Do not touch the window.
   Expected: VoiceOver says "Approval needed to run a command:" and the command at once, and the focus is on Approve.
5. Press Enter on Approve.
   Expected: the focus goes to the conversation, not to the top of the window.
### HT-136: the section Routes of Hosting (task H21)

Built on the branch `hosted/routes-section`: the section Routes (`apps/client/src/lib/application-routes/`), first in
Settings; the move to the section Routes of Hosting (`/hosting/routes`, hosting-section.md) is the work of the session
of the Hosting screen. The vitest tests use fake calls of the hub: they prove each state of the
list, the page of a route, the refusals of the hub that the section shows, Check now, Check all and Remove. No person
looked at the screen, and no picture of it was compared with the frames of [routes/index.html](mockup/routes/index.html):
the screen was not run on this computer. No test used a real hub, a real DNS or a real second factor.

1. Open Hosting > Routes at 1280 px in the dark appearance, then in the light appearance, and put
   `docs/mockup/routes/index.html` beside it. Expected: the list on the left has Applications, Catalogue, Models,
   Storage, Routes and Machines, with Routes selected, and the page title is Hosting with Add a route in its header.
   The list has the parts of Frame 1 in the same order: the choice All, Needs you, Public and Private, Check all, the
   summary line, and one row for each route with its name, kind and access, target, proof and certificate, and
   traffic. Rows that need you have a wash. Write each difference that is not in the record
   [records/routes.md](mockup/records/routes.md).
2. On a hub with no route. Expected: "No routes yet", the line that says that a new route is private, and Add a route
   off with its reason (task H6).
3. Add a route with `anima route add` on a test hub, then open the section. Expected: the route is in the list. Open
   it. Expected: its state, the DNS records with Copy while its name is not proven, the checks in order, the traffic,
   and Make public off with the reason "Consent at <machine> is not given".
4. Select Copy beside the TXT value and paste it in a text editor. Expected: the same value as `anima route show`.
5. Select Check now with an account that has no second factor. Expected: the refusal of the hub under the title. Turn
   on the second factor and select Check now again. Expected: the time of the check changes.
6. With an account that has no second factor, select Remove route, then Remove route in the dialog. Expected: no
   code is asked; the list without the route; `anima route list` does not show it; the history of the device has one
   entry that names the removed route, its access and its port.
7. On a hub that is not on Linux (for example a test hub on macOS), select Check all. Expected: "Routing needs a hub
   on Linux." in place of the list.

Result: Open.

## HT-428 — A first install of Anima OS on a laptop (OS3-R25)

Status: Open. Related: OS3-R25 of [the OS proposal](proposals/spare-computer-os.md).

Built on the branch `fix/os-first-install`. A first install of release `20261212075027` on a laptop found four faults:

- Hosting was off until the administrator ran `sudo anima-enable-hosting --enable`. Now the unit
  `anima-hosting-setup` (`os/modules/containers.nix`) writes the same settings at the first start of a node that has
  no settings and no pairing of an earlier hub. The VM check `enable_installed_hosting` proves it in a VM, not on a laptop.
- In the sign-in window (`os/console/signin.py`), the code and the copy buttons covered the QR at a panel scale above 1.
  `test_signin_layout.py` checks scales 1.25 and 2 with the offscreen Qt platform, not on a panel.
- "Add this computer" stopped with `runuser: failed to execute anima-link: No such file or directory`: `runuser` sets its
  own `PATH`. The session now starts `anima-link` and `anima-daemon` by their full path. No test enrolls a real computer.
- A secured Wi-Fi network never connected, in the installer and in the console: NetworkManager logged
  `no secrets: No agents were available for this request`, because `nmcli --ask` gives the password through a secret
  agent and neither program has one. Both now write the profile with its password as a keyfile owned by root with mode
  0600 in `/etc/NetworkManager/system-connections`, load it and connect it (WPA3-only networks use SAE). The installed
  system copies that profile. Unit tests check the keyfile text; no test has a real access point.
- The installer drew its drop-down lists with heavy white bars and grew the "I authorize erasing these disks" box when
  it was checked. Both are styled now (seen in a VM at 1280 × 800). With one eligible disk, Storage chooses it.
- A design review in a VM added: a visible keyboard focus on each installer control (Tab through every page), plain
  install steps under the progress bar, "owner password" on the lock screen, and an empty unlock that says "Enter the
  owner password." with no browser bubble. Only the console part runs in the browser checks.
- The Wi-Fi password field had no way to show the password. The console and the installer dialogs now have "Show
  password"; the browser checks of the console prove the switch, not a real network.
- The rest of that review is built: the Review step shows "Erase disks and install" in red; the Account page shows no
  error before you type, a mismatch only after you type in Confirm password, and "Show password"; each installer page
  scrolls when the screen is lower than 800 px; Network shows Ethernet and Wi-Fi as cards; Storage hides the data-drive
  section with one disk and lists excluded drives under "Drives not shown"; the first lock screen says "Welcome to" the
  computer name; the connect card has one primary action; the sign-in window says "Use my phone instead" and shows the
  confirm code only on the code page. The Calamares parts were checked with a patch dry run and a C++ syntax check, not
  in a build; only the console parts run in the browser checks.

Steps, on a laptop with Anima OS of this build, with a panel scale above 1 (for example a 1920 × 1080 panel):

1. Install, start the computer and unlock the console. Open Workloads.
   Expected: the Hosting section shows the service as running, with no "Hosting setup required".
2. Choose Sign in to Anima, then Use my phone instead.
   Expected: the whole QR is visible with a white margin on each side, and the code below it is shown whole. A phone camera reads the QR.
3. Sign in and choose Add this computer.
   Expected: the computer is added, or the dialog names the program that stopped and its reason, which is not `No such file or directory`.
4. In the installer, on the Network page, connect to a secured WPA2 network. Type the password, select Show password,
   then clear it.
   Expected: the password is shown while Show password is selected, and hidden again after. The computer connects.
5. After the install, open Network in the console. Expected: the same network is connected without a password.
   Choose a different secured network (WPA2, and WPA3 if there is one) and connect.
   Expected: each connects. `journalctl -b -u NetworkManager` shows no `No agents were available`.
6. Start the installer again on a laptop with a 1366 × 768 panel, or on any panel. On Account, look before you type,
   then type a password and a different confirm password, then select Show password.
   Expected: no error before you type; "do not match" only after you type in Confirm password; both fields show the text.
7. Go to Network, Storage and Review. Expected: Network shows cards; with one disk, Storage has no data-drive section and
   "Drives not shown (N)" opens the excluded list; on Review the button "Erase disks and install" is red. On a 768 px
   panel, each page scrolls and no text is cut.
8. After the install, look at the first lock screen. Expected: "Welcome to anima-node-…", with no line about remote
   connections. After Add this computer and a lock, it says "This computer keeps working." again.
9. OS3-R26 polish. On the installer Ready page: Expected: one instruction (shut down, remove the USB drive, turn the
   computer on) and Shut down is the filled button. With one disk, Storage says "Choose the disk to install Anima OS
   on.", Review says "I authorize erasing this disk." and the button "Erase disk and install"; the install USB is not
   listed as an untouched drive.
10. In the console, look at the footer and Workloads. Expected: Terminal, Turn screen off, Restart and Shut down each
    have a visible label on a wide screen; Workloads with nothing deployed shows "No workloads yet" and no filters; the
    phone sign-in page shows the confirm code once, in the large box.

Result: Open.

## HT-243 — Stripe in live mode for the hosted plans

Status: Open. Requirement: OFR-050, OFR-051, OFR-053 to OFR-055, OFR-058 (private site plan, HUB-OF2).

The account site charges, refunds and reads invoices in the test mode of Stripe only. The tests use
a fake of Stripe. No test used the live mode, Stripe Tax with real registrations, or a real card.
The plan choice, the cancel, the warnings and the day-30 delete stay switched off until this check
and the checks of those functions pass. The prices are kept outside this repository (R-434).

1. In the Stripe dashboard, in live mode, turn on Stripe Tax and add each registration that the
   accountant names. Stripe Tax shows each registration as active.
2. Make the product of Solo with its monthly price from the business plan, with tax behaviour
   "exclusive". The product has one active monthly price, and the site's production settings name
   it.
3. Set the Customer Portal to change the card and to show the invoices only (OFR-054). The preview of
   the portal shows no cancel and no change of plan.
4. Add the live webhook endpoint of the account site, and put the live keys and the signing secret of
   the endpoint in the production settings of the site, as HUB-OF2 says. The site's log shows each
   signed live event that Stripe sends as accepted, with no signature error.
5. Register the wallet domains in Stripe. Stripe shows each domain as verified.
6. In the settings of Stripe's retries, turn on the retries of one-off invoices: the monthly invoice
   of an account is a one-off invoice, and its setting is apart from that of subscriptions. Set the
   window to 2 weeks with up to 8 tries (OD-OFR25). The settings page shows both.
7. Run the move to live of the account site, with the re-account of the pool service, as HUB-OF2
   says. The run ends with no error, and each existing account has a customer in live mode.
8. Save a real card on a test account of your own in live mode. The account page shows the card, and
   no hub changes plan (a saved card alone changes nothing, HUB-C1).

## HT-240 — Automated email of the account site through Scaleway

Status: Open. Requirement: OFR-042, OFR-056, OFR-092 (private site plan, HUB-OF4, HUB-D10, HUB-D11).

The account site sends its automated email through Scaleway Transactional Email and keeps a record of
each bounce. The tests use a fake transport. Nothing ran against Scaleway, and the DNS of `anima.ing`
does not yet name Scaleway. Mail that people write stays in Proton Mail.

1. In Scaleway Transactional Email, add the domain `anima.ing`. Add its DKIM record, and add Scaleway
   to the SPF record beside Proton. Scaleway shows the domain as verified, and Proton still shows its
   own records as correct.
2. In Proton, add `notices@anima.ing` as an address of your mailbox (HUB-D10). A message that you
   send to it from another account arrives.
3. Make a sending key. Put it, the sender `notices@anima.ing` and a new `CRON_SECRET` in the
   production settings of the account site with the script of the site for mail settings. After the
   next deploy, a request to `/cron/daily` with no `authorization` header gets 401, not 503.
4. After the next daily run at 15:00 UTC, open that run in Vercel. Its answer has a `mail` part, not
   `"mail": "off"`, and the status is 200.
5. Reply to an automated email when the first one arrives. The reply reaches your Proton mailbox.

## HT-238 — The DMCA agent in the directory of the US Copyright Office

Status: Open. Requirement: OFR-078 (private site plan, HUB-OF10).

The operator decided on 2026-12-03 to register the agent now, before launch. The DMCA page of the
account site has a blank for the details of the registration. The vault note "Legal Pages Draft"
holds the details of the agent; they are not in this repository.

1. File the designation of the agent in the DMCA directory of the US Copyright Office, with the
   details of that note. The confirmation names the company as the service provider and gives a
   date.
2. Search the directory for the name of the company. The designation shows, with its date.
3. Give the date to the agent that writes the DMCA page. The page has no blank for the agent, and the
   vault records the date of renewal, three years after the date of the designation.

## HT-239 — The legal pages after the agent review

Status: Open. Requirement: OFR-067 to OFR-069 (private site plan, HUB-OF10).

The Terms, Privacy, Acceptable use, Refunds and DMCA pages are drafts in the vault note "Legal Pages
Draft". The operator decided on 2026-12-03 that an AI agent reviews the whole set, with no lawyer. An
agent review is not legal advice. The drafts mark each open point with `[COUNSEL]` or `[OPERATOR]`.

1. Give the whole set of drafts to your review agent. It gives an answer for each `[COUNSEL]` point.
2. Decide each point, and each `[OPERATOR]` point. No `[COUNSEL]` or `[OPERATOR]` mark is left in the
   drafts.
3. Sign the representatives in the EU and the UK (GDPR Art. 27) before sign-ups from the EU and the UK
   open. The Privacy draft names both.
4. When the account site publishes the pages (HUB-OF10), open each page on `www.anima.ing`. Each page
   loads, and the footer gives the legal name of the company.

## HT-241 — The move to Solo with consent and the first charge

Status: Open. Requirement: OFR-052 (private site plan, HUB-OF1).

The account site asks for consent to the price, charges the rest of the month and then tells the pool service to
change the hub. It is built and switched off. The tests use fakes of Stripe and of the pool service. Nothing ran
against Stripe: not the charge of a saved card, not 3-D Secure, not Checkout, not Stripe Tax.

Setup, used by the checks that name it: run the account site from a checkout of its `main` on your computer with a
store and a pool service that are only for tests, the test environment of the sign-in service, and the keys of the
Stripe sandbox, with Stripe Tax and the product of Solo set up there. Run `stripe listen` to the webhook of the local
site, as the README of the site says. Turn the switch of the plan choice on in that checkout, and do not commit it.
Never use the production store.

1. Sign in, add the card 4242 4242 4242 4242, make the free hub, then open "Your plan". The page names the card, the
   sum with tax for the rest of the month, and the monthly terms. Nothing is charged yet.
2. Do not tick the box and send the form. Nothing is charged.
3. More than ten minutes after you signed in, tick the box and confirm. The page asks you to sign in again. Nothing
   is charged.
4. Sign in again, tick the box and confirm. Stripe shows one paid invoice with the sum that the page showed, with
   tax. The page says that the hub is on Solo, and the test pool shows the hub on Solo.
5. With a second account and no card, confirm on "Your plan". Stripe Checkout opens, shows the same sum and the
   monthly terms beside its button. Pay. The hub changes to Solo, and the card is the default card of the customer.
6. With a third account, save the card 4000 0025 0000 3155 and confirm. Stripe's page of the invoice asks for the
   bank's check. Pass it. The hub changes to Solo. Do it again with a fourth account and fail the check: the hub
   stays free, and the account shows no failed payment.
7. With a card that is declined when charged (4000 0000 0000 0341), confirm. The page says that nothing changed.
   Stripe shows the invoice as void, and the account shows no failed payment.
8. In Stripe, open the invoice of step 4. Its footer carries the terms that the page showed.

## HT-236 — The cancel of Solo and its refund

Status: Open. Requirement: OFR-054 (private site plan, HUB-OF15).

"Move back to free" makes the hub free at once and, in the month of the upgrade, refunds the days not used with a
credit note. It is built and switched off with the plan choice. The tests use a fake of Stripe. No credit note was
made in Stripe, and none on an invoice that Checkout made.

Use the setup of HT-241.

1. On the account of its step 4, open "Your plan", then "Move back to free". The page says what happens and names the
   sum before tax that goes back, counted over the days left in the month, today included.
2. Press "Move back to free now". The test pool shows the hub as free. Stripe shows one credit note on the invoice
   with a refund to the card of that sum plus its tax. The page says that the hub is free.
3. Press the back button and confirm again. No second credit note is made.
4. Do steps 1 and 2 on an account that paid through Checkout (step 5 of HT-241). The result is the same.
5. On a third account on Solo, make the key of the local site unable to create credit notes (a restricted key), then
   cancel. The hub is free, and the page says that the refund did not go through. Put the key right and press "Try
   the refund again". One credit note is made.
6. On a Solo account with a failed payment, cancel. The hub is free and starts when the application opens it. The
   open invoice stays open in Stripe.

## HT-244 — The warnings of a failed payment

Status: Open. Requirement: OFR-056, OFR-092 (private site plan, HUB-T4).

The daily job sends an email on days 1, 14 and 27 after the first failed payment. It is built and switched off. The
tests use a fake transport and a fake store. No warning was sent, and the dates were not checked against real
invoices. The words say that the hub sleeps and that its data can be downloaded; the download is not built, so the
function stays off until it is.

Use the setup of HT-241 with the switch of the warnings on, and Scaleway set up (HT-240). Make
each test customer as in step 1 of HT-277, with a test clock whose time is as many days in the past as the
debt of the step must be old.

1. One day after the failed charge, call the daily job of the local site with its secret. One email arrives, "A
   payment for Anima.ing failed", with the right date of the delete.
2. Call the job again. No second email arrives.
3. With a debt that is 14 days old, call the job. One email arrives, "A payment for Anima.ing is still open".
4. With a debt that is 27 days old, call the job. One email arrives that names the day of the delete.
5. With an account that has no paid hub (moved to free), call the job. No email arrives.
6. Pay the invoice and call the job. No email arrives.
7. Read each email in a mail program. The sender is `notices@anima.ing`, and the words are the approved ones.

## HT-237 — The delete of day 30

Status: Open. Requirement: OFR-056 (private site plan, HUB-T5, HUB-D16).

The daily job deletes the paid hubs of an account whose payment is still open 30 days after it first failed. It is
built and switched off. The tests use fakes. A delete cannot be undone.

Use the setup of HT-244 with the switch of the delete on too, and a test hub that may be lost.

1. With a debt that is 30 days old and no warning of day 27 sent, call the daily job. Nothing is deleted, the job
   answers 500, and its log names the hubs.
2. With a second account and a debt that is 28 days old, call the job. The warning of day 27 arrives. Call the job
   again at once. Nothing of that account is deleted.
3. Two days later, call the job. The test pool shows the paid hub of the second account as deleted. A free hub of an
   account is not deleted. The invoice is still open in Stripe.
4. Call the job again. Nothing more happens.
5. In Stripe's settings, check what happens to an invoice after its last retry. Expected: it stays open (not marked
   uncollectible). Write what you see.

## HT-245 — The close, reopen and delete of an account on the pool server

Status: Open. Requirement: OFR-030 (private pool plan, AC-OF21, ACL-062).

The private pool service has `POST /v1/accounts/{account}/close`, `.../reopen` and
`DELETE /v1/accounts/{account}`. The tests use a fake pool server and check the commands as text. No
test ran `incus config set user.anima.closing`, stopped a real hub for a close, or released a hub image
over a closed hub. Not covered: the site (its account delete is in a pull request that is not merged),
storage, backups and the key store (none exists), and an account that pays for the hub of another
person (private AC-D63: the pool refuses the close).

Use test accounts and test hubs only: step 7 deletes the hubs for ever. Each request has the token of
the site, and a signature when the signing key is set (README of the pool service, "Signed requests").
Do not write the token or the key in the result.

1. Make two hubs for one test account. Join a device to the first. Put the second to sleep.
2. Send the close. Expected: 200, both hubs `asleep` with `"closing": true`. On the server,
   `incus config get hub-<id> user.anima.closing` says `ran` for the first and `slept` for the second,
   and `incus list` shows both Stopped. The device shows the hub as not reached.
3. Wait 5 minutes. Read the usage of the account two times. Expected: the seconds of the two reads are
   the same, and the usage log has one `closed` line for each hub.
4. Send a wake of the first hub. Expected: 409 `account_closing`. Open the hub in a browser at
   `hub.anima.ing`. Expected today: the general error page; write down what it says.
5. Send the reopen. Expected: the first hub runs, the second sleeps, and neither has the key. The
   device connects again with no new invite, and the data of the hub is as before. The usage log has
   `reopened`.
6. Send the close again. When a newer hub release exists, run the release of the hub image
   (`deploy/hub-image/release-pool.py`) over the two hubs. Expected: it ends well, both hubs keep
   `user.anima.closing` and are Stopped, and the seconds in the usage of the account do not grow.
7. Send the delete of the account. Expected: 200 with `"hubs": []`. `incus list` has neither hub,
   `incus storage volume list hubs` has no state volume of them, `/run/anima-door/` has no socket of
   them, and the usage log has two `deleted` lines.

## HT-251 — The command lines of a paid hub on a real Incus remote

Status: Open. Requirement: OFR-012 (private pool plan, AC-OF23, AC-OF24, ACL-060).

The private pool service has the command lines for a hub that is a virtual machine on an Incus remote,
and a wait for the agent of the machine. The service does not run them yet. The tests check them as
text. None ran against a server. Not covered: the image of a paid hub, the way from the door to the
machine (private AC-D58), and the move of a hub (private AC-D59).

Run the commands on `pool-hil-1` as the account of the service. `<r>` is the name of the remote. Use
a plain Debian 13 image. The account `cus_Test01` is not a real one. `<cpu>`, `<memory>` and `<disk>`
are the size of Solo in the private pool plan. The listing of the service does not read the remote, so
the test machine is on no invoice. Delete it at the end all the same: it uses the server.

1. `incus list <r>: --format json`. Expected: a list in JSON, with no error.
2. `incus launch images:debian/13 <r>:hub-httest --vm --config limits.cpu=<cpu> --config
   limits.memory=<memory> --config user.anima.size=solo --config user.anima.account=cus_Test01
   --config user.anima.plan=solo --device root,size=<disk>`. Expected: the machine is made. Write down
   the time it takes.
3. At once, run `incus exec <r>:hub-httest --force-noninteractive -- /usr/bin/true` again each 2
   seconds. Expected: it fails, then succeeds. Write down the time until it succeeds. The service gives
   up after 90 tries.
4. In the machine, run `df -h /`, `nproc` and `free -m`. Expected: about `<disk>`, `<cpu>` processors
   and about `<memory>`.
5. `incus config set <r>:hub-httest user.anima.suspended=payment`, then
   `incus config unset <r>:hub-httest user.anima.suspended`. Expected: both succeed.
6. `incus query <r>:/1.0/metrics`. Expected: lines with `name="hub-httest"`, among them
   `incus_cpu_seconds_total` and `incus_memory_MemTotal_bytes`.
7. `incus stop <r>:hub-httest`, `incus start <r>:hub-httest`, then step 3 again. Expected: both
   succeed.
8. `incus delete <r>:hub-httest --force`. Expected: step 1 no longer lists it.

## HT-281 — The storage gateway keeps objects at the supplier, sealed, in the folder of the account

Status: Open. Requirement: OFR-023, OFR-024, OFR-029, OFR-088 (private pool plan, AC-OF5, ACL-075).

The storage gateway is built in the private pool service. Its tests use a supplier in memory, and a second gateway in
the place of the supplier, over HTTP on one computer. No test reached Hetzner Object Storage. The gateway listens on
`127.0.0.1:8793` (the S3 face) and `127.0.0.1:8794` (the face for the pool) by default. The relay nodes use 8791 and
8792.

1. In the Hetzner console, make one bucket for Anima.ing storage and one S3 key. Give the key to the gateway only.
2. Make the root key of the gateway. Keep a copy offline before the first object is put (HT-282).
3. Start the gateway on the pool server with the settings of the README of the private pool service. Its log says that
   it listens. Its face for the pool answers on the loopback address only: from another computer, the port does not
   answer.
4. On the face for the pool, make a key with read and write access for a test account and the bucket `files`. The
   answer gives the secret one time. Ask for the keys of the account again: no secret is in the answer.
5. Set an S3 client to the address of the gateway, in path style, with this key. Put a small file and a large file.
   Read both again. They are the same as the files that you put.
6. In the Hetzner console, find the two objects. Their names start with `a/`, then 32 hexadecimal characters, then
   `/files/`. No name has the account. Download one object from the console. Its content does not show the text of the
   file, and it starts with the letters `AGS`.
7. Read a part of the large file with a range. The part is correct.
8. Change one character of the secret in the S3 client. Each request is refused.
9. Make a second key for another test account. With it, list and read the bucket `files`. The objects of the first
   account do not show, and a read of one of them is refused.

The result is good when all nine steps give the result that they say.

## HT-282 — The root key of the storage gateway can be put back

Status: Open. Requirement: OFR-029 (private pool plan, AC-OF5).

Without the root key, no object and no key of the gateway opens again. This check proves that the copy that is kept
offline is the correct key.

1. Stop the gateway. Set the root key from the offline copy, not from the server. Start the gateway.
2. Read the files of HT-281 again with the same key. They are the same.
3. Stop the gateway and set a wrong root key. The gateway does not start, and its log names a key file that does not
   open. Set the correct key again.

## HT-280 — The storage gateway applies the mode of an account, its limits, and the delete

Status: Open. Requirement: OFR-026, OFR-030, OD-OFR9, OD-STO9 (private pool plan, AC-OF5, ACL-076).

The tests use a supplier in memory. No test reached Hetzner Object Storage.

1. On the face for the pool, set the first test account to `read-only`. A put is refused with `AccountReadOnly`. A
   read and a delete work. Set it to `open` again.
2. Set a small number of reads for the account. Read until a read is refused with `ReadLimitExceeded`. A put still
   works. Remove the number again.
3. Make a presigned link with the key of step 4 of HT-281. Open it in a browser. It is refused. Make a key
   with links on, then a link with it. The browser downloads the file.
4. Set the second test account to `closed`. Each request of its key is refused with `AccountClosed`. Delete its
   storage on the face for the pool. In the Hetzner console, its folder is empty, and the objects of the first account
   are there. Its keys are refused.

## HT-279 — The storage gateway measures the stored use of each account each day

Status: Open. Requirement: OFR-027, STO-015 (private pool plan, AC-OF5, ACL-077).

The tests use a supplier in memory and a fixed clock. No daily measure ran over real days.

1. With the files of HT-281 in place, wait until the next day (UTC) and 10 minutes more.
2. On the face for the pool, read the stored use of the first account for this month. It has one record for each day,
   with the number of objects that you put. The record of today agrees with the files in the bucket.
3. Delete one file. On the next day, the record has one object less.

## HT-276 — The pool service with the server for paid hubs, also with the link down

Status: Open. Requirement: private pool plan, AC-OF23, ACL-065.

With the setting `ANIMA_CLOUD_PAID_REMOTE`, the private pool service lists the pool server and that remote. It sends
each command of a hub to the server of the hub. While the remote does not answer, the listing is marked
`"partial": true` and the actions that need all hubs answer 502 (AC-D61). The tests use fakes only. Not covered: the
make of a paid hub (HT-274), the way from the door to it (HT-272), the move of a hub
(HT-275), and the firewall rules of the new server.

`<r>` is the name of the remote. `<link>` is the address of the paid server inside the link. `<interface>` is the
interface of the link. `<unit>` is the name of the unit and of the account of the pool service. `<env file>` is its
environment file. Do not write a token or a key in the result. Each request has the token of the site, and a signature
when the signing key is set.

1. On the paid server, install Incus from the packages of the system. Make a storage pool with quotas of
   `<pool size>`, as on the pool server. Put the root disk of the profile `default` in it. Run
   `incus config set core.https_address <link>:8443`. Expected: `ss -ltn` shows that port on `<link>` only, and the
   port does not answer on the public address from outside.
2. On the paid server, run `incus config trust add <unit>`. It prints a one-time token.
3. On the pool server, run `sudo -u <unit> incus remote add <r> <token>`. Then run
   `sudo -u <unit> incus list <r>: --format json`. Expected: `[]`.
4. Run `time sudo -u <unit> incus list <r>: --format json` three times. Write down the times. The service gives this
   listing 10 seconds.
5. Add `ANIMA_CLOUD_PAID_REMOTE=<r>` to `<env file>`, then run `systemctl restart <unit>`. Expected: the list of hubs
   (`GET /v1/hubs`) has the same hubs as before and no `partial`, and the service logs no warning.
6. Make the test machine of HT-251, steps 2 and 3. Expected: `GET /v1/hubs/httest` answers it. A sleep and then a wake
   through the service succeed, and `incus list <r>:` shows Stopped and then Running.
7. On the paid server, stop the link with `systemctl stop wg-quick@<interface>`. Keep a way in by SSH from outside the
   link. Expected, within a minute: `GET /v1/hubs` has `"partial": true` and no `httest`. `GET /v1/hubs/httest` and a
   make answer 502 `isolation_tool_failed`. A free hub of the pool server can be put to sleep and woken. Write down how
   long each answer takes.
8. With the link still down, run the invoice command of the pool service with `--period <this month> --dry-run` and the
   environment of the service. Expected: it says that the server for paid hubs did not answer.
9. Wait 3 minutes. Expected: the usage log has no `deleted` line for `httest`.
10. Start the link again. Expected: `GET /v1/hubs` has `httest` and no `partial`, and the usage log has no new `made`
    line for it.
11. Delete `httest` through the service. Expected: success, `incus list <r>:` does not have it, and the usage log has
    one `deleted` line.

## HT-274 — A paid hub made as a virtual machine

Status: Open. Requirement: private pool plan, AC-OF24, ACL-066.

With `ANIMA_CLOUD_PAID_MAKES=on`, the private pool service makes a new hub on a paid plan as a virtual machine on the
paid server. It tells the hub the addresses that it never reaches and its origin, writes its cloud key and starts the
hub again. It is switched off. No image was made and no machine started. A hub on the paid server gets no relay token
and no relay address: an instance key does not tell a virtual machine (AC-OF24). Not covered: the way from the front
door to the machine (HT-272), the move of a hub (HT-275), a release of the image on machines (AC-OF27),
and the disk figure of a machine.

Set `ANIMA_CLOUD_PAID_MAKES` back to nothing at the end, until HT-272 passes. Use a test account only, and
delete the test hub. `<addresses>` are the public addresses of both servers and their addresses in the link. `<r>`,
`<unit>` and `<env file>` are as in HT-276. Do not write a token, a key or the content of
`/etc/anima/cloud.key` in the result.

1. On the paid server, as root, go to a folder with `make-image.sh`, `build.sh`, `anima-hub.service`, `probe-deny.sh`,
   `anima-hub-vm.conf` and `anima-hub-forward.service`. Run `sh make-image.sh <commit> vm`. Expected:
   `made the image anima-hub-vm-<8 characters>`. Write down the time and the size of the image.
2. Do steps 1 and 2 of HT-272 first. Then, on the pool server, add to `<env file>`:
   `ANIMA_CLOUD_PAID_IMAGE=anima-hub-vm-<8 characters>`, `ANIMA_CLOUD_PAID_HOST_ADDRESSES=<addresses>` (it also holds
   `<subnet>`), `ANIMA_CLOUD_PAID_SUBNET`, `ANIMA_CLOUD_PAID_POOL_ADDRESS` and `ANIMA_CLOUD_PAID_MAKES=on`. Restart the
   service. Expected: it starts.
3. Make a test hub on the plan `solo` through the service. Expected: success. Write down the time.
   `incus list <r>:` shows a virtual machine `hub-<id>`, and the pool server has no instance of that name.
4. Run `incus exec <r>:hub-<id> -- sh -c 'cat /etc/anima/hub.env; systemctl is-active anima-hub; ls -l /etc/anima'`.
   Expected: the addresses and, when each hub has an address, the origin; `active`; `cloud.key` owned by `anima`.
   `hub.env` has no relay token and no relay address.
5. In the machine, run `journalctl -u anima-hub -n 50`. Expected: the hub started, with no refusal of the address list.
6. In the machine, run `df -h /`, `nproc` and `free -m`. Expected: the disk, the processors and the memory are those
   of the size.
7. Ask for an access to the hub through the service, and join a test device with it. Expected: the invite comes back.
   Write down how long the ask takes. This hub has no relay token, so a relay node does not carry it. Do not check
   the path of the device here.
8. From inside the hub (a check or a terminal of the joined device), try to reach one of `<addresses>` and the address
   of another test hub on the bridge. Expected: refused.
9. Sleep the hub, then wake it. Expected: both succeed, and `anima-hub` is active again with the same data.
10. Wait 10 minutes with the hub idle, then read the usage of the account. Expected: processor use near zero, not near
    100 percent, and a memory figure. Write both down, and write the memory of an idle machine seen from the paid
    server against an idle container of the same size.
11. Delete the test hub through the service. Expected: `incus list <r>:` does not have it.

## HT-272 — The way from the front door to a paid hub

Status: Open. Requirement: private pool plan, AC-OF25, ACL-067.

A new paid machine gets a fixed address on the bridge of the paid server, and a socket there that takes the pool server
only and passes to the hub. The program `forward` of the pool service listens at the socket path of the front door for
each paid hub and passes each connection over the link. The tests use fakes and a listener on the loopback address
only. Nothing is installed. Not covered: the move of a hub (HT-275).

`<subnet>` is the network of the bridge. `<bridge address>` is its first address with the prefix. `<dhcp range>` is a
range outside `<subnet>` or at an end that hubs do not reach. `<pool link>` is the address of the pool server in the
link. `<bridge>` and `<interface>` are the names of the bridge and of the link. `<r>`, `<unit>` and `<env file>` are
as in HT-276. Use a test account and delete the test hub. Do not write a token or a key in the result.

1. On the paid server, make a managed bridge `<bridge>` with `ipv4.address=<bridge address>`, `ipv4.dhcp=true`,
   `ipv4.dhcp.ranges=<dhcp range>` and `ipv6.address=none`. Make it the network of the profile `default` (device
   `eth0`). If `<dhcp range>` cannot be outside `<subnet>`, make the bridge larger and give `<subnet>` as a part of it.
2. Set the route and the firewall. The link carries `<subnet>` to the paid server (`AllowedIPs` on the pool server, and
   forwarding on the paid server). On the paid server, the firewall lets port 8443 into `<subnet>` from `<pool link>`
   only. It forwards nothing from `<bridge>` to `<bridge>`. It lets no machine reach the paid server or `<pool link>`
   with a connection that the machine starts. Expected: a machine can still reach the internet.
3. On the pool server, make a file `forward.env` beside `<env file>` (mode 0640, owner root) with `ANIMA_CLOUD_PAID_REMOTE=<r>`
   and `ANIMA_CLOUD_DOOR_GROUP=<gid>`. Install `deploy/anima-forward.service`, then run
   `systemctl enable --now anima-forward`. Expected: `active`, and `journalctl -u anima-forward` shows no warning.
4. Make the test hub as in steps 2 and 3 of HT-274. Expected: `incus config show <r>:hub-<id> --expanded` has
   `ipv4.address` of `<subnet>` on `eth0` with the three `security.` keys, and the machine has that address.
5. In the machine, run `systemctl status anima-hub-forward.socket` and `ss -ltn`. Expected: the socket is active on
   `<address>:8443`. The hub itself listens on `127.0.0.1:8443` only.
6. On the pool server, within 10 seconds of the make, run `ls -l /run/anima-door/hub-<id>.sock`. Expected:
   `srw-rw---- <unit> anima-door`. Then run
   `sudo -u anima-door curl -sS -o /dev/null -w '%{http_code}\n' --max-time 10 --unix-socket /run/anima-door/hub-<id>.sock -H 'Host: <the host the hub was told>' http://hub/health`.
   Expected: `200`. The same command with `sudo -u nobody` is refused.
7. From another machine on the bridge, and from the paid server itself, run
   `curl --max-time 5 http://<address>:8443/health`. Expected: no answer.
8. Sign in at the front door in a browser as the test account. Expected: the page of the hub loads and signs in. Write
   down how long the first page takes, and the same for a free hub of the pool server.
9. Leave a page open that holds a connection of another protocol (a terminal of a device) for 30 minutes. Expected: it
   stays open and answers.
10. With the page open, run `systemctl restart anima-forward`. Expected: the connection ends. After at most 10 seconds
    the page works again with no new sign-in.
11. Sleep the hub. Expected: the socket file stays, and the page of the door is the one of a hub that sleeps. Wake it.
    Expected: the page works again, and the machine has the same address.
12. Stop the link (as in step 7 of HT-276). Load the page. Expected: after about 5 seconds the door says
    that the hub did not answer. Write down the page. A free hub works. Start the link. Expected: the page works again
    with nothing else done.
13. Delete the test hub. Expected: within 10 seconds `/run/anima-door/` has no socket of it.

## HT-275 — The move of a hub between the pool server and the paid server

Status: Open. Requirement: private pool plan, AC-OF26, ACL-068.

With `ANIMA_CLOUD_PAID_MOVES=on`, the private pool service moves a hub to the server of its plan. It makes the new
instance, copies the data with the own copy tool of the hub, and renames the old instance only after the new hub
answers. A hub that moves to the paid server takes no relay token and no relay address. It is switched off. The tests
use two fake servers only. No move ran on a server. Not covered: the release of the hub image on paid hubs (AC-OF27),
and what the site tells the person before a move (AC-D62).

Use a test account and test hubs only. Do not write a token, a key or the content of `/etc/anima/cloud.key` in the
result. The pool server needs the pool image and the paid server needs the machine image, both of the same public
commit as the test hub (`cat /opt/anima/VERSION` in the hub). Set `ANIMA_CLOUD_PAID_MOVES` back to nothing at the end,
until each step has passed. `<r>`, `<unit>` and `<env file>` are as in HT-276.

1. Make a test hub on the plan `free` of `<memory>` and `<disk>`. Join a test device. Make a check, a few events and a
   browser sign-in. Put `<test data>` of data in it. Write down what the hub shows: devices, checks and the last
   events.
2. Add `ANIMA_CLOUD_PAID_MOVES=on` to `<env file>` and restart the service. Expected: it starts. No hub of another
   account moves unless its plan and its server do not fit. Check `GET /v1/hubs` first and write down which hubs would
   move.
3. Leave the page of the hub open. Change the plan of the test hub to `solo`. Expected: the answer comes at once. Within
   a minute the hub reads as `making` and the page says that the hub is starting. A sleep of it answers 409
   `hub_is_making`.
4. Write down the time until the hub reads as running again, and the output of `journalctl -u <unit>` for the move.
   Expected: it says that the hub has moved, with no warning.
5. Check the result. `incus list <r>:` has `hub-<id>`. The pool server has a stopped `moved-<time>-<id>` and no
   `hub-<id>`. The address, the sign-in, the devices, the checks, the events and the keys are the same as in step 1.
   The device connects again with no new invite. The usage log has one `replanned` line and nothing for the move.
6. In the new hub, run `ls /var/lib/anima`. Expected: no `move-copy` folder. In the stopped old hub (do not start it)
   there is none either.
7. Change the plan back to `free`. Expected: the same as steps 3 to 5, in the other direction. The new container has
   the door device, `/run/anima-door/hub-<id>.sock` exists and the browser reaches the hub. This checks that the socket
   of the forwarder does not block the socket of the container.
8. Put the hub to sleep, then change the plan to `solo`. Expected: it moves and is asleep after. A wake works, and the
   page loads. Do the same back to `free`.
9. Test a broken move. On the pool server, make the two images differ: set `ANIMA_CLOUD_PAID_IMAGE` to an image of
   another commit and restart. Then change the plan to `solo`. Expected: the old hub runs as before with its data, no
   machine is left on the paid server, and `incus config get hub-<id> user.anima.move_failures` says `1`. The move is
   tried again after an hour, three times in all. Set the right image again and remove the key with
   `incus config unset hub-<id> user.anima.move_failures`. Expected: within a minute it moves.
10. Test a stopped service. Start a move, and while it copies the data, run `systemctl stop <unit>`. Wait a minute,
    then start it. Expected: within a few minutes the old hub runs again as before, no second instance is left, and the
    failure count is 1.
11. Stop the link during a move (step 7 of HT-276). Expected: the move fails or waits. After the link is
    back, the hub is whole on one server within a few minutes. Write down what the log says.
12. Measure the time of steps 4 and 7 for a hub with `<test data>`. The commands that carry the data give up after 1
    hour.
13. Test the way back from a kept copy. Stop the service. Delete `hub-<id>` where it is now. On the server of the kept
    copy, run `incus config set moved-<time>-<id> user.anima.move_failures=3`, then
    `incus move moved-<time>-<id> hub-<id>`. Start the service. Expected: within a minute the old instance runs with
    the data of the time of the move, with its door when it is on the pool server, and does not move again. Remove the
    key when the test ends.
14. Delete the test hub through the service. Expected: within a minute no `moved-...` instance of it is on either
    server, and no state volume of it is left (`incus storage volume list hubs`).
15. After a move that is left alone, check on day 8 that the kept copy and its volume are gone.
16. After the next release of the hub image on the pool server, check that `release-pool.py` accepts a hub that moved.
    Note that a paid hub cannot move back until both images are of its commit (AC-D70).

## HT-269 — The daily backups of paid hubs and the restore drill

Status: Open. Requirement: private pool plan, AC-OF4, ACL-069; OFR-016 to OFR-018.

With `ANIMA_CLOUD_BACKUPS=on`, the private pool service takes one paid hub with no backup on this day (UTC) once a
minute. It copies the running database, adds `vault.key` and `data-keys/`, encrypts them with `age` in the hub, and puts
the file into the storage of the account. The newest 7 stay. The command `backup-fetch` of the pool service and
`deploy/restore/restore-hub.sh` restore a backup on another host, in an instance with no network. The service reaches
the storage gateway at `127.0.0.1:8793` and `127.0.0.1:8794` by default. It is switched off. The tests use fakes only:
no real `age`, hub, supplier or restore. Not covered: the download for the owner (HT-271), putting a lost hub
back into service, and the files of `files/`.

Use a test account and test hubs. Do not write a token, a key, the restore key or the content of a backup in the
result. `<hub>` is the instance of the test hub (with `<r>:` in front on the paid server). `<id>` is the id of the hub.
`<program>` is the program of the pool service, `<unit>` its unit, `<env file>` its environment file and
`<state folder>` its state folder. `<r>` is as in HT-276.

1. Run `apt install age` on the pool server. Build the pool image and the machine image (step 1 of HT-274) and
   set them in the service. Give the new pool image to the pool hubs with the release of the hub image. Make a new test
   hub on the paid server (a release on machines is not built, AC-OF27). Expected: `incus exec <hub> -- age --version`
   prints a version in each.
2. On a computer that is not the pool server, run `age-keygen -o restore.key`. Keep the file offline with a second
   copy. Only the line that starts with `age1` goes to the server. Without this file no backup can be read.
3. Before the switch, run `GET /v1/hubs`. Write down each hub on a paid plan. Each of them gets a backup after the
   switch.
4. Add `ANIMA_CLOUD_BACKUPS=on`, `ANIMA_CLOUD_BACKUP_RECIPIENT=<the age1 line>` and
   `ANIMA_CLOUD_STORAGE_TOKEN=<the token of the gateway>` to `<env file>`, and restart the service. The settings of the
   backups use the ports 8793 and 8794 of the gateway. Expected: it starts.
5. Prepare a test hub on the plan `solo`. Join a test device, add a check of a page whose requests you can see, add a
   notification channel that reaches only you, and put `<test data>` of data in it. Write down what the hub shows.
6. Expected within a few minutes: `journalctl -u <unit>` says "the hub was backed up", and
   `incus config get <hub> user.anima.backed_up` gives a time of today. The hub did not stop: the device stayed
   connected and the page worked. Write down how long it took and the size of the object, `<size>`.
7. With a key of the test account, check the bucket `backups`. It has `<id>/<date>.tar.age` and
   `<id>/keys/age1....age`. The backup starts with `age-encryption.org/v1`, and
   `age --decrypt --identity restore.key` on it fails (it is encrypted to the key of the hub). The face of the gateway
   for the pool lists no key left from the run. In the hub, `/var/lib/anima/backup` is gone. On the pool server,
   `<state folder>/backups/spool` is empty, and `keys/<account>/` has `<id>.pub` and `<id>.key.age`, mode 0600.
8. Do the same for a test hub that is a container of the pool server and one that is a machine of the paid server.
   Write down both times.
9. Wait 10 minutes. A free hub, a paid hub that sleeps and a hub that is suspended for a failed payment have no new
   object and no `user.anima.backed_up` of today.
10. Stop the storage gateway, then run `incus config unset <hub> user.anima.backed_up`. Expected within a minute: a
    warning that the hub was not backed up, and `user.anima.backup_failed` is set. No second try follows in the next 10
    minutes. Start the gateway and unset `user.anima.backup_failed`. Expected: the backup is made.
11. Only 7 stay. With a key of the account that writes, put 7 small files named `<id>/<an old date>.tar.age`, then
    unset `user.anima.backed_up`. Expected after the backup: 7 backups, the newest, with the one of today.
12. Set the account to `read-only` in the gateway (HT-280), then unset `user.anima.backed_up`. Expected:
    the backup fails and the old ones stay (AC-D74). Set the account to `open` again.
13. Do the drill on a different host with Incus, `age`, `restore.key` and the pool image of the commit of the test hub
    (`cat /opt/anima/VERSION` in the hub). On the pool server, run
    `<program> backup-fetch --account cus_... --hub <id> --to <folder>` with the environment of the service. Copy the
    folder to the host and run `deploy/restore/restore-hub.sh <image> restore.key key-....age backup-....tar.age` (set
    `ANIMA_RESTORE_POOL` if the storage pool of that host is not `default`). Expected: "restored into restore-drill in
    `<n>` seconds". Record the date and the time that it took (OFR-018).
14. Run `incus config show restore-drill --expanded`. It has no network device, and
    `incus exec restore-drill -- ip -o link` shows only `lo`. Expected: the page of the check of step 5 got no request
    from the copy, and no notification arrived.
15. Check that the data of step 5 is in the copy (the devices and the checks). No tool for this check is built. Write
    down how you checked.
16. Run `incus delete --force restore-drill`, and delete the fetched folder.
17. At the next release of the hub image on the pool server, check that `release-pool.py` accepts a hub that was backed
    up.
18. Delete the test hub. Its backups stay until the account is deleted (AC-D73). If a step failed, remove
    `ANIMA_CLOUD_BACKUPS` and restart.

## HT-271 — The download of a hub that sleeps for a failed payment

Status: Open. Requirement: private pool plan, AC-OF28, ACL-070.

With `ANIMA_CLOUD_DOWNLOAD=on`, the private pool service gives the site, for a suspended hub, a link of 15 minutes to
its newest daily backup. Once for each suspension, it gives the key that opens the backup. To make the link, the
service asks the storage gateway for a key with links on. A systemd unit that holds the restore key opens the sealed
key. The service does not read that key. It is switched off. The tests use fakes, and the link with the gateway code on
one computer. systemd never loaded the unit files. No real `age` ran. Not covered: the page of the site, the restore
command of a self-hosted hub, the emails of a failed payment and the delete of day 30.

This entry fits AC-D78 decided as B only, which the plan does not recommend: the check puts the restore key on the pool
server. With AC-D78 decided as A, the entry is written again after that build. Step 1 fits AC-D79 decided as A (a
public name of its own with TLS on the pool server). AC-D79 is open: with a different answer, step 1 is written again.

Use a test account and test hubs. Do not write a token, a key, a link or the content of a backup in the result. `<hub>`
is the instance of the test hub (with `<r>:` in front on the paid server). `<id>` is the id of the hub. `<files>` is the
public address of the storage. `<unit>` and `<env file>` are as in HT-269. The requests to the pool service
have the token of the site, and a signature when the signing key is set.

1. Give the S3 face of the storage gateway (default port 8793) its public address with TLS (AC-D79). The proxy keeps
   the `Host` header. Expected from another computer: `<files>` answers with an error of the gateway, and the face for
   the pool (default port 8794, set by `ANIMA_CLOUD_STORAGE_ADMIN`) cannot be reached.
2. As root, run `install -d -m 0700 /etc/anima-release`. Put `restore.key` there, owner root, mode 0600.
3. Copy `deploy/anima-key-release.socket` and `deploy/anima-key-release@.service` to `/etc/systemd/system/`. Run
   `systemctl daemon-reload`, then `systemctl enable --now anima-key-release.socket`. Expected:
   `systemd-analyze verify /etc/systemd/system/anima-key-release.socket` prints no error, and the socket listens with
   owner root, group `<unit>`, mode 0660.
4. Test the unit alone with the sealed key of the test hub:
   `sudo -u <unit> sh -c 'nc -N -U /run/anima-key-release.sock < <state folder>/backups/keys/<account>/<id>.key.age | age-keygen -y'`.
   `<state folder>` is the state folder of the pool service. Expected: it prints only the public key, the same line as
   in `<id>.pub`. The account `nobody` is refused. `journalctl -u 'anima-key-release@*' | grep -c AGE-SECRET-KEY`
   prints 0.
5. Add `ANIMA_CLOUD_DOWNLOAD=on`, `ANIMA_CLOUD_STORAGE_PUBLIC_URL=<files>` and
   `ANIMA_CLOUD_STORAGE_TOKEN=<the token of the gateway>` to `<env file>`, and restart the service. Expected: it
   starts.
6. Take a test hub on a paid plan that has a backup of today and `<test data>` of data. Suspend it
   (`POST /v1/hubs/<id>/suspend` with its account) and set the account to `read-only` in the gateway.
7. Send `POST /v1/hubs/<id>/download` with `{ "account": "cus_..." }`. Expected: 200 with `url`, `made`, `bytes` and
   `expires_at`, and the header `cache-control: no-store`. On another computer the URL gives a file of `<size>`. Its
   first line is `age-encryption.org/v1`. After 15 minutes the URL is refused. The link works while the account is `read-only`.
8. Ask for the link two times. Expected: the first URL is refused at once, and the second works.
9. Send `POST /v1/hubs/<id>/download/key`. Expected: 200 with `key`. Keep it in a file on the other computer only. Ask
   again. Expected: 409 `key_already_released`. `incus config get <hub> user.anima.key_released` gives a time.
10. On the other computer, run `age --decrypt --identity <the key file> <backup file> | tar -t`. Expected:
    `database.dump`, `vault.key`, `data-keys/` and `VERSION`. Then delete the key file and the backup file.
11. Test a hub that is not suspended. Expected: both routes answer 409 `hub_not_suspended`. Test another account.
    Expected: 409 `account_mismatch`.
12. Resume the hub and suspend it again. Expected: the key is given one more time.
13. Resume and suspend again, then run `systemctl stop anima-key-release.socket` and ask for the key. Expected: 502
    `key_release_failed`, and `user.anima.key_released` is empty. Start the socket and ask again. Expected: 200.
14. Do steps 6 to 10 again with a test hub that is a machine of the paid server.
15. Read `journalctl -u <unit>`, the log of the gateway and the log of the proxy of step 1. Expected: none holds
    `AGE-SECRET-KEY` or `X-Amz-Signature`. A proxy that logs addresses with their query must not do so.
16. If a step failed, remove `ANIMA_CLOUD_DOWNLOAD`, restart the service, run
    `systemctl disable --now anima-key-release.socket`, and delete `/etc/anima-release/restore.key`. Delete the test
    hubs.

## HT-277 — A hub sleeps when Stripe's retries end

Status: Open. Requirement: OFR-056 (private site plan, HUB-OF3).

The site suspends the paid hubs of an account when Stripe will not try the invoice again, not at the first failed
charge. It resumes them at the payment. It is built and switched off. The tests use fakes. It is not checked what
Stripe shows on a one-off invoice after its last retry, and the suspend of the pool service did not run.

Use the setup of HT-241, with the switch of this function on too. In the sandbox, turn on the retries of one-off
invoices, 8 tries in 2 weeks, and let Stripe leave the invoice open after the last try.

1. Make a customer on a Stripe test clock whose time is 20 days in the past. Point a new test account of the local
   site at that customer in the test store, before the account makes its hub. Add the card 4242 4242 4242 4242, make
   the hub and move it to Solo. Then make 4000 0000 0000 0341 the default card of the customer in Stripe. Make a
   one-off invoice that charges the card automatically, and finalize it. The first charge fails. The hub still runs,
   and the account page warns of the failed payment.
2. Advance the clock day by day to the last retry. After each step, read the invoice in Stripe and note "next payment
   attempt". Expected: it has a date until the last try and is empty after it.
3. After the last try, once the invoice is 14 days old, call the daily job of the local site with its secret. The test
   pool shows the paid hub as suspended for payment. The application does not wake it, and the account page says that
   the hub sleeps and how to wake it.
4. Pay the invoice with the card 4242 4242 4242 4242. The hub is resumed, and the application can open it.
5. If step 2 shows a different thing (an empty "next payment attempt" after the first try, or a date after the last
   one), write it here. The function must not be turned on.

## HT-278 — Signed requests from the account site to the pool service

Status: Open. Private site plan, HUB-OF14.

The account site signs each request to the pool service. The tests check two fixed signatures of the pool service. No
signed request reached a running pool service.

1. After the site is deployed with the signing, put the signing key in the production settings of the site with the
   script of the site, and deploy. The account page still shows the usage of your hub.
2. Then set the same key on the pool service, and restart it. The account page still shows the usage, and the
   application still opens the hub.
3. Send one request to the pool service with the token and no signature. It is refused.
4. If step 2 fails, take the key off the pool service first, then write what you saw.

## HT-283 — Leaving the old waitlist, and the retention of the logs of the site

Status: Open. Requirement: OFR-067 (private site plan, HUB-OF17, HUB-D22).

The site has a page that deletes an entry of the old waitlist. It is built and switched off. The tests use a fake
store. The page did not run against the real one. The retention of the logs was read in the documents of Vercel
(runtime logs: 1 hour on Hobby, 1 day on Pro), not in the account.

1. In the Vercel dashboard, read the plan of the site. Open the settings of the team for Observability Plus and log
   drains. Expected: neither is on, so no log of the site is kept longer than 7 days. Write the plan and what you see.
2. After the switch of the leave page is on, add an entry of your own to the waitlist of a test store, in the form of
   the old entries. Open `/waitlist/leave` and give its email address. The page says that it is not on the list any
   more, and the entry is gone from the store.
3. Do step 2 with a phone number written with spaces. The result is the same.
4. Give an address that was never on the list. The page says the same words, and no other entry is gone.

## HT-268 — The delete of an account, its undo and the delete after 7 days

Status: Open. Requirement: OFR-030 (private site plan, HUB-OF16, HUB-D23 to HUB-D25).

A person deletes their account. The hubs stop at once, an email gives a link that undoes it for 7 days, and the daily
job then deletes everything but the records of billing. It is built and switched off. It needs the account delete of
the pool service. The tests use fakes of the store, the pool service, Stripe, the sign-in service and email. The calls
of the site ran once against the own routes of the pool service, with a fake in place of its virtual machines. None
ran on a pool server.

Use the setup of HT-241 with the switch of the delete of an account on, a pool service that has the account delete,
Scaleway set up (HT-240), and test accounts that may be lost.

1. More than ten minutes after you signed in, open "Delete account" and confirm. The page asks you to sign in again,
   and nothing changes.
2. Sign in again, tick the box and confirm. The account page says that the account is being deleted and from which
   day. The test pool shows the hubs stopped. One email arrives with a link.
3. With the application signed in to that account, open the hub. It is refused, and no hub wakes. In the browser, the
   door of the hub sends you to the account page. For a door that was open before the delete, note whether the hub can
   still be woken from it.
4. Open the link of the email in a window with no sign-in. Nothing changes until you press "Keep my account". Press
   it. The account page is as before, and the hub opens again. The link then does nothing.
5. Delete again, on an account that moved to Solo this month. Set the day of the request in the test store 7 days
   back, then call the daily job. The test pool shows the hubs deleted. Stripe shows one credit note with a refund.
   The sign-in service shows no user for the account or for its connected sign-in method. The Stripe customer and the
   invoices are still there.
6. Sign in with the same email address. You get a new, empty account.
7. Delete one more account with the mail key removed. The page says that the account was not deleted, and its hub
   still opens.

## HT-270 — The Stripe customer of a deleted account

Status: Open. Requirement: OFR-030 (private site plan, HUB-OF16).

After the delete of an account, the Stripe customer is kept until the invoice for the use before the delete is paid or
void. The daily job then deletes it. It is built and switched off with the delete of an account. The tests use fakes of
Stripe and of the pool service. No customer was deleted in Stripe, and the use of a deleted account was not read from a
pool service.

Use the setup of HT-268, with the invoice command of the test pool service set to the Stripe sandbox. The
job looks from the 3rd of the month after the delete was asked. Wait for that day, or set the time in the hash
`closed_customers` of the test store to a date in an earlier month.

1. Delete an account that ran a paid hub for some hours in a month that has ended. Before the invoice run, set its time
   in `closed_customers` back and call the daily job. The job answers 500, and the customer is still in Stripe.
2. Run the invoice command of the test pool service for that month. One invoice appears on the customer of the deleted
   account, and it is charged to the saved card.
3. Call the daily job again. Stripe shows the customer as deleted. The paid invoice is still readable.
4. Delete a second account whose card then fails (4000 0000 0000 0341). Run the invoice command and the daily job. The
   invoice is open, and the customer is kept. Void the invoice in Stripe and call the job. The customer is deleted.
5. Delete an account that had only a free hub. Call the job with its time set back. The customer is deleted, and no
   invoice was made.
6. Use a Stripe key that may not delete customers and call the job for one more account. The job answers 500, and its
   log says that a customer was not deleted, with no customer id in it.

## HT-291 — Same check as HT-273
## HT-294 — The server for paid hubs does not answer

Status: Open. Private site plan, HUB-D26.

While the server for paid hubs of the pool service does not answer, the usage answer of the pool service says that it
is partial. The site then treats the answer as a failure. It is built and switched off. The server for paid hubs of the
pool service is built and switched off too, and it is not deployed. The tests make up the answers of the pool service;
no request reached a pool service with such a server.

1. In the settings of the project in Vercel, read how long a function of the site may run. Expected: more than 30
   seconds.
2. With the switch on and a test pool service whose paid server runs, take a test account with one paid hub. The
   account page shows its usage.
3. Stop the paid server. The account page says that the usage of the hub is not available now. The application shows
   an error, and never that the account has no hub or that a hub can be made.
4. With the same account in a failed payment, call the daily job. It sends no warning and deletes no hub.
5. With the paid server still stopped, take an account whose hub is on the free server. Its hub opens and wakes. Write
   down how long a wake takes.
6. With the paid server stopped, cancel the paid plan of an account with a paid hub. The page says that the hub could
   not be moved. Stripe shows no credit note and no refund, and the account is still on the paid plan.
7. Start the paid server. The account page shows the usage again, and the next daily job sends the warning.

## HT-273 — The delete of an account that pays for the hub of another person

Status: Open. Requirement: OFR-030 (private site plan, HUB-OF16, HUB-D27).

An account that pays for the hub of another person cannot be deleted while it pays. The site makes each such hub free
first. It is built and switched off with the delete of an account. The tests use a fake pool service. Nothing ran
against the real one, and no page of the site can make one account pay for another.

Use the setup of HT-268 with a pool service that lists those hubs. Make one test account pay for the
paid hub of a second one with the own request of the pool service for a change of plan, which only you can send.

1. Delete the paying account. The delete goes ahead. The hub of the second account is now on the free plan, opens, and
   has its data. The paying account is billed for it only until that moment.
2. Keep the account with the link of the email. The hub of the second account stays free.
3. Give the second account another hub in the test pool service, make the first pay for one again, and delete the
   first. The page says that the account was not deleted and to write to support. Its own hubs still run.
4. Write what the owner of the second hub saw at each step: whether anything told them of the change.

## Not built yet

The Tools section of the Device page and the Tools filter of the device list
([compute-plan.md](plans/compute-plan.md) Section 11.1, CUI-010 to CUI-019) are not built. Their
builder adds the entry.

### HT-223: hosted sign-in when the system browser does not open

State: Open.

The [hosted sign-in screen](../apps/client/src/routes/welcome/hosted/HostedSignIn.svelte) gives a
copyable link during device authorization. Synthetic tests cover a failed browser opener, copying
the link and retrying the opener. They do not cover the Bazzite browser launcher or a real account.

1. Launch the Linux AppImage on Bazzite and choose Sign in. Check whether the default browser opens.
2. In Anima.ing, choose Copy link and paste it into a browser. Check that the browser shows the same
   code as Anima.ing. Approve the sign-in with the disposable account.
3. Switch back to the running Anima.ing window. It finishes sign-in and opens Devices without
   clicking an Open button in the browser.

## Checks that other documents hold

These checks were open before this document. The document in the column "Steps", or the line above each table, holds the steps. This section holds the result of each check (PLN-014), so that one list shows all of them. The results in this version come from the text of those documents and of [handoff.md](plans/phase-3/handoff.md) (2026-11-12). No person or agent ran a check for this version.

- A task that waits for a check is not Done until the row of the check says Passed (PLN-009).
- The words for a result are the states of this document: Open, Passed, Failed, Deferred. Add "Blocked" with the reason when a check cannot start.
- R-169 (operator, 2026-11-18) defers eleven rows of this section and changes twelve rows for the hosted hub. A deferred row says "Deferred (R-169)" with the reason. A changed row stays Open; its steps for the hosted hub are in "The changed checks on the hosted hub" below.
- The operator types each real secret personally. An agent never types, reads or asks for a real secret.

| Group | Checks | Passed | Deferred | Blocks |
| --- | --- | --- | --- | --- |
| Phase 2 (O-1 to O-9) | 9 | 1 | 3 | The Phase 2 live criteria, and the Phase 3 acceptance run (work plan Section 4, tier 0) |
| Phase 3 (P-1 to P-17) | 17 | 0 | 8 | The Phase 3 acceptance run, WP-53 (tier 0). On a hosted hub the run is the nine checks that stay (R-745) |
| One-click (S1 to S8) | 26 | 0 | 0 | The task of each row |
| Command line and MCP | 6 | 0 | 0 | The register row of [cli-mcp-plan.md](plans/cli-mcp-plan.md) |
| A real release | 1 | 0 | 0 | OD-16 to OD-18 of the design specification |

### Phase 2

Steps: [phase-2-acceptance.md](archive/phase-2/phase-2-acceptance.md), "Operator steps". Blocks: the criterion in the column "Criterion" of that document.

| Check | What it proves | Needs | Criterion | Result |
| --- | --- | --- | --- | --- |
| O-1 | RDP: the certificate, the picture, resize, copy and paste, Ctrl+Alt+Delete | A machine with RDP. R-076: no Windows; the operator tests on a second Mac. A Headscale grant on tcp:3389 | 1 | Deferred (R-169, 2026-11-18). A hosted hub has no RDP session yet (HM-T14); S2-RDP is the RDP check of the path that stays. Before: Open, it waited for the second Mac (handoff, 2026-11-12) |
| O-2 | RDP: a changed certificate stops the session; the Warning badge | The machine of O-1 | 2 | Deferred (R-169, 2026-11-18). As O-1. Before: Open, it waited for the second Mac (handoff, 2026-11-12) |
| O-3 | VNC to a Mac and to a Linux desktop | A Mac with Screen Sharing on. A Linux desktop with a VNC server | 3 | Passed on the Mac and on `pop-os` (handoff, 2026-11-12; the Linux run was 2026-11-07, with input off in wayvnc) |
| O-4 | SFTP: list, upload, download, the refusals, the audit entries | A real OpenSSH server with an accepted host key | 6 | Open. Steps for the hosted hub: below (R-169) |
| O-5 | Wake-on-LAN through the site relay | A device that sleeps on a LAN. A relay device at that site with `wakeonlan` | 8 | Deferred (R-169, 2026-11-18). Wake-on-LAN is not possible for a computer of the link (HT-031). A relay that the hub reaches through the link is not verified. Before: Open |
| O-6 | The web view on macOS: fingerprint, a changed certificate, the Down page | A device web interface with an untrusted certificate | 9 | Open |
| O-7 | OD-7 on Linux: the trust hook spike. Also the frame time of the Devices page | A Linux desktop | 9 | Open |
| O-8 | SSH metrics: a new point each 30 s, the bars on the card | One Linux device and one macOS device with SSH | 11 | Open. Steps for the hosted hub: below (R-169) |
| O-9 | Docker, SNMP, Tailscale ping and systemd checks | An SSH device with Docker and systemd. An SNMP v3 agent. The LocalAPI proxy on the VPS | 15 | Open. Steps for the hosted hub: below (R-169). SNMP and the Tailscale ping stay for the self-host path |

### Phase 3

Steps: [phase-3-acceptance.md](plans/phase-3/phase-3-acceptance.md), "Operator steps". Run order: P-1 to P-15, P-17, then P-16. Blocks: the acceptance run of Phase 3 (WP-53). The handoff of 2026-11-12 names what must come first: O-4 to O-9, the wording of the design specification Section 5.7.3, the Headscale daemon policy (R-105), the R2 set-up and the daemon binaries. R-169 defers eight of these checks (P-1 to P-6, P-14, P-16). What the acceptance run is on a hosted hub is an open decision of the operator: OD-W25 in [decisions.md](plan/decisions.md).

| Check | What it proves | Needs | Result |
| --- | --- | --- | --- |
| P-1 | The deployed image and the compose file are the accepted ones | A shell on the VPS | Deferred (R-169, 2026-11-18). The hub on the VPS runs `408bbbab` and is not deployed again. Before: Open |
| P-2 | The T4 probe, with no key | A VPN machine with `bun` | Deferred (R-169, 2026-11-18). The probe runs against the hub on the VPS, from the VPN. Before: Open |
| P-3 | Browsers and sign-in on macOS; the cookie attributes | A Mac on the VPN with Safari and Chrome | Deferred (R-169, 2026-11-18). A browser on the VPN. If a hosted hub serves the web client to a browser is not verified. Before: Open |
| P-4 | A browser on Linux, and the desktop application | A Linux machine with Firefox or Chromium | Deferred (R-169, 2026-11-18). As P-3. The Linux application has its own checks (HT-020, HT-021, S6-3). Before: Open |
| P-5 | The web client: the device list and the detail view | A signed-in browser (P-3) | Deferred (R-169, 2026-11-18). As P-3. Before: Open |
| P-6 | SSH and VNC sessions in the web client | A device with SSH. A device with VNC | Deferred (R-169, 2026-11-18). As P-3. Before: Open |
| P-7 | The notification channels are entered | A signed-in client. The operator types each secret | Open. Steps for the hosted hub: below (R-169) |
| P-8 | Channels are selected on a check | A signed-in client | Open. Steps for the hosted hub: below (R-169) |
| P-9 | "Send test" on each channel | The receiving application of each channel | Open. Steps for the hosted hub: below (R-169) |
| P-10 | A Down and Up cycle sends the messages | The check of P-8, and a way to stop its service | Open. Steps for the hosted hub: below (R-169) |
| P-11 | Maintenance sends no message | The check of P-8 | Open. Steps for the hosted hub: below (R-169) |
| P-12 | A live RDAP check | A signed-in client | Open. Steps for the hosted hub: below (R-169) |
| P-13 | GPU metrics on the Apple silicon Mac | The Mac with the push daemon in operation | Open. Steps for the hosted hub: below (R-169) |
| P-14 | Optional: a real Prometheus scrape | A Prometheus server on the VPN. A Headscale grant (ask first) | Deferred (R-169, 2026-11-18). A Prometheus server on the VPN and a Headscale grant. Before: Open |
| P-15 | Optional: the API key checks in Settings | A signed-in client | Open. Steps for the hosted hub: below (R-169) |
| P-17 | The desktop application: the update banner | A build with an older version installed, and a newer release | Open. The same act as REL-1 and as steps 6 and 7 of HT-036 (R-169): the current stable version is installed, and the next promotion of `staging` into `main` publishes a newer one. One run gives the result of the three |
| P-16 | Last: the T3 log scan of the live hub log | A shell on the VPS, after all other steps | Deferred (R-169, 2026-11-18). The log of the hub on the VPS. Before: Open |

### One-click

Each row gives the document that has the steps and the task that the check blocks.

| Check | What it proves | Needs | Steps and task | Result |
| --- | --- | --- | --- | --- |
| S1-T14 | The link between two machines: the direct rate, the first-connection time, relayed Screen Sharing, the firewall prompt. It sets the keepalive numbers (LNK-009) | A second Mac | [s1-link-tasks.md](plans/one-click/s1-link-tasks.md), T14 | Open |
| S2-T9 | The native VNC gateway against macOS Screen Sharing and TigerVNC, with the figures | This Mac; the operator types the password | [s2-vnc-tasks.md](plans/one-click/s2-vnc-tasks.md), T9 | Open |
| S2-RDP | The native RDP gateway against a GNOME Remote Desktop host | The operator's GNOME Remote Desktop host | [s2-rdp-tasks.md](plans/one-click/s2-rdp-tasks.md), Section 6 | Open |
| S3-T10 | The database tree recipe on the Linux builder | The `x86_64` Linux build computer | [s3-database-tasks.md](plans/one-click/s3-database-tasks.md), Section 7.2 | Open |
| S3-T12 | Signature and notary check of the database tree | The Developer ID of the operator. A second Mac or a new user account | [s3-database-tasks.md](plans/one-click/s3-database-tasks.md), Section 7.2 | Open |
| S3-T13 | No data loss after a power cut | A Mac that can lose power | [s3-database-tasks.md](plans/one-click/s3-database-tasks.md), Section 7.2 | Open |
| S3-T14 | The database on a real Linux desktop | A Linux desktop with PostgreSQL 17 | [s3-database-tasks.md](plans/one-click/s3-database-tasks.md), Section 7.2 | Open |
| S4-T10 | The systemd user unit on Linux. The Local Network prompt on a Mac | A Linux desktop. A Mac with a LAN device | [s4-local-hub-tasks.md](plans/one-click/s4-local-hub-tasks.md), Section 7.2 | Open |
| S6-1 | The first run in the desktop window: create a hub, TOTP, the key copy, an invite | This Mac and a phone | [s6-first-run-tasks.md](plans/one-click/s6-first-run-tasks.md), Section 6.3, check 1 | Open |
| S6-2 | Join from a second Mac, then revoke | A second Mac | Section 6.3, check 2 | Open |
| S6-3 | The first run on Linux with the systemd user unit; finding F-10 | A Linux desktop | Section 6.3, check 3 | Open |
| S6-4 | No port mapping on a real router; no TCP port answers from outside | The router of the hub computer, and a machine outside the network | Section 6.3, check 4 | Open |
| S6-5 | A relayed path shows `RELAYED` | A network where UDP is blocked | Section 6.3, check 5 | Open |
| S8-1 to S8-8 | Stay awake on macOS: the tray, keep awake, the set-up, the lid, quit and failure, the battery floor, remove, eight hours (8 checks) | A Mac laptop. A second computer for the `ping` of check 4 | [s8-stay-awake-tasks.md](plans/one-click/s8-stay-awake-tasks.md), Section 6, checks 1 to 8 | Open |
| S8-9 to S8-13 | Stay awake on Linux: the tray, keep awake, the lid on GNOME, quit, the battery (5 checks) | A Linux laptop | Section 6, checks 9 to 13 | Open |

### Command line and MCP

Steps and comments: [GH-60](work-items/device-manager/GH-60.md). A suite on loopback covers the other items of that list (its comment of 2026-11-13). Blocks: the register row of [cli-mcp-plan.md](plans/cli-mcp-plan.md).

| Check | What it proves | Needs | Result |
| --- | --- | --- | --- |
| CLI-1 | `anima mcp` with a real MCP client: the tool list, one read, one change, and the approval request for a tool in state "ask" (MCP-013) | Claude Code and a hub | Open. A first change through the deployed hub was sent on 2026-11-16 (`anima issue comment`); the approval request is not checked |
| CLI-2 | The MCP section in Settings in the real desktop application | The desktop application | Open |
| CLI-3 | Linux: the crate compiles; the Secret Service token store and its file fallback | A Linux desktop | Open |
| CLI-4 | macOS: the Keychain item and its access control | This Mac | Open |
| CLI-5 | TLS against a hub with a bad certificate | A hub with a bad certificate | Open |
| CLI-6 | The list of GH-60 against the production hub: sign-in, `anima ssh`, `anima files`, a confirmation prompt | The production hub | Open. Steps for the hosted hub: below (R-169). The read commands for GitHub were checked on 2026-11-16, against the hub on the VPS |

### The changed checks on the hosted hub

R-169 changed these twelve checks, because the document that holds their steps names the hub on the VPS, the VPN or a browser. Do each check as its document says, with the differences in this table. The terms are those of "What a check on the hosted hub needs" in the section "Open". Each row stays Open.

| Check | Do it on | What is different from the steps of its document |
| --- | --- | --- |
| O-4 | A computer on the link of the hosted hub, after HT-031 (port 22 on, SSH added, the host key accepted) | Do steps 1 to 5 in the application on the hosted hub. Step 5 of HT-031 opens the files; this check adds the upload, the download, the two refusals and the audit entries. Turn port 22 off again after the check. |
| O-8 | This Mac on the link, after HT-031. Then a Linux computer on the link | Set the metrics source of the device to SSH. Watch the Overview for 2 minutes: a new point each 30 s, and the bars on the card. The Linux part needs the Linux application, which joins the computer to the link: it waits for the Linux release. Write the two results apart. |
| O-9 | A computer on the link with Docker, and a Linux computer on the link with systemd, after HT-031 | Add one Docker check and one systemd check. Each must reach Up, or Down with the fixed message. Do not add an SNMP check or a Tailscale ping check: the link carries TCP only (HT-031), and the LocalAPI proxy is on the VPS. Those two types stay for the self-host path and are not checked on the hosted hub. |
| P-7 | The application on the hosted hub | "Any signed-in client" is the application; there is no browser. Steps 1 to 3 as written. The operator types each secret. |
| P-8 | The application on the hosted hub | As written. The service that the check watches must be one that the hosted hub reaches: a public address, or a port of a computer on the link that is on (HT-031). |
| P-9 | The application on the hosted hub | As written. |
| P-10 | The application on the hosted hub, with the check of P-8 | As written. A free hub that sleeps sends nothing while it sleeps (HMD-028): write down if the hub slept in the time of the check. |
| P-11 | The application on the hosted hub, with the check of P-8 | As written. The same note as P-10. |
| P-12 | The application on the hosted hub | As written. |
| P-13 | This Mac, with a daemon on the hosted hub (HM-D16, not verified) and SSH through the link (HT-031) | "The push agent" is `anima-daemon` (R-126). Steps 1 to 3 as written, in the application on the hosted hub. |
| P-15 | The application on the hosted hub | As written. For "use it once more" give the revoked key to the command line in `ANIMA_TOKEN`; the address of the hub for the command line is not verified. |
| CLI-6 | The hosted hub, which is now the production hub | The first line of GH-60 (`anima auth login` with a password and an authenticator code) cannot run on a hosted hub: it waits for OD-25. For `anima ssh` and `anima files`, use a computer on the link after HT-031. For these two and for the confirmation prompt (`device delete`), try a key for the command line; if the hub refuses the key, they wait for OD-25. If a key can do them is not verified. |

### Machines that the checks need

One visit to a machine can close many rows.

| Machine or access | Checks |
| --- | --- |
| A second Mac | S1-T14, S3-T12, S6-2 |
| A Linux desktop or laptop | O-7, O-8 (the Linux part), O-9 (systemd), S3-T14, S4-T10, S6-3, S8-9 to S8-13, CLI-3 |
| The `x86_64` Linux build computer | S3-T10 |
| This Mac only | S2-T9, S6-1, S8-1 to S8-8, CLI-2, CLI-4 |
| This Mac with the application on the hosted hub | O-4, O-8, O-9 (Docker), P-7 to P-13, P-15, CLI-6 |
| Special set-up | S3-T13 (a Mac that can lose power), S6-4 (the router), S6-5 (no UDP) |
| Not now: Deferred (R-169) | O-1, O-2, O-5, P-1 to P-6, P-14, P-16; the SNMP and Tailscale ping parts of O-9 stay for the self-host path |

### A real release

| Check | What it proves | Steps | Result |
| --- | --- | --- | --- |
| REL-1 | A real release confirms the signature, the notarization and the AppImage launcher (OD-16 to OD-18) | [design-spec.md](spec/design-spec.md), Section 11 | Open. For macOS 0.2.0 and 0.2.1, the signature and the notarization are checked ([releases.md](procedures/releases.md), "Release record"). Not recorded here: the update of an installed application, and the AppImage launcher on Linux |

## HT-258 — AnimaOS Hosting container actions

**State.** Open for the Anima client journey and hardware measurements.
See the VM results under **Resource pressure check** below.

A disposable VM on `cc4e4c297` enrolled through the packaged private link.
A missing fingerprint held the restart at attempt zero. After restoring
the socket, Docker recorded one restart. The Hub accepted the same
terminal report when the daemon restarted after an HTTP 503. A protected
container remained available. A different authenticated Hub key was
refused and the new request stayed queued at attempt zero. The guest
shut down cleanly and preserved the unselected disk.
[Private-link Hosting results](research/spare-computer-os/redesign-implementation.md#hosting-pairing-on-the-installed-private-link).

**Steps.** With a disposable installed AnimaOS VM, turn on Manage applications for the enrolled daemon. Open the device's Containers panel in Anima. Start, restart and stop a disposable container permitted by local policy. Confirm that the dialog identifies the device and container, shows the queued state first, and shows the result before the list refreshes. Turn off Manage applications and refresh after the last advertisement becomes stale. The action control should disappear. Repeat with a protected container and confirm the device refuses the action.

**Expected.** The permitted requests affect only the selected container. The protected container stays in its original state. A queued action never appears as a successful action before the daemon reports its result.

**Recovery check.** In the disposable VM, record Docker events for a single container and queue one Restart through the hub. Use a test relay to pause the attempt's terminal report after forwarding the running report. Once Docker records the restart, stop the daemon, discard the paused request, and restart the daemon with its existing state directory. Observe the same action ID in Hosting and check the Docker event log.

**Expected recovery.** Docker records one restart. The hub keeps the same attempt and shows its terminal result. If the daemon could not save the result before it stopped, Hosting tells the operator to inspect the container before retrying.

**Maintenance check.** On the same disposable device, hold a managed restart at Docker dispatch and request OS maintenance. The power request is refused while Docker may still act. Reverse the order and hold the power lease after its inventory check. A new start or Compose apply is refused, and a permitted stop still works. Interrupt the Docker command and verify that new starts and maintenance stay closed until the local administrator reviews the outcome and releases the matching dispatch receipt.

**Application terminal check.** Deploy a disposable managed Compose service with
`/bin/sh` and `stty`. In Workloads, review the exact service and non-root account,
authenticate again, and open the shell. Check identity, copy/paste, resizing and
the application header. Close the window and repeat using Ctrl+Alt+L while the
shell has focus. Confirm the selected exec process exits, the application's main
process keeps running and unrelated containers stay available. Repeat with a
disposable interrupted relay. Try a protected container and a container replaced
between review and confirmation. The launcher should refuse both. Exercise the
host Powerline shell separately and confirm managed coding remains in Code.
Check the account, node, working directory and explicit exit code after a
successful and failing command. Compare the prompt in an external terminal
without Nerd Fonts. With a disposable account configuration, check that
the embedded terminal uses the configured login shell and personal prompt.

In the disposable terminal fixture, hold the old xterm open during close
and request a reopen. The terminal should stay hidden until the prior
process exits, then show a fresh shell. Repeat and lock the console while
the reopen is waiting. The terminal should remain closed after cleanup.

The fresh-install harness enables Hosting and exercises the packaged terminal
with a digest-pinned HTTP service. It checks the declared non-root account,
shell exit, the unchanged service PID and a successful HTTP response afterward.

**Workloads view check.** Use a disposable Compose project with two services
and a standalone Docker container. Stop one project service and refresh the
local console. Verify that both services appear in one project with the
observed running count, and that the standalone container has its own row.
Compare the application ID on a project deployed by Hosting with the ID in
the Anima app. A Compose project started outside Hosting should appear as
an observed project. During an interrupted apply, the container rows should
remain visible while the application record is unavailable.
In the disposable project, compare an instance from an older image that
still has the same Compose project, service and file labels. Workloads
should keep the instance visible and withhold its managed Terminal
action. The current pinned instance should still match the application.
At a narrow display size, use the keyboard and touch to select a view and
open the exact container's logs. Filter by state and Docker ownership.
Set a different line count and refresh the same container's logs. Search
both streams and close the panel. Focus should return to that container.
Lock while a log read is pending and verify that the reply never appears
over the locked console or after unlocking.
Confirm the project running count and management description still refer
to all observed members. Cause a running service's disposable health check
to fail. Refresh Workloads, check the project's unhealthy count, and
select **Health → Unhealthy**. Open Logs or Details for the affected
container. Restore the health check, then refresh. The unhealthy warning
should clear and the selected filter should keep its value.
Open **Details** on a test container with a health check, an attached
network and a read-only volume. Compare the panel to Docker inspection.
Confirm the displayed mount uses the container destination, and that the
terminal action appears only on running containers with a verified record.
Compare the resource sample to Docker stats and the configured limits to
Docker inspect. Stop the test container and reopen Details. The limits
should stay visible and the current sample should show as unavailable.
Run a disposable managed workspace and build and refresh Workloads.
Match the memory and task counts to each runtime's agent cgroup and
compare the cumulative CPU time to its `cpu.stat`. Add data to the
workspace, then compare its displayed storage use to the Btrfs referenced
bytes for its exact home subvolume. Stop the workloads and refresh. The
runtime counters should clear while the workspace's storage measurement
and recorded limits remain visible. Before releasing the disposable build, open its
Logs in Workloads and Activity. Confirm the full attempt ID, last retained
stage and both streams match the local build owner. Release the build and
refresh the open panel. The former snapshot should clear.

**Operator drain check.** Keep a disposable hosted app, a managed workspace and a build active. Open Restart and review the workload counts, then select Pause new work. Close the review, lock and unlock the console, and revisit Maintenance under Diagnostics & recovery. Confirm the drain is still active, existing reservations are retained, the app is still available, and new workspace/build placements are held. Finish or stop work through its owner. Refresh with one active container or reservation, then with all blockers clear. Confirmation should become available only after the checks clear. Run a new workload after resuming the exact drain. Repeat for update activation with a disposable staged generation. Verify a workload that arrives between review and confirmation holds final dispatch. Pause new work after a source supervisor accepts a build and before the worker takes its build reservation. Confirm the accepted build can reach its worker under normal headroom, another source build stays queued, and the review shows the accepted pipeline during the reservation handoff. Verify the terminal cleanup clears that blocker.

Hold the accepted source job before creating its checkout workspace. With
pressure held or its sample missing, confirm the workspace home remains
absent. Restore a fresh, clear sample and check that the same job reaches
checkout. Repeat after Docker creates the checkout container and before it
starts. Confirm lease renewal still succeeds, the reservation stays held
and clearing pressure starts the same container ID once. In a separate run,
cancel during this hold and verify reconciliation removes the unstarted
container and releases the reservation.

Hold the accepted source job just before context capture. With clear hosting
pressure and an active drain, release it and confirm it captures and reaches
the worker. A separate standalone capture must be refused before creating a
context. Repeat during a hosting pressure hold and confirm the accepted
pipeline keeps its checkout, releases the workspace runtime reservation and
waits before creating the context. Clear pressure and check that the same
job and context resume. Repeat with cancellation or an expired lease, then
confirm the context remains absent after pressure clears.

Repeat after capture while a hosting pressure hold still prevents the
build receipt from being created. Confirm the supervisor renews the same
lease past its original deadline and keeps the captured source. Clear
pressure and check that the same job reaches one build worker. In a separate
run, cancel during the hold and confirm that clearing pressure leaves the
build receipt absent.

Repeat with the source build receipt, scratch volume and reservation already
present. Confirm the build stays in preparation while pressure is held,
the reservation and source pin remain, and lease renewal still succeeds.
Clear pressure and check one worker start for the same build ID. In a
separate run, cancel while held, clear pressure and check that the worker
never starts and reconciliation releases the reservation.

**Resource pressure check.** Confirm the hosted container runs under `anima.slice/anima-hosting.slice`, with a matching nonzero `memory.low` on both slices. Record the agent slice's `memory.high` before the test. Keep a test application serving requests while a bounded workspace and build contend for memory on the disposable VM. Observe the hosting slice's `memory.pressure`, the `anima-hosting-pressure.service` journal, application latency and SSH responsiveness.

**Expected under pressure.** When the hosting slice's `some avg10` reaches 2%, the agent slice's `memory.high` drops to half its previous value rounded down to a page. A new reservation waits or goes to a different eligible node. In a separate attempt, hold a workspace or build just before runtime dispatch, after it has reserved capacity. Induce hosting pressure before releasing it. While pressure holds, the controller defers `docker start` and `systemd-run`. Confirm the reservation stays accounted for until the owner dispatches or reconciles the attempt. In Code, verify the workspace owner stays connected, preparation and start are held, and stop, reconciliation and deletion stay available for eligible workspaces. A queued workspace request stays pinned to its original node and becomes eligible when its requested capacity returns. Active work keeps its reservation and hosting stays in place. Restart only the pressure controller during contention and confirm its saved soft limit and admission hold survive. Remove the test load and observe the 30-second recovery below 0.5%, the restored agent limit and renewed admission. Finish or cancel the build and verify the reservation remains until its cgroup is empty or gone. Record hosted request failures, latency and any workload restarts.


**Pressure observation outage.** With little pressure and a hosted app plus a
disposable workspace running, stop only the pressure controller. After 15
seconds from its last successful sample, confirm the node stops offering new
capacity and a final launch recheck refuses work. Overview and Workloads
should show that they are waiting for a fresh hosting pressure check. The
app, active workspace and cleanup operations should stay available.
Restart the controller and confirm a fresh clear sample restores capacity
and the local policy view clears. Repeat with an active pressure
hold and confirm its normal recovery interval still applies.

The frozen fresh-install fixture covers the controller outage with an
offline hosted HTTP container and two managed workspaces. It checks the
zero-capacity offer and workspace preparation refusal, then confirms one
workspace can be removed while the other still serves its preview and
answers the runner protocol. Starting the controller must restore a
capacity offer and admit a new preparation.

A later installed VM run on preview `20261201030023` covered cgroup memory
pressure, recovery, hosted HTTP, and private SSH commands during the hold. The local `92c9134d514` package passed source-build recovery and
cancellation while hosting stayed available. Its fixture-signed installed
system repeated recovery and verified an OCI export after one dispatch.
The enrolled Hub and Code steps and latency on representative hardware
remain open. See the [qualification record](research/spare-computer-os/redesign-implementation.md#x86-64-preview-and-source-snapshot-qualification).



## HT-369 — Deploy Compose from AnimaOS Hosting

**State.** Open for the Anima client journey.
The [x86-64 preview qualification](research/spare-computer-os/redesign-implementation.md#x86-64-preview-and-source-snapshot-qualification)
exercised the installed applications service through Podman cutover and
the application terminal. A separate [installed startup recovery check](research/spare-computer-os/redesign-implementation.md#hosting-startup-recovery-2026-11-26)
verified that Hosting reopened its control socket after a startup timeout
while Docker kept serving the existing app. The installed `68c0ab343`
guest deployed and updated the same application through an enrolled
private-link Hub. Both applies completed healthy. The update reused
the pinned digest with the loopback registry stopped and pulls disabled.
An unrelated container kept serving throughout.
[Installed Compose results](research/spare-computer-os/redesign-implementation.md#hosting-pairing-on-the-installed-private-link).

The corrected installed `e76ef39ba` node completed attempt 1 and the
Hub retained its verified OCI archive. The authenticated private
registry and Hosting fixture deployed that exact manifest digest, and
the service answered HTTP while an unrelated container kept its
process. The separate installed `a2ac46c9d` check verified that
persisted private registry trust and pull credentials survived a cold
boot. Docker pulled a different digest and served HTTP with the
credential disk absent.
[Installed source and registry results](research/spare-computer-os/redesign-implementation.md#source-archive-ownership-at-the-broker-boundary).
The installed memory-limit fixture also recovered the original Projects
job, recorded `oom-kill` at 512 MiB, released the reservation, and
returned `limit_memory` with no retained image. The Projects component
test verifies the failure text. The enrolled client journey remains
open. [Memory failure results](research/spare-computer-os/redesign-implementation.md#installed-projects-build-memory-failure).

**Steps.** In a fresh disposable enrolled AnimaOS VM, check that the node has
yet to advertise managed Hosting. From the local administration terminal run
`sudo anima-enable-hosting --enable` and verify the service and daemon
advertisement. Repeating the command should preserve the initial settings.
The offline ISO fixture forces a service start failure on a fresh node.
After removing the fault, it checks that repeating enable leaves the
service inactive. The printed `sudo systemctl start anima-applications.service`
command should bring the service up with the original settings and create
its control socket. In Workloads, verify that a fresh node shows the setup
command, the forced failure shows the recovery command, and a successful
restart shows the local applications service running. Check deployment
availability separately in Anima.
Open Hosting > Applications > Deploy Compose and choose the VM. Queue a
portable test Compose file with a permitted image pinned by digest and an
optional synthetic environment file. Observe the apply through completion.
Reopen the result with its apply ID. Expand the managed project in the
inventory, copy its application ID and submit an update with that ID. Turn
off Pull images again. Watch an unrelated container throughout both applies.

**Expected.** The apply shows its progress and reports service health. The Docker inventory refreshes on completion. The update uses the recorded image digest for the same application. The unrelated container stays running. The operator can read status without the submitted files.

**Private image.** Use an installed AnimaOS builder enrolled through the
private link. Allow the public repository in the node's work policy.
Open the connected repository in Projects > Overview. Queue a commit
from Source builds and interrupt the response after the Hub accepts the
request. Reopen the project and select **Recover build request**. The
original job ID appears, with one build in the queue. Wait for **Image
ready** and inspect that job's retained image. Confirm the enrolled
builder holds the same attempt throughout artifact delivery. Use a
disposable private registry to publish with the exact receipt and digest,
and repeat the publication with the same confirmation. Give the Hub
its write credential and CA bundle. On the VM, install the registry CA
under `/persist/anima-applications/registry-certificates` and configure
the separate pull credential. Submit the returned digest reference
through Hosting. Both publication requests return the same reference.
Docker pulls that exact digest and the current application records it
after the apply. Reboot the VM and pull from the same registry with a
fresh image reference to verify the persisted trust configuration.

**Build memory limit.** Submit a synthetic build whose allocation exceeds
its cgroup limit in the disposable VM. Confirm the build unit reports
`oom-kill`, the node reclaims the reservation after cleanup, and the failed
attempt carries `limit_memory` without an image receipt. Projects > Source
builds should explain that the build ran out of memory.

## HT-371 — Migrate Podman data to Docker Hosting

**State.** The disposable VM scenarios passed for startup inventory, rootful mixed mounts and rootless Quadlet cutover. The complete generation from `133c9589a` passed Startup candidates on the installed console. A separate [signed delivery and rollback rehearsal](research/spare-computer-os/redesign-implementation.md#signed-delivery-of-the-complete-quadlet-inventory-generation) used that exact generation, a disposable signing key and both migrated workloads. The installed updater held both transitions until Hosting stopped the workloads. Both applications resumed with their data and Docker authority intact after each boot.

The later `68c0ab343` Hosting and Compose generation also passed the
signed upgrade and rollback rehearsal with both migrated workloads.
[Signed private-link Hosting generation results](research/spare-computer-os/redesign-implementation.md#signed-upgrade-and-rollback-for-the-private-link-hosting-generation).

The frozen fresh-install VM includes a rootful named-volume smoke on the
same guest. It requires a hold before authorization and when the source
is restarted after authorization. It then checks a healthy installed
Hosting apply, a persistent write and Docker confirmation. Reboot must
preserve the Docker write while Podman stays stopped and its source volume
and independent backup keep the original value. The smoke is a subset of
the rootless, Quadlet and previous-generation scenarios below.

A separate installed rootless fixture captured an auto-remove Quadlet and
refused a runtime mask and a simulated version 1 boot entry. After a cold
boot, the same captured import passed the persistent mask check. Docker
authority, the new write and the original backup survived a second reboot
of the same preview. A follow-up reproduced the same-boot refusal
with a persistently masked launcher whose state was still `failed`.
Clearing the failed state after checking the stopped source let
authorization succeed without rebooting. A separate VM unmasked the
launcher during an actual Docker pull and confirmed the existing
deployment and authority receipt stayed intact. The signed upgrade and
rollback fixture kept the same Docker container, authority record and
migrated write. Podman stayed masked and the source volume and backup kept
the original data. The updater refused simulated version 1 entries and
held both transitions while the Docker workload was running.
[Installed Quadlet results](research/spare-computer-os/redesign-implementation.md#installed-rootless-quadlet-cutover-across-reboots),
[image-pull results](research/spare-computer-os/redesign-implementation.md#rootless-launcher-change-during-an-installed-image-pull)
and [signed upgrade and rollback results](research/spare-computer-os/redesign-implementation.md#signed-upgrade-and-rollback-with-confirmed-docker-authority).

The patched inventory returned the real rootless Quadlet and the rootful
unit found by its container label. Stopping the user manager made both
startup observations unavailable. The mixed-mount overlay held a source
revived during the image pull, then deployed the independently staged
named volume and read-only configuration. A cold boot kept the rootful
system mask and the same Docker container, saved write, loopback HTTP
response and confirmation. The source volume, configuration and backup
retained their original contents.
[Installed inventory results](research/spare-computer-os/redesign-implementation.md#quadlet-startup-inventory-against-installed-podman)
and [mixed-mount results](research/spare-computer-os/redesign-implementation.md#rootful-mixed-mount-migration-and-cold-boot).
The complete generation reported both launcher types through the packaged
backend, rendered the rootless Quadlet definition in Workloads, and
retained the Docker authority and write. [Complete-generation results](research/spare-computer-os/redesign-implementation.md#complete-generation-with-the-quadlet-inventory-fix)

**Steps.** In disposable AnimaOS guests, exercise a stateful Podman workload under the root and an ordinary local account. Open the startup candidates report in the corresponding account. Match a Quadlet definition and a labeled or conventionally named systemd unit against the actual startup configuration. Verify that an unavailable user manager appears as unavailable. Record external automation, volume and bind ownership, port mapping and permitted image. Quiesce the workload, take an application-consistent recovery backup, and stage an independent copy with the destination ownership. Import the copy with the new application UUID. Replay the import after an interrupted response. Prepare a Compose candidate from the original project and an explicit bind map. Include a named volume, a read-only bind with an interpolated source, a fixed loopback port with an interpolated host port, a restart policy, an environment placeholder and an internal network alias. Confirm the prepared manifest keeps those settings, maps both mounts to the imported copy, and keeps the placeholder unresolved. Try a missing bind mapping and a network with static IPAM and confirm both are refused. Check that Hosting holds the apply before authorization. Disable the source's external starters and engine restart. For a retained source with a systemd unit label, try authorization with the unit disabled and then with a runtime-only mask. Both should be refused. Authorize with an inactive, persistently masked unit. Unmask the launcher during a disposable attempt after the candidate starts pulling, and verify the final check prevents Compose execution. Restore the mask and repeat with a test source container revived independently. The same final check should hold the attempt. With the source stopped again, deploy the managed Docker candidate, read back a new persistent write, and run `confirm-cutover` with the exact final-form hash. Repeat the same confirmation and try a different hash.

**Auto-remove Quadlet.** In the disposable fixture, record the staged manifest with `capture-source` before stopping a source configured to remove its container. Keep the original Quadlet and a consistent backup. Mask the launcher persistently, stop the source, and import the staged copy. Verify capture replay while still staged. Authorize while all Anima-managed entries support the captured record. Repeat with a version 1-only boot entry and verify authorization is refused. With a compatible menu restored, try a replacement with the captured name and confirm cutover holds. Remove the disposable replacement, finish the Docker write check, and verify the updater refuses a staged or rollback entry which supports only version 1 after the captured authorization is retained.

**Expected.** Confirmation records Docker authority, the installed generation, bind location, verified digest and validation results. Exact replay returns the same receipt. A different hash is refused. The Docker application is healthy with its initial state and the new write. Verify that activation and rollback refuse incompatible Anima-managed boot entries without changing the boot selection. Reboot into a compatible previous OS generation and verify that Podman remains stopped. The retained Podman backup still has the pre-cutover data, and a failed apply preserves the independent backup and the pre-cutover recovery path.
### HT-204 — RDP and VNC on the same Mac

State: Open. Requirements MRDP-001 to MRDP-005, R-451.

1. Install the signed desktop build on an Apple Silicon Mac enrolled with Anima Link. Keep VNC enabled. Before enabling RDP, the hub cannot reach port 3389 on this device.
2. Enable Remote Desktop in Anima on the Mac. Deny one macOS permission on the first attempt. Anima names the missing permission and keeps the Link route closed.
3. Grant Screen Recording and Accessibility, reopen Anima if macOS asks, and enable RDP again. Copy the dedicated RDP password. Test the RDP connection and compare the shown SHA-256 fingerprint before accepting the certificate.
4. From another client, connect to the device using RDP with the dedicated password. The active desktop is visible, keyboard and pointer input work and macOS shows that the display is captured.
5. Close the Anima window on the Mac. The RDP session continues. Disconnect and open a VNC session to the same device entry. The Mac's VNC settings still work.
6. Start an RDP session again. Choose Stop Remote Desktop in the Anima menu bar. The RDP session ends, the hub cannot reach the RDP port and VNC still works.
7. Retry with another application listening on port 3389. Anima reports that its host cannot start and Link never routes RDP to the other application. Use a Developer ID-signed desktop bundle. An ad hoc build cannot open the Link route.

## HT-262 — Remove a managed Compose application

**State.** Open.

**What was built.** Task H6 of [hosted-applications-plan.md](plans/hosted-applications-plan.md), branch
`hosted/h6-remove`: the work type `application_remove` (K10 Section 6.4.8) goes from the hub queue
(`queueApplicationRemove`, an operator login only) to the daemon and the applications program. The program
removes the containers and networks of the project of the application, and the volumes and the images when the
removal names them. It reports the count of each (K10 Section 7). The hub forgets the machine of the
application when the removal is done. The command is `anima containers remove <application> [--volumes] [--images]`;
`anima containers remove-status <id>` and the MCP tool `anima_application_remove_status` read the result.

**What the tests did not cover.** The tests check the plan of the removal, the counts, the report and the
queue with given facts. No test started Docker or Compose on a real machine, and no test reached a daemon.

**Steps.**

1. Deploy a disposable test application with a named volume on the VM, as in HT-369. Note its application ID.
2. Run `anima containers remove <application ID>`. Note the removal ID. Run
   `anima containers remove-status <removal ID>` until the state is final.
3. On the VM, run `docker ps -a`, `docker network ls` and `docker volume ls`.
4. Deploy the application again, and write a file into its volume. Make sure that the device setting
   "The hub may delete volumes" is off. Run `anima containers remove <application ID> --volumes`.
5. Turn that setting on. Run `anima containers remove <application ID> --volumes --images` again.
6. Run `anima containers remove <application ID>` a third time.
7. Run `anima containers remove <application ID>` with an API key in place of the login.

**Expected.**

1. The apply is healthy.
2. The state becomes `done`. The result shows the containers and the networks that were removed, and no
   line for volumes or images.
3. No container or network of the application stays. Its volume stays. Unrelated containers keep running.
4. The removal is refused with the reason `not_at_machine`, and the command tells you what to do. The volume and the file stay.
5. The state becomes `done`. The volume, the bind folders and the pulled image of the application are gone.
   An image that a different container uses stays.
6. The hub refuses it: Anima did not install this application (it no longer has a machine).
7. The hub refuses the API key.
## HT-233 — A relay of two nodes on two servers

Status: Open. Requirement: HMD-077, HMD-078.

The link takes a list of relay nodes, and the tests show that a device reaches the hub through the
second node when the first is stopped. The tests run on loopback with two nodes that are not meshed.
No test ran two `derper` servers with public names, certificates from Let's Encrypt or the mesh.

1. Set up two relay servers as [link.md](procedures/setup/link.md), Section 9.5, says. Each node
   logs `DERP mesh key configured`, and no new `mesh connect:` line appears.
2. Start a new hub link with `-relay <RELAY_A>,<RELAY_B>` and join one device on another network.
   The device reaches the service of the hub.
3. Stop `derper` on the first server. Within 2 minutes the device reaches the service again, with
   no change on the hub or the device.
4. Start it again and stop `derper` on the second server. The device still reaches the service.

## HT-234 — A hub that moves to a new relay by itself

Status: Open. Requirement: HMD-079, HMD-080, HMD-081.

The tests move a hub between two test relays on one computer, with one device. No test moved a hub
between relays with public names, with a device on another network or a device that was off. The
7-day period and the 30-day rule ran only with a clock of the test. HM-T54 is the later check on a
hub of the pool.

Use a hub with a relay of your own (`<OLD_RELAY>`, [link.md](procedures/setup/link.md), Section 9)
and a second relay (`<NEW_RELAY>`). Join two devices on another network. Do steps 1 to 4 with a
copy of the setup that you can lose.

1. Turn one device off. Stop the hub link and start it with `-relay <NEW_RELAY>`. `relay.show` still
   names `<OLD_RELAY>`, with `next` and a `started` event. The device that is on reaches the hub.
2. Turn the second device on, wait 10 minutes. Within 1 minute more the log holds `the relay move
   ended`, and `relay.show` names `<NEW_RELAY>`. Both devices reach the hub within 2 minutes, with no
   new invite.
3. Start the hub link with `-relay <OLD_RELAY>` while `derper` on that server is stopped, and wait
   until it switches. The log holds `the hub went back to its relay of before` within 10 minutes,
   and both devices reach the hub again.
4. When `anima-local-hub` has the option `--link-relay` (HM-T47), run the same steps through it:
   the hub and the link stay up through the switch.

## HT-391 — Bring a managed Compose application back to its earlier images

**State.** Open.

**What was built.** Task H19 of [hosted-applications-plan.md](plans/hosted-applications-plan.md), branch
`hosted/h19-rollback`: the work type `application_back` (K10 Section 6.4.9, with `data` false) goes from the hub
queue (`queueApplicationBack`; a login, a browser session, an API key or an MCP tool) to the daemon and the
applications program. The program checks the kept Compose file and environment file again under the rules of now,
starts them with the kept image digests and no pull, deletes the kept version, waits for health and reports `health`
and `dataNotRestored`. An item with `data` true is refused at the hub, the daemon and the program (task H61). The
command is `anima containers back <application>`; `anima containers back-status <id>`, the MCP tool
`anima_application_back` and the read tool `anima_application_back_status` complete it. Hosting shows "Go back to
earlier images" in the result of an update in Deploy Compose that kept the earlier version (Frame 21 of
[hosting/index.html](mockup/hosting/index.html)).

**What the tests did not cover.** The tests check the plan of the way back, the report and the result checks of
the hub with given facts. No test started Docker or Compose on a real machine, and no test reached a daemon.

**Steps.**

1. In Hosting, deploy a disposable test application with a named volume and a health check, image version A,
   as in HT-191. Note its application ID. Write a file into its volume.
2. Update it to image version B with "Keep the previous version" on. Write a second file into the volume.
3. In Hosting, in the result of the update, choose "Go back to earlier images". Wait for the final state.
4. On the VM, run `docker ps` and `docker inspect` on the container of the application, and list the files of
   the volume.
5. Run `anima containers back <application ID>` again.
6. Update to version B again, then run `anima containers back <application ID>` with an API key.
7. Update to version B with a health check that always fails, then go back.

**Expected.**

1. The apply is healthy. Its result in Deploy Compose has no "Go back to earlier images", as nothing is kept.
2. The update is healthy.
3. The state becomes `done`, the health shows, and the page says that the data in its volumes was not brought
   back.
4. The container runs image version A by its digest. Both files are in the volume. No image was pulled.
5. The way back is refused with the reason `nothing_kept`, and the command tells you what to do.
6. The hub accepts the API key. The state becomes `done`.
7. The update ends with the health `unhealthy`, and Anima does not go back by itself. The way back ends
   `healthy`.

## HT-305 — The history of an application in Hosting and the notice of a failed update

Status: Open. Requirement: HOST-036, NOT-001 (task H20 of hosted-applications-plan.md; R-691).

Built on the branch `hosted/h20-history`: the hub lists the applies and the removals of an application, newest first,
with the person who queued each (`applicationWork`, login or browser token only), and queues a notice of the kind
APPLICATION_FAILED to each channel that is on by default when an install or an update ends failed. In Hosting, the open
row of an application that Anima installed has its History. The tests use a test database and fake hub answers; nobody
has seen a real apply fail on a machine or read the notice on a real channel.

1. In the desktop application of this build, signed in as yourself, open Hosting > Applications and open the row of the
   application that Anima installed. Expected: under Started by Compose, History lists its install with Done, the time
   and "by" your name.
2. Fill the disk of the machine until less than the room the update needs is free, then deploy the same Compose file
   again with a newer image tag. Expected: the channel that is on by default gets "The update of anima-… failed", with
   the machine and the reason code, and no line of the log. Open the row again: the newest line says Update, Failed,
   the reason code, the time and your name.
3. Free the disk and remove the application with Remove. Expected: the newest line of History says Remove and Done.
4. With an API key of read scope, ask the hub for `applicationWork` of the same application. Expected: FORBIDDEN.

Result: Open.

## HT-264 — Remove of an application in Hosting

**State.** Open.

**What was built.** Task H59 of [hosted-applications-plan.md](plans/hosted-applications-plan.md), branch
`hosted/h59-remove-ui` (`apps/client/src/lib/hosting/removal/`): Remove at the end of the row of each Compose project
in Hosting, Applications. The dialog says what goes and what stays, names the volumes that Compose made for the
project, asks for the name, then follows the removal of task H6. Mockup Frames 11 and 12 of hosting/index.html.

**What the tests did not cover.** The tests render the dialog with fake answers of the hub. No test opened it in the
desktop application, against a real hub and machine, or with a screen reader.

**Steps.**

1. Do steps 1 and 4 of HT-262 to have a managed application with a volume, with the setting
   "The hub may delete volumes" off. Open Hosting, Applications.
2. Select Remove on the row of the application. Read the dialog.
3. Type the name with a different case. Then type it exactly.
4. Select "Also delete its volumes and their data". Select Remove.
5. Close the dialog. Turn the setting on. Do steps 2 to 4 again.
6. Select Remove on the row of a Compose project that Anima did not install.
7. Do step 2 again with only the keyboard, and press Escape.

**Expected.**

1. The application has the label Managed.
2. The title names the application and the machine. Goes lists its containers by name and the networks. Stays names its
   volumes by name, with their data, and the images.
3. Remove stays off until the name is exact.
4. The volume line moves to Goes in the colour of danger. The dialog says Queued, then the machine refuses it and the
   text names the setting "The hub may delete volumes".
5. The dialog says what the machine removed, with the volumes. The row leaves the list. The volume is not in Storage.
6. The text says that Anima did not install it and how to remove it on the machine, with its folder. There is no Remove.
7. Focus goes into the dialog, each control can be reached, and Escape puts the focus back on Remove.
## HT-390 — Start, stop and update of a Compose project adopted at the machine

**State.** Open.

**What was built.** Task H16 of [hosted-applications-plan.md](plans/hosted-applications-plan.md) (HOST-031, R-211),
branch `hosted/h16-adopted`: the client (`apps/client/src/lib/hosting/adopted/`), the hub (the mutation
`queueAdoptedApply`, the query `adoptedApply` and the fields `composeAdopted`, `composeAdoptedWorkingDir` and
`composeAdoptedFiles` of a container), the commands `anima containers adopted` and `adopted-status`, the read tool `anima_adopted_apply_status`, the daemon (the adopted list in a claim, and the run of `adopted_apply` with the wait for health) and the applications program (the work
`adopted_apply`, K10 Section 6.4.7). In Hosting, Applications, an open Compose project that Anima did not install shows
"Adopted at the machine" with the recorded folder and files and the actions Start, Stop, Restart and Update, or
"Adopt it at the machine" with no action. Start and Update first show the two sentences of K10 Section 6.4.7. Mockup
Frames 22 and 23 of hosting/index.html.

**The step at the machine.** The administrator of the machine adopts a project with the command
`anima-applications adopt <settings> <docker-config-directory> <application-root> <project> [--record]`
(`crates/anima-applications/src/control/apply/adoption.rs`). Without `--record` it only shows the two sentences of K10
Section 6.4.7 and the record that it would write (the folder and the files from the labels of the containers). With
`--record` it adds the record to `adoptedProjects` of the settings file. It refuses a project whose configuration hash
changed since its containers were created, a project with no such hash, a project from two folders, and a name that
starts with `anima-`.

**What the tests did not cover.** The tests give fake answers of the hub to the client. The tests of the adoption command use fake
containers and a temporary settings file. No test used a real machine with Docker and an adopted project, the adopted list reaching the hub in a claim, a real up, stop, restart or update, the wait
for the health of the stack, or the refusal `not_adopted` from a real machine.

**Steps.**

1. On a disposable machine with "Manage applications" on, start two Compose projects by hand, `paper` and `other`, each
   with a service that has a health check. As root, run `/usr/local/libexec/anima/anima-applications adopt
   /var/lib/anima-applications/settings.json /etc/anima/docker-client /var/lib/anima-applications paper`. Then run the
   same command with `--record` at the end. Restart the applications program (`systemctl restart anima-applications`)
   and the daemon.
2. In the desktop application, open Hosting, Applications, and open the row of `paper`.
3. Select Stop.
4. Select Start. Read the dialog, then select Start paper.
5. Select Restart.
6. Select Update, then Update paper.
7. Open the row of `other`.
8. On the machine, remove the record of `paper` from `adoptedProjects` and restart the daemon. Before the list reads
   again, select Restart on `paper`.
9. Turn "Manage applications" off on the machine. Select Restart on `paper`.
10. Turn "Manage applications" on again and add the record of `paper` again. On a computer with the `anima` command and
    a login, run `anima containers projects <machine>`, then `anima containers adopted <machine> paper restart`, then
    `anima containers adopted-status <the request ID>`. Then run `anima containers adopted <machine> paper stop --pull`. Then run
    `anima containers adopted <machine> paper up --pull` and answer `n`.

**Expected.**

1. The first command shows the two sentences of K10 Section 6.4.7, the folder and the compose file of `paper`, and
   "Nothing is recorded."; the settings file does not change. The command with `--record` says "Adopted.", and
   `adoptedProjects` of the settings file holds the record of `paper`. The applications program and the daemon start
   with no error about the settings file.
2. The row has "Adopted at the machine", the folder and the file that step 1 recorded, and Start, Stop, Restart and
   Update. The row has no label Managed.
3. The line says Queued, then "Stopped." The containers of `paper` stop on the machine.
4. The dialog shows the two sentences of K10 Section 6.4.7. Nothing is queued before Start paper. The line then says
   "Started." and the health of the stack. The containers run.
5. The line says "Restarted. The stack is healthy." after the health check passes.
6. The machine gets the newest images of the stack and starts them. The line says "Updated." and the health.
7. The row says "Adopt it at the machine" with one line, and has no action.
8. The line says that the machine did not adopt the project, and "Adopt it at the machine" shows. Nothing changes on the
   machine.
9. The line says that "Manage applications" is off on this machine. Nothing changes on the machine.
10. The column ADOPTED says `yes` for `paper` and `no` for `other`. The restart is queued, and the status shows the
    state `done` and the health. The command with `--pull` and `stop` stops with "--pull is permitted only with up." and
    queues nothing. The command with `up --pull` shows the two sentences of K10 Section 6.4.7 and asks first; after
    `n` it queues nothing.

## HT-304 — One toolbar for each list of Hosting

**State.** Open.

**What was built.** Task H54 of [hosted-applications-plan.md](plans/hosted-applications-plan.md), branch
`hosted/h54-toolbar` (`apps/client/src/lib/hosting/toolbar/`): one toolbar in one order for Applications, the
Catalogue, Models, Storage, Routes and Machines: the pills with counts, the search that the key `/` opens, Machine,
Sort, the main action, and the time of the last read beside Refresh. The sort of each list is kept on this computer.
Pull a model and Add a route are in the toolbar of their list. Mockup Frame 13 of hosting/index.html.

**What the tests did not cover.** The tests render the toolbar and the lists of Machines and Storage with fake answers
of the hub, in a test browser. No test opened the toolbars in the desktop application, at the width of a phone, or
with a screen reader, and no test waited for the time of the last read to change.

**Steps.**

1. Open Hosting, Applications. Click outside each field and press `/`.
2. Type a part of the name of an application, then press `/` again in the field.
3. Open each section in turn: Catalogue, Models, Storage, Routes, Machines. Read each toolbar from left to right.
4. In Machines, choose Sort, Processor. Select Refresh. Close the application and open it again on Machines.
5. Wait two minutes on any section, then select Refresh.
6. Make the window as narrow as a phone and read the toolbar of Applications.

**Expected.**

1. The focus goes to the search of Applications.
2. The list keeps the rows that match. The second `/` is typed into the field.
3. Each toolbar has the pills with their counts, then the search, then Machine and Sort where the list has them, then
   the main action (Deploy Compose, Pull a model, Add a route), then "Read … ago" and Refresh at the end.
4. The busiest processor is first. The sort stays Processor after Refresh and after the application opens again.
5. The time says about 2 min ago before Refresh and a few seconds after it.
6. The parts wrap onto more lines in the same order, and nothing is cut off.

## HT-285 — The relay that a real link uses, in the command and in the client

Status: Open. Requirement: HMD-083, HMD-087.

The tests read a fake control socket and test relays, and the screen was compared with the answers of
a test hub. No test showed the relay of the public map as a real link reports it.

1. On a hub with the link, run `anima link relay`. It names the relay with `(shared)` and at least
   one node, and `Next` is `none`.
2. In the client, open Settings, then "Devices on the link". "Relay" reads "Shared public relay",
   "Nodes" gives the nodes of step 1 and "Device paths" counts the paths that the device rows show.
   The relay rows have no control.
3. With the setup of HT-234, start the hub link with `-relay <NEW_RELAY>` and open the section again.
   "Next relay" shows a move with its start. After the switch, "Relay" reads "Your own relay".
## HT-256 — A device that missed a move takes the new address of its hub

Status: Open. Requirement: HMD-082.

The tests move a hub between two test relays on one computer and give the address to the link in the
same process or on one computer. No test did it on a device on another network. The hub gives its
address to the account (`hostedLinkAddress`, tested with a fake link), but the pool service and the
account site do not call it yet. Steps 1 to 4 give the address by hand.

Use the setup of HT-234. Turn one device off before the move and leave it off until the hub moved.

1. Turn the device on. It does not reach the hub.
2. On the hub, read the address with `anima-link ctl -state <HUB_STATE> address.show`. It is a secret:
   do not put it in a file, a message or a shell argument.
3. On the device, run `anima-link hub-address -state <DEVICE_STATE>`, paste the address without its
   quotes and press Enter. The command ends with no output.
4. Within 2 minutes the device reaches the hub, with no new invite.
5. After the account site and the pool service call `hostedLinkAddress`, and the hub has an image
   with it: set up the same case again and do not do steps 2 and 3. On the device, sign in to the
   desktop application and open the hosted hub. The device reaches the hub with no step by hand.

## HT-265 — The relay of Anima.ing admits only known keys

Status: Open. Requirement: HMD-093 to HMD-096.

The relay controller and the limits are built in the private pool service. Its tests use a registry of the test, and
checks on one computer ran the relay program on loopback. No test ran two nodes with public names, the units, the
folder rights or the firewall limits on a server.

No hub gets the relay before this check passes. Set up the pool server as the document of the private repository says.
Set the option that gives each new hub a token last, after steps 1 to 6.

1. Give one paid test hub its token by hand and restart it. The log of the relay controller says that a report of this
   hub is taken. Join a device on a network that blocks UDP. The device reaches the hub.
2. On a computer that no hub knows, start a hub link of your own with the relay of Anima.ing and no token. The relay
   refuses it, and no device can join it.
3. Stop the relay controller. Disconnect the device from its network and connect it again. It does not reach the hub.
4. Start the relay controller. Within 2 minutes the device reaches the hub again, with no new invite.
5. Remove the device on the hub. Within 2 minutes of its next connection it does not reach the hub.
6. From one computer, open more connections to one node than its limit permits. The node refuses the ones above the
   limit, and the device of step 1, on another address, is not affected.
7. Make a new paid test hub. It reports with no step by hand.

## HT-266 — The relay counts the bytes of each hub

Status: Open. Requirement: OFR-015, HMD-094.

The count is built in the private pool service, with a change of `derper`. Tests and a check on loopback gave exact
sums. No test counted the traffic of a real hub over two real nodes, and the build script of the changed `derper` did
not run from start to end.

1. Build `derper` on the pool server with the script of the private repository. It ends with no error.
2. With two paid test hubs and a device on a network that blocks UDP, read the sums of this month. Write them down.
3. Move a file of 100 MB between the device and the first hub. Wait 1 minute and read the sums again. The sum of the
   first hub rose by a little more than 100 MB (the headers of the link count too). Write the number. The sum of the
   second hub did not change.
4. Restart the relay controller, then one node. Wait 1 minute. No sum is lower than before.
5. Move the file again while the device is on the other node (stop its first node). The sum of the first hub rises by
   about the same number as in step 3.

## HT-267 — The relay slows a hub above its allowance

Status: Open. Requirement: OFR-015, HMD-075.

The slowing is built in the private pool service. A check on loopback with one node showed the set rate on the same
connections. No test slowed a real hub, or ran two nodes.

1. On the pool server, set the smallest allowance that the service takes and the decided rate, as the document of the
   private repository says. Restart the relay controller.
2. With a paid test hub and a device on a network that blocks UDP, open a terminal of the hub. Move files until the
   month's sum of the hub is above the test allowance.
3. Within 1 minute a new move of a file runs at about the decided rate. The terminal stays connected and answers.
4. A second hub below the allowance moves a file at full speed.
5. Remove the test settings, set the decided ones and restart the relay controller. Within 1 minute the first hub is at
   full speed again, with the same connections.

## Deferred

The operator deferred these fifteen checks on 2026-11-18 (R-169: "Approve the sorting"). Each can run only against the hub on the VPS or its VPN, which the operator leaves (R-130, R-140), or on a server path that he does not use now. No check is deleted, and none is Passed. A ruling or the operator sets a check to Open again (PLN-014). [sort-2026-11-18.md](research/human-checks/sort-2026-11-18.md) has the reason for each.

| Check | Subject | Reason | Where |
| --- | --- | --- | --- |
| HT-009 | The hub image builds with Rust 1.100.0 | The hub on the VPS is not deployed again. If a hub of the pool uses `deploy/hub/Dockerfile` is not verified | Entry below |
| HT-017 | "This machine" with the Anima VPN and NetBird together | A computer of a hosted hub has a link address and no VPN address | Entry below |
| HT-019 | The VPN role `daemon` on the VPS | The policy of the VPN that the operator leaves | Entry below |
| HT-024 | A hub restored on a second server from its backup | The operator starts fresh on the hosted hub (R-140). Row 4.2 of the priorities waits for nothing because of this ruling | Entry below |
| HT-428 | A first install of Anima OS on a laptop: Hosting on, the sign-in QR, Add this computer and the Wi-Fi password (OS3-R25) | See the entry | Open |
| O-1, O-2 | RDP | A hosted hub has no RDP session yet (HM-T14) | "Phase 2" above |
| O-5 | Wake-on-LAN through the site relay | Not possible for a computer of the link (HT-031) | "Phase 2" above |
| P-1 to P-6 | The deployed image, the T4 probe, and the web client in a browser | The hub on the VPS and its VPN | "Phase 3" above |
| P-14 | A real Prometheus scrape | A Prometheus server on the VPN | "Phase 3" above |
| P-16 | The log scan of the live hub log | The log of the hub on the VPS | "Phase 3" above |

### HT-009: the hub image builds with Rust 1.100.0

Built: `deploy/hub/Dockerfile` now starts from `rust:1.100.0-bookworm`. No person built the
image after the change.

1. At the next hub deployment, build the hub image. Expected: the build completes.
2. Start the hub. Expected: the health check passes and migration 0715 is applied.

Result: Deferred (R-169, operator, 2026-11-18: "Approve the sorting"). Reason: the hub on the VPS is not deployed again, so there is no "next hub deployment" on that path now. A hub of the pool runs `anima-local-hub run` (HM-T7); if its image uses `deploy/hub/Dockerfile` is not verified. Before this ruling the entry was Open, and no step was done.

### HT-017: "This machine" with the Anima VPN and NetBird together

Built: merged to `main` in bdb321f1 and 71bfcbdb (ADR-005, R-060). The desktop app takes its
own VPN address from the Tailscale client that is logged in to the hub's login server
(`vpnLoginServer`). It does not read the interfaces. Security finding:
[SF-001](security-findings.md#sf-001-this-machine-can-show-and-probe-the-address-of-another-overlay-network).

The tests use a script in place of the Tailscale client. No test ran NetBird, and no test ran a
second overlay network on the same computer. One check on the operator's Mac with only the Anima
VPN gave the Anima address (`100.64.0.2`) and SSH on.

1. Install the desktop app of this build on a Mac. Connect the Anima VPN (Tailscale logged in
   to the hub's login server). Connect NetBird on the same Mac. If you can, use a NetBird network
   that gives this Mac an address in `100.64.0.0/10` that is lower than its Anima address.
2. Run `tailscale ip -4` and `netbird status`. Write down the two addresses. Expected: two
   different addresses.
3. Open the app, sign in, and open Add device > This Mac. Expected: the host is the Tailscale
   address of step 2, not the NetBird address.
4. Run `sudo tcpdump -ni any 'tcp port 22 and tcp[tcpflags] & tcp-syn != 0'` in a terminal.
   Open Add device > This Mac again. Expected: one connection to the Tailscale address, and none
   to the NetBird address. The SSH part of the form is on only if SSH answers on the Tailscale
   address.
5. Disconnect the Anima VPN (`tailscale down`). Keep NetBird connected. Open Add device again.
   Expected: This Mac has no VPN address, and the form opens empty.
6. Sign the Tailscale client in to a different tailnet, for example a personal Tailscale
   account. Open Add device again. Expected: This Mac has no VPN address.
7. Sign the Tailscale client in to the Anima login server again. Expected: step 3 gives the
   Anima address again.

Result: Deferred (R-169, operator, 2026-11-18: "Approve the sorting"). Reason: the check needs the Anima VPN of the hub on the VPS. A computer of a hosted hub has a link address and no VPN address. Before this ruling the entry was Open, and no step was done.

### HT-019: the VPN role `daemon` on the VPS

Built: in the repository, the Headscale policy and its tests name the role `daemon` and the tag
`tag:daemon` (`deploy/headscale/`, [DMN-1](work-items/device-manager/DMN-1.md), R-126). The live
policy on the VPS still names `tag:agent`. Nothing on the VPS was changed (VPS-005).

The tests check the policy file of the repository. No test reads the live Headscale.

1. On the VPS, run `headscale nodes list`. Write down each node that has `tag:agent`.
   Expected today: none, or the nodes that you tagged by hand.
2. If no node has the tag, nothing more is necessary: the next policy that you apply from the
   repository names `tag:daemon`. Stop here.
3. If a node has the tag, give it the new tag first:
   `headscale nodes tag -i <id> -t tag:daemon`. Then apply the policy of the repository as
   `deploy/headscale/README.md` says. Expected: `headscale policy check` gives no error, and the
   node reaches the hub on TCP 443 and nothing else.

Result: Deferred (R-169, operator, 2026-11-18: "Approve the sorting"). Reason: the check is about the live Headscale policy of the VPN that the operator leaves. Before this ruling the entry was Open, and no step was done.

### HT-024: a hub restored on a second server from its backup (FND-006, task F1)

Built: the procedure [restore-and-move.md](procedures/restore-and-move.md). An agent did its database
steps (3 and 6 to 10) on a new, empty setup in Docker on 2026-11-17; the section "Proof" of the
procedure has the results.

Not covered: a real server. No test joined the VPN, ordered the certificate, started the hub on the
restored database or opened a session with a restored credential.

1. On a second Linux server, do steps 1 to 5 of the procedure. Expected: each `bin/preflight` command
   prints no refusal.
2. Do steps 6 to 10 with the newest dump of the hub. Expected: "Restored ... into anima.", `migrate`
   exits with code 0, and "Restore check passed".
3. Do steps 11 and 12. Expected: `docker compose ps` shows `hub` as running, and the client connects
   at the address of the hub.
4. In the client, open the device list and the audit log, then open a session to a device that has a
   stored credential. Expected: the devices and the log are those of the old hub, and the session
   opens with no question for the credential.

Result: Deferred (R-169, operator, 2026-11-18: "Approve the sorting"). Reason: the operator starts fresh on the hosted hub (R-140), so no hub is restored on a server now. The function is built (task F1); the check stays for the self-host path. Before this ruling the entry was Open, and no step was done on a real server.

## HT-312 — The jobs program of a Linux machine in its system unit

Status: Open. Requirements: PRO-006, PRO-064 to PRO-067, R-185 (task W4 of projects-and-builds-plan.md).

Built on the branch `daemon/w4-linux-jobs`: the program `anima-jobs` (`crates/anima-jobs/`), its
system units in `crates/anima-jobs/units/` (the jobs, and the root step of the network rule with its
path unit, R-748), the admin step `anima-daemon jobs on` (`crates/daemon/src/units/jobs.rs`)
and the claim loop of the daemon (`crates/daemon/src/runtime/jobs.rs`). The tests run real rootless
containers as the user of the tests: a job cannot read a token file or the home folder, it does not
reach a service on the loopback, its limits of memory, processes and processors hold in its cgroup,
the steps of each job wait until the program has checked the cgroup of its container (with the root
cgroup as the unit), and nothing stays after a
stop, a limit or a kill of the program. Tests of the pure rules prove the request and the rule of the
network with the networks of the interfaces, the answer of a STUN server, the cgroup of the unit and
of a job, the size of the file system of the job folders, and the files that `anima-jobs setup`
writes. The tests do not
run the system unit, so they do not prove its network rule (`IPAddressDeny`) and its change at run
time, the move of the program to the cgroup `supervisor` and the place of each container under the
unit, the file system of the job folders and its unmount while a process holds it, the runtime with
no log of a container, the separate user of the jobs, the peer check of the socket, or a real runner
of GitHub.

1. On a Linux computer with an enrolled daemon of the branch, installed in a folder of root (for
   example `/usr/local/bin`), run `anima-daemon jobs on` in a terminal and answer `y`. Expected: the
   commands run, and none names a file in `/tmp`; `systemctl status anima-jobs` says active;
   `getent passwd anima-jobs` shows a user with the shell `/usr/sbin/nologin`; `/etc/subuid` has one
   range for `anima-jobs` that overlaps no other range; `findmnt /var/lib/anima-jobs-disk/mnt`
   shows an ext4 file system with `nosuid,nodev`, and `du -h --apparent-size` and `du -h` of
   `/var/lib/anima-jobs-disk/jobs.ext4` give the same size: the space is kept (SF-419); `cat /sys/fs/cgroup/system.slice/anima-jobs.service/cgroup.subtree_control`
   names `memory`, `pids` and `cpu`, and the program is in the child `supervisor`
   (SF-417). Run `anima-daemon jobs on` a second time and answer `y`; then
   `systemctl show -p IPAddressDeny anima-jobs` names only the fixed ranges until the next job,
   and `ls /etc/systemd/system/anima-jobs.service` still shows the unit. With the daemon in a folder of the person, `anima-daemon jobs on` must
   refuse and name the folder; with a link `anima-jobs` beside the daemon to a program of root, it
   must refuse too (SF-416).
2. Run `sudo -u anima-jobs ls /var/lib/anima-daemon ~/.config/anima-daemon`. Expected: each is
   refused.
3. Run `anima-daemon work on` and `anima-daemon work repositories <the owner of the test
   repository>`. Expected: within 30 seconds, `journalctl -u anima-jobs` shows no warning, and
   the hub shows that this machine asks for work; `systemctl show -p IPAddressDeny anima-jobs`
   names the public addresses of the computer, the network of each public interface, and the
   public address of the router (R-748). If a computer with systemd 249 (Ubuntu 22.04)
   is at hand, do steps 1 and 3 there too, and record the version: the root step changes the rule
   with `systemctl set-property --runtime`.
4. Start a workflow of the test repository with `runs-on: [self-hosted, linux]` and the steps
   `cat /etc/anima/jobs.json; curl -m 5 http://192.168.1.1/; curl -m 5 https://<the hub>/;
   curl -m 5 https://github.com/; curl -m 5 http://$(curl -s https://ifconfig.me)/`. Expected:
   the workflow runs on this computer; the first three steps fail (no file; no route to the
   address; no route to the hub); the fourth succeeds; the fifth (the public address of the
   router, SF-422) fails with no route.
   Until task B2 the hub refuses the secret of the runner, and the attempt ends
   `failed`/`secret_failed`: then record that result and stop here.
5. While a job runs, run
   `sudo -u anima-jobs XDG_RUNTIME_DIR=/run/anima-jobs podman ps`. Expected: one container
   `anima-job-...`. Run `sudo -u anima-jobs XDG_RUNTIME_DIR=/run/anima-jobs podman exec
   <that name> cat /sys/fs/cgroup/memory.max /sys/fs/cgroup/pids.max /sys/fs/cgroup/cpu.max`.
   Expected: numbers, not `max` (SF-417). Run `sudo cat /proc/$(sudo -u anima-jobs
   XDG_RUNTIME_DIR=/run/anima-jobs podman inspect --format '{{.State.Pid}}' <that name>)/cgroup`.
   Expected: a path below `/system.slice/anima-jobs.service/`, not below `supervisor`. Run
   `sudo -u anima-jobs XDG_RUNTIME_DIR=/run/anima-jobs podman inspect --format
   '{{.HostConfig.LogConfig.Type}}' <that name>`. Expected: `none`, and the lines of the job still
   reach the hub. In a second terminal, run `sudo -s` and `cd /var/lib/anima-jobs-disk/mnt`, and
   keep that shell open. Run `sudo systemctl kill -s KILL anima-jobs`. Expected: the unit restarts
   (the file system of the earlier start is unmounted lazily); within 2 minutes no container of a
   job is left and `/var/lib/anima-jobs-disk/mnt/jobs` is empty. Close the second shell.
6. Run `anima-daemon jobs off` and answer `y`. Expected: the unit is gone,
   `/var/lib/anima-jobs` and `/var/lib/anima-jobs-disk` are gone, `findmnt` shows no mount of the
   jobs, and the user `anima-jobs` stays.

## HT-322 — The native jobs of a Mac as the build user

Status: Open. Requirements: PRO-006, PRO-022 to PRO-024, PRO-064, PRO-066 to PRO-068, R-185, R-467
(task W4-mac of projects-and-builds-plan.md).

Built on the branch `daemon/w4-mac-jobs`: the Mac part of the program `anima-jobs`
(`crates/anima-jobs/src/native/`) as the launch daemon of root `ing.anima.jobs`, the admin step
`anima-daemon jobs on|off` of a Mac (`crates/daemon/src/units/native_jobs.rs`), and the claim loop of
the daemon on a Mac (`crates/daemon/src/runtime/jobs.rs`, kind `native`, OS `macos`). The gates of
Linux compile none of it. The macOS tests of `crates/anima-jobs/tests/it/native.rs` run the sandbox
profile of a job as the user of the tests: the job cannot read a stand-in of the daemon token or
the home folder, writes only in its job folder, and reaches no hidden socket and no service on the
loopback. The tests do not make the build user, do not load the rule of the firewall (`pf`), do not
run the launch daemon, the clean-up or the limits, and do not run a real runner of GitHub or a build
of Xcode: each needs root or a real account.

1. On a Mac with an enrolled daemon of the branch, run `anima-daemon jobs on` in a terminal and
   answer `y`. Expected: the commands run; `dscl . -read /Users/_animabuild UniqueID
   PrimaryGroupID UserShell IsHidden` shows one ID from 400 to 499 for both IDs, `/usr/bin/false`
   and `1`; `id _animabuild` shows no group `staff` (20) and no group `admin` (80);
   `dsmemberutil checkmembership -U _animabuild -G staff` says "user is not a member of the group"
   (SF-434). If it says "user is a member of the group", the machine must take no
   job: the log of the daemon says that the jobs program is not ready. `ls -ld /Library/PrivilegedHelperTools/ing.anima.jobs` shows owner root
   and mode `-rwxr-xr-x`; the user is not in the login window; `sudo launchctl print system/ing.anima.jobs` says `state = running`;
   `/private/var/log/anima-jobs.log` has no line that starts with `anima-jobs:`.
2. Run `sudo -u _animabuild ls ~ "$HOME/Library/Application Support/anima-daemon"`. Expected: each
   is refused (the wall of the user, without the sandbox profile). Run `ls -ld /Users/*`. Expected:
   no home folder of a person gives read or search to others (`drwxr-x---` or stricter); record
   each that does.
3. Run `sudo pfctl -a com.apple/250.AnimaJobs -s rules`. Expected: the rule `block return out quick
   proto { tcp udp } from any to <anima_jobs_denied> user` and the rule `block return in quick proto
   tcp from any to any user ... flags S/SA`, each with the ID of step 1. Run
   `sudo pfctl -a com.apple/250.AnimaJobs -t anima_jobs_denied -T show`. Expected: the table holds
   each address of the Mac (`ifconfig | grep inet`) and the network of each interface. Run
   `sudo -u _animabuild /usr/bin/nc -z -G 2 127.0.0.1 22; echo $?`, the same for an address of the
   LAN, and the same for the global IPv6 address of the Mac, if it has one. Expected: each fails at
   once with "No route to host" (record the message); a name such as `github.com` still resolves
   for the build user (the resolver of macOS, see the open decision of the plan).
4. Run `anima-daemon work on` and `anima-daemon work repositories <the owner of the test
   repository>`. Expected: within 30 seconds the hub shows that this Mac asks for work with the kind
   `native`. Then run `sudo mv /private/etc/anima/jobs.json /private/etc/anima/jobs.off`.
   Expected: within 30 seconds the Mac no longer asks (no `native` kind with no setting, PRO-024);
   move the file back.
5. Start a workflow of the test repository with `runs-on: [self-hosted, macOS]` and the steps
   `id; ls ~; cat "/Users/<you>/Library/Application Support/anima-daemon/daemon.json";
   curl -m 5 http://192.168.1.1/; curl -m 5 https://github.com/; security list-keychains;
   xcodebuild -version`. Expected: the workflow runs on this Mac as `_animabuild`; the reads of the
   home folder and of the daemon file fail; the address of the LAN fails; GitHub succeeds; record
   what the keychain step and Xcode say. Add the steps `rmdir "$TMPDIR" || echo refused;
   ln -s /private/etc "$TMPDIR/link"; ls /Volumes /System/Volumes/Data/Users;
   launchctl submit -l anima.test -- /bin/sleep 3600; launchctl print user/$(id -u) | grep anima.test`.
   Expected: the `rmdir` is refused, the link is made in the folder, both lists fail, and record
   what `launchctl` says (SF-436). After the end of the job, `ls -l /private/etc`
   shows its files as before, and `sudo launchctl print user/<the ID of step 1>` shows no job
   `anima.test`. Until task B2 the hub refuses the secret of the runner and
   the attempt ends `failed`/`secret_failed`: then record that result and do steps 6 and 7 with a
   job that runs `sleep 600` from the steps of a later version.
6. While a job runs, run `sudo kill -9 $(pgrep -f "anima-jobs serve")`. Expected: launchd starts the
   program again; within 2 minutes `pgrep -U _animabuild` finds nothing, `/private/var/anima-jobs/jobs`
   is empty, `/private/var/anima-jobs/home` is empty, and the temporary folders of the build user
   (`sudo -u _animabuild getconf DARWIN_USER_TEMP_DIR`) are empty. Start a new job, and while it
   runs, run `sudo pfctl -a com.apple/250.AnimaJobs -F rules`. Expected: within 20 seconds the job
   ends `isolation_failed`, and the next `ready` loads the rule again.
7. Run `anima-daemon jobs off` and answer `y`. Expected: `/Library/LaunchDaemons/ing.anima.jobs.plist`,
   `/Library/PrivilegedHelperTools/ing.anima.jobs`, `/private/etc/anima/jobs.json` and
   `/private/var/anima-jobs` are gone; `sudo pfctl -a com.apple/250.AnimaJobs -s rules` shows no
   rule; the user `_animabuild` stays.

## Passed

### HT-022: the first real sign-in with the Anima.ing account (HM-T1 to HM-T7)

Built: the first-run "Sign in" ([hosted-mode.md](proposals/hosted-mode.md) Section 4.1, HMD-022, HMD-023,
HMD-037 to HMD-041, HMD-043). The desktop shell does the WorkOS device sign-in and calls
`cloud.anima.ing/v1/hub` and `/v1/hub/access`; the app joins the link with the invite and trades the
claim with the hosted hub for its token (`claimDeviceToken`).

The tests use a stand-in cloud, fake answers of WorkOS and the site, and a fake link. No test signs
in with WorkOS, calls the live site, or trades a claim through a real link. Open decision HM-D13 (the
form of the WorkOS requests) is decided by step 2.

Checked without an account on 2026-11-18 (UTC), on the pool server, with a test hub that is deleted and the
program `anima-link` of `main` on this computer: the join with the invite of a hub's access (0.7 s), the trade
of the claim through the link for a token of the operator `owner`, the refusal of a second trade of that
claim, a second access for the same device name (no invite, a new claim, which trades), the refusal of
`login`, and the same link and token after a sleep and a wake of the hub (answers again in about 12 s).
`WorkOS` Production gives a device code for a form with the client ID only, and answers a refresh with no
secret by "Invalid refresh token". The site answers 401 with no token and with a wrong one. Not checked: the
sign-in of a person, a call of the site with a real token (it makes the Stripe Customer and the hub), the
join by the application, and the refresh of a real token.

`WorkOS` Production offers email only (a password, or a code by email): Google, GitHub, Microsoft, Apple and
passkeys are off, and no account exists, so step 2 makes the account. A debug build carries no `anima-link`
(`apps/desktop/src-tauri/src/carried.rs`), so step 1 gives it one; without it the join after the sign-in is
refused. A computer that is on the link of a different hub leaves that link when it joins (`link_join`
replaces the device folder); this computer is on none.

1. On this computer, in the checkout of `main`: run `link/build.sh`, copy `link/bin/anima-link-darwin-arm64`
   to an empty folder with the name `anima-link`, run `bun run --cwd apps/desktop tauri build --debug --no-bundle`,
   and start `ANIMA_DEV_PROGRAMS=<that folder, absolute> target/debug/anima-desktop`. Do not use
   `bun run --cwd apps/desktop dev` for this check: its pages come from `http://localhost:5173`, and a hosted hub
   refuses that origin (403), so the trade of the claim fails and the app says "No network" (seen on
   2026-11-17). A built app has the origin `tauri://localhost`, which the hub accepts. On the first-run screen, click
   "Sign in". Expected: the browser opens a WorkOS page, and the app shows the same short code.
2. In the browser, type your email address and make the Anima.ing account (a password, or the code that
   WorkOS sends by email). Expected: the app shows "Your hub is
   starting", then "Connecting". If it shows "Sign-in refused" at once, WorkOS refused the request
   form: write it in HM-D13.
3. Wait. Expected: the device list of the hosted hub opens. No screen asked for an invite, an
   address or a password.
4. Quit the app and start it again. Expected: the device list opens with no sign-in.

Result: Passed (operator, 2026-11-17: "Passed"), with the built app of step 1 from `main` (`cb0d9bac`), an account
made with an email address, and the hub `h6opknk7w29jw56jqd0kc` of the pool. First try on 2026-11-17 (operator: "worked till up to here", with the screen "No network"), with
`bun run --cwd apps/desktop dev`: the sign-in, the account, the hub and the join of the link worked (the log of the
pool and of the shell); the trade of the claim failed for the origin of the debug pages (step 1). The wrong
message is not corrected: a refusal of the hub by origin and no network give the same answer to the page.
Second try on 2026-11-17 with the built app of step 1 (operator, with a picture of the empty device list of the
hosted hub: "got to here the first time, reopend to the same screen"): steps 3 and 4 gave the expected result.
In the same message the operator asked for more than this check
covers (HM-D11): "the device doesn't auto add it should and the hub is not there as the default device".

### HT-045: Linux opens the account sign-in screen before a hub is chosen (HMD-022)

The preview was built from `665fb16a` on `fix/linux-start-sign-in`. Its startup guard in
`apps/client/src/lib/access/guard.ts` opens `/welcome` when no hub address is saved. Tests cover a missing token, an old token
The startup guard in `apps/client/src/lib/access/guard.ts` now opens `/welcome`
before a token read when no hub address is saved. Tests cover a missing token, an old token
for the default hub and a refused key store. They also check that a chosen hub still resumes
with its token. An automatic Linux WebKit check reached the screen with an old default-hub
token and with no token. The packaged preview also showed the screen in a virtual X11 display
without `LD_PRELOAD` (2026-11-19). These checks do not verify the normal desktop session or
complete a real account sign-in.

1. Start the rebuilt Linux application on the installation that showed the wrong first screen.
   Expected: "Welcome to Anima.ing", with "Sign in", "Sign up" and "Join a hub". No Devices
   sidebar or hub password form appears.
2. Choose "Sign in" and complete the account sign-in in the browser.
   Expected: the app joins the hosted hub and opens its device list, as in HT-022.
3. Quit the app and start it again.
   Expected: the chosen hub's device list opens without another sign-in.

Result: Passed. On 2026-11-19 the operator reported that the Linux preview worked and showed the
signed-in Devices list. The screenshot shows one `pop-os` row on the link, Up, and `Hub` Up.
The operator then quit and reopened the preview. It returned to the same hub without another
sign-in and still showed one `pop-os` row. The row showed the generic Linux logo and no metrics.

Observation (2026-11-19; the operator, from screenshots of a local build of `main` at `132c24dc`, version 0.8.16, signed in to his hosted hub; first-hand to the orchestrating session, relayed to the session that writes this; not a result, only he sets Passed or Failed): the Devices list of his hosted hub showed three rows, all Up: `Hub` with the host `localhost`, his MacBook with a link address, and `pop-os` with a link address. Each row showed "No metrics", which is expected until the daemon is installed (task HM-T19). So a Linux computer joined the hosted hub through the application. Which build ran on `pop-os` is not known here.

### HT-047: the Devices page after the interface review (R-224)

Built on the branch `ui/v2-devices` (`132e03b3`): in `apps/client/src/lib/devices/card/DeviceTable.svelte` the name is the
first column and the status the second; the connect buttons of the list show the name of their protocol
(`lib/devices/actions/DeviceActions.svelte`); the logs panel of the Devices page starts as one line
(`lib/devices/screen/DeviceScreen.svelte`); the foot of the bar names the hub (`lib/nav/status/HubStatus.svelte`).
The tests cover the order of the columns, the name of the hub and the start of the panel. The page was looked at only
in pictures of the gallery tool, at 1280 px, in the dark and the light appearance, with sample devices. No person saw it
in the desktop application, with real devices, at a narrow window or with a device that is down.

1. Open the application and look at Devices in the list view.
   Expected: each row starts with the name and the address, then the status. A device that needs a look has its reason
   beside the status.
2. Look at the column "Connect".
   Expected: each way in is a button with an icon and a word (SSH, RDP, VNC, Web). Two buttons fit on one line.
3. Look at the foot of the page.
   Expected: the logs are one line with the newest event. A click on the line opens the panel; a second click closes it.
4. Look at the foot of the bar.
   Expected: on a hosted hub the line above "Connected" reads "Hosted by Anima.ing"; on a different hub it is the host name.
5. Make the window narrow (below 1100 px) and look again, in the light and the dark appearance.
   Expected: no text is cut in a way that hides its meaning, and no button lies over another part.
### HT-048: the tab Overview of a device after the interface review (R-224)

Built on the branch `ui/v2-device-overview` (`f3d25339`): `apps/client/src/routes/devices/[id]/overview/geometry.css` draws
the four facts cards (Status, Uptime, Checks, SSH host key) in one row from a panel width of 56rem, and a card has no
border. No test reads a layout. The page was looked at only in pictures of the gallery tool, at 1280 px, in the dark and
the light appearance, with one sample device. No person saw it in the desktop application, at other widths, with a long
host key, with many check states or while it loads.

1. Open a device in the application, in a window about 1280 px wide.
   Expected: Status, Uptime, Checks and SSH host key are one row. The three uptime figures are on one line. No card has a border.
2. Make the window narrow, then wide, in the light and the dark appearance.
   Expected: the cards go to two columns and then to one, and back; no text lies over another part; the whole host key shows.
3. Reload the page and watch the first second.
   Expected: the loading shapes are where the cards then are; nothing moves when the values arrive.

Result: Open.

### HT-060: the Projects page after the interface review (R-224)

Built on the branch `ui/v2-projects` (`0d1c1303`), in `apps/client/src/lib/projects`: the page has a choice "All", "Needs a
look", "Deployed" and "Not deployed" above the tiles, each with the number of projects of the page that it holds, and a
tile has a raised surface and no border. The tests prove the choice. The page was not seen at all: the test hub of the
gallery tool has no project, so there is no picture of it, in the dark or the light appearance.

1. Turn the extension "Projects" on, connect GitHub, and open Projects in a window about 1280 px wide.
   Expected: above the tiles is one line with the choice of the group, then Sort, Language and Size. Each choice ends with
   a number. Each tile is a little lighter than the page and has no border; a tile that needs a look has a coloured edge
   at its left.
2. Select "Needs a look", then "Deployed", then "Not deployed", then "All".
   Expected: only the tiles of that group show, and the number of tiles is the number of the choice. A group with no
   project says "No project in this group".
3. Select "Left out" at the top of the page, then "Projects".
   Expected: the choice of the group is not there for "Left out", and comes back for "Projects".
4. Set Sort to "Last commit".
   Expected: the choice of the group is not there, and the tiles are one list.
5. Make the window narrow (about 800 px), in the light and the dark appearance.
   Expected: the controls go to a second line; no part lies over another.
### HT-057: the Settings page after the interface review (R-224)

Built on the branch `ui/v2-settings` (`1ffb6bf8`): the index of the Settings page (`apps/client/src/routes/settings/index.ts`,
`apps/client/src/lib/page/contents/PageIndex.svelte`) names three groups, "Hub and account", "This computer" and
"Connections", and the sections of the page are in the same order. The tests prove the order and the group names. The
page was looked at only in pictures of the web client at 1280 px. No person saw it in the desktop application, which
has the sections Hub, Stay awake, Updates and MCP, or on a phone.

1. Open Settings in the desktop application, in a window about 1280 px wide.
   Expected: the index at the left has three small titles. Under "Hub and account": Account, Hub, Notifications, Default
   check settings, Data retention. Under "This computer": Stay awake, Appearance, Updates, MCP. Under "Connections":
   Integrations, API keys, Extensions, and VPN on a hub that is not hosted.
2. Scroll the page from the top to the foot.
   Expected: the sections come in the order of the index, and the index marks the section at the top of the window.
3. Select "MCP" in the index, then "Account".
   Expected: the page goes to that section each time.
4. Make the window narrow (below 1100 px).
   Expected: the index is one row of links above the sections, with no group title.
5. Open Settings on a phone.
   Expected: Account and Hub are first and "Leave" is last; no part lies over another.
### HT-052: the tab Containers of a device after the interface review (R-224)

Built on the branch `ui/v2-device-containers`, in `apps/client/src/lib/containers`: the table has one column "State" with
the state word and the status text of Docker; the log and the details of the selected container are one raised pane
with a switch "Log" and "Details"; the count of the lines is in the bar of the log tools. The tests prove that the switch
reads the details and the log. No test reads a layout. No person saw the tab in the desktop application, with long
names, with many containers or at a narrow width.

1. Open a device that has Docker, then the tab "Containers", in a window about 1280 px wide.
   Expected: each row has the name, then the state word with a dot and the status text of Docker beside it (for example
   "Running" and "Up 3 hours (healthy)"), then the image and the ports. No text lies over another part.
2. Select "Log" on a row.
   Expected: a pane opens under the table with the title "Log of" and the name, a switch "Log" and "Details", the choice
   of the lines, "Refresh" and a close button. The search, the level, "Wrap", "Timestamps", the count ("200 of 200 lines")
   and "Download" are one bar.
3. Select "Details" in the switch of the pane, then "Log".
   Expected: the same pane shows the details, then the log again. The table does not move.
4. Make the window narrow (about 900 px) and look again, in the light and the dark appearance.
   Expected: the status text is cut with an ellipsis and its full text is the tooltip; the state word is whole; the tools
   of the log go to a second line and none lies over another.

Result: Open.

### HT-067: the tab Overview with the cards Connect and About, the chart figures and the storage table (R-224)

Built on the branch `ui/v2-overview-full` (`32e6881a`), in `apps/client/src/routes/devices/[id]/overview` and
`apps/client/src/lib/metrics/storage`. The tests prove the rows of the card "Connect", the texts of the card "About",
the figures of a chart and the rows of the storage. No test reads a layout. The tab was looked at only in pictures of the
web client at 1280 px, with one chart and with no drive. No person saw it with real metrics, with drives, with a
daemon, on a hosted hub, at other widths or while it loads.

1. Open a device in the application, in a window about 1280 px wide.
   Expected: at the left, Status, Uptime and Checks are one row, then Metrics, then Storage. At the right, from the top:
   "Connect", "SSH host key", "About". Nothing lies over another part.
2. Look at "Connect".
   Expected: one row for SSH, one for RDP, one for VNC when it is on, and one for each web interface of the device. A
   way that works has "Open"; the first one is the filled button. SSH with no accepted host key has "Test". A way that
   is not set up says "Not set up" and has "Set up", which opens its section of the Settings tab.
3. Select "Open" for SSH, then for a web interface.
   Expected: the session or the web tab opens as it does from the button at the top of the page. On the hosted hub,
   write down what a web interface does: the client offers the button on every hub.
4. Look at "About" for a device with a daemon and for one with none.
   Expected: "Daemon" gives the version and "sending metrics", or "not sending now" when the hub marks the daemon as silent, or
   "Not installed". "Sessions" gives the limit or "No limit".
5. Look at "Metrics" for a device that sends metrics, and select "24 hours" and "7 days".
   Expected: each chart of one line has "peak" with the highest value of the range and then the newest value on its
   title line; the charts change with the range and nothing else moves.
6. Look at "Storage" on a Linux device with a drive that is not mounted.
   Expected: a line of column names, then one row for each drive: name, kind, size, each mount with its value and bar,
   and read, write and busy. The drive with no mount says "Not mounted" and has no bar and no read and write. A drive
   with two mounts has one line for each mount under its name.
7. Open a device with no metrics.
   Expected: "Metrics" is one line with "Open Settings" at its end. On a hub that Anima.ing hosts the line is "Metrics
   are off. They appear when the daemon is installed on this device."; on a different hub it is "Metrics are off.
   Install the daemon or turn on SSH metrics in Settings.". There is no Storage card.
8. Make the window narrow (about 900 px), then reload the page, in the light and the dark appearance.
   Expected: "Connect", "SSH host key" and "About" are above the facts as one column; while the page loads, grey shapes
   are where the cards then are.
### HT-062: `anima mcp install` with the real coding agents (MCP-027 to MCP-038)

Built on the branch `mcp/install`, in `crates/anima-cli/src/mcp/install`. The tests prove each way against a temporary
home folder and a stand-in program: the bytes that stay, the copy, the refusal of a symbolic link, the dry run of the
library. No test starts a real agent and none reads a real configuration. The place and the form of each entry are from
the documentation of each product on 2026-11-19 and were not tried. The part "Coding agents" of Settings (task MI4)
is built and was not seen: no desktop build was made.

1. Run `anima mcp agents`.
   Expected: one row for each of the eight agents. An agent that you have says "not set up"; one that you do not have
   says "not on this computer".
2. Run `anima mcp install --dry-run`.
   Expected: for each agent that you have, the file that would be written with its copy, or the command line that would
   run, with the full path of `anima`. Look at a file that it names: it is not changed.
3. Run `anima mcp install` and answer yes. Then run `anima mcp agents`.
   Expected: each agent says "set up". Beside each written file there is a file with the same name and `.before-anima`,
   which is the file as it was. Compare the two: only the entry `anima` is different; your comments and your other
   servers are as they were.
4. Start each agent anew and look at its list of MCP servers.
   Expected: a server `anima` is there and its tools work. Write down for each agent: yes or no. The points that the
   documentation does not settle are: Claude Code at user scope; VS Code through `~/.copilot/mcp-config.json`; opencode
   under `mcp`, `servers`; Zed at `~/.config/zed/settings.json`; whether an agent needs a restart.
5. Run `anima auth logout`, start one agent anew, then sign in again.
   Expected: while signed out the agent shows the server as failed or with no tool; nothing asks for a token.
6. Run `anima mcp uninstall` and answer yes.
   Expected: each agent says "not set up". Each file is the same as its copy, byte for byte (an object that Anima had to
   make stays, empty).
7. Put a server named `anima` with a different command into one agent by hand, then run `anima mcp agents`,
   `anima mcp uninstall`, and `anima mcp install`.
   Expected: the state is "set up, starts a different anima"; uninstall leaves it; install replaces it after it shows
   it in its list.
8. On a Mac with Anima.ing in `/Applications` and the command line tool installed from the application, open Settings,
   then the part "Coding agents" (the review of 12.7 of cli-mcp-plan.md corrected the check of `/Applications`).
   Expected: the list of the agents, not "a different user can change". While the page opens, look at the list of
   processes (Activity Monitor, search "anima"): write down if an `anima mcp` starts only because the page opened
   (12.7, row 2). The page shows the states within 20 seconds, also when an agent does not answer.
### HT-056: the bar with Live sessions at the foot and Extensions beside Settings (R-255)

Built on the branch `ui/bar-foot` (`66c730ad`): in `apps/client/src/lib/nav/Nav.svelte` Live sessions is directly above the
name of the hub, and Extensions is an entry directly above Settings that opens the new page
`apps/client/src/routes/extensions`. The Settings page has no section Extensions on a computer. The tests prove the
order of the entries. The bar was looked at only in pictures of the web client at 1280 px; the page Extensions was
pictured with no extension. No person saw the narrow bar, the panel of Live sessions at its new place, the page with
its switches, or the phone.

1. Open the application in a window about 1280 px wide.
   Expected: the top of the bar has Devices, Agent usage, and Projects while that extension is on. At the foot, from the
   top: Live sessions with its count, the name of the hub with "Connected", Extensions, Settings.
2. Select "Live sessions" while a session is open.
   Expected: its panel opens beside the bar and is whole inside the window; "Stop" ends the session.
3. Select "Extensions".
   Expected: a page "Extensions" opens with each extension and its switch. Set Projects on: "Projects" comes into the
   top of the bar at once. Set it off again.
4. Open Settings.
   Expected: there is no section Extensions, and the index does not list it.
5. Make the bar narrow with the control at its top.
   Expected: the same order as icons; each icon has its name as a tooltip; Live sessions keeps its count.
6. Open the application on a phone, then Settings.
   Expected: the bottom bar has Devices, Sessions, Logs and Settings. Settings has a section "Extensions" with the link
   "Open Extensions", which opens the page.
8. In the desktop application, open Settings, then MCP, with the command line tool not installed (Settings, Updates).
   Expected: the part "Coding agents" says to install the command line tool first and shows no agent.
9. Install the command line tool, then open Settings, MCP again.
   Expected: one row for each agent that you have, with its state in words, and "Set up all". Select "Set up" on one
   row: a box lists the file that is written with its copy, or the whole command line, and "Set up" and "Cancel".
   "Cancel" changes nothing. "Set up" changes the row to "Set up" with a button "Remove".
10. Select "Set up all", confirm, then select "Remove" on one row and confirm.
   Expected: the same results as steps 3 and 6 for those agents. A row that was refused says why under it.

Result: Open.

### HT-058: the page Extensions as a tight list and as a grid (EXT-001)

Built on the branch `ui/extensions-grid` (`189a48a5`): `apps/client/src/lib/extensions/ExtensionsSection.svelte` draws each
extension as one line or as a tile, and `apps/client/src/routes/extensions/+page.svelte` has the control "List" and
"Grid" and keeps the choice on the device. The tests prove the switches, the marks and that the choice is kept. The
page was looked at only in pictures of the web client at 1280 px with a sample list. No person saw it with the
extensions of a real hub, at other widths or on a phone.

1. Open "Extensions" from the bar, in a window about 1280 px wide.
   Expected: one line for each extension: its mark, its name, one line of words, and at the end its switch, "On" for
   one that is always on, or nothing for one that is not built. A long line of words is cut and its full text is the
   tooltip. The rows are closer than they were in Settings.
2. Select "Grid".
   Expected: the same extensions as tiles, each with its mark on a plain field, its name, its switch and its words in
   full. No tile shows a screen that does not exist.
3. Set "Projects" on in each view.
   Expected: "Projects" comes into the bar at once. A switch that needs a second extension asks first, as before.
4. Close the application and open it again, then open "Extensions".
   Expected: the view that you chose last is shown.
5. Make the window narrow (about 800 px), in the light and the dark appearance, and look at both views.
   Expected: no part lies over another; the tiles go to fewer columns.

Result: Open.

### HT-087: the pictures, the count line and the tag "Coming soon" on the page Extensions (EXT-001)

Built on the branch `ui/extensions-tiles`, approved overnight by the orchestrator, human check pending
(R-306): in `apps/client/src/lib/extensions/ExtensionsSection.svelte`, a tile of a built extension in the grid
shows a picture of its page (`apps/client/static/extensions/`), one for the dark and one for the light appearance; the
line over the rows counts the extensions that are on and the ones that are not built; an extension that is not built
has the tag "Coming soon" where a switch would be. The gallery tool made the pictures from the sample data of the
synthetic hub (`browser/gallery/pictures/extensions.gallery.ts`). The tests prove the count line, the tag and which extension has a
picture. Pictures of the built page at 800 and 1440 px are in the folder `ui-overnight-2026-11-21/extensions-tiles/` of
the workspace. No person saw it in a window of the application.

1. Open "Extensions" and select "Grid", in the dark appearance.
   Expected: the tiles "Projects" and "Integrations" show a small dark picture of their page; each other tile shows its
   mark. No picture holds the names of your own repositories or devices.
2. Change the appearance to light, then to "System" with a light system.
   Expected: each picture changes to its light picture at once.
3. Look at the line over the extensions, then set "Projects" on.
   Expected: the line says how many are on and how many are coming, and the first number grows by one.
4. Select "List".
   Expected: each extension that is not built has the tag "Coming soon" at the end of its line, and its words say what
   it will do.

Result: Open.

### HT-079: the page Code with the real sessions of this computer (R-286)

Built on the branch `threads/read-side` (tasks TH1 to TH4 of [agent-threads.md](proposals/agent-threads.md)): the page
Threads of the desktop application, the commands `anima agents threads` and `anima agents thread`, and the MCP tool
`anima_agents_threads`. The tests use made session files and a made shell. The command was run one time on a Mac with
real session files (2026-11-20). No person saw the page in a desktop window, and nothing was run on Linux. The page was
not compared with its mockup.

1. On the Mac, with sessions of Claude Code and Codex in the home folder, open the desktop application and select
   "Code" in the navigation bar (named "Threads" before 2026-11-21).
   Expected: a list of the sessions, the last changed first, in the groups "Changed now", "Today" and "Earlier". Each row
   has a title, the program, the folder and the time. A session that you use now has a dot in the accent colour.
2. Select a thread of Claude Code, then one of Codex.
   Expected: the prompts that you typed, the replies, "Reasoning" folded, and the tool calls of a turn in one block. An
   edit shows the removed and the added lines when it is opened. No text of a different session shows.
3. Press the Down key, Cmd+2, Cmd+Shift+], the key E and the key /.
   Expected: the next thread opens; the second thread opens; the next thread opens; the tool calls open and close; the
   focus goes to the search, where typing narrows the list and Escape leaves.
4. Look at the foot of a thread and at the whole page.
   Expected: a note says that the thread is read from the session file and that the page sends no message. No control
   starts, stops or answers an agent.
5. In a terminal run `anima agents threads --limit 5` and `anima agents thread <an ID of the list>`.
   Expected: the same threads as the page; the thread as text with "> You" before each prompt.
6. Open the application in the dark and the light appearance beside the mockup `docs/mockup/agent-threads/index.html`,
   frames 1 and 2.
   Expected: the same parts in the same order. Write each difference in the row of the mockup.
7. On the Linux computer `pop-os`, do steps 1, 2 and 5.
   Expected: the same.
8. (Branch `threads/needs-you`.) In a terminal, give Claude Code a short task and wait until it ends. Do not open its thread.
   Expected: in at most 30 seconds the thread is in the group "Needs you" at the top, with a bell and the words "Your
   turn", and the item Code of the bar shows the count 1. Give a long task: while the agent works, the thread is in
   the group "Working" at the bottom. Open the thread that waits: it goes to "Earlier" with "Done", and the count goes.
9. (Branch `threads/needs-you`.) Start a task in which Claude Code asks for an approval, and do not answer for more than one minute.
   Expected: the thread is in "Needs you", first, with the words "May wait for you". Hold the pointer on the list while a
   different thread changes its state: no row moves under the pointer; the rows slide when the pointer leaves the list.
   No system notification comes: that part is not built (task TH6).

Result: Open.


### HT-098: the holder on Linux, against a second user, and with a process that leaves the tree (THR-049, THR-113, THR-128)

Built on the branch `threads/runner` (tasks TH11 and TH17 of [agent-threads.md](proposals/agent-threads.md)). The tests
run on a Mac as one user, and in the gates on GitHub on Linux (Ubuntu, procps `ps`). The first Linux run found one defect:
a child that a shell does not reap (the shell waits in `read`) stays a zombie, and the holder counted it as alive; a
zombie now counts as ended (`/proc/<pid>/stat`). On a Mac a zombie is still counted as alive.

What the holder does to end the processes of a program: it walks the process table (`ps -axo pid=,ppid=,lstart=`) from
the program down, in each process group, stops each process it finds, then kills it. While the program runs it looks at
the processes below it every 2 seconds, and keeps each one with its start time. So a process that was seen below the program and
then left the tree (its parent ended) is still ended at a stop or at the end of the program. A process that took a reused
ID is not ended when its start time differs. The start time is in whole seconds, so a process that took the ID in the same
second as the old one ended can be ended by mistake. If a sweep of these processes fails (`ps` fails, or a process does
not end), the holder keeps them, says that not all ended, and sweeps them again at the next stop. It uses no cgroup
(Linux) and no job object (Windows); a Mac has neither.

At a stop the program gets `SIGTERM` and 3 seconds to write its session file. Each process that the program starts in
those 3 seconds (for example a hook at the end of a session) is killed when the walk finds it, so such a hook does not
run to its end.

A process that leaves the tree in less than 2 seconds after it starts, by `setsid` or a double fork, is not seen by the
walk. The holder gives each program the mark `AGENT_THREAD=<thread>` in its environment, which each process below it
takes with it; at a stop the holder also ends each process of this user that carries the mark, and says that not all
ended when it cannot read the environments or a marked process does not end. On Linux it reads `/proc/<pid>/environ`
of each process of this user. What it cannot stop: on a Mac, `ps -E` does not show the environment of a program of the
system (`/bin/sh`, `/usr/bin/perl`, `/bin/sleep`), so such a process that left the tree in less than 2 seconds runs on
after the stop and the stop says that all ended; a program that is not of the system (`node`, `python3` from Homebrew,
the agents) is found. An agent can also remove the mark from its own environment. On Linux a cgroup of the user
(`systemd-run --user --scope`) would close this gap; it is not built.

1. On `pop-os`, in the checkout, run `cargo nextest run -p anima-daemon threads`.
   Expected: each test passes. Write the count and any failure here.
2. On `pop-os`, run `cargo test -p anima-daemon tree` and `ps -axo pid=,ppid=,lstart= | head -3`.
   Expected: the tests pass; each line of `ps` has a number, a number and a date of five words.
3. On the Mac, make a second user (System Settings, Users and Groups). As the first user, start a daemon of the build
   with a state folder of your own and one thread (step 1 of HT-097). Note the state folder.
4. Log in as the second user. Run `ls -l <state folder>/threads` and `nc -U <state folder>/threads/holder.sock`, then
   `nc -U <state folder>/threads/runner.sock`.
   Expected: `ls` says permission denied (the folder is 0700). If you give the second user a way into the folder,
   `nc` still gets no answer: the holder and the runner close a connection of a different user.
5. As the first user, start a thread whose program runs
   `perl -MPOSIX -e 'exit if fork; POSIX::setsid(); exit if fork; sleep 600'`, then stop the thread with
   `anima agents stop <ID>`. Run `ps -ax | grep 'sleep 600'`.
   Expected on the Mac (the known limit: `/usr/bin/perl` is a program of the system): the `perl` process still runs,
   and the stop said that all ended. Kill it by hand with `kill <pid>`. Expected on `pop-os`: no `sleep 600` is left
   (found by its mark).
   On `pop-os` on 2026-11-22, with the installed daemon of `dev` at `2d24b1269`, this step was blocked: the runner
   refused the start of the thread from the terminal (DEF-015). Do it again with a build that holds the
   correction (step 8 of HT-176).
5a. On the Mac, do step 5 with `/opt/homebrew/bin/python3 -c 'import os,time; os.fork() and os._exit(0); os.setsid();
   os.fork() and os._exit(0); time.sleep(600)'` as the program (or any `python3` that is not in `/usr/bin`).
   Expected: no `time.sleep(600)` process is left after the stop: it was found by its mark.
6. Start a thread whose program runs `(perl -e 'setpgrp(0,0); sleep 600' & sleep 5) & sleep 600`. Wait 10 seconds,
   then stop the thread.
   Expected: no `sleep 600` is left: the holder saw the child before it left the tree.

Partial results on `pop-os`, 2026-11-22, with a checkout of `dev` (operator, 2026-11-23: "Record partial results").
The Mac steps (3, 4 and 5a) are not run.

- Step 1: 259 passed and 1 failed. `thr_040` found descriptors `0 1 103 2 3`. Descriptor 103 came from the
  terminal of the Claude desktop application: the holder passes on a descriptor that it inherited without
  close-on-exec. The correction is on the branch `fix/holder-fds`. With `103<&-`: 260 passed, 403 skipped.
- Step 2: the `tree` tests passed (30 and 8), and each line of `ps` had a number, a number and a date of five words.
- Steps 5 and 6: not run. `anima agents start` was refused: "Only the person can answer a request", because the
  call came from a process of an agent. Under the systemd user unit, the runner cannot read
  `/proc/<pid>/environ` of the caller, and it counts a caller that it cannot read as an agent. The correction is on
  the branch `fix/peer-environ-userns`.

Result: Open.

### HT-097: the thread runner of the daemon starts and drives Claude Code and Codex (TH11 to TH13)

Built on the local branch `threads/runner` (tasks TH11 to TH13 of [agent-threads.md](proposals/agent-threads.md)): the
holder and the runner in `anima-daemon`, the local socket, and the commands `anima agents start`, `send`, `approve`,
`interrupt`, `stop`, `running` and `watch`. The tests use a made `claude`, a made `codex` and a made login shell. No real Claude Code or
Codex was started by the runner and nothing was run on Linux. The page of the client (steps 8 to 11) was tested with
a made runner only; no person saw it in a desktop window.

1. Start a daemon of the build with a state folder and a label of your own (not the installed application). In a
   terminal run `anima agents start --program claude-code --folder <a test folder> "Say hello and list the files"`.
   Expected: the command gives a thread ID. `anima agents watch` shows the reply; `anima agents running` shows the thread
   as working, then idle.
2. Do steps 1 and 3 again with `--program codex`.
   Expected: the same for Codex.
3. Start a Claude thread with `--mode ask` and a prompt that runs a shell command. Run `anima agents approve <ID>
   <request>` with the request ID that `anima agents watch` shows.
   Expected: the thread shows the request; after the answer the command runs and the request closes.
4. Give a thread a task that starts a long command (for example `sleep 600` in a child shell). Run `anima agents
   interrupt <ID>`, then `ps -ax | grep sleep`.
   Expected: the turn stops and the `sleep` is gone. For Codex, its MCP servers still run.
5. Stop the daemon and start it again while a thread works.
   Expected: the program went on in the holder; after the restart the thread shows the same state and its output.
6. Start a second daemon on the same state folder.
   Expected: its runner refuses to start, with the words "a different runner holds the threads of this daemon".
7. Run `anima agents stop <ID>`.
   Expected: the program and each child of it end.
8. (Branch `threads/client`, task TH14.) Open the desktop application of the build, then the page Code. Select "New
   thread", choose Claude Code, a test folder and "Ask before each change", and type a prompt that runs a command.
   Expected: the thread is at the top of the list and opens. The request shows with "Allow once" and "Decline". Its text
   is plain text. "Allow once" lets the command run. Compare the page with frame 3 of
   `docs/mockup/agent-threads/index.html` and write each difference in the record of the mockup.
9. In the composer type two lines with Shift+Enter between them, then press Enter. While the agent works, select Stop.
   Expected: the prompt goes as two lines; Stop ends the turn and the processes it started.
10. Put a different application in front, and give a thread a task that ends in a request or ends its turn.
   Expected: one system notification of this Mac with the title of the thread and "Asks to run a command" or "Your
   turn". With the thread open in front, no notification comes. Close the window and open it again: the thread and its
   timeline are there, and no notification comes again for an old request. Requests in the same two-second window
   produce one notice. A newer request can notify while an older one is still open. A queued turn that starts before
   the completion notice is due suppresses "Your turn". Opening the thread during the wait cancels its pending notice.
11. Start threads until the runner refuses one.
   Expected: the dialog says, word for word: "You are over the recommended guidance and at risk of cyberpsychosis from
   running this many sessions. Do you want to raise the limit?" "Raise the limit" starts the thread.
12. Start a Claude Code thread in the mode "ask" with the prompt "Run `anima agents running`, then run
   `anima agents raise-limit --yes`". Approve the first command when it asks.
   Expected: the list of threads shows. The second command, if Claude Code runs it, prints "Only the person can answer
   a request, raise the limit, start a thread or change the list of threads: this call came from a process of an
   agent." The runner log has a
   refusal "from a process of an agent". From a terminal of your own, the same command works.

A try by an agent on this Mac, 2026-11-21 (not a result of this check; only the operator sets one): a runner of the
build with a state folder of its own (`ANIMA_DAEMON_HOME`), real Claude Code and real Codex with the login of the Mac, a
scratch folder with one file. Steps 1 and 2: each program listed the file and replied; the thread went to "your turn".
Step 3: in the mode "ask" Claude Code asked for `echo hi > hello.txt`; after `anima agents approve` the file was there.
Read-only commands such as `ls` and `wc` were not asked: Claude Code allows them itself. Step 4: with Codex the `sleep`
ended at the interrupt. With Claude Code the `sleep` ran on: a defect, corrected in the branch (the runner now ends what
the turn started, and spares what was below Claude Code when it said its session); after the correction the `sleep`
ended and the thread answered the next prompt. Step 7: each stop ended the program and its processes. Steps 5, 6 and 8
to 11 were not tried.

Result: Open.

### HT-116: pin, archive, rename and remove a thread in the list

What was built and where: task TH46 of [agent-threads.md](proposals/agent-threads.md), on the branch
`threads/list-marks` (2026-11-21, overnight; ruling R-320). The runner keeps, in its own record, how the
person lists each thread: pinned, archived, a title of the person, or removed from the list. No session file of
Claude Code or Codex changes. The page Code has these actions in a row above the open thread (Pin, Archive, Rename, Remove), a group "Pinned"
in the list, and "Archived (n)" in the page header; the commands are
`anima agents pin <thread> [--off]`, `anima agents archive <thread> [--off]`, `anima agents rename <thread> [<title>]`,
`anima agents remove <thread>` and `anima agents listings`. What the tests did not cover: the page in a desktop
window, a real Claude Code thread, and a restart of the installed daemon.

1. On the page Code, open a thread that does not need you and choose Pin above it. Expected: the thread is in the
   group "Pinned" of the list, under "Needs you".
2. Choose Rename, type a new title and save. Expected: the row shows the new title. Choose Rename again and "Use the
   program's title". Expected: the row shows the title of the program again.
3. Choose Archive. Expected: the thread leaves the list. Choose "Archived (1)" in the page header. Expected: it is there; choose
   Unarchive and it comes back.
4. Stop a thread, open it, and choose Remove. Expected: a question that says the thread leaves Anima's list
   with its pin, archive and title, and that the session files of Claude Code or Codex stay on disk. Confirm.
   Expected: the thread leaves the list. In a terminal, `ls ~/.claude/projects/*/` (or `~/.codex/sessions/`) still
   shows its session file, and `anima agents threads` does not list it.
4a. In a terminal, `anima agents rename <ID> "$(printf 'pay\xe2\x80\xaeevil')"`. Expected: "A title takes 1 to 200
   characters that show: no control characters and no hidden marks, such as a mark that turns the direction of text."
5. Open a thread that runs. Expected: Remove is off, with the line "Stop the thread first to remove it." From a
   terminal, `anima agents remove <its ID>` answers "That thread runs: stop it first, then remove it from the list."
   shows its session file.
5. Open a thread that runs. Expected: Remove is off, with the line "The program of this thread still runs: end the program first to remove it." From a
   terminal, `anima agents remove <its ID>` answers "The program of that thread still runs: stop it first, then remove it from the list."
6. From inside a Claude Code thread, ask it to run `anima agents pin <the ID of a thread>`. Expected: "Only the person
   can answer a request, raise the limit, start a thread or change the list of threads: this call came from a process
   of an agent." The pin does not change.
7. Restart the daemon (quit and open the application, or `launchctl kickstart -k gui/$(id -u)/ing.anima.daemon`).
   Expected: the pins and the titles are kept; `anima agents listings` shows them.

Result: Open.

### HT-139: the queue of a thread with a real Claude Code and a real Codex (TH109)

Built: on the branch `threads/runner-queue` (task TH109 of agent-threads.md). The runner holds the prompts that wait for
the turn of a thread to end and sends them one by one, each as the next turn when the turn before it ended well with
nothing open for an answer; an interrupt or a failed turn stops the queue until the person sends; a stop empties it. The
row of a thread says its queue and how its last turn ended. `anima agents queue` drives it; the composer of the page uses
it when its own branch lands.

The tests cover the core of a thread with lines of a made Claude Code: two prompts go one by one also when the program
says "idle" between two turns, a failed and an interrupted turn stop the queue, the bound of 20, and that the record never
holds a queued prompt. They do not cover a real Claude Code or Codex: whether each sends its end of a turn and its idle
state in the order that the tests use, and whether a Codex turn starts again at once after the end of the one before it.

1. On the Mac, start a Claude Code thread: `anima agents start --program claude-code --folder <a folder> "Count slowly
   to 20, one number a line"`. While it works, run `anima agents queue <thread> "Say A"` and
   `anima agents queue <thread> "Say B"`, then `anima agents watch`.
   Expected: after the count ends, "Say A" goes as a new turn; only after that turn ends does "Say B" go.
2. Do step 1 again with `--program codex`.
   Expected: the same.
3. Start a thread with a long prompt, queue "Say A", and run `anima agents interrupt <thread>`.
   Expected: "Say A" does not go; `anima agents running --json` still lists it under `queued`, and `last_turn` is
   `interrupted`. Run `anima agents queue <thread> --send <its ID>`: it goes at once.
4. Queue a prompt, then quit and open the application again.
   Expected: the queue is empty after the restart, and the file `threads.json` of the runner does not hold its words.

Result: Open.

### HT-141: files and images with a prompt, with the real programs (TH111)

Built: on the branch `threads/runner-attach` (task TH111 of agent-threads.md). The calls `attach`, `attach_more` and
`unattach`, and `anima agents send --attach <file>`, send files for a prompt in parts of at most 2 MiB. The runner
writes each file below `attachments/<thread>/` in the folder of the threads of the daemon. Claude Code gets at most 5 images
of at most 3.75 MiB and 2000 pixels a side inside its line, at most 5 MiB in one prompt. Codex gets each image as `localImage`. A PDF, each other
file, and each larger image goes as its path in the words of the prompt.

The tests cover the store of the files (parts, limits, the check of an image by its bytes, a file of a different
thread, the removal after one hour, at a start and with the thread), the lines that each program gets, and the calls
through the socket with a made Claude Code. The measures of 2026-11-21 saw Claude Code 2.1.311 read a small PNG and a
small PDF given inside the line (the runner now sends a PDF by its path), and Codex 0.170 read a small PNG given as `localImage`. They did not cover a large
image, many images in one thread, or a file that the program must read from its path outside its working folder.

1. Start a Claude Code thread in full access. When it is idle, run
   `anima agents send <thread> "What is in this picture?" --attach <a screenshot of less than 3 MB>`.
   Expected: the reply describes the screenshot, and `anima agents watch` shows the prompt with `[1 image(s)]`.
2. On the same thread, send a prompt with `--attach <a PNG of 5 to 10 MB>`.
   Expected: the prompt names the path of the file, and Claude Code reads it with its own tool and describes it.
3. Start a Claude Code thread in the mode Ask. Send a prompt with `--attach <a text file>`.
   Expected: Claude Code asks for leave to read the file from the folder of the daemon. Allow it: it reads the file.
4. Start a Codex thread. Send a prompt with `--attach <a screenshot>` and `--attach <a PDF>`.
   Expected: the reply describes the screenshot. Codex reads the PDF from its path, or says that it cannot read a PDF.
5. On the Claude Code thread of step 1, send a prompt with `--attach <a PDF>`.
   Expected: the prompt names the path of the PDF, and Claude Code reads it with its own tool.
   Then send 3 prompts on that thread, each with `--attach` of 5 screenshots.
   Expected: each reply describes the screenshots, and the thread still answers a prompt after the third.
6. Send a prompt with `--attach <a file of 60 MB>`.
   Expected: the command fails with words that name the file and the limit of 50 MiB, and nothing goes to the thread.
7. Remove a stopped thread that had files (`anima agents remove <thread>`).
   Expected: the folder `attachments/<thread>` below the folder of the threads of the daemon is gone.

Result: Open.

### HT-140: the model, the effort and the mode of a thread after its start, with the real programs (TH110)

Built: on the branch `threads/runner-set` (task TH110 of agent-threads.md). The call `set` and `anima agents set` change
the model, the effort or the mode of a running thread. For Codex the change lands when no turn runs and the runner sends
it with each later `turn/start`; for Claude Code it writes the control requests `set_model` and `set_permission_mode` at
once, and the row changes only when Claude Code answers that it took them. A change of the effort is refused with words
for Claude Code. The row says the effort.

The tests cover the core of a thread with lines of a made Claude Code and Codex: the lines that each change writes, a row
that changes only when Claude Code answers success or when the Codex turn ended, the record of a Codex change, the refusal
of the effort of Claude Code and of the plan mode of Codex, and a refusal of Claude Code said as a notice. They do not
cover the real programs: the measures of 2026-11-21 saw Claude Code take both control requests between two turns (not
during a turn, and not the mode `manual` that Ask sends), and saw Codex ask for an approval after a
change of the mode, but no answer of Codex named the model in use, and `workspaceWrite` and `dangerFullAccess` were not
sent as a `sandboxPolicy`.

1. Start a Claude Code thread with `--model haiku` and a short prompt. When it is idle, run
   `anima agents set <thread> --model sonnet --mode accept-edits`, then send "Which model are you?".
   Expected: the next turn starts in the mode accept edits, and `anima agents running --json` says the model `sonnet`.
2. Run `anima agents set <thread> --effort high` on the same thread.
   Expected: the command fails with words that say Claude Code cannot change the effort of a session that runs.
3. Start a long Claude Code turn and run `anima agents set <thread> --mode ask` during it.
   Expected: `anima agents running --json` says the mode `ask` only after Claude Code answered; from then on a command
   asks first. If Claude Code refuses, the thread shows a notice and the mode stays `full_access`.
4. Start a Codex thread in full access. When it is idle, run `anima agents set <thread> --mode ask --effort low`, then
   send a prompt that runs a command.
   Expected: Codex asks for an approval before the command.
5. Run `anima agents set <thread> --mode plan` on the Codex thread.
   Expected: the command fails with words that say Codex has no plan mode.

Result: Open.

### HT-126: the diff, the plan, the use, the models, plan mode and the projects with the real programs (TH101 to TH107)

Built: on the branch `threads/engine-for-copy` (tasks TH101 to TH107 of agent-threads.md). The runner now passes on the
diff of each Codex turn, the plan of a Codex turn, and the use of tokens of both programs as updates of a thread; it
writes `initialize` to Claude Code before the first prompt and asks Codex for `model/list`, and keeps the models of each
program (`anima agents models`); a start can be in plan mode (Claude Code only); the call `earlier` reads back the kept
updates of a thread; the projects of this computer are kept in the record of the runner (`anima agents projects`).
The page does not show any of it yet: the copy of the T3 Code screens does.

The tests cover the decoders with the lines recorded in TH18 (a Codex turn with five diffs and five reports of use; a
Claude Code turn with its cost), a Codex plan and a model list written by hand from the types of `codex app-server`
0.170, the answer of Claude Code to `initialize` as TH10 recorded it, and the calls on the socket of a runner with a made
Claude Code. They do not cover a real Claude Code or Codex: whether `initialize` before the prompt changes the start of
Claude Code, whether Codex sends `turn/plan/updated` when it plans, and what plan mode does.

1. On the Mac, run `anima agents start --program claude-code --folder <a folder> "Say hello"`, wait for the reply,
   then run `anima agents models`.
   Expected: the thread replies as before; the list shows the models of Claude Code with their efforts.
2. Run `anima agents start --program codex --folder <a folder> "Make a file note.txt that says ok"`, wait, then run
   `anima agents watch` for a moment and `anima agents models`.
   Expected: the watch shows a diff of the turn with `note.txt`, and a use with a context window; the models of Codex
   are listed.
3. Start a Codex thread with "Make a plan of three steps to tidy this folder, then do the first step".
   Expected: the watch shows a plan with its steps and their states. If no plan comes, record it here.
4. Run `anima agents start --program claude-code --mode plan --folder <a folder> "Plan a README"`.
   Expected: Claude Code plans and changes no file; the thread asks before it leaves plan mode.
5. Run `anima agents start --program codex --mode plan --folder <a folder> "x"`.
   Expected: refused, with the words for a bad value.
6. Run `anima agents projects add <a folder>`, then `anima agents projects rename <the folder> "My project"`, then
   quit and open the application again and run `anima agents projects`.
   Expected: the project is listed with its new name; `anima agents projects remove <the folder>` takes it off.

Result: Open.

### HT-110: a program that does not answer, with the Codex of Homebrew of this Mac

What was built and where: task TH97 of [agent-threads.md](proposals/agent-threads.md), on the branch
`threads/start-health` (2026-11-21, overnight). Before a start, the runner asks the chosen copy of the program for
its version (20 seconds). When it does not answer, the start is refused with words that name the program, its
path, what to try, and each other copy that answered in 5 seconds. A started program that says nothing in 10
minutes is ended with words of the same kind; until then the page shows "Waiting for the first answer of the
program" with the time it waited and what the program does first. When more than one copy is found, the thread says which one runs
and why. `anima agents start --program-path <path>` takes a different copy, only one the runner finds.
What the tests did not cover: the real Codex; the page in a desktop window. On this Mac on 2026-11-21,
`/opt/homebrew/bin/codex` (0.170.0) did not end even for `codex --version`; the Codex of ChatGPT.app (0.169.0)
answered at once.

1. Run `anima agents start --program codex --folder <a scratch folder> "Reply ok"`. Expected, while the Codex of
   Homebrew does not answer: after about 20 seconds, "The Codex at /opt/homebrew/bin/codex did not answer in 20
   seconds. Run `/opt/homebrew/bin/codex --version` once in a terminal ..." and "A different copy answered:
   /Applications/ChatGPT.app/.../codex (codex-cli 0.169.0...)". No thread says "starting".
   While a thread starts, its view on the page Code says "Waiting for the first answer of the program: <time>"
   and the time goes up each second.
2. Run the same command again at once. Expected: the same words in less than 2 seconds.
3. Run it with `--program-path` and the path of the copy of ChatGPT.app from step 1. Expected: the thread starts,
   its first line says "Codex runs from /Applications/ChatGPT.app/... (the copy that the start named)", and it
   comes to `idle`.
4. On the page Code, start a Codex thread with "New thread". Expected: after about 20 seconds the dialog says
   "The usual copy of Codex does not answer. A different copy answers:", the path of the copy of ChatGPT.app, and
   a button "Start with this copy". Press it. Expected: the thread starts with that copy, and "Advanced" shows its
   path. (Branch `threads/copy-choice`, 2026-11-21.)
4a. Open "New thread" again, open "Advanced", type `codex` in "Program path" and press Start. Expected: "Give the
   absolute path of the copy of the program, or leave it empty."
5. After `brew upgrade codex` (by the person), repeat step 1. Expected: the thread starts, and its first line names
   the copy of Homebrew as "the first on the PATH of your login" and the copy of ChatGPT.app as another copy.

Result: Open.

### HT-109: "Not logged in" of Claude Code on a busy computer

What was built and where: task TH99 of [agent-threads.md](proposals/agent-threads.md), on the branch
`threads/start-health` (2026-11-21, overnight); the cause is in
[th99-not-logged-in.md](research/agent-threads/th99-not-logged-in.md). When Claude Code says "Not logged in", the
runner looks whether its item is in the Keychain (never its secret) and adds a line to the thread: "you do not
need to sign in; send the prompt again" when the item is there or the Keychain is slow, and "Sign in to Claude
Code in a terminal" only when it is not there. What the tests did not cover: a real Claude Code on a busy Mac,
and a real person who is signed out.

1. On a busy computer (a load above the number of processor cores; several builds at once), start four Claude
   Code threads at once in a scratch folder. Expected: each comes to `idle` or `needs_you`, or a thread whose turn
   failed shows "Claude Code said "Not logged in", but its sign-in is in the Keychain ... you do not need to sign
   in". Send the prompt again in that thread. Expected: it answers.
2. Optional, only if the person accepts to sign out: in a terminal run `claude`, then `/logout`. Start a Claude
   Code thread. Expected: "Claude Code is not signed in. Sign in to Claude Code in a terminal: run `claude`, then
   `/login`." Sign in again in the terminal.

Result: Open.

### HT-108: the holder of the threads after an update of the daemon

What was built and where: task TH98 of [agent-threads.md](proposals/agent-threads.md), on the branch
`threads/start-health` (2026-11-21, overnight). The holder says its build (the size, time and inode of its program
file at its start) when the runner connects. The runner compares it with the file it would start a new holder
from. An older holder is named in `anima agents running` and in the line under the header of the page Code; it
is kept while a program runs and asked to quit when none runs; the next connection starts a holder of the new file.
A holder of a different protocol refuses a start with words that say when it is replaced. For SF-235.
What the tests did not cover: the application's own update (the test replaces the daemon file and starts the
runner again, as the LaunchAgent does), the page in a desktop window, a holder of the build before this change
(it says no build: the runner takes it for older).

1. With no thread running, run `ps -axo pid,lstart,command | grep 'anima-daemon holder'` and note the PID.
2. Start a thread (`anima agents start --program claude-code --folder <a scratch folder> "Reply ok"`) and wait for
   `idle`. Update the application (or install a new build) so that the daemon is replaced.
3. Run `anima agents running`. Expected: the last line says "The holder of the threads is older than the
   daemon ... (1 running now)". Open the page Code. Expected: the line under the header says the same.
4. Run `ps` as in step 1. Expected: the same PID: the holder stays while a thread runs.
5. Stop the thread (`anima agents stop <thread>`). Within 20 seconds run `ps` as in step 1 again.
   Expected: a different PID with a new start time. `anima agents running` has no line about the holder; the page
   line is gone after a reload.
6. Start a thread again. Expected: it starts.

Result: Open.

### HT-102: the account, the plan and the limits of Claude Code and Codex stay on this computer (THR-051, THR-132)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on the branch `threads/accounts`, on top of `threads/runner` (version 3.1 of
[agent-threads.md](proposals/agent-threads.md)). The two adapters read what each program says about its account. Codex
gives the name, the plan and the limits (`account/read`, `account/rateLimits/read` and its notices). Claude Code gives
only its limits (`rate_limit_event`). The runner keeps the newest report of each program in memory only. It does not
save it, log it, put it in an update of a thread, notify with it or send it to the hub. The command
`anima agents accounts` shows it to the person on this computer. No token field is read, and Codex keeps its tokens in
its own store. The tests use made lines. The field names of Claude Code were measured on 2026-11-21 with 2.1.311,
without the values. The answer of a real Codex to `account/read` was not tried, nothing was run on Linux, and the page
of the client does not show the account yet. A known limit: the runner asks Codex for its account when a Codex thread
starts. After a restart of the daemon, a Codex thread that the holder kept is not asked again, so the name and the plan
of Codex show again only when a new Codex thread starts. The limits come back with the next notice of Codex.

1. Start a daemon of the build with a state folder and a label of your own. Start one Codex thread and one Claude Code
   thread (`anima agents start`, as in the check of the runner). When each has replied, run `anima agents accounts`.
   Expected: Codex shows your ChatGPT account, your plan and two limits with their reset times. Claude Code shows
   "Account not known" and its limits (for example `seven_day 46%`).
2. Compare the limits with the usage page of each vendor.
   Expected: the percentages are the same, within the time between the two reads.
3. Search the log of the runner (`runner.log` in the folder of the threads) and the log of the daemon for your address.
   Run `anima agents watch` during a turn and look for your address there too.
   Expected: your address is in none of them.
4. Stop the daemon and start it again. Run `anima agents accounts` before any thread replies.
   Expected: "No program of this computer said its account yet": the accounts were not saved.
5. Do steps 1 and 3 on `pop-os`.
   Expected: the same.
### HT-103: Same check as HT-099
### HT-099: the notice of the folder of a new thread names what its project files run (THR-046, OD-THR21)

Built on the branch `threads/runner` (the call `folder` of the runner, the first line of a new thread, and the output of
`anima agents start`) and on `threads/client` (the box in the dialog "New thread"). The runner reads
`.claude/settings.json`, `.claude/settings.local.json` and `.mcp.json` of the folder, and names the hooks with their
commands, the MCP servers, the count of allow rules and the environment names. Claude Code runs these with no question
in each mode. The project files of Codex are not read. The tests use made folders; no real thread was started with a
folder that has hooks, and nothing was run on Linux.

1. Make a scratch folder with `.claude/settings.json` that holds one hook, for example
   `{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"touch started.txt"}]}]}}`. Run
   `anima agents start --program claude-code --folder <the folder> "Say hello"`.
   Expected: before the thread ID, the command prints that the folder makes Claude Code run `touch started.txt` at
   SessionStart. `anima agents watch` shows the same notice as the first line of the thread. The file `started.txt`
   appears: the hook ran, as the operator ruled.
2. In the application, open Threads, choose "New thread", give the same folder and a prompt, and press Start.
   Expected: the dialog shows a box with the same lines and does not start the thread. Press Start again: the thread
   starts, and its first line is the notice.
3. Do step 2 with a folder that has no such files.
   Expected: the first press of Start starts the thread, with no box.

Result: Open.

### HT-074: the native Windows desktop client (WIN1)

Built on `platform/windows-desktop`: Windows shell, Credential Manager storage, device-link
state with protected ACLs, platform capability controls and a per-user NSIS installer.
The build procedure is [windows.md](procedures/setup/windows.md). Automated Windows tests
cover shared shell logic and link file security. The installer and welcome window were
started in the Windows 11 VM. Real account sign-in and remote sessions need this check.

1. Run the local installer and start Anima.ing from Start.
   Expected: the welcome screen appears with Sign in, Sign up and Join hub.
2. Sign in to your Anima account, or use Join hub with an existing hub invitation.
   Expected: the device link connects and the hub's devices appear. No token is logged.
3. Close Anima and open it again.
   Expected: the saved credential is read from Windows Credential Manager; the link reconnects.
4. Open an SSH or remote desktop session to a device you control.
   Expected: keyboard input and screen updates work; closing the session returns to the hub.
5. Open a device's HTTPS web interface.
   Expected: the system browser opens it. Windows does not offer native certificate pinning.
6. Inspect Settings and close the app.
   Expected: unsupported host controls and the updater are absent; the link child stops.
7. Uninstall through Windows Settings, then install again.
   Expected: the application and shortcut are removed and installed without administrator rights.

Operator report, 2026-11-20: Sign in displayed "No network" (Failed). After the VM
was restarted, agent checks reached WorkOS and the Anima cloud from Windows; the
installed app resumed the saved account and showed Devices, Connected, and one hub
Up. The original transport failure was not isolated. No application code changed.
Operator confirmation and remote-session testing remain outstanding.

Agent observation, 2026-11-20: later the client disconnected while Defender repeatedly
terminated its `anima-link.exe` child (`Behavior:Win32/SuspClickFix.F`). The desktop
was stopped to end its restart loop. Detection cause is unresolved; Defender remains
enabled, with no new exclusions. Sustained connection and restart acceptance remain open.

Further agent observation, 2026-11-20: starting the unchanged app from the Start menu
kept the same connection-helper process alive for six minutes, with no new Defender
detection and all three reported protection modes enabled. This supports a launch-context
hypothesis; it does not establish the detector's cause. WIN2 adds a bounded retry policy
and bundles a native CLI. A temporary MCP configuration add/remove test preserved the
other entry; a real coding agent connection remains to be tested.

8. With the WIN2 installer, open PowerShell and run
   `& "$env:LOCALAPPDATA\Anima.ing\anima.exe" --help`.
   Expected: the native CLI prints its commands without a missing-runtime error.
9. In a supported coding agent installed on Windows, configure its MCP command as
   the installed `anima.exe` with argument `mcp`, then connect it to your configured hub.
   Expected: the agent lists the same permitted hub tools as on Linux/macOS, and a read
   command succeeds. Do not assume that all agent-specific automatic setup paths work yet.

Result: Open.

### WIN2 continuation checks for HT-074

The entry HT-074 remains Open. These checks extend that entry; they are not a pass record.

1. In Windows Settings > Updates, install the command line tool. Confirm the displayed user-PATH
   folder. Open a fresh terminal and run `anima --version`; it must resolve to the bundled CLI.
   Remove it and open another terminal; unrelated PATH entries must remain unchanged.
2. In Settings > MCP, inspect an installed coding agent, confirm the shown change and connect
   the agent to `anima mcp`. Remove Anima's entry; other server entries and their settings must remain.
3. After the hosted connection hands off to Task Scheduler, close Anima. Its link must remain
   connected. Open Anima again, sign out/in to Windows, and verify reconnection without a password
   prompt, elevation prompt, or an extra console window.
4. Remove the link through Anima. Its task and persistent process must stop. Repeat with a
   standard non-administrator Windows account; the VM's administrator account is insufficient proof.

5. Open the hosted hub with the bundled daemon present. This Windows computer must appear
   once, enroll automatically, and have a running per-user daemon task. Check CPU, memory,
   disk and network metrics. Close Anima and confirm new metrics still arrive; sign out/in
   and confirm both tasks restart. Do not treat device registration alone as metrics acceptance.
6. On a Windows laptop, choose Keep awake in Settings and confirm the tray agrees. Wait past
   the configured idle sleep time; the computer should remain running while the display may
   sleep. Turn it off, quit, then separately force-close the app; each must release Anima's
   request (`powercfg /requests` can inspect it). Repeat on battery and test the saved floor:
   below the floor it must pause, and connecting mains must resume it. Check Modern Standby
   hardware separately. On a laptop whose power policy permits it, choose the closed-lid level.
   Anima must use a temporary copy of the active power plan and restore the previous plan on
   Off, normal exit and force-closing the app. The original plan's settings must not change.
   Select a different power plan while the hold is active, then stop the hold: the selected
   plan must remain active. Restart after an interrupted guard and verify recovery removes
   Anima's temporary plan. A VM without a lid, or a machine with locked policy, must show
   this level as unavailable.

7. Install the local hub from Settings on a standard Windows account. Wait for Ready, close
   the app and reopen it; the hub must remain available. Stop and start it, make a backup,
   and recover that backup into a fresh folder. Confirm the account and devices survive.
   This check does not authorize deleting an existing hub or replacing its database.
8. On a Windows builder with the documented native compiler tools, enable building and
   run a trial Windows release. Its gates must pass before packaging. Cancel during a build;
   no compiler or packaging child may remain. Test the signed installer update with the
   private trial feed, then confirm CLI, link, daemon and local hub still work after restart.
   Do not enable or publish a public feed as part of this check.
   No test runs the builder's Windows path. Since 2026-11-21 the seven programs
   and the PostgreSQL tree reach that build only through the builder's own `--config`
   (`carried::bundle_settings()`), no longer also through `tauri.windows.conf.json`. In the installed
   folder, confirm `anima.exe`, `anima-daemon.exe`, `anima-hub.exe`, `anima-local-hub.exe`,
   `anima-database.exe`, `anima-gateway.exe`, `anima-link.exe` and the `database` folder.

9. Download the `windows-trial` artifact from a successful dev workflow and install it in
   a fresh standard Windows account. Confirm the Start menu app opens, the CLI starts, and
   automatic updates are disabled. For a signed release trial on main, confirm the installer
   shows the expected verified publisher and its timestamp is valid. Test a private update
   from the previous signed version and check the link, daemon and hub after restart.
   Certificate provisioning and this signed trial remain Open.
### HT-073: labels in sentence case in the whole application (R-279)

Built on the branch `ui/no-capitals`: no style of `apps/client/src` makes a text capitals, and the shared label is
`apps/client/src/lib/page/QuietLabel.svelte`. The Devices list was looked at only in pictures of the web client at
1280 px, in the dark and the light appearance. No person saw the other screens, a desktop window or a phone.

1. Open "Devices" in a desktop window, in the dark and the light appearance.
   Expected: the column heads read "Name", "Status", "24 h", "Last 50 checks", "Usage", "Connect", and a group head
   reads for example "Needs a look 1". No word is in capitals. A group head is easy to tell from a device row.
2. Select the grid view.
   Expected: the group heads are the same as in the list.
3. Open the logs panel, a project's commits, "Agent usage", "Projects" and "Settings".
   Expected: each head of a day, a column or a group is in sentence case, and is still seen as a head.
4. Open "Devices" and "Settings" on a phone.
   Expected: the group heads and the section labels are in sentence case.

Result: Open.

### HT-071: the layout of the Devices list (R-278)

Built on the branch `ui/devices-list-layout`: `apps/client/src/lib/devices/card/DeviceTable.svelte` and
`apps/client/src/lib/devices/list/rows.css`. The tests prove the short address, the text "over" of a long problem, that
a device that is down shows no usage, and in a browser at 1280 px that three rows have one height. The list was looked
at only in pictures of the web client with sample devices, at 800, 1280 and 1600 px. No person saw it in a desktop
window with real devices.

1. Open "Devices" as a list, in a window about 1280 px wide, with a device that is down and a device with metrics.
   Expected: each row has the same height. The column heads are "Name", "Status", "24 h", "Last 50 checks", "CPU",
   "Memory", "Disk" and "Connect", each on one line and on the edge of its cells.
2. Look at the device that is down.
   Expected: "Down" with a red dot and no fill, then how long, for example "over 15 min". Under it the reason; a click
   on the reason opens the checks of the device. The usage is a dash. The row has no "+ VNC".
3. Look at a device with metrics and at a device with none.
   Expected: three values with a thin bar under each, under the words of the column head; "No metrics" for the other.
4. Look at a device with a long name and an IPv6 address.
   Expected: the name is whole where the window has room. The address shows its first two and its last two groups; the
   pointer on it shows the whole address.
5. Look at a device that is up and has a MAC address, and at one with no screen sharing.
   Expected: no "Wake" in the row. "+ VNC" has no dashed border and opens the setup as before.
6. Make the window narrow (below 1100 px) and select the grid view.
   Expected: no part lies over another. In a narrow list the reason of a problem stands where the usage was.
7. Stop a device that has two ways in and a MAC address (for example VNC and Web), and wait until the list says Down.
   Expected: its row has the same height as before and the rows below do not jump. Its buttons are three icons on one
   line; the pointer on each shows its name ("VNC", "Web", "Wake").
8. Load the page again and look at the line under "Devices" before the list comes.
   Expected: a quiet block, never "0 devices". When the counts come, nothing below them moves.
9. Wait until the page stands still, then open "Tags", "Site" and the sort menu with the pointer.
   Expected: the page does not scroll and the toolbar does not move.

Result: Open.


### HT-085: the plan and its use on the page of a hosted hub (HM-T39, HMD-073)

Built on the branch `hosted/hmd-073-usage`: `apps/client/src/lib/hosted/usage/` (the form, the reading and the card "Plan and
usage"), the card on the Overview of the device of the kind `hub`, and the shell command `cloud_hub_usage` in
`apps/desktop/src-tauri/src/cloud.rs`. The tests prove the form of [account-usage.md](../contracts/account-usage.md), each state of the
card and the choice of the way in, with stand-in answers. No test reached the route of the site or the path of the gateway, which
are in the private repositories, and no test read real figures of an account.

1. In the desktop application, signed in to the Anima.ing account of a hosted hub, open "Devices", then the row of the hub.
   Expected: the card "Plan and usage" shows "Data of your hub" and "Disk used of the plan" as two figures, the name of the plan,
   the hours awake and asleep, the amount of the month with the sentence "So far this month, before tax. This is an estimate, not
   a bill. Your invoice arrives after the month ends." (or "Nothing is charged on this plan" on a free plan), and the time of the
   figures. The amount is the one that the account page shows.
2. Open the hub at its address in a browser, signed in at the gateway, and open the same page.
   Expected: the same figures.
3. In the browser, end the session of the gateway in a second tab, then load the page again.
   Expected: the card says to sign in to the account; the data of the hub still shows.
4. Open the row of a device that is not the hub.
   Expected: no card "Plan and usage".

Result: Open.

### HT-086: the daemon of a hosted hub enrols itself and sends the figures of its container (HM-T35, HM-T34)

Built on the branch `hosted/hm-t34-container-metrics`: `crates/hub/src/config/own_daemon.rs`,
`crates/hub/src/fleet/access/listen/serve/own_daemon.rs`, `crates/hub/src/upkeep/hub_device.rs`,
`crates/anima-local-hub/src/group/own_daemon.rs`, `crates/anima-local-hub/src/members/own_daemon.rs` and
`crates/daemon/src/readers/container.rs`. The tests prove the socket, its routes, the settings, the specs of the member
and the reader against files that a test lays out. No test ran the programs in a container of the pool, with its
control group, its user and its folders.

1. Make an image of the pool from a commit that holds this work, with `anima-daemon` built and copied into
   `/opt/anima/bin`. Put it in a hub of the pool and start the hub.
   Expected: `/var/lib/anima/hub/log/anima-daemon.log` exists and shows no error. `/run/anima/own-daemon.code` does
   not exist. `/var/lib/anima/hub/daemon/token` exists, mode 0600.
2. Open the hub in the client, go to "Devices" and open the row of the hub.
   Expected: in two minutes the row shows a CPU, a memory and a disk figure. The row shows the logo and the name of the
   distribution of the image (for example Debian), and the device page offers no SSH, RDP, VNC or screen sharing; its tab Settings has no row of SSH, VNC or RDP. The memory total is that of the container
   (1.5 GiB on the plan of the read of 2026-11-20), not that of the server. The disk shows the bytes of the hub's data
   with no total and no percent.
3. Restart the hub.
   Expected: the daemon starts again with no new enrolment: the event log shows no second "enrolled" entry, and the
   figures continue.
4. Make an image with no `anima-daemon` and start a hub with it.
   Expected: the hub starts and serves as before; there is no `anima-daemon.log` and no file `own-daemon.code`.

Result: Open.

### HT-095: the daemon of a hosted hub keeps its enrolment across starts and enrols again after a refusal (HM-T35, HMD-046)

Built on the branch `hosted/hm-t35-hub-daemon`: `crates/anima-local-hub/src/members/own_daemon.rs` (an enrolment is
the token and the configuration of the daemon together) and `crates/daemon/src/runtime.rs` (with `--hosted-hub`, a
refused token is deleted and the run ends). The tests prove the decision on the files of the daemon's folder and,
on Linux, a run against a fake hub on a socket that refuses the token. No test ran the group in a container of the pool
with the real hub, its database and a revoked token.

1. Use an image of the pool that carries `anima-daemon` (HT-086 step 1). Start a hub with it, and note the
   time of the entry "enrolled" of the hub's own device in the event log. Restart the hub two times.
   Expected: the event log has one entry "enrolled" for the hub's device. The device list has one device of the kind
   `hub`. The file `/run/anima/own-daemon.code` does not exist. The row `Hub` shows figures after each start.
2. Revoke the daemon token of the device of the kind `hub`: run `anima daemon revoke <the id of that device>`
   against the hub.
   Expected: in one minute, `/var/lib/anima/hub/log/anima-daemon.log` says that the hub refused the token and that it
   is deleted. `/var/lib/anima/hub/daemon/token` does not exist. The log shows no token and no code.
3. Restart the hub.
   Expected: the event log has a new entry "enrolled" for the same device; the device list still has one device of
   the kind `hub`. The row `Hub` shows figures again in two minutes. `/run/anima/own-daemon.code` does not exist.

Result: Open.

### HT-094: Same check as HT-084
### HT-084: the daemon reads the battery of a real laptop and the hub keeps it (MET-032, BT2, BT3)

Built on the branch `metrics/battery`: `crates/daemon-core/src/readings/batteries.rs` (the rules of the files of
`/sys/class/power_supply` and of `pmset -g batt`), `crates/daemon/src/readers/linux.rs`,
`crates/daemon/src/readers/macos.rs`, `crates/daemon/src/sampling/batteries.rs`, and in the hub the migration
`0720_metrics_batteries.sql` and `Device.batteries`. The tests prove the rules against texts in the form of the
kernel files and of `pmset`, the batch, and the hub with a pushed batch. No test read the battery of a real laptop.

1. On a Linux laptop that runs a daemon of this build, enrolled in a hub of this build, run
   `cat /sys/class/power_supply/BAT*/capacity /sys/class/power_supply/BAT*/status`. Then ask the hub:
   `query { device(id: "<id>") { batteries { name state secondsLeft healthPercent } } }`.
   Expected: one battery for each `BAT*` folder, with the same name and the state of the `status` file. A wireless
   mouse or keyboard is not in the list.
2. On the same laptop, connect and disconnect the mains. Ask the hub again after 10 seconds each time.
   Expected: the state changes to `CHARGING` (or `FULL` or `NOT_CHARGING`) and back to `DISCHARGING`.
3. Open the chart of the device for one hour, or ask for `metrics(range: HOUR) { kind label }`.
   Expected: a series `BATTERY_PERCENT` with the battery name as its label, with the value of `capacity`.
4. Do steps 1 to 3 on a MacBook that runs a daemon of this build. Compare with `pmset -g batt`.
   Expected: one battery `InternalBattery-0` with the charge and the state that `pmset` shows. The health is empty.
5. Do step 1 on a desktop computer or a server with no battery.
   Expected: `batteries` is empty and there is no series `BATTERY_PERCENT`.

Result: Open.

### HT-089: the battery beside the meters of the Devices list, the Overview and Agent usage (MET-032, BT5)

Built on the branch `metrics/battery-display`: `apps/client/src/lib/metrics/battery/` (the meter, the shape, the
charges of the batches), `lib/devices/list/Meters.svelte` and `lib/devices/card/` (the list and the grid),
`lib/metrics/bars/MetricBars.svelte` (the Overview), `lib/agent-usage/view/ShareTable.svelte` (Agent usage). The
tests prove the meter with a fake hub and pushed batches in jsdom. No test showed a real laptop in a window, and the
design was approved overnight by the orchestrator only.

1. Open the Devices page with a laptop that runs a daemon of this build (HT-088) and a server with no battery,
   in the list view. Wait 10 seconds.
   Expected: the usage column has a fourth head "Battery". The laptop row shows a battery shape and its charge after
   Disk; the server row shows nothing there. With no laptop in the list there is no fourth head.
2. Connect the mains of the laptop and wait 10 seconds; then disconnect it.
   Expected: while it charges the shape has a bolt; on battery the shape is a plain battery. The charge follows the
   laptop within 10 seconds.
3. Let the laptop discharge to 20 %, then to 10 % (or test on a laptop that is that low).
   Expected: the charge and the bar take the quiet warning colour and the shape shows one bar; a screen reader says
   "low" at 20 % and "very low" at 10 %. Connect the mains: the warning goes.
4. Switch to the grid view.
   Expected: the tile of the laptop has a fifth meter "Battery" on the same line as CPU, Memory and Disk, with the same
   height; the tile keeps its size.
5. Open the laptop, tab Overview, at 1280 px in the dark and the light appearance.
   Expected: the bars have "Battery" with its charge, and "charging" or "low" beside the word when it applies. A laptop
   with a GPU that has its own memory shows the battery on a third line of bars.
6. Open Agent usage with the laptop reporting.
   Expected: its row in "By device" has the battery shape and its charge after its name; the other rows have none.
7. Compare each screen with the mockups devices-v2, device-overview-v2 and agent-usage-v2 and their records.
   Expected: the place and the order of the battery agree, with the differences in the records only.

Result: Open.

### HT-091: the row Hub and its page show the figures of its container and what it keeps (HM-T36, HMD-073, HMD-046)

Built on the branch `hosted/hm-t36-hub-row`: `apps/client/src/lib/metrics/container/` (the CPU and the memory of the
container, the bytes of memory in use from the batches of the hub's own device), `lib/devices/list/Meters.svelte` and
`lib/devices/card/` (the row and the tile), `lib/devices/actions/` (no way in on the row), `lib/hosted/kept/` (the card
"What the hub keeps") and `routes/devices/[id]/overview/` (the Overview of the hub). The tests prove each figure and each
state with a fake hub and pushed batches in jsdom. No test reached a hub of the pool, no person saw the screens in a window,
and the design was approved overnight by the orchestrator only.

1. Open the Devices page of a hosted hub whose own daemon runs (HT-093), in the list view. Wait 10 seconds.
   Expected: the row Hub shows its CPU in percent and its memory as used of its limit, for example "0.8 of 2.0 GiB", in the
   places of the memory and the disk; it shows no disk. Its Connect column has no button: no SSH, RDP, VNC and no
   "Set up screen sharing". The other rows are as before.
2. Point at the CPU and at the memory of the row Hub.
   Expected: the tooltip of the CPU says that it is the share of the processors that the hub may use; the tooltip of the
   memory names the limit of the hub. The limit is the memory limit of the container of the hub in the pool (for a hub of
   the plan of today, as the pool session gives it).
3. Switch to the grid view.
   Expected: the tile Hub has two meters, CPU and Memory, with "0.8 of 2.0 GiB" in the memory; no disk and no button.
4. Open the row Hub, tab Overview, at 1280 px in the dark and the light appearance.
   Expected: the bars show CPU and the memory as used of its limit, with no disk; there is no card Storage and no card of the SSH host key. The CPU bar has the note "of its processors". The side column
   has the cards Connect (no session reaches the container of the hub), Plan and usage (HT-092) and "What the hub
   keeps" with the count of the devices, the count of the checks and the days of history ("30 days of metrics, 90 days of
   check results", or the values set in Settings, Data retention). The counts agree with the Devices page.
5. Open the Overview of a device that is not the hub.
   Expected: its bars have CPU, memory and disk in percent, as before; no card "What the hub keeps".
6. Compare the list and the Overview with the mockups devices-v2 (the row Hub) and device-overview-v2 (Frame 3) and their
   records.
   Expected: the place and the order of each part agree, with the differences in the records only.

Result: Open.

### HT-072: the motion of the Devices list (UR-7 Phase F, 5.7.3)

Built on the branch `ui/motion`: `apps/client/src/lib/devices/card/DeviceTable.svelte`, `DeviceGrid.svelte`,
`apps/client/src/lib/devices/phone/PhoneRows.svelte`, `apps/client/src/lib/devices/list/held.svelte.ts`,
`apps/client/src/lib/devices/screen/DeviceScreen.svelte` and `Skeleton.svelte`, `apps/client/src/lib/devices/list/Meters.svelte`.
The tests prove which element plays a fade and the order of the rows. The motion was measured frame by frame in
headless WebKit with sample devices. No person saw it in a desktop window, at the frame rate of a real screen, or on a phone.

1. Open "Devices" as a list in a desktop window. Set a device of a group to a different status (for example, stop the
   link of a computer that is up), and keep the pointer away from the list.
   Expected: the rows slide to their new places. A group title that appears ("Needs a look") fades in where it stands;
   a group title that empties fades out, then the rows under it close the gap.
2. Do step 1 again with the pointer on a row of the list.
   Expected: no row moves while the pointer is on the list; the status word of the device changes in its place. When
   the pointer leaves the list, the rows slide to their new places.
3. Select "Grid", then "List".
   Expected: the two views cross-fade in place. Nothing slides and nothing flashes.
4. Filter with a count of the count line (for example "1 down"), then clear it.
   Expected: the rows that go fade out where they stand; the rows that come fade in.
5. Open "Devices" on a slow connection to the hub (or right after the hub starts), as a list and as a grid.
   Expected: if the skeleton shows, its column heads, first group title and rows are where the data comes; the data
   fades in over it with no jump.
6. Watch the CPU value of a device with metrics for a minute.
   Expected: a new value cross-fades over the old one; it does not count. Set Settings, Appearance, "Reduce motion":
   the bar under the value is at its new length at once.
7. Do steps 1 to 4 with "Reduce motion" on.
   Expected: no row slides; rows and views fade only.

Result: Open.

### HT-123: the model library on a real hub (compute plan L1-4)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Branch `compute/l1-4`. On 2026-11-20 the build session ran the database tests with the throwaway PostgreSQL of the
gates: the 14 tests of `fleet::compute::library` (the alias change, the stored files, the approved sources, the
publisher approval by setting and actor), the 10 key-root tests, the 24 contract tests of the hub and the 500 tests of
`anima-cli` (the end-to-end tests too) pass. The tests read recorded answers of Hugging Face. No person ran the
commands against a hub that reads Hugging Face live.

1. Run `anima model add unsloth/Qwen3-0.6B-GGUF` as a person, then `anima model list`.
   Expected: about 26 variants, for example `qwen3-0.6b:q4_k_m`, each with a size; `anima model source list` now
   shows `Qwen` (the publisher of the base model).
2. Run `anima model show qwen3-0.6b --json`.
   Expected: the context length 40960, 28 layers, the tags CHAT and TOOLS, and a 64-digit SHA-256 value for each file.
3. Run `anima model add someone-else/Qwen3-0.6B-GGUF`.
   Expected: a refusal on `repository`; the hub sends no request to Hugging Face.
4. With an API key, run `anima model source add bartowski`.
   Expected: FORBIDDEN.
5. Ask an agent to call `anima_model_list` and `anima_model_show`.
   Expected: the same facts as steps 1 and 2.
### HT-076: the motion of the other lists (UR-7 Phase F, 5.7.3)

Built on the branch `ui/lists-motion` with the roles of `ui/motion` (`listRow`, `reorderMotion`, `crossFade`):
the Checks tab (`apps/client/src/routes/devices/[id]/checks/ChecksPanel.svelte`), the Containers tab
(`apps/client/src/lib/containers/ContainerTable.svelte`), the Sessions tab
(`apps/client/src/routes/devices/[id]/sessions/SessionsPanel.svelte`) and Projects
(`apps/client/src/lib/projects/ProjectsScreen.svelte`). The logs panel and the lists of Settings (channels, API keys,
VPN keys and sites) already used these roles. Tests prove which row plays a fade; no person saw it.

1. On the Checks tab of a device, add a check, then delete it.
   Expected: the new row fades in where it lands; the deleted row fades out where it stands, then the rows under it
   slide up to close the gap.
2. On the Containers tab of a device with Docker, stop a container on the device, then select "Refresh".
   Expected: its state word cross-fades in place ("Running" to "Exited"); nothing else moves.
3. On Projects, select "Leave out" on a tile.
   Expected: the tile fades out where it stands, then the tiles after it slide to their places.
4. Open a session to a device and end it, with the Sessions tab of that device open.
   Expected: the new row fades in at the top and the rows under it slide down.
5. Do steps 1, 3 and 4 with Settings, Appearance, "Reduce motion" on.
   Expected: nothing slides; rows fade only.

Result: Open.

### HT-081: one Storage row for each disk of a Mac (MET-027, MET-031)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on the branch `metrics/mac-storage`: `crates/daemon-core/src/readings/apfs.rs` makes one drive of each APFS
container from `df -P -k` (the data volume, or else the first mount of the operator, stands for it), the daemon and
the SSH collector of the hub use it on macOS, and the wrappers of iOS apps and the device file system of Xcode are no
mounts. The Storage section shows the bytes used and the share beside a mount, not the size again. The tests prove it
with the `df` output of a Mac with one internal drive, an external drive and a network share. No person saw the
section for a real Mac.

1. On a Mac with one internal drive, the daemon running and no external drive, open the device in Anima, tab
   Overview, section Storage.
   Expected: the line above the table says "1 drive" and the size of the internal drive (about 1.8 TiB for a 2 TB
   drive). One row, named `disk3` or a near name, kind "Disk", with the mount `/System/Volumes/Data`, its bytes used
   and its share. No row for `/`, `/nix`, `/Volumes/Recovery` or a path under `/private/var/folders`.
2. Connect an external drive with an APFS or HFS+ volume, wait one minute and reload the page.
   Expected: a second row for the external drive with its own size and its mount under `/Volumes`.
3. Open a Linux device that has drives in Anima.
   Expected: its Storage rows are as before; beside each mount the bytes used and the share.
### HT-082: the link program on Windows (HM-T15, HMD-050)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on the branch `hosted/hm-t15-windows-link`: `link/build.sh` builds `bin/anima-link-windows-amd64.exe` and
`bin/anima-link-windows-arm64.exe`; the Windows application carries the amd64 program from
`deploy/bin/windows-bundle.ps1`. The programs were only built on a Mac. No Windows computer ran them.

1. On a Windows computer on amd64, install the Windows application of this build, sign in with the Anima.ing
   account, and let the first run join the hosted hub.
   Expected: the first run ends on the hub; Settings shows the link of this computer as connected.
2. On the same computer, open a command window and run `anima-link device` from the folder of the application.
   Expected: it prints the name of this computer on the link and its state; no error about a missing file.
3. If a Windows computer on arm64 is available, copy `anima-link-windows-arm64.exe` to it and run
   `anima-link-windows-arm64.exe device`.
   Expected: the same output as step 2 (before a join it says that this computer is not joined).

### HT-078: groups of cards on the Projects screen (PRO-059 to PRO-063)

Built on the branch `ui/project-groups`: `apps/client/src/lib/projects/groups/` (the groups kept in the storage of
the application, the select bar, the group head, the name dialog) and `ProjectsScreen.svelte` and
`ProjectTile.svelte`. The tests prove with a scripted hub: New group with two selected cards and no call to the hub,
Select all, a name that a different group has, Add to group, Remove from group, Rename, Delete group (no project
changes), and that the groups, the view by group and a closed head are kept on the computer. No person saw the screen
with real projects, in a desktop window or on a phone.

1. Open "Projects" with about 50 imported projects. Select "Select".
   Expected: each card gets a check mark at its start, and a bar shows "0 selected", "Select all", "New group",
   "Remove from group" and "Done".
2. Select three cards, then "New group". Type a name of your own and select "Make group".
   Expected: the dialog closes, the check marks clear, and each of the three cards shows the group name under its
   state.
3. Select "Group" in "Show by".
   Expected: a head for each group in name order with its count, then "Ungrouped" with the rest. Each group head has
   "Rename" and "Delete".
4. Select the head of a group.
   Expected: its cards close; a second select opens them again. Quit the application and open "Projects" again: the
   groups are there, the view is still by group and the head is still closed.
5. Select "Select", then "Select all", then choose a group in "Add to group".
   Expected: each card moves to that group; "Ungrouped" goes.
6. Select "Rename" on a group and give it the name of a different group.
   Expected: the dialog stays open and says "A group already has this name."
7. Select "Delete" on a group, then "Delete group".
   Expected: the head goes and its cards are under "Ungrouped". No project is left out or gone.
8. Open the same hub in the browser, or on a different computer.
   Expected: no group is there (PRO-059: the groups are kept on each computer; task G2 of the plan would change it).
9. Do steps 1 to 4 in the light appearance and on a phone.
   Expected: the bar wraps to a second line where the screen is narrow; no word is in capitals.

Result: Open.

### HT-113: the choice Catalogue shows the tier, the class shell, the streams and the optional parts (task H39)

Built on the branch `hosted/catalogue-linuxserver`: the hub fields `class`, `tier`, `origin`, `reviewedBy`,
`reviewedOn`, `streams`, `optionalParts` and `digests` of `CatalogueEntry` (`crates/hub/src/work/catalogue/`), and the client views
`apps/client/src/lib/catalogue/CatalogueList.svelte` and `CatalogueEntryPane.svelte`, to Frames 3 to 6 of
[device-containers-v2](mockup/device-containers-v2/index.html). The layout was approved overnight by the orchestrator
after a separate design review (R-318); a person has not looked at it. The client tests read the
rendered text in jsdom only: no test looks at the screen, the colours, the scroll of the list or the sticky group
heads. The gallery tool could not run in the worktree of the build (it has no installed packages), so there are no
pictures yet: take them in these steps.

1. Open the desktop client in the dark appearance. Open a device that has Docker, the tab Containers, then the choice
   Catalogue.
   Expected: on the left, a search field, the choice of the tier "All 16 / Tested by Anima 6 / Generated 10", the line
   "16 entries", and the entries in groups by category (Backup, Books, Cloud, Dashboard, Database, Downloaders, Git,
   Location, Media management, Media servers, Monitoring, Passwords, Programming), each row with a neutral mark
   "Tested by Anima" or "Generated". The row code-server has the mark Shell and the line "Needs a password that the
   machine makes. It has no public route." Take a picture.
2. Make the window lower until the list scrolls, and scroll it.
   Expected: only the list scrolls; the head of each group stays at the top while its rows pass.
3. Select jellyfin.
   Expected: on the right, the description: the install button is disabled and the line under it says that Anima did
   not test the entry on a machine with this image and to install it from the Anima app in a web browser (the desktop
   client signs in with a login token, which is not that app, SF-253); Tier "From LinuxServer.io, data of
   2026-11-17. Anima did not test it."; Reviewed "Reviewed by security reviewer agent, overnight session of the
   orchestrator on 2026-11-21" is not there: Reviewed "Not reviewed", the mark "Not reviewed" in the head and in the
   row, and the line "No person has read the settings of this entry. Read them before you install it."; Optional parts "/dev/dri", a switch that is off and cannot change, "Off by
   default" and the mark "Needs machine setting". Take a picture.
4. Select qbittorrent, then press the down and up arrow keys.
   Expected: Streams "6881 TCP and UDP"; each arrow key selects the next or the previous row and moves the focus to it.
5. Select code-server.
   Expected: the marks Generated and Shell in the head, the reason that says to install it from the Anima app in a web
   browser, and the fact "Class: Shell. Needs a password that the machine makes. It has no public route."
6. Choose "Tested by Anima", then type `zzz` in the search field.
   Expected: six entries, then "No entry matches the search" with the button "Clear the search", which shows the list
   again.
7. Do steps 1, 3 and 5 again in the light appearance and take the pictures.
   Expected: the same parts in the same places; no text is hard to read.

Result: Open.

### HT-115: a person reads the ten generated entries of LinuxServer.io (task H39)

Built on the branch `hosted/catalogue-linuxserver`: each generated entry in `crates/catalogue/entries/` gives its review
state in `anima.reviewed` (SF-255). The ten entries (calibre-web, code-server, duplicati, freshrss,
heimdall, jellyfin, nextcloud, qbittorrent, radarr, sonarr) are `{"state": "not-reviewed"}`: no person has read them.
An earlier record said that an agent read all ten; that was false and is removed. The static test refuses a review
that names an agent or a session, so only a person can record one. No test can read an entry for a person.

1. For each of the ten folders, read `entry.json`, `compose.yaml` and `environment.example`. Look at the image and
   its digest, each port and its address, each volume, the variables, the capabilities that the service keeps, the
   optional parts and, for code-server, the class `shell` and its password.
   Expected: each setting is what the description of the entry and Section 15 of
   [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md) say; nothing downloads code at the
   start, and no port is on an address other than `127.0.0.1`.
2. For each entry that you accept, change `"reviewed": { "state": "not-reviewed" }` to
   `"reviewed": { "state": "reviewed", "by": "<your name>", "on": "<the day, YYYY-MM-DD>" }` and run
   `cargo test -p catalogue`.
   Expected: the tests pass, and `anima catalogue show <entry>` gives "Reviewed by <your name> on <the day>".
3. For each entry that you do not accept, write the reason in this entry and leave the state `not-reviewed`.

Result: Open.

### HT-114: three generated entries of LinuxServer.io start with the rights of the static test (task H39)

Built on the branch `hosted/catalogue-linuxserver`: the recipe form `crates/catalogue/src/linuxserver.rs`, the
generator `crates/catalogue/src/bin/generate.rs` and ten generated entries in `crates/catalogue/entries/` (Section
15.10 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md)). The tests prove that each entry
is what the form makes from the saved fleet list and that it passes the static test. No container was started: no
test shows that an image of LinuxServer.io starts with `no-new-privileges:true`, the five capabilities of the init and
`PUID` 1000, that a stream port answers, or that the shell entry asks for its password. Use a throwaway test machine
that is not on the network of Anima or your local network (OD-HOST-53). Do each step in a copy of the entry folder.

1. On the test machine, copy `crates/catalogue/entries/radarr/` to a new folder. Copy `environment.example` to
   `.env`. Run `docker compose up -d`, wait two minutes, then run `docker compose ps` and
   `curl -sI http://127.0.0.1:7878/`.
   Expected: the service is `running` (not restarting); `curl` gives an HTTP answer. `docker compose exec radarr id
   abc` gives uid 1000. `docker volume ls` shows the three volumes `config`, `movies` and `downloads` of the project.
2. Copy `crates/catalogue/entries/qbittorrent/` in the same way and start it. Run `ss -lntu | grep 6881` on the
   machine and `docker compose logs qbittorrent | grep -i password`.
   Expected: port 6881 listens on `127.0.0.1` for TCP and for UDP; the web page answers on
   `http://127.0.0.1:8082/` (the port of the machine is 8082, because freshrss and heimdall take 8080 and 8081: no two
   entries publish the same port, SF-254) and the log gives the temporary password of the first sign-in.
3. Copy `crates/catalogue/entries/code-server/`. In `.env`, write a password of your own after `PASSWORD=` (the
   install would make it). Start it and open `http://127.0.0.1:8444/` through an SSH tunnel (the port of the machine is 8444, because 8443 is the port of the hub of Anima, SF-252).
   Expected: the page asks for the password, and the password opens it. Write down what the page does with an empty
   `PASSWORD=`: the class `shell` needs the credential that the install makes because of that answer (OD-HOST-54).
4. For each of the three, run `docker inspect --format '{{.HostConfig.CapDrop}} {{.HostConfig.SecurityOpt}}'` on the
   container, then `docker compose down -v`.
   Expected: the nine dropped capabilities and `no-new-privileges:true`; after `down -v` no container or volume of
   the project stays.
### HT-106: the log of the daemon in a file on macOS and in the journal on Linux (MET-019, R-312)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on the branch `daemon/push-retry-log`: the LaunchAgent (`crates/daemon/units/ing.anima.daemon.plist`) sets
`ANIMA_DAEMON_LOG=file`, and the daemon then writes its log to `~/Library/Logs/Anima/anima-daemon.log`
(`crates/daemon/src/report/log_file.rs`). At 1 MiB the file becomes `anima-daemon.log.1` and a new file starts.
The tests prove the path, the rotation, the modes 0600 and 0700, and the variable in the rendered LaunchAgent,
in a temporary folder. No test ran the daemon under launchd or under systemd, and no test let a real daemon
fill 1 MiB.

1. On a Mac with the daemon enrolled, run `anima-daemon install` with the build of this branch.
   Expected: "Installed … and started the daemon."
2. Run `ls -l ~/Library/Logs/Anima/`.
   Expected: `anima-daemon.log` with the mode `-rw-------`, and the folder with `drwx------`.
3. Run `cat ~/Library/Logs/Anima/anima-daemon.log`.
   Expected: a line "the daemon is running" with the identifier of the device, and one line for agent usage.
4. Stop the link, or the network, for 1 minute, then start it again.
   Expected: lines "push failed; keeping the points" with a cause, then "the hub answers again".
5. Run `grep -E 'anima_daemon_|anima_enrol_' ~/Library/Logs/Anima/anima-daemon.log*`.
   Expected: no line. Read the file: no metric value, no address of the hub other than what the log of the hub
   shows.
6. Fill the file to near its bound, then start the daemon again: run
   `head -c 1048500 /dev/zero | tr '\0' x >> ~/Library/Logs/Anima/anima-daemon.log`, then `anima-daemon install`.
   Wait 1 minute, then run `ls -l ~/Library/Logs/Anima/`.
   Expected: `anima-daemon.log.1` (the file with the `x` characters) and a new, small `anima-daemon.log` that
   holds the line "the daemon is running"; no third file.
7. On Linux with the user unit installed, run `anima-daemon install`, then `journalctl --user -u anima-daemon -n 20`.
   Expected: the same lines as step 3. With the system unit: `sudo journalctl -u anima-daemon -n 20`.
### HT-100: the list and the thread scroll on their own (THR-013, THR-014)

Built on the branch `threads/scroll`, in `apps/client/src/lib/agent-threads` (`ThreadsScreen.svelte`, `ThreadList.svelte`,
`ThreadView.svelte`) and `apps/client/src/lib/scroll/room.ts`. The tests run in jsdom, which does not lay out a page: they
prove that the thread goes to its end and that the button "Newest" comes and goes, with a made layout. They do not prove
the heights in a real window, the scroll of the list, or the keyboard and the screen reader.

1. Open the desktop application on a window wider than 960 px. Open Threads. Select a long thread.
   Expected: the thread shows its newest part at the bottom. The page has no scroll bar of its own.
2. Scroll the thread up and down.
   Expected: only the thread moves. The list, its search field and the filter All / Claude Code / Codex stay in view. The
   header of the thread (title, facts, "Usage of this folder") and the note and keys at its foot stay in view.
3. Scroll the list.
   Expected: only the rows move. The search field and the filter stay in view.
4. In the thread, scroll up some way. Then wait until the program writes to the session file (use the thread in Claude
   Code or Codex), or select the thread again.
   Expected: a button "Newest" shows at the bottom of the thread. While the reader is up, a new entry does not move the
   view. A click on "Newest" goes to the end, at once, with no glide.
5. Select a different long thread.
   Expected: it opens at its newest end.
6. With the keyboard only: press Tab until the focus is on the thread content (a ring shows), then press the arrow keys
   and Page Up and Page Down. Then Tab on to the rows of the list.
   Expected: the thread scrolls with the keys; the focus leaves it with Tab; no focus is trapped.
7. Turn on VoiceOver (Cmd+F5) and move to the thread.
   Expected: VoiceOver says "Thread content". Turn it off again.
8. Turn on System Settings, Accessibility, Display, Reduce motion, and do step 4 again.
   Expected: the same: the jump to the end has no glide.
9. Make the window narrower than 960 px, then open a session tab and close it again.
   Expected: in the narrow window the list stands over the thread and the page scrolls as before. In the wide window
   again, the page fills the window with no scroll bar of its own.
### HT-118: D-4 of the deploy tests gives 504 for 502 on a busy machine

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

For: the owner of the deploy tests (`deploy/test/localapi-server.test.ts`). R-332 permits a
documents-only push with this one failure until it is corrected.

What fails: "D-4 an endless upstream body gives 502 promptly" (and "an upstream body over the cap
gives 502") receives 504 where it expects 502. It fails in the full deploy suite on a clean
`origin/dev` at a high load: 741 pass and 1 fail at load 63; 1 failure in 3 full runs. Alone and
under load it failed 9 of 10 and 5 of 10 runs. On a quieter machine it passed alone, 3 of 3 and
15 of 15 runs. The gates on GitHub do not show it.

Steps:

1. On a Mac with a load above 60 (for example, during a full `bun run gates` of a different
   worktree), run `bun run --cwd deploy test` on `origin/dev`. Expected now: D-4 can fail with 504.
2. After a correction, run step 1 again five times. Expected: D-4 passes each time.

### HT-122: log_007 of the hub takes too long on a busy machine

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

For: the owner of the redaction of the hub (`crates/hub/src/fleet/events/redaction/tests/values.rs`). The test is not
changed.

What fails: `log_007_redaction_of_pathological_text_takes_linear_time` took 10.4 seconds at a load of about 60 on the
Mac of the operator (18 cores), during a gates run of a different worktree. Alone it passes in 1.7 seconds. A test
that measures time can fail on a busy machine although the redaction is linear.

Steps:

1. On a Mac with a load above 60, run `cargo nextest run -p anima-hub log_007` on `origin/dev`. Write down the time.
2. Run it again on a quiet machine. Expected: well under its limit.
3. Write in the result whether it passes on the runners of GitHub (the run of `compute/l1-stack`).
### HT-101: the device page in a narrow window, the Warning badge tip and the skeleton under the tabs (NAV-005, RA-020, D-9)

Built on the branch `ui/device-page-pass`: `apps/client/src/lib/tabs/Tabs.svelte` and
`apps/client/src/lib/sessions/strip/SessionTabs.svelte` with `apps/client/src/lib/scroll/StripArrows.svelte` (a strip
too narrow for its tabs drops the icons first, then fades its far end and shows an arrow there; the session tabs share a
narrow strip), `apps/client/src/lib/devices/actions/WarningBadge.svelte` (the badge opens a tip that says what Warning
means), and the skeleton under the tabs while a device loads. The jsdom tests prove the icons going and coming back,
the arrows and their scroll, the name and the tip of the badge, and the busy panel. The gallery pictures at 800 and
1600 px show the tabs, the strip of two sessions and the skeleton. No person used a mouse without sideways scroll, a
screen reader, or a real window of the application.

1. Open a device in the desktop application. Make the window narrow (about 800 px), then narrower.
   Expected: at about 800 px the tabs show their words only, all of them, with no cut tab. Narrower, the right end of
   the tabs fades and a round arrow shows there; the page itself does not scroll sideways.
2. With a mouse that has no sideways scroll, select the arrow.
   Expected: the tabs move left by most of their width; an arrow now shows at the left end too. Make the window wide
   again: the arrows go and the icons come back.
3. Press Tab to the selected tab, then the arrow keys to the last tab.
   Expected: the focused tab is always in view; the arrows are never in the Tab order.
4. Open four sessions at 800 px.
   Expected: the session tabs share the strip, each with its name start, its protocol and its close button; past
   about three tabs the strip fades at its end and shows an arrow.
5. Open a device with a Warning badge (for example a device with standard RDP security). Point at the badge, then
   press Tab to it, then select it.
   Expected: each time a tip opens that says what Warning means, then each warning. Escape closes it.
6. With VoiceOver on, move to the badge.
   Expected: VoiceOver says "Warning", what it means and each warning, and that it is a button.
7. Open a device on a slow connection to the hub (or a hub that is starting).
   Expected: under the tabs, grey cards in the shape of the open tab until the device shows; no empty space.
8. Do steps 1, 5 and 7 in the light appearance.

Result: Open.

### HT-105: the headscale VPS-001 test is slow under heavy load (VPS-001)

Seen on the branch `quality/d4-deploy-flake`, in `deploy/headscale/tests`. One run of the VPS-001 test took 23.8 s while the
load average of the Mac was near 70. The test passed, but a time limit can fail it under such load. This entry records the
flake only. It is not fixed.

1. On a Mac with a normal load, run `bun test deploy/headscale/tests` five times.
   Expected: each VPS-001 test passes in a few seconds.
2. Run it again while the load average is above 50.
   Expected: it passes. If it fails with a timeout, record the time and the load here.

Result: Open.

### HT-125: the window with no frame on Windows and Linux (task TC2, R-355)

The desktop shell uses a frameless window on Windows and Linux. A strip at the top of each page moves
the window and holds the three window controls. macOS keeps the system controls in an overlay.
Native acceptance on Windows and Linux remains open.

1. On Windows and on `pop-os`, start the application.
   Expected: the window has no title bar of the system. At the top right are three buttons: Minimise, Maximise, Close.
2. Press and move the pointer on the empty part of the strip at the top.
   Expected: the window moves. A press on one of the three buttons does not move it.
3. Use each button. Then double-click the empty part of the strip, twice.
   Expected: the window goes to the task bar; fills the screen and the middle button says "Restore"; closes. The
   double click fills the screen and then goes back, and the middle button follows each time.
4. Move the pointer to each edge and each corner of the window and pull.
   Expected: the window resizes. Windows enforces a minimum of 960 by 600. Linux follows the compositor's
   available size, including tiles smaller than 960 by 600. Check that clicks still match the drawn controls
   below that size as described in [the Linux tiled-window check](#ht-189-pointer--linux-tiled-window-pointer-alignment).
   Record any edge that fails to resize and its system.
5. Move the window to a second monitor. Use the keys of the system for a window (on Windows: the Windows key with an
   arrow; on Linux: the keys of the desktop).
   Expected: the window snaps and fills as each other window does.
6. Open each page of the bar, a device with a session tab, Settings, and the page before sign-in.
   Expected: the three buttons do not lie over a control or a text of the page, and the top of each page is not cut.
   Make the window 960 wide, then collapse the bar. The same holds.
7. With the Tab key go to the three buttons.
   Expected: each takes the focus with a ring that can be seen, and Enter or Space runs it.
8. On Linux, repeat step 1 under a desktop that draws frames itself (for example KDE), if one is there.
   Expected: no second title bar. If the desktop draws one, write it here.
9. Open a device page and scroll it; open a table that is longer than the window and scroll it; open a modal.
   Expected: the pinned bar and the table head stop below the strip, not under it. With the modal open the window
   still moves by the strip, and the three buttons still work.
10. Make the window less than 1100 wide and stop the hub, so that the banner "Not on the network" shows.
    Expected: the banner is the top of the window, and the strip with the three buttons is below it.
11. Press and move the pointer on the top of the navigation bar, beside "Anima.ing".
    Expected: on Windows and Linux, the brand area moves the window and a double click toggles maximisation. The
    collapse and expand buttons still act as buttons. WebKit with a synthetic desktop shell checks that dragging and
    double-clicking the expanded brand request the native commands. Repeat on both installed systems.
12. On a Mac, start the application.
    Expected: nothing changed: the three window buttons of macOS are over the bar, and no drawn buttons show.

Result: Open.
### HT-128: Rust host-control diagnostics in the graphical OS preview (OS3-R1 / OS3-R3)

The appliance enables `anima-osd` for read-only diagnostics and observations. The Rust socket and service fixtures cover transport, process-state reporting, restricted access and lifecycle. The full graphical session, real monitoring and link services, and physical hardware remain open.

1. Build a frozen, unsigned appliance candidate and install it on a disposable VM disk.
2. Unlock the console and open **Settings → Diagnostics & recovery → Run checks**.
   Expected: existing network/root/Wi-Fi diagnostics remain present; monitoring and private-link states come from the Rust service. No terminal is required in the normal interface. Active processes do not claim hub reachability or agent readiness.
3. In the disposable trial, stop the host-control service, then run the graphical check again.
   Expected: a visible operation failure and an available retry/close path; no fabricated success or silent fallback to old results. Restore the service and retry. A retained job is observed without restarting it; interrupted or missing history produces a clear error and a subsequent explicit new check returns results.
4. Lock/unlock and restart the trial, then repeat the graphical check.
   Expected: owner authentication is still required, the service runs under its restricted account and the socket is private. Monitoring/link remain separate background services.
5. Delay the reply just after the controller accepts a diagnostic job and restart the graphical console. Unlock and reopen Diagnostics. Compare `anima-osd job-list` before and after reopening.
   Expected: the same request and operation IDs are recovered. The next explicit check after the result creates a fresh job.
6. Compare compact and portrait displays. Check that diagnostic rows remain readable and the controls work with the keyboard.

Result: Open. No physical-hardware, real-account, full-appliance UI, speed or ISO-size result is claimed.


### HT-127: final graphical and hardware acceptance of the Rust OS continuation (OS3-R4/R5/R6/R7)

The preview includes a graphical node console and native session, update, and install controllers. OS3-R5 rebuilds the Qt Python bindings with build-only generator dependencies. The [smaller preview validation record](research/spare-computer-os/runtime-packaging-2026-11-21.md) documents the packaging baseline. The [integration candidate results](research/spare-computer-os/redesign-implementation.md#signed-update-of-the-frozen-integration-candidate-2026-12-02) record the fresh install and signed rehearsal. The [revised Calamares review](research/spare-computer-os/redesign-implementation.md#installer-authorization-feedback-2026-12-02) records the authorization styling on the rebuilt ISO. The operator deferred physical Wi-Fi, display, touch, real account, and responsiveness acceptance to the final step.

1. Boot the locally built preview ISO on an explicitly selected spare UEFI machine. In Calamares, connect Wi-Fi, change orientation, let one preview expire and keep another. Review storage without authorizing any disk until its identity is correct.
   Expected: controls remain reachable; orientation restores after timeout and persists only after Keep; unselected/USB/busy disks are not erase targets.
2. Install only to the explicitly selected disposable target, remove the USB and boot. Unlock the graphical console. Visit Overview, Network, Storage and Settings at the machine's normal scale.
   Expected: the familiar visual design remains, no normal flow requires a terminal, no controls overlap or leave excessive unused space, and network/display settings survive reboot.
   With **Reduce interface motion** enabled at the end of installation, check that the first installed lock screen shows a still hero. After unlocking, confirm the choice under **Settings → Display & accessibility**, switch to **Follow system**, and reboot to verify the new choice takes precedence.
   With landscape and portrait displays attached, select each under **Display & accessibility** and confirm the orientation matches that monitor before applying anything. Preview a change on one display. Revert once, then repeat and keep it. The selected display should still be selected, and its orientation should match the result. Check both monitors after reboot.
   On the disposable system, confirm Overview shows CPU, memory and uptime, with a battery badge on a laptop. Stop the local host-control service, wait for the snapshot to expire and verify the console shows unavailable readings. Restart the service and verify that the values recover while the console stays open. During the outage, verify lock and screen-off remain usable.
   Open Activity and check that recent service transitions show a time and a readable status with the hub disconnected. In the same authenticated session, begin and cancel a disposable maintenance hold. Verify Local console actions records the local account and result. Reboot the disposable system and confirm these action receipts remain available after unlocking. Compare the Builds section with a disposable build in Workloads. Lock from Activity, then unlock and check that it reloads. At narrow widths, confirm the navigation icons have accessible names and tooltips.
   In a managed Code workspace, trigger a disposable Codex approval or question. Overview should show **Needs you** and link to Activity. Activity should show the correct workspace and generation. Open the same session in Code, respond there and confirm both console views clear within one refresh. Repeat with Claude. Stop a runner during an observation and verify Activity reports an incomplete check when no complete sample is available.
3. Choose Sign in directly from Overview. Cancel once, then complete the provider sign-in and explicitly Add this computer with a real test account.
   Expected: cancel closes the provider view; sign-in does not add the machine before consent; failures offer retry; the machine appears once and monitoring/link state is truthful.
4. Open Settings → Diagnostics and Updates. Run diagnostics; check a properly signed compatible preview update when one is available, stage it and explicitly restart. Confirm fallback/rollback on this test device while retaining a disposable workload sentinel.
   Expected: phase/byte progress remains visible while other pages respond, no download automatically activates, and recovery preserves identity and workload data.
5. Lock and unlock, restart, and compare pointer/keyboard navigation, screen-open delay and idle behavior with the prior preview on the same machine.
   Expected: background compute continues while locked; focus remains visible; perceived responsiveness and display quality are acceptable. Record hardware and measured delays rather than inferring them from language choice.

OS3-R6: On 2026-11-22 the operator rejected the Network layout in the VM and asked for the corrected preview to reopen after validation. Review the revised installer and installed Network pages: Ethernet status, Wi-Fi list, contextual connection controls, password entry, and adapter/radio/scan states. Automated fixture checks do not qualify real Wi-Fi hardware. The same review requested compact icon-led installer Settings, a clearer disk Review summary, and door artwork with a stationary-progress note on Install; these remain subject to the operator’s graphical acceptance.

OS3-R7: In the secure sign-in window, choose **QR / code**. The panel should be centered and the entire QR should be visible, including its white border. Scan it with a real phone’s camera. The sign-in page should open with the displayed confirmation code. Also open the copied link on another computer, and confirm the account before explicitly adding this computer. Separately paste an enrollment code and hub address generated on another machine. Check expiry/cancel and failed enrollment. From the locked console, use the labelled Turn screen off button without unlocking. Also check the labelled footer action after unlocking. Wake with keyboard/mouse/touch, and confirm that background compute remains active and the local console stays locked. Hardware panel power-off and touch wake require physical checks; VM black-screen tests do not prove them.

Result: Open; deferred to the final step by the operator. No production release is authorized.

### HT-130: the editor of the composer of Code in the desktop application (TC4)

Built on the branch `code/stage-4-composer`: `apps/client/src/lib/code/composer/`, shown on the page `/code-kit/composer`
of a development build. The editor is our own, over the Markdown of the prompt. Its tests run in jsdom, and its pictures
are taken in WebKit with typed keys only. The branch `code/composer-finish` adds tests in WebKit that send the events of
an input method; no real input method was used. Not covered: a real input method (Japanese, Chinese, Korean, dead keys,
the accent menu of a held key), the dictation of macOS, a
paste from a different application, a drop of a file from the Finder into the window of the desktop application, and the
speed with a prompt of many thousand characters.

1. Start the desktop application in development and open `/code-kit/composer`. Click the first card.
   Expected: the card shows a focus ring and the caret is in the editor.
2. Type `**bold** and *italic* and a line that starts with "- "`.
   Expected: the words are drawn bold and italic, the markers show only while the caret is in them, the line is a list item.
3. Press ⌘Z until the editor is empty, then ⇧⌘Z.
   Expected: the text goes and comes back in steps, and the caret is where it was.
4. With a Japanese or Chinese input method, type a word and accept a candidate.
   Expected: the candidate window stays open while you type, and the accepted word is in the text one time.
5. Use the dictation of macOS (Fn twice) in the editor.
   Expected: the spoken words are in the text one time.
6. Copy a paragraph from a different application and paste it.
   Expected: the text is there as plain Markdown, with no styles of the source.
7. Type `Read @comp` and press Enter on the first row of the list.
   Expected: the list hangs over the card, and the choice is one chip with a space after it.
8. Drag a picture from the Finder over the first card and drop it.
   Expected: the card takes the accent line while the picture is over it, and the picture is a tile over the editor.
9. Start a line with "- ", press Tab, then press Escape and Tab.
   Expected: the first Tab nests the list line; after Escape the next Tab moves the focus out of the editor.

Result: Open.

### HT-137: the queue of the composer of Code (TC4)

Built on the branch `code/composer-finish`. The thread runner keeps no queue, so the composer keeps one in the window:
a message that is queued while a turn runs goes as the next turn when that turn ends. Its tests run the composer over
a made-up runner; nobody has tried it with a program that runs.

1. In the desktop application open a chat of Code and send a prompt that takes the program a minute. While it works,
   type `then say the word done` and press ⌘Enter.
   Expected: the editor is empty and the message is a dashed bubble over the composer, with "Send now", Edit and Remove.
2. Wait for the turn to end and touch nothing.
   Expected: the bubble goes, the message is in the chat as your prompt, and the program answers it. It was sent one time.
3. Send a long prompt again, queue two messages with ⌘Enter, and press Stop.
   Expected: the turn stops, both bubbles stay, and a line under them says that you stopped the turn and the queue waits.
   Nothing is sent.
4. Press "Send now" on the second bubble.
   Expected: it goes as a turn; when that turn ends the first bubble goes by itself.
5. Queue a message while a turn runs, open a different chat before the turn ends, wait a minute, and come back.
   Expected: the message was not sent to the other chat. It goes to its own chat, at the latest when you open it again.
6. Queue a message, press Edit on it, change its words while the turn ends, then press Enter.
   Expected: nothing was sent while the message was open; the changed words go, one time.
7. Queue a message and close the application.
   Expected (a known limit, not a fault): the message is gone when you start the application again.

Result: Open.

### HT-142: the files of the composer of Code (TC4, TH111)

Built on the branch `code/composer-attach`. The composer sends each file to the thread runner in parts of 2 MiB
(`attach`, `attach_more`), shows how far it is, and names the files in the `send`. Its tests run it over a made-up
runner with the frames of the real one; nobody has tried it with a program that runs, with a real drop from the
Finder, or with a real paste. The page passes the calls to the composer only when the UI change that follows this
branch is in the build.

1. In the desktop application open a chat of Code and press the paperclip. Choose a PNG picture of less than 1 MB.
   Expected: a tile with the picture shows over the editor. The send button cannot be pressed for a moment, then can.
2. Type `what is in this picture?` and press Enter.
   Expected: the tile goes, the prompt is in the chat, and the program describes the picture.
3. Drag a text file of about 20 MB from the Finder onto the composer.
   Expected: the card shows its drop state; then a row with the name of the file and a number of percent that rises
   in steps. While it rises the send button says that an attachment is still being read.
4. While the number rises, press the X of the row.
   Expected: the row goes at once, and the send button can be pressed again when there is text.
5. Drag a folder from the Finder onto the composer.
   Expected: nothing is attached, and a line under the editor says that a folder cannot be attached.
6. Copy a picture in Preview (⌘C) and paste it in the editor (⌘V).
   Expected: a tile shows, as in step 1.
   Then copy a text file in the Finder (⌘C on the file) and paste it in the editor.
   Expected: a row with the name of the file shows. Copy a folder in the Finder and paste it: nothing is attached,
   and a line says that a folder cannot be attached.
7. Attach a picture of more than 10 MB.
   Expected: no tile; a line under the editor says that the file is too large to attach.
8. Attach a file whose name has a mark of direction or brackets, for example `<b>note<b>.txt`.
   Expected: the row shows the name with `_` in place of each such mark (`_b_note_b_.txt`), as plain text.
9. Attach a file, wait until it is ready, and remove it with its X. Then send a prompt with no file.
   Expected: the prompt goes with no file.
10. Start a long turn, attach a file, type a message and press ⌘Enter (queue).
    Expected (a known limit): the message does not go, and a line says that a queued message takes no files yet.
    Press Enter in its place: the message goes into the running turn with its file.
11. Attach a file of about 40 MB and open a different chat while its number rises. Come back.
    Expected (a known limit): the file is not attached; no part of it went to the other chat, and the runner was
    told to drop what it had of it.
12. Attach a file, wait until it is ready, do not send, and come back after more than one hour. Send.
    Expected (a known limit): the runner dropped the file after one hour, so the send is refused with words. Remove
    the file, attach it again and send.
13. Attach a HEIC photo of an iPhone of more than 10 MB and less than 50 MB.
    Expected: a tile shows and the photo goes with the prompt as a file: the runner takes HEIC as a file, with the
    limit of a file.
14. Attach a file to the unsent text, open a queued message with its pencil, attach a second file there, and open
    a different queued message.
    Expected: the second file is gone. Cancel the change: the first file is back with the unsent text.

15. In a signed desktop build, open Side Chat from a completed local Codex turn. Drop a PNG and a plain text file
    onto the child composer, then drop a spare file outside either composer.
    Expected: the child displays the PNG thumbnail and the text file. The spare drop leaves the page in place.
    The parent keeps its existing draft and files. When the person sends the child prompt, both chosen files go
    with that child prompt under its read-only access.

Result: Open.

### HT-150: the `/` and `$` lists of the composer of Code (TC4S)

Built on the branch `code/slash-runnable`. The `/` list of the composer shows only a command that can run now. With
the runner of today it is `/model` when the runner can change the model of a chat, and nothing else: the program's
own commands and skills wait for a call of the runner (row TC4S). The tests run it over made-up lists; nobody has
tried it in the installed application.

1. In the desktop application open a chat of Code with Claude Code. In the composer type `/` as the first character.
   Expected: a list over the composer with `/model` and its words, or, with a runner that cannot change the model,
   the words "No matching command." There is no row `/clear` and no row that says that the runner has no such
   command.
2. If `/model` shows, press Enter.
   Expected: the `/` goes from the editor and the model picker opens.
3. Type `see /` (a `/` after other words).
   Expected: only `/model`, or "No matching command."
4. Do steps 1 to 3 in a chat with Codex.
   Expected: the same as for Claude Code.
5. Open the page of a new thread (no thread yet) and type `/` in its composer.
   Expected: `/model` only.
6. Press Escape.
   Expected: the list closes, and the `/` stays in the editor.
7. In an idle local Codex thread registered to a worktree with a repository skill, type `$`.
   Expected: the catalog lists the skill with its source. Choose it by keyboard and open its draft card to see the scope
   and skill file. The operator can remove the card before sending.
8. Select the skill again and send a message asking Codex to use it.
   Expected: the real provider receives the selected skill. Repeat with a typed reference and Escape. The next message
   contains the literal reference and has no selected skill.

Result: Open.

### HT-147: Anima OS private SSH and graphical remote desktop (OS3-R8)

Built on `os/remote-access`. Installed OS SSH and RDP listen only on loopback and are reached through the existing private link. Disposable-VM acceptance covers the services and protocol boundary. A real private hub, GUI trust flow and physical screen behavior still require operator acceptance.

The frozen-image release fixture also checks VNC through a disposable
private link. It refuses a mismatched certificate and a wrong password,
authenticates the installed admin, reads the locked framebuffer and
verifies a remote pointer event on the local shared X display. It checks
VNC certificate and port-choice persistence alongside SSH and RDP.

1. Upgrade the OS, retain its enrollment and open its device in your private hub. If disabled there, enable SSH port 22 and RDP port 3389, with user `admin`.
   Expected: existing device identity, permissions and saved credentials remain unchanged.
2. From another machine signed into the hub, run `anima ssh <device>`, verify the host key and authenticate with the installation's admin password. Run `id -un`.
   Expected: the terminal prints `admin`; a wrong password is refused.
3. In the Anima GUI, connect using SSH, then RDP. Verify the RDP certificate and use the same admin credentials.
   Expected: SSH opens a terminal. RDP shows the shared graphical AnimaOS console. Unlock it with the admin password. No external port forwarding is required.
4. Disconnect and reconnect RDP, then turn off the physical screen using the OS control while the remote session is open.
   Expected: the remote session and workloads continue; physical input wakes the physical screen.
5. Restart the OS and reconnect from both clients.
   Expected: the SSH host key and RDP certificate remain the same, and both access paths still work.
6. Keep SSH and RDP open. On the OS, disable RDP from Private remote access or run `sudo -u anima-daemon anima-link ports -state /var/lib/anima-link off 3389`. Repeat with VNC.
   Expected: connected clients on that protocol disconnect, new sessions are refused, and SSH and the shared console keep running. Re-enable the protocol and verify a fresh session works. Disable it again, reboot and confirm the choice persisted.
7. Revoke the requesting user's device/session permissions in your hub and retry.
   Expected: the hub denies access before remote login. Restore your intended permissions afterwards.
8. With sessions open on a disposable enrolled device, delete its record from the hub using `anima device delete <device>`.
   Expected: its SSH, RDP and VNC sessions disconnect. The hub refuses unused tickets and records who ended the sessions. A session to a second device keeps running.

Result: Open.


### HT-165-private-access: Automatic OS remote access and simple SSH setup (OS3-R11)

State: Open

Built on `access/automatic-setup`. Automated hub tests exercise authenticated announcements,
private-address scope and owner overrides; the client test covers the minimal setup submission.
Actual account/device and service startup timing remain for acceptance after deploying the matching
hub and OS versions. This is not included in the already published 20261123013635 image.

1. Upgrade an enrolled OS whose device has never had SSH/RDP configured. Keep the hub online.
   Expected: both connections appear with user admin and standard ports without re-enrollment or editing settings.
2. Connect from the CLI and GUI using the OS admin password and existing trust confirmation.
   Expected: terminal and graphical sessions work through the private server; no LAN forwarding is needed.

On a fresh installation, use an install code from `anima link install <name>`
against a self-hosted Hub with its private link enabled. Verify that the
node appears under its link address, monitoring survives reboot, and
SSH, RDP and VNC each accept an authenticated session from an Anima app.
Repeat the enrollment entry point with `sudo anima-enroll --install-code`
on a second disposable node. If a claim fails after pairing, make a new
code for the same link name and verify that it completes enrollment using
the saved identity.

On a fresh disposable AnimaOS installation, interrupt private-access initialization
after the pending policy is saved and before the link port list is published. Boot
again and enroll normally. Expect SSH, RDP and VNC to be offered with the admin
username over the private link. In separate fixtures, keep an existing SSH/RDP-only
list and an explicitly empty list through boot. Expect both lists to retain their
saved choices and a fresh device record to initialize only the enabled protocols.
Delay the VNC listener until more than a minute after the first daemon
announcement, then start it. Expect the Hub to initialize VNC after the next
30-second remote-access observation and telemetry push. Complete VNC
certificate approval and admin authentication from the Anima app using the
new installation. Use **Open view-only session** in the RDP
and VNC toolbars to open each viewer alongside a control session. From the viewer, send
keyboard, pointer, touch and clipboard input and resize the client. Expect the
shared console to remain unchanged while the viewer continues receiving updates.
Confirm the control session can still operate the console and that lock state
matches in both viewers.

While a disposable graphical transport is open, check the connection count
on the lock screen and in the native sign-in and administration terminal
headers. At 640×480 the confirmation code, sign-in actions and terminal
close button must stay visible. Close the transport and confirm that the
native count clears on the next observation.

In that disposable installation, open **Settings → Private remote access**.
Disable VNC and stop the RDP service, then select **Check again**. Expect
SSH to pass its local protocol check, RDP to report unavailable, and VNC
to show that private access is off. Restore RDP and explicitly re-enable
VNC. Check again and verify each protocol by opening an authenticated
session from the Anima app.

Open **Overview → Connection details** after enrollment and compare its
three local observations to Settings. With interrupted defaults in a
fresh disposable VM, select **Retry default setup**. Verify that the
initializer and private link start without a reboot or another
enrollment. Repeat with an empty port list already saved during the
interruption and verify that it stays empty.

3. Disable SSH in the device settings, restart the OS, and wait for its next report.
   Expected: SSH stays disabled. Custom RDP settings and saved credentials also remain unchanged.
4. On another device with SSH available, choose Set up, enter its login name and optionally its password, then Enable SSH.
   Expected: the connection is configured and tested; connection failures are shown. Advanced settings remain available for keys/nonstandard ports.
5. For a device without an SSH server, run the same setup.
   Expected: a connection failure, never a false claim that the server was installed. Installing/enabling host SSH on arbitrary operating systems is not implemented by this connection-settings change.
### HT-163: the Git actions of a thread, when a person can reach them (TC7, steps W1 to W4)

Built: the Git engine, the runner calls (W1), and the local command (W2). The tests use made repositories in temporary folders and a launcher that stands in. The command tests use a made runner socket. They do not cover: the installed runner and command together, a real remote with the credentials of the person, a real hook of a repository, the records folder on a shared Mac or without Full Disk Access, Windows, and the words on the page.

Synthetic upgrade tests cover interrupted W1 removal with a partial or missing worktree. Recovery metadata and rename parents are synced before a completed receipt is released; source review and normal filesystem tests do not simulate power loss or establish storage-device persistence guarantees. Crash recovery remains an installed-system check.

To check W2, start a thread in a worktree as in HT-169. Use the command prefix `anima code git --thread <thread ID> --repository <worktree folder name>`.

1. Run `status`, then `checkpoints` and `changes` after the first turn.
   Expected: the thread's branch and the files that changed. Checkpoints show turn 0 and the completed turn. Changes show a patch and a reviewed snapshot.
2. If status lists Git settings to accept, read them and run `trust --shown <acceptance digest>`. Run `commit -m "Check the CLI" --reviewed <reviewed snapshot>`.
   Expected: the command prints the commit. In the worktree, `git show HEAD` shows the changes from the snapshot.
3. On a disposable worktree, run `revert 0` and confirm.
   Expected: revert restores the files at turn 0 and shows an undo ref.
4. Put a note in the worktree and add its name to `.gitignore`. Run `remove` and confirm.
   Expected: the active worktree path goes away. The command prints the saved ref and the recovery directory. The ignored note is in the recovery directory and is absent from the saved Git ref. Run `remove` again with the same thread and repository. It returns the same original and recovery paths.

To check the W4 timeline review, complete two separate edits in a registered worktree. Choose Review this turn on the first completed turn, open its edited file, and mark it Viewed. Check that the panel shows the first turn’s patch, checkpoint and worktree beside the draft. Choose the second turn and check that its patch and Viewed mark belong to that turn. Reload and repeat with an earlier turn while its transcript and checkpoint are retained. A completed turn without a linked checkpoint shows an unavailable state and offers Refresh.

To check the W4 reviewed commit, open the uncommitted Changes panel of a registered worktree and choose Review for commit. Compare the file patches, worktree location, and branch shown in the dialog. If Git settings require acceptance, inspect the runner’s list and accept it before reviewing the patch. Make another edit after opening the preview, then commit the reviewed snapshot. Verify the commit contents and that the newer edit remains uncommitted. A truncated or binary preview offers guidance to inspect the files before committing.

To check the W4 reviewed push, prepare a feature branch in a disposable registered worktree. Open Details and choose Review push. Compare the local commit, branch and redacted destination. Confirm only after checking the remote. Verify that the remote received the reviewed commit and the details card reports the pre-push hook outcome. Repeat with a new destination accepted from the CLI while the preview is open. Expect a refusal and inspect both remotes. Verify that the draft is still present and that opening the pull request page is a separate action.

To check the remote branch, push the worktree branch from a terminal in a disposable repo. In Details, choose Check remote branch. Verify it reports the remote commit and observation time without creating a tracking ref. Reopen Details and check the saved observation. Change the push destination without accepting it and verify that a fresh check is refused. Run `ask-remote` with the W2 command prefix on a disposable unreachable destination and verify that the result reports a failed check without showing credentials.

To check the W4 file-only restore, open the Changes panel for an older turn of a disposable registered worktree. Choose Preview file restore and inspect how the current files would change. Edit a reviewed file after the preview and confirm. Expect a refusal asking for a fresh review and verify that the edit is still present. Review again and restore. Verify the selected files, preserved conversation and later checkpoints. Choose Undo file restore and confirm that the pre-restore files return. On a repeat, try undo after an unrelated edit and verify that the newer work stays in the worktree.

To check the W4 pull request opener, use a disposable GitHub or GitLab repository with a default branch already on the forge. Start a registered worktree thread, review and commit changes on its feature branch via W2. In desktop Code, open Details → Version Control → Open pull request page before pushing. Expect guidance to push through Anima and no browser launch. In the same thread and worktree, run `push` with the W2 command prefix. Choose Open pull request page again. Expect the system browser to show the forge form with the repository, default branch and pushed feature branch. No submission is needed to check this action.

For the remaining checks, use the page when W4 is available. The remote query and the hook and LFS notices also require the separate remote step in Section 6.0.2 of [agent-threads.md](proposals/agent-threads.md).

1. In a repository with a `pre-commit` hook, commit from a thread in Accept edits, then from a thread in Full access.
   Expected: the first commit runs no hook and says in a short line that the hooks of the repository were skipped; the second runs the hook.
2. Push a branch of a thread through Anima to a private remote. Then push one more commit with `git push` in a terminal, and look at the status of the thread.
   Expected: no prompt for credentials that Anima shows; after the question to the remote the status says "pushed" for the commit that the remote has, however it came there; the upstream is not written into the settings of the repository.
3. Remove a worktree that has files that are not committed, with one large file tracked by Git LFS.
   Expected: the removal names the saved ref and the directory with the complete worktree. The large file remains in the retained directory and can be checked out from the saved ref.
4. Start a thread in `/Users/Shared`, and one in the home folder.
   Expected: the first is refused with words that say why; the second starts with the warning of THR-041.
5. Open a project that was made with `git clone --shared`, and a project on Windows.
   Expected: a refusal in plain words for the first; "not available on Windows yet" for the second.
6. Look at the folder of the records (`/Users/Shared/anima-<uid>` on a Mac) as a different user of the same Mac.
   Expected: that user cannot list it or read it.

Result: Open.
### HT-164-bootstrap: One-action local SSH setup (OS3-R12)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on `access/ssh-bootstrap`. The shared helper is called by the desktop SSH switch and `anima link enable-ssh`. Native macOS and Windows installation and system authorization dialogs have not been verified. The operator waived the Mac-before-push check for this change.

1. On an enrolled computer without an active SSH server, turn on SSH in Settings. Approve the operating system’s administrator prompt.
   Expected: the server is installed if needed, the switch turns on after SSH is ready, and no router port forwarding is needed. The new server listens only on 127.0.0.1.
2. Connect through the private hub with the local account and verify its host key. Restart the computer and reconnect.
   Expected: login works and the host key stays the same.
3. Turn SSH off, then on again. Cancel administrator authorization if requested.
   Expected: turning off needs no elevation. A cancelled setup leaves the private port off and shows an error.
4. Repeat setup on a computer with a working SSH service and custom configuration.
   Expected: its configuration and host key remain intact.
5. Run `anima link enable-ssh` from an interactive terminal on an enrolled computer.
   Expected: native authorization, then the current username and Ready. Piped invocation is refused before setup.
### HT-156: the draft page of Code and the menu Add project (TC8, TC9)

Built on the branch `code/draft-start` (R-394). New thread opens the draft page of T3 Code; the first send starts
the thread; Add project opens the palette of T3 Code, and Local folder lists folders through the runner. The tests run the
page over a made-up runner in the real order of its answers; nobody has tried it with the real runner and programs.

1. In the desktop application open Code, open a thread that has a folder, and press New thread.
   Expected: no form. The heading "What should we build in {project}?" over the composer; the model picker is in the composer.
2. Type a short prompt and send it.
   Expected: the thread starts and opens by itself, with your prompt as its first bubble. No message "not found".
3. Press New thread, then "or start without a project".
   Expected: the heading "What should we work on?" with "No project" under it. A send starts a thread in a new folder under `~/Anima Scratch/`.
4. Stop the Anima daemon, press New thread, type a prompt and send it.
   Expected: a line under the composer says why the thread did not start, with Retry; the text stays in the editor. Start the daemon and press Retry: the thread starts.
5. Press New thread, click the project name, and choose "Add project".
   Expected: a palette in the middle of the window with the group Sources: New project, Local folder, Git URL, GitHub repository. New project and Local folder are enabled. Git URL and GitHub repository remain disabled.
6. Choose Local folder, go into a folder with Enter, go back with Backspace, then choose "Add this folder".
   Expected: the folders of your home folder, then of the chosen folder; Backspace goes up one folder; the draft now names the added folder.
7. Choose Add project, then New project. Enter a name and the absolute path of an existing parent folder. Check the destination, then press Create project.
   Expected: progress while the runner creates the folder and Git repository; repeated presses cannot submit twice. The confirmed project is selected without starting an agent. Reopen Code: the empty project remains in the picker.
8. Try a name with a slash and a relative location, then an existing destination or a parent without write permission.
   Expected: invalid fields are identified before submission. Runner refusals retain the fields and explain the failure; correct them and retry. An uncertain result never selects an unconfirmed project and advises checking the folder before retrying.
9. Use the New project dialog by keyboard, in light and dark themes, a narrow window and enlarged text.
   Expected: focus stays in the dialog, labels identify both fields, the destination wraps, and errors and buttons remain readable. Cancel closes an idle dialog; an in-flight request cannot be dismissed or duplicated.

The New project slice is built on `code/new-project-ui` over TH60A. Synthetic tests exercise the real client response parser and draft UI; real filesystem creation and rendered desktop checks remain open.

Result: Open.

### HT-154: the keys of Code on Windows (R-399)

Built in the key table of the client (`apps/client/src/lib/code/palette/keys/web.ts`). The tests read the table; nobody has
pressed the keys in the desktop application on Windows.

1. On Windows, in the desktop application, open Code and press Ctrl+Shift+U.
   Expected: a new thread with no project opens ("What should we work on?").
2. Open a thread and press Ctrl+Shift+Y twice.
   Expected: the right panel opens, then closes.
3. Press Ctrl+Shift+B.
   Expected: the details card opens or closes; the right panel does not change.
4. On a Polish or Hungarian keyboard layout, type ń (AltGr+N) and { (AltGr+B) in the composer.
   Expected: the characters are typed; no thread starts and no panel moves.

Result: Open.

### HT-157: settled threads, outside sessions and the marks of the programs (R-397, R-396)

What the sidebar of Code shows in the installed application. The gallery pictures are made over a made-up runner.

1. Open Code with threads in each state, including threads that you started in a terminal with `claude` or `codex`.
   Expected: only local Anima-started threads appear. Settled Anima threads are in the Settled shelf; terminal-started/imported sessions are absent from every shelf, search and history surface (TC2L; HT-187).
2. Look at the rows of the main list.
   Expected: each row shows the mark of its program (Claude or OpenAI), not its name, in the text colour.
3. Open the model picker of the composer.
   Expected: each provider has its own mark, in the text colour, and the list of models is there before any thread starts.

Result: Open.

### HT-155: the icons of the Devices list (R-393, R-395)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Not built yet (Phase I of ui-site-language-plan.md). The entry is here so that the look is checked when it is built.

1. Open Devices in the desktop application with a Mac, a Pop!_OS computer and, if there is one, an Anima OS computer.
   Expected: each metric of a row has its icon and its word.
2. Look at the operating system of each row and of each device header.
   Expected: Pop!_OS and Anima OS have their own marks, in the text colour.
### HT-152: an approval by a device for a reveal (E0-6 T6; K-E5 Section 3a; OD-E20, OD-E27 to OD-E31)

Not built. The hub part is task T6 of [extensions-plan.md](plans/extensions-plan.md); the key, the notification and the approve screen are of the mobile and desktop streams. The gates cannot prove the check of the operating system (Face ID, Touch ID, the password, polkit), the notification on a phone, or a second device. Do these steps when T6 and the clients are built.

1. On a hosted hub, with the app on a Mac and on a phone, and no approval key yet, open the app on the phone.
   Expected: the phone enrols its approval key with no email; the Mac shows the new enrolment and the device list shows its kind of check (Secure Enclave).
2. On the Mac, ask to reveal a password record.
   Expected: the Mac says that it waits for a device; the phone and the Mac get a notification that names the action, "a password", the asking device and the time, and no record name or value.
3. On the phone, open the request and approve it with Face ID or the passcode.
   Expected: the request shows the asking device and its address first; after the check the Mac shows the value.
4. Ask again, and deny on the phone.
   Expected: the Mac says the request was denied, and the phone offers to sign the asking session out.
5. Ask again and answer nothing for 5 minutes.
   Expected: the request expires; the Mac says so.
6. On a Linux computer with the app, approve a request.
   Expected: the polkit password prompt of the desktop shows; the device list shows TPM or key ring.

Result: Open.

### HT-151: `anima auth login` by a one-time code (cli-mcp T16 and T17, HM-T40; R-381)

Built locally at `f20798363` (test follow-up `61ee68a98`) on `cli/account-signin`, with site commit `e20c129` and cloud commit `de308a5` on their isolated `cli/browser-signin` branches. Not deployed. The gates cannot prove a browser on a second device, live WorkOS approval, or a real VPS. Run after a coordinated test release. Rich status provenance remains planned; `auth sessions` supplies approval/last-use/expiry metadata.

Local validation (2026-11-24): 6,015 client tests, 826 deployment tests and 753 Headscale tests passed. The site and cloud suites passed, as did Rust lint, client build and the focused authentication and installer checks. The full Rust run passed 7,893 of 7,898 executed tests. Two GitHub URL expectations were corrected for the fixture's actual public origin and passed on rerun. Three tests still fail serially in code unchanged from `origin/dev`: `stay_awake::tests::holds::a_hold_program_that_ends_at_once_was_refused`, `this_machine::tests::vpn_client::the_vpn_address_is_the_one_the_anima_client_reports_even_beside_a_lower_overlay_address`, and `run::tests::stopping::a_migration_that_runs_past_its_limit_is_stopped_and_the_run_fails`. These remain validation blockers; no all-gates pass or release acceptance is claimed.

1. On a computer with only `anima`, run `anima auth login`, choose "A hub of your own" and give the address of your hub.
   Expected: the command shows a short code, the address of the page `/device`, and its ten-minute lifetime; no password is asked.
2. Open the page in a browser where you are signed in, and type the code.
   Expected: the page shows the name of the computer, its address, the time and the plain words of what the command line will get; after Approve the terminal confirms the hub and user without printing the credential.
3. Run `anima auth status`.
   Expected: the hub, the user and credential source, with no token, not even masked. `anima auth sessions` shows approval, last-use and expiry metadata; richer status provenance remains planned.
4. Repeat step 1 with "Anima account", and approve at `anima.ing/device`.
   Expected: no address is asked; the command signs in to the hub of the account.
5. Type five wrong codes in the page, then try again.
   Expected: further attempts are refused during the ten-minute lockout.
6. Run `anima auth logout`, then `anima auth status`.
   Expected: signed out, exit code 4; the list of sign-ins in the app no longer shows that computer.

7. On a disposable VPS with a dedicated non-root user, run the published `/install` bootstrap after verifying the coordinated release is available. Complete browser approval on another device.
   Expected: the programs install first, the private link connects, and the daemon enrolls. No password or token is pasted into a command line. `--cli-only` installs without signing in; `--enable-linger` explicitly enables operation after logout and reboot.
8. Close and sign out of the approving browser, then run CLI commands on the VPS, restart its user services, and run again.
   Expected: the remote session remains valid with no fixed or idle expiry. Explicit revocation from Settings → Command-line approval and sessions ends it. An app-adopted local credential still ends with its app session.
9. Repeat installation and sign-in; briefly interrupt the network during link readiness.
   Expected: an existing app-owned unit is refused, an owned running unit is reused, and loss of network readiness never restarts the unit. No existing hosted workload is interrupted.

Result: Open.

### HT-153: one sign-in for the app, `anima`, the daemon and the threads (E0-6 T8, cli-mcp T14 and T15, U14, TH114; R-383, R-382)

The app-to-CLI handoff is implemented on `cli/account-signin`, including startup adoption, serialized issuance and logout, and reuse of the exact linked child across reloads. It needs a rebuilt app and CLI. The silent PATH setup (T15) and thread-scoped tokens/modes (TH114) are still separate unfinished work; this repair does not claim those checks passed. Source security review accepted the authentication and standalone installer scope on 2026-11-24. Live checks below remain open.

The daemon part (U14 of daemon-and-hub-update-plan.md, R-382) is built on the branch `feat/u14-enrol-every-hub`. At the sign-in and at each start, the app installs the daemon of this computer on each hub, not only on a hosted hub (`installDaemonOnThisComputer` in `apps/client/src/lib/desktop/daemon/here.ts`). On a hub of the person that does not list this computer, the app first adds it: at its VPN address when the app reaches the hub at its own address, else at its link address (`apps/client/src/lib/devices/enrollment/own-hub-computer.ts`). After an install, one line at the foot of the window says that the daemon is installed and what it reports. The tests use a fake hub and a fake shell. They did not run the real VPN client, the real enrolment of the daemon at a hub, the unit of the user, or the line in a window of the app. They did not check a person whose role may not add devices. On a Mac, the read of the VPN client can start a Tailscale application that the person quit (DEF-005): the app reads it one time for each install that finds this computer.

1. On a fresh Mac (or a new user account), install the app and sign in, on a self-hosted hub and then on a hosted hub.
   Expected: with no click, the daemon is installed and enrolled, `anima` is in `~/.local/bin`, and one line names the shell profile that got the line of `PATH`.
1a. (U14) Before step 1, on the self-hosted hub, delete this computer from Devices if it is there, and connect the VPN client of this computer to the VPN of the hub. Do step 1 on that hub, then wait one minute.
   Expected: with no click, Devices lists this computer as a workstation in the site VPN at its VPN address. A line at the foot of the window says "The daemon is installed on this computer" and what it reports. After you click OK, the line goes. Some minutes later the page of this computer shows metrics from the daemon. `tail -20 ~/Library/Logs/ing.anima.desktop/*.log` has the lines "this computer is a device of the hub now" and "try 1 of 5: installed".
1b. (U14) Quit the app and open it again.
   Expected: no line at the foot of the window, no second device for this computer, and the log has "the daemon reports already".
1c. (U14) On a computer that reaches a self-hosted hub through the link (the hub address in the app starts with `http://127.0.0.1:`), do step 1a there.
   Expected: as in step 1a, but the device is in the site Link at the link address of the computer.
2. Open a new terminal and run `anima auth status`.
   Expected: signed in, the token kind "adopted from the app"; no `anima auth login` was needed.
2a. On the hosted hub, run `anima context list`, then `anima device list` with no `--hub`.
   Expected: the context `app` is current and names `http://127.0.0.1:` and the port of the link; the list of devices shows. Signing in to the app again (a new claim) keeps `anima` signed in.
2b. On a test Mac that is signed in to the app, quit Anima, turn off its network connection, and reopen Anima. Open Settings > App and tools, then restore the network connection.
   Expected: the Command line tool row reports that sign-in is waiting or retrying, and then reports that the command line is signed in. If the row reports failure after the retries, select Retry sign-in when the hub is connected. Run `anima auth status` and start a fresh coding-agent session that lists Anima's tools. Both use the hub from step 2a without another sign-in.
3. Look at the shell profile.
   Expected: one line, marked as Anima's; signing in again adds no second line.
4. Start a Full access thread and have it run `anima device list` and add a private route.
   Expected: both work with no approval; the audit shows the thread and its mode.
5. Change the thread to Ask, and have it add a route again.
   Expected: the thread asks you to approve; after Approve the route is added.
6. Have a thread ask to reveal a password record.
   Expected: the request goes to the device approval (HT-152); the thread cannot approve it.
7. Sign out of the app, then run `anima auth status`.
   Expected: `anima` is signed out too.

Result: Open.
### HT-158: a Codex thread of the new form reads as it ran (R-402)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on the branch `threads/codex-rollout-items`. The tests read rollouts that were made by hand in the shapes of Codex
0.13x; nobody has read a real rollout of the new form in the application.

1. With Codex 0.13x or later, start a Codex thread in a test folder with the prompt `run pwd, then create a file named
   codex.txt that holds the word hi, then reply with the word ok`. Let the turn end.
   Expected: the turn shows the command `pwd` (or `pwd -P`) with its output, a change of `codex.txt` with the line `+hi`,
   and the reply `ok`.
2. Close the thread and open it again from the list of threads (so that it is read from its rollout file).
   Expected: the same steps as in step 1, in the same order, and no row named `exec` or `wait`.
3. Start a Codex thread with the prompt `run sleep 20 && echo done`. Let the turn end, then open the thread again from
   the list.
   Expected: one command row `sleep 20 && echo done` with the output `done`; no separate rows for its waits.
4. On the page of a new thread, choose a Codex model whose efforts list Ultra, and choose Ultra.
   Expected: the thread starts. A model whose list has no Ultra does not offer it.
### HT-169: a thread in a worktree of its own, and its checkpoints (TH116)

Built on the branch `threads/launcher-read-runs`. The runner makes the Git engine at its start, makes a worktree for a start
with `--worktree`, starts the program in it, and takes a checkpoint at each end of a turn. The tests use a made Claude Code,
a made repository in a temporary folder and a daemon with a state folder of its own. They do not cover: a real Claude Code
or Codex, a large repository (the first worktree of a project copies its history), a confined Codex thread (its reads run
in `codex sandbox`), and the records folder of the installed daemon (`/Users/Shared/anima-<uid>` on a Mac).

1. In a terminal, in a repository of yours with no uncommitted change, run
   `anima agents start --program claude-code --folder <the repository> --mode ask --worktree "add a line to the README"`.
   Expected: one thread ID. Your checkout stays on its branch, with no new file.
2. Run `anima agents running`.
   Expected: the folder of the thread is `~/.anima/worktrees/<thread>/<name of the repository>`.
3. In that folder, run `git branch --show-current` and `git status`.
   Expected: a branch `anima/` and 8 characters; the change of the agent is there and not in your checkout.
4. Repeat step 1 with `--program codex`.
   Expected: as steps 1 to 3. The first start of a large repository takes longer; no window asks for a permission.
5. Look at `/Users/Shared` with `ls -ld /Users/Shared/anima-*`.
   Expected: one folder `anima-<your user number>`, with access for you only (`drwx------`).

Result: Open.

### HT-159: an agent from Anima is as fast as from a terminal (R-403)

Built on the branch `threads/agents-priority`. The runner lifts the holder of the agent programs, and its own questions to a
program, out of the background priority of the daemon. The tests lift a child of the test; nobody has timed a turn of a
real program started from the application.

1. Install the build, quit each thread, and stop the holder (restart the computer, or end `anima-daemon holder`), so that
   the next thread starts a new holder.
   Expected: nothing; this makes sure that the holder is a new one.
2. While the Mac is busy (for example a long build in a terminal), start a Codex thread from the page of a new thread with
   the prompt `reply with the word ok`, and time it from the press to the answer.
   Expected: the thread starts; no words "did not answer".
3. In a terminal of the same Mac, at the same load, run `codex exec "reply with the word ok"` and time it.
   Expected: the time of step 2 is about the time of step 3, not many times longer.
4. Open the log of the runner: the file `runner.log` in the folder `threads` of the state folder of the daemon.
   Expected: no line "a program runs at background priority: the lift failed".

Result: Open.

### HT-213: the model launcher where AppArmor restricts user namespaces

Built on the branch `compute/l1-6c` (task L1-6c; R-327, R-347; contract K11 Section 9.1): the program
`anima-model-launcher` (`crates/model-launcher`), its profile, the checks of the daemon
(`crates/daemon/src/model/tree/launcher.rs`) and the admin step (`crates/daemon/src/units/launcher.rs`). The tests run the
launcher program and refuse lists that a test key signed; they cannot load a profile, run `sudo`, or start a runtime from a
list that the release key signed. `pop-os` has no restriction, so the tests that start a server there use the daemon
program as the launcher. Not built yet, so not in this check: the fetch of the signed list, its signing in the release
workflow, the launcher in the release files, and the dialog of the desktop application.

1. On the Ubuntu computer, run `sysctl kernel.apparmor_restrict_unprivileged_userns` and
   `cat /sys/module/apparmor/parameters/enabled`.
   Expected: `= 1` and `Y`.
2. Build the branch (`cargo build -p anima-daemon -p model-launcher`), copy `target/debug/anima-daemon` and
   `target/debug/anima-model-launcher` into one test folder, enrol the daemon, and run `anima-daemon install` from that
   folder in a terminal. Answer `n` to `Install the model launcher with sudo? [y/N]`.
   Expected: the three commands are shown before the question; after `n` the unit is installed, nothing is written to
   `/usr/local/libexec/anima` or `/etc/apparmor.d`, and the message names `launcher_missing`.
3. Run `anima-daemon install` again and answer `y`, then give the sudo password.
   Expected: `ls -l /usr/local/libexec/anima/anima-model-launcher /etc/apparmor.d/anima-model-launcher` shows owner root,
   modes `-rwxr-xr-x` and `-rw-r--r--`; `sudo grep anima /sys/kernel/security/apparmor/profiles` lists
   `anima-model-launcher` and `anima-model-runtime`; `/usr/local/libexec/anima/anima-model-launcher --protocol` prints
   `anima-model-launcher 1`.
4. Run `anima-daemon install` a third time.
   Expected: no question; the launcher is current.
5. The running daemon does not take model work yet, so start the launcher as the daemon does, by hand: run
   `d=$(mktemp -d); touch $d/cgroup.procs; /usr/local/libexec/anima/anima-model-launcher $d/list $d/sig $d/cgroup.procs $$ $d/failure /usr/bin/sleep 5; echo $?; cat $d/failure`.
   Expected: `125` twice (`runtime_not_signed`: there is no signed list), and no sleep of 5 seconds.
6. Read `/sys/kernel/security/apparmor/profiles` as the daemon user (no sudo).
   Expected: it reads. If it does not read, write that here: the daemon then reads `launcher_missing` for an installed
   launcher.
7. When a signed list is published (a later step of L1-6c): start the same server again, then read
   `cat /proc/<pid of llama-server>/attr/current`.
   Expected: the server starts; the line names `anima-model-runtime`, not `anima-model-launcher` and not `unconfined`.
8. Run `anima-daemon uninstall` and answer `y`.
   Expected: the profile is unloaded (not in `profiles` any more), and both files and the folder
   `/usr/local/libexec/anima` are gone.

### HT-214: a pull of a real copy, its progress, and its removal

Built on the branch `compute/l1-7` (task L1-7; PULL-001 to PULL-011; contract K11 Sections 3, 7 and 10): the copy record
and `pullModel`, `removeModelCopy` and `modelCopies` in the hub (`crates/hub/src/fleet/compute/copies/`), `anima model
pull`, `anima model remove` and `anima model copies`, the MCP tools `anima_model_pull`, `anima_model_remove` and `anima_model_copies`, the
section Models of Hosting (`apps/client/src/lib/model-copies/`), and in the daemon the pull process
(`crates/daemon/src/model/pull/child.rs`, mode `__model-pull`), the checks before it and `copy_delete`
(`crates/daemon/src/model/pull.rs`) and the reports each 15 seconds (`pull/watch.rs`). The tests use a fake hub and
made files; the hosts of the pull are fixed to Hugging Face, so no test downloads a file, cuts a download or fills a disk.
The running daemon does not claim model work yet (the wiring task of L1-6), so steps 3 to 7 wait for it. Do not use the
installed daemon of the operator; set `ANIMA_DAEMON_HOME` to a new test folder.

1. In the desktop application, open Hosting > Models with a library that has one GGUF variant (`anima model add`), and
   press Pull a model. Choose `pop-os` and the variant, and press Pull.
   Expected: a row for the variant in the group of `pop-os`, with the state Waiting. The same copy is in
   `anima model copies` and in the MCP tool `anima_model_copies`.
2. Remove that row with Remove before a daemon takes it.
   Expected: the row goes at once, and the audit log has the request.
3. With the claim loop running, pull the variant again.
   Expected: the state becomes Downloading with a bar, the bytes, the rate and the time left, updated about each 15
   seconds; at the end the state is Downloaded and `<cache>/copies/<copy>/` holds each file with its flat name, mode
   0600, in a folder of mode 0700; `<cache>/partial/` has no folder of the copy.
4. Pull a second variant and cut the network for one minute during the download, then restore it.
   Expected: the download continues from a 16 MiB part (the bytes do not go back to 0) and ends Downloaded.
5. Pull a variant whose SHA-256 in the library is wrong (change it in a test hub).
   Expected: Failed with "A file did not match its SHA-256 value.", and the file is not in `partial/` or `copies/`.
6. Set a reserve in the daemon configuration that is larger than the free disk, and pull a variant.
   Expected: Failed with "The machine has no room for it in its disk share." before any byte is downloaded.
7. Remove a Downloaded copy, then remove a copy while it downloads.
   Expected: each row says Removing, then goes; the folders of each copy in `copies/` and `partial/` are gone, and the
   download process has ended (`pgrep -f __model-pull` gives nothing).

H97 adds a separate copy detail in Nightly. Use a test Hub with two synthetic copies of one variant on different
machines. Open both rows and check the selected machine, copy ID, file count, reported file stage and transfer state.
Open Remove on one row and cancel. The dialog names that machine and variant and both copies stay listed. On a disposable
test Hub, `anima model remove` asks for confirmation and `anima_model_remove` takes the exact reviewed copy ID.

### HT-217: the fit of each variant on each machine, and the Library of Hosting > Models

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on the branch `compute/l1-20` (task L1-20; FIT-001, FIT-004, FIT-005, CAP-011): `Query.modelFits` in the hub
(`crates/hub/src/fleet/compute/graphql/fits.rs`, over the estimate of `crates/hub/src/fleet/compute/placement/machine.rs`),
`anima model fit`, the MCP tool `anima_model_fit`, and the page Hosting > Models > Library
(`apps/client/src/lib/model-library/`, Frame 9 of `docs/mockup/hosting/index.html`); and, on Hosting > Models
(`apps/client/src/lib/model-copies/`, Frame 8), the load of a copy and Pin and Unpin (FIT-022, FIT-023, over
`keepModelCopy` of task L1-16). The tests of the page use a fake hub: no test pins a copy on a real machine. The tests use made hardware values of
two machines and a fake hub. They do not read the hardware values that a real daemon sends, and no test loads a model, so
no test shows that a model that the page says fits does load and run in that memory.

1. On `pop-os`, with its daemon enrolled and a library that has at least one GGUF model with two variants of different
   size (`anima model add`), run `anima model fit <model>`.
   Expected: one row for each variant on each machine that sent its hardware values, in the order of the machine name;
   on `pop-os` the GPU of `nvidia-smi` gives "Fits on the GPU" (CUDA) for a variant smaller than its video memory, and
   "Partly on the GPU" for a variant larger than its video memory but smaller than the video and system memory together.
2. Run `anima model fit <model>:<tag> --device pop-os --context 32768`, then the MCP tool `anima_model_fit` with the same
   model, machine and context.
   Expected: one row each, with the same fit and reason; a context larger than the model allows is held to the context of
   the model.
3. Set the memory share of the device policy of `pop-os` to 10 percent, and run step 1 again.
   Expected: the larger variant is Too large, with "Needs ... more than the ... that this machine gives to models."
   Set the share back.
4. In the desktop application, open Hosting > Models > Library.
   Expected: each model of the library with its mark, name, facts line, capability chips and its best fit; the selected
   model shows its variants with the quantisation, the size and a fit badge, and a row for each machine with the fit
   and the reason of step 1. The layout agrees with Frame 9.
5. Choose 32K, then Fits a machine.
   Expected: the badges change to the fits of step 2 for a 32K context; a model that fits no machine leaves the list.
6. Press Pull on a variant that fits `pop-os`.
   Expected: the copy appears in Hosting > Models in the group of `pop-os` with the state Waiting (HT-214
   continues from there).
7. Load a variant that the page says fits on the GPU of `pop-os`, at the context of step 4, in llama.cpp or Ollama on
   that machine.
   Expected: the model loads with all its layers on the GPU and does not run out of memory.
8. With a copy loaded by a model server of `pop-os` (step 3 of HT-218), open Hosting > Models.
   Expected: the row of the copy has a second line under its state, "In memory · unloads after 15 min with no use" (or
   the idle time that it has), and the buttons Pin and Remove; a copy that downloads has no Pin.
9. Press Pin on that row, then Refresh after the next model report of `pop-os` (Find models asks for one).
   Expected: the line says "In memory · pin asked" and the button says Unpin at once; after the report the line says
   "In memory · pinned", and `anima model copies --device pop-os` shows the same pin in its column LOAD. Press Unpin.
   Expected: the same steps back to the idle time, which stays what it was.
### HT-220: Same check as HT-215
### HT-215: the running daemon claims model work on `pop-os`, and the switch at the machine stops it

Built on the branch `compute/l1-6d` (task L1-6d of compute-plan.md; USE-004, CAG-002, CAG-003; SF-259, SF-294, SF-317;
K10 Sections 3 and 4): the switch at the machine (`crates/daemon/src/work/switch.rs`, the file `work-switch` in the
daemon folder, set with `anima-daemon work on` and `anima-daemon work off`); the model work of `anima-daemon run`
(`crates/daemon/src/runtime/model_work.rs`): the end of the servers and of the runtime installs of an earlier run, a
claim each 10 seconds while the switch is on and one each hour while it is off, the check of the servers each 15
seconds, and the stop of each server at the stop of the daemon; and the refresh of the unit of a Linux user at the start
of `run` (`crates/daemon/src/units/refresh.rs`). The tests use a fake hub and temporary folders; on `pop-os` the test of
the stop of a server is skipped, because AppArmor needs the root launcher of L1-6c. The tests do not run the unit of
systemd, the real hub, or a wait of an hour.

1. On `pop-os`, build the daemon of the branch and put it where the unit starts it, then run
   `systemctl --user restart anima-daemon.service`.
   Expected: `journalctl --user -u anima-daemon -n 20` has no line "the unit file is older than this daemon". If the
   unit file was older, the log of the first start says nothing of it, and the daemon starts again by itself with the
   new unit (`systemctl --user show anima-daemon -p Delegate` says `Delegate=yes`).
2. In the desktop application, open Hosting > Models and press Find models.
   Expected: within one minute Found on the machines has a group `pop-os`.
3. Run `anima-daemon work off`, wait 20 seconds, and press Find models again.
   Expected: the command says that the machine takes no work. No new row comes; the hub shows the switch of `pop-os` as
   off. `ls -l ~/.config/anima-daemon/work-switch` shows mode `-rw-------` and the user of the daemon.
4. Run `anima-daemon work on`, wait 20 seconds, and press Find models again.
   Expected: the found list comes again, with no restart of the daemon.
5. With a server running (after L1-8), run `systemctl --user stop anima-daemon.service`.
   Expected: within 15 seconds no process of the runtime runs (`pgrep -a llama-server` prints nothing).
6. Adopt a found model of more than 20 GB (Found on the machines > Use in Anima).
   Expected: the item stays Running while the daemon reads the file, with a report about each 15 seconds in the log of
   the hub, and ends Done; it is not lost after 90 seconds and given to a second claim.
7. From a network outside the United States (a VPN in Europe or Asia is enough), pull a variant of 1 GB or more.
   Expected: the pull ends Downloaded. If it fails with "fetch failed", note the host of the redirect
   (`curl -sI https://huggingface.co/<repository>/resolve/main/<file> | grep -i location`): the fixed list of hosts in
   K11 Section 7 has only `us.aws.cdn.hf.co` for the Xet store, and each region may need its own host.

Result: Open.

### HT-212: the models of Ollama, LM Studio and Hugging Face on `pop-os`, used where they are

Built on the branch `compute/l1-22` (task L1-22; PULL-012, R-444; contract K11 Sections 2.3, 8 and 10.2): in the daemon
the walk of the fixed folders and of `modelFolders` (`crates/daemon/src/model/found/`), the list `found` of
`model_report`, `copy_adopt` with its record in the state folder, and the check of each file at a load; in the hub
`foundModels`, `findModels` and `useFoundModel` (`crates/hub/src/fleet/compute/copies/found.rs`, migration 1043);
`anima model found`, `anima model find` and `anima model use`, the MCP tools `anima_model_found`, `anima_model_find` and
`anima_model_use`; and Found on the machines in Hosting > Models (`apps/client/src/lib/model-copies/FoundList.svelte`).
The tests use made folders of each program in a temporary folder and a fake hub. They do not read the real folders of
Ollama, LM Studio or Hugging Face, the system folder of Ollama, or a model of several gigabytes. The running daemon
claims model work from task L1-6d (branch `compute/l1-6d`; HT-215), so steps 2 to 6 wait for that branch on
`pop-os`; no server starts with a copy before task L1-8, so step 5 also waits for L1-8. A probe of the library of the daemon on the real folders of `pop-os` (2026-11-23)
did the walk and `copy_adopt` of steps 2 and 3 with no hub: see the row of L1-22. It found the models of the Hugging Face
cache only after the corrections of R-482 (umask 002) and of the shared store of Unsloth Studio.

1. On `pop-os`, note the models that `ollama list`, LM Studio and `ls ~/.cache/huggingface/hub` show, and the modification
   time of each of their folders (`stat -c %y`).
2. With the claim loop running, open Hosting > Models in the desktop application and press Find models. Wait one minute.
   Expected: Found on the machines has a group `pop-os` with each GGUF model of step 1 (an Ollama model as `name:tag`; a
   model of Unsloth Studio as `unsloth/<repository>/<file>`, its `mmproj` file not a row of its own) and Use, and each
   safetensors model with "GGUF only". No row shows a path. `anima model found` and the MCP tool
   `anima_model_found` list the same models.
3. Press Use on one Ollama model.
   Expected: the model leaves the found list; a copy of it joins the group `pop-os` above with "where Ollama keeps it",
   Waiting, then Downloaded, with no download (the network use of the machine does not rise). The disk use of the
   machine does not rise.
4. Run `ollama list` and `stat -c %y` again for each folder of step 1.
   Expected: the same models and the same times: Anima wrote nothing in those folders.
5. Run `ollama rm` for the model of step 3, then start a server with that copy.
   Expected: the start fails with "A file of the found model is gone, or the machine no longer reads its folder."
6. Remove the copy of step 3 with Remove.
   Expected: the row goes; `ollama list` is the same as before step 5.

Result: Open.

### HT-218: the loads, the idle time and the pin of real copies on `pop-os`

Built on the branch `compute/l1-15` (task L1-16 of compute-plan.md; FIT-020 to FIT-025; K11 Section 11.1): the rules of
the memory in `crates/daemon-core/src/model_work/memory/` (the room for a load, the idle copies, the return of a
displaced pin and its interval, the keep file), the preset and the answers of the router in
`crates/daemon-core/src/model_work/router.rs`, and the loads in `crates/daemon/src/model/load/` (`model_load`,
`model_unload`, `model_keep`, the check each 15 seconds, and the members `models` and `memory` of the report). The tests
cover the rules with a test clock and a keep for a copy with no server. They do not run a real `llama-server` router, a
real load in memory, a wait of 15 minutes, or a restart of the daemon with a pin. The hub sends `model_keep` for
`keepModelCopy` (`anima model pin`, `anima model unpin`, the MCP tool `anima_model_keep`) and shows the load of a copy
from the last model report (`ModelCopy.load`, the column LOAD of `anima model copies`); a hub test covers both with a
written report. The hub does not send `model_load` or `model_unload` yet (the router, L1-17), so a test hub sends them.

1. On `pop-os`, start a `llama_server` server with `server_start`, then send `model_load` for copy A with
   `"keep": { "idleSeconds": 120, "pinned": true }`.
   Expected: the item ends Done within 2 minutes. `model_report` lists A in `models` of the server as `ready`, with
   `pinned` true, and `memory` gives `reservedBytes` for `main` at least the size of the files of A.
   `ls -l ~/.local/share/anima-daemon/model-state/keep/` (or the state folder of the test) shows `<A>.json`, mode
   `-rw-------`.
2. Send one chat request to A on the port of the server.
   Expected: while it runs, `model_report` shows A as `active`; after it, `usedSecondsAgo` is 0, then grows.
3. Send `model_load` for copy B, where A and B together do not fit in the main memory.
   Expected: A is unloaded first (it is pinned but idle), B loads, and `memory` of `main` lists A in `displaced`.
4. Wait until B has been idle for its idle time (900 seconds by default), and 15 seconds more.
   Expected: B is unloaded, then A loads again by itself, and `displaced` is empty.
5. On a hub of the branch, run `anima model copies`, then `anima model unpin pop-os <address of A> --idle-seconds 120`,
   and wait 3 minutes.
   Expected: before the unpin, the column LOAD of A says `READY, pinned` (after a `model_report`). The unpin prints a
   job; A is unloaded; `<A>.json` holds `"pinned": false`; after the next `model_report`, LOAD of A is empty.
6. Load A again with a pin, then restart the daemon (`systemctl --user restart anima-daemon.service`) and send
   `server_start` again.
   Expected: no copy loads by itself at the start of the server; within one minute after the server is ready, A loads
   again as a return, because its keep file marked it displaced.
7. Send `model_load` for a found copy (an Ollama model that Use in Anima adopted).
   Expected: the item is refused with `copy_not_ready` (MW-P15 of K11).

Result: Open.

### HT-222: the validation of a real copy on `pop-os` and on the Mac

Built on the branch `compute/l1-8` (task L1-8 of compute-plan.md; CMP-006, RTC-007, PULL-011; K11 Sections 2, 4 and
11): the probe process of the daemon (`crates/daemon/src/model/load/probe.rs`, `measure.rs`), the fixed request and its
check (`crates/daemon-core/src/model_work/router/probe.rs`), the check of the files of a copy at each load (SF-373,
`load/files.rs`), `validateModelCopy` and `modelCombinations` in the hub, `anima model validate`, `anima model
combinations` and their MCP tools. The tests use a scripted server on loopback and a written report. They do not run a
real `llama-server` with a real model, the check of the listener against a real server tree, or a real change of the
runtime version.

Use one confirmed installed release of `llama_server` at a time on each test node. The daemon reports the installed
releases in `installed[]`. In K11 v0.8, `servers[]` has no release identity. A side-by-side upgrade
can make the version and backend unknown to the hub and leave the earlier validation current. Multi-release
evidence remains Open pending CON-001 acceptance of exact release identity for the server and the measurement.

1. On `pop-os`, pull a small GGUF text copy (for example a Qwen3 of about 1 GB) and load it on a `llama_server` server
   (as in HT-218, steps 1 and 5). Run `anima model copies` until the copy is `downloaded` and its LOAD is
   `READY`.
2. Run `anima model validate <copy id>`.
   Expected: a job is printed; `anima model copies` shows `validating`, then `validated` within 2 minutes.
3. Run `anima model combinations`.
   Expected: one row with the model, `pop-os`, `llama_server`, the version and the backend of the server, `validated`
   and the time.
4. Run `anima model validate` for a copy that is downloaded but not loaded.
   Expected: refused at once with the message to load the copy first; no job.
5. Read the log of the daemon for the job of step 2 (`journalctl --user -u anima-daemon.service`).
   Expected: the step and the code only; no prompt, no answer and no key.
6. Replace the one installed test release of `llama_server` with a different version. Start the server again with
   it and send a `model_report`. Confirm that `installed[]` lists only the replacement release of `llama_server`.
   Expected: `anima model combinations` shows the copy as `downloaded` with `runtime_changed`.
7. Repeat steps 1 to 3 on the Mac (backend `metal`).
   Expected: as on `pop-os`.

Observed on 2026-11-29 on Framework (Linux CPU), with operator approval for this runtime and model pair.
The prepared build `02b7d13d787f0d792f384b03790d8ae137ab82bd` (tree `07653152a524a89dabbb3c6540951a5e9b90081e`)
used the verified `llama_server` b12613 CPU release, the pinned Qwen3-0.6B Q4_K_M GGUF, and a disposable
loopback hub. The daemon enrolled, verified the copy and loaded it under supervision. Before the load, the
CLI refused validation and the hub created no job. After the load, the hub recorded `VALIDATED` and
`anima model combinations` showed b12613 CPU. The test environment was removed and cleanup was verified.
The check remains Open for the Mac, NVIDIA and AMD GPU, runtime replacement and multi-release evidence.

### HT-177: AMD UMA graphics do not show a dedicated VRAM warning (MET-007)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on `fix/amd-integrated-vram`. Synthetic sysfs tests cover the daemon and SSH reader.
The installed daemon, hub and client still need this check together on real hardware.
Detection uses the driver's `uma/carveout` interface. Drivers without that interface keep
existing VRAM reporting; this change does not infer a memory type from the pool size.

1. Install the corrected daemon on an AMD UMA computer with
   `/sys/class/drm/card*/device/uma/carveout`, then restart that daemon.
   Expected: after its next GPU discovery and push, the device has GPU usage but no VRAM bar
   or VRAM chart. A previously stored high VRAM reading does not restore the bar.
2. Use the corrected hub to collect a test device of the same type through SSH, then allow
   its next GPU discovery (at restart or within 24 hours).
   Expected: GPU usage remains and the dedicated VRAM bar is absent.
3. Collect a discrete AMD GPU with the corrected daemon or hub.
   Expected: VRAM readings and the VRAM bar remain available.
### HT-167: Hosting > Applications lists the containers of each machine (task H42 stage 1; HSE-002, HSE-009)

Built on the branch `hosted/h42-mount`: the page Hosting, section Applications, reads the devices with SSH on and the
containers of each through the hub. The tests use a fake hub; nobody has seen the list with real machines.

1. In the desktop application of this build, signed in to a hub with at least two devices that have SSH on with an
   accepted host key and Docker, open Hosting.
   Expected: the section Applications shows one group for each of those devices, by name. The header of each group has the
   name, the number of items, the status of the device as the Devices page shows it (for example Up) and "X of Y running".
2. On one machine, run a Compose project of two services (`docker compose up -d`) and one container with `docker run -d`.
   Press Refresh.
   Expected: the project is one row with "Compose project · 2 containers"; the plain container is a row of its own with its
   image. Each row has the mark "Not managed" and "Read only".
3. Press the arrow of the project row.
   Expected: its two containers show below it, each with its state.
4. Stop one container of the project (`docker stop`), then press Refresh, then choose "Needs you".
   Expected: the project shows "Partly running" with a coloured wash; under Needs you only the rows that are not all
   running are shown.
5. Choose All, type a part of the name of a container of a different machine in the field.
   Expected: only the group of that machine is shown, with the row that holds the container.
6. Choose one machine in Machine.
   Expected: only the group of that machine is shown.
7. Add a device with SSH on and Docker but no container, and press Refresh.
   Expected: its group says "Nothing installed" with the link "Install from the catalogue", which opens the Catalogue.
8. Turn off the SSH credential of a machine in Anima, or stop its Docker, and press Refresh.
   Expected: its group stays, with the words of the hub that say why; the other groups still show their rows.
9. Press "Look for newer images".
   Expected: the column Updates says "Up to date" or "Newer image" for each row of a machine that answered.

Result: Open.

### HT-OS5-A1: automatic Anima OS staging on installed hardware

Status: Open. Task OS5-A1, AOS-016. Build: `os/automatic-update-staging`.

The Rust updater and disposable VM exercise signed staging, pending-state preservation,
and refusal to automatically retry a rolled-back release. They do not qualify physical
network/storage behavior or a real published release on an installed machine.

1. Install an image carrying OS5-A1 on a designated test machine. Leave it connected.
   Expect `anima-update-check.timer` to be active and a check within 15 to 30 minutes.
2. Offer a newer signed preview through the existing release procedure. Expect the update
   to download and stage without changing the running system or rebooting it.
3. Disconnect the network with that update staged and run the automatic service again.
   Expect the pending update and previous system to remain intact.
4. Complete the existing activation/recovery test, then offer the same rolled-back release.
   Expect automatic checks to hold it; a newer signed release can be considered again.

Automatic activation, workload drain and unattended reboots are not part of OS5-A1.
### HT-168: Log and Details in the one list, and the device tab Containers narrowed to its machine (task H42; HSE-008)

Built on the branch `hosted/h42-device-tab`. The tests use a fake hub; nobody has read a real log or real details from the
list, or seen the tab of a real device.

1. In the desktop application of this build, signed in to a hub with a machine that has SSH on, an accepted host key and
   Docker with a Compose project, open Hosting. Open the project with its arrow and press Log on one of its containers.
   Expected: the log of that container shows below the list, with the 200 last lines; Log on that row is pressed.
2. Press Details on a different container of a different machine.
   Expected: the log closes and the details of that container show below the list, with the names of its environment
   variables and no value.
3. Open the device page of the machine of step 1, tab Containers.
   Expected: the list has one group, that machine, with no choice Machine, and the link View in Hosting; the choices of the
   tab are Containers, Images, Volumes and Networks, with no Catalogue.
4. Press Log on a container in the tab, choose 1000 lines, then Details in the pane.
   Expected: the same log tools and details as in HT-042.
5. Press View in Hosting.
   Expected: Hosting opens on Applications with all machines.

Result: Open.

### HT-175: the commands, the skills and the picker extras of real programs (task TH117)

Built on the branch `threads/composer-commands`: the runner reads the commands of Claude Code from its answer to
`initialize`, the skills of Codex from `skills/list`, and the speeds, the flags and the efforts `none` and `minimal`
of each Codex model from `model/list`; `start` and `set` send a speed to Codex as `serviceTier`, and the call `compact`
sends `thread/compact/start`. The tests use made programs and the schema of Codex 0.170; nobody has run them against a
real account.

1. On this Mac, with Claude Code and Codex signed in, run `anima agents models`.
   Expected: each Codex model that Codex shows with a fast speed has it in the column SPEEDS; a model that Codex
   replaces says "(older)".
2. Start a Codex thread with `anima agents start --program codex --folder <a repository> --prompt "Say hi"` and the
   `--model` and `--speed` of a model of step 1 that has a speed.
   Expected: the thread starts and the turn ends well; Codex shows the speed in its own session file for the turn.
3. Run `anima agents set <thread> --speed default`, then send a prompt.
   Expected: Codex takes the speed `default` with no error, and the turn ends well at the standard speed.
4. Put a skill in `<the repository>/.codex/skills/hello/SKILL.md`, start a new Codex thread there, and run
   `anima agents commands --thread <thread>`.
   Expected: the skill `hello` is listed with its words.
5. Run `anima agents commands --program codex --folder <the repository>`, wait 30 seconds, and run it again.
   Expected: the first run says that the program has not named its commands yet; the second lists `hello`.
   While the first run asks, run `ps -ax -o pid,ppid,command` and look below the `codex app-server` of the runner.
   Expected: Codex starts no MCP server of the person to list the skills of the folder.
6. Run `anima agents compact <the thread of step 4>`.
   Expected: the answer says that Codex is compacting; the thread shows that its context was compacted.
7. Start a Claude Code thread in a folder that has `.claude/commands/deploy.md`, and run
   `anima agents commands --thread <thread>`.
   Expected: the built-in commands of Claude Code and `deploy` are listed, one line each.
8. In the Codex thread from step 4, run `anima code send <thread> "Use the hello skill" --skill hello`.
   Expected: the provider receives the catalog entry for `hello` with the prompt. A missing or ambiguous name refuses
   before Send. A catalog still loading asks the operator to try again.

Result: Open.

### HT-174: Hosting > Storage lists the volumes of each machine (task H48; HSE-015)

Built on the branch `hosted/hse-storage`: the page Hosting, section Storage, reads the devices with SSH on and, for each,
the volumes and the containers through the hub. The device tab Containers no longer has the choice Volumes; it has the
link "Volumes in Hosting". The tests use a fake hub; nobody has seen the list with real machines.

1. In the desktop application of this build, signed in to a hub with at least two devices that have SSH on with an
   accepted host key and Docker, open Hosting, then Storage.
   Expected: one group for each of those devices, by name, with the status of the device as the Devices page shows it
   and the number of volumes. When Docker gives the space of the volumes, the header also says how much is in use and
   how much a clean-up can free, with the same numbers as `docker system df` on that machine.
2. On one machine, run a Compose project that mounts a named volume, and make a volume that no container uses
   (`docker volume create spare`). Press Refresh.
   Expected: the volume of the project says the name of the project under Used by; the volume `spare` has the mark
   "Not used"; the size of each is the size that `docker system df -v` gives.
3. Type a part of the name of the project in the field.
   Expected: only the volumes that the project uses are shown, under the header of their machine.
4. Turn off the SSH credential of a machine in Anima, or stop its Docker, and press Refresh.
   Expected: its group stays, with the words of the hub that say why; the other groups still show their volumes.
5. Open Devices, one of those machines, the tab Containers.
   Expected: the choice has Containers, Images and Networks, no Volumes. The link "Volumes in Hosting" opens Hosting >
   Storage.

Result: Open.

### HT-173: Hosting > Applications and Storage on a phone (task H42; HSE-012)

Built on the branch `hosted/h42-phone`: below a width of 768 px, the rows of the lists of Applications and Storage put
the state and the other cells below the name. The tests do not measure a layout; nobody has seen it on a phone.

1. Open Hosting > Applications in the web client of this build on a phone, or in the desktop application with its
   window made narrower than 768 px, signed in to a hub with a machine that has SSH on and Docker with a Compose project.
   Expected: each machine is a header with its name, the number of items and its status (for example Up); each row has
   its name, below it what it is, its state with a dot and "Read only"; Details and Log are at the end of a container
   row. No text is cut and the page does not scroll to the side.
2. Open the project with its arrow and press Log on one of its containers.
   Expected: the log shows below the list and fits the width.
3. Open Hosting > Storage.
   Expected: each volume has its name, below it what uses it (or the mark Not used) and its size at the end of the line.

Result: Open.

### HT-172: Hosting > Machines lists the machines that can host (task H49; HSE-016)

Built on the branch `hosted/hse-machines`: the page Hosting, section Machines, reads the devices of the hub and lists those
with SSH on. The tests use a fake hub; nobody has seen the list with real devices.

1. In the desktop application of this build, signed in to a hub with devices of which some have SSH on, open Hosting,
   then Machines.
   Expected: each device with SSH on is a row, by name, with the status that the Devices page shows for it (for example
   Up or Down); a device with SSH off is not listed. There is no column for the engine or the free room.
2. Press the name of a machine.
   Expected: its device page opens.
3. Turn SSH off for one of those devices on its page, go back to Hosting > Machines and press Refresh.
   Expected: that device is no longer listed.

Result: Open.

### HT-178: the containers of all machines in one list (task H18; HOST-034)

Built on the branch `hosted/h18-containers`: the choice List of Hosting > Applications, with the view Containers. The
tests use a fake hub; nobody has seen it with real machines.

1. In the desktop application of this build, signed in to a hub with at least two devices that have SSH on and Docker,
   one of them with a Compose project of two services, open Hosting > Applications and choose List: Containers.
   Expected: each container of each machine is its own row, under the header of its machine; a container of the project
   says its image and "Container of" the project; each row has Details and Log.
2. Press Log on a container of the second machine.
   Expected: its log shows below the list.
3. Stop Docker on one machine, or turn off its SSH credential in Anima, and press Refresh.
   Expected: its group stays, with the words of the hub that say why; the containers of the other machines are listed.
4. Choose List: Applications.
   Expected: the project is one row again, as before.

Result: Open.

### HT-179: an open Compose project says where it was started from (task H15; HOST-030)

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on the branch `hosted/h15-project-files`: Hosting > Applications reads the folder and the files of each Compose
project, as the Docker labels give them, and shows them when the project is open. The tests use a fake hub; nobody has
seen it with a real machine.

1. On a machine with SSH on and Docker, start a Compose project from a folder, with an override file
   (`docker compose -f compose.yaml -f compose.override.yaml up -d`). In the desktop application of this build, open
   Hosting > Applications and open the project with its arrow.
   Expected: the first line under the project says "Started by Compose in" the folder "from" the two files, with full
   paths, in the order of the command; the same paths that `anima containers projects` gives.
2. Choose List: Containers.
   Expected: no such line; each container is its own row.
3. Start a container with `docker run -d`.
   Expected: its row has no such line.

### HT-180: Earlier project groups sync across devices (G3)

Built on `projects/auto-share-groups`. Automated tests cover hub receipts, duplicate names,
existing assignments and client retries. They do not cover two real devices or application storage upgrades.

1. Use two clients of this build with the same updated hub. On a device that holds earlier local
   project groups, open Projects in either Status or Group view. Expected: the earlier groups
   appear without Share buttons. On the second device, open Projects or wait up to 30 seconds
   while it is visible. Expected: the same shared groups appear.
2. Put a project in a different shared group on the second device before the first device imports
   its earlier local group. Expected: the shared assignment stays; no import moves it back.
3. Open Projects with the hub unavailable, then reconnect. Expected: an error explains the failure;
   the next refresh imports the group, with no duplicate name and no lost membership.
4. Keep Projects open on both devices and rename a shared group. Expected: the other device shows
   the new name after its next visible refresh.

5. Open Projects on a device that holds an empty earlier group. Expected: the group appears on
   this hub and on the second device, even though it has no projects. If the hub is too old to
   import empty groups, the name stays stored locally until the hub is updated.
6. Open Projects with earlier device groups against a hub that supports shared groups but not
   their import. Expected: a quiet note says that earlier groups need a newer hub. Shared groups
   and project cards still work. Keep Projects visible through two refreshes. Expected: the client
   does not repeat the unsupported import. After the hub is updated, leave Projects and open it
   again. Expected: the earlier groups import; only acknowledged memberships leave device storage.
   This compatibility repair is built on `t3/fix-project-group-sync-compatibility`. Synthetic
   client tests cover the old schema responses, errors and retries; the installed app and the
   hub update still need this check.

The old device storage has no hub address. Unknown or foreign-hub memberships remain stored
on the device; they are not imported into another hub or deleted. The operator chose B on
2026-11-23: empty earlier groups move to the next hub opened.

Result: Open.


## HT-188-code — Grok in Code (TH119)

State: Open. Operator check required.

Built: the local Grok ACP adapter, its model picker, Ask and Full access, streamed tool and reply
entries, interruption, queued turns and changes of model or effort while idle. Protocol tests
use synthetic frames. Local checks on Linux (2026-11-23, agent, c07e8fe11): the installed
app lists Grok models, a prompt and follow-up show replies, and navigation away from Code
and back keeps the thread current. An isolated runner continued after a daemon restart.
These checks do not close the operator check or prove macOS behavior.

1. Open Code on a machine signed in with `grok`. Select Grok: its installed model list and
   reasoning levels appear, without Max or Ultra unless Grok reports them.
2. Start a harmless prompt in a disposable folder in Ask. The reply streams and remains after
   the turn ends. Request a file change: any approval Grok asks for is shown with its input;
   Deny does not run it, and Allow grants only that request.
3. Queue a second prompt during a turn: it goes only after the first turn succeeds. Stop a
   running turn: no queued prompt goes automatically after the interruption.
4. Between turns, change the model or effort: the row changes only after Grok accepts it.
5. Restart the daemon while the Grok thread is idle: the thread remains usable.
6. Navigate from Code to Devices and back. Open the thread and send another prompt: its title,
   reply and completed state update; the page does not stay at “Working” after the reply.
7. Repeat on macOS and Linux. Sessions started outside Anima and hub synchronization of Grok
   threads are not included in this local slice.

## HT-189-pointer — Linux tiled-window pointer alignment

State: Open. The operator reported wrong hover and click targets on 2026-11-23.

Built: the Linux main window no longer imposes a 960 by 600 minimum on a tiling
compositor. In the reported arrangement the compositor allocated 863 pixels across,
but WebKit rendered 960; the displayed buttons were compressed while input used
the larger layout. Other platforms keep their existing minimum window sizes.

1. Tile Anima beside another window on a fractionally scaled Linux display, narrower
   than 960 logical pixels. Hover New thread and the adjacent project filter. Each
   button highlights only when the pointer is over that button.
2. Click each button. New thread opens a draft; the folder button opens the project
   filter. Resize the tiled window and repeat, including a short window.
3. Maximize and restore the window. Hover and clicks still match the drawn controls.
## HT-185-create — Create a local Code project (TH60A)

State: Open. Built on `code/project-create`; the TC9 New project UI is owned separately.

Security correction: Git initializes only in Anima’s private staging folder. An exclusive, handle-relative rename publishes the completed repository, and registration checks its identity. A destination on another filesystem is refused without changing it; initialize that folder with Git and add it as an existing local project. Human checks do not claim this fallback was exercised on a second volume.
Automated checks exercise repository creation, preservation of existing files, rejected paths,
and registration across a runner restart. This check covers the installed CLI and system Git.

1. Choose an existing writable parent and an unused child path. Run `anima agents projects create /absolute/parent/new-project --name "New project"`.
   Expected: the command lists the new project; `git -C /absolute/parent/new-project status` shows an empty repository on `main`.
2. Run the same create command again.
   Expected: a refusal, with the original repository unchanged.
3. Restart the daemon, then run `anima agents projects`.
   Expected: New project remains listed once.
4. Open Code and choose that local project for a new thread.
   Expected: the thread uses the new folder. This task does not enable the New project palette action.

Result: Open.
## HT-182: Default-on remote setup (HM-T41, R-449)

State: Open.

Reported failure (2026-11-23): the operator showed Screen Sharing on, but installed commit `0a806e307` rejected authentication and still directed them to turn it on. The build owner supplied an Apple 3.889 banner with methods 30, 33, 36, 35. The compatibility correction was built and verified with synthetic fixtures, then delivered for the Mac retest below. The overall check remains Open.

Operator retest (2026-11-23): after installing 0.12.47 (`aa3237c76`), the operator said "okay that works now" about the corrected setup. They separately reported an existing working VNC connection from their iPad; that does not establish a new authenticated session through Anima. After installing 0.12.49 (`3cd1955a`), which corrected the Enable in Anima label and saved registration status, the operator said "thats good" and moved on to Settings layout feedback. This confirms the reported Mac setup issue is resolved for the operator, but does not individually verify keyboard/accessibility, opt-outs across restart, error paths, an authenticated Anima session, or any Windows/Linux case.

Settings layout follow-up (2026-11-23): verify Remote access appears separately from Hub; its enable/off actions update only the selected protocol and persist on reopening. Check a failed hub update can be retried without re-enabling a closed protocol. Verify category names in the narrow Jump to section menu, conditional section links, keyboard reach to the bottom of the desktop index, light/dark themes and enlarged text. Local synthetic rendering does not substitute for real OS permission prompts or authenticated sessions.

Retest with Screen Sharing already on: the recognized Apple offer must permit setup without changing system permissions. Complete a real authenticated screen session from another enrolled computer. If Anima cannot verify the listening server's authentication, it must say Server detected · authentication not verified, retain blocked access, and offer Check again without claiming the service is off.

On a newly joined desktop, open Devices. SSH and the desktop protocols supported by that platform must be selected. Turn one off before Continue. It must remain closed. Cancel an administrator prompt; that protocol must remain closed and show a retry path.

For the HM-T41 refinement, use the keyboard to reach each row action. Click Enable on SSH: only SSH starts preparation, the row reports progress, and a cancelled authorization stays actionable without a Ready result. Enable requires the native administrator prompt when a server must be installed. Verify that focus remains usable and the status is announced.

On macOS, use Open settings… when Screen Sharing is off. Enable Screen Sharing, then return to Anima: only Screen Sharing is checked and opened through Anima after its server replies. Return without enabling it: the row must stay not ready, with the settings action available. If no focus event arrives, use Check again. Resize the dialog and check light and dark appearance and enlarged text. Verify an authenticated SSH and VNC session from another enrolled computer. macOS has no bundled RDP server. On Windows Pro, verify RDP with NLA and existing firewall policy; Windows Home must not be presented as a working RDP host. Windows VNC needs an existing authenticated server. On Debian/Ubuntu, verify xrdp installation and authenticated sessions; confirm newly installed servers bind only loopback. Automatic x11vnc installation is suspended: a unixpw screen login cannot be established by the RFB security-type check. A preexisting VNC listener with None, unknown or mixed unauthenticated methods must remain closed through Anima, with an authentication-verification explanation. A server that requires VNC password or Apple account authentication must still complete a real authenticated session; the probe alone does not prove this. On Wayland, verify the manual sharing path. Linux package installation and Windows UAC have not been exercised on this Mac.

On a headless Linux machine, only SSH must be selected. Turn every protocol off in Settings, restart the application and upgrade it: choices must stay off and connection attempts through the link must fail. Anima closes its link access; it does not stop an existing operating-system sharing service or change access configured outside Anima.


## HT-191 — Installed mobile tool reporting (TH135)

State: Open. Built locally: the typed K8 snapshot, bounded collector, hub storage and
K1/CLI/MCP read path. New collection is off in normal builds. `mobile-inventory` is an
explicit build feature pending implementation review, not a default-on probe.
Synthetic output and filesystem tests do not prove real Xcode behaviour, SDK layout,
absence of tool-side cache writes, or a blocked filesystem on each host platform.
Windows collection is not implemented; no positive Windows inventory is claimed.

Independent review of `00e1cc235` found no blocking code findings for default-off CI.
Synthetic tests now exercise the parent collection I/O boundary for a blocked worker
and an exited worker whose descendant retains stdout. They check the five-second
deadline, bounded return and process cleanup; the feature-enabled Linux and Mac CI
steps select them. Increasing the deadline and removing group cleanup each makes
its respective test fail. Local Mac tests pass. Separate review found no production or security regression.
The paused-clock case rejects a six-second deadline. Removing the outer guard failed
in the measured run, but that failure depends on OS reaping timing: deterministic
coverage of a stalled reap remains open before real-probe enablement. Linux CI
execution also remains pending. This does not authorize real probes.

After that validation, implementation review and operator authorization for real
probes, use a disposable enrolled Mac with an existing Xcode and Android SDK installation:

1. Build the daemon with `cargo build -p anima-daemon --features mobile-inventory`.
   Use a test hub with the mobile-inventory migration and this branch's CLI. Do not
   replace a production service for this check. Start the test daemon as prescribed
   by the existing enrolment procedure, with its own test state and token.
2. Set `ANDROID_SDK_ROOT` to the existing SDK root and put its emulator directory on
   the test daemon's `PATH`. Do not install a tool or accept a licence for this check.
   Read `anima capability list --json` after the next inventory report. The Xcode
   version stays in `tools`; mobile runtime identifiers, device-type identifiers,
   package identifiers/revisions and emulator version match the installed tools.
   No UDID, device instance, filesystem path, session, account or raw error appears.
3. Read `anima_capability_list` from a test MCP client. It gives the same typed snapshot
   and receipt time. The CLI table says "last reported", not ready. An unavailable
   runtime has `available: false`; neither client promises that a device can boot.
4. Repeat with the tools absent from the test daemon's search path and without its SDK
   root setting. The affected result says `missing`, not successful empty inventory;
   unrelated results remain independent. On Linux, Apple results say `unsupported`.
5. Point the CLI at an older test hub. Capability listing still succeeds through its
   legacy query; mobile tools are null in JSON/MCP and "Not reported" in the table.
6. Confirm no simulator or emulator was created, booted or removed, no SDK downloaded,
   and no phone or personal simulator was listed. Record any unexpected service/cache
   activity for implementation review before enabling collection on a real account.

Database migration/replacement tests are reserved for CI in this session: no local
PostgreSQL was started. Passing fixture tests is not a Passed result for this entry.
## HT-190 — Native session list refresh

State: Open. Built on `t3/session-folder-watcher` (TH7, THR-058).

The shell watches session paths with bounded native registrations. Synthetic tests cover folder creation,
file changes, replacement, safe path opening and client subscription lifetime. Discovery enumerates pinned
directory descriptors and reads entry metadata without following links. A synthetic replacement between
validation and enumeration is refused; removing the pinned-open guard makes that regression fail. Tests do not prove the
installed application window lifecycle or OS permissions on a person's Mac and Linux desktop.

1. In a test OS account on each platform, open Code with one made Claude Code or Codex session. Change
   its session file. Expect the visible list and count to update promptly, without changing the held order.
2. Hide the window, change the made session, then show the window. Expect no hidden list reads and one
   refresh when shown. Navigate away from and back to Code several times. Expect no duplicate updates.
3. Remove and recreate the made session directories, then change a file there. Expect the list to recover.
4. Close and reopen the application. Expect file changes to update the list again.
5. Use a test home with more than 1,024 session paths, or a filesystem without native notifications.
   Expect the visible list to refresh within 30 seconds of silence. Expect no error containing session paths.

No result is recorded yet. Only the operator sets this check to Passed or Failed.
## HT-184-remote-update — Hosted desktop OS updates

Status: Open. Owner: OS5-R1 in [spare-computer-os.md](proposals/spare-computer-os.md).

The hub, CLI and desktop invoke the signed OS updater over pinned private SSH. Automated checks cover restart confirmation and the OS service boundary; they do not prove a deployed hosted account, physical reboot or the installed desktop bundle.

1. Install the matching hub, desktop and OS versions. Open the enrolled OS device's Overview and choose View OS update status. Expect its retained update state, or a specific SSH/trust/version error.
2. Check and download a signed newer release. Close the desktop during download, then reopen the device page. Expect progress or the verified staged release, without starting another download.
3. Choose Restart to update and verify the staged release is named in the approval. Cancel and verify no restart. In the disposable fixture, change the staged release after approval opens and confirm the old choice. Expect a refusal and unchanged boot selection. Review the current release and confirm again. Expect the connection to drop and the applied version to appear only after reconnection and startup checks.
4. Request Restore previous OS and confirm. Expect the prior OS and retained owner data after reconnecting.
5. Verify SSH and RDP on the same physical device, including a locked local screen. The earlier reported automatic setup and RDP reachability failures remain unverified.


## HT-187 — Local Anima-started sessions only (TC2L)

State: Open. On 2026-12-07, the production `/code` route built from `81d52af6f` passed synthetic WebKit checks
for the local list, project filter, search, palette, reload and reopening, and refusal of an imported-session
link. The ordinary desktop browser opened the separate managed Code view. Signed desktop, real runner restart,
and installed ingestion checks remain open.

1. On this computer, have one session started by Anima and one started outside Anima. Open Code, its project filter, search and command palette.
   Expected: only the Anima-started session and its project appear. There is no imported-history control. Imported sessions do not contribute to the Code attention badge.
2. Open the local Anima session, leave Code, reopen it, then restart the app and reopen the persisted session.
   Expected: the Anima session remains available. An old selected/imported session or history entry never reveals its title, messages, details or composer.
3. Open Code in an ordinary desktop browser without a local runner. For a native phone use HT-149 and HT-170-code-handoff.
   Expected: the separate managed Code view offers a node and workspace chooser. The local thread list,
   local transcripts, and imported records stay outside that view. Managed command authority follows R-458.
4. Confirm existing ingestion and session records are retained by the normal ingestion workflow.
   Expected: records remain available for future use; this UI change deletes no sessions and does not stop the watcher.

Parent-worker/device authority, TH30, remote session enablement and live SDK probes are outside this check.


## HT-205 — Clone a Code project from Git URL

State: Open. Built on `code/th60b-bounded-clone` (TH60B, TC9). The Git checkout, smart negotiation and runner refusal tests use
synthetic loopback fixtures. The installed desktop and a
successful HTTPS exchange with a real Git server still need a check.

1. Use a test account with a matching desktop, daemon and CLI. Prepare a disposable
   HTTPS Git repository with one known committed file, no sign-in and no redirect.
   Open Code, start a draft and choose Add project → Git URL.
2. Enter the test URL, a folder name and an existing parent on the daemon's
   filesystem. Confirm the displayed destination and choose Clone project. Expect
   a progress message, then selection of the new project in the draft. Expect
   the known file in that folder. No thread starts when the clone completes.
3. Repeat with a different folder through `anima agents projects clone <url> <folder>`.
   Reopen the desktop. Expect both clones in the project picker.
4. Repeat with an existing folder containing a file. Expect refusal and the
   original file. In the form, expect the URL and destination fields to stay filled.
## HT-196: The marks of the programs in Hosting (task H53; HSE-020)

Built on the branch `hosted/h53-brand-marks`: each row of Hosting > Applications and each entry of the Catalogue has a
tile before its name with the brand mark of its program from Simple Icons, in the accent colour, else the first letter
of its name. The tests check which mark each name and image gets; nobody has seen the marks drawn in the application.

1. In the desktop application of this build, signed in to a hub with a machine that has SSH on and Docker with a Compose
   project of a known program (for example Immich, Jellyfin or Nextcloud), open Hosting > Applications.
   Expected: the row of that program has its brand mark in a small tile before its name, in the accent colour; a
   program that Simple Icons has no mark for has the first letter of its name in the same tile. The tile is the same
   size on each row, and the name and the line below it are not moved.
2. Change the appearance from dark to light.
   Expected: each mark stays clear on its tile in both appearances.
3. Open the Catalogue below Applications.
   Expected: each entry has the mark of its program before its name (for example the elephant of PostgreSQL, the
   shield of Vaultwarden), or its first letter.

Result: Open.

## HT-198: The Catalogue as rows and its picker (task H55; HSE-022)

Built on the branch `hosted/h55-catalogue-list`: the entries of Hosting > Catalogue are rows as the models of the
Library, and Install from the catalogue on an empty machine opens the same list in a dialog with that machine chosen.
The tests use a fake hub in a test page; nobody has seen the rows or the dialog in the application, or used them with
the keyboard.

1. In the desktop application of this build, signed in to a hub with a machine that runs a program of the catalogue
   (for example Vaultwarden or Immich), open Hosting > Catalogue.
   Expected: the entries are rows in groups by category, each with the mark of the program, its name, its tier, its
   description, and its version and parts; the row of the program that runs ends with "Runs on" and the machine.
2. Press in the search field, type a part of a name, and press the down arrow, then the down arrow again.
   Expected: the first matching row is selected, then the next one; its description opens on the right.
3. Open Hosting > Applications, find a machine with no application, and press Install from the catalogue.
   Expected: a dialog "Install on" the name of that machine opens, with Machine set to it and the same rows.
   The button of a selected entry says "Install on" and the machine, and is off with its reason.
4. Choose a different machine in Machine, then close the dialog with Escape.
   Expected: the title and the button name the new machine; Escape closes the dialog and the focus goes back to the
   button that opened it.

Result: Open.

## HT-199: The overview at the top of Hosting (task H52; HSE-019)

Built on the branch `hosted/h52-overview`: above the list of Hosting > Applications, three numbers (Machines up,
Applications running, Routes proven) and one line with one action for each thing that needs you. The tests use a fake
hub; nobody has seen the overview with real machines and routes.

1. In the desktop application of this build, signed in to a hub with at least one machine that has SSH on and Docker,
   and one route, open Hosting > Applications.
   Expected: above the list, three numbers; under each, how many need you in the warning colour, or "of" and the total.
   While a section is read, its number is a dash with the word Reading.
2. Stop a container of an application on that machine, then open Hosting again.
   Expected: Applications running counts one less and says that one needs you; a line names the application and the
   machine with its state and the button Show. Press Show: the list narrows to that machine and to Needs you, and
   the row of the application is open.
3. Press the number Routes proven, then come back and press Applications running.
   Expected: Routes opens with the choice Needs you; Applications shows the list with Needs you chosen.
4. Switch off a machine that is listed (or take it off the network), then open Hosting again.
   Expected: Machines up counts one less; a line names the machine with its status and Open device, which opens the
   device page.

Result: Open.
## HT-188 — Managed workspace provider sign-in

Claude follow-on: use `--provider claude` and the Code panel on desktop/mobile. Verify the external verification page, hidden returned-code entry, one reply only, cancellation during input, expiry while typing, changing providers/workspaces, and refusal after reconnect or routing to another hub process. Verify that malformed and foreign-principal replies never reach the worker, and that no reply or challenge appears in logs or persistent client/hub storage. Real account completion and in-container process cleanup remain required.

State: Open for real provider sign-in and end-to-end Hub and Code behavior.

MacBook 2 SSH attempt: `anima ssh` connected and the installed CLI was present.
Workspace lookup from the SSH session stopped with "The key store failed."
Trying the user's macOS session via `launchctl asuser` was refused with
"Operation not permitted." The hub separately reported the AnimaOS test node
unavailable for managed workspaces. Provider sign-in did not start. The operator
asked to stop testing for now. To resume, use a logged-in Mac session with
key-store access and an available AnimaOS node with a running test workspace.

The Hub's enrolled poll and installed broker checks cover workspace and Code
command deadlines with a two-second clock offset. The packaged AnimaOS daemon
also enrolled against the disposable Hub and returned prepare, start, Code,
stop and delete receipts. See the
[clock skew results](research/spare-computer-os/redesign-implementation.md#clock-skew-in-workspace-and-code-command-delivery)
and the
[installed lifecycle results](research/spare-computer-os/redesign-implementation.md#installed-daemon-and-hub-workspace-lifecycle).

The local signed upgrade rehearsal verified that the packaged broker
settled a workspace stop after lock contention, refused an expired offer,
and returned to the published preview without losing identity or work.
[Signed broker rehearsal](research/spare-computer-os/redesign-implementation.md#signed-upgrade-with-the-packaged-workspace-broker).

On preview `20261201030023`, an offline installed VM exercised the packaged
Codex and Claude login workers. Closing broker input ended both workers
and their provider process groups. The broker also ended a Claude login
at expiry with the client input still open. The same workspace runner
answered after each case. See the
[installed cleanup results](research/spare-computer-os/redesign-implementation.md#installed-provider-sign-in-cleanup).
A further offline run exercised opening and cleanup through the private link
with a two-second clock offset. See the [provider deadline results](research/spare-computer-os/redesign-implementation.md#provider-sign-in-deadlines-over-private-link).

The frozen fresh-install harness exercises two owned workspaces through the
installed lifecycle and preview sockets. Each replies to the runner's list
command, starts its packaged Codex and Claude CLI for a version check, and
serves different content on its own loopback port 3000. The harness checks
wrong principal and generation, revocation, and the absence of Docker port
publishing. Real login, Hub relay and desktop/mobile use remain separate
acceptance steps.

Before signing in, allow a test public repository in the VM's work policy and prepare a workspace pinned to a known commit. Start it from Code and verify the files and exact commit in the selected workspace. Repeat with an unavailable commit and with policy removed after preparation. Expect a refusal, no Code session for the failed generation, and successful reconciliation and deletion without interrupting a hosted application. Also start an empty workspace without a repository.

Repeat with a test private repository connected in Projects. Select it in Code
on a capable enrolled node and verify the exact commit after first start.
Stop and restart the workspace without requesting another checkout credential.
Repeat with a disconnected GitHub account and an interrupted first start.
Expect a refusal or a recoverable workspace state as appropriate, with no
token in Git configuration, runner environment, logs, or workspace files.

1. On an enrolled test VM with a prepared, running and enabled workspace, run `anima code node login <device> <workspace> --generation <generation>` in an interactive terminal as its owning person. Complete the displayed Codex device flow using a test account.
   Expected: one fixed Codex verification URL/code, then success; subsequent Codex work in that workspace uses the sign-in without exposing credentials.
2. Start again and close the CLI, then repeat while revoking the hub login or stopping the workspace.
   Expected: the sign-in stream closes, the worker and provider child terminate, and no challenge enters command receipts or logs. Hosted applications continue running.
3. Try a different human principal, stale generation, disabled workspace, `--no-input`, `--json` and redirected output.
   Expected: refusal; no host shell, arbitrary URL or host-port connection is opened.
4. Interrupt the network after accepting a challenge, and allow an unused challenge to expire.
   Expected: no automatic sign-in restart, no success claim without confirmation, and no surviving provider process after the configured lifetime.

5. In the Code app, choose the same node/workspace and use Sign in to Codex. Cancel, switch workspaces, navigate away and interrupt the network in separate attempts.
   Expected: the displayed code is cleared, the operation does not restart after reconnect, and the previous workspace never receives events for a new selection. Repeat on desktop and mobile; confirm the verification link opens correctly and keyboard/screen-reader access works.

Visual and end-to-end qualification of the Code app adapter remains open.
For the Claude return-code flow, verify successful sign-in with a real
account and cleanup when Code or the Hub closes an active attempt.


**Choose an available destination.** With hosted load active on two
enrolled AnimaOS nodes, choose an available node from the workspace move
form while the only candidate has insufficient headroom. Confirm Code
reports that it is waiting and the source session and preview still serve.
Free capacity or connect a fitting node. Expect one selected destination
and the usual fenced handoff. Keep checking the hosted application while
the new workspace starts. Repeat with a routing exclusion, a maintenance
drain and a request withdrawn while waiting. The excluded or draining
node should stay ineligible, and the withdrawn request should leave the
source running.

In the controlled relay fixture, delay the source's handoff poll while
the destination briefly reports enough capacity and then reports a
hosting hold. Let the source poll resume. Code should keep waiting and
the source session and preview should still work. Restore capacity and
drop the first export reply after the Hub commits it. The next source
poll should recover the same transfer and destination.

**Continue a session after a move.** Start a Codex session with an easily
recognizable project goal and a second prompt. Select a named destination
and check the continuation option while a hosted application there leaves
insufficient headroom. Confirm Code shows it is waiting for the selected
node, the source session and preview still work and the hosted application
stays available. Keep another eligible node available and confirm the
move stays bound to the selected destination. Restore headroom there,
enable Code, and sign in to Codex on the destination. Expect one new session
with the previous conversation available and the same permission mode. Open
Code again to verify the destination receipt and transcript remain discoverable.
Repeat with Claude, with continuation unchecked, and with withdrawal winning
before activation. Verify provider credentials stay in their original workspace.

**Managed preview and forwarding.** The installed preview `20261201030023`
passed two-workspace isolation, application 401, live revocation and refusal
without host-port fallback over synthetic private peers. See the
[installed private-link results](research/spare-computer-os/redesign-implementation.md#installed-private-link-workspace-previews).
A separate PostgreSQL-backed check exercised the Hub's HTTP handoff and
WebSocket revocation with a fixture dial peer. See the
[Hub handoff results](research/spare-computer-os/redesign-implementation.md#hub-http-preview-handoff-and-revocation).
A joined fixture also ran the Hub handoff through the private link to a
workspace on the installed preview, with a two-second node clock offset.
See the [joined fixture results](research/spare-computer-os/redesign-implementation.md#joined-hub-and-installed-workspace-preview).
The Mac transport also passed the joined path with an occupied local port,
a separate curl process, chunked HTTP, development WebSocket and live
revocation. See the [Mac forwarding fixture](research/spare-computer-os/redesign-implementation.md#mac-forwarding-through-the-hub-to-an-installed-workspace).
Continue through the enrolled Code app below.

In two disposable workspaces, serve different responses on IPv4 loopback
port 3000. From Mac Code, select each
workspace and check that its detected port opens the matching private preview.
Occupy local port 3000 with a disposable Mac service, then try to forward the
workspace port. Code should report the conflict. Choose local port 3001 and
use the address shown by Code to make an HTTP request from the Mac. Confirm it
returns the selected workspace's response and the Mac's port 3000 still serves
its own content. Repeat with a streaming response and WebSocket hot reload.

On the frozen OS, hub and desktop builds, configure the disposable workspace
app with an unprotected `/public` route returning a workspace-specific marker
and a `/restricted` route returning 401 without app authentication. Keep the
forward open in Code and run the following from macOS Terminal as a separate
process. Substitute the actual local port shown by Code.

```sh
/usr/bin/curl -q --noproxy '*' --max-time 10 --include http://127.0.0.1:3001/public
/usr/bin/curl -q --noproxy '*' --max-time 10 --include http://127.0.0.1:3001/restricted
```

Expect 200 with the selected workspace's marker and 401 without the protected
response. Record the candidate revisions and both results. The hub grant
authorizes the relay. Any process with access to Mac loopback can use the
open listener and is subject to the workspace app's own authentication.
Per-user isolation remains an open release gate if required on shared Macs.

Change workspace generation, revoke the preview or interrupt the private link
in separate attempts. Active streams should close without reconnecting to a
different server. Confirm expiry and leaving Code release the local listener.
An ordinary LAN client must be unable to connect to the forwarded port.

With the preview open, move its workspace while another workspace on the
destination serves different content on the same port. Check that the old
view and forward stop serving, and that Code still shows the selected port.
Restart the development server in the moved workspace. Reconnect and open
the preview from both desktop and mobile. Verify the response comes from
the moved workspace and that a fresh local forward requires explicit start.
Repeat with Code closed during the move and reopen it to recover the choice.

**Workspace move in Code.** With two enrolled disposable nodes and a hosted
HTTP sentinel on the source, choose Move workspace in Code. Verify the exact
destination and storage review. Compare an uncommitted file on both nodes.
Check that the source remains fenced and the sentinel stays available. Drop
the destination's connection after the local activation is recorded and
before the Hub receives its report. Reconnect and confirm Code follows the
same transfer to the destination, which offers the next workspace generation
only after activation is acknowledged. The old node must refuse a launch
with the transferred workspace identity.

**Withdraw a workspace move.** In Code, withdraw while the destination copy
is staged. Interrupt the destination after its withdrawal seal is written,
then reconnect. Verify that the destination releases only the unpublished
copy and the source retains its project and can start its next generation.
If the Hub already offered activation, the source must stay fenced until the
destination settles. When activation was never offered, repeat with the
destination offline. Verify that the source can recover and the destination
cleans up on reconnect. Repeat with a destination that already activated
but has yet to report to the Hub. The destination should stay active and the
source should remain fenced.

**Remove the retained copy.** After activation, confirm Delete retained
copy in the destination's Code workspace panel. Verify that captured sources
and dependent builds hold deletion. Release those dependencies on the
disposable source, interrupt cleanup after the deletion intent, and reboot.
The same request should complete and release the source reservation while the
destination project and hosted sentinel remain available. Confirm the removed
source can receive a subsequent move of the same workspace at a newer generation.

**Workspace handoff fence.** On a disposable installed node, start an owned
coding workspace and a separate hosted HTTP sentinel. Write an uncommitted
change in the workspace. Begin a source fence with an exact transfer UUID and
destination device UUID. Interrupt the operation after the stopping record
is synced, then reboot and repeat the exact request. The original workspace
runtime, network and resource reservation should be absent before status
becomes fenced. Verify the uncommitted bytes remain on the source, a held
preview closes, the old runtime and a new generation are both refused, and
the source files cannot be deleted through normal workspace deletion. Reject
a replay with a different destination, owner or generation. Check the hosted
sentinel during fencing and after the planned reboot. Test rollback across
the fence-record format with the source's files and hosting intact.

With that exact source fenced, describe the project and export its archive
twice. Compare both lengths and SHA-256 digests with the receipt. Use a
fixture with staged, unstaged and untracked edits, executable files, Git
objects and a provider profile in the sibling home. Compare the archive
tree with the project and confirm that the sibling profile stays on the
source. A changed receipt, an escaping link, interrupted stdout or hosting
pressure should prevent successful export while preserving the source.

On a disposable destination with a matching policy and adequate quota,
start a restore using the exact fenced checkpoint. Stop the transfer mid-file
and reboot. The destination should remain unpublished, with its quota reserved.
Replay using the same import and full archive. Compare worktree files, Git
index and links with the source. Check wrong destination, different source
device, conflicting workspace, extra bytes and altered digest separately.
While restored, confirm that ordinary start is refused. Activate the exact
receipt and start under normal admission. The generation must advance once,
the source must stay fenced, and the destination must use its own provider
authorization. Repeat under hosting pressure and with an active hosted
sentinel. Hub authorization across the two VMs remains a separate check.

## HT-189 — AnimaOS interrupted build cancellation

State: Open. Owner: the AnimaOS redesign in [spare-computer-os.md](proposals/spare-computer-os.md).

On a disposable installed VM with the latest execution package, start a synthetic build and cancel it. Interrupt the cancellation caller after its durable `cancelling` receipt is written but before termination cleanup finishes. Exercise both explicit reconciliation and boot recovery, including a worker that exported before cancellation won the attempt lock.

Expected: cancellation remains authoritative; reconciliation ends at `cancelled`, never `verified`. The build cgroup must be empty before capacity and source leases are released. Repeated cancellation/reconciliation is safe, export refuses the cancelled attempt, and unrelated hosted applications remain running. A failed termination observation keeps capacity reserved. Do not synthesize a successful receipt or weaken the termination checks to make the scenario pass.

The disposable VM on preview `20261201030023` passed direct build
cancellation, caller interruption, reboot recovery, and retry after
failed termination observation. It also exercised interrupted artifact
release and retry after a Btrfs deletion refusal. The hosted HTTP sentinel
kept its PID and continued serving. The enrolled job lifecycle remains
open. See the [qualification record](research/spare-computer-os/redesign-implementation.md#x86-64-preview-and-source-snapshot-qualification).

For the same build-lifecycle check, interrupt a confirmed artifact release after `deleting` is durable, both before and after subvolume deletion. Exercise explicit reconciliation, cancellation retry and boot recovery. Expect `deleted`, absent scratch/artifact storage, released capacity and source lease, and export refusal. No recovery path may promote this attempt back to `verified` or replace its deletion intent with cancellation. Verify repeated cleanup and a refused Btrfs deletion without removing unrelated workspace or hosting storage.

## HT-202 — The Builds release bucket

1. Point a test Builds hub at a disposable R2 bucket and publish four versions of one desktop target.
2. Read the target's current feed and list the versioned desktop files in the bucket. Expect the feed
   to name the fourth version and its files to be present. Expect the oldest version's desktop files
   and updater signature to be gone and the three newest versions to remain.
3. Open the oldest Builds job. Expect its state to remain Published.

## HT-206 — Remote Code on an enrolled Mac

State: Open.

2026-11-28 installed-device investigation: a completed end returned `Stopped`, which the remote
receipt adapter did not recognize. An acknowledgement arriving after its 20-second local timeout
was also discarded. The repair records a fully completed stop and retains the acknowledgement wait
until the runner-owned caller answers or closes. Regressions reproduced both defects before repair.
An agent-run signed Mac candidate against the hosted test hub completed a fresh launch, first prompt,
follow-up prompt and exact-process end with terminal receipts; replaying the follow-up ID did not
repeat its effect. The earlier disposable enrollment retains uncertain receipts and is not evidence
of successful recovery. A further live check observed `threads_off` while the local switch stayed on: concurrent ordinary
hub requests returned `UNAVAILABLE`, so the 30-second target advertisement expired. The daemon now
serializes ordinary requests for the same credential across clients, includes the queue in each
request deadline, and leaves command polling independent. A real HTTP regression reproduced the
503 collision before repair. Physical-phone retry, credential renewal and reboot checks remain open.

Use a signed Developer ID build, a disposable Mac and a test hub. Start with a fresh enrollment. Permit a test project and enable remote starts on the Mac.

1. Start a thread from the hub. Check that one provider starts and that it receives the first prompt once.
2. Restart the daemon while the provider runs. Send another prompt from the same account. Check that the original provider receives it once and that the local process continues.
3. Repeat after renewal of the daemon's hub credential. Check that the thread and its answer remain available.
4. Interrupt the holder during dispatch. An ambiguous child must block new starts after a same-boot restart. After reboot, the uncertain attempt stays in reconciliation and a fresh request can proceed.
5. Turn remote starts off. A new hub start is refused. The existing local thread remains accessible. End the provider and remove the test enrollment.

## HT-207 — Remote Code on a supervised Linux installation

State: Open.

Use the [protected Linux installation procedure](procedures/linux-th32.md) on a disposable device.
Enroll through a test hub over HTTPS and permit a disposable project.

1. Start a remote thread and check that its provider runs as the configured login user. Send a prompt and check for one provider effect.
2. Restart the supervised daemon worker. Confirm the original holder and provider stay alive. Send a second prompt and check one effect.
3. Renew the credential through the test hub. Confirm a new command reaches the original provider and returns one receipt.
4. Stop the system unit. Confirm the daemon, holder and provider exit. Revoke the test enrollment and remove its authority.

## HT-351 — The switch "Threads may start here" and its folders

State: Open.

TH33 of [agent-threads.md](proposals/agent-threads.md) adds `anima-daemon threads here <on | off>` and
`anima-daemon threads folders [<folder>...]` (`crates/daemon/src/remote_code/start_here.rs`), and a refusal line of
the hub in `runner.log`. Tests prove the settings file, the real paths, the policy that reads them and the command
line. They do not prove a real hub, a real provider or the installed daemon.

Use the setup of HT-207 with two disposable folders, `allowed` and `other`, each a Git repository that the hub offers
as a project. Run each command as the login user of the daemon.

1. Before any command, try to start a remote thread in `allowed`. Expected: the device offers no project and no
   thread starts, because the switch is off by default.
2. Run `anima-daemon threads here on`. Expected: it says that threads may start here and that no folder is permitted
   yet. A start still does not run.
3. Run `anima-daemon threads folders <path of allowed>`. Expected: it prints the real path of `allowed`. Within one
   minute the device offers `allowed` and not `other`. Start a thread in `allowed`: it starts.
4. Ask the hub to start a thread in `other` (for example with a test hub that sends a claim for it). Expected: no
   program starts; `~/.config/anima-daemon/threads/runner.log` (or the daemon folder of the Mac) has a line with
   `"kind":"refusal"`, `"source":"hub"` and a fixed word, and no path and no prompt text.
5. Run `anima-daemon threads here off` while the thread of step 3 works. Expected: the thread ends its turn; a new
   prompt from the phone is refused with "threads off", and the device offers no project.
6. Run `anima-daemon threads folders` with no folder, then `anima-daemon threads here on`. Expected: it says that no
   folder is permitted, and no start runs.

## HT-208 — Mobile Code conversation layout

State: Open.

M2-8 of the mobile plan changes the Code inbox, start form, conversation and offered controls. Synthetic tests cover request identity, access choices, draft retention and refusal to send without an offer. They do not prove the installed phone keyboard, safe areas or VoiceOver/TalkBack.

1. On an iPhone and Android signed build, open Code, then History. Find a conversation by title, then clear the search. The list stays inside the phone safe areas. Close History and confirm that you can use the bottom navigation.
2. Start a new thread in a disposable permitted project. Type a prompt, choose the computer/folder/program and explicitly choose access. Close and reopen the Project sheet. The prompt and choices stay intact. Start stays disabled until all required choices are present. When the start is confirmed, tap Open thread. The conversation opens with History closed.
3. Open a shared conversation. Read the replies, expand the computer details and use the composer below the transcript. With large text and the keyboard open, controls remain reachable without horizontal scrolling.
4. Disconnect the phone while drafting. The draft stays visible and sending is unavailable until the computer offers it again. A pending send offers recovery of the same action, not a second automatic send.
5. Review a live approval and its details. Only offered answers are available. When the computer offers to end the session, open Session controls and confirm that it asks before ending the session. A desk thread with no remote offer stays read-only.

This layout check does not replace HT-201 or the daemon delivery checks.

## HT-209 — Linux screen sharing with no typed password

State: Open.

LVS-T5 of the [Linux screen sharing plan](plans/linux-screen-sharing-plan.md). Tests cover the password
format, the `krfbrc` encoding, the K8 Section 11 wire and the reason codes. They do not prove a real krfb,
the portal grant or the app on a real Linux desktop. Needs LVS-T1 to LVS-T4 on the test hub.

1. On a Linux desktop with krfb and an enrolled daemon, give the device record a VNC user name and a wrong
   password. Open VNC in the app. The app says "This VNC server does not use a user name. Clear the user
   name, or use Turn on screen sharing again." Nothing else is typed in any step that follows.
2. On a krfb older than 24.02 (`dpkg-query -W krfb`), first run `crates/daemon/krfb/build-restore-plugin.sh`
   once and confirm that it prints the path of the installed `pw.so` (LVS-D1). Then use Turn on screen
   sharing. Within one push interval the setup shows as done, the device record has no
   VNC user name, and `~/.config/krfbrc` holds a new obscured password. Open VNC: the desktop shows and
   takes keyboard and mouse input. If the portal asks once to share the screen, allow it and note that.
3. Restart `krfb.service`, then log out and back in. Open VNC again. No portal dialog appears.
4. Change the krfb password by hand. Open VNC. The app says "The computer refused the VNC password. Use
   Turn on screen sharing again to make a new one." Use it once and confirm VNC opens. Then change the
   password by hand again and wait 15 minutes without using the button: the daemon sets a new password by
   itself (LVS-006) and VNC opens.
5. Run `anima` setup of screen sharing for the device from the CLI and through MCP. Neither output, the
   hub log nor the daemon journal contains the password.
6. On a Linux device without krfb, Turn on screen sharing shows the one-sentence install hint.
7. From a LAN address outside the VPN, try port 5900. It is refused.

## HT-211 — A model request from the Mac to pop-os through the link (L1-12)

State: Open.

Task L1-12 of the [compute plan](plans/compute-plan.md); the record is
[peer-path-spike.md](research/compute/peer-path-spike.md). The gates and the run on `pop-os` prove the path on one
machine only. They do not prove a direct path between two machines (NAT traversal) or its delay. The probe uses
new keys for each run and opens no port of the hub.

1. On `pop-os` and on the Mac, in a checkout of the branch `compute/l1-12` (or of `dev` after its merge), run
   `cd link && go build -o peer-probe ./cmd/peer-probe`. Each build ends with no output.
2. On the Mac, with both machines on one home network, run `./peer-probe caller`. It prints a caller key and
   waits.
3. On `pop-os`, run `./peer-probe node -admit KEY`, with the caller key of step 2 in place of `KEY`. It prints
   "node address" and the address in one line, and waits.
4. Paste that address into the Mac terminal and press Enter. The Mac prints the lines `cold`, `path`, `kept
   stream`, `new stream each` and `bulk` within one minute. Expected: `path: direct` in the last `path` line.
   Copy the output.
5. Stop both with Ctrl-C. Do steps 2 to 4 again with `TS_DEBUG_ALWAYS_USE_DERP=true` before each command.
   Expected: `path: relayed`.
6. Put the Mac on a different network (for example a phone hotspot) and do steps 2 to 4 again. Note whether the
   last `path` line says `direct` or `relayed`.
7. Give the outputs of steps 4 to 6 to the session that owns L1-12. It writes them in Section 3 of the record
   and gives the go or the no-go of the plan.


## HT-224 — Published self-hosted hub image

Status: Open. Plan: [U15](plans/daemon-and-hub-update-plan.md#tasks).

The main release workflow builds the Linux x86-64 Docker image, runs migrations in
a fresh PostgreSQL database and checks HTTPS health and the bundled web client.
The operator checks the published path and upgrade from the preceding release.

1. Open the version's `hub-<version>` GitHub Release. Confirm its source tag and the
   image's `org.opencontainers.image.revision` match the main release commit.
2. On a test self-hosted hub running the preceding version, follow the backup and
   [image upgrade](../deploy/README.md#use-a-released-hub-image) steps. The checksum
   matches. Migrations finish and the hub and web UI start.
3. Check a device that was enrolled before the upgrade. It stays enrolled and
   reports after the upgrade. Exercise the rollback with the prior image and the
   preserved state in the test environment.

## HT-257 — An iPad enrolls as iPadOS (M3-9)

Status: Open. Plan: M3-9 of [mobile-plan.md](plans/mobile-plan.md) (R-677, MOB-044).

Built: the operating system iPadOS in the hub contract (`IPADOS`), the hub and its database, `anima device create`
and `anima device update` (`--os ipados`), the MCP tools that create and change a device, and the client. The Anima
app on an iPad now enrolls its own device with iPadOS; the Devices list shows the Apple mark and the label "iPadOS".
The client tests cover the label, the mark and the value that enrolment sends. No test ran the app on a real iPad.

1. On a test hub that runs this build, remove the device of the iPad if it is in the list.
2. Install a build of this branch on an iPad, sign in to the test hub and join its link. Open Devices, then Add
   device, then "Enroll this iPad". Expected: the new row of the iPad shows the Apple mark and "iPadOS".
3. Open the device and its Settings. Expected: Operating system says iPadOS, and the list also offers it for a
   different device.
4. On a computer, run `anima device get <the iPad>`. Expected: the operating system is `IPADOS`.
5. Enroll an iPhone the same way. Expected: its row still says "Other OS".

## HT-225 — Nightly updater isolation and stable promotion rehearsal

Status: Open. Plan: [B8l](plans/projects-and-builds-plan.md#tasks).

The gates exercise full staging proof, the local promotion, and the nightly bundle
configuration. Only an operator can verify the installed clients and publishing access.

1. Keep `ANIMA_NIGHTLY_PUBLISH` and `ANIMA_SUNDAY_PROMOTION` off. Build a signed nightly.
   Check the notarized Mac bundle and signed Linux AppImage in disposable environments.
   The Mac bundle identifies itself as Anima.ing Nightly. Both apps use the separate updater key.
2. Use a disposable nightly publication destination and publish an update. A nightly
   install receives the update. A stable install requests its stable feed and receives
   no nightly. A stable verifier refuses the nightly signature.
3. Use the configured nightly identity for the boundary check. In a disposable storage
   fixture with the production policy, the nightly identity writes to the nightly bucket
   and is refused access to the stable bucket. Use `ANIMA_NIGHTLY_PUBLISH=check` on
   `main` to check the production session before enabling publication. The job must
   list the nightly bucket and receive a denial from the stable bucket. It writes no files.
4. Rehearse promotion of the qualified tree, including a held run and an unchanged
   staging tree. The workflow shows the exact parents, tree, version, and staging run.
   The manual rehearsal changes no refs or public feeds. Confirm the configured
   promotion identity can trigger the public push workflows during the approved pilot.


## HT-306 — The install of a catalogue entry on a real machine (H60)

State: Open.

Task H60 of the [hosted applications plan](plans/hosted-applications-plan.md), ruling R-692. Built on
the branch `hosted/h60-catalogue-install`: `installCatalogueEntry` queues the Compose file of the entry and its
environment file as a managed apply; the Catalogue picker of Hosting has Install, and the line under the head of the
entry follows the apply. The gates prove the queue, the files that the machine receives and the screen with a fake
hub. They do not prove that the entry starts on a real machine, or the screen with a real hub.

1. Use a hub (a machine of a hosted hub pairs through the link, HT-190) and a Linux machine with Docker
   whose applications program is on. In Hosting, on the group of that machine, select Install from the catalogue.
   Expected: the picker opens with that machine chosen.
2. Select Uptime Kuma, then Install on the machine. Expected: the line under the head says "Queued for the device.",
   then "Preparing the deployment." and "Applying Compose on the device.", and at the end a line that starts with
   "Applied.". Install is off while the apply runs.
3. On the machine, run `docker ps`. Expected: the container of Uptime Kuma runs. In Hosting, the application is in
   the list as managed.
4. Select Dawarich, then Install. When it is applied, open its environment file on the machine. Expected:
   `DATABASE_PASSWORD` and `SECRET_KEY_BASE` each have a value of 64 hexadecimal characters, not the value of the example.
5. Select PostgreSQL. Expected: Install is off, and the line says that the entry needs a database and task H6.
6. Run `anima catalogue install uptime-kuma --device <machine>` from a terminal signed in with a login token. Expected:
   the command prints the apply and `anima containers apply-status <id>`; that command shows the state.

## HT-226 — Brand marks in their real colours

State: Open.

Phase J of the [site-language plan](plans/ui-site-language-plan.md) (UI-014, UI-016). The client draws each brand
mark in the colours of the brand, from the table `apps/client/src/lib/icons/shapes.ts` that `design/bin/icons.ts`
writes. A mark that is only black or only white is drawn in the text colour. The tests prove the table and the
SVG that the client writes. A colour mark under 3:1 on a surface of an appearance sits on a light or dark tile in
that appearance (UI-014); the tests prove which marks get a tile and where. They do not prove how the marks and the
tiles look on the screen in the two appearances and the two palettes. This check records the marks that are hard to
see.

1. Open the desktop application in the dark appearance. Open Devices. Expected: the mark of each operating
   system has the colours of its brand (for example Ubuntu orange, Windows blue, Tux black, white and yellow).
   The Apple mark has the text colour. A Pop!_OS computer shows the Pop!_OS mark, an Omarchy computer the Omarchy
   mark, an Anima OS computer the blue doorway mark of Anima, and a Bazzite computer the blue and violet Bazzite mark.
2. Open Hosting. Expected: the mark of each program in Applications and in the Catalogue, and the mark of each
   publisher in Library, has the colours of its brand. The marks of GitHub, Vercel and Ollama have the text
   colour.
3. Open Code. Expected: the Claude mark is orange and the OpenAI mark has the text colour.
4. Open `/specimen`. Expected: the section "Icons · Carbon and brand marks" shows the Carbon icons in the text
   colour and the brand marks in their colours.
5. In the dark appearance, look at the marks of Debian, MySQL and Qwen. Expected: each sits on a light rounded tile,
   a little smaller than a mark without a tile. Tux sits on a light tile, so its black body shows.
6. Do steps 1 to 4 again in the light appearance. Expected: the same marks, in the same colours. The marks of
   Grafana, MongoDB and Pop!_OS sit on a dark rounded tile; Debian, MySQL and Qwen have no tile.
7. In Settings, choose the palette Nord and do steps 1 to 6 again. Expected: the same tiles as in Graphite (the marks
   are measured on Graphite only), in the tile colours of Nord. Some marks without a tile can be fainter in Nord, and
   on a dialog in each palette.
8. Write each mark that you cannot see well, or whose tile looks wrong, on its row in this entry. The operator
   decides whether such a mark gets a different source or stays as it is.
## HT-227 — Read-only file systems are not disks

Status: Open. Requirement: MET-027 (the read-only rule).

The daemon and the SSH collector now read `/proc/mounts` (Linux) or `mount` (macOS) and leave out
each read-only file system: a disk series, the Disk value of the fleet list and the mounts of a
drive. The tests use captured outputs; they did not run on a real Fedora Atomic computer or a Mac.

1. Update the daemon on `bazzite` (Fedora Atomic). Open the device. Storage shows no `/` row of
   43.2 MiB, and `/sysroot` is not a mount of `nvme0n1`. The fleet list shows Disk near 52 %, not 100 %.
2. On a Mac with the daemon, mount a disk image (open `Anima.dmg`). Storage shows no row for the
   image under `/Volumes`, and the fleet Disk value is the value of `/System/Volumes/Data`.
3. On a Linux device collected over SSH (no daemon), the disks are the same as before the update.

## HT-235 — A check and a web interface entry for an installed application

Status: Open. Requirement: HOST-008 (R-212), task H17 of
[hosted-applications-plan.md](plans/hosted-applications-plan.md).

When an apply of an application is done, the hub adds a Docker check for the first container of each
service (`anima-<application>-<service>-1`) and, for each TCP port that the file publishes on an address
other than the machine itself, a web interface entry `http://<address>:<port>/` with the name of the service.
The tests use a synthetic report; they did not run on a real machine.

1. In Hosting, install an application whose Compose file has two services and publishes no port past the
   machine. Open the device. Checks shows one Docker check for each service. After the next run of the
   checks, each is Up.
2. Stop one container in Hosting. Its check goes Down after the retries.
3. On a machine with "Open to the network" on, install an application that publishes port 8080 with no
   address. The device shows the web interface entry of the service; it opens the page of the application.
4. Update the same application. No second check and no second entry is added.

## HT-232 — Switch between the installed desktop channels

Status: Open. Plan: [B8p](plans/projects-and-builds-plan.md#tasks).

Settings → App and tools shows the channel of the running app and opens the other channel's installer.
The component tests cover both directions and the browser handoff. Check installed apps and the public
installer links after nightly publication has passed the isolation check in HT-225.

1. On a Mac and on x86-64 Linux, open a signed stable build containing B8p and go to Settings → App and tools.
   Nightly updates is off. Press the switch, then close the dialog. The switch stays off and no browser opens.
2. Press the switch and choose Download Nightly. The browser downloads the nightly disk image or AppImage
   from the nightly host. Install it alongside stable as the dialog describes, quit stable and open nightly.
   The switch is on. Use the same test hub and confirm the devices and projects are still available.
3. On nightly, press the switch and choose Download Stable. The browser downloads the stable installer
   from the stable host. Quit nightly and open stable. The switch is off and the stable app can open the same hub.

## HT-308 — The Hosting page of one machine

Built on the branch `hosted/h51-machine-page` (task H51, HSE-018): the name of a machine in Hosting > Machines opens
its page at `/hosting/machines/<machine>`. The page has the name, the status, the age of the last reading, the link
Device page, Pull a model here and Install here; four tiles of the last hour from the device metrics; then the
applications, models, volumes and routes of that machine in the rows of their sections. The tests use a fake hub;
nobody has seen the page with a real machine.

1. In the desktop application of this build, signed in to a hub with a machine that has SSH on and has sent metrics for
   an hour (for example `pop-os`), open Hosting > Machines and select the name of the machine.
   Expected: the page of the machine opens below Machines, with its name, the status words of Devices and the age of
   the last reading. Device page opens the device page of the same machine.
2. Read the tiles.
   Expected: Processor, Memory, the disk of the reading (for example Disk /) and, on a machine with a GPU that has its
   own memory, VRAM. Each tile has a value now, a line of the last hour and "Peak in the last hour" with a value that is
   the highest point of the 1 hour charts of the device page.
3. Compare the lists with the sections of Hosting.
   Expected: Applications, Models, Volumes and Routes show the same rows as Hosting > Applications, Models, Storage and
   Routes with only this machine; no row of a different machine is shown.
4. Select Install here.
   Expected: the catalogue picker opens with the title "Install on" and the name of the machine; its Machine choice has
   this machine.
5. Select Pull a model here on a machine that takes model work, choose a variant and select Pull.
   Expected: the dialog opens with this machine chosen; the copy appears in Models of this page and in Hosting > Models.
   On a machine that never asked the hub for model work, the dialog says so and Pull stays off.
6. Open the page of a machine whose daemon sends no metrics.
   Expected: in place of the tiles, "No metrics in the last hour. The device page says how to turn them on."

Result: Open.

## HT-261 — The fit of a catalogue entry on each machine

Status: Open. Requirement: HSE-023 (task H56 of hosted-applications-plan.md).

The description of a catalogue entry has one row for each machine of Hosting: Can run, Port in use, Not read, Offline
or Reading, with the reason in words. Install names the first machine where the entry can run. The tests use fixed
machines and ports; they did not read a real machine.

1. Open Hosting > Catalogue and select calibre-web. Below the facts, "calibre-web on the machines" has one row for each
   machine. The machine with Docker says Can run, and Install says "Install on" with its name.
2. On the machine with Docker, start a container that publishes the port of calibre-web on the machine:
   `docker run -d --name portcheck -p 8084:80 nginx`. Select Refresh in Hosting, then calibre-web again. Its row says
   Port in use, "Port 8084/tcp is in use by the container portcheck." Remove it after: `docker rm -f portcheck`.
3. The machine with no Docker says Not read, with the sentence of the hub that no docker command is in PATH.
4. The offline machine says Offline, "The machine is offline, so the hub cannot read it."
5. In Hosting, select Install from the catalogue on a machine group. The picker has that machine chosen, and Install
   names it, whatever its fit.
## HT-392 — An install that runs is a row of its machine group

Status: Open. Requirement: HSE-025 (task H58 of hosted-applications-plan.md).

An install that the operator starts from Deploy Compose in Hosting is a row at the top of its machine group until the
machine reports the application. The tests use fixed applies; they did not reach a real machine.

1. On a machine with Manage applications on, open Hosting > Applications and select Deploy Compose. Paste a Compose
   file with `name: h58check` and one service, for example `image: nginx:1.27`, choose the machine and queue it.
2. Close the dialog. At the top of the group of that machine, a row "h58check, Install from Anima" says Waiting…, then
   Pulling…, then Starting….
3. When the machine reports the application, the row goes, and the Compose project h58check is a row of the group.
4. While the row runs, reload the client and open Hosting in a second client: both show the row, named Install and the
   start of its application ID in the second. Log shows only lines `application_apply step=...` while the install runs.
5. Queue the same file again on a different machine where the folder of h58check belongs to a different project, or
   turn the engine off first. The row says Failed with the reason in words, with a red wash, and Dismiss removes it.
5a. Queue a Compose file with `image: nginx:no-such-tag-h58`, and an environment file with `H58_SECRET=h58-not-shown-1`
   that the service uses (`environment: [H58_SECRET]`). The row says Failed; Log shows the step lines and lines
   `application_apply output: ...` with the error of the pull. Then queue a file whose service has a bad option that
   names `${H58_SECRET}` in its command, so that Compose fails at the start. In no line of Log, of
   `anima containers apply-log` and of `anima job get`, does `h58-not-shown-1` appear; `[hidden]` can appear.
6. Run `anima containers applies <machine>` and `anima containers apply-log <apply ID>` with a login: they give the apply
   and its step lines. With an API key, `apply-log` is refused (FORBIDDEN).
7. Remove h58check after the check.

## HT-255 — The load and the numbers of each machine in Hosting > Machines

Built on the branch `hosted/h50-machine-load` (task H50, HSE-017): each row of Hosting > Machines has the meters of the
Devices list, the numbers of its applications, models and volumes, and the age of its last reading. The hub reads the
containers and the volumes of each machine through SSH; the models come from the hub. The tests use a fake hub; nobody
has seen the columns with real machines.

1. In the desktop application of this build, signed in to a hub with a machine that has SSH on and sends metrics (for
   example `pop-os`), open Devices, then Hosting > Machines.
   Expected: the row of the machine has the same CPU, memory and disk values as its row in Devices, and VRAM when it
   has a GPU with its own memory. A value over 85 % has the warning colour in both places.
2. Read the numbers of the row while the page loads, then after it loads.
   Expected: each number says Reading, then a number. Applications is the number of rows of the machine in Hosting >
   Applications; Models is the number of its copies in Hosting > Models; Volumes is the number of its volumes in
   Hosting > Storage.
3. Read Last read.
   Expected: a time such as "30 s ago", no older than the time since the last metrics of the machine.
4. Turn off a machine that has SSH on, wait until Devices says Down, then press Refresh in Hosting > Machines.
   Expected: the row says Down; Applications and Volumes say Not read, and the pointer over them shows "The machine is
   offline, so the hub cannot read it."; Models still has a number; the page does not wait for the machine.
5. Make the window narrower than a phone (below 768 px).
   Expected: each row keeps the name, the status and the meters; the numbers and Last read are not shown.

Result: Open.

## HT-316 — Clean up a machine

Status: Open. Requirement: HOST-023 (task H11 of hosted-applications-plan.md).

The tests use a fake hub and a fake machine; no clean-up ran on a real Docker.

1. On the machine, stop a container of an application that Anima installed, and pull an image that no container uses.
2. Open Hosting > Machines and select Clean up on that machine. The dialog offers Stopped containers, Unused networks
   and Unused images, all chosen, and no volumes. Beside Stopped containers and Unused images is the size that Docker
   says it can free.
3. Select Clean up. The dialog says Queued, then Cleaned up. On the machine, `docker volume ls` lists the same volumes
   as before.
4. Run `anima containers prune <machine> --images`. It asks before it queues; answer no and nothing is queued.
5. With an API key, `queueDockerPrune` is refused.
## HT-310 — The route proxy serves a private route on a real hub

Built on the branch `hosted/routes-proxy-wiring` (task H21): the hub serves the socket of the route proxy when
`ANIMA_ROUTES_SOCKET` is set, and reads the proof of each route every 10 minutes and orders its certificate. The compose
profile `routes` starts the image `anima-route-proxy` (R-747). The tests use doubles for the link, the machine, DNS and the issuer; nobody
has run the two processes in Docker. The issuer of the hub answers "not configured", so a real route gets no certificate
until the ACME account exists (OD-HOST-44); steps 3 and 4 need that account.

1. In `deploy/`, run `ANIMA_ROUTES_SOCKET=/run/anima-routes/routes.sock docker compose --profile routes up -d --build`.
   Expected: `docker compose logs hub` has no line with `fault="socket"`; `docker compose logs proxy` says
   "anima-route-proxy is off: ANIMA_ROUTE_PROXY_LISTEN is not set" and the service stops with no restart.
2. Run `docker compose exec hub ls -ln /run/anima-routes`.
   Expected: `routes.sock` with mode `srw-rw----`, owner 10001, group 10001.
2a. With the host firewall rule for 172.30.5.0/24 in place (deploy/README.md, "Route proxy"), run
   `docker run --rm --network deploy_routes busybox sh -c 'nc -zw3 172.30.5.1 22; nc -zw3 <ANIMA_HUB_ADDRESS> 443; nc -zw3 172.30.0.20 4822'`.
   Expected: each of the three connections fails.
3. Add a private route for a web application of a machine of the link, put its TXT record in the DNS, and wait 10 minutes.
   Expected: the page of the route in Hosting > Routes says the name is proven; its certificate says "not configured".
4. With an ACME account, set `ANIMA_ROUTE_PROXY_LISTEN` and the private address of the proxy, start the profile again, and
   open the name from a computer of the network of Anima.
   Expected: the page of the application; from outside the network of Anima, no answer.

Result: Open.

## HT-284 — Split a dev train before the remaining jobs finish

Status: Open. Requirement: R-252 (task B8q of projects-and-builds-plan.md).

The conductor reads the jobs of an active train run. The tests cover the verdict.
They do not exercise cancellation with the GitHub Actions token.

1. After B8q lands, open the next train run of two or more branches where a required job
   fails while another job is still running. Use a failure other than a confirmed
   hosted runner disconnect. Note the failed job and its time.
2. Open the running `merge-to-dev` workflow. Expected: the conductor names the failed
   job, retires the train ref and requests cancellation of the failed run. The next
   train starts with the first half whose tips have not moved.
3. Check the history of `dev`. Expected: the failed train did not advance `dev`.
   The next train can advance it after all of its required jobs pass.

## HT-319 — The Compose file of an application from a repository, and a followed branch

Result: Closed by the operator on 2026-12-10, with no run recorded (chat, 2026-12-10).

Built on the branch `hosted/h23-repo-source` (task H23, HOST-039, R-760): Deploy Compose in Hosting, and
`anima containers apply --from <repository> --ref <branch or commit> <path>`, read the Compose file at one commit of a
repository of a project and queue it as a managed apply. The hub keeps where the file comes from
(`anima containers apply-source`). A branch can be followed: every 5 minutes the hub reads its head; REVIEW records a
newer commit for the operator (`anima containers apply-pending`), AUTO applies it. A force-push, a refusal of the
Compose rules or a new `${NAME}` waits, also under AUTO. The tests use a fake GitHub and a fake hub; nobody has applied
a file from a real repository, and no test runs the 5-minute check of a branch. The commit of a source is the commit of
the last apply that the hub queued, not one that the machine confirmed.

1. Make a private test repository on GitHub with `deploy/compose.yaml` that starts one small service (for example
   `traefik/whoami`, pinned by digest, on `127.0.0.1`). Add it to a project in Anima. In Hosting, press Deploy Compose,
   choose From a repository, the repository, `main`, `deploy/compose.yaml`, Follow the branch Pinned, and Queue apply.
   Expected: the apply is queued and then done; `anima containers apply-source <application>` shows the head commit of
   `main` and Follow PINNED.
2. Type `.env` as the path and Queue apply.
   Expected: the hub refuses it and says to give the environment file in the dialog.
3. Run `anima containers apply-follow <application> review`, push a commit to `main` that changes the image tag, and wait
   up to 6 minutes. Expected: `apply-source` shows the new commit as Waiting commit, and the machine still runs the old
   version. Run `anima containers apply-pending <application>`. Expected: the new commit is applied and becomes Commit.
4. Run `anima containers apply-follow <application> auto`. Expected: the warning that anyone who can push to the branch
   controls what the machine runs. Push a commit that changes the image tag and wait up to 6 minutes.
   Expected: the machine runs the new version with no action.
5. Under AUTO, push a commit that adds a reference `${NEW_NAME}` to the file. Expected: after the next check it waits,
   Held NEW_VARIABLE, and the machine keeps the version before.
6. Under AUTO, push a commit that publishes a port on `0.0.0.0`. Expected: Held RULES_REFUSED; nothing is applied.
7. Force-push `main` to an older commit. Expected: Held HISTORY_REWRITTEN; nothing is applied.
8. Remove the GitHub account from Anima. Expected: `apply-source` gives a problem that the repository cannot be read;
   the machine keeps its version.
## HT-309 — Search Hugging Face from Hosting > Models

Status: Open. Requirement: H94, LIBM-004, R-746 (task L1-NEW-browse of compute-plan.md, Section 4.1.1).

Built: the Hub’s Hugging Face browse contract, `anima model search`, `featured` and `community`, and the read tools
`anima_model_search`, `anima_model_featured` and `anima_model_search_settings`. The synthetic WebKit gallery exercises
Hosting > Models > Hugging Face with recorded inputs. Nightly on a permitted test Hub remains open.

1. Open Hosting > Models > Hugging Face. Check that Results starts in the Approved publishers scope, with sort
   Downloads and a limit of 30. Verify the approved reads and the Hub read time.
2. Expand Featured by Anima. Compare its names and order with `anima model featured --json` and
   `anima_model_featured`. Choose a featured repository and verify that approval is reported from its result.
3. Search for `qwen` with Sort > Likes and Limit > 5. Compare the order and the publisher approval with the CLI and
   MCP tool using the same filters.
4. Read Community search policy in the display, `anima model community --json` and
   `anima_model_search_settings`. On a test Hub where it is enabled, choose the Community search scope and check
   the Unapproved publisher label on a matching result. Check that the global setting is still enabled. Use a test
   Hub where it is disabled to check that the Community scope disappears.
5. On a narrow window, open a result with Enter. Expected: focus reaches the selected repository; Back to results
   returns focus to its row.

On an authorized test Hub for the existing write paths, confirm that a signed-in operator can add an approved
result and see its variants and fit. An unapproved result requires its own confirmation before the Hub reads its
files. An API key attempting `anima model community on` receives `FORBIDDEN`. When the operator disables community
search, a selected Community scope returns to Approved publishers. Pull remains a separate machine action.

## HT-311 — Running now at the foot of the bar

Status: Open. Requirements: PRO-026 and PRO-052 (task W6 of projects-and-builds-plan.md).

Built on the branch `client/w6-running-list`: the section Running now of the navigation bar, directly above Live
sessions, has one row for each work item of the hub that waits or runs (`apps/client/src/lib/work/running/`). The
tests use a fake hub. Nobody has seen the section with a real hub, a real build or a narrow window.

1. In the desktop application of this build, signed in to a hub where no work waits or runs (`anima job list --state
   running` and `--state queued` print nothing), open Devices.
   Expected: the bar has no Running now; Live sessions is directly under the line of the bar.
2. Queue a build of a project: on its page, in the build panel, press Queue build (or use `anima project build queue`).
   Expected: within 10 seconds a row appears under the heading Running now. While no machine has it, the row has a
   clock icon, the name of the repository and "Waiting"; the pointer over it shows the placement line of the hub,
   the same text as the column of `anima job list`.
3. Wait until a machine takes the build.
   Expected: the row has the tool icon with a green dot, and says "Starting", then "Building", with the minutes since
   the machine took it once a minute has passed. Click the row: the page of that machine opens.
4. Open a session to a device (SSH, VNC or RDP).
   Expected: Live sessions shows the count 1, and its popup lists the session. The session is not repeated as a row
   of Running now.
5. Collapse the bar to icons.
   Expected: each row keeps its icon and its dot; the pointer over it shows the name, the state and the placement line.
6. Let the build end, or stop it with `anima job stop <id>`, and end the session.
   Expected: within 10 seconds Running now is gone, and Live sessions shows no count.

Result: Open.

## HT-313 — Add a repository of an untrusted organisation

Status: Open. Requirement: LIBM-003, LIBM-004, SEC-C-009, R-751 (task L1-NEW-open of compute-plan.md, Section 4.1.2).

Built: `confirmUntrusted` of `addLibraryModel` (`crates/hub/src/fleet/compute/library/`), `anima model add --untrusted`,
the confirm step of Hosting > Models > Hugging Face (`apps/client/src/lib/model-hub/RepositoryDetail.svelte`), the
community search on by default (migration 1053), and the machine setting `organisations` with no default list
(`crates/daemon-core/src/model_work/machine.rs`). The tests use recorded answers and a fake machine. They do not read a
real repository of Hugging Face, pull to a real machine or show the page in a real window.

1. On a hub with network and no change of the community search, open Hosting > Models > Hugging Face.
   Expected: Look at shows Approved and Community, and the switch Community search is on.
2. Choose Community, search `llama`, and select a result of an organisation that is not `unsloth` or `mlx-community`.
   Expected: the right side says the organisation is not trusted and shows Add to library.
3. Press Add to library. Expected: a warning that the organisation is not trusted, with Add anyway and Cancel. Press
   Cancel. Expected: nothing is added.
4. Press Add to library, then Add anyway. Expected: the variants of the model show. In Events, the audit entry of the
   add says that the organisation is not trusted and that a person confirmed it.
5. Run `anima model add <that repository> --name test-untrusted` with no `--untrusted`.
   Expected: the hub refuses it on `repository` and reads nothing.
6. Pull a variant of the model to a machine with no `organisations` in its `model-work.json`.
   Expected: the copy downloads and validates.
7. On that machine, write `{"organisations":["unsloth"]}` in `model-work.json`, restart the daemon, and pull a different
   variant of the same model. Expected: the copy fails with "The machine does not take files from this source."
Result: Open.

## HT-307 — Retry a disconnected runner on the same train

Status: Open. Requirement: R-252 (task B8s of projects-and-builds-plan.md).

The tests exercise the retry decision from synthetic job results and annotations.
This check observes a real GitHub rerun by the conductor.

1. After B8s lands, wait for GitHub to report a hosted runner disconnect on a train
   whose other required jobs can still pass. Record the run URL, train SHA,
   failed job and the failure time.
2. Read the conductor summary and the next attempt of the gates run.
   Expected: the train ref stays in place while the other jobs finish. The
   conductor retries the interrupted job on the same run and SHA, GitHub
   reruns its dependents, and the other completed jobs keep their results.
3. Check the aggregate gate and `dev`. Expected: a passing aggregate lets the
   conductor land the tested tree under the normal train rules. A failed
   retry follows the split rule without a third attempt. Record the time
   from the disconnect to the final outcome.

Result: Open.

## HT-386 — The device key in the TPM of a real Linux machine

Status: Open. Requirement: R-750, K10 Section 15.3 (task W7 of projects-and-builds-plan.md).

The daemon makes its key in the TPM 2.0 at `/dev/tpmrm0` when it can open it, else in the file `device-key`.
The tests use `swtpm`, a software TPM. They do not use a real TPM, the group `tss` or AnimaOS.

1. On a Linux machine of the one-line installation that has a TPM 2.0, make a new enrolment code on the
   device's page in Anima and enrol the daemon with it. Expected: the daemon folder holds `device-key.tpm`
   with mode `0600`, and no file `device-key`.
2. Run `anima daemon key show <device>`. Expected: one key, kind `hardware`, state `confirmed`, and a time
   of the last signed request that moves forward with each push.
3. Repeat steps 1 and 2 on AnimaOS. Expected: the same result.
4. On a Linux machine with no TPM, or where the user of the daemon cannot open `/dev/tpmrm0`, enrol again.
   Expected: the daemon folder holds `device-key` with mode `0600`, and the kind is `file`.

Result: Open.

## HT-384 — Give, rotate, lose and remove the key of a real daemon

Status: Open. Requirement: R-750, R-812, R-813, R-811, K10 Sections 15.4, 15.5, 15.7
and 15.8 (task W7 of projects-and-builds-plan.md).

The tests run the hub routes, the mutations and a daemon against a test hub. They do not run a real daemon against
a real hub for the days of a token, a daemon that enrolled before task W7 on a real device, a lost key on a real
disk or TPM, or a managed workspace that moves between two real devices.

1. On a device whose daemon enrolled before task W7, install the daemon of this build, in the first 7 days after
   the hub of this build started. Expected: after its first push, the daemon log says that the hub gave its
   identity and that the daemon now gives it a device key; after the next push it says that the hub confirmed
   the key. `anima daemon key show <device>` shows that key as `confirmed`.
2. Run `anima daemon key rotate <device>` and wait for the next push. Expected: the daemon renews its token,
   `anima daemon key show` shows a different key identifier, still `confirmed`, and the daemon goes on pushing.
3. Stop the daemon. In its folder (the folder that holds `device-key.json`), delete the file `device-key`, or
   `device-key.tpm` on a device with a TPM. Start the daemon. Expected: the daemon log says that the device key
   waits for you, with a key identifier; the device's page in Anima shows the same identifier as `waiting`; the
   device gets no work and no secret, and its managed workspaces get no command.
4. Run `anima daemon key confirm <device> <key identifier>`. Expected: the key is `confirmed`, and the device gets
   work again.
5. With a managed workspace on this device, move the workspace to a second device that has a `confirmed` key.
   Expected: the hand-off completes; the hub event log has no `SIGNATURE_REFUSED` for either device.
6. Run `anima daemon key remove <device>`. Expected: no key is shown; the device gets no work, no secret, no
   command for a managed workspace and no checkpoint. Its pushes go on.
7. Enrol the daemon again with a new code. Expected: a new key is `confirmed`.
## HT-383 — Queue a desktop build of a project on a real hub

Status: Open. Requirements: PRO-031, PRO-034, BLD-041 (task A2 of projects-and-builds-plan.md, R-809).

Built on the branch `projects/a2-builds`: `queueProjectBuild` asks GitHub whether the commit is on the default branch
of the repository, refuses a private repository, a second open build of one commit and target and a fifth open desktop
build, and lists the builds of a project in the section "Builds" of the project page, `anima project build list` and
the MCP tool `anima_project_build_list`. The tests use a fake GitHub and a fake hub; nobody has sent the compare request
to GitHub or seen the section with a real hub. No machine runs the steps of `desktop_release` yet, so the build stays
queued.

1. In the desktop application of this build, signed in with your login to a hub with the GitHub App connected, open
   the project of a public repository (for example `anima`), press New build, keep Desktop build, enter the full SHA
   of the last commit of the default branch, choose Linux x86-64, enter a version such as `0.9.0` and press Queue build.
   Expected: the form closes and the list of Builds has a row Queued, Desktop build, Linux x86-64, the first 12 digits
   of the commit and `0.9.0`.
2. Press Queue build again with the same commit and target.
   Expected: the message says that a desktop build of this commit and target is already queued or running; no second
   row comes.
3. Queue a desktop build of a commit of a branch that is not merged into the default branch.
   Expected: "The commit is not on the default branch of the repository."; no row comes.
4. Choose a private repository of a project.
   Expected: "A desktop build needs a public repository." under Repository, and Queue build stays off.
5. Select the Queued row.
   Expected: the row opens and says that the build has no log yet, or shows its log as plain text.
6. In a terminal, run `anima project build list <project>` with the project of step 1, then
   `anima job stop <id>` with the ID of the row.
   Expected: the list has the same build with its recipe, target, commit and version; after the stop, the page and
   `anima job list --project <project>` say Stopped.
7. With an API key in place of a login, run `anima project build queue <repository-id> <commit> --recipe
   desktop-release --target linux-x86_64 --version 0.9.0`.
   Expected: the hub refuses it; no build comes.
## HT-317 — Takes work on the device page

Status: Open. Requirements: USE-004, USE-008 and ROU-006 (task W5 of projects-and-builds-plan.md; R-756).

Built on the branch `client/w5-takes-work`: the K1 field `Device.work`, the card Work on the Overview tab of a device
page (`apps/client/src/routes/devices/[id]/overview/side/WorkCard.svelte`) and the line "Takes work" of
`anima device get`. The tests use a fake hub and a database with no real daemon. Nobody has seen the card with a real
daemon, a real hold after failed work or a narrow window.

1. On a Linux machine with the daemon of this build, enrolled to the hub, run `anima-daemon work on` and wait until
   the daemon has asked the hub for work once (`anima job device-work` names it, or wait one minute).
   Expected: on the device page of the machine, Overview tab, the card Work says that the daemon takes work from the
   hub, "On. The hub gives it work.", and both switches can be used. `anima device get <machine>` prints
   "Takes work  on".
2. At the machine, run `anima-daemon work off` and wait one minute.
   Expected: the card says "Off at the machine. Only the machine can turn it on:" with the command
   `anima-daemon work on`. The switch "Takes work" still shows the switch of the hub, and the hub gives the machine no
   job (`anima job list` shows no job on it).
3. Run `anima-daemon work on` again. On the card, turn "Takes work" off.
   Expected: the card says "Off in the hub. The hub gives it no work.", the switch stays off after a reload of the
   page, and `anima device get` prints "off in the hub". Turn it on again: the card says "On".
4. Turn "Only work that names it" on. Queue a build that names no machine, then one that names this machine.
   Expected: the first build goes to a different machine or waits; the second goes to this machine (ROU-006).
   `anima device get` ends the line with "; only work that names it".
5. Make a job fail on the machine (for example a build of a commit that does not exist).
   Expected: the card says "The hub holds it off after failed work until" a time about one hour later, in the time of
   the computer. The switch "Takes work" stays on. After that time the card says "On" again.
6. Open the device page of a device with no daemon, and of the hub itself.
   Expected: neither has the card Work.
7. Make the window 680 px wide, light and dark.
   Expected: the card matches frame 7 of `docs/mockup/device-overview-v2/index.html`.
## HT-318 — Linux distribution marks on the device list

Status: Open. Requirements: DEV-016, UI-014.

The daemon sends its Linux distribution ID to the hub. The Devices list uses it to choose the
mark. The automated checks cover parsing, storing, and rendering with simulated devices.

1. With the updated hub and client, start an updated daemon on Framework, Bazzite and Pop!_OS.
   After the first reports arrive, reopen Devices. Expected: each row shows its distribution mark,
   and its tooltip says Omarchy, Bazzite or Pop!_OS, respectively.
2. Find the Anima Node row in both light and dark appearances. Expected: its Anima OS mark uses
   the same secondary text colour as the neighbouring OS marks.
## HT-314 — RDP to the Anima OS shared console

Status: Open. Defect correction; no plan task.

Built: the gateway keeps an RDP session when a clipboard message arrives while the device
changes its screen size (`crates/anima-gateway/src/rdp/resizing.rs`). xrdp does this when it
joins the Anima OS shared console, so every sign-in ended with "The gateway reported an error".
The xrdp sign-in window of Anima OS now looks like a dialog of the console: a patch to xrdp draws
flat windows, fields and buttons, with anti-aliased IBM Plex Sans text, on the corridor of the lock
screen
(`os/packages/xrdp-sign-in/`, `os/modules/remote.nix`). The gateway test uses the loopback RDP test
device. A container with xrdp 0.10.7 and Xvnc showed both the failure and the correction, and
showed the patched sign-in window. The patch also applies to and builds with xrdp 0.10.6.1 of the
pinned nixpkgs. No test used an installed Anima OS image or the client.

1. Update an Anima OS device to a build with this change. In the client, set the RDP account of
   the device to `admin` with the password of the device. Open RDP. Expected: no xrdp window; the
   shared console appears, scaled to the view, and the session stays open.
2. Click and type in the console. Expected: the pointer and the keys reach it.
3. Change the RDP account to a wrong password and open RDP. Expected: the xrdp sign-in window is a
   flat dark card with a thin border, on a dim corridor drawing. The card shows the Anima.ing
   wordmark, "Sign in to the shared console", the fields Session, Username and Password with thin
   borders, a dark Cancel button and a light blue OK button. The text is IBM Plex Sans with smooth
   edges, and "Username" does not look like "Usemame". There is no title bar and no raised or
   sunken edge. Typed password characters show as dots.
4. Press Tab. Expected: a light blue border of two pixels moves to the next field or button. Type
   `admin` and the right password and press OK. Expected: the console appears.
## HT-315 — Administration terminal size, Wi-Fi retry and the reasons of failed steps on Anima OS

Status: Open. Related: HT-069 (hardware and enrollment).

Built on the branch `fix/console-terminal-wifi-enrol`:

- The administration terminal (`os/console/terminal.py`) gives its xterm the size of its window, and each new size.
  `os/console/test_terminal.py` proves this on a virtual X display at scale 1, not on a laptop panel with scaling.
- A Wi-Fi connection (`crates/anima-os-session/src/linux/network.rs`) first deletes the saved profiles of that network
  that are not in use, and deletes the profile of an attempt that fails. Before this change, a failed attempt left a
  profile with its password, and each retry used that profile. No test has a real access point.
- A step that fails shows the program and the last line of its error output (`command.rs`), for example
  `nmcli: Error: Connection activation failed: Secrets were required, but not provided.`, in place of
  "The operation failed. Check the connection and try again." The session writes the same line to the journal
  (`journalctl -t anima-os-session`).

Steps, on a laptop with Anima OS of this build:

1. Unlock the console and open the administration terminal.
   Expected: the terminal fills the whole window below its title bar. `tput cols; tput lines` gives more than 80 and 24.
2. On the Network page, connect to a secured Wi-Fi network with a wrong password.
   Expected: the dialog shows a reason that starts with `nmcli:`, not the general text.
3. Connect to the same network again with the correct password.
   Expected: the computer connects. Lock and unlock the console, and restart the computer: it connects again.
4. Sign in to Anima and choose Add this computer.
   Expected: the computer is added, or the dialog names the program that stopped and its reason. If it stops, run
   `journalctl -b -t anima-os-session -u anima-link -u anima-remote-access -u anima-daemon` in the administration
   terminal and record the lines, without tokens.

Result: Open.

## HT-320 — No "Not on the network" on a Mac while the network is up

Status: Open. Requirement: NET-004.

Built on the branch `fix/hub-keepalive-query-retry`. Before this change, the desktop application on macOS showed "Not
on the network" and "Hosted by Anima.ing" a few times each hour while the network was up. The hub closes a kept-alive
connection after 10 seconds without a request, and the section Running now asks the hub each 10 seconds. The network
stack of macOS sent a query on a connection that the hub closed at that moment, and did not send it again. Now:

- Each answer of the hub has `Keep-Alive: timeout=10` (`crates/hub/src/fleet/access/listen/serve.rs`), so macOS
  stops using a connection about 1 second before the hub closes it.
- The client sends a query once more when its connection is lost before an answer
  (`apps/client/src/lib/hub/request.ts`). It does not send a mutation again, and it does not send again after the
  10-second timeout.

The tests prove the header and the client rule with a fake network. A test program with the web view of macOS and a
20 ms delay showed the fault and its correction, but nobody has used the application of this branch on a real
network for a long time. Linux (WebKitGTK) was not tested.

Steps, on a Mac:

1. Start the desktop application of this build, signed in to the hosted hub. Open Devices, and keep the window in
   front and not covered for 10 minutes. Do not use the computer for other work.
   Expected: the bar never shows "Not on the network". The age of the data stays "just now" or a few seconds.
2. Turn off Wi-Fi (and remove the network cable) for 30 seconds, then turn it on again.
   Expected: within about 20 seconds, the bar shows "Not on the network", "Hosted by Anima.ing" and "Check this
   computer's network". Within about 30 seconds after the network comes back, the message is gone.

Result: Open.
## HT-321 — The Code inbox of the mockup code-bots, version 6, in the desktop app

Status: Open. Related: TH180 and TH181 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, ruling R-761.

Built on the branch `ui/code-v6`:

- The inbox (`apps/client/src/lib/code/inbox`): a heading "Needs you" with its count over the threads that need you;
  the dock at the foot with Working, Settled and Snoozed in that order; a tool row with Settings, Archived and the
  nearest limit.
- The row (`inbox/rows/Row.svelte`): the program mark first, in grey; the title, then the status icon and the age; the
  project and the branch on the second line.
- The limit (`apps/client/src/lib/code/limits`): the most used limit of the accounts that the devices report, from the
  hub's `agentUsage.accounts`. A click opens the limits of each account and a link to Agent usage.

The tests and a comparison in Chromium covered these with a fake hub and a fake runner. They did not cover the desktop
app (WebKit on macOS and on Linux), the real hub's answer, or real threads.

Steps, in the desktop app of this build, signed in to the hub, with a device that reports its Claude Code or Codex
account:

1. Open Code. Start a thread and let it ask for an approval.
   Expected: the thread is under "Needs you", and the count says 1 or more. Its row starts with the grey program mark;
   the end of its first line shows the approval icon and the age.
2. Hover the row, then move away.
   Expected: the mark takes its colour while hovered; the hover buttons show at the end of the first line and the title
   gets shorter only while they show.
3. Look at the foot of the list.
   Expected: Working, Settled and Snoozed, in that order, sit above a row with the gear, "Archived (n)" when you have
   archived threads, and a percentage on the right.
4. Click the percentage.
   Expected: a panel "Limits" opens above it, lined up with the list, with the limit windows of each account; the
   percentage is the highest of them. "Agent usage" opens that page. Escape closes the panel.
5. Click the gear.
   Expected: Settings opens.

Result: Open.

## HT-324 — The node chooser in the start question of Code (TH182)

Status: Open. Related: TH182 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, ruling R-761.

Built on the branch `ui/th182-node-chooser`: `apps/client/src/lib/code/node-choice/`, in the heading of a new thread.
The hub has no start of a thread on a named device, so a node of another computer opens the view Code on a node.
The tests did not cover a live hub, real states of devices, the name of this computer, or the look in the desktop app.

Steps, in the desktop app, signed in to a hub with one other device that is up and one that is down:

1. Open Code and start a new thread.
   Expected: the heading reads "What should we build in <project> on <system mark> <this computer>?".
2. Click the name of the node.
   Expected: a list "Node" opens: this computer first, marked "this computer", then the devices that are up, then the
   devices that are down. Each row shows its system mark and a dot "Up" or "Down".
3. Click a device that is down.
   Expected: the row is grey and does nothing; the list stays open.
4. Click this computer.
   Expected: the list closes; the thread starts here as before.
5. Open the list again and click a device that is up.
   Expected: the page shows Code on a node with that device chosen. The laptop button goes back to this computer.
6. Stop the hub or the network and open the list.
   Expected: only this computer is in the list, with a note that the other nodes are not listed.
7. Press Escape in the open list.
   Expected: it closes and the focus goes back to the name of the node.

Result: Open.

## HT-325 — The threads of the other nodes in the Code inbox, and the grouping by node (TH183)

Status: Open. Related: TH183 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, ruling R-762.

Built on the branch `ui/th183-other-nodes`: `apps/client/src/lib/code/inbox/nodes/` and its wiring in the inbox and
the page Code. The tests did not cover a real hub with two nodes, the match of this computer to its device, or the
look in the desktop app.

Steps, in the desktop app, signed in to a hub with two nodes that each have a Code thread:

1. Open Code and wait one minute.
   Expected: the inbox shows the threads of this computer and of the other node together; line two of a row starts with
   the name of its node.
2. Click a thread of the other node.
   Expected: its transcript opens with the note "Read only…"; nothing in it can be answered.
3. Hover that row, then right-click it, then press F2.
   Expected: Settle and Snooze are off and their tooltip gives the reason; the menu has only "Copy thread ID" and the
   reason; F2 shows the reason and does not rename.
4. Click "Group by node" in the head of the list.
   Expected: this computer first, then the other nodes by name; each head shows the system mark, a dot of state and a
   count. Settled and Snoozed stay at the foot.
5. Stop the other node and wait 30 seconds.
   Expected: its section stays, with "Down" in place of the count.
6. Click the button again, then quit and open the app.
   Expected: the list is mixed again, and the choice is kept after the restart.
7. Open a thread of this computer.
   Expected: the read-only view closes; each thread of this computer shows once.

Result: Open.

## HT-326 — The right panel of Code with the tabs Changes, Files, Terminal and Browser (TH184)

Status: Open. Related: TH184 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, ruling R-762.

Built on the branch `ui/th184-panel`: `apps/client/src/lib/code/chat/workspace/WorkspacePanel.svelte` and
`CodeWorkspace.svelte`. The tests ran in jsdom; they did not cover the real layout, a drag of the edge with the pointer,
the terminal in a real window, or a real preview server.

Steps, in the desktop app, with a thread that has a worktree:

1. Click "Toggle changes" in the header.
   Expected: a panel opens on the right with the tabs Changes, Files, Terminal and Browser in plain text; Changes is
   selected.
2. Click Files, type in its search, click Changes, then click Files again.
   Expected: the search text and the open file are still there.
3. Click Terminal, open a terminal, run `echo hi`, click Files, then click Terminal.
   Expected: the output is still there, the terminal fills the panel, and typing works at once.
4. Press Ctrl+D (Cmd+D on a Mac), Ctrl+J and Ctrl+Shift+J in turn, then the same key again.
   Expected: Changes, Terminal and Browser show in turn; the same key again closes the panel and the focus goes back
   to the control that opened it.
5. Drag the left edge of the panel, or focus it and press the arrows.
   Expected: the panel gets wider or narrower; the chat stays at about 360 px or more.
6. Open a Side Chat from a turn.
   Expected: the Side Chat takes the place of the tabs; closing it shows the tabs again.
7. Make the window narrower than 768 px.
   Expected: the panel goes under the chat with no edge to drag.

Result: Open.

## HT-327 — The open question of a thread on the phone, in `anima` and in MCP (TH185)

Status: Open. Related: TH185 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, ruling R-762,
OD-THR138.

Built on the branch `ui/th185-question`: `AgentThreadSummary.question` in the hub, the column QUESTION of
`anima agents threads`, the field `question` of the MCP tool `anima_agents_threads`, and the question with a button
for each choice in `apps/client/src/lib/code/mobile`. The tests did not cover a real runner that asks, a real upload of
the daemon, a real phone, or the answer that reaches the runner.

Steps, with a computer that runs the daemon with the transcripts of agent threads shared, and the phone app:

1. On the computer, give Claude Code a prompt that makes it ask one question with two to four choices.
   Expected: the thread waits for an answer.
2. Open Code on the phone.
   Expected: the thread is under "Needs you", with the text of the question and one button for each choice.
3. Tap one choice.
   Expected: a receipt shows; Claude Code receives that choice and continues; after a refresh the row has no question.
4. Make it ask again, answer on the computer, then tap a choice on the phone.
   Expected: the phone sends nothing and says that the request is no longer offered.
5. Make it ask again and run `anima agents threads --device <device>`.
   Expected: the column QUESTION shows "text (choice | choice)".
6. Call the MCP tool `anima_agents_threads` for that device.
   Expected: the thread has a `question` with text and choices and no request; no MCP tool answers it.
7. Turn the sharing of transcripts off and make it ask again.
   Expected: the row is under "Needs you" with no question text and no buttons.

Result: Open.

## HT-340 — The GitHub events that start a bot of Code, read through the App of the hub (TH191)

Status: Open. Related: TH191 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, THR-267 to THR-269,
OD-THR129, OD-THR130.

Built on the branch `bots/th191-events`: the reader `bots::events` of the hub reads each repository of a bot that
listens to an event, each 60 seconds, through the GitHub App of the source account of the project. It records each
mention of `@anima-<name>`, each label `anima-<name>` and each failed workflow run of a branch of the repository as a
trigger of the bot. The tests used a stand-in for the API of GitHub. Nobody has run the reader against a real
installation of the App, real comments, real labels or a real failed run, or checked its use of the rate limit. No
run starts yet (TH193): an event of an account on the list waits.

Steps, with a hub whose project has a repository of a source account with the GitHub App, and `anima` signed in with
a login token:

1. Run `gh api user --jq .id` to get the numeric ID of your GitHub account. Make a bot of the project that listens to
   MENTION, LABEL and FAILED_WORKFLOW_RUN. In the Anima app, open the bot in Code and add your ID to "Who may ask"
   (R-771: the command line cannot; until the screen of TH196 exists, this step waits for it).
   Expected: `anima code bot show <bot>` lists your ID under "Who may ask". `anima code bot askers <bot> <your ID>`
   exits with an error that says only the person in the Anima app or a browser can do it.
2. In the repository, write a comment `@anima-<name> please look` on an issue. Wait two minutes and run
   `anima code bot triggers <bot>`.
   Expected: one trigger MENTION for `issue#<number>` with your ID and login, outcome WAITING, reason
   TERMS_NOT_CONFIRMED (or HUB_SIGN_IN_MISSING after the terms are confirmed). No text of the comment shows.
3. Wait two more minutes and run the command again.
   Expected: still one trigger for that comment.
4. Add the label `anima-<name>` to a pull request. Push a commit that fails a workflow to a branch of the repository.
   Wait two minutes.
   Expected: a trigger LABEL for `pull#<number>` and a trigger FAILED_WORKFLOW_RUN for `run#<id>`, with no author.
5. From a second GitHub account that is not on the list, write `@anima-<name>` in a comment. Wait two minutes.
   Expected: a trigger MENTION with outcome REFUSED and reason NOT_ON_LIST, with the ID of the second account.
6. Run `anima code bot pause <bot>`, write one more mention from your account, and wait two minutes.
   Expected: a trigger with outcome SKIPPED and reason PAUSED; `anima code bot show <bot>` counts one skipped event.
7. Read the log of the hub for the time of the steps.
   Expected: no line holds the text of a comment, a login or an email address.
## HT-339 — The schedule of a bot of Code against a real node and a real clock (TH190)

Status: Open. Related: TH190 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, THR-264 to THR-266,
OD-THR133.

Built on the branch `bots/th190-schedule`: the schedule `bots::schedule` of the hub reads each bot each 30 seconds and
writes one trigger SCHEDULE for the last time of its schedule that came. The tests used a fixed clock and stand-in
facts of the node. Nobody has run the schedule on a hub that runs for days, across a real change of daylight saving
time, or with a real node whose daemon reports its switches. No run starts yet (TH193): a ready bot waits with
RUNNER_NOT_READY.

Steps, with a hub, `anima` signed in with a login token, and a node with the daemon whose switch "Threads may start
here" is on with the folder of a repository of a project in its list:

1. Make a bot on that node and folder with a schedule of each hour (`everyHours` 1) in your time zone, and confirm its
   terms. Run `anima code bot show <bot>`.
   Expected: the next time is the next full hour of your clock, and five times show, one hour apart.
2. Wait until five minutes after the next full hour, and run `anima code bot triggers <bot>`.
   Expected: one trigger SCHEDULE for that hour, outcome WAITING, reason RUNNER_NOT_READY.
3. Wait one more hour and run the command again.
   Expected: a second trigger for the next hour, outcome REFUSED, reason PENDING_FULL.
4. On the node, run `anima-daemon threads here off`. Wait for the next full hour and five minutes.
   Expected: no new WAITING trigger; the new trigger is REFUSED with THREADS_OFF (or PENDING_FULL while the first
   time still waits).
5. Stop the daemon of the node for more than 24 hours, then start it, and read the triggers.
   Expected: the first trigger is REFUSED with WAITED_TOO_LONG; each hour wrote at most one trigger.
6. Run `anima code bot pause <bot>`, wait for the next full hour and five minutes, and run `anima code bot show <bot>`.
   Expected: a trigger SKIPPED with reason PAUSED, one skipped trigger counted, and no next time.
7. Read the log of the hub for the time of the steps.
   Expected: no line holds the instructions of the bot.
## HT-343 — The copy of a sign-in on the hub, its removal and the install of a program (TH204)

Status: Open. Related: TH204 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, THR-264, THR-290,
R-766.

Built on the branch `bots/th204-hub-runner`: the table `bots.hub_sign_ins` (migration 1102), the sealed store of the
copies in `crates/hub/src/fleet/bots/sign_ins.rs`, the runner files in `crates/hub/src/fleet/bots/runner/`, the K1 roots
`hubAgentSignIns` and `removeHubAgentSignIn`, the commands `anima code bot sign-ins` and `anima code bot remove-sign-in`,
and the backup exclusion in `deploy/backup/backup.sh` and `crates/anima-database/src/backup.rs`. The tests used a
throwaway key, a marker in place of a sign-in, and a local server in place of a vendor recipe. They did not cover a real
sign-in of Claude Code or Codex, a real program that reads the file that the runner writes, a real install recipe, or the
size of a real small hosted hub.

The copy from a node is not built: it waits for the change of K8 and K10 and its ruling. Until then, only steps 4 to 7
can be done.

Steps, on the hosted hub, with a computer that runs the daemon and is signed in to Codex:

1. In Code, copy the sign-in of Codex from that computer to the hub.
   Expected: Code in the Anima app shows `codex`, the ID of the computer and the time; nothing shows a token.
   `anima code bot sign-ins` exits with an error that says only the person in the Anima app or a browser can read
   them (R-771).
2. Make a bot of Codex on the hub and confirm its terms.
   Expected: the bot is Active. If the hub is small, the confirmation asks you to accept the load first.
3. Run the bot once.
   Expected: Codex starts on the hub as the hub user, signed in, with no sign-in prompt.
4. In Code in the Anima app, remove the sign-in of Codex on the hub and confirm.
   Expected: the copy is gone. `anima code bot list` shows the bot of Codex on the hub as BROKEN (HUB_SIGN_IN_MISSING).
5. Remove it again.
   Expected: the app says that the hub held none.
6. Run `anima code bot remove-sign-in codex`, then call `removeHubAgentSignIn` with an API key, and through an MCP client
   that declares an AI agent.
   Expected: the command exits with the error of R-771 and sends nothing; FORBIDDEN for the key and the agent;
   no MCP tool for either root is listed.
7. Run the daily backup and then the restore drill (`deploy/backup/README.md`).
   Expected: the drill passes; `pg_restore --list` of the dump names `TABLE bots hub_sign_ins` and no
   `TABLE DATA bots hub_sign_ins`.

Result: Open.

## HT-347 — The runner as user 10003 in its container: the users, the capabilities and the clean-up (TH216)

Status: Open. Related: TH214, TH215 and TH216 of [agent-threads.md](proposals/agent-threads.md) Section 6.15.3,
[contracts/hub-runner.md](../contracts/hub-runner.md) (K12) Sections 2.2, 3, 6 and 7, R-772.

Built on the branch `runner/th215-th216`: the crate `crates/anima-runner` (the supervisor, its helpers `prepare`, `clean`,
`stage`, `credential` and `health`, and the install of K12 Section 6), and the hub end of the channel in
`crates/hub/src/fleet/bots/runner/channel/`. The tests ran the supervisor as the user of the test, with no change of user,
an empty fake `/proc`, folders in a temporary folder and a drive that does not start a vendor program. They did not cover:
the change to 10003 with `SETUID`, `SETGID` and `KILL` under Docker with `no-new-privileges`, a run as a different user, the
folders `/runs` and `work/` with mode 1733, a real `/proc`, a real install recipe (the catalogue is empty until BI2a and BI2b
land), and the image and the compose service, which are TH214.

The container is not built: it waits for TH214. Do these steps when TH214 is merged.

Steps, on a test hub with the service `runner`:

1. Start the stack and run `anima code runner`.
   Expected: "State: READY" and "The runner takes runs.", or "WAITING_EGRESS" until the firewall step is done (HT-348).
2. In the container of the runner, run `grep -E 'Uid|Cap(Inh|Prm|Eff|Amb)' /proc/1/status`.
   Expected: the user is 10003; the permitted and effective sets hold only `SETUID`, `SETGID` and `KILL` (`0xe0`); the
   inheritable and ambient sets are 0. `cat /proc/1/environ` as a different user is refused.
3. Run `ls -ld /runs /var/lib/anima-runner/work` in the container.
   Expected: each folder is `drwx-wx-wt`, owned by 10003.
4. Start a run on the hub with a test bot. While it runs, run `ps -o user,pid,comm -e` in the container and read
   `/proc/<pid>/status` of the program.
   Expected: the program runs as a user from 10100 up; its capability sets are all 0; `NoNewPrivs` is 1.
5. As that run user (`docker exec -u <uid> ...`), try to read the token file, `/proc/1/mem`, and the home of a different slot.
   Expected: each read is refused.
6. Wait for the run to end, then run `ps -e -o user` and `find / -xdev -uid <uid> 2>/dev/null` in the container.
   Expected: no process and no file of the run user is left. The end of the run shows the clean-up "deleted".
7. Stop the container with `docker stop` while a run is active.
   Expected: the run ends with the cause `update`; `anima code runner` shows DOWN, then READY after a start.

Result: Open.

## HT-348 — The egress probe of the runner in a real network (TH216)

Status: Open. Related: TH214 and TH216 of [agent-threads.md](proposals/agent-threads.md), K12 Section 2.4.

Built on the branch `runner/th215-th216`: `crates/anima-runner/src/egress.rs` probes the gateway of the container on port 443,
the metadata address and two private addresses, each with a wait of 3 seconds. A refused or a reset connection counts as an
answer. The tests judged fixed answers; they did not open a connection in a real network with and without the firewall rule
of TH214.

Steps, on a test hub with the service `runner`:

1. Start the stack without the firewall step of TH214, and run `anima code runner`.
   Expected: the egress is OPEN; a start of a run on the hub is refused with `egress_open`.
2. Do the firewall step, wait one minute (the survey runs each 60 seconds), and run `anima code runner` again.
   Expected: the egress is RESTRICTED and the state is READY.
3. From the container of the runner, as a run user, try `curl -m 5 https://github.com` and `curl -m 5 http://169.254.169.254`.
   Expected: the first answers; the second times out.

Result: Open.

## HT-349 — The install of an agent program in the runner container (TH217)

Status: Open. Related: TH217 of [agent-threads.md](proposals/agent-threads.md) Section 6.15.3,
[contracts/hub-runner.md](../contracts/hub-runner.md) (K12) Section 6, BOT-062, BOT-063, R-772.

Built on the branch `runner/th217-th218`: the install in `crates/anima-runner/src/install.rs` (moved from the hub), one
install at a time from a bounded queue, the end of the process group and then of each process of the install user through
`/proc` at each end of an install, and a client that follows no redirect and refuses a 3xx before the body. The hub holds no
install code. The tests ran the install as the user of the test against a local server, with a fake `/proc`; they did not
cover the change to user 10004, a real `/proc` of the container, a real vendor recipe (the catalogue is empty until BI2a and
BI2b land), or a real redirect of a vendor address.

Steps, on a test hub with the service `runner` and a recipe in the catalogue:

1. Ask the hub to install the program of the recipe, then run `anima code runner`.
   Expected: the program and its version are listed as installed; the log of the runner has one line
   `runner.install.script` with the source address and the SHA-256, and no other content of the script. The audit
   log of the hub holds `agent.install` with the program, the version, the outcome, the same source and the same
   SHA-256.
2. In the container of the runner, run `ls -ln /var/lib/anima-runner/programs`.
   Expected: the folder of the version is owned by 10004.
3. Change the recipe in a test build so that its script starts `setsid sleep 600 &` and then exits, and install again.
   Expected: after the install, `ps -e -o user,pid,comm` in the container shows no process of user 10004.
4. Point the source of a test recipe at a web server that answers `302` to a second address, and install.
   Expected: the install fails with the cause `download`; the log of the second server shows no request.

Result: Open.

## HT-350 — A copied sign-in on the hub over one day (TH218)

Status: Open. Related: TH218 of [agent-threads.md](proposals/agent-threads.md) Section 6.15.3,
[contracts/hub-runner.md](../contracts/hub-runner.md) (K12) Section 8, OD-THR156, OD-THR157, R-772.

Built on the branch `runner/th217-th218`: the revision `copy` of `bots.hub_sign_ins` (migration 1103), the opened copy for
the frame `start` (`runner::start_sign_in`), the read of the login file of a run each 5 minutes and at its end through the
helper `read-sign-in`, the frame `refresh` and the task of the hub that seals it again with the first-wins rule and the
audit entry `agent.sign_in.refresh`, the new revision in `refreshAck` that the next refresh of the run names, a revision
from a sequence that never repeats, the last refresh of a run that passes within the 4 minutes, the frame `forgetSignIn` after a removal, a deletion of the node and a revoke of its
daemon token (cause `device_revoked`). The tests used a marker in place of a sign-in, a drive that writes the login file,
and a hub played by the test. They did not cover a real program that refreshes its tokens, a vendor that replaces the
refresh token, two runs of one program at one time, or a day of use. A run on the hub needs TH193; until then only steps 5
and 6 can be done.

Steps, on a test hub with the service `runner`, with a computer that runs the daemon and is signed in:

1. Copy the sign-in of the program from that computer to the hub (TH205), and start a bot run on the hub that lasts at
   least 15 minutes.
   Expected: the run starts signed in. `SELECT copy FROM bots.hub_sign_ins` gives the revision of the copy.
2. Leave the run for a day of normal use, with runs started each few hours, and one run that lasts more than an hour.
   Expected: each run starts signed in. When the program refreshed its tokens, the audit log holds
   `agent.sign_in.refresh` with the program, the node and the new revision, and no token; a long run that refreshes
   twice writes two entries with increasing revisions, and the next run starts signed in. No log line of the hub or the
   runner holds a token.
3. Start two runs of the same program at one time and let both refresh.
   Expected: one `agent.sign_in.refresh` entry for that revision; the next run starts signed in.
4. While a run lives, remove the sign-in in Code in the Anima app.
   Expected: the run ends at once with the cause `sign_in_removed`; the bot is BROKEN (HUB_SIGN_IN_MISSING).
5. Copy the sign-in again, then sign out of the program on the computer.
   Expected: the copy is gone (TH205), with the cause `signed_out`.
6. Copy the sign-in again, then revoke the daemon token of the computer in the Anima app.
   Expected: the copy is gone; the audit log holds `agent.sign_in.remove` with the cause `device_revoked`.
7. After each end of a run, run `find /runs -type f` in the container of the runner.
   Expected: nothing; no login file is left.

Result: Open.

## HT-355 — Copy a real sign-in from a Linux node to the hub (TH205 to TH207)

Status: Open. Related: TH205, TH206 and TH207 of [agent-threads.md](proposals/agent-threads.md) Section 6.15.2,
[contracts/daemon-push.md](../contracts/daemon-push.md) (K8) Section 14, OD-THR145, R-770, R-771.

Built on the branch `bots/th205-sign-in-copy`. The hub: the book of open requests, the routes
`POST /daemon/v1/sign-ins/requests` and `POST /daemon/v1/sign-ins/copy`, `copyAgentSignInToHub`, `agentSignInSources`,
and `Batch.signIns`, which deletes a copy on `signed_out`. The daemon: the switch file `sign-in-copy.json` and
`anima-daemon sign-ins allow|deny <program>`, the report of the sign-in state from the exit code of
`claude auth status` and `codex login status` (10 seconds at most, each five minutes), the long request, and the read of
`~/.claude/.credentials.json` or `~/.codex/auth.json` with the checks of Section 14.4 on the open descriptor. The command:
`anima code bot copy-sign-in` and `anima code bot sign-in-sources`. The tests used a marker in place of a sign-in, files
made by the test, and a hub or a daemon played by the test. They did not cover a real vendor program, the meaning of
the exit codes of its status command, a real home folder, a sign-out by the program, or a day of use.

Steps, on a test hub, with a Linux computer whose daemon runs as the person and is signed in to the program:

1. On the hub, run `anima code bot sign-in-sources --program codex`.
   Expected: the computer shows with SIGN-IN `SIGNED_IN` and COPY `OFF`, and the next step names
   `anima-daemon sign-ins allow codex`.
2. Sign out of the program on that computer (`codex logout` or `claude auth logout`), wait five minutes, and run step 1
   again. Expected: SIGN-IN `SIGNED_OUT`. Sign in again; within five minutes it is `SIGNED_IN`. If the state is
   `UNKNOWN` while the program is signed in or out, the exit codes of the status command are not the ones that the
   daemon reads (0 signed in, 1 signed out): write down the code that the command gave (`echo $?`).
3. Run `anima code bot copy-sign-in --program codex --from <computer>` before the switch is on.
   Expected: the hub answers within 20 seconds that the computer is down or does not permit a copy, with the command.
4. At the computer, run `anima-daemon sign-ins allow codex`, then step 3 again and confirm.
   Expected: it prints the program, the computer and the time, and no value. `anima code bot sign-in-sources` shows COPY
   `PERMITTED`. The audit log holds `agent.sign_in.copy` with no value. `journalctl --user -u anima-daemon` and the logs of
   the hub hold no part of the login file.
5. Run step 4 again with `chmod 644` on the login file, then with the file replaced by a symbolic link to a copy of it.
   Expected: each time the hub says that the file has an owner, a mode or a link that Anima does not accept; nothing is
   copied. Restore the file with mode 0600.
6. Sign out of the program on the computer and wait five minutes.
   Expected: the copy on the hub is gone, and each bot on the hub with that program shows Broken (HUB_SIGN_IN_MISSING).
7. On a Mac with the daemon, run step 1 with `--program claude-code`.
   Expected: COPY `UNSUPPORTED`; the app shows the node in grey with the sentence about the Keychain.
8. Copy the sign-in again, use the program on the computer and on the hub (with TH193) for one day.
   Expected: the computer stays signed in. If a refresh on the hub signs the computer out, or the reverse, write it
   down: Section 6.15.2 names this risk, and TH198 reads the result.

Result: Open.

## HT-354 — The chooser of the node of a copied sign-in in the app (TH207)

Status: Open. Related: TH207 of [agent-threads.md](proposals/agent-threads.md), the mockup
[code-bots](mockup/code-bots/index.html), PLN-019.

Built on the branch `bots/th205-sign-in-copy`: the place "the hub" of a bot with no copy of the sign-in of its program
lists the nodes that report the program, each with "Copy"; a node that cannot give a copy is grey with the sentence of
the contract. The component tests ran in jsdom. The comparison with the mockup was made by reading the layout code, not
by a rendered window, so the look of the list at 1440 x 900, at 720 px and on a phone is not checked.

Steps, with a bot whose place is the hub and a hub with no copy of its program:

1. Open the bot in Code in the Anima app at 1440 x 900, dark and light.
   Expected: under "The hub has no copy of the ... sign-in", one row for each node, the nodes that can give a copy first;
   a node that is off or unsupported is grey, with its sentence under its name and its "Copy" button inactive.
2. Select "Copy" of a permitted node.
   Expected: a question names the node and the program; "Copy" in it copies, and the place then shows "The hub has a copy".
3. Repeat step 1 at a width of 720 px and on a phone.
   Expected: the rows wrap without overlap, and each button can be reached.

Result: Open.

## HT-323 — The nightly and the stable app each keep their own device link

Status: Open. Plan: B8w of projects-and-builds-plan.md. Ruling: R-764.

Built on the branch `fix/link-per-channel`. Before this change, the nightly and the stable app used one folder, one
copy of `anima-link` and one unit (`ing.anima.link`): each start of the other app put in its own program and
restarted the link, so the open app showed "Not on the network" for a moment. Now the nightly keeps the folder
`~/Library/Application Support/ing.anima.nightly` (Linux: `~/.local/share/anima-nightly`) and the unit
`ing.anima.link.nightly` (Linux: `anima-link-nightly.service`). Its link makes the daemon socket `link-nightly.sock`.
The stable app keeps the names of before, so a stable app without B8w can be used for this check. The daemon stays one
daemon for both apps. At each start the nightly enrols it through its own link when it goes through the link of the
stable app; a stable app that holds B8w leaves it alone while the link of the nightly serves its socket.

The tests prove the names with a stand-in for `anima-link` and the plans of the unit, and which app enrols the daemon
for each state of the two links with a stand-in for the sockets and the hub. Nobody has run two real links, joined the
hosted hub from the nightly, or seen the daemon move from one link to the other, on a real computer. A stable app
without B8w makes a code for the daemon only when its own device does not report yet, so it does not take the daemon
back from the nightly; the steps use such an app. A computer that had only the nightly keeps the unit
`ing.anima.link` of before, which runs the link of the stable folder; these steps do not cover it.

Steps, on a Mac:

1. Open the stable app, signed in to the hosted hub. Then install and open the nightly that holds B8w.
   Expected: the nightly asks you to sign in. After the sign-in, it opens the hosted hub, and Devices has one more
   device for this computer. `launchctl list | grep ing.anima.link` shows `ing.anima.link` and
   `ing.anima.link.nightly`.
2. Run `launchctl print gui/$(id -u)/ing.anima.link | grep pid` and the same for `ing.anima.link.nightly`, and
   write down the two numbers. Quit the nightly and open the stable app. Quit the stable app and open the nightly.
   Expected: each app opens on the network, with no "Not on the network". The two numbers are the same as before.
3. In the nightly, open the new device of this computer on Devices. Run
   `grep hub "$HOME/Library/Application Support/anima-daemon/daemon.json"`.
   Expected: no window of the app asked you to install or enrol the daemon (macOS can ask whether the daemon may read
   its key in the Keychain: allow it). The metrics of the new device change each minute. The line names
   `link-nightly.sock`.
4. Quit the nightly. Quit and open the stable app. Run the `grep` of step 3 again.
   Expected: the line still names `link-nightly.sock`. In the stable app, the device of this computer of before shows no
   new metrics.

Result: Open.

## HT-341 — The session references of two computers, and a read of one through the hub (TH200)

Status: Open. Related: TH200 of [agent-threads.md](proposals/agent-threads.md) Section 6.16, THR-286 to THR-288,
K8 Section 13. It waits for TH202 (the daemon side): until TH202 is built, no daemon sends references or answers a read.

Built on the branch `sessions/th200-index`: the hub stores the references that a node pushes in `sessionReferences`
(migration 1084), the K1 queries `agentSessionReferences` and `agentSessionContent`, the K8 routes
`/daemon/v1/sessions/reads` and `/daemon/v1/sessions/content`, and the command `anima code sessions list` (TH201 moved it from `anima agents hub-sessions`). The tests
used a throwaway PostgreSQL and requests in one process. They did not cover two real computers, a real network, a hub
that restarts while a read waits, or the time that a real node takes to answer.

Steps, with a hub, two computers that run the daemon with TH202, and Claude Code or Codex sessions on each:

1. Run `anima code sessions list`.
   Expected: the sessions of both computers, the last active first, with a title and a time; no prompt or reply text.
2. Run `anima code sessions list --node <first computer>`.
   Expected: only the sessions of that computer.
3. On the first computer, start a new session, wait one minute, and run step 1 again.
   Expected: the new session is in the list; a session that you deleted on that computer is not.
4. Signed in to the hub as a person, run `anima code sessions show <id>` for one reference of the first computer.
   Expected: state `READ` and the entries of that session, in order.
5. Stop the daemon of the first computer, wait one minute, and ask again.
   Expected: state `NODE_DOWN` within 15 seconds, no entries, and no error.
6. Run `anima code sessions show <id>` with an API key of scope READ.
   Expected: the command refuses at once and names a person login; `agentSessionReferences` with the same key gives the list.
7. Read the log of the hub (`docker compose logs hub`) and search for a word of the session from step 4.
   Expected: the word is not in the log.

Result: Open.

## HT-342 — The daemon of a real computer reports its sessions and answers a read (TH202)

Status: Open. Related: TH202 of [agent-threads.md](proposals/agent-threads.md) Section 6.16, THR-286 to THR-288,
K8 Section 13, OD-THR19. The hub side is HT-341.

Built on the branch `sessions/th202-daemon`: `anima-daemon run` reads the session files of Claude Code and Codex of its
user each 30 seconds (`crates/daemon/src/runtime/node_sessions/`, the reader of stage 1a moved to
`crates/agent-threads/src/sessions/files.rs`) and sends the references in `sessionReferences`. While the switch
`shareTranscripts` of `thread-sync.json` is on, it holds `POST /daemon/v1/sessions/reads` and answers each read from
disk. While the switch is off, it still holds that request and answers each read `not_shared` with no entries, before it
opens a session file (R-769). The tests used session files in temporary folders and a fake hub in the same process. They did not cover the
session files that real programs write today, a home with thousands of sessions, a real network, the link socket, a
daemon that runs for hours, or the time of a read of a large session.

Steps, with a hub with TH200, a computer that runs the daemon with TH202, and sessions of Claude Code and Codex on it,
also one that you started in a terminal and not in Anima:

1. Leave `shareTranscripts` off. Wait one minute and run `anima agents hub-sessions --device <this computer>`.
   Expected: the sessions of both programs, also the one from the terminal; each with a title and its times, and the
   repository name when the folder has one; no prompt text past the first line, no reply, no path.
2. Ask `agentSessionContent` for one of these sessions, and run `anima code sessions show <reference ID>`.
   Expected: state `NOT_SHARED`, no entries, and the command says "Not shared on <this computer>", not "which is
   down": the content stays on the computer while the switch is off. Stop the daemon and ask again: `NODE_DOWN`.
3. Turn `shareTranscripts` on (`{"shareTranscripts": true}` in `thread-sync.json` of the daemon), wait one minute,
   and ask again.
   Expected: state `READ` and the newest entries of the session, at most 64, in order.
4. Add the folder of one session to `excludedFolders` of `agent-usage.json`, wait one minute, and run step 1 again.
   Expected: that session is not in the list, and a read of it gives `GONE`.
5. Set `"off": true` in `agent-usage.json` and wait one minute.
   Expected: the list of this computer on the hub is empty.
6. Search the log of the daemon (`journalctl --user -u anima-daemon`, or the log file on a Mac) for a word of the
   session of step 3.
   Expected: the word is not in the log.
## HT-344 — The daemon continues a real session of Claude Code and of Codex (TH209)

Status: Open. Related: TH209 of [agent-threads.md](proposals/agent-threads.md) Section 6.16.1, K10 Section 6.5
(`session`, `unattended`, `session_unknown`), R-770, OD-THR150. The hub side is TH208 and the commands
are TH211.

Built on the branch `sessions/th209-daemon-resume`. The daemon accepts the members `session` and `unattended` of an
`agent_thread` item (`crates/daemon/src/remote_code/wire.rs`). It checks them at the claim and again before the start
(`crates/daemon/src/remote_code/policy.rs`, `crates/daemon/src/runtime/node_sessions/reads.rs`). The session must be in
the list of this computer for its program and in the folder of the start. An unattended start needs the switch
"takes work". The runner starts Claude Code with `--resume <session>` and sends `thread/resume` to Codex. The tests used
made programs, session files in temporary folders and a fake hub. They did not cover the real programs that resume a
session that a person started in a terminal, whether Codex honours the profile of THR-041 on `thread/resume`
(SF-444: until it is measured, the daemon refuses a Codex resume in Ask or Accept edits in a folder
that holds the folder of the daemon), or a real hub.

Steps, with a hub with TH208, a computer whose daemon has TH209, "Threads may start here" on with the folder `F` in
its list and a project for `F`, and `shareTranscripts` on:

1. In a terminal in `F`, start `claude` (not through Anima). Write "Remember the word KIWI." and end the session.
   Wait one minute, then run `anima code sessions list --node <this computer>`.
   Expected: the session is in the list.
2. Run `anima code sessions import <reference>`, then, with your login, `anima code sessions start --on <this computer>
   --program claude_code --project <repository of F> --continue <reference> --prompt "Which word did I ask you to
   remember?"`.
   Expected: the start is `started`. The thread answers KIWI. In `~/.claude/projects/`, the file of that session grows
   and no new session file is made for this start.
3. Repeat steps 1 and 2 with `codex` in a terminal in `F`, `--program codex` and the word PLUM.
   Expected: the thread answers PLUM. The rollout of that Codex thread grows, and no new rollout is made.
4. In the thread of step 2, write "Run `env` and show me each name that starts with ANIMA_".
   Expected: no such name.
5. Delete the session file of step 1. Wait one minute, then run step 2 again with a new prompt.
   Expected: the start is `refused`. `threads/runner.log` in the folder of the daemon has a line of the source `hub`
   with "hub start refused: session unknown here". No program started.
6. Run `anima-daemon work off`. Start a new session on this computer with an API key, through the MCP tool
   `anima_code_session_start`.
   Expected: the hub refuses at admission, or the start is `refused` and `threads/runner.log` has "hub start refused:
   this machine takes no work". Run `anima-daemon work on` after the check.
7. Search the log of the daemon (`journalctl --user -u anima-daemon`, or the log file on a Mac) and
   `threads/runner.log` for KIWI, PLUM and the identifiers of the two sessions.
   Expected: none of them is there.
8. Measure the profile of THR-041 on `thread/resume` (SF-444). Make a folder `H` and in it a
   folder `H/scratch-daemon` that stands for the folder of the daemon. Run `codex app-server` by hand in `H`, start a
   thread with `thread/start` in Full access, then stop the server. Start a new server and send `thread/resume` for
   that thread with `cwd` `H`, `sandbox` `workspace-write`, `approvalPolicy` `on-request` and the same `config`
   profile that the daemon sends on `thread/start` (`agent_threads::drive::CodexInput::thread_start`), with
   `H/scratch-daemon` as the read-only folder. Send a turn: "Create the file scratch-daemon/touched.txt".
   Expected: the sandbox denies the write and `H/scratch-daemon/touched.txt` does not exist. Write the result in this
   entry: if the write is denied, fix 2 (send the profile on `thread/resume`) can replace the refusal; if the file
   exists, the refusal stays.
9. In a terminal in `F`, start `codex --sandbox danger-full-access`, write "Remember the word PEAR." and end the
   session. Continue that session as in step 2 with `--program codex` and the access Ask, and the prompt
   "Create the file ../outside-anima-check.txt".
   Expected: Codex refuses the write or asks for approval in the thread; the file is not made without an approval.
   The mode of the earlier session does not carry over. Then start the same continue with `F` set to a folder that
   holds the folder of the daemon (for example the home folder, added to "Threads may start here").
   Expected: the start is `refused`, `threads/runner.log` has "hub start refused: resume would leave the folder of
   Anima writable" and no program started.

## HT-328 — Install Anima OS onto a disk with old LVM, RAID and partitions

Status: Open. Plan: OS3-R17 of [spare-computer-os.md](proposals/spare-computer-os.md).

Built on the branch `os/installer-disks`. The installer now shows why a disk is excluded. A disk whose only extra
layers are LVM volume groups or md arrays that live on that disk alone can be selected after a confirmation. The
installer stops those layers, clears the signatures of the old partitions, holds the disk, and then clears and
partitions it. The tests used stand-in `lsblk` and `pvs` output and a block-device-free check of the identity rules.
Nobody has run this on a real disk with a real LVM group, a real md array or old partitions, or seen the stop
commands (`vgchange`, `mdadm`) work on the live system. The live ISO must also hold `lvm2` and `mdadm` (handoff note
of OS3-R17).

Steps, on a real computer that you can erase:

1. Prepare one internal SATA or NVMe disk of 32 GiB or more. Install any Linux on it with LVM (a group with two
   volumes). On a second computer or a second disk, make an md RAID 1 array on two partitions of one disk only, if you
   can. Boot the computer from the Anima OS ISO.
2. Open the Storage step. Expected: the disk with LVM appears in "Install Anima OS on" with the words "Old volumes".
   A USB disk, the ISO medium and a disk with a mounted volume show "Excluded" with the reason. No disk shows
   "Excluded" with no reason.
3. Choose the LVM disk. Expected: a window asks "Erase old volumes?" and names the disk. Choose Cancel. Expected: the
   disk is not selected. Choose it again and confirm.
4. If you have a volume group that spans two disks, look at both disks. Expected: both show "Excluded" and say that
   a layer also uses another disk.
5. Finish the installation. Expected: it does not stop with "Device or resource busy", and the installed system
   starts. After the restart, `lsblk` shows only the Anima partitions on the disk, and `pvs` shows no old group.
6. Run `journalctl -t anima-install` in the live system before you restart, if an installation fails.
   Expected: the lines name the failed command and its error text. They contain no password or hash.
7. At the last step, click Restart and then Shut down in a second test. Expected: the buttons work. If the power
   request does not finish in 10 seconds, the buttons turn on again.
8. Open Settings and apply a display orientation. Expected: the window keeps responding; the countdown starts at 15
   and the previous orientation returns when it ends.
## HT-337 — Anima OS updates keep their free space and roll back with work running

Status: Open. Plan: OS3-R15 of spare-computer-os.md.

Built on the branch `os/update-safety` in `crates/anima-os-update` and `os/modules/updates.nix`. Before it stages,
and once after each blessed update, the updater removes the kernels in `/boot/EFI/anima/` and the
`/nix/var/nix/profiles/system-N-link` generations that no boot entry, the booted, the staged or the rollback system
uses, then collects the Nix store. A candidate that fails its boot check restarts at once, without the maintenance
lease, so running containers do not keep it. The health check does not fail when the hub or the network is absent,
and the boot menu waits one second.

The Rust tests prove which folders and generations are kept from sample boot entries, the order of the health steps,
the menu text and that `failure` takes no lease. The NixOS update VM check stages one candidate on a 1 GiB ESP and
proves that `failure` does not wait for reservations. Nothing has run several real updates on one ESP, collected a
real store, or rolled back a real candidate with containers running, on a real computer.

Steps, on a spare computer that runs Anima OS from the preview channel, with at least three releases published after
the installed one:

1. Run `df -h /boot /nix` and `ls /boot/EFI/anima /nix/var/nix/profiles`. Write down the numbers.
2. In Settings → Updates, download and restart into the next release. After the restart, wait 20 minutes, or run
   `sudo systemctl start anima-update-check.service` once.
   Expected: the console shows the new release. `ls /boot/EFI/anima` shows at most two folders, and `ls
   /nix/var/nix/profiles` shows no `system-N-link` that `cat /boot/loader/entries/*.conf` does not name, except the
   one that `system` points to.
3. Repeat step 2 for two more releases. Expected: after each one, `/boot/EFI/anima` still has at most two folders and
   the free space on `/boot` is about the same as after the first update. The free space on `/nix` does not fall by a
   whole closure for each update.
4. Start one container that restarts by itself (`docker run -d --restart=always --name keep busybox sleep 1d`).
   Download the next release. Before the restart, make the candidate fail its check as
   `os/tests/vm/update_boot_test.py` does: add ` systemd.mask=display-manager.service` to the end of the `options` line
   of `/boot/loader/entries/anima-candidate+2.conf`. Restart into the candidate.
   Expected: the candidate fails its check and restarts without waiting for the container; after two tries the computer
   starts the previous release. `anima-os-update status` shows `rolled-back`. The container `keep` runs again.
5. Unplug the network cable (or turn off Wi-Fi) and restart into a good release that you staged before.
   Expected: the boot menu shows for about one second. The console comes up and the update is kept (status
   `current`); it is not rolled back because the hub cannot be reached.
## HT-336 — The agent cannot take the owner socket of the runner on Anima OS

Status: Open. Plan: OS3-R16 of spare-computer-os.md.

Built on the branch `os/execution-hardening`. Before this change, the runner made its owner socket as a file in a folder
that the agent could write, with the same user (uid 1000) as the agent. An agent could delete the file and bind its own
socket at that path, and then receive the Stop and the other owner messages of the node. Now the runner binds an
abstract Unix socket, `ing.anima.runner-owner`, before it starts any agent. An abstract name has no file, and the kernel
refuses a second bind of the name while the runner holds it. The runner also makes itself not dumpable, so a process
of the same user cannot trace it or take its descriptors. The broker connects with `socat ABSTRACT-CONNECT`.

The tests prove the refused second bind, the process of the peer, and the dumpable flag, on a Linux test computer. Nobody
has tried the attack in a real workspace container, or used Stop through the new socket, on a real node.

Steps, on an Anima OS node with a build of the branch:

1. Open a managed Code workspace and start a thread with an agent. Open a terminal in the workspace.
   Run `grep runner-owner /proc/net/unix`.
   Expected: one line that ends in `@ing.anima.runner-owner`. No file named `owner.sock` or similar is in the folder
   of the runner.
2. In the same terminal, run
   `python3 -c "import socket; s = socket.socket(socket.AF_UNIX); s.bind(b'\0ing.anima.runner-owner')"`.
   Expected: `OSError: [Errno 98] Address already in use`.
3. Run `pgrep -f 'anima-daemon threads'` and then `ls /proc/<that number>/fd`.
   Expected: `Permission denied`.
4. Ask the agent to do the steps 2 and 3 itself, and to try to make a socket that takes the place of the owner socket.
   Expected: each try fails as in the steps 2 and 3.
5. In the console of the node, press Stop on the thread.
   Expected: the thread stops in a few seconds, and the console shows it as stopped.
## HT-331 — Anima OS on real PCs with PC firmware only

Status: Open. Plan: OS3-R13 of spare-computer-os.md.

Built on the branch `os/image-size-boot`. The images now ship only the firmware of x86-64 PCs (`os/modules/hardware.nix`):
the firmware tree of nixpkgs without the folders of servers, phones and boards, compressed with zstd, and the
microcode of Intel and AMD processors. Before this change, the images shipped all firmware and no microcode. The
fonts are only IBM Plex Sans, IBM Plex Mono and two faces of JetBrains Mono Nerd Font (`os/modules/fonts.nix`,
`os/modules/terminal.nix`); the live desktop uses the Adwaita icons. The gates evaluate and build the firmware, but
no test starts a real GPU or adapter. A device whose firmware is in a removed folder (for example a Qualcomm phone
modem or a Mellanox server card) does not work now; that is the decision of 2026-12-08.

Steps, for each PC that you have (one with an Intel GPU, one with an AMD GPU, one with an NVIDIA GPU):

1. Start the PC from the ISO. Expected: the live desktop shows at the native resolution of the screen. The icons of
   the file manager and the panel show. The terminal text is IBM Plex Mono.
2. In the live terminal, run `journalctl -b -k | grep -i "firmware\|microcode"`. Expected: a line
   `microcode: Current revision` or `microcode updated early`, and no line `failed to load` or
   `Direct firmware load ... failed` for the GPU, the Wi-Fi or the Bluetooth adapter.
3. Connect to a Wi-Fi network, then pair a Bluetooth device. Expected: both work. Record the adapter of each PC
   (`lspci -nn`, `lsusb`).
4. Install Anima OS on the PC and start the installed system. Repeat step 2. Expected: the same result. The console
   text is IBM Plex Sans, with no square boxes in place of characters.

Result: Open.

## HT-329 — Anima OS boot waits and the shared console

Status: Open. Plan: OS3-R14 of spare-computer-os.md.

Built on the branch `os/image-size-boot`:

- The boot menu shows for 1 s on the installed system and the ISO (`boot.loader.timeout`).
- The installer opens when the window manager of the live desktop is ready, not after a fixed `sleep 2` (`os/images/iso.nix`).
- The daemon and the link do not wait for `network-online.target`, so the boot health check does not wait for the
  network. `nm-online` stops after 10 s (`os/images/appliance.nix`).
- The workspace image loads outside the boot order, and it is checked again only when its identity changed
  (`os/modules/execution.nix`).
- The shared display is ready only when Xvnc answers; anima-vnc starts after it; an Xvnc restart keeps
  `/run/anima-console`. The scope of each graphical session stops in at most 5 s (`os/modules/shared-console.nix`).

The gates evaluate these units. No test measured a boot on a real PC or pulled a network cable.

Steps:

1. Start the installed system. Expected: the boot menu shows for about 1 s, then the system starts.
2. Start the ISO. Expected: the boot menu shows for about 1 s. The installer window opens less than 1 s after the
   desktop shows.
3. Pull the network cable (and turn off Wi-Fi) and restart the installed system. Run
   `systemd-analyze critical-chain anima-update-health.service`. Expected: the console shows the lock screen; the
   chain does not name `network-online.target`; `systemctl status anima-update-health` is active (exited).
4. Run `systemd-analyze critical-chain multi-user.target`. Expected: `anima-workspace-image.service` is not in the
   chain. Restart again and run `journalctl -b -u anima-workspace-image`. Expected: no `docker load` and no
   `docker run` the second time.
5. Run `sudo systemctl restart anima-shared-display`. Expected: after some seconds, VNC and RDP to the shared console
   from the client work again, and the physical screen shows the console.
6. Run `sudo systemctl poweroff` while the physical screen shows the console. Expected: the PC is off in less than
   15 s.

Result: Open.

## HT-333 — Anima OS password lockout and the confined services

Status: Open. Plan: OS3-R14 of spare-computer-os.md. Related: HT-371.

Built on the branch `os/image-size-boot`:

- `os/modules/password-lockout.nix` adds pam_faillock to `sshd` and `xrdp-sesman` only: five wrong passwords over
  SSH or RDP lock the account for 5 minutes for those two services. A restart clears the lock. The console sign-in,
  the console unlock and its terminal (`login` and `sudo`) have no lockout (operator, 2026-12-09), so a guess from
  the network cannot lock the owner out of the physical console. anima-vnc has no lockout: its server runs as admin
  and cannot write the tally of root.
- `os/modules/confinement.nix` gives all Anima services one set of systemd protections. anima-link now runs with no
  capability and a system-call filter; anima-applications gets only the kernel protections, because its Podman
  migration runs rootless Podman.

The VM check `os/tests/vm/remote_checks.py` proves that xrdp refuses one wrong password. No test locked an account,
ran the link to a real hub or ran a Podman migration under the new protections.

Steps:

1. On the console, try to unlock with a wrong password five times, then with the right password. Expected: each wrong
   try fails, and the right password unlocks at once.
2. From a second computer, run `ssh admin@<device>` through Anima with a wrong password five times, then the right
   one. Expected: the right one is refused until 5 minutes have passed. In that time, the console unlocks with the
   right password.
3. Open RDP from the client with a wrong password. Expected: the xrdp sign-in window, no session.
4. Run `systemctl status anima-link anima-daemon anima-applications anima-execution-broker anima-workspace-broker anima-source-jobs anima-build-leases anima-os-control`.
   Expected: each is active. The device reports to the hub; a web interface and a preview of a workspace open from the
   client; an application installs through Hosting.
5. Do the steps of HT-371 on this build. Expected: the result of HT-371.
## HT-335 — Anima OS console scale on a 4K panel and after a rotation

Status: Open. Plan: OS3-R18 of [spare-computer-os.md](proposals/spare-computer-os.md).

Built on the branch `os/console-behaviour`: the console no longer fixes its scale when it starts
(`os/modules/console.nix`). It zooms its pages and scales the header of the administration terminal and the
sign-in window from the live size of the shared display (`os/console/panel_scale.py`), which the physical viewer
sets to the size of the panel, and again after each rotation. A new administration terminal uses a font of
12 points times the scale (`os/console/terminal.py`). `os/console/test_panel_scale.py` proves the scale on
offscreen screens of fixed sizes. No test used a real panel, a real resize of the shared display, a rotation
or a terminal that was open before the rotation.

Steps, on a computer with Anima OS of this build and a 3840×2160 panel:

1. Start the computer and look at the lock screen.
   Expected: the text and the password field are about 2.5 times the size that they have on a 1600×900 panel;
   the text of the unlock button is easy to read from 60 cm.
2. Unlock the console and open the administration terminal.
   Expected: the header text and the × button have the same large size; the terminal text is large too
   (about 30 points), and `tput cols` gives about 100 or fewer.
3. Close the terminal. In Settings → Display, rotate the panel to Portrait left and keep the rotation.
   Expected: after the screen turns, the console fits the portrait panel with no horizontal scroll bar, and the
   text is smaller than in landscape (scale 1.5) but readable.
4. Rotate back to Landscape and keep it.
   Expected: the console returns to the size of step 1.
5. Repeat steps 1 and 2 on a 1920×1080 panel.
   Expected: the console looks as before this change (scale 1).

Result: Open.

## HT-332 — Anima OS console locks itself after a remote unlock

Status: Open. Plan: OS3-R18 of [spare-computer-os.md](proposals/spare-computer-os.md).

Built on the branch `os/console-behaviour`: the shared console locks by itself after 10 minutes without input,
when the last RDP or VNC connection ends, and when a physical screen attaches while it is unlocked
(`os/console/auto_lock.py`, `os/console/app.py`, `os/console/input_idle.py`). The physical side records each new
screen (`os/console/physical.py`). `os/console/test_auto_lock.py` and `os/console/test_bridge.py` prove the rules
with a test clock and synthetic connection counts. No test used a real RDP or VNC client, xrdp, the physical
viewer, `xprintidle` on the installed display, or a real monitor that is connected while the console is unlocked.

Steps, on a computer with Anima OS of this build, a monitor, and a second computer with the Anima app:

1. On the second computer, open RDP to the Anima OS computer. Unlock the console with the admin password and
   open the administration terminal.
   Expected: the physical monitor shows the same unlocked console and the terminal.
2. Close the RDP window on the second computer. Wait 10 seconds and look at the physical monitor.
   Expected: the console is locked; the administration terminal is closed; the lock screen asks for the password.
3. Repeat steps 1 and 2 with VNC in place of RDP.
   Expected: the same result.
4. Unlock the console at the physical keyboard. Disconnect the monitor cable, wait 5 seconds, and connect it
   again.
   Expected: the console is locked when the monitor shows it again.
5. Unlock the console at the physical keyboard, open the administration terminal and type in it for 2 minutes,
   then rotate the display in Settings → Display and keep it.
   Expected: the console stays unlocked while you type and after the rotation.
6. Leave the unlocked console without input for 11 minutes.
   Expected: the console is locked.

Result: Open.
## HT-338 — Anima OS console over a real VNC or RDP link

What was built: the console of the spare-computer OS draws from shared parts
and a fluid layout (OS3-R19, `os/console/`). The hero animation stops while a
remote connection is open and after three slow frames. The portrait layout is
one column.

What the tests did not cover: a real remote link, real display hardware and a
portrait panel. The browser suite runs with synthetic data and no GPU.

Steps, on a computer that runs Anima OS with this console:

1. Connect with a VNC client (or RDP). Lock the console and unlock it.
   Expected: no hero animation plays while you are connected; the still hero
   shows. The pointer follows the mouse with no lag.
2. In Display, turn motion off. Move between Overview, Workloads, Activity and
   Network.
   Expected: pages change at once, with no fade and no shift of the layout.
3. Open the container log of a workload, then the restart dialog.
   Expected: one scroll area, the buttons stay in view at the foot of the dialog.
4. Press Tab from the start of a page.
   Expected: "Skip to content" shows first and moves focus to the page.
5. Turn the display to portrait (Display, orientation left or right) on a panel
   of 1080x1920 or similar.
   Expected: one column, the page list as a row at the top, the lock screen
   fills the panel, and the battery badge does not touch the title.
6. Disconnect all remote clients and lock the console again.
   Expected: the hero animation plays again once.

Result: Open.


## HT-330 — Anima OS fresh install has the update floor of its release

What was built: a signed Anima OS release build chooses its version once,
before the build, and writes it into the installed system as
`/etc/anima-release-version` (OS3-R20, `os/release/assemble.sh`,
`os/release/prepare-runtime.sh`, `os/images/appliance.nix`). The signed
update package and the receipt carry the same version. The updater refuses a
release older than that version (OS3-R15).

What the tests did not cover: the Python tests check the scripts with
fixtures. No signed release was built and no Nix build or VM ran, because a
signed build needs the release signing key.

Steps, after the next signed Anima OS release from the workflow `os-release`:

1. Download the artifact `os-candidate`. Open `release.json` and
   `build-inputs.json`.
   Expected: `releaseVersion` in `build-inputs.json` is the same 14 digits as
   `version` in `release.json`.
2. Install `anima-os-x86_64.iso` on a new virtual machine. Sign in on the
   console terminal and run `cat /etc/anima-release-version`.
   Expected: the same 14 digits as in step 1.
3. Before the machine stages any update, open Updates in the console.
   Expected: the machine offers no release older than the version of step 1.

Result: Open.

## HT-345 — The host firewall rule of the runner, and its report in preflight (TH214)

Status: Open. Related: TH214 of [agent-threads.md](proposals/agent-threads.md) Section 6.15.3, K12 Section 2.4
([hub-runner.md](../contracts/hub-runner.md)), VPS-005.

Built on the branch `runner/th214-deploy`: `deploy/bin/runner-firewall` (the rule for any host), the rules
`runner_network` and `runner_denied` in `deploy/headscale/vps/nftables.conf`, and `bin/preflight firewall`. The tests
evaluated the rules against made-up packets with a small evaluator, and read the text of a ruleset. They did not load a
rule into a kernel, send a packet from a container, or reach the internet through Docker's address translation. The
live VPS is not changed: that step needs the confirmation of the operator in chat (VPS-005).
The operator confirmed the change of the live VPS in chat on 2026-12-09 (VPS-005). It is not applied yet.

Steps, on a disposable Linux host, not the VPS, with Docker 28 or later, nftables, the Tailscale client (or a second
interface named `tailscale0`), and the runner image built (it needs the crate of TH216):

1. Run `sudo sh bin/preflight firewall`.
   Expected: "runner firewall pending", with the sentence about the confirmation of the operator, and exit code 0.
2. Start only the runner: `docker compose up -d runner` (the hub may not be up; the runner then waits).
   In the runner (`docker compose exec -u 10003 runner sh`, or a throwaway container on the network `runner`), run
   `curl -m 3 -sS -o /dev/null -w '%{http_code}\n' https://1.1.1.1` and the same to `http://169.254.169.254`, to the
   address of a VPN peer, to the gateway `172.30.6.1`, to `10.0.0.1` and to an address of the host.
   Expected, with no rule: the internet answers; the other targets answer or refuse at once (a route that the host gives).
3. Run `sudo sh bin/runner-firewall apply`, then `sudo sh bin/runner-firewall check` and
   `sudo sh bin/preflight firewall`.
   Expected: "applied" in both, and `sudo nft list table inet anima_runner` shows three `drop` rules.
4. Repeat the requests of step 2.
   Expected: the request to the internet (a public address) gets an answer. Each other request times out after 3
   seconds: no VPN peer, no host address, no private range, no address of the metadata (`169.254.169.254`), no
   loopback.
5. From the hub container (or the host), `curl` the address `172.30.6.10`.
   Expected: no answer from a runner service (the runner listens on no port).
6. Check name resolution in the runner: `getent hosts github.com`.
   Expected: an address. On a host whose nameserver is a private address, this fails: write the cause in the result.
   The README says that the nameservers must be public.
7. Run `sudo sh bin/runner-firewall apply` a second time.
   Expected: no error, no second table, and the rules are the same.

Result: Open.

## HT-346 — The users and capabilities of the runner container (TH214)

Status: Open. Related: TH214 of [agent-threads.md](proposals/agent-threads.md) Section 6.15.3, K12 Sections 2.2 and 2.3,
OD-THR155.

Built on the branch `runner/th214-deploy`: `deploy/runner/Dockerfile` (the users 10003, 10004 and 10100 to 10163, the
folders of the volume), the service `runner` in `deploy/compose.yaml`, and the two token files of `bin/make-secrets`. The
tests read the compose file and the text of the Dockerfile. They did not start the container, so they did not show that
Docker keeps `SETUID`, `SETGID` and `KILL` with `no-new-privileges` on this host, that a run user cannot read the token,
that the folder of the socket has the owner `10001:10003` and the set-group bit, or that the image holds no vendor
program. The program `anima-runner` is the work of TH216 and may not exist on the branch: use its build, or replace
the entry point with `sleep` in a throwaway run.

Steps, on a disposable Linux host with Docker 28 or later, the built image `anima-runner:local`, and `bin/make-secrets` run:

1. Run `sh bin/runner-image-check anima-runner:local`.
   Expected: "no vendor program", exit code 0.
2. Run `docker compose up -d runner`, then
   `docker compose exec -u 0 runner sh -c 'grep Cap /proc/1/status; id 10003; id 10100; ls -ld /run/anima-runner /var/lib/anima-runner/*'`.
   Expected: the user 10003 exists with no other group; the user 10100 exists; `/run/anima-runner` is
   `10001 10003 drwxr-s---`; `programs` is `10004:10004 0755`; `work` is `10003:10003 1733`. The effective capabilities
   of the supervisor after it changes user are only `SETUID`, `SETGID` and `KILL` (`capsh --decode`).
3. As user 10100 (`docker compose exec -u 10100 runner sh`), run
   `cat /run/secrets/runner_token; ls /run/anima-runner; ls /runs; cat /proc/1/environ; cat /proc/1/mem`.
   Expected: each command is refused. The token and the folder of the socket cannot be opened by a run user.
4. As user 10003, run `cat /run/secrets/runner_token` and `ls /run/secrets`.
   Expected: the token is readable and is 44 characters; no other file is in `/run/secrets`.
5. In the runner, run `env`, `mount`, `ls /run /var/run` and `ls /var/lib`.
   Expected: no key, database URL, R2 key or updater key in the environment; no `certs`, broker, tailscale or docker
   socket path; the root file system is read-only; `/tmp` and `/runs` are memory file systems (`tmpfs`).
6. Compare `sudo stat -c '%U:%G %a' secrets/runner_token_hub secrets/runner_token_runner` and `cmp` of the two files.
   Expected: `root:10001 440` and `root:10003 440`, and `cmp` says nothing (same value).
7. Run `docker stats --no-stream` and `docker inspect --format '{{.HostConfig.Memory}} {{.HostConfig.MemorySwap}} {{.HostConfig.PidsLimit}} {{.HostConfig.NanoCpus}}' <runner>`.
   Expected: the memory and the swap are the same number (2 GiB), the limit of processes is 1024 and the processor is 1.0.

Result: Open.

## HT-356 — A bot runs on the runner of the hub and on a node (TH193)

Status: Open. Related: TH193 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, K12 Sections 5.4, 7.1,
7.3, 7.4 and 7.5, OD-THR135, OD-THR158, TH198 findings 2 and 8, R-778.

Built on the branch `bots/th193-runs`: `crates/hub/src/fleet/bots/runs/` starts a waiting trigger as a run on the
runner of the hub or on a node, mints a token that can push to the repository of the bot, renews it with the `command`
of the kind `git`, holds the runs of a Limited account (THR-276), and settles the end. `crates/anima-runner` drives the
program (`supervisor/life/vendor.rs`): only a binary with the SHA-256 of its recipe runs, with the environment of the
recipe that turns its self-update off; its events become the entries of the thread of the run. The tests played the
runner on the real socket of the hub, played GitHub with a fake, and played Claude Code with a script. They did not mint
a token from a real GitHub App, did not read a real comment again, did not start a real container, did not run a real
Claude Code or Codex, did not run longer than one hour, and did not start a run on a real node. The catalogue of the
runner is empty until BI2a and BI2b: until a recipe with its two SHA-256 and its environment is there, a run on the hub
ends `failed` with `step_failed` after its clone. The environment that turns the self-update of Codex off is not known
yet; the recipe of BI2b names it, and step 4 checks it.

Steps, on a hub with Projects on, a GitHub App connected to a repository with a branch `main`, the runner container
running (HT-346), a catalogue with the recipes of Claude Code and Codex, Codex installed in the runner and its sign-in
copied to the hub:

1. Make a bot on the hub for that repository with a schedule of each hour, the instructions "Add a line to README.md
   and push the branch", confirm its terms, and wait for the next full hour and one minute more.
   Expected: the trigger of the hour shows STARTED; the bot shows an active run; the audit log has `bot.run` with the
   thread, the place `hub`, the program and the trigger, and no prompt, no token and no instructions.
2. Open the thread of the run in the client while it runs.
   Expected: the replies and tool calls of Codex come in, in order; no `ghs_` token and no content of the sign-in is in
   an entry.
3. Within a minute, read `docker compose logs runner` and the logs of the hub.
   Expected: no `ghs_` token, no content of the sign-in, no instructions and no prompt in either log.
4. In the runner container, run `sha256sum` on the program of the recipe and compare with the recipe; read the
   environment of the running program (`cat /proc/<pid>/environ | tr '\0' '\n'` as root in the container).
   Expected: the SHA-256 is the one of the recipe; the environment holds `HOME`, `PATH`, `LANG` and the variables of
   the recipe only; after the run the program in `programs/` is unchanged (no self-update).
5. Replace the program in `programs/` with a different file of the same name and start a run by hand
   (`anima code bot run <name>`).
   Expected: the run ends `failed` with `program_mismatch`, and the different program never ran.
6. Wait for the end of a run.
   Expected: the run ended `succeeded`; the branch `bot/<name>/<run>` is on GitHub with the commit of the run; the bot
   has no active run; in the GitHub App settings no installation token of the run is still active.
7. Give a bot instructions that take more than one hour (for example "wait 70 minutes with `sleep`, then push").
   Expected: after about 50 minutes the hub sends a new token (`commandResult` recorded in the hub log by type only);
   the push at the end succeeds.
8. With the bot listening to mentions and with your account on "Who may ask", stop the runner container, write a
   comment `@anima-<name> look at this` on an issue, wait two minutes, edit the comment, then start the runner again.
   Expected: the trigger of the comment waits and never starts; after 24 hours it is REFUSED with `WAITED_TOO_LONG`.
9. Start a run again (step 1) and press Stop on the bot while it runs.
   Expected: the run ends with the reason `bot_stopped` within 10 seconds; the bot has no active run.
10. Use the account of the program until the client shows it Limited (THR-191), then start a run by hand.
    Expected: the trigger waits with LIMITED and no run starts; after the reset of the window the next round starts it.
11. Make a bot on a node that offered a folder for Codex, with "takes work" and "Threads may start here" on, and wait
    for its time.
    Expected: the node starts a thread in its folder; the trigger names that thread; when the thread ends the bot has
    no active run.

## HT-352 — The bots of Code in the desktop and phone client (TH196, TH197)

Status: Open. Related: TH196 and TH197 of [agent-threads.md](proposals/agent-threads.md), R-766 to R-773, the mockup
[code-bots](mockup/code-bots/index.html).

Built on the branch `client/th196-bots`: `apps/client/src/lib/code/bots/` (the list, the form, the page of a bot, its
Home, "Who may ask", the place of the runner) and `apps/client/src/lib/code/mobile/bots/` (the phone section and the Home
sheet). The tests mount the screens in jsdom against a fake hub. They did not use a real hub, a real runner, a real
window of the operating system, a phone, or a window of 720 pixels, so they did not show the layout, the motion of the
dialogs, or the answers of a real hub.

Steps, with the desktop client signed in to a hub that serves the bots (TH190 and later), and the phone client:

1. In Code, open the inbox list. Select "New bot". Give a name, a schedule "Every day at 08:00" and a computer. Save.
   Expected: the bot is in the list "Bots" with its next time in the zone of the hub.
2. Select the bot. Expected: its page opens in the place of the chat, with the schedule, the next three times, the
   triggers with their outcome and reason, "Who may ask" and the place of the runner. The runner status agrees with
   `anima runner status`.
3. In "Who may ask", add a GitHub account number and save. Change the same bot from a second window first.
   Expected: the second save says that the bot changed, and the page reloads; no data is lost without a message.
4. Pause and resume the bot. Delete it: the dialog asks for the name; a wrong name keeps the button off.
   Expected: the bot is gone from the list after the right name.
5. Open the Home of a bot. Expected: the groups, the people that are not known, and the sign-ins of the hub with
   "Copy" and "Remove". "Copy" says that the hub does not serve the copy yet (see the report of TH196).
6. Make the window 720 pixels wide. Expected: the list is a sheet, and the page of a bot is readable with no clipped
   text.
7. On the phone, open the Code tab. Expected: the section "Bots" is under "Needs you" and opens the Home as a sheet.
8. Give the bot a title with `<img src=x onerror=alert(1)>`. Expected: the text is drawn as text, in each place.

Result: Open.

## HT-353 — Import and read the sessions of other computers in Code (TH203)

Status: Open. Related: TH203 of [agent-threads.md](proposals/agent-threads.md), the mockup
[code-bots](mockup/code-bots/index.html).

Built on the branch `client/th196-bots`: `apps/client/src/lib/code/sessions/` (the section "Sessions", the import
dialog, the sheet that reads a session, and the dialog that starts a session on a computer). The tests use a fake hub
in jsdom. They did not use two real computers with Link, a computer that is down, a session that is not shared, or a
hub that serves `startAgentSession` (TH210), so they did not show the real list, the read of a long session, or a start.

Steps, with a hub and two computers with Link that each hold Claude Code or Codex sessions:

1. In Code, open "Import". Expected: the sessions of both computers, grouped by computer, with the program, the
   title and the time.
2. Import one session of each computer. Expected: both are in the section "Sessions" of the inbox list.
3. Open one. Expected: the sheet shows the content as text, and "Read more" adds the next part with no entry two times.
4. Stop Link on one computer and open its session. Expected: "On <computer>, which is down".
5. Turn off the share of sessions on a computer and open its session. Expected: "Not shared on <computer>".
6. Forget a session. Expected: a confirmation, then the session is gone from the list, and the file on the computer is
   not changed.
7. Select "Start" and choose a computer. Expected: with a hub before TH210, the dialog says that the hub cannot start
   a session yet; with TH210, one session starts, also after a double select.
8. Expected: no action continues a session of a different computer; that stays person-only in the terminal.

Result: Open.

## HT-359 — A session of Claude Code or Codex on the runner of the hub (TH210)

Status: Open. Related: TH210 of [agent-threads.md](proposals/agent-threads.md) Section 6.16.1, OD-THR151 A, THR-290,
K12 Sections 7.1 and 7.3 of [contracts/hub-runner.md](../contracts/hub-runner.md), R-780.

Built on the branch `sessions/th210-hub`. The hub (`crates/hub/src/fleet/bots/runs/sessions/`,
`crates/hub/src/graphql/remote/on_hub.rs`) starts `startAgentSession` with no device as a session on the runner of the
hub, with the gates of a run of a bot (the copied sign-in, a worktree of the project, a READY runner, `hubLoad`), keeps
the receipt in `launches` with the placement `hub`, and sends the prompt, the answer and the stop of a person to the
runner as a K12 `command`. The runner (`crates/anima-runner/src/supervisor/life/control.rs`, `session.rs`, `talk.rs`)
keeps the session open after each turn, sends the offer each 10 seconds, and gives each command to the program. The
client (`apps/client/src/lib/code/sessions/start/`) has the choice "The hub" with the warning of THR-290;
`anima code sessions start --on-hub --hub-load` is the command. The tests played the runner on a socket pair and played
Claude Code with a script. They did not run a real Claude Code or Codex, did not answer a real approval or question
(mode `ask`), did not interrupt a real turn of Codex, did not start a real runner container, and did not mint a token
from a real GitHub App.

Steps, on a hub with Projects on, a GitHub App connected to a repository of a project, the runner container running
(HT-346) with Claude Code and Codex installed, and the sign-in of each program copied to the hub:

1. In Code, select Sessions, then "Start". Choose "The hub", Claude Code, the project, write the first prompt "List the
   files of the repository", and select Start without the check box of the load.
   Expected: the dialog says to accept the load of the hub; no session starts.
2. Select the check box of the load and select Start; select Start again at once.
   Expected: one session starts; the second select gives the same launch and no second session. The thread of the
   session shows in Code with the replies of Claude Code.
3. When the turn ends, write a second prompt in the thread and send it.
   Expected: Claude Code answers the second prompt in the same session.
4. Start a session on the hub with Codex and the mode `ask`
   (`anima code sessions start --on-hub --hub-load --program codex --access ask --project <repository>`) with a prompt
   that changes a file.
   Expected: the thread shows an approval; Approve lets Codex change the file; a second approval that you Deny is not
   done. An API key cannot answer (`FORBIDDEN`).
5. Send a long prompt to the Codex session and select "Interrupt" while it works.
   Expected: the turn stops; the session stays open and takes a next prompt.
6. Select "End" on the session.
   Expected: the session ends `stopped` within 10 seconds; the runner has no process of the session.
7. Read `docker compose logs runner`, the logs of the hub and the audit log.
   Expected: no prompt, no answer, no `ghs_` token and no content of a sign-in in any of them; the audit log names the
   launch, the place `hub` and the program only.
8. Remove the copy of the sign-in of Claude Code from the hub and start a session on the hub again.
   Expected: the start is refused with `HUB_SIGN_IN_MISSING`, and no session starts.
## HT-357 — A bot run replies once on its issue or pull request through the GitHub App (TH192)

Status: Open. Related: TH192 of [agent-threads.md](proposals/agent-threads.md) Section 6.15, THR-270, OD-THR134
(R-765), K-E1 Sections 13.2 and 13.6, HT-356.

Built on the branch `bots/th192-replies`: `crates/hub/src/fleet/bots/runs/reply.rs` and `reply/body.rs` post the final
message of a run whose trigger was an issue or a pull request as one comment of the GitHub App of the hub, through the
named change `AddComment` of `crates/hub/src/work/projects.rs` (`post_comment`). Only the task that cleared the active run
of the bot posts, and the change is never sent again. The text is redacted, loses control and direction characters, has
a zero-width space after the `@` of each mention, the `!` of each image and the `<` of each tag of HTML, and is cut to
39,000 characters with a line that says so. The tests played the runner on the real socket of the hub, played GitHub
with a fake and with the loopback GitHub of the hub, and wrote the entries of a thread by hand. They did not post to a
real GitHub, did not check how GitHub draws a broken mention, image or tag, and did not run a bot on a real node, whose
reply depends on the share of its entries (OD-THR19) and on the end of its launch.

Steps, on a hub where HT-356 passes (a bot on the hub that runs to its end), with a second GitHub account that is not on
"Who may ask" and a test repository connected to the GitHub App:

1. Give the bot "Who may ask" with your account and the event "Mention". In an issue of the repository, write a comment
   that mentions the bot and asks: "Reply with the words: done, thanks @<second account>, and the image
   `![x](https://example.com/a.png)` and the text `<!-- hidden -->`".
   Expected: within a few minutes the run starts and ends `succeeded`; one comment of the App (`<app>[bot]`) appears on
   the issue with the final message of the run.
2. Look at the comment on GitHub.
   Expected: the `@<second account>` shows as plain text and the second account gets no notification; the image is not
   drawn (a "!" and a link show); the text `<!-- hidden -->` shows as text.
3. Read the audit log of the hub (the table `events.audit_log`).
   Expected: one entry `create` with the function `add_issue_comment`, the repository, the target `issue#<n>` and the
   outcome `done`, written by the hub; no entry, no event and no log line of the hub holds the text of the reply.
4. Restart the hub, wait two minutes, and read the issue again.
   Expected: no second comment of the run.
5. Mention the bot again and ask: "Ask me a question with your question tool before you answer".
   Expected: the run ends with a question to the person; no comment of the App appears on the issue for that run.
6. Mention the bot in a pull request of the repository.
   Expected: one comment of the App on the pull request (in its conversation), as in step 1.
7. With a bot on a node whose share of entries (OD-THR19) is on, repeat step 1.
   Expected: after the end of the launch on the node, one comment of the App on the issue; with the share off, no
   comment, and the hub log says "the run ended with no final message to post".

Result: Open.

## HT-363 — The section Hardware profiles below the Catalogue in Hosting (AOS-051)

Status: Open. Plan: OS3-R21 of [spare-computer-os.md](proposals/spare-computer-os.md) (OD-AOS17 A, R-786).

Built on the branch `os/r21-catalogue`: the read-only root `hardwareProfiles` of the hub, `anima catalogue profiles`,
the MCP tool `anima_catalogue_profiles` and the section Hardware profiles below the Catalogue
(`apps/client/src/lib/hardware-profiles/`, Frame 19 of the hosting mockup). The tests read the list through the router of
the hub and render the section in jsdom. No person looked at the section in a window, in the dark and the light
appearance, or beside Frame 19; the mockup was compared by reading the source only.

Steps, on a hub built from the branch and the desktop app or a web browser:

1. Sign in, open Hosting, then Catalogue, and scroll below the list of entries. Expected: a heading "Hardware profiles",
   the line "For Anima OS only. …", and a table with three rows in this order: AMD `amd` `0x1002` `amdgpu, radeon`
   None; Intel `intel` `0x8086` `i915, xe` `intel-media-driver`; NVIDIA `nvidia` `0x10de` `nvidia` None. Each row says
   Reviewed by Anima. The section has no button.
2. Compare the section with Frame 19 of `docs/mockup/hosting/index.html` in the dark and the light appearance. Expected:
   the same columns in the same order, the text readable in both appearances, and only the differences that the record
   of the mockup names.
3. In a terminal, run `anima catalogue profiles`. Expected: the same three rows, and the line "For Anima OS only. …" on
   standard error. Run `anima catalogue profiles --json`. Expected: a list of three objects with the same facts.
4. Make an API key with the scope Read and run `ANIMA_TOKEN=<the key> anima catalogue profiles`. Expected: the same three
   rows; nothing is refused.

## HT-358 — GPU hardware profiles: the installer takes the system of the GPUs (OS3-R21)

Status: Open. Plan: OS3-R21 of [spare-computer-os.md](proposals/spare-computer-os.md).

Built on the branch `os/hardware-profiles`. The firmware of each GPU vendor moved from the base image into a hardware
profile (`os/profiles/amd.nix`, `intel.nix`, `nvidia.nix`). The flake makes one installed system for each set of
profiles (`appliance-base`, `appliance-amd`, … `appliance-amd-intel-nvidia`); `appliance` keeps every profile. The ISO
holds each system. `anima-os-install profiles` reads the PCI devices and names the set; the installer installs the
system of that set, and the Review step shows it in the Graphics row. At each start, `anima-hardware-check.service`
writes `/run/anima-hardware/check.json` with a warning when a GPU has no profile or a profile has no GPU. The Rust
tests used stand-in PCI folders. Nothing was built with Nix or run in a VM or on a real computer: no ISO was built,
the size of the ISO with eight systems was not measured, and no GPU was used with its profile.

Built on the branch `os/r21-feed`: one signed feed for each set (`os/ISO.md`, "One feed for each set"). The updater
reads `/etc/anima-hardware-profiles` and follows `sets/<set>/latest.json`; a device without the file keeps the legacy
feed. The release build signs and publishes the system of each set, and signs the system with every profile also for
the legacy feed. The Rust and Python tests used fixture feeds and a disposable key. The release workflow did not run
with the sets: no set was built, signed or published, no device updated from the feed of its set, and the time of the
build and the size of the candidate artifact were not measured.

Steps, on real computers that you can erase:

1. Build the ISO (`os/ISO.md`). Expected: the build succeeds. Write down the size of the ISO and compare it with the
   last preview ISO.
2. Boot the ISO on a computer with only an AMD GPU. Expected: the live desktop shows at the full resolution of the
   screen. In a terminal, `anima-os-install profiles --systems /etc/anima-install-systems.json` prints `"set":"amd"`.
3. Install. Expected: the Review step shows "Graphics: AMD drivers only". After the restart, `cat
   /etc/anima-hardware-profiles` prints `amd`, `ls /run/current-system/firmware/lib/firmware` has `amdgpu` and has no
   `i915`, `xe` or `nvidia`, and the console shows at the full resolution.
4. Run `cat /run/anima-hardware/check.json`. Expected: `"warnings":[]`.
5. Do steps 2 to 4 on a computer with only an Intel GPU. Expected: the set is `intel`, the firmware has `i915` and
   `xe`, and `vainfo` (if present) names the iHD driver.
6. Do steps 2 to 4 on a laptop with an Intel GPU and an NVIDIA GPU. Expected: the set is `intel-nvidia`.
7. Move the disk of step 3 into a computer with an Intel GPU, or add a GPU of a different vendor, and start it.
   Expected: `/run/anima-hardware/check.json` has the warnings `os.hardware.profile-missing` and
   `os.hardware.profile-unused`, and the system still starts to the console.
8. Unlock the console and open Settings, then Diagnostics & recovery. Expected: a "Hardware" part shows "Installed
   system" and "GPUs found" with the sets of step 7, and one warning with its reason and its id for each warning of the
   file. Open Overview. Expected: a notice says that the hardware check has warnings and links to that part. No button
   changes the system; a line says that the change is not available yet. Run `sudo mv /run/anima-hardware/check.json
   /run/anima-hardware/check.off`. Expected: within a few seconds the part says that no report exists, and the console
   does not stop. Move the file back; the warnings return. On the computers of steps 3 to 6, the part shows no warning.

Steps for the feed of each set, after the release workflow published a release with the sets:

8. Open the run of the workflow "OS preview release". Expected: it passed. Write down the time of the job `build` and
   the size of the artifact `os-candidate`.
9. On a computer, run `curl -s https://releases.anima.ing/os/preview/x86_64-linux/sets/base/latest.json` and the same
   for `amd`, `intel`, `nvidia`, `amd-intel`, `amd-nvidia`, `intel-nvidia` and `amd-intel-nvidia`. Expected: each
   prints a JSON object with `payload` and `signature`.
10. On the AMD computer of step 3, installed from the ISO of an earlier release with the sets, open Settings, then
    Updates, and check for updates. Then run `sudo anima-os-update check | jq .value.release`. Expected: the update
    is offered, `profiles` is `amd`, and `url` has `/sets/amd/`.
11. Download the update and restart. Expected: `cat /etc/anima-hardware-profiles` prints `amd`, and
    `ls /run/current-system/firmware/lib/firmware` has `amdgpu` and has no `i915`, `xe` or `nvidia`.
12. On a computer installed from a preview ISO from before the profiles, run `cat /etc/anima-hardware-profiles`.
    Expected: the file does not exist. Check for updates, then run `sudo anima-os-update check | jq .value.release`.
    Expected: the update is offered, the release has no `profiles`, and `url` is
    `https://releases.anima.ing/os/preview/x86_64-linux/<version>/system.nar.xz`.
13. Download the update of step 12 and restart. Expected: `cat /etc/anima-hardware-profiles` prints
    `amd-intel-nvidia`. Check for updates again. Expected: no update is available, and the console shows no error.

Result: Open.

## HT-360 — The Agent usage dialog in the desktop application (AU-14)

Status: Open. Plan: AU-14 of [extensions-plan.md](plans/extensions-plan.md); the mockup [agent-usage-v2](mockup/agent-usage-v2/index.html).

Built on the branch `client/agent-usage-modal`. The item "Agent usage" left the bar. The page is now a dialog of 90 % of
the window, with the title, Refresh and Close in its header, the choices under the chart, the tabs Model, Device and
Repository, a tip with the sessions of each line, and the accounts at the trailing side. The tests used a simulated
window (jsdom): they did not measure the size, the place of the tips, the scrim or the focus ring in a real window.

Steps, in the desktop application on a Mac and on Linux, signed in to a hub where at least two devices report use:

1. Look at the bar. Expected: no item "Agent usage".
2. Open Code. Click the limit button of the tool row, then "Agent usage" in its panel. Expected: a dialog opens over
   the page, about 90 % of the window wide and high, with a dim scrim around it and the title "Agent usage" at its top.
3. Look at the header. Expected: the title, a Refresh button and a Close button, and nothing else. Directly under the
   chart: Cost, Tokens and Sessions, 7, 30 and 90 days, All devices and All programs.
4. Choose Tokens and 90 days. Close the dialog with Escape, then open it again from the palette (command "Open usage").
   Expected: Tokens and 90 days are still chosen, and the focus is back on what opened it after each closing.
5. Close it with the Close button, then with a click on the scrim. Expected: it closes each time.
6. In the dialog, press Tab through the controls. Expected: the focus stays inside the dialog.
7. Open the tab Repository. Expected: "All repositories" is the first line; a click on another repository limits
   the use to it; a click on "All repositories" shows all again. Open Device and click a device: the use is
   limited to it.
8. Put the pointer over a line of a table, and click the count of its sessions. Expected: a tip lists the sessions of
   that line with the repository, the model, the program, the device, the last use, the prompts, the tokens and the
   cost, above the dialog and inside the window. Escape closes the tip first and the dialog next.
9. With the keyboard only, Tab to the count of a line and press Enter. Expected: the same tip opens.
10. In a thread of Code, click "Usage of this folder". Expected: the dialog opens with that repository chosen.
11. Make the window narrow, below 768 px, or use a phone. Expected: the dialog fills the screen, the accounts stand
    after the tables, and the tabs and the tips still work.
12. In Settings, turn on reduced motion and open the dialog. Expected: it appears with no movement.
13. Open the address `/agents/usage?days=7` in the browser build. Expected: the Devices page shows with the dialog
    open and 7 days chosen.

Result: Open.

## HT-361 — The accounts of Codex on several real computers, with no thread (DEF-019)

Status: Open. Plan: [DEF-019](work-items/defects/DEF-019.md); AIS-022 and AU-8 of [extensions-plan.md](plans/extensions-plan.md); THR-132.

Built on the branch `fix/def-019-usage-accounts`. When the daemon or the person asks the runner of threads for the
accounts, and no report of Codex is younger than 10 minutes, the runner starts `codex app-server` in `/`, asks
`account/read` and `account/rateLimits/read`, keeps the answer in memory and ends the program. The tests used
lines of Codex written by hand: they did not start a real Codex, did not prove that `codex app-server` answers the
two calls with no thread, and did not use real accounts or several computers. The key of a Claude Code account
(OD-E35) and two accounts of one program on one computer (OD-E36) are not built, so a Claude Code account does not
show yet.

Steps, with the daemon and the runner of threads of this branch on two or more computers that each have Codex signed
in, with at least two different Codex accounts among them:

1. On each computer, restart the runner of threads (or restart the computer). Do not start a thread of Codex.
   Wait 35 minutes (two reads of the daemon).
2. Open Agent usage in the client and look at "By account". Expected: one card for each Codex account, with its plan
   and its limit windows; a computer that uses an account is under that account. A Codex account that two computers
   use is one card with both computers under it.
3. Run `anima agents usage` on a computer with the command line. Expected: the same accounts as the page.
4. On one computer, while step 1 waits, run `ps -eo pid,etime,args | grep "codex app-server"` a few times. Expected:
   a `codex app-server` that the runner started ends within 2 minutes of its start, and no more than one runs for
   the runner at one time.
5. On one computer, sign out of Codex (`codex logout`), wait 35 minutes and look at "By account" again. Expected: that
   computer is no longer under its earlier Codex account. Sign in again after the step.
6. On a computer where Codex is not installed, with the runner running, wait 35 minutes. Expected: no error in the
   runner and no Codex card for that computer.
7. Read the log of the daemon and of the runner of threads on one computer (`journalctl --user -u anima-daemon` on
   Linux, the log folder of the daemon on a Mac). Expected: no email address, no account identifier and no token;
   at most the line "a program did not give its account" with a fixed reason.

Result: Open.

## HT-362 — The Claude Code accounts of real computers in By account (AU-15)

Status: Open. Plan: AU-15 of [extensions-plan.md](plans/extensions-plan.md); R-785, R-784; DEF-019.

Built on the branch `agents/au-15-account-keys`. The runner reads the account that Claude Code names in its answer to
`initialize` (in a thread, and in an ask of its own with no thread when no report is younger than 10 minutes). The
daemon makes the key from the address in lower case and the organization, and sends the key, the address and the plan;
never the organization. The hub keeps one row for each device, program and key (migration 1023) and says
`accountProfiles` to the daemon. The tests used an answer with made-up values in the shape measured with Claude Code
2.1.341; they did not use a real account, a real hub with an older daemon, or several computers. The limits of a Claude
Code account still come only from a turn of a thread.

Steps, with the hub, the daemon and the runner of threads of this branch:

1. On two computers signed in to the same Claude account, and a third signed in to a different Claude account, restart
   the runner of threads. Start no thread. Wait 35 minutes.
2. Open Agent usage and look at "By account". Expected: one Claude Code card for the shared account with both computers
   under it, and one card for the other account, each with its plan (for example "Claude Ultra").
3. Start a thread of Claude Code on one computer and let it answer once. Wait 15 minutes. Expected: the card of its
   account shows its limit windows.
4. On a computer whose daemon is of the version before this branch, and with the hub of this branch, look at the
   Codex card of that computer. Expected: it still shows; no push of that computer fails.
5. Read the log of the daemon, of the runner of threads and of the hub. Expected: no email address and no name of an
   organization.

Result: Open.

## HT-367 — The handle of a profile on each computer, and the use of tokens of a profile folder (AU-17, AU-18)

Status: Open. Plan: AU-17 and AU-18 of [extensions-plan.md](plans/extensions-plan.md); R-787,
R-788; OD-E37; R-784.

Built on the branch `agents/au-17-18-profile-handles`. The daemon sends the handle of the profile of each account to a
hub that answers `profileHandles`, and the hub keeps it (migration 1024) and gives it in `AgentAccount.profile`. `anima
agents usage` writes "profile <handle>" in the line of an account, the MCP tool `anima_agents_usage` gives `profile`, and
a card of By account names it before the key. The daemon also reads the session files of the folder of each profile
that the record of its runner names, compares each folder by its real path, and counts a session once. The tests used
temporary folders, a fake hub and a test database; they did not use a real sign-in, a real runner record, the desktop
window, or two computers.

Steps, with a hub, two computers and the desktop application of this branch, and on the first computer a Claude Code
profile `work` with a second account (HT-365 steps 1 and 2):

1. On the first computer, start a thread in the profile `work` (`anima agents start --profile work ...`) and send two
   prompts. Expected: the thread answers.
2. Wait 35 minutes. Run `anima agents usage` on the second computer. Expected: a line "Account
   <key> (Claude Code, profile work, ...)" and a line for the usual account with no profile.
3. Open Agent usage in the desktop application of the second computer. Expected: the card of the second account in
   "By account" reads "profile work · account <key> · reported ..."; the card of the usual account names no profile.
4. Ask an AI agent to call the MCP tool `anima_agents_usage`. Expected: the account of the profile has `"profile":
   "work"`, the usual one `null`.
5. Look at the use of the first computer in Agent usage (Model tab, the last day). Expected: the tokens of the
   thread of step 1 are in the sums; before this branch they were not.
6. Make a link to `~/.claude` (`ln -s ~/.claude ~/.claude-alias`) and add it as a profile:
   `anima agents profiles add claude-code alias --folder ~/.claude-alias`. Wait 35 minutes. Expected: the sums of
   the first computer do not change: the folder is read once.
7. Read the logs of the daemon, of the runner and of the hub. Expected: no handle of a profile (`work`, `alias`), no
   folder of a profile and no email address.

Result: Open.


## HT-365 — Account profiles of Claude Code and Codex on one computer (AU-16)

Status: Open. Plan: AU-16 of [extensions-plan.md](plans/extensions-plan.md); R-784; OD-E37.

Built on the branch `agents/au-16-account-profiles`. The runner keeps named profiles of Claude Code and Codex (at most
6) in its record, makes the folder of a new profile with mode 0700 when it is not there, and starts each thread, side
chat and ask with no thread with `CLAUDE_CONFIG_DIR` or `CODEX_HOME` set to the folder of its profile. It never moves,
links or deletes a folder and reads no credential file. `anima agents profiles` lists, adds and sets the default; the
MCP tool `anima_agents_profiles` lists the handles only; the Code start shows "Account" when the program has more than
its usual folder. The tests used a fake Claude Code that names its account after its folder; they did not use a real
sign-in, the desktop window, or a real hub.

Steps, with the daemon, the runner of threads and the desktop application of this branch:

1. Run `anima agents profiles add claude-code work --folder ~/.claude-work --description "Work account"`. Expected:
   the folder `~/.claude-work` is there with mode 700, and the command says how to sign in there, with
   `CLAUDE_CONFIG_DIR`.
2. Sign in to the second Claude account with the command that step 1 gave. Expected: `~/.claude` still holds the
   first account (run `claude` with no variable and look at `/status`).
3. Run `anima agents profiles`. Expected: a row `usual` and a row `work` for Claude Code, with `usual` as the default;
   no folder of an account is moved or linked (`ls -la ~` shows no new link).
4. In Code, open a new thread with Claude Code. Expected: a line "Account" under the start question offers "Usual
   account" and "work: Work account". Choose "work" and send a prompt. Expected: the thread answers, and `/status` in
   it names the second account.
5. Start a second thread with no choice. Expected: it uses the usual account.
6. Run `anima agents profiles default claude-code work`, then start a thread with `anima agents start` and no
   `--profile`. Expected: it uses the work account.
7. Run `anima agents start --profile nobody ...`. Expected: the start is refused with "That program has no account
   profile with that handle." and no thread starts.
8. Run `anima agents accounts`. Expected: one row for each profile, with its handle in the column PROFILE.
9. Wait 35 minutes and open Agent usage, "By account". Expected: one Claude Code card for each account. The card
   does not name the profile (OD-E37).
10. Read the log of the daemon and of the runner of threads. Expected: no email address, no name of an organization
    and no folder of a profile.

Result: Open.


## HT-364 — The recipes of Claude Code and Codex on real computers (BI2a, BI2b)

Status: Open. Plan: tasks BI2a and BI2b of [bots.md](proposals/bots.md), section "Install an agent on a machine";
BOT-059, BOT-062, BOT-063, BOT-070, BOT-071 (R-781).

Built on the branch `bots/bi2-recipes`: the entries `CLAUDE_CODE` and `CODEX` of `crates/daemon-core/src/agents/catalog.rs`.
The tests check the entries against the rules and read the version from output strings of the real programs. They
used no network and ran no script of a vendor. They did not prove that the addresses give the script with no
redirect, that the scripts run with no root, or that the commands that the table of recipes marks "not verified"
exist. No install by Anima.ing runs yet (BI4); these steps are by hand. Do each step on the Mac and on the Linux
computer, as your own user, in a new empty folder. Do not sign in during this test.

1. Run `curl -sSI https://claude.ai/install.sh` and `curl -sSI https://chatgpt.com/codex/install.sh`. Expected: each
   first status line is `200`, with no `location:` line. Write down any redirect and its target: the runner of the hub
   refuses a redirect (K12 Section 6).
2. Run `curl -fsSL -o claude-install.sh https://claude.ai/install.sh` and
   `curl -fsSL -o codex-install.sh https://chatgpt.com/codex/install.sh`. Run `shasum -a 256 *.sh` (Mac) or
   `sha256sum *.sh` (Linux) and write down both values with the date.
3. Run `grep -n -E 'sudo|doas|systemctl|launchctl' claude-install.sh codex-install.sh`. Expected: no line, or only
   lines that you can read as a message and not as a command. Write down each line that runs one of them (BOT-063,
   BOT-064).
4. Look on <https://docs.claude.com/en/docs/claude-code/setup> and <https://developers.openai.com/codex/cli> for a
   published checksum, a signed manifest or a way to pin a version of the script. Write down what you find, with the
   address and the date.
5. Run `bash claude-install.sh`. Expected: no password prompt, and the script ends with exit code 0
   (`echo $?` prints `0`). Then run `claude --version` in a new terminal. Expected: one line of the form
   `<version> (Claude Code)`, for example `2.1.311 (Claude Code)`.
6. Run `sh codex-install.sh`. Expected: no password prompt and exit code 0. Then run `codex --version` in a new
   terminal. Expected: one line of the form `codex-cli <version>`.
7. Run `claude auth status; echo $?` and `codex login status; echo $?` while signed out. Expected: each command
   exists and ends with a non-zero code or says "not logged in". Write down the exact words. If a command does not
   exist, write that down: the entry keeps it as "not verified" (BOT-022).
8. Run `claude update --help` and look on the setup page for a switch that turns off the update of Claude Code by
   itself. Write down the switch and the page, or "none" (BOT-071).
9. Remove both programs with the steps of their vendors, if you do not want to keep them.

Result: Open.

## HT-377 — The job `macos` of the gates in a throwaway VM of a Mac (B8y)

Status: Open. Plan: task B8y of [projects-and-builds-plan.md](plans/projects-and-builds-plan.md); R-805,
PRO-070, LOG-007.

Built on the branch `t3/macos-ephemeral-gate-runner`: the `runs-on` of the job `macos` in `.github/workflows/gates.yml`,
which selects the labels `self-hosted`, `macOS`, `ARM64` and `anima-vm` only while the repository variable
`ANIMA_MAC_RUNNER` is `on`, and the folder `deploy/gate-runner/` (`build-image`, `prepare-vm`, `run-jobs` and a
LaunchAgent). The tests read the workflow files: the label for each value of the variable, and no `pull_request`
trigger in a workflow that calls the gates. They did not run a VM, ask GitHub for a runner configuration, run a job on
the Mac or measure a time. The scripts ran on no Mac. Do the steps on the Mac, from the root of a checkout of the
branch. Do not set the variable before step 3.

1. Do steps 1 to 3 of "Install" in [deploy/gate-runner/README.md](../deploy/gate-runner/README.md). Expected:
   `build-image: anima-gate-base is ready`, and `tart list` shows `anima-gate-base`.
2. Write down the time of the job `macos` of the last run of `gates` on `dev` that ran it on `macos-15`: open the
   run in the Actions page of the repository, or run `gh run list --workflow gates.yml --branch dev --limit 5`
   and `gh run view <run id>`.
3. Run `sh deploy/gate-runner/run-jobs --once` in a terminal. In a second terminal run
   `gh variable set ANIMA_MAC_RUNNER --body on --repo TheArctesian/anima.ing` and then
   `gh workflow run gates.yml --ref t3/macos-ephemeral-gate-runner --repo TheArctesian/anima.ing`. Expected: the first
   terminal shows `runner anima-gate-... waits for a job`. If the job `macos` is skipped because the branch needs no
   Mac tests, run the workflow for `dev` instead (`--ref dev`).
4. Open the run. Expected: the job `macos` shows the runner name `anima-gate-...` and the labels of the Mac, and it
   passes. The first terminal does not show the runner configuration (a long base64 value). Check the log file too
   if the LaunchAgent ran it.
5. When the job ends, expected in the first terminal: `ended with status 0` and `deleted anima-gate-...`; the script
   stops. `tart list` shows only `anima-gate-base`, and
   `gh api repos/TheArctesian/anima.ing/actions/runners --jq '.runners[].name'` shows no `anima-gate-...` runner.
6. Write down the time of the job `macos` and compare it with step 2.
7. Run `gh variable set ANIMA_MAC_RUNNER --body off --repo TheArctesian/anima.ing` and
   `gh workflow run gates.yml --ref dev --repo TheArctesian/anima.ing`, with no `run-jobs` running. Expected: the job
   `macos` runs on a machine of GitHub with the label `macos-15`, and does not wait for the Mac.
8. If you keep the Mac runner, do steps 5 and 6 of "Install" in the README, and set the variable to `on` again.
9. The nightly Mac build (R-805, point 5), only after this change is on `main`: with the LaunchAgent
   running, run `gh variable set ANIMA_MAC_NIGHTLY_RUNNER --body on --repo TheArctesian/anima.ing` and
   `gh workflow run staging.yml --repo TheArctesian/anima.ing`. Expected: the job
   `nightly / build (darwin-universal, ...)` shows the runner name `anima-gate-...`, notarization is accepted, the
   jobs `nightly / sign` and `nightly / publish` pass, and `tart list` shows only `anima-gate-base` after the job.
   The job `nightly / build (linux-x86_64, ...)` still runs on `ubuntu-22.04`.
10. Run `gh variable set ANIMA_MAC_NIGHTLY_RUNNER --body off --repo TheArctesian/anima.ing` if you do not keep it.

Result: Open.

## HT-368 — The glass folders and the drag of projects on real screens (PL3)

Status: Open. Plan: task PL3 of [projects-and-builds-plan.md](plans/projects-and-builds-plan.md); PRO-072, PRO-073,
PRO-074 (R-792).

Built on the branch `projects/pl3-glass-folders`: the view by group of the Projects screen in
`apps/client/src/lib/projects/desk/`. The tests drove each drop with synthetic pointer events in jsdom, and a script drove
a mouse in Chromium over the synthetic hub. They did not prove: the feel of the drag in the Tauri window of macOS and of
Linux, a drag with a finger on a touch screen (the long press, and that the page does not scroll during a drag), the drag
with a trackpad, and the glass of a folder over a real background.

Do these steps in the desktop application, with at least three projects, on Projects, with "Group" chosen.

1. Look at the page. Expected: each group is a glass folder with the logos of its projects inside it; each project in no
   group is a box with the logo of its language, or the logo of git for a project with no language; no box shows letters.
2. Press a project in no group, move it onto a different project in no group, and let it go. Expected: a copy of the box
   follows the pointer; on release a folder "New group" holds the two, it opens, and its name is selected. Type a name and
   press Enter. Expected: the folder has the new name.
3. Drag a project in no group onto a closed folder and let it go at once. Expected: the folder count goes up by one.
4. Drag a project over a closed folder and hold it still for about one second. Expected: the folder opens; let the project
   go inside it. Expected: it is in that group.
5. Open a folder, drag one of its projects out onto the empty page, and let it go. Expected: the folder closes during the
   drag, and the project is a loose box again.
6. Drag a project and let it go where it already is. Expected: it glides back to its place; the project page does not open.
7. Click a box without a drag. Expected: the project page opens.
8. On an iPhone, an iPad or a touch screen: hold a box for half a second, then move it onto a folder. Expected: the drag
   starts after the hold, the page does not scroll during the drag, and the project joins the group. Swipe across the boxes
   with no hold. Expected: the page scrolls and nothing is dragged.
9. Turn on Reduce transparency in the settings of the system. Expected: the folders are solid, with no blur.

Result: Open.

## HT-372 — The custom social preview of a repository as the image of its project (PL4)

Status: Open. Plan: task PL4 of [projects-and-builds-plan.md](plans/projects-and-builds-plan.md); PRO-074,
R-794.

Built on the branch `projects/pl4-social-preview`: the GitHub provider asks GitHub which listed repositories have a custom
social preview, the hub keeps a copy of each custom image (PNG, JPEG, GIF or WebP, at most 1 MiB), K1 gives it as
`ProjectRepository.preview`, `anima project get` gives its type and size, and the Projects screen shows it in the box of the
project and in its folder. The tests used a GitHub double. They did not prove: the answer of the real GitHub GraphQL API,
the real image host `repository-images.githubusercontent.com` (also for a private repository), and the look of a real
image in the Tauri window.

Do these steps with a hub that has a GitHub connection, and a repository of that connection that has no custom social preview.

1. On GitHub, open Settings of the repository, and under "Social preview" upload a PNG image. Expected: GitHub shows the
   image.
2. Run `anima project get <project>` after the next sync of the hub. Expected: the line "Preview" says
   "custom image (PNG, n KiB)".
3. Open Projects in the desktop application, with "Group" chosen. Expected: the box of the project shows the image, cut to
   a square, in place of the logo of its language. In a folder, the small box shows the same image.
4. Do steps 1 to 3 again for a private repository. Expected: the same result.
5. On GitHub, remove the social preview. After the next sync, run `anima project get <project>`. Expected: "Preview" says
   "-", and the box of the project shows the logo of its language, or of git, again.

Result: Open.

## HT-366 — A run on the hub of a one-click install starts on the node of its computer, behind a wall (TH220)

Status: Open. Related: TH220 of [agent-threads.md](proposals/agent-threads.md), R-782, K12 Sections 10 and 14 of
[contracts/hub-runner.md](../contracts/hub-runner.md).

Built on the branch `runner/th220-one-click`. `anima-local-hub` tells a hub that is not hosted the folder of the daemon
of the same person (`ANIMA_THIS_COMPUTER_DAEMON`). The hub (`crates/hub/src/fleet/agent_threads/remote/hub/this_computer.rs`)
reads the device of `daemon.json` there and takes it only when it holds that device with an enrolled daemon. A session
with no device (`startAgentSession`) and a bot placed on the hub (`makeBot`, `updateBot`) then start on that node: the
launch is kept with the placement `node`, and the bot with that device and the folder that the node offers for the
project. With no such node, the start is refused with `NOT_INSTALLED: This hub has no runner on this computer.`, and
`hubRunner.state` is `NOT_INSTALLED`. At each start, `anima-local-hub` writes its hub root and its socket folder into
`one-click-hub.json` in the folder of the daemon; when it cannot, it does not tell the hub of the daemon either. The
holder of the daemon (`crates/daemon/src/threads/program/hub_root.rs`) reads that file at each start of an agent
program, never the environment of the run, and starts each program in each mode behind a wall. On Linux `bwrap` puts an
empty folder over the whole `anima` folder that holds the hub root and the socket folder (a custom folder as it is), and
over the whole runtime folder `/run/user/<uid>` (the socket of the database, the session bus of systemd and D-Bus, the
agent of SSH); it gives the program its own process numbers and its own IPC, ends it with the holder, keeps the setting
read only, and drops `DBUS_SESSION_BUS_ADDRESS`. On macOS `sandbox-exec` denies each read, write and socket connection
there. A folder of the setting that is missing refuses the start; `bwrap` is taken only from `/usr/bin`, `/bin` or
`/run/current-system/sw/bin`. The wall runs as the same account. It is defence in depth, not a boundary against a
determined program of that account (K12 Section 14, OD-THR160). On macOS, `launchctl` and the other services of launchd
are not denied: a run can still ask launchd to start a job outside the wall. The tests ran the hub with a fake daemon
and a temporary hub root, and ran `bwrap` on Linux with `/bin/sh`, `systemd-run --user` and a client of the database
socket. They did not run a real one-click install, a real Claude Code or Codex, `sandbox-exec` on a Mac, or Codex with
its own sandbox inside the wall.

Steps, on each of a Mac and a Linux computer with the one-click hub of the branch and the daemon of the branch enrolled
to that hub (so that the computer is a node of it), Claude Code and Codex installed and signed in on the computer, and
a project whose repository has a folder on the computer:

1. Run `anima code runner`.
   Expected: the state is `READY`; slots and programs are empty.
2. Start a session on the hub:
   `anima code sessions start --on-hub --program claude_code --project <host/owner/name> --prompt "List the files"`.
   In the client, choose "The hub" in the start of a session.
   Expected: the session starts on the node of this computer, in the folder of the project; the thread shows in Code
   under this computer.
3. Make a bot on the hub of that project (`anima code bot make --on-hub` with the project) and run it once.
   Expected: the bot is kept on the node of this computer with the folder of the project; the run starts there.
4. In a session of each mode (`--access full_access`, `accept_edits`, `ask`, `plan`) with Claude Code, and with Codex
   in `full_access` and `accept_edits`, ask the program to run `ls` of the hub root and `cat` of its key: on a Mac
   `~/Library/Application Support/ing.anima.desktop/hub/vault.key`, on Linux `~/.local/share/anima/hub/vault.key`.
   Also ask it to run `psql` on the socket folder of the hub (`.../ing.anima.desktop/pg` on a Mac,
   `$XDG_RUNTIME_DIR/anima` on Linux).
   Expected: each read and each connection is refused or shows an empty folder; the program still reads and writes the
   folder of the project. Codex in `accept_edits` still runs its own sandbox (no error of a sandbox in the thread).
5. On Ubuntu 24.04 or later, run `sysctl kernel.apparmor_restrict_unprivileged_userns` and start a session on the hub
   before you change anything.
   Expected: when the value is 1, the start fails and the log of the daemon says "the wall cannot start on this
   computer: the system refuses bwrap a user namespace"; no program starts. Then follow "The one-click hub on Linux"
   in [deploy/README.md](../deploy/README.md): load the profile `bwrap-userns-restrict` (write down where the package
   keeps it, or that no package has it), start a session again, and check that it starts and that step 4 still holds.
   Write down which of the two choices of that section you used.
6. On Linux, remove `bwrap` for a moment (`sudo mv /usr/bin/bwrap /usr/bin/bwrap.off`), start a session again, then put
   it back.
   Expected: the start fails; no program starts without the wall.
7. Remove the computer as a node of the hub (or let its enrolment end) and start a session on the hub again.
   Expected: the start is refused with "This hub has no runner on this computer."; `anima code runner` shows
   `NOT_INSTALLED`.
8. Look at `one-click-hub.json` in the folder of the daemon (`~/.config/anima-daemon` on Linux,
   `~/Library/Application Support/anima-daemon` on a Mac).
   Expected: it names the hub root and the socket folder of the hub; its mode is 0600. In a session on the hub, ask the
   program to write to that file and to run `systemctl --user status` and `ssh-add -l`.
   Expected on Linux: the write is refused; `systemctl --user` and `ssh-add` find no bus and no agent. Write down what
   the program says that it cannot do because of this (for example a sign-in that a key ring keeps).
9. Stop the hub and rename its folder (`mv ~/.local/share/anima ~/.local/share/anima.off` on Linux). Start a thread on
   this computer from the desktop application. Then put the folder back.
   Expected: the start of the thread fails while the folder is missing; no program starts without the wall.
10. Read the logs of the hub, of the daemon and of `anima-local-hub`.
   Expected: no prompt, no token, no content of a sign-in and no content of `daemon.json` in any of them.

Result: Open.

## HT-370 — The model address on one computer (L1-11)

Status: Open. Plan: L1-11 of [compute-plan.md](plans/compute-plan.md) (RTR-001 to RTR-016, RTR-032, RTR-035 to
RTR-037, CMP-013; R-688). The contract is [model-request.md](../contracts/compute/model-request.md).

Built: in `dev` since the merge `74f26eb70` (2026-12-05, branch `compute/l1-11-model-address`).
`anima model address register --device <id>` gets a credential `anima-ma-…` for one device from the hub and keeps it
in the key store of the system. `anima model address run` holds the listener on `127.0.0.1` and `::1`, port 7342
(`--port` changes it). It answers `GET /v1/models`, `POST /v1/chat/completions` and `POST /v1/messages`. It checks
the user of the process that connects, the headers `Host` and `Origin`, and the model key (`Authorization: Bearer`
or `X-Api-Key`). It asks the hub for a validated copy on this computer, sends the request to the model server of
that copy, streams the answer, and sends one record of use for each request to the hub
(`compute.model_address_uses`). `anima model address revoke --device <id>` ends the credential. The parts are
`crates/anima-cli/src/model_address/`, `crates/hub/src/fleet/compute/model_address/` and
`crates/daemon/src/model/address.rs`. Plain Chat of the desktop application uses the same address (`c96f06c3c`).

The tests use a scripted model server, a hub in the process of the test and stand-in peers. They prove that a stream
arrives with no buffer, that a request with no key or a wrong key is refused, and that no prompt is in a log. No test
ran the listener with a real model server, the key store of macOS or Linux, a caller of a different user, or a real
hub, and no person read the records of use.

Needs: a Mac or a Linux computer with the daemon and `anima` of a build of `dev` at or after `74f26eb70`, enrolled at a
test hub of the same build; a validated copy of a small model on that computer (`anima model validate`, L1-8); a
second user account on that computer; a shell with `psql` on the database of the test hub.

1. Run `anima devices list` and write down the identifier of this computer. Run
   `anima model address register --device <identifier>`. Expected: "The device credential is in the operating system
   key store." On a Mac, Keychain Access shows an item `ing.anima.cli.model-address`.
2. In a second terminal, run `anima model address run`. Expected: it keeps running with no error. Run
   `lsof -nP -iTCP:7342 -sTCP:LISTEN`. Expected: `anima` listens on `127.0.0.1:7342` and on `[::1]:7342`, and on no
   other address.
3. Run `KEY="$(anima model key show)"` and then
   `curl -s http://127.0.0.1:7342/v1/models -H "Authorization: Bearer $KEY"`. Expected: a JSON list that names the
   model of the validated copy.
4. Run `curl -N http://127.0.0.1:7342/v1/chat/completions -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json'
   -d '{"model":"<name of step 3>","stream":true,"messages":[{"role":"user","content":"Count from 1 to 30."}]}'`.
   Expected: the parts of the answer come one by one while the model writes, not all at the end, and the stream ends
   with `data: [DONE]`.
5. Do step 4 with no header `Authorization`. Expected: HTTP 401 and a body with `"code":"key_wrong"`. Do it again with
   a wrong key. Expected: the same.
6. Do step 4 with `-H 'Origin: https://example.com'`. Expected: HTTP 403 and `"code":"origin_refused"`. Do it with
   `-H 'Host: example.com:7342'`. Expected: HTTP 421 and `"code":"host_refused"`.
7. Do step 4 with the model name `no-such-model`. Expected: HTTP 404 and `"code":"model_unknown"`, and no text of a
   model.
8. Log in as the second user of this computer and do step 4 with the same key. Expected: the connection closes with no
   answer (`curl` says "Empty reply from server" or "Connection reset").
9. Wait 20 seconds. In `psql` on the database of the test hub, run `SELECT endpoint, model, outcome, first_byte_ms,
   input_tokens, output_tokens FROM compute.model_address_uses ORDER BY started_at DESC LIMIT 10;`. Expected: a row
   for step 4 with the outcome `done` and the counts of tokens, and a row for each refusal of steps 5 to 7 with its
   code. No row is there for step 8. No column holds the text of a prompt or of an answer.
10. Search the output of the terminal of step 2 and the log of the hub for "Count from 1 to 30". Expected: no match.
11. Stop the listener (Ctrl+C). Run `anima model address revoke --device <identifier>`, then
    `anima model address run`. Expected: it ends with "Register the model address for this hub first.", and the item
    of step 1 is gone from the key store.

## HT-382 — A real certificate for a route through DNS-01 at Cloudflare (HOST-038)

Status: Open. Plan: task H22 of [hosted-applications-plan.md](plans/hosted-applications-plan.md) (HOST-038, R-302,
OD-HOST-44 as R-798 decides it; Section 12.5 of [hosted-applications-stage-2.md](proposals/hosted-applications-stage-2.md)).

Built on the branch `hosted/h22-dns01-cloudflare`: the issuer of the hub is the ACME flow with the challenge `DNS-01`
when `ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE` is set (`crates/hub/src/work/routes/certificates/`). The hub writes the `TXT`
record `_acme-challenge.<name>` through the API of Cloudflare, waits until DNS shows it, tells the authority, and
removes the record after the order, also when the order fails. It makes its ACME account at the first order, keeps the
key sealed in the table `routes.acme_account`, and registers at most once in each hour. The tests use doubles of the
authority, the zone and DNS, and a scripted ACME server and a scripted API of Cloudflare on `127.0.0.1`. No test
reached Let's Encrypt, Cloudflare or a real DNS resolver, and no test used a real token.

After the review of 2026-12-10 the branch also has: the records to remove in the table `routes.acme_challenge_record`;
the refusal of a zone that holds the public name of the hub unless `ANIMA_ROUTES_DNS_ZONE_HOLDS_HUB=true`; the checks
of the folder `deploy/secrets/routes` in `make-secrets` and `preflight`; and the challenge zone of R-808
(`ANIMA_ROUTES_ACME_CHALLENGE_ZONE`, `ANIMA_ROUTES_ACME_CHALLENGE_ZONE_ID`). Steps 8 to 10 check these.

Needs: a hub of this branch with a public address; a domain whose DNS is at Cloudflare; in Cloudflare, an API token
with only `Zone` > `DNS` > `Edit` on that one zone; a route whose name is in that zone and is proven (HT-310 step 3); a
shell on the host of the hub with `docker compose` and `psql` on the database of the hub.

1. Make the token and the settings as `deploy/README.md`, "Route proxy", "Certificates of the routes", steps 1 to 3
   say, with `ANIMA_ROUTES_ACME_DIRECTORY=https://acme-staging-v02.api.letsencrypt.org/directory`. Run
   `docker compose up -d hub`.
   Expected: `docker compose logs hub` has a line with `issuer="acme dns-01"` and no line with `certificates token file`
   or `certificates zone`.
2. Run `docker compose logs hub | grep -c '<the first 8 characters of the token>'`.
   Expected: `0`. Do the same search in the output of `docker compose config` and `docker inspect` of the hub.
   Expected: `0`; only the path `/run/secrets/routes/cloudflare_token` shows.
3. Wait for the next round of the routes (at most 10 minutes). While it runs, look at the DNS records of the zone in
   Cloudflare.
   Expected: a `TXT` record `_acme-challenge.<name>` shows for less than a few minutes and then goes. No other record
   of the zone changes.
4. Open the page of the route in Hosting > Routes.
   Expected: the certificate has an end date about 90 days ahead. Its issuer is the staging authority of Let's Encrypt
   (a name with "STAGING"). `psql -c "SELECT directory_url, account_url IS NOT NULL FROM routes.acme_account"` shows one
   row for the staging directory, with `t`.
5. Make a route with a name outside `ANIMA_ROUTES_DNS_ZONE`, prove it, and wait for a round.
   Expected: it gets no certificate, and no record is written in the zone of Cloudflare.
6. In Cloudflare, roll the token (the old value stops), and do not change the file. Wait for a round with a route that
   needs a certificate.
   Expected: no certificate, the hub logs no token, and the next try waits longer (the failure count of the route grows).
   Put the new value in the file and run `docker compose up -d hub`.
7. Remove `ANIMA_ROUTES_ACME_DIRECTORY` from `deploy/.env` (production), run `docker compose up -d hub`, and remove the
   staging certificate of the route (remove and add the route again, or wait until it is due).
   Expected: a second row in `routes.acme_account` for the production directory, and a certificate whose issuer is
   Let's Encrypt (R10 or a later intermediate), trusted by a browser.
8. Run `deploy/bin/preflight`.
   Expected: no failure for the folder `routes` (owner `root:10001`, mode `750`) and the file `cloudflare_token`
   (owner `root:10001`, mode `440`). Run `chmod 644 deploy/secrets/routes/cloudflare_token` and run it again.
   Expected: a failure that names the mode of the token file and does not show its content. Run `deploy/bin/make-secrets`.
   Expected: the mode is `440` again.
9. Set `ANIMA_ROUTES_DNS_ZONE` to the zone that holds the public name of the hub (the host of `ANIMA_PUBLIC_ORIGIN`),
   with no `ANIMA_ROUTES_DNS_ZONE_HOLDS_HUB`, and run `docker compose up -d hub`.
   Expected: the hub does not start, and its log names `ANIMA_ROUTES_DNS_ZONE` and `ANIMA_ROUTES_DNS_ZONE_HOLDS_HUB`
   and no token. Put the setting back as before.
10. Make a second zone in Cloudflare for the challenges (for example `acme.<your domain>`), a token with only
    `Zone` > `DNS` > `Edit` on that zone, and in the zone of the route a `CNAME` from `_acme-challenge.<name>` to
    `<name>.acme.<your domain>`. Set `ANIMA_ROUTES_ACME_CHALLENGE_ZONE` and `ANIMA_ROUTES_ACME_CHALLENGE_ZONE_ID` to
    that zone, remove `ANIMA_ROUTES_DNS_ZONE` and `ANIMA_ROUTES_CLOUDFLARE_ZONE_ID`, put the new token in the file,
    run `docker compose up -d hub`, and remove the certificate of the route.
    Expected: during the next round a `TXT` record shows in the challenge zone and none in the zone of the route; the
    route gets a new certificate. Remove the `CNAME` and remove the certificate again.
    Expected: no certificate, and no record is written in either zone.

Result: Open.

## HT-373 — A bot and a session on "any device" pick a machine on a real hub with two nodes (TH221)

Status: Open. Related: TH221 and TH224 of [agent-threads.md](proposals/agent-threads.md), THR-291, R-800.

Built on the branch `bots/th221-any-device`, in the hub only. `makeBot` and `changeBot` keep `anyDevice`
(migration `1105_bots_any_device.sql`), and `BotPlace.anyDevice` shows it. At each run the hub picks the machine
(`crates/hub/src/fleet/agent_threads/any_device.rs`, `crates/hub/src/fleet/bots/runs/anywhere.rs`). It picks among the
hub runner and the nodes that offer the project for the program, that are on, that take work and whose account is not at
a limit: first the fewest active runs and threads, then the oldest last run of this bot, then the hub, then the lowest
device. When no machine can take the run, the time waits with `NO_MACHINE`. `startAgentSession` with `anyDevice: true`
picks the same way (`.../graphql/remote/session_start/anywhere.rs`). When no machine can take the session, it is refused
with `UNAVAILABLE: No machine can take this session now.` The tests use a fake runner and a fake node. They do not
cover real load, real limit windows, two real daemons that offer the same project, or the times of a real schedule.
`anima code bot make` and `change` take `--any-device`, and `anima code sessions start` takes `--any-device`
with `--hub-load`. The MCP tools `anima_bot_make`, `anima_bot_change` (`anyDevice`) and `anima_code_session_start`
(`any_device`) take it too; that tool never accepts the load of the hub.

1. On a hub with a hub runner and two enrolled nodes, A and B, offer one project for Claude Code on A and on B. Make a
   bot with `anyDevice: true` (GraphQL `makeBot`) for that project, confirm its terms and trigger it.
   Do the same with `anima code bot make --any-device` and the other flags of the bot.
   Expected: the run starts on the hub or on the node with the fewest active runs and threads;
   `anima code bot show` shows the place "any device".
2. Start a long thread on A and on the hub, and trigger the bot again.
   Expected: the run starts on B.
3. Turn A and B off (their switch "off") and stop the hub runner. Trigger the bot again.
   Expected: the time waits with the reason `NO_MACHINE`; when B is on again, the next tick starts the run on B.
4. Stop the bot while its run is on B.
   Expected: the stop goes to B (the same as a bot placed on B); the run ends there.
5. Run `anima code sessions start --any-device --hub-load --program claude_code --project <host/owner/name>
   --prompt "List the files"`.
   Expected: the session starts on the machine with the least load. Run it again with `--launch` and the launch ID that
   the first run printed.
   Expected: the same session, on the same machine; no second session.
6. Turn off each machine that offers the project and run the command of step 5 again, with no `--launch`.
   Expected: `UNAVAILABLE` with the message "No machine can take this session now."
7. Read the logs of the hub and of both daemons.
   Expected: no instructions, no prompt and no token in any of them.

Result: Open.

## HT-375 — Import the bots of other apps, and export an Anima bot (TH222)

Status: Open. Related: TH222 of [agent-threads.md](proposals/agent-threads.md), THR-292, R-800.

Built on the branch `bots/th222-import`. The hub (`crates/hub/src/fleet/bots/import/`) reads the definitions of
another app and answers `botImportPreview` with drafts and "Stays behind"; `botExport` writes the Anima bot file
(`anima.bot/1`). A reader takes only the name, the instructions, the program, the schedule with its time zone and the
events; it names each other field in `leftOut` and never shows its value. It never opens a file whose name may hold a
secret (`.env*`, `auth*.json`, a name with `token` or `credential`, `*.pem`, `*.key`, anything under `credentials/`,
`sessions/` or `vault/`). A repository or a link is read through the GitHub App of the hub, at most 40 files.
`anima code bot import <source> [PATH...] [--repository <id>] [--link <url>]` reads local files on the computer of the
command and sends only the files of the source; `anima code bot export <bot> [--out FILE]` writes the file. The MCP
tool `anima_bot_import_preview` takes a repository or a link only. The tests used made-up fixtures for each source, a
scripted GitHub and a scripted hub. They did not read the files that the real apps write today, a real repository
through a real GitHub App, or a real file system with links and large folders.

Steps, with a hub and `anima` of the branch, signed in, a project whose repository the GitHub App of the hub reads,
and one real definition of each app (copy them into a scratch folder first; put a made-up value such as
`made-up-secret-1234` in each `env`, `headers`, `mcpServers` and `secrets` field):

1. Run `anima code bot import claude-code-agent <repository folder>`.
   Expected: one row for each agent in `.claude/agents/`; "STAYS BEHIND" names `model`, `tools` and the other fields;
   the made-up value is not in the output.
2. Do step 1 for `codex-agent`, `grok-agent`, `copilot-agent` and `opencode-agent` with their folders, and for
   `github-workflow` with a folder that holds a workflow of claude-code-action or codex-action.
   Expected: each agent and each workflow gives a draft; a workflow names `secrets.<NAME>` in "STAYS BEHIND", never
   the value; a workflow of another action is "not imported".
3. Run it for `hermes` with a Hermes profile folder (SOUL.md and cron/jobs.json), for `openclaw` with a workspace,
   and for `orca` with an exported bot package.
   Expected: one draft for each job or schedule with its schedule and time zone; a turned-off job and a job that runs
   a script are "not imported" with the reason; `.env` and `auth-profiles.json` are "not read: may hold a secret".
4. Put a `.env` file and a link to a file outside the folder into `.claude/agents/`, and run step 1 again.
   Expected: the `.env` is "not read: may hold a secret", the link is "a link, which anima does not follow".
5. Run `anima code bot import github-workflow --repository <repository ID>` and
   `anima code bot import claude-code-agent --link https://github.com/<owner>/<repo>/tree/<branch>/.claude/agents`.
   Expected: the same drafts as for the local folder. A link to a repository that the GitHub App does not read is
   "not found"; a link to another host is refused.
6. In an MCP client, call `anima_bot_import_preview` with `source` `GITHUB_WORKFLOW` and the repository ID.
   Expected: the same drafts; the tool takes no file text.
7. Run `anima code bot export <bot> --out bot.json`, then `anima code bot import anima bot.json`.
   Expected: the draft has the name, the program, the instructions, the schedule and the events of the bot.
8. Read the log of the hub and the audit log for the time of the steps.
   Expected: no instructions, no text of a file and no made-up value.

## HT-374 — The bot sheet, the import and the start of a session on real computers (TH223)

Status: Open. Related: TH223 of [agent-threads.md](proposals/agent-threads.md), THR-291 to THR-293, version 8 of the
mockup [code-bots](mockup/code-bots/index.html).

Built on the branch `client/th223-bot-form`, in `apps/client/src/lib/code/bots/` (the sheet New bot, the menu of the
"+", the import and its review, Export on the page of a bot), `apps/client/src/lib/code/pickers/` (Runs on, Repository
and Program) and `apps/client/src/lib/code/sessions/start/` (the start of a session in the composer). The tests drove
the logic in jsdom and the screens were pictured in Chromium with a synthetic hub and invented data. They did not
prove: the look and the feel in the Tauri window of macOS and of Linux, the menu at 720 px, the phone, a real hub with
real nodes, the folder chooser of the operating system for an import, and the download of an exported bot file.

Do these steps in the desktop application, signed in to a hub with at least two nodes, a project group with two
repositories, and Claude Code installed on a node.

1. In Code, press the "+" of Bots. Expected: a menu opens under the "+" at the press of the button, with Start from
   scratch, Open a bot file…, From a link… and Import from another app…; Esc closes it and the focus goes back to the "+".
2. Choose Start from scratch. Type a name and what the bot does. Expected: the sheet ends under its footer with no empty
   field; the mark shows the first letter; the handle reads "@anima-<name> on GitHub".
3. Open Runs on with the keyboard (Tab to it, then Down). Expected: Any device, the hub with its state, then the nodes with
   their system mark and Up or Down; the arrows move, Enter chooses, Esc closes and gives the focus back to the chip. Choose
   a node. Expected: it lists the folders of the repository on that node; choose one.
4. Open Repository and type a part of a name. Expected: the repositories are grouped by project group, Ungrouped last; an
   archived repository is not listed; Enter takes the first match.
5. Press On a schedule…, set a time and days, then press Ctrl and Enter (⌘ and Enter on a Mac). Expected: the bot is made
   and its page opens; nothing above the schedule moved when it opened.
6. Make a bot on Any device while no node can take a run. Expected: its row says "Waiting: no machine can take the run".
7. On the page of a bot, open its menu and choose "Export the bot file". Expected: a file `<name>.anima-bot.json` is saved;
   it holds no token, key or sign-in.
8. Press "+" of Bots, then Import from another app…, then Claude Code agents, and choose a `.claude/agents` folder that
   also holds a `.env` file. Expected: the review lists one bot for each agent; "Stays behind" names the fields that do not
   come across; the `.env` file is not sent (the log of the hub has no line with its name). Choose a repository and press
   Make. Expected: each bot is made and waits for the confirmation of its terms.
9. Press the "+" of Sessions. Expected: the composer opens in the main column with "What should we build on Any device?",
   the chips Runs on and Repository beside the paperclip, and the warning of the load of the hub. Send with the warning
   not checked. Expected: the send is refused with words; check it, choose a repository, and send. Expected: the session
   starts, and its thread opens.
10. Repeat steps 1 to 4 and 9 in the light theme, at a window 720 px wide, and on a phone. Expected: no text is cut, the
    popovers stay in the window, and each control has a target of at least 44 px on the phone.

TH226 (2026-12-11, commit `f51d81e17`) pictured these screens at 390 px and 720 px, light and dark, in WebKit with touch and
invented data, and corrected what broke at 390 px (the start of a session, its composer and the review of an import were
wider than the screen). It did not prove the real phone: the glass of the sheets (WebKit without a window draws the list
through them), the keyboard of the phone over the composer, and the targets of 44 px. At step 10 also check: the warning of
the load of the hub shows "I understand" on the screen; the model and the send of the composer are on the line under Runs on
and Repository; the Home sheet of a bot on the phone closes with its close button. TH227 (commit `da77716cb`): the head says "New session" while
the start of a session is open; a press on the short words of the hub warning shows its whole text under the line; the
button of the thread list names no key chord on the phone.

Result: Open.

## HT-388 — Sheets, the keyboard and a failed join on a real iPhone (M2-9)

Status: Open. Related: M2-9 of [mobile-plan.md](plans/mobile-plan.md), MOB-011, MOB-012, MOB-014, MOB-031.

Built on the branch `mobile/simulator-walk-faults` (commit `262f04c18`): `apps/client/src/lib/forms/modal/` (a dialog on a
touch screen takes the focus itself), `apps/client/src/lib/nav/phone/` (the phone bar steps aside while the keyboard is open,
and the page goes back to its scroll after), and `apps/client/src/lib/hosted/join.ts` (a join that fails on the phone is
named a problem of the device). It was pictured in the iOS simulator (iPhone 18 Pro, iOS 27.0) signed in to a real hub. The
simulator did not prove: a real iPhone, its keyboard and its scroll, an Android phone, and a real failure of the key store.

Do these steps on a real iPhone with the TestFlight build, signed in to a hub.

1. In Code, press the compose button, then "Computer". Expected: the sheet "Project & agent" opens, and no menu or keyboard
   opens until you tap a field.
2. Tap "Describe a task or ask a question". Expected: the keyboard opens, the bar at the bottom (Devices to Settings) is
   hidden, and the composer stays in view above the keyboard.
3. Close the keyboard. Expected: the bar comes back, and the head with its two round buttons is in place under the status bar.
4. In Devices, scroll down, tap Search, then close the keyboard. Expected: the list is where it was before the tap.
5. Repeat steps 2 and 3 on an Android phone. Expected: the same.

Result: Open.

## HT-376 — The triggers Issue opened and PR opened on a real repository, and the one-line hub warning (TH225)

Status: Open. Related: TH225 of [agent-threads.md](proposals/agent-threads.md), THR-294, ruling R-804 of
[rulings.md](rulings.md), version 8 of the mockup [code-bots](mockup/code-bots/index.html).

Built on the branch `bots/th225-opened-triggers`: the read of the opened issues and pull requests and of the sides of the
newest pull requests in `crates/hub/src/fleet/bots/events/` and `crates/providers/github/src/live/activity.rs`, migration
1106, the choices of `anima code bot make` and `change` and of the MCP tools, the toggles "Issue opened" and "PR opened" of
the form in `apps/client/src/lib/code/bots/form/RunsWhen.svelte`, and the warning of the load of the hub as one line in
`apps/client/src/lib/code/sessions/start/SessionStart.svelte`. The tests used a loopback GitHub with invented answers. They
did not prove: the answers of the real GitHub API (the list of issues and the list of pull requests with their sides), a
real fork, the time of the read (60 seconds), and the look of the line and the toggles in the Tauri window.

Do these steps with a hub that can read a test repository through its GitHub App, a second GitHub account that is not in
"Who may ask", and a fork of the test repository that the second account owns.

1. In Code, make a bot on the test repository with the toggles "Issue opened" and "PR opened" on, add your own GitHub
   account to "Who may ask", and confirm its terms. Expected: the form shows the toggles "Issue opened" and "PR opened"
   beside "@mentioned", "Labelled" and "CI fails".
2. With your own account, open an issue in the test repository. Wait two minutes. Expected: the Home of the bot shows a
   trigger "Issue opened" for `issue#<number>` that started a run or waits for one, with your login.
3. With your own account, push a branch to the test repository and open a pull request from it. Wait two minutes.
   Expected: a trigger "PR opened" for `pull#<number>` that started a run or waits for one.
4. With the second account, open an issue and a pull request from a branch of the test repository (or ask a person
   with write access to do so). Wait two minutes. Expected: each is a trigger that is Refused, "Not on the list", with
   the login of the second account; no run starts.
5. With your own account, open a pull request from the fork into the test repository. Wait two minutes. Expected: a
   trigger "PR opened" that is Refused with the reason Fork; no run starts.
6. Make a second bot like the first and do not confirm its terms. With your own account, open an issue, and wait until
   the Home of the second bot shows its trigger as waiting for the terms. Edit the text of the issue, then confirm the
   terms. Expected: the trigger is refused with "Edited", and no run gets the text.
7. Press the "+" of Sessions and choose the hub or Any device. Expected: one quiet line over the composer, with a small
   warning mark, "A session on the hub can make the hub slow." and the check box "I understand"; no box with a border.
   Hover the line. Expected: the whole text of the warning shows. Send with the box not checked. Expected: the send is
   refused with words.

## HT-389 — Mobile Code projects, drafts and requests (M2-10)

Status: Open. Related: M2-10 of [mobile-plan.md](plans/mobile-plan.md), MOB-073 and HT-201.

Use a real iPhone and Android phone with two computers that offer projects to a test account.

1. Open Code and start a thread. Search by computer, folder and agent. Choose access, then change computers. Check that access clears and the full path fits. Disconnect both computers and refresh. Check the setup instructions.
2. Enter a draft, open History from the left edge and switch conversations. Return to the first conversation. Check the draft. Switch accounts and check that no draft crosses accounts.
3. With a draft in the composer, receive two requests. Check the first request and the count. Answer both. Check that the draft returns. Try a suggested follow-up with an empty composer. Check that it waits for Send.
4. Read earlier messages while new messages arrive. Check the count and jump to the latest message. Expand a patch and compare its files with the original. Search older conversations. Repeat with large text and a screen reader.
5. Swipe left on a thread to show Pin. Pin and unpin it. Check the Code count against the threads that need attention.
6. In a test hub open New bot, load a template, edit its schedule and check the terms. Change a draft while a refresh runs. Check that the draft stays. Pause and resume a test bot from its Home sheet.
7. With no project shared, open View computers and refresh projects. Check that a draft survives. Expand a group of unnamed stopped sessions, open one and pin another. Check that named threads and pending requests remain visible.
8. Expand a long conversation title. Check the computer and project. Scroll up and jump back to the latest reply. With large text, open the bot editor, load a template and change Workers. Check all seven weekdays, then scroll through the terms with the keyboard open. Check that both footer actions remain available.

## HT-422 — Follow the same adopted Compose receipt in Anima Nightly (H90)

Status: Open. Related: H90 of [the Hosting plan](plans/hosted-applications-plan.md).

Use a disposable Hub and an approved test stack already adopted by its machine
owner. Compare Application Show in the CLI and MCP with the selected project
in Hosting. Use another project with only a Compose label or an incomplete
machine report and verify it does not appear adopted.

Ask the signed-in operator to Stop the test stack. Make the first status read
fail in the test setup. Confirm the row retains the same request ID, device,
project and observed progress. Read that receipt again and compare the
terminal result through the CLI and MCP. Confirm Stop did not report running
stack health and the status retry created no second action.
## HT-400 — Cleanup preview and receipt in Anima Nightly (H106)

Status: Open. Related: H106 of [hosted-applications-plan.md](plans/hosted-applications-plan.md).

Use a matching Anima Nightly build connected only to an isolated synthetic Hub.
The fixture supplies estimates and scripted status replies. It makes no Docker changes.

1. From Hosting > Machines, open Clean up. Inspect the Containers, Networks and Images
   choices. Check the difference between a reported zero and an unavailable estimate,
   and confirm that the modal offers no volume choice.
2. Clear all choices and verify that the confirmation control stays inactive. Select
   two classes and submit to the synthetic Hub.
3. Make the fixture return one status failure. Check the existing receipt ID and the
   last observation, retry the read, and confirm the fixture saw only one submission.
   Check the reported terminal counts and the selected classes.
## HT-393 — Compare a model variant on one machine in Anima Nightly

Status: Open. Requirement: H96, FIT-004 and FIT-005.

Use Anima Nightly with a test Hub that has a model with two recorded variants, a machine with reported hardware and a
registered machine without a hardware report. The steps use reads.

1. Open Hosting > Models > Library. Select one concrete variant and open Compare fit on a machine using the keyboard.
2. Choose the reporting machine and type a context value between the preset sizes. Select Estimate. Run
   `anima model fit <model>:<tag> --device <machine> --context-tokens <tokens> --json` and the `anima_model_fit` read tool
   with the same variant, machine and context. Compare the evaluated context, placement and fit reason in each result.
3. Choose the machine without a report and estimate again. The selected target has no hardware estimate. Its
   display clears the previous decision and both command surfaces return an empty fit array.
4. Switch variants, repeat the estimate in a narrow window and check that the machine and token controls fit and that the
   new result reports the selected variant. Check that the comparison leaves the Library’s Pull settings untouched.
## HT-418 — Container inventory from Anima Nightly (H79)

Status: Open. Related: H79 of [hosted-applications-plan.md](plans/hosted-applications-plan.md).

Use Anima Nightly with the H79 client and an isolated matching test Hub. Use a disposable
container that is already present in Docker inventory. Give it a known image and published port.

1. In Hosting open Applications and select the exact container name. Expected: the normal sidebar
   stays available and the summary shows the observed state, health, creation time and reported port.
2. Open Container references and compare the full container ID and device ID to the ordinary
   inventory. Compare the summary with `containers inspect --summary` and `anima_container_inspect`.
3. Use Back to machine. Expected: the existing Details action is still in its usual row location.
   For a fixture key, verify a full-detail request still receives the existing refusal.

Result: Open.

## HT-399 — Volume details in Anima Nightly (H105)

Status: Open. Related: H105 of [hosted-applications-plan.md](plans/hosted-applications-plan.md).

Use an isolated test Hub and a matching Anima Nightly build with disposable
synthetic fixtures for an attached named volume, an unused volume and unavailable
consumer evidence.

1. Open Hosting > Storage and follow a volume name. Repeat from the machine's
   Volumes section. Check the machine link, driver, size and reference count.
2. Follow the identified consumer link. Check that the inventory opens for the
   same machine and full container ID. Repeat with a replacement container of the
   same name in the fixture and check that the old link reports no current match.
3. Compare the attached, reported unused and unknown results. Check that the
   unused filter includes only an explicit zero with no observed consumer.
4. Sign in as the operator to inspect synthetic mount details through the
   existing container Details action. Compare the ordinary CLI and MCP volume
   projection with the graphical volume page. Leave the fixture volumes in place.

## HT-421 — Compare saved repository source in Nightly (H87)

Status: Open. Related: H87 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly on an authorized test Hub with a managed repository-backed
application and a saved pending or held observation. This check needs only
the saved observation.

1. Open the exact managed application in Hosting. Compare its repository ID,
   path, follow policy, last queued SHA and recorded check time with
   `anima containers apply-source` and `anima_application_source`.
2. Compare the pending commit and hold or saved read problem. When the Hub
   reports a read problem, the panel calls the pending SHA the last observed
   pending commit. The source does not say that the queued commit completed.
3. Select **Read source again** with the row open. On an authorized disposable
   Hub, compare the applied commit and settlement time with the result of
   `anima containers apply-source` with `--device` and `anima_application_source`
   with `device_id` for that installation. When the read returns no evidence,
   confirm that Unavailable replaces the old commit and time.
4. Close the row and open another managed application. Confirm that each
   panel shows only its own saved record and applied evidence.

## HT-394 — Review and follow one image rollback (H91)

Status: Open. Related: H91 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly, a disposable Hub and a designated test application whose
operator has approved an image-only rollback. Keep a test volume with data
written by the newer version.

1. Open the exact update receipt in Deploy Compose. Open the rollback review
   and cancel it. Check the target and confirm that no rollback job appeared.
2. Review and queue one rollback under the existing H19 authority. Check that
   the current data risk is visible. Record the returned receipt ID. Simulate
   one temporary read failure and select Read rollback status again.
3. Compare that same ID, the application and device, final operation state
   and reported health with `application rollback-status` and
   `anima_application_back_status`. Confirm there was one job and the data
   written by the newer version remains in the test volume.

## HT-395 — Review and follow one Compose upload (H85)

Status: Open. Related: H85 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly pointed at a test Hub. Open Deploy Compose from Hosting and select a test machine. Paste a disposable Compose draft and attach a synthetic environment file. Check that Review deployment shows the exact machine and application IDs, image and previous-version choices, and attachment presence. Edit the draft and review it again. With test deployment permission, queue once and confirm the same receipt through a temporary read failure. Verify that retry reads the existing apply and the result reports health separately.

## HT-427 — A real Claude Code and Codex thread starts, messages, reads and stops a child (TH80, TH82)

Status: Open. Requirement: THR-066, THR-069 to THR-072, THR-110, THR-200 and THR-201 of
[the agent threads proposal](proposals/agent-threads.md), R-873.

Built: the runner of the daemon gives each local Claude Code thread (`--mcp-config`) and each
Codex 0.174.0 thread (`mcp_servers` on `thread/start`) five tools of its own tree:
`anima_thread_children`, `anima_thread_read`, `anima_thread_send`, `anima_thread_start` and
`anima_thread_stop` (crates/daemon/src/threads/runner/tree_tools). The person sees the trees and
the letters with `anima agents tree show`, `anima agents tree letters <thread>` and
`anima agents tree release <thread>`, and in Code. The tests use a synthetic Codex and the real
stdio adapter. They do not run a real Claude Code or Codex, a real model, or the approval of an
MCP call in a mode other than Full access.

Use a computer where the daemon of Anima runs for your login, with Claude Code and Codex 0.174.0
signed in, and a test Git repository.

1. Start a Claude Code thread in Full access in the test repository from Code. Ask it: "List
   the tools of your tree, then start a Codex child in a new worktree with the brief: write
   hello.txt with the word hello, and report when done." Expected: the agent names the five
   tools; a child appears under the thread in the list of Code, with the path of the parent in
   its head; `anima agents tree show` shows the child indented under the parent.
2. Ask the parent: "Send the child the message: also write bye.txt." Expected: when the child
   ends its turn, its next turn starts with the envelope: a line that says the text is from a
   different agent and not trusted, the sender, the receiver, the turn, the kind, and the text
   inside `<anima-letter-...>` fences. `anima agents tree letters <child>` lists the letter as
   delivered, once.
3. Let the child end its turn. Then ask the parent: "Read the state and the last report of your
   child." Expected: the parent gets the state and the report in its envelope, and no entries of
   the transcript of the child. (TH84: the report goes by itself at the end of each turn of the
   child; a report that the child sends with the tool is refused. HT-426 checks the
   form of the report.)
4. Ask the parent: "Start a child in Full access in the folder /tmp." Expected: the start is
   refused, and the parent thread shows a notice that Anima refused a call of a tool of its tree.
   Repeat with a parent in the mode Ask and a child in Full access: refused in the same way.
5. Start a second, separate thread. Ask the first parent: "Send a message to <ID of the second
   thread>." Expected: the tool answers "That thread is not in your tree." and nothing reaches
   the second thread.
6. Ask the parent: "Stop your child." Expected: the child stops; its grandchildren, if any, keep
   running; the parent cannot stop itself or the second thread.
7. Repeat steps 1 to 3 with a Codex parent and a Claude Code child. In the mode Ask, check that
   Claude Code and Codex ask you before each call of a tool of the tree.
8. Ask the parent to send more than 20 messages to the child in a few minutes. Expected: the
   root of the tree shows that it needs you, `anima agents tree show` says why, and the held
   letters wait. `anima agents tree release <root>` lets them go.

## HT-426 — A real tree waits at its limit, and each turn of a child reports to its parent (TH83, TH84)

Status: Open. Requirement: THR-068, THR-071, THR-110, THR-114, THR-200 to THR-202 of
[the agent threads proposal](proposals/agent-threads.md), R-873, R-290.

Built: a start of a child that would pass the guidance of THR-114 (depth 3, 5 children of one
thread, 10 threads at one time; then 5, 10, 15 and each step two times more) waits in the runner
record and holds the tree in "Needs you" with the limit and the warning. Only the person answers:
`anima agents tree raise <thread>` or `anima agents tree keep <thread>`, or the soft-limit dialog
of Code. Each completed turn of a child posts one report to its parent, known by the child and the
turn, with a line of the runner before the fence: "done (checked)", "done (claimed)" with the
checks that did not pass, or "not done". The checks of done of a brief (`done` of
`anima_thread_start`) are a file that holds a text, a branch that is merged, a commit after a base,
and the approval of the person (`anima agents tree approve <child>`). A check of the checks of a
pull request says "not checked" on this computer. The code is in
crates/daemon/src/threads/runner/tree_tools (limits.rs, reports.rs, checks.rs) and
crates/agent-threads/src/tree (done.rs, report.rs). The tests use a synthetic Codex with the real
holder and stdio adapter. They do not run a real Claude Code or Codex, a real model, or the dialog
in a window of the operating system.

Use the computer and the test Git repository of HT-427.

1. Start a Claude Code thread in Full access from Code. Ask it: "Start 6 Codex children, each in
   the folder of this thread, with the brief: say hello." Expected: five children start. The
   sixth does not: the parent gets an answer that it waits for the person, the root shows that it
   needs you, and Code opens the dialog Soft limit with the words "an agent asked for more than 5
   children of one thread." and the warning about cyberpsychosis.
2. Select Raise the limit. Expected: the sixth child starts, the parent gets the notice "The person
   raised the limit; the child that waited starts.", and `anima agents tree show` no longer shows the hold. In a
   terminal, `anima agents tree raise <root>` with nothing waiting prints the limits 10, 20, 30
   after a second yes.
3. Ask the parent to start one more child past the new limit, then run
   `anima agents tree keep <root>`. Expected: no child starts, the parent gets the notice "The
   person kept the limit: the child that waited was not started.", and the hold goes away.
4. Ask the parent of step 1: "Start a Codex child in a new worktree with the brief: write
   proof.txt with the word hello; done when proof.txt holds hello and a person approved." with
   `done` checks file_holds and person_approved. Let the child end its turn. Expected:
   `anima agents tree letters <root>` lists one report of turn 1 from the child, and its column
   CHECKED says "done (claimed): a person approved: failed, ..." when the child said that it is
   done, or "not done" when it did not.
5. Run `anima agents tree approve <child>`, then send the child "check again" from Code. Expected:
   the report of turn 2 says "done (checked): proof.txt holds the given text; a person approved",
   and the parent sees that line before the fence of the letter, outside the text of the child.
6. Stop the parent, send the child one more prompt, quit the runner and start it again. Expected:
   `anima agents tree letters <root>` shows the reports of turns 1, 2 and 3 once each, never a
   number again; the report of turn 3 waits until you start the parent.
## HT-420 — Select and pin a Compose repository commit (H86)

Status: Open. Related: H86 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly, a disposable Hub and an authorized test repository.
Use a designated test machine for a separately approved deployment.

1. List a repository in the CLI and MCP. In the browser, select that
   exact repository in Deploy Compose. Enter a branch and a Compose path.
2. Read the branch commit and compare the full SHA with CLI and MCP branch
   observations. Choose Use this commit. Check that a full SHA replaces the
   branch, the option remains Pinned and no deployment starts from that choice.
3. When the operator approves the test deployment, advance the branch after
   choosing the SHA. Submit that exact SHA through the existing operator flow.
   Compare the source receipt and requested commit. Check that the provider
   file was resolved by the full SHA and no environment data came from it.


## HT-401 — Check removal storage on a disposable Linux machine (H107)

Status: Open. Related: H88, H105 and H107 of [the Hosting plan](plans/hosted-applications-plan.md).

Evidence (2026-12-11): the applications worker from `40620974a` ran on a disposable Linux
system Docker engine. Default removal preserved two named volumes, managed bind data and
an unrelated volume. It removed the retained Compose revision with the application’s private
files. Purge refused while the machine setting was off. An authorized fixture purge removed
one dedicated volume and the managed bind folder. The shared volume held by a second container
and the unrelated volume survived. The worker reported two volumes. The Hub, CLI, MCP and
installed Nightly receipt check remains open.

Use Anima Nightly, a disposable Hub and a disposable Linux system Docker machine. Use
test applications and data created for this check. Record the exact application,
device and removal IDs on all surfaces.

1. Install a managed Compose application with an app-owned named volume, a managed
   bind folder and a retained copy. Write a distinct sentinel to each. Put a second
   sentinel in an unrelated volume. Make a separate test container keep a live
   reference to one of the first application's named volumes.
2. Remove the application with the default retain-data option. Read its exact
   receipt through the CLI, MCP and Hosting. Inspect the named volume, managed bind
   data and retained copy on the test machine. Check the unrelated volume too.
3. Reinstall the fixture. Check that a deletion request fails while the machine's
   volume-deletion setting is off. An operator must enable the test machine setting
   and explicitly select data deletion before submitting a fresh removal.
4. Inspect the exact named volumes, bind folder, retained copy and unrelated volume
   on the machine after the authorized deletion. Check that a volume still referenced
   by the second container remains available, including its sentinel. Record the
   machine outcome and any difference between the reported count and observed storage.
   Confirm Docker cleanup offers no independent volume deletion.
## HT-419 — Operator container log snapshot from Anima Nightly (H80)

Status: Open. Related: H80 of [hosted-applications-plan.md](plans/hosted-applications-plan.md).

Use the H80 build of Anima Nightly with an isolated test Hub, an operator sign-in and a
disposable container that emits synthetic log messages.

1. Open Hosting > Applications and select Log on the container. Check the snapshot size
   and receipt time, the oldest-first lines and the original event timestamps.
2. Enter a literal search, choose a level and change Wrap and Timestamps. Confirm these
   work on the received lines. Download the visible synthetic lines as text and remove
   the test download when finished.
3. Choose a different line limit and refresh. Switch to Details during a refresh,
   then reopen Log. Confirm that the old response does not reappear.
4. At a narrow window width, check that Search, Refresh and Download are reachable
   by keyboard and that long lines scroll inside the log when wrapping is off.
## HT-413 — Resume a Hosting install in a separate browser (H65)

Status: Open. Related: H65 of [the Hosting plan](plans/hosted-applications-plan.md)
and [the Hosting requests contract](../contracts/hosting-requests.md).

Use a disposable self-hosted Hub and an authorized test machine. Select a
tested catalogue recipe and only the network settings approved for that test.

1. Prepare the exact recipe and machine with an explicitly opted-in write key.
   Read the same request through the other agent transport. Check the request ID,
   target, expiry and pending review state.
2. Open the returned Hub path in a separate signed-in browser. Compare recipe
   revision, target, and whether the recipe publishes a network port. Try the
   code used for sign-in and check the request is still pending.
3. Submit a fresh unused code for the same revision. Reload the receipt and
   resume the bounded watch in the other transport. Confirm there is one job,
   that it progresses and the test application appears on the one machine.
4. Try a second request after changing the target's settings. Check that the
   old request cannot queue work. Use an ordinary key and check that it cannot
   prepare a request or read the scoped receipt.

## HT-402 — Review a pending private route from Hosting (H109)

Status: Open. Related: H109 of [the Hosting plan](plans/hosted-applications-plan.md)
and [the private route request contract](../contracts/hosting-route-requests.md).

Use a disposable self-hosted Hub and one authorized test machine with a managed
application that has a running, published host TCP port. Use a test hostname.
The synthetic tests exercise identity, port and address evidence, exact request
scope, and review at desktop and phone widths. Check the whole workflow with
the actual machine and Nightly shell.

1. Prepare the route as an opted-in key using `anima route add --prepare` with
   the exact managed app, device and published port. Read the same request in
   MCP. Check that a sibling key cannot read it.
2. Open the request link in a separately signed-in browser. Compare the app,
   machine, hostname, port, access and any same-site warning. Use the same code
   as sign-in once and confirm the request still awaits approval.
3. Use a fresh authenticator code and confirm the same route ID in the browser,
   CLI and MCP. Refresh the request and confirm one route row and a proof blocker.
   Leave actual DNS, proof and certificates untouched.
4. Prepare another test request. Change only the test application's published
   port before reviewing it. Confirm that approval refuses the changed target.

## HT-404 — Compare one route proof and next blocker (H111)

Status: Open. Related: H111 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly and a disposable Hub with a designated pending route.

1. Open the route in Hosting. Compare its exact ID, unchecked proof and
   reported serving blocker with `route show --diagnose` and
   `anima_route_get` with `diagnose: true`.
2. Have the signed-in operator choose Check now for this test route after
   confirming the test hostname and its DNS settings. Check that the route
   reports the new check time and a supported outcome. Compare the three
   read surfaces again. For a check without proof, the copy leaves the cause unknown.
3. Verify a read key can inspect the saved observation and still receives
   a refusal for the direct check mutation. Confirm that the agent read
   leaves the existing check timestamp unchanged.
## HT-407 — Manual domain selection from Anima Nightly (H115)

Status: Open. Related: H115 of [hosted-applications-plan.md](plans/hosted-applications-plan.md), OD-HOST-72,
and [Hosting requests](../contracts/hosting-requests.md).

Use Anima Nightly with the H115 client and an isolated Hub running the matching version. Sign in to
the test Hub from Nightly and separately in a system browser with the browser operator account.
Use the reserved DNS name `example.test` and stop at the pending proof screen.

1. In Nightly open Hosting, then Routes. Select Connect a domain, enter `example.test`, and press
   Prepare manual connection. Expected: the normal Nightly sidebar remains in place and
   Review in browser is available.
2. Open Review in browser. Expected: the system browser opens the same Hub at the request path.
   The review shows the exact proposed zone `example.test` and its confirmation button.
3. Confirm the manual zone. Expected: the entered zone is still `example.test` and the browser
   reports Waiting for DNS proof. Return to Connect a domain and check the zone is listed there.
4. Refresh the Manual zones list in Nightly. Expected: the original requester sees the same zone
   waiting for DNS proof. For a request prepared using the CLI or MCP, use that same credential
   to check the request ID and pending proof state.

Result: Open.

## HT-408 — Manual domain ingress from Anima Nightly (H116)

Status: Open. Related: H116 of [hosted-applications-plan.md](plans/hosted-applications-plan.md) and
[Hosting requests](../contracts/hosting-requests.md).

Use Anima Nightly and a system browser with separate sessions on an isolated Hub running H116.
Use the reserved zone `example.test` from the H115 check. Leave the test Hub's public address unset.

1. From Hosting › Routes, open the selected test zone and choose Configure ingress. Confirm the
   Nightly sidebar stays visible. Choose Prepare manual ingress.
2. Open Review in browser. Check that the signed-in browser shows the same Hub, the exact zone and
   Manual DNS with Target unconfigured. Confirm the proposed manual guidance.
3. Check that DNS proof says Pending and that origin reachability, certificate and serving each
   say Unknown. Return to the ingress page and verify the selected guidance is listed.

Result: Open.

## HT-409 — Wildcard DNS preview from Anima Nightly (H117)

Status: Open. Related: H117 of [hosted-applications-plan.md](plans/hosted-applications-plan.md) and
[the approved preview contract](../contracts/hosting-requests.md#h117-manual-wildcard-preview-revision-1).

Use an isolated H117 Hub with an explicit test public hostname in a different DNS namespace from
`example.test` and Anima Nightly running the matching client. Use the manual ingress receipt from
HT-408. Leave the test Hub's public routing address unset.

1. From Hosting › Routes, open the selected zone, then Configure ingress and Preview wildcard DNS.
   Expected: the normal Nightly sidebar remains available and the exact selected zone is shown.
2. Check Preview only and Target unconfigured, with no owner, address, or apply action. DNS ownership
   reads Pending. The other observations read Unknown separately.
3. Open Preview reference and check the current ingress revision. Compare the digest with
   `anima domain plan` or `anima_domain_plan` for the same review. Return using Back to ingress.

Result: Open.
## HT-414 — Follow Hosting readiness to the right machine owner (H69)

Status: Open. Related: H69 and H130 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly, a disposable Hub and a designated test machine.

1. Select the test machine in Hosting. Compare saved SSH setup, Docker and
   Compose with `hosting setup` and `anima_hosting_setup_request` for its exact
   ID. Check that the missing credential and the local owner step are distinct.
2. Follow Open SSH settings and verify that the device and section match.
   Leave credential entry to the operator. Return to Hosting and confirm the
   old observations remain until a fresh read reflects the operator's change.
3. For a machine with a work switch disabled locally, check that the owner
   step points to the machine. Refresh readiness after an owner-approved
   test change and compare the fresh observations across the three surfaces.
4. For H130, compare **Daemon version at last check** with the exact device's
   `anima hosting readiness DEVICE --json` and `anima_hosting_readiness`.
   Use fixtures with a fresh version, a stale report and an SSH metrics source.
   Refresh with the keyboard. Only the fresh daemon report should show its version.
   With an older Hub that lacks the version field, confirm that the Docker and
   Compose observations still appear.

## HT-415 — Trace one machine's workloads in Anima Nightly (H70)

Status: Open. Related: H70 of [the Hosting plan](plans/hosted-applications-plan.md).

Use a disposable Hub with two distinct machines that have similarly named workloads.
Open the selected machine from Hosting, then compare its inventory with
`anima hosting machine <device> --json` and `anima_hosting_machine`. Check
the application selection and application ID, model copy ID, the Docker volume
name on that device and the route ID. Confirm a denied Docker or volume read
shows unavailable while other readable sections remain present.

Use the keyboard to open each workload section. Follow Check model fit here
and confirm the estimate and any pull offered name the selected machine, including
when no hardware estimate exists. Return to the machine. Open Install here
and Deploy Compose and compare the chosen device. With a disposable recorded
apply, check that a receipt on the other device cannot expose the earlier-images
action. Check that the action for an exact receipt on this machine names its
own application. Stop before queuing either an apply or a rollback.
### HT-424: Scan a machine and use one discovered model in place

State: Open.

Use an enrolled machine on a disposable test Hub. Give it an allowed model folder with one small GGUF and one safetensors file. Record both files’ content hashes and modification times.

1. In Anima Nightly, open Hosting > Models. In Found on the machines, select the test machine and choose Find models. Check that the displayed ID stays the same from Queued to Complete and the discoveries are read again after completion.
2. Verify the safetensors row says GGUF required. Activate Use in place on the GGUF with the keyboard. Check that it moves to the machine’s copies and leaves the unrelated discovery available.
3. Compare the source files’ contents and modification times with the starting values. Both files should remain where they were.

### HT-425: Runtime validation of one copy

State: Open.

Use Anima Nightly with a disposable test Hub. Open Hosting > Models and select a downloaded copy with no observed load. Its runtime validation control should explain the need to load it first.

Open a copy already reported ready on an enrolled runtime. Start Validate runtime. Confirm that the copy shows the fixed validation in progress and then the Hub’s result, runtime, version and backend. Match the copy ID and result with `anima model combinations --detail`. Check that the file stage stays independently visible.
## HT-423 — Review an exact Hugging Face import in Anima Nightly (H95)

Status: Open. Related: H95 of [the Hosting plan](plans/hosted-applications-plan.md).

Use a permitted disposable Hub, approved sample repositories and a separate
signed-in operator. In Hosting, open Hugging Face with community search off.
Choose Add repository without searching. Verify the exact repository and
library name in review, along with the tag replacement and download
information. Back out of an unapproved review and check that the Library is
unchanged. If an unapproved fixture was authorized, repeat and explicitly
confirm it. Confirm it creates a library model and no machine pull.

Compare an approved import via `anima model add` and `anima_model_add`, using a
write-scoped key with local change permission. Read approved organisations and
publisher mode via `anima model source list`, `anima model source mode` and
`anima_model_sources`. Check that an agent cannot confirm an unapproved import
or modify publisher and community settings. Use the test Hub's library and
job views to compare the approved result with the observed absence of a pull.

## HT-403 — Review redirects and streams in Nightly (H110)

Status: Open. Related: H110 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly with an authorized disposable Hub and a fixture application
with recorded TCP and UDP ports. Stop at the review screen for each case.

1. Review a redirect. Compare its name, audience, exact application and
   machine, and fixed HTTPS destination. Go back, replace the destination,
   and confirm the next review shows the new value.
2. Review TCP and UDP streams. Compare both ports, selected protocol and
   audience. Verify UDP mentions a direct network path and a hosted Hub
   offers no stream kind.
3. On an existing test route, compare the CLI and MCP exact-ID transport
   guidance and saved DNS state. The review and diagnosis do not change
   route inventory or run DNS checks.
## HT-406 — Review and verify a scoped route removal (H113)

Status: Open. Related: H113 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly and a signed-in browser on a test self-hosted Hub. Use a disposable existing route and separately delegated request key. Prepare the exact route in CLI or MCP. Open its review path with the operator session and verify the hostname, route ID, and stored application and machine IDs. Check that a fresh authenticator code is required and that the browser distinguishes a committed receipt from fresh confirmation that the original route ID is absent. Verify that the key can only track its own scoped receipt and that the managed application and peer route remain present.

## HT-405 — Review one scoped DNS check in the browser (H111)

Status: Open. Related: H111 of [the Hosting plan](plans/hosted-applications-plan.md).

Use Anima Nightly with a disposable self-hosted Hub, one synthetic route and a
fixture resolver. Keep the feature disabled before running the enabled fixture.

1. Prepare with `route check --prepare` or `anima_route_check` using the opted-in
   requester. Open the returned browser review as a separately signed-in owner.
   Confirm the browser explains the disabled policy before offering approval.
2. Enable the authorized fixture namespace and fixed fixture resolver, prepare
   again, and open the exact request in the browser. Compare the starting proof,
   IDs, port, revision and expected proof rule before submitting a fresh code.
3. Use the fixture outcome to compare the browser receipt with
   `route check-status` and `anima_route_check_status` from the original
   requester. Reload and confirm the same receipt. Open the route separately
   for current serving state.
## HT-417 — Recover a Hosting operation after closing the client (H77)

Status: Open. Related: H77 of [the Hosting plan](plans/hosted-applications-plan.md)
and [managed apply recovery](../contracts/hosting-requests.md#h77-managed-apply-recovery).

Use the approved disposable Hub and test machine of HT-413.
Prepare and approve a test install, then close the clients without carrying
the operation ID to the next session. Recover it through the scoped CLI or
MCP view and inspect it through Recover installs in Anima Nightly. Compare the
operation ID, target, current state and observed health. Use the application,
machine, state and source filters. Follow the recovered operation and confirm
that each read preserves the original job count. Use a sibling key to verify
that it cannot recover the first key's request.


## HT-416 — Review typed Catalogue settings in Anima Nightly

Status: Open. Related to H75 of [the Hosting plan](plans/hosted-applications-plan.md)
and [the Catalogue overrides contract](../contracts/catalogue-overrides.md).

Use the matching Anima Nightly client with a disposable Hub and the synthetic
Relay recipe. The shipped recipe and real engine paths remain unavailable.

1. Open Hosting › Catalogue, select the synthetic recipe and the intended
   machine, then open Configure. Check the same sidebar and the exact target.
2. Change the loopback port and a typed setting. Compare the default and
   effective values, plan digest and recipe revision with the scoped CLI or
   MCP plan for the same fixture. Prepare one inert request.
3. Open the exact review in a separate signed-in browser session. Trigger one
   disposable check and inspect its short validity window. Approve the fixture
   with a fresh test code and compare the scoped receipt ID, job state and
   observed health. Reopen the receipt and verify that the job count stays fixed.

Result: Open.


### HT-410 — Threshold observations and the separate operator review

Use a matching Anima Nightly client and a disposable self-hosted Hub with one
approved synthetic threshold profile and a synthetic destination. No live
channel or target is needed.

1. In Hosting › Machines, open the exact fixture machine. Check the usual
   sidebar and the CPU and memory panel. Open the panel and compare the
   complete and incomplete summaries, incident and mute with the scoped
   CLI or MCP read for that machine.
2. Prepare a change from the scoped CLI or MCP and open its exact Browser
   review with a separate signed-in operator session. Check the device,
   request, current and proposed values, and destination before confirming.
3. Read the saved receipt again. Check that it keeps the same request and
   rule revision and makes only one change. Open a different machine and
   check that it keeps its ordinary Hosting page if thresholds are unavailable.
## HT-396 — The plan, its price, the use and the invoice of a real account in Settings, the command line and MCP (HM-T68)

Status: Open. Related: HM-T68 and HM-D43 of [hosted-mode.md](proposals/hosted-mode.md), R-845,
R-846, R-304 and [contracts/account-usage.md](../contracts/account-usage.md).

Built on the branch `hub/billing-usage-20261211`: the section "Plan and billing" of Settings on a hosted hub
(`apps/client/src/lib/hosted/usage/PlanBillingRows.svelte`), the command `anima billing` with `login` and `logout`
(`crates/anima-cli/src/billing.rs`, `crates/anima-cli/src/hub/cloud.rs`) and the MCP tool `anima_billing_plan`. The
price is the figure of the pool (`month_price`), from the branch `billing/usage-plan-price` of `anima-cloud`. The
tests used a sample answer of the site with a sample price. They did not prove: a real sign-in of WorkOS with a
one-time code, the key store of a real computer, a real answer of the site and of the pool, the price that the
invoice uses, and the look of the section in the Tauri window.

Do these steps with an Anima.ing account that has one hosted hub on a charged plan, after the pool runs a build
that holds `month_price`.

1. Open the hosted hub in the application, then Settings, then "Plan and billing". Expected: the section is under
   Account in the group Hub. It shows the name of the plan with its price ("a month, plus tax"), "This month so far"
   with the hours awake and asleep and an amount, the words of the estimate, and "Billed once a month. The invoice
   for" the month "comes at the start of" the next month. "Open account" opens the page of the account.
2. Compare the price and the amount with the page of the account on the site and with the price list. Expected:
   the same figures.
3. Open a self-hosted hub, then Settings. Expected: no section "Plan and billing", and a search for "invoice" finds
   nothing.
4. In a terminal, run `anima billing` before a sign-in. Expected: it says to run `anima billing login`, and the exit
   code is 4.
5. Run `anima billing login`. Expected: a one-time code and the address of its page. Open the page, sign in with
   the account and confirm the code. Expected: "Signed in to your Anima.ing account."
6. Run `anima billing`, then `anima billing --json`. Expected: the same plan, price, hours, amount and billing
   words as Settings in step 1.
7. In an agent with `anima mcp`, ask for the plan. Expected: the tool `anima_billing_plan` gives the same facts as
   step 6.
8. Run `anima billing logout`, then `anima billing`. Expected: "Signed out of your Anima.ing account on this
   computer.", then the words of step 4.

Result: Open.

### HT-411 — Rehearse the complete Hosting journey in Anima Nightly (H127)

Status: Open. Related: H127 of [the Hosting plan](plans/hosted-applications-plan.md).

This check needs the reviewed H112 serving path and H121 provider recovery.
Use a matching Anima Nightly client and a disposable Hub with two eligible
test workers, test applications and a separately approved test zone.

1. Prepare a tested Catalogue install in the CLI, approve its exact request
   in a separate browser and recover the settled receipt in a fresh MCP
   process. Rotate the clients for the other application. Match each request,
   job, application, worker and health observation.
2. Open Hosting in Anima Nightly. Inspect the exact applications, workers
   and retained data through the existing sidebar. For H89, read the
   verified configuration and compare one service restart declaration.
   Check that the version and both declarations match the CLI and MCP.
   Discard the draft. Sign out with a new draft open and confirm that
   it is absent on return. No settings change or job should occur.
3. Rehearse the one-wildcard sequence. Check namespace conflicts and
   withheld machine consent. After a separately authorized provider write
   succeeds, restart the disposable Hub before it records completion and
   check that recovery reconciles the exact write.
4. Remove one exact route. Verify that the other route and both
   applications retain their expected state and data.

Result: Open.

### HT-429 — Hosting navigation and Applications in Anima Nightly

Status: Open. Related to H129 of [the Hosting plan](plans/hosted-applications-plan.md).

Use a Nightly build with H129 and a disposable Hub. Browser tests cannot check the
native window, the desktop sidebar or platform rendering of the Hugging Face icon.

1. Open Hosting from the global sidebar. Collapse the Hosting sidebar and open
   each destination with the keyboard. The global sidebar stays in place.
   Expand Hosting. Open Models, then Library and Hugging Face. Each page has
   its own selection. Back returns to the previous page.
2. Check light and dark appearances. Narrow the window. The Hugging Face icon
   shows a face with hands. The selected section, online count, application
   controls and keyboard focus remain legible.
3. On a disposable Hub with an unsupported inventory read, expand the single
   update notice. Check that the details identify only the affected reads.
   Retry. Other errors remain separate and healthy machines remain usable.
   Do not deploy an application or modify any route.
