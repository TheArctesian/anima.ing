# Record: AX20, Syncthing as the engine of the shared project folder (2026-12-03)

| Item | Value |
| --- | --- |
| Document | A record of one measurement (task AX20). It adds no requirement (PLN-010). |
| Version | 1 |
| Date | 2026-12-03 |
| Status | Complete as a record: each row has a result. Windows, a real VPN and the real link are not tested. |
| Owner of the result | [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md), Section 6.9 (AXT-056 to AXT-059, AXT-077, AXT-081), Section 8.5 and tasks AX20 and AX24 |
| Measured | Syncthing 2.1.7, the official release |
| Language | ASD-STE100 Simplified Technical English (STE) |

The session that made this record changed no product code. It approved nothing. It used only synthetic files. It did not connect to an Anima hub or to a cloud account.

## 1. Result

The task passes its condition: each row of Section 2 has a result. This does not say that the design is complete. The main findings are these.

1. The star works on macOS and Linux. A device can run with no sync listener.
2. An empty list of listen addresses is not safe. Syncthing then uses its default, which listens on all addresses and starts a relay (Section 3).
3. The lines of AXT-058 have gaps: a `.git` file is synced, upper-case names are synced on Linux, and `id_*` also excludes ordinary files (Section 5).
4. A delete on the disk of the hub peer does not go to the trash (Section 6).
5. The loopback interface with no password gives the full configuration and the API key to a local process, and on Linux also to another user (Section 8).

## 2. Results

The words of the Result column:

- **works**: the session saw the behaviour that the Item column names.
- **refused**: the session tried it, and Syncthing refused it or did not do it.
- **not tested**: the session did not run it.

Machines:

- **M1**: a MacBook Pro (Mac17,9, Apple M5 Pro), macOS 27.3 (26C5047e), arm64. Syncthing ran as processes of one user.
- **L1**: Linux arm64 containers of the official image on Docker Desktop 29.9.3 (a `linuxkit` virtual machine) on M1. This is not a physical Linux computer. The architecture amd64 was not run.
- **W0**: no Windows machine was available to the session. Each Windows row is "not tested" for this reason only.

