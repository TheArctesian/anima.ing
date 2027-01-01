# Repair a system that lost one of its two drives, and cut it off. The computers are in computer.py.
guest, disks = boot("base", ONE=IMAGE, TWO=blank)
assert up(guest) == "single ONE"
write(guest, "large", "600M")
write(guest, "first")
begin(guest, "protect", "TWO")
whole(guest, *FILES)
guest.shutdown()
pair = disks

# A drive of a protected server drops out while it runs. Nobody asks for a reading here.
guest, disks = boot("unplugged", **pair)
assert up(guest) == "both"
guest.wait_for_unit("anima-drive-watch.service")
guest.succeed("systemctl start anima-drive-health.service")
saved = program(guest, "drives --saved")[1]
assert saved["protection"] == {"state": "protected", "canLose": 1}, saved
guest.sleep(70)
assert program(guest, "drives --saved")[1]["readAt"] == saved["readAt"], "a reading with no reason"
unplug(guest, "TWO")
guest.wait_until_succeeds(f"{STORAGE} drives --saved | grep '\"state\":\"degraded\"'", timeout=120)
saved = program(guest, "drives --saved")[1]
assert saved["protection"]["canLose"] == 0, saved
assert [drive["serial"] for drive in saved["drives"] if drive["role"] == "missing"] == ["TWO"], saved
guest.shutdown()
passed("a drive that drops out of a running server is in the saved reading within two minutes")

guest, disks = boot("dead", ONE=pair["ONE"])
assert up(guest) == "alone ONE missing"
write(guest, "alone")
code, answer = program(guest, "drives")
assert [drive["serial"] for drive in answer["drives"] if drive["role"] == "missing"] == ["TWO"], answer
guest.shutdown()
single = disks["ONE"]
ALL = (*FILES, "alone")

# A dead drive gets a new one in its place, also with a power cut in each step.
CUTS = [(None, 0), ("erasing", 0.2), ("joining", 0), ("joining", 4), ("balancing", 0), ("checking", 0),
        ("copying-boot", 0), ("finishing", 0)]
for number, (phase, after) in enumerate(CUTS):
    guest, disks = boot(f"replace-{number}", ONE=single, NEW=blank, THREE=blank)
    assert up(guest) == "alone ONE missing"
    if phase is None:
        begin(guest, "replace", "NEW")
    else:
        begin_and_cut(guest, disks, "replace", "NEW", in_phase(phase), after)
        guest, disks = boot(f"replace-after-{number}", **disks)
        up(guest)
    whole(guest, *ALL)
    guest.shutdown()
    unchanged(disks["THREE"])
    if phase in (None, "copying-boot", "finishing"):
        starts_alone(f"replace-new-{number}", "NEW", disks["NEW"], *ALL)
passed("a new drive takes the place of a dead one, also after a power cut in each step")


def members(guest):
    print(f"{guest.name}:\n" + guest.succeed(
        "btrfs filesystem show /persist; btrfs replace status -1 /persist; "
        "for part in /dev/disk/by-id/virtio-*-part2; do echo $part; "
        "btrfs inspect-internal dump-super $part | grep -E '^(generation|dev_item.devid|num_devices)'; done || true"))


# Until a replace ends, its new drive has the number 0. First both drives from the middle of it.
# Then the first drive from after the end with the new one from the middle, as when the last write
# reached only one of them. These are copies of the drives, so no cut has to hit the moment.
# The percentage is the place on the whole drive, and these drives hold little: it ends below 30.
DONE = "btrfs replace status -1 /persist | grep -Eq '^ *[1-9][0-9]*[.][0-9]+% done'"
guest, disks = boot("middle", ONE=single, NEW=blank)
up(guest)
begin_and_cut(guest, disks, "replace", "NEW", DONE)
middle = disks
guest, disks = boot("middle-goes-on", speed=10 * 1024 * 1024, **middle)
state = up(guest)
assert state == "joining ONE NEW" or state.startswith("alone ONE "), state
members(guest)
freeze_when(guest, "btrfs replace status -1 /persist | grep -q finished")
frozen(guest)
guest.succeed(in_phase("joining"), "sync")
members(guest)
power_cut(guest)
ended_first = disks["ONE"]
guest, disks = boot("middle-whole", **middle)
up(guest)
whole(guest, *ALL)
guest.shutdown()
guest, disks = boot("number-0", ONE=ended_first, NEW=middle["NEW"], THREE=blank)
state = up(guest)
assert state == "joining ONE NEW" or state.startswith("alone ONE "), state
members(guest)
whole(guest, *ALL)
guest.shutdown()
unchanged(disks["THREE"])
starts_alone("number-0-new", "NEW", disks["NEW"], *ALL)
passed("a new drive that still has the number 0 is filled again, with no new plan")

