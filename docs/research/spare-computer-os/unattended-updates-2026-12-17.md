# Unattended Anima OS updates: acceptance record

Date: 2026-12-17. Tasks: OS5-A2, OS5-A3, OS5-A4 of [spare-computer-os.md](../../proposals/spare-computer-os.md),
Section 18. Ruling: R-NEW-osautoupdate. Branch: `os/auto-update`.

This record gives the failure model, the automated checks and the state of each acceptance check of the brief. Each
acceptance check also has its entry in [need-human-testing.md](../../need-human-testing.md). No production device was
changed.

## Failure model

- **Hostile or broken input.** The folder of restart locks is writable by the daemon group. The reader opens entries
  with `O_NOFOLLOW`, reads only regular files, reads at most 256 bytes for each record, checks each job name, and
  refuses more than 256 entries (the restart then waits). A held lock with a record that it cannot read still holds,
  as "unnamed work". Container names come from Docker: they are cut to 48 characters and limited to 512 containers.
  The tables `/proc/net/tcp` and `tcp6` are parsed field by field; a property test gives them random text. The image
  policy must resolve into `/nix/store`; an owner file that does not parse blocks the activation.
- **Power loss.** Before the boot switch: the previous system starts, the candidate entry still has its first count,
  and the update stays staged once; a second such start quarantines it. During the gate: systemd-boot counts the
  start, and the second failed start falls back. Each state file is written by rename and `fsync`.
- **Races.** A lock taken while a restart closes the folder sees the marker `closed` after its rename and gives the
  lock up. The unattended attempt keeps the window of a person when one is set.
- **What is never logged.** The logs and receipts hold job labels, container names, ports, versions and times. They
  hold no token, key, address of a session or text of a session (LOG-007).
- **What is never done.** No deadline forces a restart (Decision 27). A lost hub link never causes a fallback
  (AOS-015). A release that fell back is never tried again automatically.

## Automated checks

`cargo clippy` (pedantic) and the unit tests of `anima-os-maintenance`, `anima-os-update` and `anima-daemon` cover:
the locks, the closed marker and the names (with property tests); the strategy of each Docker policy and label; the
drain record and its phases; the window in device time across midnight (with a property test); the parse of the
session tables (with a property test); the quarantine; and the retries of the gate with a sleep that the test
controls (pass at the fifth try after 120 s; 21 tries over 600 s). The VM test `os/tests/nixos/update-rust-vm.nix`
expects "Waiting on a work reservation", one interrupted start kept staged, and the second one quarantined.

## Acceptance on disposable VMs

The harness `os/tests/vm/unattended_test.py` runs checks 1 to 5 and the local part of check 6 on the real-EFI fixture
`os/tests/nixos/update-boot-vm.nix`, in a new output folder, with no host network. It publishes three signed
releases: the first one fails its gate (a masked unit), the second one is withdrawn after it is staged, and the third one
is good. It also serves a corrupted feed and a feed signed by an unknown key. It gives each command to the timer,
not to a person.

**Not run yet.** On 2026-12-17 the Nix daemon of the build computer was stopped and needs an administrator to start
it, so the fixture could not be built. The results go here when the run is done.

| Check | Covered by | Needs the contract | State |
| --- | --- | --- | --- |
| 1. Check, stage, activate and restart with no person | Harness | No | Not run |
| 2. A job and a live session hold the restart; it happens after they end, in the window | Harness | No | Not run |
| 3. A gate failure falls back, is quarantined and is not tried again | Harness | No | Not run |
| 4. A power loss during the activation and during the gate recovers | Harness | No | Not run |
| 5. A corrupted feed, an unsigned release and a withdrawn version are refused | Harness, with the format 2 feed of OS5-A5 | No | Not run |
| 6. Identity, enrolment, networks, `/persist` and workloads stay, and the device reports Expected offline | Harness for the files; steps for enrolment | Yes, for Expected offline (OD-AOS19) | Not run |
| 7. A fleet of three stops at the first failure | Not built | Yes, AOS-030 after U6 (OD-AOS19) | Waits |
| 8. A daemon-only release is never offered to Anima OS | Not built | U29 (R-897) and U6 | Waits |
