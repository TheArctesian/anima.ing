# Turn the protection on, and cut it off in each step. The computers are in computer.py.
# What is refused, and that a refusal writes nothing.
import time

guest, disks = boot("refusals", ONE=IMAGE, TWO=blank)
assert up(guest) == "single ONE"
assert protection(guest) == {"state": "none", "canLose": 0}
write(guest, "large", "600M")
write(guest, "first")
assert program(guest, "operation status") == (0, {"schema": 1, "operation": None})
code, answer = plan(guest, "protect", "ONE")
assert code == 3 and answer["refused"] == "system-drive", answer
code, answer = plan(guest, "replace", "TWO")
assert code == 3 and answer["refused"] == "one-drive", answer
guest.succeed("touch /run/anima-drives/no-loader")
code, answer = plan(guest, "protect", "TWO")
assert code == 3 and answer["refused"] == "no-loader-word", answer
guest.succeed("rm /run/anima-drives/no-loader")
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
guest, disks = boot("changed", ONE=lone, TWO=blank, THREE=blank)
up(guest)
_, shown = plan(guest, "protect", "TWO")
guest.succeed("mkfs.btrfs -q -L mine /dev/disk/by-id/virtio-TWO && udevadm settle")
code, answer = program(guest, "protect apply", confirm(shown))
assert code == 5 and answer["refused"] == "plan-changed", answer
guest.succeed("btrfs filesystem show mine")
# Two drives of a pool of somebody. The next computer gets one of them.
guest.succeed("mkfs.btrfs -q -f -L pool -d raid1 -m raid1 /dev/disk/by-id/virtio-THREE /dev/disk/by-id/virtio-TWO && sync")
half = disks["THREE"]
power_cut(guest)
passed("a drive that got something new after the plan is not erased")

# Turn on, with files, and with a third drive that nobody chose.
guest, disks = boot("turn-on", ONE=lone, TWO=blank, THREE=half)
up(guest)
code, answer = plan(guest, "protect", "THREE")
assert code == 3 and answer["refused"] == "pool-member", "the other drive of that pool is absent"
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
passed("protection turns on with files present, either drive starts alone, and a third drive, half of a pool, is refused and not touched")

# The next start needs no comparison after a clean stop.
guest, disks = boot("clean", **pair)
assert up(guest) == "both"
assert protection(guest) == {"state": "protected", "canLose": 1}
assert program(guest, "operation status")[1]["operation"]["kind"] == "protect"
code, answer = program(guest, "operation resume")
assert code == 3 and answer["refused"] == "nothing-to-resume", answer

# One copy gets damaged while the system runs. The counters rise, and the program must not say
# "protected" until both copies were compared again. Nothing here touches a superblock.
guest.succeed("sync; for at in $(seq 300 50 4000); do dd if=/dev/zero of=/dev/disk/by-id/virtio-TWO-part2 bs=1M seek=$at count=1"
              " oflag=direct conv=notrunc status=none; done")
guest.execute("btrfs scrub start -B -r /persist", timeout=600)
assert guest.execute("btrfs device stats --check /persist")[0] != 0, "the damage was not found"
assert protection(guest) == {"state": "degraded", "canLose": 0}
code, _ = program(guest, "operation resume")
assert code == 0
guest.wait_until_succeeds(f"{STORAGE} operation status | grep '\"kind\":\"check\"'", timeout=120)
whole(guest, *FILES)
assert program(guest, "operation status")[1]["operation"]["corrected"] > 0
passed("damage on one drive ends the protection until both copies were compared again")

# After a power cut there is a comparison by itself.
guest.succeed("(while :; do head -c 3M /dev/urandom > /persist/busy; sync; done) >/dev/null 2>&1 &")
guest.sleep(5)
power_cut(guest)
guest, disks = boot("not-clean", **disks)
assert up(guest) == "both"
guest.succeed(f"{STORAGE} operation status | grep '\"kind\":\"check\"'")
whole(guest, *FILES)
guest.shutdown()
passed("after a power cut both copies are compared before the program says protected")

# A power cut in each step. The new drive starts alone where its boot files matter.
CUTS = [("marking", 0), ("erasing", 0), ("erasing", 0.2), ("erasing", 0.6), ("joining", 0), ("joining", 0.3),
        ("balancing", 0), ("balancing", 6), ("checking", 0), ("copying-boot", 0), ("copying-boot", 0.5),
        ("finishing", 0), ("finishing", 0.1)]
for number, (phase, after) in enumerate(CUTS):
    guest, disks = boot(f"on-cut-{number}", ONE=lone, TWO=blank, THREE=blank)
    up(guest)
    begin_and_cut(guest, disks, "protect", "TWO", in_phase(phase), after)
    guest, disks = boot(f"on-after-{number}", **disks)
    up(guest)
    whole(guest, *FILES)
    guest.shutdown()
    unchanged(disks["THREE"])
    if phase in ("copying-boot", "finishing"):
        starts_alone(f"on-two-{number}", "TWO", disks["TWO"], *FILES)
passed("turning on ends well after a power cut in each step")

# The first drive drops out before everything has two copies. It comes back at the next start.
guest, disks = boot("first-lost", ONE=lone, TWO=blank)
up(guest)
freeze_when(guest, in_phase("balancing"), 3)
begin(guest, "protect", "TWO")
frozen(guest)
guest.send_monitor_command("device_del dev-ONE")
time.sleep(20)
power_cut(guest)
guest, disks = boot("first-back", **disks)
up(guest)
whole(guest, *FILES)
guest.shutdown()
passed("the job ends well when the first drive was away for a moment")

# The new drive goes away while it is filled, and comes back.
guest, disks = boot("lost", ONE=lone, TWO=blank)
up(guest)
freeze_when(guest, in_phase("balancing"), 4)
begin(guest, "protect", "TWO")
lose(guest, "TWO")
operation = ended(guest)
assert operation["error"]["code"] == "new-drive-lost", operation
assert protection(guest) == {"state": "degraded", "canLose": 0}
write(guest, "after-loss")
holds(guest, *FILES)
guest.shutdown()
guest, disks = boot("lost-back", **disks)
assert up(guest) == "alone ONE old-copy"
holds(guest, *FILES, "after-loss")
roles = [(drive["serial"], drive["role"]) for drive in program(guest, "drives")[1]["drives"]]
assert ("ONE", "system") in roles and ("TWO", "unused") in roles, roles
begin(guest, "replace", "TWO")
whole(guest, *FILES, "after-loss")
guest.shutdown()
# Btrfs reads the error counters again at each start. Those of the lost drive must not come back.
guest, disks = boot("lost-whole", **disks)
assert up(guest) == "both"
for drive in program(guest, "drives")[1]["drives"]:
    assert drive["role"] == "system" and not any(drive["errors"].values()), drive
assert protection(guest) == {"state": "protected", "canLose": 1}
guest.shutdown()
passed("a new drive that is lost during the balance leaves the server at work, and can be filled again")
print("\n".join(results))
