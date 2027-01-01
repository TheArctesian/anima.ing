

# Situations in which the start must not stop, or must not hang, though something is wrong.
guest, disks = boot("busy", one=lone, slow=blank)
state, _ = up(guest)
assert state == "single DRIVE-ONE", state
guest.succeed("dmesg | grep 'some devices are still not ready after 30 seconds'")
guest.shutdown()
passed("a device that stays busy for longer than the start waits does not stop it")

# The power goes in the last write of a replace: the drive that holds the files says that it ended,
# and the new one does not. The kernel refuses the two together.
guest, disks = boot("replace-ended", one=joined["one"], two=half_filled["two"])
state, waited = up(guest)
assert state == "alone DRIVE-ONE old-copy" and waited < 10, (state, waited)
holds(guest, "first", "on-one", "after-return")
guest.shutdown()
unchanged(disks["two"])
guest, disks = boot("cancel-replace", one=half_filled["one"])
assert up(guest)[0] == "alone DRIVE-ONE missing"
guest.succeed("btrfs replace cancel /persist && btrfs replace status -1 /persist | grep -i cancel && sync")
guest.shutdown()
guest, disks = boot("replace-cancelled", one=disks["one"], two=half_filled["two"])
state, waited = up(guest)
assert state == "alone DRIVE-ONE old-copy" and waited < 10, (state, waited)
holds(guest, "first", "on-one", "after-return")
# The job can fill the same drive again. Like the job, clear what the first try left on it.
guest.succeed(f"wipefs -a {second}-part2 && udevadm settle")
guest.succeed(f"btrfs replace start -B -f 2 {second}-part2 /persist", timeout=1800)
guest.shutdown()
passed("the target of a replace that ended or was cancelled is left out, and can be filled again")

# A third drive took the place of drive two, and the old drive two is still connected.
guest, disks = boot("old-member", **repaired, three=pair["two"])
state, waited = up(guest)
assert state == "both" and waited < 10, (state, waited)
holds(guest, "first", "on-one", "after-return")
guest.shutdown()
unchanged(disks["three"])
guest, disks = boot("old-member-in-job", **joined, three=pair["two"], first="three")
assert up(guest)[0] == "joining DRIVE-ONE DRIVE-TWO"
holds(guest, "first", "on-one", "after-return")
guest.shutdown()
unchanged(disks["three"])
guest, disks = boot("old-member-ran", **repaired, three=two_alone)
refused(guest, "each ran without the other")
for slot in ("one", "two", "three"):
    unchanged(disks[slot])
passed("an old drive whose place is taken is left out, and stops the start if it ran alone")

# QEMU starts the kernel itself, so no loader says from which drive the computer started.
guest, disks = boot("no-loader", one=lone, options=DIRECT)
state, waited = up(guest)
assert state == "single DRIVE-ONE" and 10 <= waited < 20, (state, waited)
guest.succeed("test -f /run/anima-drives/no-loader")
guest.succeed("! ls /sys/firmware/efi/efivars | grep ^Loader")
holds(guest, "first")
guest.shutdown()
for name, other in (("pair", {"one": pair["one"], "two": pair["two"]}), ("half", {"one": pair["one"]}),
                    ("foreign", {"one": lone, "two": foreign})):
    guest, disks = boot(f"no-loader-{name}", **other, options=DIRECT)
    refused(guest, "The loader did not say")
    for path in filter(None, disks.values()):
        unchanged(path)
# The other installation comes after the first one was found, and before the 10 s are over. `slow`
# cannot show this: the start sees such a drive at once, only udev is late.
guest, disks = boot("no-loader-late", one=lone, two=foreign, late=("two",), options=DIRECT)
guest.wait_for_console_text("Choose the drives that start Anima OS")
time.sleep(3)
guest.send_monitor_command("device_add virtio-blk-pci,id=dev-two,drive=two,bus=port-two,serial=DRIVE-TWO")
refused(guest, "The loader did not say")
unchanged(disks["one"])
unchanged(disks["two"])
passed("with no word from the loader, only a single system on one drive starts")

print("TWO DRIVES: " + str(len(results)) + " of 23 situations passed")
assert len(results) == 23, results
