# AnimaOS installer preview

This preview installs a real NixOS-based system on a selected disk. It is not the supported first release. It targets x86-64 UEFI only; Secure Boot, BIOS installation, ARM and physical hardware are unqualified.

## Build

From the repository root on x86-64 Linux, with the pinned Rust toolchain, Cargo dependencies, Nix, KVM, QEMU and OVMF available:

```sh
os/release/prepare-runtime.sh
NIX_REMOTE=daemon nix --extra-experimental-features 'nix-command flakes' build \
  path:./os#iso --out-link /tmp/anima-os-preview-iso -L
```

The image is `/tmp/anima-os-preview-iso/iso/anima-os-x86_64.iso`. Runtime preparation builds the repository daemon with `--locked --release`, strips a copy and records its source revision and hashes. It also projects the OS Rust crates, their local dependencies and locked workspace metadata into `payload/source`; Nix builds those controllers from source. `payload/` is generated and excluded from git. This is a local preview build, not a signed release or a fully hermetic Rust build inside Nix.

On a Mac with Docker, `bash os/release/prepare-runtime-docker.sh` prepares the x86-64 Linux
payload instead. It reads the pinned Rust/Go versions, keeps sources and Git metadata
read-only, writes generated output only to `os/payload`, and uses separate build
volumes per worktree. This is a local preview builder; it does not publish images.
The subsequent Nix ISO build still runs on Linux. Native Mac/ARM payload preparation
is rejected before compilation to avoid packaging binaries for the wrong platform.

All OS controller packages use the repository's `rust-toolchain.toml` through
[the toolchain expression](packages/rust-toolchain.nix). Update the checksum
pins for the official Linux compiler archives when changing the repository toolchain. Runtime
source projection includes the toolchain manifest so ISO and standalone controller
builds use the same version.

## Run the installation matrix

Dispatch `os-checks.yml` on the candidate revision with `install_matrix=true`.
The workflow builds one unsigned ISO with test tools. The graphical installer and
each storage case use a separate disposable VM. Every storage case checks the
candidate receipt, boots the installed generation and compares the full SHA-256
of a separate unselected disk before and after the run. Inspect the per-job
`results.json` artifacts. A missing result is inconclusive.

The matrix covers blank disks, a reinstall, power loss during installation,
active swap, mounted media, LUKS, orphan LVM, degraded RAID and representative
Windows, Ubuntu, Fedora, AlmaLinux, Proxmox and TrueNAS storage layouts.
The three-drive AlmaLinux case must reject a partial selection before installing
across the confirmed drives. Intel RST and Storage Spaces fixtures must stay
excluded while installation proceeds on another drive. The OS names describe
disk layouts. ZFS and Windows pool metadata are synthetic. See HT-328 for
physical controller, firmware and drive checks.

## Freeze the cutover and console test candidate

On an x86-64 Linux build host with the pinned Rust and Go toolchains and Nix,
select the candidate Git revision and an empty output directory, then run from
the repository root:

```sh
bash os/release/build.sh --unsigned --test-tools /tmp/anima-os-candidate
```

The builder checks out the selected HEAD in a disposable directory, prepares the
runtime payload there, and builds the ISO and installed generation from that
checkout. Local edits, untracked files and an existing local `os/payload` stay
out of the build. `build-inputs.json` records the generated binary and provenance
hashes. `candidate.json` ties that manifest and the ISO checksum to the Git
revision and installed generation. `--test-tools` adds the offline
private-access fixture package and records its file hashes. A candidate
used only for Railpack can omit that flag.

The same entry point builds signed releases in CI. Before any candidate is
assembled, it checks that the commit contains the Docker migration module and
Workloads asset. Before writing the receipt, it checks the installed cutover
marker, packaged source revision and the exact Workloads bytes. Use the ISO
named `anima-os-x86_64.iso` in the output directory for installed cutover, reboot
and rollback checks. [HT-371](../docs/need-human-testing.md)

In **OS source and controller checks**, enable **fresh_install** for the graphical
install, Storage, Podman cutover, Hosting terminal and private-protocol checks. Enable
**railpack** to test Node, Python and Rust. When both are enabled, a
single unsigned build supplies both runners. The workflow retains the
candidate and the lane reports as artifacts. For a local fresh-install run
from the built revision:

```sh
python3 os/release/qualification.py --unsigned /tmp/anima-os-candidate \
  --lane fresh-install --output /tmp/anima-os-fresh-install
```

Each lane checks the local harness against the candidate checkout before
boot. It verifies the candidate receipt and checks that its report
names the same ISO and installed generation and includes its required
cases.

### Rehearse an upgrade from before the OS move

Set **pre_move_revision** in **OS source and controller checks** to a commit
that still packages the OS under `experiments/anima-os`. It must be an ancestor
of the candidate. For a local build and run from the candidate checkout:

```sh
bash os/release/build.sh --rehearse-upgrade "$PRE_MOVE_REVISION" /tmp/anima-os-upgrade
python3 os/release/rehearsal.py /tmp/anima-os-upgrade \
  --output /tmp/anima-os-upgrade-vm
```

The builder creates a disposable signing key and embeds its public half in
both installed updaters. The rehearsal checks that the new ISO and signed
archive contain the same generation. It installs the old ISO, stages the
update over fixture HTTPS, and verifies the exact generation and retained data
after activation and rollback. The private key stays in the disposable build
directory and only the public key is retained. When selected together, the
fresh-install and Railpack lanes use the ISO in `/tmp/anima-os-upgrade/candidate`.
The production release lane separately qualifies upgrades from the signed public baseline.

