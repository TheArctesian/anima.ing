

# The situations of the product, after those of the start rule in check.py.
MISSING = "/nix/store/00000000000000000000000000000000-nixos-system-anima-gone/init"
JOINING = "5f1e0c52-7a7e-4d0b-9c55-3f1a2b6c7d8e"


def replicated(guest):
    """The work of the job after the data is on both drives."""
    guest.succeed("btrfs balance start -dconvert=raid1,soft -mconvert=raid1,soft /persist && btrfs scrub start -B /persist", timeout=1800)
    profiles = guest.succeed("btrfs filesystem df /persist")
    assert "single" not in profiles.replace("GlobalReserve, single", "") and "DUP" not in profiles, profiles


def begin_joining(guest):
    """The mark first, then the other drive is erased, as the job does it."""
    guest.succeed(
        f"echo {JOINING} > /boot/anima-joining.new && sync -f /boot && mv /boot/anima-joining.new /boot/anima-joining && sync -f /boot",
        f"wipefs -a {second}-part* {second} || true",
        *partitions("ANIMA_EFI2"),
        f"sfdisk --part-uuid {second} 2 {JOINING} && udevadm settle && test -e /dev/disk/by-partuuid/{JOINING}",
    )


def on_boot_partition(guest, drive, *commands):
    guest.succeed("mkdir -p /run/other", f"mount /dev/disk/by-id/virtio-DRIVE-{drive}-part1 /run/other", *commands,
                  "sync -f /run/other && umount /run/other")


# The boot files of the other drive.
guest, disks = boot("copy", **pair)
assert up(guest)[0] == "both"
guest.wait_until_succeeds("grep '\"state\":\"current\"' /persist/anima-drives/boot-copy.json", timeout=120)
assert boot_copy(guest) == (0, "unchanged")
current = guest.succeed("readlink -f /run/current-system").strip()
on_boot_partition(guest, "TWO",
                  "test \"$(ls /run/other/loader/entries)\" = anima-current.conf",
                  f"grep 'init={current}/init' /run/other/loader/entries/anima-current.conf",
                  "echo old > /run/other/loader/entries/anima-current.conf")
trial = json.dumps({"phase": "booting", "system": current, "previous": current})
guest.succeed(f"mkdir -p /persist/anima-updates && echo '{trial}' > /persist/anima-updates/state.json")
assert boot_copy(guest) == (3, None)
on_boot_partition(guest, "TWO", "grep old /run/other/loader/entries/anima-current.conf")
guest.succeed("rm /persist/anima-updates/state.json")
assert boot_copy(guest) == (0, "copied")
on_boot_partition(guest, "TWO", f"grep 'init={current}/init' /run/other/loader/entries/anima-current.conf")
guest.shutdown()
passed("the boot files of the proven system are on both drives, and those of a trial are not copied")

# The loader of an old copy asks for a system that the current drive does not have.
guest, disks = boot("make-old-loader", **pair)
assert up(guest)[0] == "both"
guest.wait_until_succeeds("grep '\"state\":\"current\"' /persist/anima-drives/boot-copy.json", timeout=120)
on_boot_partition(guest, "TWO", f"sed -i 's|init=[^ ]*|init={MISSING}|' /run/other/loader/entries/anima-current.conf")
guest.shutdown()
old_two = disks["two"]
guest, disks = boot("before-old-loader", one=disks["one"])
assert up(guest)[0] == "alone DRIVE-ONE missing"
guest.shutdown()
guest, disks = boot("old-loader", one=disks["one"], two=old_two, first="two")
refused(guest, "Remove the drive DRIVE-TWO")
unchanged(disks["two"])
passed("an old loader that asks for a system that is gone stops the start and names its drive")

# An installation from before the start rule gets it as an update.
guest, disks = boot("before-by-label", one=lone)
up(guest)
guest.succeed("sed -i 's/^default .*/default anima-b.conf/' /boot/loader/loader.conf && sync -f /boot")
guest.shutdown()
guest, disks = boot("by-label", one=disks["one"])
guest.wait_for_unit("multi-user.target", timeout=600)
guest.succeed("test ! -e /run/anima-drives && grep by-label/ANIMA_OS /etc/fstab && mountpoint /boot")
write(guest, "before-update")
guest.succeed(
    "cd /boot/loader/entries && (cat anima-b.conf; echo 'sort-key zz-anima'; echo 'version 1') > anima-current.conf",
    "cd /boot/loader/entries && (cat anima-a.conf; echo 'sort-key zz-anima'; echo 'version 2') > anima-candidate+2.conf",
    "rm /boot/loader/entries/anima-[ab].conf",
    "sed -i 's/^default .*/default anima-*.conf/' /boot/loader/loader.conf && sync -f /boot",
)
guest.shutdown()
by_label = disks["one"]
guest, disks = boot("updated", one=by_label)
state, waited = up(guest)
assert state == "single DRIVE-ONE" and waited < 10, (state, waited)
holds(guest, "first", "before-update")
guest.succeed("test -e /boot/loader/entries/anima-candidate+1-1.conf")
write(guest, "after-update")
guest.succeed("sed -i 's/^default .*/default anima-current.conf/' /boot/loader/loader.conf && sync -f /boot")
guest.shutdown()
guest, disks = boot("rolled-back", one=disks["one"])
guest.wait_for_unit("multi-user.target", timeout=600)
guest.succeed("test ! -e /run/anima-drives")
holds(guest, "first", "before-update", "after-update")
guest.shutdown()
passed("an installation that mounts by label starts with the new rule, with no wait, and can go back")