| ID | Item | Platform | Result | Syncthing | Date | Machine | Section |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Three peers in a star sync files; each device dials only the hub peer | macOS | works | 2.1.7 | 2026-12-03 | M1 | 3 |
| S1 | Three peers in a star sync files; each device dials only the hub peer | Linux | works | 2.1.7 | 2026-12-03 | L1 | 3 |
| S1 | Three peers in a star sync files; each device dials only the hub peer | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 3 |
| S2 | A device runs with no sync listener | macOS | works | 2.1.7 | 2026-12-03 | M1 | 3 |
| S2 | A device runs with no sync listener | Linux | works | 2.1.7 | 2026-12-03 | L1 | 3 |
| S2 | A device runs with no sync listener | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 3 |
| S3 | Hub peer listens on one chosen address only (stand-in for a VPN interface) | macOS | works | 2.1.7 | 2026-12-03 | M1 | 3 |
| S3 | Hub peer listens on one chosen address only (stand-in for a VPN interface) | Linux | works | 2.1.7 | 2026-12-03 | L1 | 3 |
| S3 | Hub peer listens on one chosen address only (stand-in for a VPN interface) | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 3 |
| S4 | Hub peer on a real VPN of a self-hosted hub | macOS | not tested | 2.1.7 | 2026-12-03 | M1 | 9 |
| S4 | Hub peer on a real VPN of a self-hosted hub | Linux | not tested | 2.1.7 | 2026-12-03 | L1 | 9 |
| S4 | Hub peer on a real VPN of a self-hosted hub | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 9 |
| S5 | Sync through a test link (plain TCP relay, a stand-in) | macOS | works | 2.1.7 | 2026-12-03 | M1 | 3 |
| S5 | Sync through a test link (plain TCP relay, a stand-in) | Linux | works | 2.1.7 | 2026-12-03 | L1 | 3 |
| S5 | Sync through a test link (plain TCP relay, a stand-in) | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 3 |
| S6 | Sync through the real Anima link or Tailcat of a hosted hub (R-250) | macOS | not tested | 2.1.7 | 2026-12-03 | M1 | 9 |
| S6 | Sync through the real Anima link or Tailcat of a hosted hub (R-250) | Linux | not tested | 2.1.7 | 2026-12-03 | L1 | 9 |
| S6 | Sync through the real Anima link or Tailcat of a hosted hub (R-250) | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 9 |
| S7 | A Linux hub peer and a Mac device sync | macOS | works | 2.1.7 | 2026-12-03 | M1 | 3 |
| S7 | A Linux hub peer and a Mac device sync | Linux | works | 2.1.7 | 2026-12-03 | L1 | 3 |
| S7 | A Linux hub peer and a Mac device sync | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 3 |
| C1 | Two edits keep both versions; the conflict copy reaches each peer | macOS | works | 2.1.7 | 2026-12-03 | M1 | 4 |
| C1 | Two edits keep both versions; the conflict copy reaches each peer | Linux | works | 2.1.7 | 2026-12-03 | L1 | 4 |
| C1 | Two edits keep both versions; the conflict copy reaches each peer | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 4 |
| C2 | The ID in the conflict name is the device that wrote the content of the copy | macOS | refused | 2.1.7 | 2026-12-03 | M1 | 4 |
| C2 | The ID in the conflict name is the device that wrote the content of the copy | Linux | refused | 2.1.7 | 2026-12-03 | L1 | 4 |
| C2 | The ID in the conflict name is the device that wrote the content of the copy | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 4 |
| C3 | A change wins over a delete of the same file | macOS | works | 2.1.7 | 2026-12-03 | M1 | 4 |
| C3 | A change wins over a delete of the same file | Linux | works | 2.1.7 | 2026-12-03 | L1 | 4 |
| C3 | A change wins over a delete of the same file | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 4 |
| I1 | The lines of AXT-058 exclude the lower-case test files | macOS | works | 2.1.7 | 2026-12-03 | M1 | 5 |
| I1 | The lines of AXT-058 exclude the lower-case test files | Linux | works | 2.1.7 | 2026-12-03 | L1 | 5 |
| I1 | The lines of AXT-058 exclude the lower-case test files | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 5 |
| I2 | The lines of AXT-058 exclude upper-case forms (`.ENV`, `KEY.PEM`) | macOS | works | 2.1.7 | 2026-12-03 | M1 | 5 |
| I2 | The lines of AXT-058 exclude upper-case forms (`.ENV`, `KEY.PEM`) | Linux | refused | 2.1.7 | 2026-12-03 | L1 | 5 |
| I2 | The lines of AXT-058 exclude upper-case forms (`.ENV`, `KEY.PEM`) | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 5 |
| I3 | The line `.git/` excludes a `.git` file (a linked worktree) | macOS | refused | 2.1.7 | 2026-12-03 | M1 | 5 |
| I3 | The line `.git/` excludes a `.git` file (a linked worktree) | Linux | refused | 2.1.7 | 2026-12-03 | L1 | 5 |
| I3 | The line `.git/` excludes a `.git` file (a linked worktree) | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 5 |
| I4 | Changed lines (`(?i)`, no end slash, `#include`) exclude each tested form | macOS | not tested | 2.1.7 | 2026-12-03 | M1 | 5 |
| I4 | Changed lines (`(?i)`, no end slash, `#include`) exclude each tested form | Linux | works | 2.1.7 | 2026-12-03 | L1 | 5 |
| I4 | Changed lines (`(?i)`, no end slash, `#include`) exclude each tested form | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 5 |
| T1 | A delete and an overwrite from a device go to the trash of the hub peer | macOS | works | 2.1.7 | 2026-12-03 | M1 | 6 |
| T1 | A delete and an overwrite from a device go to the trash of the hub peer | Linux | works | 2.1.7 | 2026-12-03 | L1 | 6 |
| T1 | A delete and an overwrite from a device go to the trash of the hub peer | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 6 |
| T2 | A restore through the REST interface returns the file to the device | macOS | works | 2.1.7 | 2026-12-03 | M1 | 6 |
| T2 | A restore through the REST interface returns the file to the device | Linux | works | 2.1.7 | 2026-12-03 | L1 | 6 |
| T2 | A restore through the REST interface returns the file to the device | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 6 |
| T3 | The trash keeps more than one old version of one path | macOS | not tested | 2.1.7 | 2026-12-03 | M1 | 6 |
| T3 | The trash keeps more than one old version of one path | Linux | refused | 2.1.7 | 2026-12-03 | L1 | 6 |
| T3 | The trash keeps more than one old version of one path | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 6 |
| T4 | A delete on the disk of the hub peer goes to the trash | macOS | refused | 2.1.7 | 2026-12-03 | M1 | 6 |
| T4 | A delete on the disk of the hub peer goes to the trash | Linux | refused | 2.1.7 | 2026-12-03 | L1 | 6 |
| T4 | A delete on the disk of the hub peer goes to the trash | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 6 |
| T5 | The clean-out removes a file after 30 days | macOS | not tested | 2.1.7 | 2026-12-03 | M1 | 9 |
| T5 | The clean-out removes a file after 30 days | Linux | not tested | 2.1.7 | 2026-12-03 | L1 | 9 |
| T5 | The clean-out removes a file after 30 days | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 9 |
| F1 | Global discovery is off | macOS | works | 2.1.7 | 2026-12-03 | M1 | 7 |
| F1 | Global discovery is off | Linux | works | 2.1.7 | 2026-12-03 | L1 | 7 |
| F1 | Global discovery is off | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 7 |
| F2 | Local discovery is off (no UDP socket on port 21027) | macOS | works | 2.1.7 | 2026-12-03 | M1 | 7 |
| F2 | Local discovery is off (no UDP socket on port 21027) | Linux | works | 2.1.7 | 2026-12-03 | L1 | 7 |
| F2 | Local discovery is off (no UDP socket on port 21027) | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 7 |
| F3 | Public relays are off | macOS | works | 2.1.7 | 2026-12-03 | M1 | 7 |
| F3 | Public relays are off | Linux | works | 2.1.7 | 2026-12-03 | L1 | 7 |
| F3 | Public relays are off | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 7 |
| F4 | NAT traversal and STUN keep-alive are off | macOS | works | 2.1.7 | 2026-12-03 | M1 | 7 |
| F4 | NAT traversal and STUN keep-alive are off | Linux | works | 2.1.7 | 2026-12-03 | L1 | 7 |
| F4 | NAT traversal and STUN keep-alive are off | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 7 |
| F5 | Usage and crash reports: the off values are accepted and read back | macOS | works | 2.1.7 | 2026-12-03 | M1 | 7 |
| F5 | Usage and crash reports: the off values are accepted and read back | Linux | works | 2.1.7 | 2026-12-03 | L1 | 7 |
| F5 | Usage and crash reports: the off values are accepted and read back | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 7 |
| F6 | Automatic upgrade is off | macOS | works | 2.1.7 | 2026-12-03 | M1 | 7 |
| F6 | Automatic upgrade is off | Linux | works | 2.1.7 | 2026-12-03 | L1 | 7 |
| F6 | Automatic upgrade is off | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 7 |
| F7 | A manual upgrade request cannot contact a release server | macOS | refused | 2.1.7 | 2026-12-03 | M1 | 7 |
| F7 | A manual upgrade request cannot contact a release server | Linux | works | 2.1.7 | 2026-12-03 | L1 | 7 |
| F7 | A manual upgrade request cannot contact a release server | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 7 |
| F8 | The off values stay after a restart | macOS | not tested | 2.1.7 | 2026-12-03 | M1 | 7 |
| F8 | The off values stay after a restart | Linux | works | 2.1.7 | 2026-12-03 | L1 | 7 |
| F8 | The off values stay after a restart | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 7 |
| G1 | GUI and REST listen on loopback only | macOS | works | 2.1.7 | 2026-12-03 | M1 | 8 |
| G1 | GUI and REST listen on loopback only | Linux | works | 2.1.7 | 2026-12-03 | L1 | 8 |
| G1 | GUI and REST listen on loopback only | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 8 |
| G2 | A request with a wrong `Host` header, or with no key and no cookie, is refused | macOS | works | 2.1.7 | 2026-12-03 | M1 | 8 |
| G2 | A request with a wrong `Host` header, or with no key and no cookie, is refused | Linux | works | 2.1.7 | 2026-12-03 | L1 | 8 |
| G2 | A request with a wrong `Host` header, or with no key and no cookie, is refused | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 8 |
| G3 | With no GUI password, a local process without the API key cannot read the configuration | macOS | refused | 2.1.7 | 2026-12-03 | M1 | 8 |
| G3 | With no GUI password, a local process without the API key cannot read the configuration | Linux | refused | 2.1.7 | 2026-12-03 | L1 | 8 |
| G3 | With no GUI password, a local process without the API key cannot read the configuration | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 8 |
| G4 | With a GUI password, the cookie method of G3 is refused | macOS | not tested | 2.1.7 | 2026-12-03 | M1 | 8 |
| G4 | With a GUI password, the cookie method of G3 is refused | Linux | works | 2.1.7 | 2026-12-03 | L1 | 8 |
| G4 | With a GUI password, the cookie method of G3 is refused | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 8 |
| G5 | GUI and REST on a Unix socket, set in `config.xml`, with no TCP port | macOS | works | 2.1.7 | 2026-12-03 | M1 | 8 |
| G5 | GUI and REST on a Unix socket, set in `config.xml`, with no TCP port | Linux | works | 2.1.7 | 2026-12-03 | L1 | 8 |
| G5 | GUI and REST on a Unix socket, set in `config.xml`, with no TCP port | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 8 |
| G6 | GUI on a Unix socket, set with `STGUIADDRESS` | macOS | not tested | 2.1.7 | 2026-12-03 | M1 | 8 |
| G6 | GUI on a Unix socket, set with `STGUIADDRESS` | Linux | refused | 2.1.7 | 2026-12-03 | L1 | 8 |
| G6 | GUI on a Unix socket, set with `STGUIADDRESS` | Windows | not tested | 2.1.7 (not run) | 2026-12-03 | None (W0) | 8 |

