# The driver of two-drives-vm.nix, with check-product.py and check-doubt.py after it. The names in capitals come from there.
import json
import pathlib
import subprocess
import tempfile
import time

work = pathlib.Path(tempfile.mkdtemp())
SYSTEM_OFFSET = 1025 * 1024 * 1024  # where partition 2 begins (image.nix)
second = "/dev/disk/by-id/virtio-DRIVE-TWO"
results: list[str] = []
SLOTS = ("one", "two", "three", "slow")  # "slow" keeps the initrd busy for 45 s (two-drives-vm.nix)


def fork(source, name):
    """A new drive that starts as a copy of `source`; `source` itself never changes again."""
    target = work / f"{name}.qcow2"
    subprocess.run([QEMU_IMG, "create", "-q", "-f", "qcow2", "-F", "qcow2", "-b", str(source), str(target)], check=True)
    return target


def drive(slot, path, plugged, first):
    place = SLOTS.index(slot) + 1
    parts = [f"-device pcie-root-port,id=port-{slot},chassis={place}"]
    if path is not None:
        parts.append(f"-drive file={path},format=qcow2,if=none,id={slot}")
        if plugged:
            parts.append(f"-device virtio-blk-pci,id=dev-{slot},drive={slot},bus=port-{slot},serial=DRIVE-{slot.upper()},bootindex={0 if first == slot else place}")
    return parts


def boot(name, one=None, two=None, first="one", late=(), restarts=False, options="", **more):
    """Start a computer with new firmware settings, so it has to find the loader by itself."""
    variables = work / f"{name}.vars"
    variables.write_bytes(pathlib.Path(VARIABLES).read_bytes())
    disks = {slot: path and fork(path, f"{name}-{slot}") for slot, path in {"one": one, "two": two, **more}.items()}
    if "-kernel" in options:
        first = None  # QEMU gives the first place to the kernel, and refuses two with one place
    command = [QEMU, "-machine q35,accel=kvm -cpu host -m 2048 -smp 2 -nic none",
               f"-drive if=pflash,format=raw,unit=0,readonly=on,file={FIRMWARE}",
               f"-drive if=pflash,format=raw,unit=1,file={variables}"]
    for slot, path in disks.items():
        command += drive(slot, path, slot not in late, first)
    guest = create_machine(" ".join([*command, options]), name=name)
    # The driver ends only the computers that it knows, also after a failure.
    machines_qemu.append(guest)
    guest.start(allow_reboot=restarts)
    return guest, disks


def up(guest):
    guest.wait_for_unit("multi-user.target", timeout=600)
    state = guest.succeed("cat /run/anima-drives/state").strip()
    waited = int(guest.succeed("cat /run/anima-drives/waited"))
    guest.wait_until_succeeds("mountpoint /boot", timeout=60)
    guest.succeed("touch /persist/can-write && rm /persist/can-write")
    if state == "both":
        # Not only chosen: a write reaches both drives.
        guest.succeed("date +%s%N > /persist/both && sync")
        guest.wait_until_succeeds(
            "test $(for drive in ONE TWO; do btrfs inspect-internal dump-super /dev/disk/by-id/virtio-DRIVE-$drive-part2"
            " | awk '$1 == \"generation\" { print $2 }'; done | sort -u | wc -l) = 1", timeout=60)
        guest.fail("btrfs filesystem show /persist | grep -i missing")
    print(f"{guest.name}: {state}, waited {waited} s")
    return state, waited


def write(guest, name):
    guest.succeed(f"head -c 20M /dev/urandom > /persist/{name} && cd /persist && sha256sum {name} > {name}.sum && sync")


def holds(guest, *names):
    for name in names:
        guest.succeed(f"cd /persist && sha256sum -c {name}.sum")


def written(path):
    """Whether anything was written to the system partition of this drive since its last start."""
    parts = json.loads(subprocess.check_output([QEMU_IMG, "map", "--output=json", str(path)]))
    # Depth 0 is the drive itself; what it did not write comes from the drive it was made from.
    return any(part["depth"] == 0 and part["present"] and part["start"] + part["length"] > SYSTEM_OFFSET for part in parts)


def unchanged(path):
    assert not written(path), f"{path} was written to"


def refused(guest, reason):
    # No timeout: with one, the driver reads one line a second.
    guest.wait_for_console_text(f"anima-drives: stopped: .*{reason}")
    time.sleep(15)  # long enough for a mount that should not happen
    guest.crash()