# The same update, but the new version cannot start. Nobody is at the computer.
guest, disks = boot("make-bad-trial", one=by_label)
up(guest)
guest.succeed(
    "cd /boot/loader/entries && mv anima-candidate*.conf anima-candidate+2.conf",
    f"sed -i 's|init=[^ ]*|init={MISSING}|' /boot/loader/entries/anima-candidate+2.conf && sync -f /boot",
)
guest.shutdown()
guest, disks = boot("bad-trial", one=disks["one"], restarts=True)
guest.wait_for_console_text("anima-drives: stopped: .*does not have the system")
guest.wait_for_unit("multi-user.target", timeout=900)
guest.succeed("test ! -e /run/anima-drives && test -e /boot/loader/entries/anima-candidate+0-2.conf")
holds(guest, "first", "before-update")
guest.shutdown()
passed("a new version that stops at the start gives way to the previous one by itself")

# Power cuts while one drive becomes two.
guest, disks = boot("turn-on", one=lone, two=blank)
assert up(guest)[0] == "single DRIVE-ONE"
write(guest, "before-joining")
begin_joining(guest)
guest.succeed(
    f"btrfs device add -f {second}-part2 /persist",
    "systemd-run --unit=convert btrfs balance start -mconvert=raid1 -dconvert=raid1 /persist",
)
time.sleep(3)
guest.crash()
guest, disks = boot("turn-on-cut", **disks)
state, waited = up(guest)
assert state == "joining DRIVE-ONE DRIVE-TWO" and waited < 10, (state, waited)
guest.wait_until_succeeds("btrfs balance status /persist | grep 'No balance found'", timeout=1800)
replicated(guest)
on_boot_partition(guest, "TWO", "test ! -e /run/other/EFI/BOOT/BOOTX64.EFI")
assert boot_copy(guest) == (0, "copied")
guest.crash()
guest, disks = boot("turn-on-from-new", **disks, first="two")
assert up(guest)[0] == "joining DRIVE-ONE DRIVE-TWO"
on_boot_partition(guest, "ONE", "rm /run/other/anima-joining")
guest.shutdown()
guest, disks = boot("turned-on", **disks)
assert up(guest)[0] == "both"
holds(guest, "first", "before-joining")
guest.shutdown()
passed("a power cut while one drive becomes two does not stop the start, and the work goes on")

# Power cuts while an old copy is made new. The two drives are far apart then.
guest, disks = boot("repair-start", **returned)
assert up(guest)[0] == "alone DRIVE-ONE old-copy"
begin_joining(guest)
guest.succeed(f"btrfs replace start -f 2 {second}-part2 /persist")
# The command ends before the work begins. Cut only when the new drive says that it is being filled.
guest.wait_until_succeeds(f"sync && btrfs inspect-internal dump-super {second}-part2 | grep -E '^dev_item.devid\\s+0$'", timeout=60)
guest.crash()
half_filled = disks
guest, disks = boot("repair-cut", **disks)
state, waited = up(guest)
assert state == "joining DRIVE-ONE DRIVE-TWO" and waited < 10, (state, waited)
guest.succeed("dmesg | grep 'DRIVE-TWO id 0,'")
guest.wait_until_succeeds("btrfs replace status -1 /persist | grep finished", timeout=1800)
replicated(guest)
assert boot_copy(guest) == (0, "copied")
guest.crash()
joined = disks
guest, disks = boot("repair-from-new", **joined, first="two")
assert up(guest)[0] == "joining DRIVE-ONE DRIVE-TWO"
holds(guest, "first", "on-one", "after-return")
# The new copy then runs alone once, in place of a start without drive one.
guest.succeed("echo 5 > /boot/anima-alone && sync -f /boot")
guest.shutdown()
guest, disks = boot("joining-split", **disks)
refused(guest, "each ran without the other")
unchanged(disks["one"])
unchanged(disks["two"])
guest, disks = boot("joining-absent", one=joined["one"])
state, waited = up(guest)
assert state == "alone DRIVE-ONE missing" and waited >= 60, (state, waited)
holds(guest, "first", "on-one", "after-return")
guest.shutdown()
passed("a power cut during a repair does not stop the start, and a new copy that ran alone does")