Row S7 is one test with two sides: the Mac result is the Mac device, and the Linux result is the Linux hub peer.

## 3. Method and the star (AXT-057)

**Releases.**

- macOS: `syncthing-macos-arm64-v2.1.7.zip` from the GitHub release `v2.1.7` of `syncthing/syncthing`. Its SHA-256 is `2df075b463231a307c91da657157beaed06383a941ba7ea04d33d536e3c4af38`, equal to the line in `sha256sum.txt.asc`. `codesign --verify` passed (Developer ID of Kastelo AB, team `LQE5SYM783`). The PGP signature of the checksum file was not checked.
- Linux: the image `syncthing/syncthing:2.1.7`, digest `sha256:2b71da7c0d0a91a6ae5285ad079226fecc0a365d08b27720e1f7037b018f7546`. Its program is a `noupgrade` build.

**Setup.** Each peer got a configuration from `syncthing generate`. The session changed it before the first start (Section 7). Folders and devices were then added through the REST interface. The program was started with `serve`, not through the entry script of the image, except for the test of the image defaults.

**Networks.** On L1, the hub peer and device A were on one internal Docker network. Device B was on a second internal network and reached the hub peer only through a relay container. On M1, all peers used `127.0.0.1`. For row S7 only, one container published the sync port on `127.0.0.1` of M1; its Docker network was a normal bridge, which has a route out.