def partitions(boot_label):
    """The commands that erase the second drive and give it the layout of the installer."""
    return (f"parted -s {second} mklabel gpt mkpart ESP fat32 1MiB 1025MiB set 1 esp on mkpart Anima btrfs 1025MiB 100%",
            "udevadm settle", f"mkfs.vfat -n {boot_label} {second}-part1")


def boot_copy(guest):
    """The exit code of the copy, and what it says it did."""
    code, text = guest.execute("anima-os-update boot-copy")
    return code, json.loads(text).get("value", {}).get("bootCopy")


def passed(text):
    results.append(text)
    print(f"PASSED {len(results)}: {text}")


# One drive, as every installation is today.
guest, disks = boot("single", one=IMAGE)
state, waited = up(guest)
assert state == "single DRIVE-ONE" and waited < 10, (state, waited)
write(guest, "first")
guest.succeed("test ! -e /persist/anima-drives/boot-copy.json && test ! -e /run/anima-drives/no-loader")
passed("a system on one drive starts, with no wait")

# Turn protection on while the system runs.
guest.shutdown()
lone = disks["one"]
blank = work / "blank.qcow2"
subprocess.run([QEMU_IMG, "create", "-q", "-f", "qcow2", str(blank), "24G"], check=True)
guest, disks = boot("convert", one=disks["one"], two=blank)
assert up(guest)[0] == "single DRIVE-ONE"
guest.succeed(
    *partitions("ANIMA_EFI2"),
    f"btrfs device add -f {second}-part2 /persist",
)
guest.succeed("btrfs balance start -mconvert=raid1 -dconvert=raid1 /persist && btrfs scrub start -B /persist", timeout=1800)
profiles = guest.succeed("btrfs filesystem df /persist")
assert "single" not in profiles.replace("GlobalReserve, single", "") and "DUP" not in profiles, profiles
holds(guest, "first")
assert boot_copy(guest) == (0, "copied")
guest.shutdown()
pair = disks

guest, disks = boot("both", **pair)
state, waited = up(guest)
assert state == "both" and waited < 10, (state, waited)
holds(guest, "first")
guest.shutdown()
pair = disks
passed("one drive becomes two while the system runs, and both start with no wait")

# Either drive gone. The computer has to find the loader on the drive that is left.
guest, disks = boot("without-one", two=pair["two"], first="two")
state, waited = up(guest)
assert state == "alone DRIVE-TWO missing" and waited >= 60, (state, waited)
holds(guest, "first")
write(guest, "on-two")
guest.shutdown()
two_alone = disks["two"]
passed("the system starts by itself on drive two when drive one is gone")

guest, disks = boot("without-two", one=pair["one"])
assert up(guest)[0] == "alone DRIVE-ONE missing"
holds(guest, "first")
write(guest, "on-one")
guest.shutdown()
one_alone = disks["one"]
guest, disks = boot("without-two-again", one=one_alone)
assert up(guest)[0] == "alone DRIVE-ONE missing"
holds(guest, "first", "on-one")
guest.shutdown()
one_alone = disks["one"]
passed("the system starts by itself on drive one when drive two is gone, twice")

# A slow drive is waited for, and nobody has to repair anything afterwards.
guest, disks = boot("late", **pair, late=("two",))
guest.wait_for_console_text("Choose the drives that start Anima OS")
time.sleep(20)
guest.send_monitor_command("device_add virtio-blk-pci,id=dev-two,drive=two,bus=port-two,serial=DRIVE-TWO")
state, waited = up(guest)
assert state == "both" and waited < 60, (state, waited)
guest.succeed("test ! -e /boot/anima-alone")
guest.crash()
passed("a drive that comes 20 s late is waited for")

# The old copy comes back. It must not be used, read as current, or changed.
for first in ("one", "two"):
    guest, disks = boot(f"returned-{first}", one=one_alone, two=pair["two"], first=first)
    assert up(guest)[0] == "alone DRIVE-ONE old-copy"
    holds(guest, "first", "on-one")
    write(guest, "after-return")
    guest.succeed("systemctl restart systemd-udevd && udevadm trigger && udevadm settle && btrfs device scan")
    write(guest, "after-scan")
    holds(guest, "first", "on-one", "after-return")
    guest.shutdown()
    assert written(disks["one"]), "the check sees no write on the drive that is used"
    unchanged(disks["two"])
    returned = disks
