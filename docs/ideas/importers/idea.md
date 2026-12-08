# Importers

- From: the Anima Product Ideas bot, from competitor research, 2026-11-17
- Source: the vault note "Product Ideas from Research" (idea 9) and the private working note "Importers"; for Proxmox VE, the vault note "Ideas from All-in-One" (idea nexterm-11)
- Status: Framed
- Serves: No row names it (gap). Closest: row 4.16 One-click install, first-run flow (inferred). Not confirmed.
- Owner if it becomes work: Open. Candidates: `first-run-setup.md`, `add-this-machine.md`.
- Effort: M (estimate). Recommendation: should (the research verdict, not a decision)

## The idea

Bring in an existing setup from `~/.ssh/config`, a Tailscale or Headscale tailnet, Termius or Termix hosts, Portainer endpoints and Uptime Kuma monitors. Proxmox VE can also be a source: its nodes, virtual machines and LXC containers become devices with no install, with start, stop, shut down and a console.

## Evidence

- Competitor research, checked 2026-11-17 (vault note "Product Ideas from Research"): Termix is for people who leave Termius. Nexterm and ServerOS Panel import hosts or what runs on them. Uptime Kuma holds the monitors that many self-hosters already have. The public pages are not re-checked here, and their dates are not verified.
- Source code read on 2026-11-28 (vault note "Ideas from All-in-One", idea nexterm-11): Nexterm finds the nodes, the virtual machines and the LXC containers of Proxmox VE, starts, stops and shuts them down, and opens a console through `termproxy`. A small interface for each kind of hypervisor holds this code. Source: gnmyt/Nexterm@3056cf289 `server/lib/hypervisors/proxmox.js:1-60`, `server/lib/hypervisors/index.js:1-16` and `server/controllers/pve.js:4-38` (MIT; take the idea). The sweep also names Homebutler and RemotePower for Proxmox VE; their code for it was not read here.

## Overlap check

Files: [plan/ownership.md](../../plan/ownership.md), [plan/register.md](../../plan/register.md) and [deferred.md](../../deferred.md).

- ownership.md: machine profiles are owned by `machine-profiles.md` (REP); no importer concern.
- Machine profiles write an `~/.ssh/config` block (export) but nothing imports.
- register.md and deferred.md: no importer item found. Hits for Portainer in rulings.md R-149 concern a container UI, not an importer.
- Checked on 2026-11-18 against the repository at commit `866f667f`. This is a keyword search, not a full read.
- Checked again on 2026-11-28 against `plan/sweeps` at `fdd28337c`, for Proxmox VE: the hub, the client, the plans and the proposals have no `proxmox`; `pve` is only the name of a test device (`pve-01`). NET-006 of the design specification (a later discovery of devices on a site with mDNS and an ARP scan) finds devices on the network; it does not read a hypervisor. This is a keyword search, not a full read.

## Narrowest version, and when to stop

- Narrowest version: Import hosts from `~/.ssh/config` and a tailnet list into the first-run "Add this machine" flow. Others later.
- Stop if: the first-run flow already gets five machines in under five minutes without it.

## Open questions

- Is the first version ssh config and tailnet only? (yes/no)
- Should the importer read the file on the machine only, with no upload? (yes/no)
- Is Proxmox VE in the first version, or later? (first version or later)

## Reviews

- 2026-11-18: round 1. The bot framed the idea from the research note. The Serves row is not confirmed. The operator has not picked this idea.
- 2026-11-28: round 2. A coding session added Proxmox VE as a source (vault note "Ideas from All-in-One", idea nexterm-11), its evidence, an overlap check and a third question, on a request of the operator that another session relayed. The Serves row is still not confirmed. The operator has not picked this idea.

## Source text

The research note gives this table row (copied from the vault note "Product Ideas from Research"):

> | 9 | Importers: bring in an existing setup from `~/.ssh/config`, a Tailscale or Headscale tailnet, Termius or Termix hosts, Portainer endpoints and Uptime Kuma monitors | M | Not planned |