**Observed.**

- Each device made the connection (`tcp-client`); the hub peer accepted it (`tcp-server`). A file from one device reached the other through the hub peer.
- The hub peer held each device with the address `dynamic`. With discovery off, it has no address to dial.
- With `<listenAddress></listenAddress>` (one empty value), a device had no sync socket. It had only its GUI socket. The value stayed after a restart on L1.
- With **no** `listenAddress` element, Syncthing used `default`: TCP and QUIC on all addresses, port 22000. The same occurred after the REST interface got an empty list (`[]`) and the program started again (L1). On M1, one probe with no element listened on all addresses for about 10 seconds. It had no folder and no peer, and discovery, relays and NAT were off.
- A device with a listener on `127.0.0.1` (device B) also synced.
- L1: the hub peer listened on one address of one network. A connection to its address on a second network was refused. A connection to port 22000 of device A was refused.
- On M1, the "one chosen address" of row S3 is `127.0.0.1`. This shows less than the L1 test.
- Through the relay, the hub peer sees the address of the relay, not the address of the device. The device identity is the Syncthing device ID in TLS.
- A relay that ends on the machine of the hub can deliver to a hub peer that listens on loopback only (M1). The real link was not run, so this record does not say that the link does this.
- Row S7: Linux had files `Readme.txt` and `readme.txt` in one directory. The Mac got one of them. For the other it gave a pull error ("uses different upper or lowercase characters") and left a temporary file `.syncthing.Readme.txt.tmp`.

