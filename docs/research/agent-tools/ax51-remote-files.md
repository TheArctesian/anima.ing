# AX51: the files tunnel on real OpenSSH, and the base of a remote file drop

| Item | Value |
| --- | --- |
| Task | AX51 of [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md), Section 10 |
| Version | 1.0 |
| Date | 2026-12-03 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Record. It adds no requirement and does not set O-4 of need-human-testing.md. |
| Code | `origin/dev` at `eea3ae897` |
| Machine | Stephens-MacBook-Pro.local, macOS 27.3, arm64 |

## Method

A real hub ran on loopback with a throwaway PostgreSQL server, in a throwaway test that is not
merged. The real `anima` command (debug build) made the device, stored a throwaway SSH key and
accepted the host key. Two real OpenSSH servers on loopback were the devices:

- **Mac:** `/usr/sbin/sshd` (OpenSSH 10.5p1) with a temporary configuration, as an unprivileged
  process, with `/usr/libexec/sftp-server`.
- **Linux:** a Debian 13 container (arm64) on the same machine, OpenSSH 10.0p2
  Debian-7+deb13u4. `/srv/small` was a file system of 5 MiB.

The build of this test also held `ratatui` (task TU1). It changes no code of the files tunnel.
Not covered: the application, a hosted hub, the link, a VPN, a second computer, and Windows.
Thus O-4 stays Open.

## Files tunnel and `anima files`

| Item | Mac | Linux | Note |
| --- | --- | --- | --- |
| `anima files ls` | works | works | An empty folder. |
| `anima files put`, 20 MB | works | works | |
| `anima files get`, 20 MB | works | works | The bytes were equal. |
| Upload to a name that exists: `EXISTS` | works | works | Exit code 6. |
| Download of no file: `NOT_FOUND` | works | works | Exit code 3. |
| Folder with no access: `DENIED` | works | works | Exit code 5. |
| `UPLOAD_OFF` and `DOWNLOAD_OFF` | works | works | Set with `device update`. Exit code 5. |
| Audit entry for each transfer | works | works | `upload` and `download` with `path`, `size`, `bytes`, `outcome`, `reason`, `sessionId`. No content. |
| Relative path | not tested | works | `relative.bin` landed in the home folder of the SSH user. Not run on the Mac, so that the test did not write into a real home folder. |
| Upload into a folder that does not exist | refused | refused | `NOT_FOUND`. The tunnel has no message that makes a folder. |
| The event log text, and a Warning event for a failed transfer | not tested | not tested | Only the audit entries were read. |

## RA-038 (temporary name, rename, free space)

| Item | Mac | Linux | Note |
| --- | --- | --- | --- |
| Temporary name, then rename | refused | refused | Not built. During an upload, a part of the file was at the target name. |
| Client killed in the upload: no part file stays | works | works | The hub removed the part file. Audit outcome `cancelled`. |
| SSH session of the device killed in the upload: no part file stays | refused | refused | A part file stayed at the target name (1.6 MB of 600 MB on the Mac, 0.9 MB on Linux). The command ended with exit code 7. The audit outcome was `failed` on the Mac and `cancelled` on Linux. A new upload to the name then gets `EXISTS`. |
| Free-space check before the first byte | not tested | refused | Not built. 20 MB into 5 MiB: 5 MB moved, then the hub removed the part file (audit `failed`). The command said "the session ended", not that the disk was full. The Mac had no small file system. |

## The inbox of AXT-092

| Item | Mac | Linux | Note |
| --- | --- | --- | --- |
| The hub or the command makes `.anima/inbox/` | refused | refused | No message makes a folder. This needs a change of K4 Section 9, or a different way. |
| A path with `..` stays in the folder | refused | refused | The file landed outside the folder. This is correct for the file panel, and wrong for an inbox. |
| A folder that is a symbolic link keeps the file inside | refused | refused | The upload followed the link and landed outside. |

## Work machine and same computer

Read in the code, not run.

| Item | Result | Note |
| --- | --- | --- |
| A Code thread names its work machine | works | `AgentThreadSummary.deviceId` (K1) is the hub device. A start target names a `device` too. |
| A drop onto a Code thread that goes to the work machine | not tested | Not built. The composer takes dropped files as attachments (`lib/code/composer/attachments/`). How that path meets AXT-090 is not decided. |
| The check that the thread's device is not this computer | refused | No dependable check exists for AXT-090 and `SAME_MACHINE`. See below. |

The client has three partial ways:

1. `thisComputerDevice.id` (`lib/desktop/daemon/`): the device whose host is the address of this
   computer on the link. It is set only after the watch of the daemon mark finds the device, only
   when the device reads its metrics from the daemon.
2. `readThisMachine` (`lib/desktop/this-machine.ts`): the VPN address of this computer, compared
   with the host of the device. It gives nothing when the hub is on this computer.
3. `deviceHere` (`lib/desktop/daemon/here.ts`): the link address; it can answer "ambiguous".

A browser or a phone cannot do the check, and the command line has none. A wrong answer "not the
same computer" uploads a file to the computer that has it already. A wrong answer "the same
computer" gives a program a path that does not exist there. A drop needs one function with an
explicit "not known" answer; for "not known" it must upload.

## For the later tasks

- AX54 (RA-038): also remove or never create the part file when the device connection fails.
- AX55 and the grant of AXT-096: the inbox needs its own checks; see
  [AX63](ax63-agent-transfer-review.md).