guest, disks = boot("returned-other", one=pair["one"], two=two_alone)
assert up(guest)[0] == "alone DRIVE-TWO old-copy"
holds(guest, "first", "on-two")
guest.shutdown()
unchanged(disks["one"])
guest, disks = boot("returned-late", one=one_alone, two=pair["two"], late=("two",))
guest.wait_for_console_text("Choose the drives that start Anima OS")
time.sleep(20)
guest.send_monitor_command("device_add virtio-blk-pci,id=dev-two,drive=two,bus=port-two,serial=DRIVE-TWO")
assert up(guest)[0] == "alone DRIVE-ONE old-copy"
holds(guest, "first", "on-one")
write(guest, "after-late")
guest.shutdown()
unchanged(disks["two"])
passed("an old copy that comes back is not used and not changed, whichever drive starts, also when it comes late")

# Add it back, which erases the old copy.
guest, disks = boot("repair", **returned)
up(guest)
guest.succeed(f"wipefs -a {second}-part2")
guest.succeed(f"btrfs replace start -B -f 2 {second}-part2 /persist", timeout=1800)
guest.succeed("btrfs balance start -dconvert=raid1,soft -mconvert=raid1,soft /persist && btrfs scrub start -B /persist", timeout=1800)
profiles = guest.succeed("btrfs filesystem df /persist")
assert "single" not in profiles.replace("GlobalReserve, single", "") and "DUP" not in profiles, profiles
guest.succeed("rm /boot/anima-alone && sync -f /boot")
guest.shutdown()
repaired = disks
guest, disks = boot("repaired", **repaired)
assert up(guest)[0] == "both"
guest.shutdown()
guest, disks = boot("repaired-without-one", two=disks["two"], first="two")
assert up(guest)[0] == "alone DRIVE-TWO missing"
holds(guest, "first", "on-one", "after-return")
guest.shutdown()
passed("after the old copy is made new, the other drive may fail")

# Each drive ran alone. Nothing may choose by itself.
for first in ("one", "two"):
    guest, disks = boot(f"split-{first}", one=one_alone, two=two_alone, first=first)
    refused(guest, "each ran without the other")
    unchanged(disks["one"])
    unchanged(disks["two"])
passed("two drives that each ran alone stop the start, and neither changes")

# A drive that drops out while the system runs leaves no mark by itself.
guest, disks = boot("pulled", **pair)
assert up(guest)[0] == "both"
guest.send_monitor_command("device_del dev-two")
guest.wait_until_fails(f"test -e {second}", timeout=60)
for number in range(5):
    write(guest, f"pulled-{number}")
guest.shutdown()
pulled, pulled_two = disks["one"], disks["two"]
guest, disks = boot("pulled-returned", one=pulled, two=pulled_two, first="two")
assert up(guest)[0] == "alone DRIVE-ONE old-copy"
holds(guest, "first", *(f"pulled-{number}" for number in range(5)))
guest.shutdown()
unchanged(disks["two"])
passed("a drive that dropped out while the system ran is not used again as current")

guest, disks = boot("pulled-split", one=pulled, two=two_alone)
refused(guest, "each ran without the other")
unchanged(disks["one"])
unchanged(disks["two"])
passed("that drive stops the start if it then ran alone")

# A power cut during writes is not a lost drive.
for cut in range(3):
    guest, disks = boot(f"cut-{cut}", **pair)
    assert up(guest)[0] == "both"
    guest.succeed("(while :; do head -c 3M /dev/urandom > /persist/busy; sync; done) >/dev/null 2>&1 &")
    time.sleep(7 + cut)
    guest.crash()
    guest, disks = boot(f"after-cut-{cut}", **disks)
    assert up(guest)[0] == "both"
    holds(guest, "first")
    guest.succeed("btrfs scrub start -B /persist", timeout=1800)
    guest.shutdown()
passed("after a power cut both drives are used, three times")

# Another installation with the same names.
guest, disks = boot("make-foreign", one=IMAGE, two=blank)
up(guest)
guest.succeed(
    *partitions("ANIMA_EFI"),
    f"mkfs.btrfs -f -L ANIMA_OS {second}-part2",
)
guest.shutdown()
foreign = disks["two"]
guest, disks = boot("foreign", one=IMAGE, two=foreign)
refused(guest, "Another installation has the same name")
unchanged(disks["one"])
unchanged(disks["two"])
passed("another installation with the same name stops the start, and neither drive changes")

# A drive that somebody copied sector by sector has the same identity as the first.
guest, disks = boot("cloned", one=pair["one"], two=pair["one"])
refused(guest, "is a copy of the other")
unchanged(disks["one"])
unchanged(disks["two"])
passed("an exact copy of a drive stops the start, and neither drive changes")