## 4. Conflict copies (AXT-059)

Method: both devices paused the hub peer, both changed the same file, then both resumed. On L1, device B wrote later. On M1, device A wrote later.

| Original | Conflict copy |
| --- | --- |
| `doc.txt` | `doc.sync-conflict-20261204-044258-2WAPLLI.txt` |
| `sheet.tar.gz` | `sheet.tar.sync-conflict-20261204-044258-2WAPLLI.gz` |
| `noext` | `noext.sync-conflict-20261204-044258-2WAPLLI` |
| `.dotfile` | `.sync-conflict-20261204-044258-2WAPLLI.dotfile` |

- The form is `<name without the last extension>.sync-conflict-<date>-<time>-<7 characters of a device ID>.<last extension>`.
- The date and time are the local time of the machine that renamed the file. The containers use UTC, so L1 names show 2026-12-04 for a run on the evening of 2026-12-03.
- The later change kept the original name, in both directions.
- The 7 characters were the ID of the device that wrote the **winning** version, not of the device that wrote the content of the copy (L1 and M1). The client must not use them as the author of the copy.
- A file that starts with a dot loses its name in the copy (`.dotfile`). A page that finds the original from the name must handle this.
- Two equal changes made no conflict copy (L1 only).
- The default of `maxConflicts` is 10 for each file. The session did not test the limit.

## 5. The ignore file (AXT-058)

Test lines, one for each line of the file `.stignore`: `.git/`, `.env`, `.env.*`, `*.pem`, `*.key`, `id_*`, `node_modules/`.

- Excluded on L1 and M1, at the top and in a subdirectory: files in `.git/`, `.env`, `.env.local`, `*.pem`, `*.key`, `id_rsa`, `id_ed25519`, files in `node_modules/`.
- Synced on L1 and M1: a file with the name `.git` (the pointer of a linked worktree or a submodule). Also synced: `.envrc` and a **file** with the name `node_modules`, which no line names.
- `id_*` also excluded `id_mapping.csv`.
- Case: Linux synced `.ENV`, `KEY.PEM` and `ID_RSA`. macOS excluded `.ENV`, `KEY.PEM`, `ID_RSA`, `.Git/config` and `Node_Modules/x`. One Linux peer without `(?i)` can send such a file to each other peer.
- Changed lines on L1: `(?i).git`, `(?i).env`, `(?i).env.*`, `(?i)*.pem`, `(?i)*.key`, `(?i)id_*`, `(?i)node_modules`, `#include shared.stignore`. They excluded the `.git` file, the upper-case names and a pattern from the included file. They also exclude a file with the name `node_modules`.
- An exception works when it comes first: `!id_mapping.csv` before `(?i)id_*` synced that file (L1).
- `.stignore` is **not** synced. Each peer needs its own file. A file that `#include` names can be a synced file, but then each peer that can write the folder can change it.
- A device with no `.stignore` offered its `.env` to the hub peer. The hub peer did not pull it, and the other device did not get it. But the index of the hub peer then held the name, size data and block hashes of that file. The sender showed 100% complete, with no sign that the file was ignored.
- `POST /rest/db/ignores` replaces the whole list. It does not add to it.

## 6. Trash-can versioning (AXT-077)

Setting: versioning type `trashcan`, `cleanoutDays` 30, on the folder of the hub peer only.

- A delete, an overwrite and a directory removal (L1 only) on a device moved the old version to `.stversions/` of the hub peer, at the same relative path. The devices got no `.stversions/`.
- The trash holds an overwritten version too, not only deleted files.
- It keeps **one** version for each path. A second delete of the same path replaced the first old version (L1).
- A delete directly on the disk of the hub peer reached the devices and made **no** trash copy. From this, the session infers that a hub API, CLI or MCP delete that writes the hub directory itself gets no trash from Syncthing. No hub code was run.
- `GET /rest/folder/versions` listed the old versions. `POST` to the same path restored one, and the devices got it. The restored entry then left the trash.

