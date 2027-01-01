# What the job must do, and where it may be cut off. The computers are in computer.py.
blank = work / "blank.qcow2"
subprocess.run([QEMU_IMG, "create", "-q", "-f", "qcow2", str(blank), "40G"], check=True)
FILES = ("large", "first")


def whole(guest, *names):
    """The job ended well, the program says so, and both drives hold everything."""
    operation = ended(guest)
    assert operation["error"] is None and operation["phase"] == "done", operation
    assert protection(guest) == {"state": "protected", "canLose": 1}
    usage = guest.succeed("btrfs filesystem usage -b /persist")
    for wrong in (",single", ",DUP"):
        assert wrong not in usage.replace("GlobalReserve,single", ""), usage
    assert "both" == guest.succeed("cat /run/anima-drives/state").strip()
    guest.succeed("mkdir -p /run/look")
    for part in guest.succeed("lsblk -nrpo PATH,LABEL | awk '$2 ~ /^ANIMA_EFI/ { print $1 }'").split():
        guest.succeed(f"mount -o ro {part} /run/look", "test ! -e /run/look/anima-joining -a ! -e /run/look/anima-alone",
                      "test -s /run/look/EFI/BOOT/BOOTX64.EFI", "umount /run/look")
    holds(guest, *names)


def starts_alone(name, serial, path, *names):
    """The computer starts from this drive with nothing else connected."""
    guest, _ = boot(name, first=serial, **{serial: path})
    assert up(guest) == f"alone {serial} missing"
    assert protection(guest) == {"state": "degraded", "canLose": 0}
    holds(guest, *names)
    guest.crash()


# What is refused, and that a refusal writes nothing.
guest, disks = boot("refusals", ONE=IMAGE, TWO=blank)
assert up(guest) == "single ONE"
assert protection(guest) == {"state": "none", "canLose": 0}
write(guest, "large", "1500M")
write(guest, "first")
assert program(guest, "operation status") == (0, {"schema": 1, "operation": None})
code, answer = plan(guest, "protect", "ONE")
assert code == 3 and answer["refused"] == "system-drive", answer
code, answer = plan(guest, "replace", "TWO")
assert code == 3 and answer["refused"] == "one-drive", answer
code, shown = plan(guest, "protect", "TWO")
assert code == 0 and shown["erase"][0]["holds"] == "nothing", shown
code, answer = program(guest, "protect apply", confirm(shown, "ONE"))
assert code == 3 and answer["refused"] == "not-confirmed", answer
code, answer = program(guest, "protect apply", confirm(shown))
assert code == 5 and answer["refused"] == "plan-expired", "a plan is used once"
_, shown = plan(guest, "protect", "TWO")
code, answer = program(guest, "replace apply", confirm(shown))
assert code == 5, "a plan is for one kind of change"
_, shown = plan(guest, "protect", "TWO")
guest.sleep(605)
code, answer = program(guest, "protect apply", confirm(shown))
assert code == 5 and answer["refused"] == "plan-expired", answer
assert guest.execute(f"runuser -u nobody -- {STORAGE} operation status")[0] == 1
guest.shutdown()
unchanged(disks["TWO"])
lone = disks["ONE"]
passed("a wrong serial number, a used plan and an old plan are refused, and no byte changes on the drive")

# A plan does not fit a drive that changed after it.
guest, disks = boot("changed", ONE=lone, TWO=blank)
up(guest)
_, shown = plan(guest, "protect", "TWO")
guest.succeed("mkfs.btrfs -q -L mine /dev/disk/by-id/virtio-TWO && udevadm settle")
code, answer = program(guest, "protect apply", confirm(shown))
assert code == 5 and answer["refused"] == "plan-changed", answer
guest.succeed("btrfs filesystem show mine")
guest.crash()
passed("a drive that got something new after the plan is not erased")

# Turn on, with files, and with a third drive that nobody chose.
guest, disks = boot("turn-on", ONE=lone, TWO=blank, THREE=blank)
up(guest)
guest.succeed("test -e /boot/loader/entries/anima-b.conf")
begin(guest, "protect", "TWO")
guest.wait_until_succeeds(in_phase("balancing"), timeout=120)
assert protection(guest) == {"state": "converting", "canLose": 0}
code, answer = plan(guest, "protect", "THREE")
assert code == 4, "one job at a time"
write(guest, "during")
whole(guest, *FILES, "during")
guest.succeed("test ! -e /boot/loader/entries/anima-b.conf -a -e /boot/loader/entries/anima-a.conf")
guest.shutdown()
unchanged(disks["THREE"])
pair = {"ONE": disks["ONE"], "TWO": disks["TWO"]}
starts_alone("turned-on-two", "TWO", pair["TWO"], *FILES, "during")
starts_alone("turned-on-one", "ONE", pair["ONE"], *FILES, "during")
passed("protection turns on with files present, either drive starts alone, and a third drive is not touched")

