---
kind: Proposal
state: Direction decided. R-477 selects Anima OS as an Orchard distribution for iPhones and iPads; R-NEW-orchardpreview keeps the family a preview and approves AOR-024; R-NEW-aarch64build authorizes OR1a; R-NEW-j71btests authorizes the experiments FO1 to FO4 on one J71b; R-NEW-orchardinit approves AOR-005 as changed; no other requirement is approved and no other task or experiment is authorized
evidence: Version 0.7 (2026-12-02): R-NEW-orchardinit (OD-AOR2) keeps Orchard's initrd and approves AOR-005 as changed: `init=` names a start script of the generation that mounts `/run`, `/dev/shm`, `/dev/pts` and `/run/keys` before the generation's `init`, because Orchard's initrd moves only `/dev`, `/proc` and `/sys`. FO1, FO2 and OR8 gain the checks and the pull request. Version 0.6 (2026-12-02): R-NEW-j71btests (OD-AOR8) authorizes FO1 to FO4 on one J71b, in the order FO2, FO1, FO3, FO4, with the roles, the stop rules and the needs of FO4 in Section 5. Version 0.5 (2026-12-02): R-NEW-aarch64build (OD-AOR7) splits OR1. OR1a, an aarch64 build of `anima-daemon` and `anima-link` in CI that is not published and is tested on 16 KiB and 4 KiB pages, goes first and is authorized; OR1b, the release, waits for OD-ROL-8 to be amended. The image builds its own daemon (`os/release/prepare-runtime.sh:10-18`). Version 0.4 (2026-12-02): R-NEW-orchardpreview (OD-AOR1) keeps the family a preview only, records the reasons, and approves AOR-024 (the exit rule, the preview text, the preview-scope review and the `aarch64-linux` preview channel). Version 0.3 (2026-11-29) adds AOR-020 to AOR-023 and OD-AOR10 from the operating systems sweep of 2026-11-29 (the vault note Ideas from Operating Systems); they are not approved. Version 0.2 (2026-11-29). The agent read OrchardLinux/orchard at `2f0a37b8`, OrchardLinux/tools at `b128ea48`, OrchardLinux/omarchy-a at `fefb3233` and OrchardLinux/minimal-linux at `080f81df`, and the release manifests of Omarchy A v0.4.0 and minimal-linux v0.3.3. No Orchard device was connected, so nothing ran on hardware. Orchard's boot contract (`docs/boot-contract.md` at `2f0a37b8`) says that m1n1 does not count boot tries. The Anima facts are from `dev` at `5814c71eb`, which holds the Anima OS redesign (merge `c6314dbe6`) and its Rust controllers in `crates/anima-os-*`.
---

# Proposal: Anima OS on iPhones and iPads (Orchard)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

| Item | Value |
| --- | --- |
| Version | 0.7 |
| Date | 2026-12-02 |
| Status | The header holds the state (PLN-020). R-477 decides the direction; R-NEW-orchardpreview (OD-AOR1) keeps the family a preview; R-NEW-aarch64build (OD-AOR7) authorizes OR1a; R-NEW-j71btests (OD-AOR8) authorizes FO1 to FO4; R-NEW-orchardinit (OD-AOR2) approves AOR-005 as changed. |
| Serves | [Priority 4.16](../plan/priorities.md), the dedicated-machine installation path, as [spare-computer-os.md](spare-computer-os.md) does. This proposal adds no tier and changes no task order. |
| Owner | This proposal owns the Orchard target family of Anima OS: the aarch64 Orchard image, its boot entries, its release format and the hub facts for these devices. [spare-computer-os.md](spare-computer-os.md) keeps the image, the installer, the host state and recovery for every other family. |
| Identifiers | AOR-001 to AOR-024; open decisions OD-AOR1 to OD-AOR10; feasibility experiments FO1 to FO6; proposed tasks OR1a, OR1b and OR2 to OR9 |
| Source | Operator, 2026-11-29 (R-477). The feasibility research of the same day compared Orchard with Anima. |

## 1. Goal and scope

Give an old iPhone or iPad a new purpose as an Anima-managed server. The image is Anima OS, built from the same `os/` source as the x86-64 image. Orchard installs it and starts it. iOS stays on the device and does not change.