## 7. Configuration (AXT-056)

Values that the session set before the first start: `globalAnnounceEnabled`, `localAnnounceEnabled`, `relaysEnabled`, `natEnabled`, `crashReportingEnabled`, `startBrowser` and `announceLANAddresses` false; `urAccepted` -1; `autoUpgradeIntervalH` 0; `stunKeepaliveStartS` 0. Each run also had `STNOUPGRADE=1` and `--no-upgrade`.

- The REST interface gave these values back. On L1 they stayed after a restart.
- The sockets showed no UDP port 21027 and no relay or QUIC listener. On L1, the only other sockets were those of the Docker DNS resolver. On M1, `lsof` showed loopback TCP sockets only. These are samples. The session captured no packets, and it did not wait for the time of a first usage report (`urInitialDelayS` 1800).
- Linux image: an upgrade request got `501 upgrade unsupported`.
- macOS: `GET /rest/system/upgrade` got 501. `POST` got 500 and the log shows that Syncthing tried to read `releasesURL`. The session had first set that value to a closed loopback port. So `STNOUPGRADE` stops the automatic upgrade, but not this request.
- Default values from `generate`, for contrast: global and local discovery, relays, NAT, crash reports on; automatic upgrade each 12 hours.
- Image defaults, with no network: GUI on **all** addresses (`STGUIADDRESS=0.0.0.0:8384` in the image), TCP and QUIC on all addresses, local discovery on UDP 21027, and attempts to reach the public relay server.

## 8. GUI and REST on loopback (AXT-008, AXT-081)

- The GUI listened on `127.0.0.1`. From another container (L1) and through the LAN address of the Mac, a connection did not succeed.
- A request with no key and no cookie, or with a wrong key, got `403 CSRF Error`. A wrong `Host` header got `403 Host check error`.
- With no password: a local process read `/`, kept the CSRF cookie, sent it back as a header and got `/rest/config` with status 200. On M1 the answer holds the API key. On L1 a process of another user (UID 65534) did the same and got 200. So loopback is not a boundary between users of one machine.
- `/rest/noauth/health` and `/metrics` answered without a key (L1).
- With a GUI user and password, the cookie method got 403 (L1). The API key still worked (M1).
- With `<address>` set to an absolute path in `config.xml`, the GUI listened on a Unix socket and opened no TCP port. The socket mode was `srwxr-xr-x`. A connection by another user was not tested.
- L1: `STGUIADDRESS` set to a path did **not** make a Unix socket. The GUI listened on a random TCP port on **all** addresses.
- The configuration file and the key had mode 600.

## 9. Not tested

- Windows: each item.
- A real VPN interface (NET-003). A Docker network and loopback are stand-ins.
- The real link or Tailcat of a hosted hub (HMD-048, R-250), and its port for the sync. The TCP relay of this record does not show its time limits, its reconnect behaviour or its authentication.
- A physical Linux computer, amd64, and the file systems of such a computer.
- The 30-day clean-out of the trash.
- Network loss, large files, many files, and a long run.

## 10. Findings for the design (no requirement; for AX21, AX22 and AX24)

- AXT-057: the written configuration needs one empty listen address on a device, not an empty list. The test of the written file can check this.
- AXT-058: its lines need decisions on case, on `.git` as a file, on the width of `id_*`, and on how each peer gets the same `.stignore`. Its open question (can the operator remove a default pattern?) stays open; a negation line before the pattern is the mechanism that was seen.
- AXT-059: the ID in a conflict name is not the author of the copy.
- AXT-077: deletes through the hub need their own trash, or must reach the hub peer as a change from another peer. The one-version limit needs a decision.
- AXT-056 and R-249: on macOS, a person or program with GUI access can ask for an upgrade.
- AXT-081 and Section 8.5: the refusal of the GUI port is needed. A GUI password or a Unix socket in `config.xml` is a stronger limit than loopback alone. The sync port of a peer is also an Anima port on that machine.
- AXT-003 and AXT-029: a recipe must not use the image defaults, and must not set a Unix socket with `STGUIADDRESS`.

## 11. Clean-up

The session removed its containers, networks, volumes and the image that it pulled (each with the prefix `ax20-`, or made by those containers), and stopped its processes on M1. It installed nothing and added no autostart.