# The same, but the contents of the new drive are not those of the job any more.
other = fork(middle["NEW"], "other-contents")
subprocess.run([QEMU_IO, "-f", "qcow2", "-c", "write -P 0 1M 1M", "-c", "write -P 0 1025M 1M", str(other)], check=True)
guest, disks = boot("not-ours", ONE=ended_first, NEW=other)
assert up(guest) == "alone ONE missing"
operation = ended(guest)
assert operation["error"]["code"] == "new-drive-changed", operation
holds(guest, *ALL)
guest.shutdown()
unchanged(disks["NEW"])
passed("a new drive with other contents is not erased without a new plan")


def restart_from_console(guest):
    """The request of the console. The computer ends when it would start again. The answer goes to the
    console of the computer, because the restart can come before it reaches the test."""
    request = json.dumps({"id": "power", "op": "restart", "args": {"confirmed": True}})
    guest.succeed(f"(sleep 1; echo '{request}' | anima-os-session) >/dev/console 2>&1 &")
    guest.process.wait(timeout=600)
    guest.wait_for_shutdown()


def stopped_saving(guest, operation, mark):
    """The dead drive and the new one are two that cannot be written to, so the kernel stops all
    writes. The marks of the job stay, and both readings say what happened."""
    assert operation["error"]["code"] == "server-read-only", operation
    guest.fail("touch /persist/refused")
    guest.succeed("test -e /boot/anima-joining")
    assert int(guest.succeed("cat /boot/anima-alone")) == mark
    guest.wait_until_succeeds("test -e /run/anima-os/drive-health.json", timeout=300)
    for reading in ("drives", "drives --saved"):
        shown = program(guest, reading)[1]
        assert shown["readOnly"] is True, shown
        assert shown["protection"] == {"state": "degraded", "canLose": 0}, shown


# A repair fails because the new drive drops out, and the drive comes back at the next start.
for phase in ("joining", "checking"):
    guest, disks = boot(f"drops-{phase}", ONE=single, NEW=blank)
    up(guest)
    freeze_when(guest, DONE if phase == "joining" else in_phase(phase))
    begin(guest, "replace", "NEW")
    before = int(guest.succeed("cat /boot/anima-alone"))
    lose(guest, "NEW")
    operation = ended(guest)
    if phase == "joining":
        stopped_saving(guest, operation, before)
        restart_from_console(guest)
        # Without the new drive, the job ends by itself and the server works.
        guest, started = boot("drops-restarted", ONE=disks["ONE"])
        disks |= started
        assert up(guest) == "alone ONE missing"
        operation = ended(guest)
        assert operation["error"]["code"] == "new-drive-absent", operation
        holds(guest, *ALL)
    assert operation["error"] is not None, operation
    assert "readOnly" not in program(guest, "drives")[1]
    guest.succeed("test ! -e /boot/anima-joining")
    assert int(guest.succeed("cat /boot/anima-alone")) > before, "the mark has the old number"
    assert protection(guest) == {"state": "degraded", "canLose": 0}
    write(guest, "after-drop")
    guest.shutdown()
    guest, disks = boot(f"drops-back-{phase}", **disks)
    assert up(guest).startswith("alone ONE "), "the server must start"
    holds(guest, *ALL, "after-drop")
    begin(guest, "replace", "NEW")
    whole(guest, *ALL, "after-drop")
    guest.shutdown()
passed("a repair that failed does not stop the next start")

# The old copy comes back. Another drive cannot take its place beside it, but it can be used again.
guest, disks = boot("returned", ONE=single, TWO=pair["TWO"], NEW=blank)
assert up(guest) == "alone ONE old-copy"
assert protection(guest) == {"state": "degraded", "canLose": 0}
code, answer = plan(guest, "replace", "NEW")
assert code == 3 and answer["refused"] == "old-copy-connected", answer
shown = begin(guest, "replace", "TWO")
assert shown["erase"][0]["holds"] == "old-copy" and "another-drive-is-safer" in shown["warnings"], shown
whole(guest, *ALL)
guest.shutdown()
unchanged(disks["NEW"])
starts_alone("returned-two", "TWO", disks["TWO"], *ALL)
passed("an old copy that came back is erased and filled again, and no other drive takes its place beside it")
print("\n".join(results))