The scope is the Apple A7 to A12 devices that [Orchard](https://github.com/OrchardLinux/orchard) can install. Section 1 of [spare-computer-os.md](spare-computer-os.md) does not list this family. R-477 adds the family as a separate proposal. It does not change the selected first-version families of that proposal (OD-AOR1).

This is not "iOS support". The device runs Linux. iOS and the App Store are not part of the product.

The main limit is the boot. Orchard boots tethered. After a power cut, a crash or a plain `reboot`, the device starts iOS again. To start Linux again, a person must put the device in DFU mode with its buttons, and a computer must run `orchard launch` over the cable. Each requirement below accepts this limit and tells the operator about it. No requirement hides it.

Out of scope: cellular, cameras, Touch ID, the GPU desktop of Omarchy A, Apple Silicon Macs, and a change to Orchard's boot chain.

## 2. What Orchard gives

| Fact | Source |
| --- | --- |
| Orchard is a set of GPL-2.0-or-later repositories. The `orchard` host command (Rust) runs on macOS and Linux, x86_64 and aarch64, with no libusb. | [tools README](https://github.com/OrchardLinux/tools/blob/b128ea480e8fa533e53feb9c81543dff1304bc79/README.md) |
| A7 to A11 boards start through checkm8, PongoOS and m1n1. A12 boards need an external usbliter8 board (an RP2350). A5 boards use kDFU or a Raspberry Pi Pico. | `methods.toml`, `docs/compatibility.md` |
| One board is "supported": iPad 6 Wi-Fi (J71b, iPad7,5). The other boards are "experimental". Testers report Wi-Fi, charging and sleep on about ten boards. No board has cellular, cameras or Touch ID. | [compatibility.md](https://github.com/OrchardLinux/orchard/blob/2f0a37b8a29e6c9f30c6a630fe4055ee3aa4dc5d/docs/compatibility.md) |
| The install splits the APFS container, keeps iOS, and adds one FAT32 XBOOTLDR boot partition (1 GiB or more) and one root partition for each system. Entries are Boot Loader Specification Type #1. m1n1 reads them. `loader.conf` holds the default. | [boot-contract.md](https://github.com/OrchardLinux/orchard/blob/2f0a37b8a29e6c9f30c6a630fe4055ee3aa4dc5d/docs/boot-contract.md) |
| The kernel, the DTBs, the modules and the initrd belong to Orchard. A system installs them only from Orchard's platform layer, through the package `linux-orchard-PLATFORM`. Orchard's initrd mounts `root=PARTUUID=` and starts `/sbin/init` or `init=`. | boot-contract.md, "Kernel, DTBs and modules" |
| A distribution is a root image and manifests that Orchard's producers make (`orchard.image.root_image`, `orchard.image.publish`). The commands and files of this contract are stable. | [distribution-contract.md](https://github.com/OrchardLinux/orchard/blob/2f0a37b8a29e6c9f30c6a630fe4055ee3aa4dc5d/docs/distribution-contract.md) |
| A plain reboot resets the SoC, and the device starts iOS. A kexec warm restart (Linux to Linux) ran more than 20 times on one iPad 5 (J71t). It is not on `main`. m1n1's autoboot of the default entry has unit tests only. | [fast-restart.md](https://github.com/OrchardLinux/orchard/blob/2f0a37b8a29e6c9f30c6a630fe4055ee3aa4dc5d/docs/bring-up/fast-restart.md), boot-contract.md |
| The 64-bit kernels have no `CONFIG_VETH`, `CONFIG_BRIDGE`, `CONFIG_CGROUP_BPF`, `CONFIG_BTRFS_FS` or `CONFIG_WIREGUARD`. They have `CONFIG_EXT4_FS`, `CONFIG_DM_CRYPT`, `CONFIG_KEXEC`, `CONFIG_ZRAM`, `CONFIG_TUN` and `CONFIG_OVERLAY_FS`. | `kernel/configs/apple-16k/config` lines 206, 1328, 2024, 2046, 6367 |
| A9 and later chips use 16 KiB pages (`apple-16k`). A7 and A8 use 4 KiB pages (`apple-4k`). RAM is 1 GB to 4 GB. Wi-Fi is the only network. A USB NCM link goes only to the computer at the end of the cable. | compatibility.md, "Chips" |

## 3. What Anima has now

| Area | Now | Gap |
| --- | --- | --- |
| Image | `os/flake.nix` builds `x86_64-linux` only, NixOS 26.05 | An aarch64 Orchard profile |
| Boot entries | `crates/anima-os-update/src/boot.rs:28-54` copies the kernel and initrd to `/boot/EFI/anima/<hash>/` and writes BLS Type #1 entries with `init=`. `select` (`boot.rs:56-63`) writes `loader.conf` and then runs `bootctl set-default` | There are no EFI variables, so `bootctl` cannot run. Orchard's entries need `devicetree` and `root=PARTUUID=`, and their files go under `/<token>/<version>/` on XBOOTLDR |
| Fallback | The staged entry is `anima-candidate+2.conf` (`boot.rs:99`). systemd-boot counts two tries and then starts the previous entry. After a good start, `systemd-bless-boot good` marks the entry (`crates/anima-os-update/src/update.rs:87-89`, `os/modules/runtime.nix:66`) | m1n1 does not count tries. It starts an entry with `+tries` in its name as if the entry had no counter. A bad generation starts again at each launch until a person selects a different entry (AOR-019) |
| Update feed | `crates/anima-os-update/src/feed.rs:7-8` names the `x86_64-linux` channel. `feed.rs:34` refuses a release for a different architecture | An `aarch64-linux` channel for the Orchard family |
| Installer | Calamares gives the reviewed disks to `crates/anima-os-install`. It needs a live UEFI environment (`src/linux/install.rs:33`) and makes an ESP and a Btrfs partition (`install.rs:165-177`). The pairing session of AOS-004 follows | Orchard's host installer makes the partitions. The Orchard family does not use `anima-os-install` |
| Other controllers | `anima-osd`, `anima-os-storage`, `anima-os-maintenance`, `anima-os-execution`, `anima-os-session` and `anima-applications` (the table of owners in `os/README.md`). `git grep target_arch` over them finds no code for one architecture | `aarch64-linux` builds in the image, tested on 16 KiB pages (AOR-014) |
| Storage | Btrfs subvolumes (AOS-006) | ext4 only, until the kernel has Btrfs |
| Daemon release | `linux-x86_64` and `darwin-universal` only; `deploy/bin/anima-install` refuses other machines | `linux-aarch64` builds of `anima-daemon` and `anima-link`: built and tested in CI by OR1a for the image and FO4, and published by OR1b only after OD-ROL-8 is amended |
| Hosted applications | Docker deployments in `anima-applications` | No bridge networking in the kernel |
| Allocator and page size | No jemalloc or mimalloc in any `Cargo.toml`. `anima-link` is Go | Test on 16 KiB pages |

## 4. Proposed requirements

These requirements are proposed. None is approved (PLN-007), except AOR-024 (R-NEW-orchardpreview) and AOR-005 (R-NEW-orchardinit).

| ID | Proposed requirement | Source / acceptance |
| --- | --- | --- |
| AOR-001 | The Orchard image must come from the `os/` modules of the x86-64 image, with one aarch64 Orchard profile. There must be no second OS source. | R-477; FO1 |
| AOR-002 | The image must use Orchard's platform layer unchanged: kernel, DTBs, modules and initrd. A Nix derivation must fix the layer by the sha256 of its Orchard release. Anima must not carry kernel patches or kernel options of its own. | Orchard boot contract; FO1 |
| AOR-003 | A missing kernel option must go to Orchard as a pull request. The image must not use the option before an Orchard release has it. | AOR-002; OR8 |
| AOR-004 | Each NixOS generation that can boot must have one BLS Type #1 entry on the XBOOTLDR partition, in the form that Orchard's `boot-entries` writes. The active generation must be the default in `loader.conf` after it passes its health check (AOR-019). The last good generation must keep its entry. | AOS-015; FO3 |
| AOR-005 | Approved as changed (R-NEW-orchardinit, OD-AOR2). The image must start through Orchard's initrd. The entry of each generation names `init=` with a start script of that generation. The script mounts `/run` (a tmpfs), `/dev/shm`, `/dev/pts` and `/run/keys` as NixOS's stage 1 would, each only when it is not mounted yet, and then runs the generation's `init`. The Orchard profile uses NixOS's scripted stage 2: no `system.etc.overlay` and nothing else that needs NixOS's systemd stage 1. The root partition holds `/nix` and the state of AOS-005; no other file system is needed at boot. The reason: Orchard's initrd moves only `/dev`, `/proc` and `/sys` to the root (OrchardLinux/orchard@2f0a37b8 `boot/initramfs/root/init:133-136`); NixOS's stage 2 mounts its special file systems only when `/proc/1` is missing (NixOS/nixpkgs@02c2b5b48 `nixos/modules/system/boot/stage-2-init.sh:37-54`, nixos-26.05), and NixOS's own stage 1 moves a tmpfs `/run` (`stage-1-init.sh:674`). Orchard is GPL-2.0-or-later and NixOS is MIT: ideas only. | OD-AOR2; FO1; AOR-002 |
| AOR-006 | A release must contain the files of Orchard's distribution contract: `root.blocks.zst`, `release.toml`, `index.toml` and `install.sh`, made with Orchard's producers. `orchard install` must install it. | Distribution contract; OR4 |
| AOR-007 | Each release must name its Orchard revision, its platform-layer hashes, its Anima versions and its source revisions, with signed provenance. | AOS-024 |
| AOR-008 | The install must not write to the iOS partition. The release text must say that the install needs a computer, DFU mode and checkm8, or a usbliter8 board for A12. | AOS-003; OR4 |
| AOR-009 | The first boot must pair the device to its owner with an expiring, owner-approved session. The installer must not hold an Anima credential. | AOS-004; FO2, OR5 |
| AOR-010 | The hub must show on each Orchard device that a cold start needs a person and a computer. | R-477; OR6 |
| AOR-011 | When an Orchard device stops reporting after a restart or a power cut, the hub must send an alert. The alert must give the steps to start Linux again. | AOS-015, AOS-021; OR6 |
| AOR-012 | An update must stage and verify the new generation without a reboot. On a board where Orchard's warm restart is qualified, the update can activate by kexec. On other boards, the update must wait for a restart that the owner approves while a person is near the device. | AOS-016; FO5 |
| AOR-013 | A board can be offered only when it installs and its Wi-Fi, charging and sleep work on hardware that Anima tested. The release must list each board with Orchard's state and Anima's own result. | AOS-002, AOS-023; OR9 |
| AOR-014 | Every program in the image must run on 16 KiB pages and on 4 KiB pages. The build must test both page sizes. | FO4 |
| AOR-015 | The state boundary of AOS-005 must hold on ext4. The Btrfs layout of AOS-006 must wait for `CONFIG_BTRFS_FS` in an Orchard release. | AOS-005, AOS-006; OD-AOR5 |
| AOR-016 | Hosted applications must not start on an Orchard device until the kernel has `CONFIG_VETH`, `CONFIG_BRIDGE` and `CONFIG_CGROUP_BPF`. Jobs and agents can run before that. | AOS-001, AOS-011, AOS-029; OD-AOR5 |
| AOR-017 | The device must report battery charge, battery temperature and charger state to the hub. On external power, the device must not sleep when it is idle. | AOS-021; FO6 |
| AOR-018 | The release text must say that checkm8 lets a person with the device and a cable start other code, and that disk encryption has a passphrase only. Every product text must call the family "iPhone and iPad" with Linux, never "iOS". | AOS-007; OD-AOR6 |
| AOR-019 | `loader.conf` must name the last good generation until a new generation passes its health check after a start. The first start of a new generation must be one start only: a launch of its entry with `orchard launch --entry`, or a kexec where FO5 passed. If the health check fails, the next launch must start the last good generation. The update must not use a boot counter in the entry name. | AOS-015; FO3, FO5 |
| AOR-020 | Not approved (OD-AOR10). The drop-off alert on the phone (AOR-011) must name the state: "stopped at the boot loader, on the cable to <computer>" or "offline". It must show the button steps of that board one at a time, and mark "Linux is back" when the device reports again. Source: m1n1 shows only that it waits on the cable (`AsahiLinux/m1n1@5d915ba:src/main.c:114-133`, GPL-2.0-or-later, idea; `src/usb_dwc3.c:38-39` is the USB ID of m1n1, not a DFU ID). The ID also shows for about 5 s at each start on a release stage 1 when SIP is fully off and verbose boot is on (the early proxy, `src/main.c:78-111`, `config.h:29-33`), so the phone names the state only when the ID stays past that window. It is not checked whether the m1n1 build of Orchard has this setting. The steps for each board are the design of this proposal, from the board data of Orchard. Sweep idea 38. | AOR-011; OD-AOR10 |
| AOR-021 | Not approved (OD-AOR10). For pairing and recovery, the device must give a network over its USB cable: a configfs gadget (NCM, then RNDIS) with a fixed device address and a small DHCP server. The host MAC address comes from the device identity. Until the device is paired, the port only charges. The gadget must not open a shell, and its firewall must not accept all traffic from USB. Source: postmarketOS `nura/pmaports@a11a5c19c:main/postmarketos-duranium/rootfs-usr-libexec-duranium-usb-gadget-setup:30-46` (GPL-3.0-or-later in its package `APKBUILD`, with no file header; port with the notice; do not take its open telnet shell, `rootfs-usr-lib-systemd-system-initramfs-telnetd.service`, or the rule of its firewall package that accepts all traffic from USB, `main/postmarketos-config-nftables/rules/51_usb_inet.nft:2-9`). Sweep idea 39. | AOR-009; OD-AOR4; OD-AOR10 |
| AOR-022 | Not approved (OD-AOR10). On an iPhone or an iPad, the rescue shell and each unlock prompt must have an on-screen keyboard. At the start, a held button opens the debug screen, and a second button stops the start and exports the logs. Rotation and scale come from the model (`os/display/orientation.py`, `os/display/scale.py`). Source: postmarketOS `nura/pmaports@a11a5c19c:main/postmarketos-initramfs/init_functions.sh:1172-1180` (the on-screen keyboard, only for a handset, tablet or convertible) and `:1222-1242` (one held key for each action, not a chord, in the classic initramfs only). The licence is not settled, so idea only: the repository LICENSE is the GPL-3.0 text and the package says GPL-2.0-or-later (`APKBUILD:56`). Sweep idea 40. | AOS-009; OD-AOR10 |
| AOR-023 | Not approved (OD-AOR10). On external power, the charge must stay between 50 % and 80 % when the owner gives a power switch: a Home Assistant smart plug, or a USB hub port with `uhubctl` on the computer on the cable (OD-AOR4). It tries again at most each 10 minutes, and it turns the power on when the device stops to report. Orchard has no charge limit (Section 8). Source: phonebox `ersinkoc/phonebox@d809b0c97:agent/PhoneBox.Agent/ChargeGuard.cs:7-17,42-47,69-77` (MIT, port with the notice). MOB-105 of the mobile plan is the same rule for phones. Sweep, phonebox-04. | AOR-017; FO6; OD-AOR10 |
| AOR-024 | Approved (R-NEW-orchardpreview, OD-AOR1). The Orchard family is a preview only. It is offered only on a preview channel of its own, `aarch64-linux` (AOS-016, Decision 27); today the feed accepts only `x86_64-linux` (`crates/anima-os-update/src/feed.rs:7-8, 33-35`), and OR4 adds the channel. The release text of AOR-008 and AOR-018 also names what the preview lacks: hosted applications, starts with no person, updates with no person on A10 and A11 boards, and Btrfs. The preview-scope review of this family replaces M2 of [spare-computer-os.md](spare-computer-os.md), because the family does not use `anima-os-install`; its entry is FO2 and OR5. The family can be proposed for a stable label only when each of these holds, and the operator decides it: (a) an Orchard release has `CONFIG_VETH`, `CONFIG_BRIDGE` and `CONFIG_CGROUP_BPF` (AOR-016); (b) a start after a crash, a restart or an empty battery returns to Linux with no person, on each offered board; (c) AOR-019 passed FO3; (d) the tests of AOS-023 ran on two devices of the same board, with the restore onto the second device in place of replacement storage. The reasons: the first stable release runs hosted applications (Decision 1), and the Orchard kernel has none of those three options (OrchardLinux/orchard@2f0a37b8 `kernel/configs/apple-16k/config:206, 1328, 2046`); each start after a crash, a restart or an empty battery needs a person and a computer (AOS-021); on A10 and A11 boards Orchard's warm restart cannot apply (`docs/bring-up/fast-restart.md:538`), so each update needs an attended start (AOS-016, AOR-012); and soldered storage cannot be replaced (AOS-023). AOR-019 gives a bounded fallback (AOS-015) only when a person starts the device. Orchard is GPL-2.0-or-later: idea only. | R-477; R-NEW-orchardpreview; AOS-015, AOS-016, AOS-021, AOS-023; Decision 1 |

## 5. Feasibility experiments

R-NEW-j71btests (OD-AOR8) authorizes FO1 to FO4. FO5 and FO6 each need their own yes.

Use one iPad 6 Wi-Fi (J71b) that holds no data of value and is signed out of iCloud, so that a restore can bring it back. Each way back ends in a DFU restore, which erases the device. Each experiment gets a record in `docs/research/spare-computer-os/`. A failed experiment is a result. It does not complete a task.

The operator does each physical step: the DFU buttons, the cable, iOS's resize step that makes the free space, and the account and Wi-Fi settings that a person types. The operator also runs each program from outside Anima, such as the `orchard` command (installed with `curl … | sh`) and palera1n or checkra1n, which Orchard fetches. No agent session downloads or runs these programs. An agent may build the image, prepare the release files and write the records.

The experiments run in the order FO2, FO1, FO3, FO4. FO1 needs the install of FO2, because a full system does not fit in RAM and Orchard has no live root (`docs/live-root.md:3, 14-16` at `2f0a37b8`).

Stop and record when iOS does not start after an install, when an install plan names more than free space, or when the install reports a disk error (the table can then be half written, `docs/install-protocol.md:249`).

| Experiment | Question | Pass evidence | If it fails |
| --- | --- | --- | --- |
| FO2: install finish | Does Orchard's install finish (firmware, account, time zone, kernel, boot entry) work on a Nix root? Which `init` does the entry that `orchard install` writes start: `/sbin/init` or an `init=` of the generation? | The root image installs with `orchard install`, and the first boot gets firmware and an account that NixOS activation keeps | Do the finish in Anima's first boot, and propose a `nix` base to Orchard's install protocol |
| FO1: start | Can a NixOS aarch64 closure start through checkm8, PongoOS, m1n1 and Orchard's initrd with the Orchard kernel? | The device reaches `multi-user.target`, joins Wi-Fi and keeps the root read-only after activation. `/run` is a tmpfs, `/run/booted-system` names the generation, and the Wi-Fi driver loads | Record the step that failed. Try NixOS's own stage 1 with Orchard's storage modules only as an experiment, because AOR-002 rules it out for a release, and ask Orchard about the contract (R-NEW-orchardinit) |
| FO3: generations | Do generation A and B appear as entries, does m1n1 start the default, and does a launch of the other entry keep the default? | `orchard launch --list` shows both. A cold launch starts the default. A launch with `--entry` starts the other, and the next cold launch starts the default again | Keep one entry, and record that rollback needs a person |
| FO4: Anima on the device | Do `anima-daemon` and `anima-link` enrol and run on 16 KiB pages? | The device runs the `anima-daemon` and `anima-link` of OR1a and shows in a local test hub (`anima-local-hub`). A job runs. An agent run uses a model account that the operator names. The link reconnects after Wi-Fi drops | Fix the program, or record the page-size defect |
| FO5: warm restart | Can an update activate by kexec with no DFU? | Ten kexec restarts on J71t return to Linux with Wi-Fi and storage | Updates wait for an attended restart (AOR-012) |
| FO6: seven days on a charger | Does the device stay up on external power? | Seven days up, with battery charge and temperature in the hub and Wi-Fi back after each drop | Record the limit, and do not offer the board as a server |

FO5 depends on Orchard. Its kexec work must be on Orchard's `main` before FO5 starts. FO5 also needs a J71t: the warm restart cannot apply to A10 and A11 boards (`docs/bring-up/fast-restart.md:538` at `2f0a37b8`). FO6 follows FO4.

## 6. Proposed tasks

No task is authorized (PLN-007), except OR1a (R-NEW-aarch64build, OD-AOR7). A task starts only when a ruling names it.

| Task | Work | Depends on | State | Completion evidence |
| --- | --- | --- | --- | --- |
| OR1a | Build `anima-daemon` and `anima-link` for `linux-aarch64` in CI, outside the AppImage, as files that are not published. A CI job runs the tests of both programs under an aarch64 kernel with 16 KiB pages and under one with 4 KiB pages (AOR-014). FO4 and OR3 use these files. The builder is the release workflow's supplier: a cross-compile on its Linux runner, or GitHub's arm64 runner if the repository has one. Authorized by R-NEW-aarch64build (OD-AOR7). | Nothing | Not started | |
| OR1b | Publish the `linux-aarch64` builds of OR1a: add the target to the release record (ROL-003) and to the update feed, and accept `linux-aarch64` in `deploy/bin/anima-install`. Not authorized. | OR1a; a Linux machine on aarch64 in use and a ruling that amends OD-ROL-8 and the `target` list of ROL-003 (ETH-009); the owner of the daemon release ([daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md)) | Not started | |
| OR2 | Package Orchard's platform layer as a Nix derivation. Change `anima-os-update` so that it writes the BLS entries in Orchard's form, with no `bootctl` and no boot counter (AOR-004, AOR-019) | FO1, FO3; agreement with Orchard on the entries | Not started | |
| OR3 | Add the aarch64 Orchard profile to `os/flake.nix`, make `os/release/prepare-runtime.sh` accept an aarch64 builder or take the files of OR1a (today it refuses, `:4-7`), and make `root.blocks.zst` with Orchard's producers | OR2 | Not started | |
| OR4 | Publish a release: manifests, `install.sh`, signed provenance and the release text of AOR-008, AOR-018 and AOR-024, on the `aarch64-linux` preview channel of AOR-024 | OR3; release owner | Not started | |
| OR5 | Pair at first boot on the touch screen | FO2; AOS-004 contract work | Not started | |
| OR6 | Hub facts for Orchard devices (board, tethered boot, battery) and the alert of AOR-011 | Hub owner of devices and checks | Not started | |
| OR7 | Updates by kexec where FO5 passes, and attended updates elsewhere | FO5; [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) | Not started | |
| OR8 | Pull requests to Orchard for `CONFIG_VETH`, `CONFIG_BRIDGE`, `CONFIG_CGROUP_BPF` and `CONFIG_BTRFS_FS`, and one so that Orchard's initrd moves a tmpfs `/run` to the root, as its NFS hand-over already handles `/run` (`boot/initramfs/nfs/handoff:22-24` at `2f0a37b8`; R-NEW-orchardinit). The operator sends each pull request, because each is a public post | OD-AOR5 (the kernel options only) | Not started | |
| OR9 | Hardware qualification on J71b and one more board, with an entry in [need-human-testing.md](../need-human-testing.md) | OR1a and OR2 to OR6 | Not started | |

OR1b also lets a person enrol Omarchy A (Orchard's Arch Linux ARM system) as an ordinary Linux device. The image does not need OR1b: it builds its own daemon and link (`os/release/prepare-runtime.sh:10-18`). R-NEW-aarch64build (OD-AOR7) puts OR1a first and keeps OR1b waiting.

## 7. Open decisions

| ID | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-AOR1 | Is the Orchard family part of the first stable Anima OS release, or a preview only? | Decided (R-NEW-orchardpreview, operator, 2026-12-02: "D"): preview only, as changed. The reasons are hosted applications (no VETH, BRIDGE or CGROUP_BPF in the Orchard kernel; Decision 1, AOR-016), starts that need a person (AOS-021), attended updates on A10 and A11 boards (AOS-016, AOR-012) and soldered storage (AOS-023). AOR-024 holds the exit rule, the preview text, the preview-scope review and the `aarch64-linux` channel. The row said, 2026-11-29: Preview only. Tethered boot cannot meet AOS-015 and AOS-021. | Decided |
| OD-AOR2 | Does the image start through Orchard's initrd with `init=`, or through NixOS's own stage 1? | Decided (R-NEW-orchardinit, operator, 2026-12-02: "d"): Orchard's initrd, as changed. `init=` names a start script of the generation that mounts `/run`, `/dev/shm`, `/dev/pts` and `/run/keys` and then runs the generation's `init`; NixOS's scripted stage 2 and one root partition (AOR-005). FO1, FO2 and OR8 gain the checks and the pull request. The row said, 2026-11-29: Orchard's initrd. It keeps Orchard's boot contract, and FO1 tests it first. | Decided |
| OD-AOR3 | Which boards come first? | iPad 6 Wi-Fi (J71b), the one supported board. Then iPad 7 Wi-Fi (J171) and iPad 5 Wi-Fi (J71t), the board with the warm restart. | Open |
| OD-AOR4 | Can an Anima device that holds the iPad on its USB cable run `orchard launch` when the iPad enters DFU? | Yes, as a later task, with a grant from the owner for each device. A person still presses the buttons. | Open |
| OD-AOR5 | Do hosted applications wait for kernel options in an Orchard release, or does Anima carry its own kernel? | Wait for Orchard. OR8 sends the pull requests. Jobs and agents run until then. | Open |
| OD-AOR6 | What is the product name of the family? | "iPhone and iPad (Linux)", after a trademark check in the business records. | Open |
| OD-AOR7 | Does OR1 go first, so that Omarchy A devices can enrol before the image exists? | Decided (R-NEW-aarch64build, operator, 2026-12-02: "D"): as changed, OR1 is split. OR1a (an aarch64 build in CI, not published, tested on 16 KiB and 4 KiB pages) goes first and is authorized; OR1b (the release) waits for a Linux machine on aarch64 in use and a ruling that amends OD-ROL-8. The first reason of the row was wrong: the image builds its own daemon. The row said, 2026-11-29: Yes. OR1 is needed for the image too, and it tests the daemon on 16 KiB pages early. | Decided |
| OD-AOR8 | Do you authorize FO1 to FO4 on one J71b that holds no data of value? | Decided (R-NEW-j71btests, operator, 2026-12-02: "D"): yes, as changed. FO2, FO1, FO3 and FO4 run in that order on one J71b that is signed out of iCloud. The operator does each physical step and runs each program from outside Anima; an agent builds the image and the release files and writes the records. The stop rules and the needs of FO4 (OR1a, a local test hub, a model account that the operator names) are in Section 5. FO5 needs a J71t and Orchard's warm restart on `main`; FO6 follows FO4; each needs its own yes. The row said, 2026-11-29: Yes. FO5 waits for Orchard, and FO6 follows FO4. | Decided |
| OD-AOR9 | postmarketOS has a testing port for Apple devices that starts through m1n1. Does Anima OS build on it, contribute to it, or keep to Orchard alone? | Keep to Orchard for the image, because Orchard owns the boot contract and the board data. Compare the two kernels in FO1, and send fixes to both projects. | Open |
| OD-AOR10 | Do you approve AOR-020 to AOR-023 (a guided cold start on the phone, a network over the USB cable, recovery by touch, and battery care on the charger)? From the operating systems sweep of 2026-11-29. | Yes, AOR-023 and AOR-020 first. A device that stays on a charger can swell, and a device that stopped at the boot loader needs a person who knows which buttons to push. | Open |

## 8. Risks

- Orchard is young. Releases come out every day, and only one board is "supported". Each Anima release must pin an Orchard revision (AOR-007).
- Orchard can change a command outside its distribution contract at any time. Use only the commands of the contract.
- A battery that stays at full charge can swell. Orchard has no charge limit. FO6 and AOR-017 watch the battery.
- checkm8 is in the boot ROM, and Apple cannot fix it. Use these devices only in a place that the owner trusts (AOR-018).
- Orchard's boot contract says that an installed system writes its entries only with `boot-entries`, and that script makes one entry for each kernel. NixOS needs one entry for each generation, with its own `init=`. Before OR2, Orchard must agree that `anima-os-update` writes the entries.
- The work depends on Orchard's warm restart, on m1n1 autoboot and on kernel options. If Orchard does not take them, the family stays a preview.

## 9. Prior art and competitors

The business records hold one note for each product, in the category "Operating Systems" (2026-11-29).

| Product | What to take | Difference |
| --- | --- | --- |
| balena (balenaOS, balenaCloud) | One OS image for each board, paired to the account at download. Host OS updates go to the inactive slot as deltas. A boot counter and a health check after boot roll back a bad update | Hosted fleet manager for embedded boards, not spare phones. Users cannot roll back by hand after a good update |
| postmarketOS (renamed Nura on 2026-09-27) | Device support tiers (main, community, testing), a label for each part of the hardware, and an image variant with A/B slots and boot counting. Its testing port `device-apple-idevice` (since 2025-07-10) starts Apple devices through m1n1, with 4 KiB and 16 KiB kernels | A distribution for phones, with no device manager. Its Apple port overlaps this proposal (OD-AOR9) |
| NixOS Apple Silicon | A vendor kernel and an m1n1 boot chain packaged as Nix derivations, on 16 KiB pages. Firmware is read from the boot partition, not put in the Nix store. A binary cache of its own is necessary, because nixpkgs does not carry the kernel | NixOS on Apple Silicon Macs, not on A-series devices. A generation rollback there does not roll back m1n1, so each Orchard entry must hold its own DTB (AOR-004) |
| Proxmox VE | An installer with explicit disk selection, and separate update repositories | A hypervisor for PCs, with no phones and no hosted plan |
| TrueNAS | Boot environments for OS rollback | A NAS for PCs |
| OpenMediaVault | Images for small ARM boards and a plugin model | A NAS with no fleet view |
| Unraid | One USB stick that holds the OS, and an app store | A paid licence on PCs |

[Project Sandcastle](https://projectsandcastle.org/) (Corellium, 2020) started Linux and Android on the iPhone 7 through checkra1n. It stayed tethered, and it did not leave beta.

The operating systems sweep of 2026-11-29 (the vault note Ideas from Operating Systems) read 19 systems and the phone panel phonebox from their source. AOR-020 to AOR-023 come from it. Its other items for the image of each family are AOS-026 to AOS-049 of [spare-computer-os.md](spare-computer-os.md).

## 10. Sources

- OrchardLinux/orchard at [`2f0a37b8`](https://github.com/OrchardLinux/orchard/tree/2f0a37b8a29e6c9f30c6a630fe4055ee3aa4dc5d): `docs/compatibility.md`, `docs/boot-contract.md`, `docs/distribution-contract.md`, `docs/bring-up/fast-restart.md`, `docs/bring-up/n841.md`, `methods.toml`, `kernel/configs/`.
- OrchardLinux/tools at [`b128ea48`](https://github.com/OrchardLinux/tools/tree/b128ea480e8fa533e53feb9c81543dff1304bc79): `README.md`, `docs/launch.md`, `docs/install.md`, `ios-installer/README.md`.
- OrchardLinux/omarchy-a at [`fefb3233`](https://github.com/OrchardLinux/omarchy-a/tree/fefb323304000960e324f18bd3d7934da2af6a5d) and the v0.4.0 `release.toml`.
- OrchardLinux/minimal-linux at [`080f81df`](https://github.com/OrchardLinux/minimal-linux/tree/080f81df8a2da13e9abb9a076a6d3c73bee885cf) and the v0.3.3 manifests.
- In this repository: `os/flake.nix`, `os/README.md`, `deploy/bin/anima-install`, `.github/workflows/release.yml` and [spare-computer-os.md](spare-computer-os.md).