For desktop forwarding, pair the installed candidate with the corresponding
hub and Mac builds. Record their revisions, and include the separate-process
loopback and workspace app authentication checks in the run.
[HT-188](../docs/need-human-testing.md#ht-188--managed-workspace-provider-sign-in)

For first-run Hosting recovery, run the serial installation harness from the
candidate revision with that ISO. Keep its `first-run-hosting-settings-and-service`
result and confirm the recorded ISO checksum matches `candidate.json`.
[HT-369](../docs/need-human-testing.md)

## Console runtime packaging

[The console Python package](packages/console-python.nix) builds Shiboken and PySide from the pinned sources. Both builds use the binding generator as a native input. The Python environment rejects a runtime dependency on the generator. The graphical renderer, Qt modules, fonts, firmware and offline installer are packaged in the ISO.

Build the environment separately before rebuilding the image:

```sh
nix --extra-experimental-features 'nix-command flakes' build \
  path:./os#console-python --out-link /tmp/anima-console-python -L
PYTHONPATH=os/display QT_QPA_PLATFORM=offscreen /tmp/anima-console-python/bin/python3 -m unittest discover \
  -s os/console -p 'test_[bp]*.py'
```

The console imports `scale.py` from `os/display`; the package copies it beside the console, so the tests name the folder in `PYTHONPATH`. The pattern runs the bridge (operation list, automatic lock), the physical side (SIGTERM, a new runtime folder, lossless viewer) and the panel scale tests on an offscreen display. `test_terminal_sizing.py` runs the same way.

The native terminal tests require the installed `/run/current-system` tools, packaged Qt Python and an isolated X display. `os/console/test_terminal.py` checks the configured login shell, shell exit and foreground-process cleanup. `os/console/test_session_lock.py` additionally requires an isolated session bus and Openbox: set `ANIMA_TEST_OPENBOX` to its executable and `ANIMA_TEST_DESKTOP` to the generated `anima/shared-desktop.xml`. Build that configuration with `nix build 'path:./os#nixosConfigurations.appliance.config.environment.etc."anima/shared-desktop.xml".source'`. Run these tests on a disposable fixture, never the active console display. They do not replace installed authentication or remote-viewer acceptance.

Run [the graphical installer test](tests/vm/gui_test.py) on the rebuilt ISO to exercise installation, console authentication, navigation, read-only root, reboot persistence and untouched disks. The default shutdown journey verifies that the selected data disk has the expected UUID at its exact mountpoint after cold boot and retains the marker written before first boot. Keep payload hashes identical when measuring how packaging changes affect ISO size. A normal `os/release/prepare-runtime.sh` run rebuilds the current daemon and link binaries.

## Try and install

1. Write the ISO to an explicitly selected USB with a suitable flasher. Boot the spare machine in UEFI mode with Secure Boot disabled.
2. Fullscreen Calamares opens directly. Use its Network step to scan for Wi-Fi and connect. Installation also works offline.
3. Choose the keyboard layout and local `admin` password. Explicitly select an internal installation disk of at least 32 GiB. Optional additional data disks become separate Btrfs volumes; USB/removable drives are excluded. If a volume group or Linux RAID array spans multiple drives, **Select all linked drives** adds the whole set to Review. Installation erases every member and uses each additional drive as a separate data volume. Cancel to keep the previous selection. A missing or busy member can prevent installation on the entire set.
4. Review each disk's identity and erase action. Check the erase authorization, then select **Erase selected disks & install**. Changing selections clears authorization. Unselected disks remain untouched; this preview does not support dual boot or repair that preserves the selected disk's data.
5. After completion, shut down, remove the USB and start the machine. The installed server opens the Anima graphical console. Unlock it with the owner password chosen during installation. Network, storage, display, diagnostics, lock and power controls are available there. Root login remains locked; Ctrl+Alt+F2 provides authenticated text recovery.

Installer display settings follow screen geometry changes, recenter after rotation, and keep Done outside a scrolling body on short displays. Run `python3 os/tests/vm/settings_test.py --iso /path/to/image.iso --output /disk-backed/new-directory` to exercise the real dialog after rotation and at 800×600 and 640×480.

All installer steps and installed-console pages share resolution-aware Qt scaling, including dialogs and footer controls. At launch the primary active display determines a quarter-step scale that retains at least a 1280×800 logical canvas where the panel permits it; small displays remain at 1×. Form fields grow with the page up to 1100 logical pixels; welcome/completion artwork follows the available area. This is a resolution-based default, not a claim of measured physical DPI.

### Reset storage during installation

Use **Rescan drives** after a change. A scan clears the selection and erase approval. If discovery fails, check the connections and try again. The disk list describes signatures and possible previous systems without opening their files.

**Reset storage** prepares a new selection. Choose the system disk. The preview includes its linked drives. The option to include every other eligible drive starts off. Check every model, serial and erase action. **Use this selection** returns to Storage, where you can adjust optional data drives. Only the final erase authorization on Review starts installation. If the layout changes after review, scan and review again.

The installer can release verified local desktop mounts under `/media` or `/run/media`, simple LUKS mappings, unassigned LVM signatures and native Linux RAID members. It can erase locked LUKS or BitLocker volumes without decrypting them. This destroys data. It does not recover damaged arrays or preserve existing partitions. It groups visible ZFS and Btrfs members by identifier. A missing drive can still depend on the data being erased. Keep backups of any pool you need.

System mounts, active swap, unsupported device mappings, ambiguous membership and USB drives remain protected. If another disk has Anima boot labels, select it only if it can be erased. To preserve it, shut down and disconnect it before installation. The installer supports up to 16 data drives in addition to the system disk.

### Recovery and live settings

The footer settings icon opens display orientation, reduced motion and recovery controls. Ctrl+Alt+F2 opens a text recovery console. For CLI installation, stop Calamares before running `anima-install`; both installers share an exclusive installation lock. The native CLI accepts one bounded JSON request on stdin with an explicit confirmation and the exact reviewed disk identities; `anima-os-install inventory` supplies those identities. The graphical installer constructs this request after the erase review. No interactive terminal UI is required.

System NetworkManager profiles are copied privately to persistent storage. Secrets held only in a user's keyring are not copied; such connections can require setup again after installation. The console keyboard map is retained. The installed supplicant uses a read-only configuration while NetworkManager retains profiles in its designated writable directory. Firmware and `lspci`, `lsusb`, `iw` and `rfkill` diagnostics are available. A graphical menu cannot make an unsupported Wi-Fi adapter appear; unknown hardware still needs validation.

This preview uses fixed filesystem labels and refuses installation if an unselected drive has Anima boot labels. The new installation does not support disk encryption. The live ISO intentionally has a local root console and no SSH; keep the USB under your control.

## Connect monitoring

Choose **Sign in to Anima** directly from Overview, complete the secure browser flow, then choose **Add this computer**. The console obtains the account’s hub access, joins the private link, identifies or creates this machine’s device record, and exchanges a fresh enrollment code for the daemon token internally. Neither the code nor account tokens appear in the UI, process arguments or operation logs. Existing daemon enrollment is not silently replaced. A machine-ID-derived name distinguishes spare computers. The link runs as a system service and survives local screen locking and reboots.

This flow depends on the account service and compatible hub routes being available. It reports failures rather than displaying a mock success. Sign-in tokens are memory-only; restart sign-in after a failed enrollment. No production account was enrolled during automated image testing. Packaging monitoring does not add the planned managed job/agent execution engine.

Locking conceals the local interface and closes its authenticated command session; it does not suspend the server or stop its monitoring/link services. Already-authorized operations may finish. Enrollment has a cross-process lock so a new local session cannot race the previous enrollment. Display orientation has a backend-enforced 15-second rollback and persists after confirmation. Restart and shutdown require a visible confirmation.

## Automated VM installation tests

Requires `qemu-img`, `qemu-system-x86_64`, ImageMagick (`magick`) and Tesseract on PATH. On Linux, install the OVMF files named in `vm_host.py`. On macOS, the harness discovers the x86-64 UEFI firmware from Homebrew QEMU's descriptors. The installer allows 60 minutes for `nixos-install`. The VM harness allows up to 70 minutes for setup on Apple Silicon TCG and 20 minutes with hardware acceleration.

The private-access and signed-upgrade fixtures also use `mkfs.ext4` and
an `openssl` that supports `x509 -copy_extensions`. On a Mac with the
Homebrew `e2fsprogs` and `openssl@3` packages, add both tool directories
to `PATH`.

```sh
export PATH="$(brew --prefix e2fsprogs)/sbin:$(brew --prefix openssl@3)/bin:$PATH"
```

```sh
python3 os/tests/vm/gui_test.py \
  /tmp/anima-os-preview-iso/iso/anima-os-x86_64.iso \
  "$HOME/.local/share/anima-os-prototype/gui-test-new"

python3 os/tests/vm/iso_test.py \
  /tmp/anima-os-preview-iso/iso/anima-os-x86_64.iso \
  "$HOME/.local/share/anima-os-prototype/iso-test-new"
```

Use a fresh disk-backed directory with at least 64 GiB free. The serial and GUI tests create a sparse 128 GiB OS disk so build acceptance retains the production hosting-storage reserve. The GUI test uses an 8 GiB guest for the graphical console, Docker and managed work under the packaged memory reserve. It also creates a 40 GiB data disk and a separate 32 GiB sentinel disk. It attaches no NIC, checks erase authorization and its reset after selection changes, installs, removes the ISO, logs in and checks persistence after reboot. The native CLI test separately covers missing or changed identity/confirmation refusal. All disks are disposable regular files. No host disk is attached. Raw logs and results remain in that directory.

The graphical test compares the attached filesystem's capacity with `df` and
checks the rendered figures under **Data volumes**. A temporary record for an
absent filesystem must show an unmounted row with no capacity while
`/persist` stays mounted. The report records this as
`installed-storage-capacity`, with the measured `filesystem_bytes` and a
`console-storage-capacity.ppm` screenshot.

The same guest exercises HT-371 with a rootful Podman named volume, an
independent backup, and a real Hosting apply over the installed local socket.
After the regular persistence reboot, Docker must read the new value while
the stopped Podman source and backup retain the old value. The report
records `installed-podman-to-docker-cutover-and-reboot`.
[HT-371](../docs/need-human-testing.md)

The workspace smoke stops only `anima-hosting-pressure.service` and waits
for the current sample to expire. The node must stop offering new capacity
and refuse a new workspace preparation while the hosted HTTP process and
an existing workspace still respond. Stopping and deleting another
workspace must work during the outage. A fresh sample must reopen admission.
The report records `installed-hosting-pressure-outage-and-recovery`.
[HT-258](../docs/need-human-testing.md)

Both installation harnesses exercise the installed Docker runtime with an offline image: hosting cgroup placement, the same running container PID and working HTTP response after a Docker daemon restart, and a read-only container filesystem. These checks do not measure uninterrupted request availability or qualify hosted application orchestration. Legacy Podman coverage remains separate. Both harnesses also exercise the shipped rootless builder with an offline smoke filesystem and a shell `RUN` stage: source capture, inaccessible host Docker/disk devices, non-writable kernel controls, independent OCI verification, explicit strategy binding, exact-digest archive export and explicit artifact/context cleanup. Conflicting strategy reuse and mismatched export claims must be refused. This does not qualify Railpack detection, dependency downloads, scoped secrets or deployment.

The serial harness retains its generated VM-only account password in `fixture-password` with mode 0600 for diagnostics. Treat that file as private and exclude it from shared reports. Login readiness checks execute an identity handshake rather than depending on the terminal prompt theme.

Run the Python regression checks separately. The full source check uses the same pinned dependency as CI:

```sh
python3 -m unittest discover -s os -p 'test_*.py'
uv run --no-project --with boto3==1.42.6 python os/check.py
cargo test -p anima-os-install -p anima-os-storage -p anima-os-update -p anima-osd
```

Physical hardware and real enrollment checks are tracked in HT-069 in `docs/need-human-testing.md`.

Brand sources and the hero render command are in [branding/README.md](branding/README.md).

## Fullscreen preview revision

The combined revision replaces the live desktop with fullscreen Calamares. The Network step shows actual NetworkManager status and offers Wi-Fi scans/connections plus advanced profile editing. The footer settings icon opens a styled dialog for display orientation (15-second confirmation/revert), reduced motion and the recovery terminal. Ctrl+Alt+F2 remains a text recovery path. Boot-time rotation uses a reported internal-panel mounting orientation; accelerometer-driven rotation is not enabled. A confirmed live-session rotation is copied to persistent storage during installation and applied before the installed console starts. Confirmed rotations in the installed console persist too; unconfirmed previews still revert. Multi-monitor touch mapping needs hardware qualification.

Storage supports one explicitly selected internal OS disk plus explicitly selected additional internal data disks, each a separate Btrfs volume. USB/removable and busy drives are excluded. Review identifies each disk and erase action; changed selections invalidate authorization. All selected identities are rechecked before erasure, and data disks are checked again immediately before use. A hardware failure can still leave selected disks partially written. Unselected disks are never formatted. Additional volumes mount by UUID under `/persist/volumes/<UUID>`; the boot waits at most 90 seconds for a late volume; a volume that is still missing is reported, and Docker does not start until it is connected, so no workload writes to the system disk in its place. No pooling/RAID or automatic workload placement is implied.

Account and keyboard setup remain real. Encryption, configurable hostname/timezone are not implemented by this preview; mockup examples are not shipped as functional settings.

Installed machines receive an `anima-node-xxxx` hostname, with four random hexadecimal characters generated once in `/persist/hostname`. Reboots, system updates and OS rollback preserve that name. The console and newly created hosted device records use the actual hostname; internal enrollment identity retains its longer identifier. This short display name is not a globally unique device identity.

## Installed preview updates and telemetry

The top-right battery indicator in both interfaces reads present system batteries. It reports charge and charging state without inventing a battery on desktops. The installed Overview also reads CPU usage, available memory and uptime locally every five seconds. These are lightweight local readings, not a Grafana deployment.

**Your own hub** accepts a reachable private HTTPS hub and an enrollment code supplied by its owner. Certificates must validate, the supported port is 443, and the machine must already have a network route to that hub. Existing ownership is never silently replaced. The code travels over standard input to the daemon rather than appearing in process arguments. Hosted sign-in uses a separate private browser profile with a compact header and no native command bridge on the remote page.

**Settings → Updates** checks the signed format 2 feed of the set of hardware profiles of the device, `https://releases.anima.ing/os/preview/x86_64-linux/sets/<set>/feed-2.json`. A device installed before the profiles checks `https://releases.anima.ing/os/preview/x86_64-linux/feed-2.json` (see [One feed for each set](#one-feed-for-each-set) and [Withdrawn versions](#withdrawn-versions-format-2)). Updaters before format 2 read `latest.json` at the same places. It verifies the signed manifest with the public key embedded in the image, verifies the complete compressed system archive before import, and stages a separately bootable candidate while retaining the previous system. Downloading leaves the current system running. Restart requires explicit approval and clear workload checks. Persistent workload data survives an OS rollback.

**Schedule restart** approves a one-time window for the selected staged
release. Pick start and end times in UTC. The window can start within the
next 30 days and last from two minutes to 24 hours. The
node pauses new agent and build admissions for the approved period.
Accepted work can finish and hosted applications keep running until their
owners stop them. The updater checks once a minute while the window can still act, and
restarts when the normal maintenance checks clear. **Activation window** shows why an
active workload is holding the restart. The scheduled pause and approval
end on cancellation, expiry, a changed release, or reboot. Cancellation
leaves the update staged for a manual restart. Cancelling or letting a
window expire leaves any separate manual pause in effect.

Transfer progress follows navigation within the unlocked console. Locking
hides the details. Unlocking reads the existing update operation and shows
its progress or the staged release ready for restart.

This initial transport downloads a full system closure, rather than a delta. A download continues from the bytes it kept, with an HTTP range request, and each read stops after 30 seconds without data; there is no limit on the whole transfer. The kept bytes are named by the signed digest, so a different release never continues them, and the whole archive is checked before import.

Before it stages, and once after each blessed update, the updater removes the kernels in `/boot/EFI/anima/` and the `system-N-link` generations that no boot entry, the booted system, the staged system or the rollback target uses. After a blessed update, the next automatic run then collects the Nix store (`nix-store --gc`, at most 30 minutes). Staging also collects the store when free space is short. The pins `anima-current`, `anima-previous` and `anima-candidate` keep the systems that can still boot. Staging is still refused when free space stays too low, rather than deleting recovery material. It needs enough free storage for the archive, imported closure and recovery.

If the screen stays black after the boot menu, start the installation media again and choose the entry with **(Safe graphics)** within 3 s. It starts Linux with `nomodeset` and shows the boot messages. The installer then writes `nomodeset` into the boot entry of the installed system, and each update that is staged from a system started with it keeps it. The display has no GPU acceleration in this state. To leave it, remove `nomodeset` from the files in `/boot/loader/entries` and restart.

Each start of an installed system chooses the GPU and the driver of the desktop (`os/modules/display-choice.nix`, `crates/anima-os-hardware/src/display.rs`). The GPU with a connected monitor comes first, then the GPU that the firmware used. An NVIDIA GPU of Turing (GTX 16, RTX 20) or newer gets NVIDIA's driver with its open kernel modules. An older NVIDIA GPU gets `nouveau`, and a GPU with no kernel driver gets the picture of the firmware. NVIDIA's driver ignores `nomodeset`. When X does not stay up, the display manager starts it twice more without acceleration. When that fails too, the text console shows what failed and the commands for it; apps and remote access continue. The installation media keep `nouveau`, so a new NVIDIA GPU can still need Safe graphics to install. `display` in `os/checks.nix` exercises this in VMs, which have no NVIDIA GPU.

Local boot checks determine whether a candidate is accepted: the read-only root, `NetworkManager` and `display-manager` running, the viewer on the physical screen connected to X in this start, and an enrolled `anima-daemon` that has not failed. The daemon may still wait for the network or the hub; loss of hub connectivity alone is not a rollback trigger, and the check does not wait for `network-online.target` through the daemon. The updater blesses the boot entry after it records the new system, so a power loss before that leaves the boot counter running; the next boot of the same system blesses it. A candidate that fails its check restarts at once, without waiting for idle workloads, so that the boot counter returns to the previous system. Hardware-specific failures and real-account enrollment still require the human checks above.

The updater refuses a release older than the higher of two versions: the version that the image records in `/etc/anima-release-version` (`services.anima-os-updates.releaseVersion`), and the highest version that the node staged. It also refuses a different system under either version. A signed release build chooses its version once, before the build (`os/release/assemble.sh`, 14 digits, UTC). `prepare-runtime.sh` writes it to `os/payload/RELEASE-VERSION`, the installed system (`os/images/appliance.nix`) sets `releaseVersion` from that file, `generation.py` records it in `build-inputs.json` and checks the installed file, `package.py --version` signs the update with the same value, and `receipt.py` refuses a signed package whose version differs. A fresh install of a signed release therefore has a floor before its first update. An unsigned candidate and a local preview build write no version, so they have only the staged floor (OS3-R20).

### Unattended updates

An installed device restarts into a verified stable update with no person (OS5-A2, R-905). The timer `anima-update-unattended` runs each 5 minutes. It activates the staged release only inside the window (03:00 for 120 minutes of device time, `services.anima-os-updates.unattended.window`), after it reads the signed feed again, when no remote session is live on ports 22, 3389 or 5900, and when no restart lock is held (`/run/anima-restart-locks`, AOS-046). A held restart is deferred to the next attempt, never forced. A release that fell back is quarantined and never tried again automatically. `anima-os-update unattended off` turns it off on the device; `unattended on` turns it on again. `anima-os-update status` shows the choice, the last attempt and the drain record.

The device time is the IANA zone in `/persist/anima-time-zone`, applied at each start by `anima-time-zone.service` (`os/modules/time-zone.nix`). A missing file or a name that the image has no zone for gives UTC. The device finds the zone by itself (OD-AOS22): `anima-time-zone-detect` asks one HTTPS lookup (`services.anima-time-zone.lookup`, default `https://ipapi.co/timezone/`) two minutes after the start, each day and when a network connection comes up. The lookup sees only the public address of the device and the User-Agent `AnimaOS-TimeZone/1`. An answer of more than 64 bytes, a name with characters other than letters, digits, `_`, `+`, `-` and `/`, a name with `..` or a name with no file under `/etc/zoneinfo` is dropped, and the zone stays as it was. With no network the device keeps the zone it has, or UTC. As root, `anima-time-zone set Europe/Berlin` sets the zone of the owner, which detection never replaces; `anima-time-zone auto` gives the choice back to detection.

### Signed feed lifetime

The signed payload can carry `issuedAt` and `expiresAt` (Unix seconds, both or neither, at most 400 days apart). When they are present, the updater refuses the feed at and after `expiresAt`, so a replayed old feed cannot hold a node on an old release for ever. A device clock that is behind still accepts a feed that has not expired. `os/updates/feed.py` and the updater decide each case in `crates/anima-os-update/tests/feed-cases.json` the same way, and both send the User-Agent `AnimaOS-Updater/2`.

Updaters before OS3-R15 refuse unknown fields, so the transition has three steps:

1. This release accepts the fields and enforces them when they are present. The publisher does not write them: `package.py` adds them only with `--expires-in-days N`.
2. When every node runs an updater from step 1 or later, the release workflow passes `--expires-in-days`. From then on the channel must be signed again before `expiresAt`, or nodes refuse it and show that the feed has expired. A node that still runs an updater from before step 1 then refuses each feed and needs a reinstall or a manual update.
3. A later release refuses a feed without the fields. Only then does a replayed feed without a lifetime stop being accepted.

### Withdrawn versions (format 2)

The updater reads only `feed-2.json` (AOS-027, OS5-A5). Its signed payload has `format` 2, `arch`, `channel`, the optional `profiles`, `issuedAt` and `expiresAt` (always present, at most 400 days apart), a `target`, a list `floors` and a list `withdrawn`. Each entry of `target` and `floors` has `version`, `system`, `sha256`, `bytes`, `unpackedBytes` and `url`, with the rules of a format 1 release. The updater ignores members that it does not know, so that the later parts of the same feed (AOS-031 mirrors, AOS-032 notes) need no new step.

- The floors rise and are all below the target. No offered release is withdrawn. A feed that breaks a rule is refused as a whole.
- A device takes the lowest floor above its installed version, else the target. A device that does not know its version takes the lowest floor.
- A device refuses a signed feed that is older (`issuedAt`) than the newest one it read (`/persist/anima-updates/feed-seen.json`), so an old signed feed cannot hide a withdrawal.
- Before each activation (by a person, a window or the unattended timer) the device reads the feed again. When its staged release is withdrawn, it removes the candidate boot entry, keeps the previous system as the default and shows the phase `withdrawn`. The automatic check then stages the newer target. A person's activation continues when the feed cannot be read; the unattended attempt defers.
- `os/release/withdrawn.json` holds the withdrawn versions, reviewed in the repository. `package.py` signs a `feed-2.json` beside each `latest.json`, with those versions and a lifetime of 90 days, and it refuses to package a withdrawn version. `publish.py` and `channel.py publish` put each `feed-2.json` after the format 1 feeds and verify the public copy. The publisher writes no floors yet.
- Because the lifetime is required, the channel must be signed again within 90 days, or devices refuse the feed and keep their current system until the next release.
- The stepping stone: the devices in the field read only `latest.json`, and the release that carries this updater is published there as usual. Each device that runs it then reads `feed-2.json`. `crates/anima-os-update/tests/feed-2-cases.json` holds the format 2 cases; the updater and `os/updates/feed.py` decide each case the same way.

### One feed for each set

Each set of GPU hardware profiles has its own signed feed (OS3-R21, OD-AOS14 A). The names of the sets are `base`, `amd`, `intel`, `nvidia`, `amd-intel`, `amd-nvidia`, `intel-nvidia` and `amd-intel-nvidia` (`os/profiles/default.nix`).

- An installed system names its set in `/etc/anima-hardware-profiles` (`os/modules/hardware.nix`). The updater reads that file and follows `…/x86_64-linux/sets/<set>/latest.json`. It accepts only a signed release whose `profiles` field names the same set and whose `url` is `…/sets/<set>/<version>/system.nar.xz`. A file that names no set stops the update; the updater does not fall back to a different feed.
- A system installed before the profiles has no such file. Its updater follows the legacy feed `…/x86_64-linux/latest.json`, with the same rules as before: the release names no set and its `url` is `…/x86_64-linux/<version>/system.nar.xz`. An updater from before the sets refuses each unknown field, so the legacy release never has the `profiles` field.
- The legacy feed carries the system with every profile (`amd-intel-nvidia`). After its update, the device has the file with `amd-intel-nvidia` and follows the feed of that set, which carries the same system. A change to a smaller set is the change that the start check offers (AOS-048); this feed does not do it.
- `crates/anima-os-update/tests/feed-cases.json` holds the set cases. The updater and `os/updates/feed.py` decide each case the same way.

`os/release/assemble.sh` builds `appliance-<set>` for each set into `systems/<set>`. The ISO holds each of these systems, so they share most store paths and build once. For a signed release, `os/updates/package.py --profiles <set>` signs each system under `package/sets/<set>/`. For `amd-intel-nvidia` it also takes `--legacy` and signs the same archive for the legacy feed, under `package/<version>/`. `receipt.py` records the system of each set in `release.json` and refuses a signed release without the release of each set. The release build with the sets was not run; its time, the size of the archives and the size of the candidate artifact are not measured.

The installer in a VM of the release workflow takes `base`, because the display of the VM needs no GPU profile. The fresh-install and Railpack lanes therefore expect the `base` system. `channel.py baseline` reads the public feed of `base`. When it exists, the upgrade lane installs the public ISO, which installs `base`, and updates from the feed of `base`. When it does not exist (an ISO from before the sets), the upgrade lane updates from the legacy feed.

To package a closure for local signed-update testing, supply a signing key
outside the repository whose public key is trusted by the test installation.

```sh
python3 os/updates/package.py /nix/store/SYSTEM /disk-backed/release \
  --key /private/path/test-signing.pem
```

With no `--profiles`, the package has only the legacy feed. Add `--profiles <set>` for a device that has a set.

For a disposable key and matching test installation, use the
[pre-move upgrade rehearsal](#rehearse-an-upgrade-from-before-the-os-move).
Public releases use the qualified workflow below.

`update_test.py ISO PACKAGE OUTPUT` installs the previous release into disposable VM disks, stages the signed candidate, checks that it boots with the same identity and data disk contents, then verifies owner rollback to the previous system. The release workflow passes `--baseline-manifest` to check the installed baseline against the verified public update manifest. The updater uses a test-only TLS origin on a disposable attached disk with certificate verification enabled and no host networking. The separate fresh-install lane captures daemon storage telemetry and checks displayed capacity for the attached and absent volumes.

Private-access checks can also run without creating or signing an update:

```sh
python3 os/tests/vm/remote_test.py /disk-backed/stopped-iso-test \
  /disk-backed/remote-tools /disk-backed/remote-fixture/update-origin.raw \
  /disk-backed/new-remote-test
```

The source must be a stopped disposable `iso_test.py` installation with its generated
fixture password and result record. The command clones its disks and firmware into a
new directory; it does not boot or alter the original. Prepare the remote-tool package
with `private-access.test`, `test-tools.json` and `test-tools.nar`, then use
`update_fixture.prepare` to put it on an offline fixture disk. The fixture
checks SSH authentication, RDP TLS and desktop login, and VNC certificate
pinning, PAM login, the locked framebuffer and pointer delivery to the
shared console. It checks certificate persistence and owner port choices
after reboot. The release workflow runs the same check on its fresh
graphical install and after a signed upgrade. A clone run needs no signed
update. Production enrollment, Hub client sessions and active revocation
have separate acceptance steps.


### Updates automated tests

From the repository root, build the native updater, run the staging VM, and build the real EFI boot fixture with the pinned Nixpkgs input:

```sh
export ANIMA_OS_WORKSPACE="$PWD"
for target in update-package update-rust-vm update-boot-vm; do
  ANIMA_UPDATE_TARGET="$target" NIX_REMOTE=daemon nix \
    --extra-experimental-features 'nix-command flakes' build --impure --expr '
      let
        workspaceRoot = builtins.toPath (builtins.getEnv "ANIMA_OS_WORKSPACE");
        os = workspaceRoot + "/os";
        flake = builtins.getFlake ("path:" + toString os);
        pkgs = import flake.inputs.nixpkgs { system = builtins.currentSystem; };
      in import (os + ("/" + builtins.getEnv "ANIMA_UPDATE_TARGET" + ".nix"))
        { inherit pkgs workspaceRoot; }
    ' --out-link "/tmp/anima-$target" -L || exit 1
done

NIX_REMOTE=daemon python3 os/tests/vm/update_boot_test.py \
  /tmp/anima-update-boot-vm \
  "$HOME/.local/share/anima-os-prototype/update-boot-new"
```

Use a fresh disk-backed output directory with at least 32 GiB free. The boot runner requires the QEMU/OVMF tools described above, `nix-store`, `openssl`, `xz`, and `mkfs.ext4`. It exports the complete candidate closure, signs it with a synthetic fixture key, serves it over locally trusted HTTPS inside the isolated guest, and records `update-boot-results.json` and `serial.log` in the output directory.

The staging VM verifies signature/hash/downgrade refusal, locking, progress interruption and import/staging; its candidate is deliberately not bootable. The separate EFI fixture boots real A/B kernels on a persistent 1 GiB ESP, checks activation and health blessing, explicitly rolls back, then masks a candidate health dependency to prove two failed boots recover the previous system. Identity/work sentinels and an unselected disk must remain unchanged. Its headless services stand in for graphical health dependencies; it does not qualify the full graphical appliance, physical hardware or real enrollment.

`updates/package.py`, `publish.py`, `feed.py` and their Python tests remain publishing/test tools. The native updater package and its installed shell wrapper contain no Python runtime dependency. The Rust crate is the only updater; the earlier Python reference updater is removed (OS3-R15).

## Private remote access

The redesign configures SSH, RDP and VNC through the authenticated Anima link.
SSH listens on loopback port 22, RDP on loopback port 3389, and VNC on localhost
port 5900. No LAN/public firewall ports are opened. The live installer has no
remote service. These source settings still require installed-image qualification.

RDP and VNC target one persistent headless console, also displayed by the physical
viewer. Locking that console applies to its viewers; switching off the physical
screen does not stop hosted applications or agent work. RDP requires TLS and PAM
login; VNC uses certificate-authenticated X509Plain with PAM and the installation's `admin` account. Its independent identity is retained in `/persist/vnc/identity`; systemd supplies the certificate/key to the unprivileged listener as service credentials. Existing identity corruption fails startup rather than silently replacing a trusted key. The native gateway and hub use the independent VNC certificate pin. Installed
interoperability remains to be verified. Root and
blank-password remote login are disabled. End-to-end client compatibility,
authentication, revocation and headless operation remain acceptance requirements.

New hosted device creation enables SSH, RDP and VNC with the admin username.
Enrollment into an existing device preserves its settings and trust decisions.
Inventory separately reports installed service hints after local TCP reachability
checks; those hints do not establish authenticated protocol readiness.

An authorized Anima RDP or VNC session can request `viewOnly: true` through
`startSession`. This mode is fixed for that ticket. It keeps the display and
transport authentication available while the hub blocks control input, display
resize and data transfers. Use **Open view-only session** in the graphical
session toolbar to open a separate viewer. Installed shared-console acceptance
remains open.

A fresh install initializes all three private-link ports. If the first boot is
interrupted before publication, the next boot resumes the recorded setup.
Initialization preserves any existing port list, including an empty list. After
initialization completes, a missing list stays closed until the owner makes a
choice. The local console's Private remote access dialog can enable or disable
each protocol. An administrator can also use `sudo -u anima-daemon anima-link
ports -state /var/lib/anima-link off 5900` (or `22` / `3389`) and restore it with
`on`. Local choices and protocol identities persist across restart and system
updates.
Disabling a port closes existing private-link sessions for that protocol and
refuses new connections. Re-enabling the port permits fresh connections.
Other link ports and managed Code previews keep their own authorization.

## Publishing an OS release

The [preview release workflow](../.github/workflows/os-release.yml) hands
the matching ISO, signed update and VM reports to `os/release/channel.py`.
The publisher verifies the reports for the exact candidate and upgrade
baseline. It uploads the immutable artifacts under
`os/preview/x86_64-linux/<version>/` and verifies their public bytes before
advancing the feed pointers. The archive of each set goes under
`os/preview/x86_64-linux/sets/<set>/<version>/`.

The permanent website address `https://anima.ing/download/os` reads
`latest-iso.json` for the version, size and checksum. Confirm that
`/download/os?format=json` and the signed update feed name the released
version. Keep the artifact and qualification receipts.

## Automatic preview releases

OS3-R10 uses `.github/workflows/os-release.yml` on GitHub-hosted Ubuntu runners.
Changes to the OS, Rust workspace, link or toolchain on `dev` enqueue a release.
The merge conductor also dispatches this workflow: pushes made with its GitHub token
cannot trigger another push workflow. A source fingerprint skips already-published
inputs; failed runs remain visible and require a deliberate rerun rather than an
endless build loop. `main` and desktop/mobile feeds are not changed.

The `os-preview` environment supplies `OS_PREVIEW_SIGNING_KEY` (the existing key,
not a new identity) and `OS_RELEASE_CREDENTIALS` (the existing publisher env-file
format). Its deployment branch policy admits only the authorized release branch.
`ANIMA_OS_RELEASES=on` enables dispatch; changing it to `off` stops new releases.
`ANIMA_OS_RUNNER` optionally selects a larger **GitHub-hosted** Ubuntu runner.
The runner checks KVM and requires 64 GiB free after removing unused hosted SDKs.
Insufficient disk fails before the expensive build; it must not bypass VM checks.

One serialized workflow builds the matching ISO and signed closure, then fresh
runners verify the source revision, artifact hashes and generated input receipt
before booting a guest. The fresh-install runner checks the booted closure
against the signed update on the first installed boot and after reboot. The
upgrade runner tests the verified public ISO, the signed candidate, private
SSH/RDP/VNC and rollback with identity and work preserved. The Railpack
runner installs the same candidate offline and verifies that Node, Python
and Rust builds export runnable images from the installed closure. It
also checks that an unrecognized project selected for Railpack fails
before export, even when the project contains a Dockerfile.
Candidate artifacts last three days. Result JSON and screenshots last
fourteen days. VM disks, passwords, private fixture keys and raw serial
transcripts stay on the runner.

Publication requires all three passing VM reports for the exact candidate and tested
baseline. It checks the existing channel against that baseline, then verifies
the uploaded artifact bytes before advancing any pointer. Conditional
writes reject a concurrent publisher and older release versions. It writes the
feed of each set first, then the legacy feed, then `latest-iso.json`, so that a
published ISO always finds the feed of each set. The object pointers cannot be
changed as one transaction: a failure between writes is visible as a failed
release, and a rerun of the same qualified publication job can complete the
other pointers. Do not rebuild/re-sign a version to repair it.
The pipeline fails closed if the baseline ISO and update feed disagree.
Installed machines still require the owner's explicit activation/restart.

## Redesign controller checks

The installed appliance imports the Docker/resource policy, managed execution, rootless builds, shared graphical console and administration-terminal modules. The [execution package](packages/execution-package.nix) serves both the appliance and `checks.nix`. Admission has its own `maintenance` package check. The non-publishing OS workflow includes both Linux package builds alongside the existing controller VM matrix and follows changes to their daemon, inventory and remote-login dependencies. Package-only jobs do not require KVM.

After the operator's deferred-validation window, run `nix build --impure --file os/checks.nix execution maintenance --no-link -L` on Linux before installed-image qualification. These package builds do not prove workspace isolation, provider execution, remote preview routing, graphical session behavior or migration correctness. The existing release qualification still needs the redesign-specific acceptance cases before candidate promotion. No workflow has been dispatched as part of this source change.

The hosting-pressure service samples the hosting cgroup every five seconds.
New work and capacity offers require a clear sample from the last 15 seconds.
If sampling stops, existing work keeps running and its owners can still stop
or reconcile it. New capacity returns after the service reports a clear
observation and any pressure hold has recovered.

## Public dependency build qualification

Run the **OS source and controller checks** workflow with its `railpack`
input enabled. For a local run after building the unsigned candidate
from the current Git revision:

```sh
python3 os/release/qualification.py --unsigned /tmp/anima-os-candidate \
  --lane railpack --output /tmp/anima-os-railpack-run
```

The test installs offline, then boots the disposable disk with QEMU user
networking and no forwarded ports. It builds synthetic Node, Python and
Rust projects through the shipped rootless Railpack worker, verifies each
archive and its provenance, and imports and runs each image by digest
with networking disabled. It also checks that an unsupported Railpack
project leaves its detection reason in the authenticated console logs,
releases its reservation and exposes no artifact bytes. The build
guest has four vCPUs and 12 GiB of memory. Each build requests one CPU
and reserves 2 GiB for Rust or 512 MiB for Node and Python. It needs 64 GiB free
host storage and public registry and dependency access. Use the existing
`ANIMA_OS_RUNNER` setting when the default runner lacks capacity. A
completed disposable serial installation directory can also be used in
place of the ISO for local diagnostics.

Routed source grants, scoped build secrets, cache pressure and the
production Hosting handoff have separate acceptance journeys. The
release lane and the unsigned workflow run await installed qualification.