# The next start needs no comparison after a clean stop, and one after a power cut.
guest, disks = boot("clean", **pair)
assert up(guest) == "both"
assert protection(guest) == {"state": "protected", "canLose": 1}
assert program(guest, "operation status")[1]["operation"]["kind"] == "protect"
guest.succeed("(while :; do head -c 3M /dev/urandom > /persist/busy; sync; done) >/dev/null 2>&1 &")
guest.sleep(5)
guest.crash()
guest, disks = boot("not-clean", **disks)
assert up(guest) == "both"
guest.wait_until_succeeds(f"{STORAGE} operation status | grep '\"kind\":\"check\"'", timeout=120)
whole(guest, *FILES)
guest.shutdown()
passed("after a power cut both copies are compared before the program says protected")

# A power cut in each step of turning on.
CUTS = [("marking", 0), ("erasing", 0), ("erasing", 0.1), ("erasing", 0.5), ("joining", 0), ("joining", 0.3),
        ("balancing", 0), ("balancing", 10), ("checking", 0), ("checking", 3), ("copying-boot", 0),
        ("copying-boot", 0.5), ("finishing", 0), ("finishing", 0.1)]
for number, (phase, after) in enumerate(CUTS):
    guest, disks = boot(f"on-cut-{number}", ONE=lone, TWO=blank, THREE=blank)
    up(guest)
    begin_and_cut(guest, "protect", "TWO", in_phase(phase), after)
    guest, disks = boot(f"on-after-{number}", **disks)
    up(guest)
    whole(guest, *FILES)
    guest.shutdown()
    unchanged(disks["THREE"])
    starts_alone(f"on-two-{number}", "TWO", disks["TWO"], *FILES)
passed("turning on ends well after a power cut in each step")

# The new drive goes away while it is filled.
guest, disks = boot("lost", ONE=lone, TWO=blank)
up(guest)
begin(guest, "protect", "TWO")
guest.wait_until_succeeds(in_phase("balancing"), timeout=120)
guest.sleep(8)
guest.send_monitor_command("device_del dev-TWO")
operation = ended(guest)
assert operation["error"]["code"] == "new-drive-lost", operation
assert protection(guest) == {"state": "degraded", "canLose": 0}
write(guest, "after-loss")
holds(guest, *FILES)
guest.shutdown()
guest, disks = boot("lost-replaced", ONE=disks["ONE"], NEW=blank)
assert up(guest) == "alone ONE missing"
holds(guest, *FILES, "after-loss")
begin(guest, "replace", "NEW")
whole(guest, *FILES, "after-loss")
guest.shutdown()
starts_alone("lost-new", "NEW", disks["NEW"], *FILES, "after-loss")
passed("a new drive that is lost during the balance leaves the server at work, and another one takes its place")

# A dead drive gets a new one in its place, also with a power cut in each step.
guest, disks = boot("dead", ONE=pair["ONE"])
assert up(guest) == "alone ONE missing"
write(guest, "alone")
code, answer = program(guest, "drives")
assert [drive["serial"] for drive in answer["drives"] if drive["role"] == "missing"] == ["TWO"], answer
guest.shutdown()
single = disks["ONE"]
NEARLY = "btrfs replace status -1 /persist | grep -Eq '(9[5-9]|100)[.][0-9]%|finished'"
CUTS_OF_A_REPLACE = [(in_phase(phase), after) for phase, after in [
    ("erasing", 0.1), ("joining", 0), ("joining", 5), ("balancing", 0), ("checking", 1),
    ("copying-boot", 0), ("finishing", 0)]]
# At its very end a replace gives the new drive the number of the old one.
CUTS_OF_A_REPLACE += [(NEARLY, after) for after in (0, 0.05, 0.1, 0.2, 0.4, 0.8)]
for number, (condition, after) in enumerate([(None, 0), *CUTS_OF_A_REPLACE]):
    guest, disks = boot(f"replace-{number}", ONE=single, NEW=blank, THREE=blank)
    assert up(guest) == "alone ONE missing"
    if condition is None:
        begin(guest, "replace", "NEW")
    else:
        begin_and_cut(guest, "replace", "NEW", condition, after)
        guest, disks = boot(f"replace-after-{number}", **disks)
        up(guest)
        print(f"{guest.name}: members after the cut\n" + guest.succeed(
            "btrfs filesystem show /persist; btrfs replace status -1 /persist; "
            "for part in /dev/disk/by-id/virtio-*-part2; do echo $part; "
            "btrfs inspect-internal dump-super $part | grep -E '^(generation|dev_item.devid|num_devices)'; done || true"))
    whole(guest, *FILES, "alone")
    guest.shutdown()
    unchanged(disks["THREE"])
    starts_alone(f"replace-new-{number}", "NEW", disks["NEW"], *FILES, "alone")
passed("a new drive takes the place of a dead one, also after a power cut in each step")

# The old copy comes back and is added again.
guest, disks = boot("returned", ONE=single, TWO=pair["TWO"])
assert up(guest) == "alone ONE old-copy"
assert protection(guest) == {"state": "degraded", "canLose": 0}
shown = begin(guest, "replace", "TWO")
assert shown["erase"][0]["holds"] == "old-copy", shown
whole(guest, *FILES, "alone")
guest.shutdown()
starts_alone("returned-two", "TWO", disks["TWO"], *FILES, "alone")
passed("an old copy that came back is erased and filled again")
print("\n".join(results))
