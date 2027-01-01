# Computers and drives for turn-on.py and repair.py. IMAGE, QEMU, QEMU_IMG, QEMU_IO, FIRMWARE and
# VARIABLES come from two-drives-job-vm.nix.
import json
import pathlib
import subprocess
import tempfile

work = pathlib.Path(tempfile.mkdtemp())
STORAGE = "anima-os-storage"
RECORD = "/persist/anima-drives/operation.json"
# A drive this slow gives each long step enough time to be cut off.
SLOW = 60 * 1024 * 1024
results: list[str] = []
blank = work / "blank.qcow2"
subprocess.run([QEMU_IMG, "create", "-q", "-f", "qcow2", str(blank), "40G"], check=True)
FILES = ("large", "first")
UNIT = "anima-drive-operation.service"


def fork(source, name):
    """A new drive that starts as a copy of `source`; `source` itself never changes again."""
    target = work / f"{name}.qcow2"
    subprocess.run([QEMU_IMG, "create", "-q", "-f", "qcow2", "-F", "qcow2", "-b", str(source), str(target)], check=True)
    return target


def boot(name, first="ONE", speed=SLOW, **drives):
    """Start a computer with new firmware settings. Each drive is named by its serial number."""
    variables = work / f"{name}.vars"
    variables.write_bytes(pathlib.Path(VARIABLES).read_bytes())
    disks = {serial: fork(path, f"{name}-{serial}") for serial, path in drives.items()}
    command = [QEMU, "-machine q35,accel=kvm -cpu host -m 2048 -smp 2 -nic none",
               f"-drive if=pflash,format=raw,unit=0,readonly=on,file={FIRMWARE}",
               f"-drive if=pflash,format=raw,unit=1,file={variables}"]
    for number, (serial, path) in enumerate(disks.items(), 1):
        slow = "" if serial == "ONE" else f",throttling.bps-write={speed}"
        command += [f"-device pcie-root-port,id=port-{serial},chassis={number}",
                    f"-drive file={path},format=qcow2,if=none,id={serial}{slow}",
                    f"-device virtio-blk-pci,id=dev-{serial},drive={serial},bus=port-{serial},serial={serial},"
                    f"bootindex={1 if serial == first else number + 1}"]
    guest = create_machine(" ".join(command), name=name)
    # The driver ends only the computers that it knows, also after a failure.
    machines_qemu.append(guest)
    guest.start()
    return guest, disks


def up(guest):
    guest.wait_for_unit("multi-user.target", timeout=600)
    guest.wait_until_succeeds("mountpoint /boot", timeout=60)
    guest.succeed("touch /persist/can-write && rm /persist/can-write")
    state = guest.succeed("cat /run/anima-drives/state").strip()
    print(f"{guest.name}: {state}")
    return state


def write(guest, name, size="20M"):
    guest.succeed(f"head -c {size} /dev/urandom > /persist/{name} && cd /persist && sha256sum {name} > {name}.sum && sync", timeout=600)


def holds(guest, *names):
    for name in names:
        guest.succeed(f"cd /persist && sha256sum -c {name}.sum", timeout=600)


def unchanged(path):
    """Nothing at all was written to this drive since its last start. Look after every start: the
    next one begins a new layer, and only the top one is looked at."""
    parts = json.loads(subprocess.check_output([QEMU_IMG, "map", "--output=json", str(path)]))
    # Depth 0 is the drive itself; what it did not write comes from the drive it was made from.
    assert not any(part["depth"] == 0 and part["present"] for part in parts), f"{path} was written to"


def program(guest, arguments, request=None):
    """The exit code and the JSON of the program."""
    pipe = f"echo '{json.dumps(request)}' | " if request is not None else ""
    code, text = guest.execute(f"{pipe}{STORAGE} {arguments}", timeout=300)
    print(f"{guest.name}: {arguments}: {code} {text.strip()}")
    return code, json.loads(text) if text.strip() else None


def drive_id(guest, serial):
    _, reading = program(guest, "drives")
    return next(drive["id"] for drive in reading["drives"] if drive["serial"] == serial)


def protection(guest):
    return program(guest, "drives")[1]["protection"]


def plan(guest, kind, serial):
    return program(guest, f"{kind} plan --drive {drive_id(guest, serial)}")


def confirm(shown, serial=None):
    erase = shown["erase"][0]
    return {"plan": shown["plan"], "confirmed": [{"model": erase["model"], "serial": serial or erase["serial"]}]}


def begin(guest, kind, serial):
    code, shown = plan(guest, kind, serial)
    assert code == 0 and shown["erase"][0]["serial"] == serial, (code, shown)
    code, started = program(guest, f"{kind} apply", confirm(shown))
    assert code == 0 and started["operation"]["kind"] == kind, (code, started)
    return shown


def ended(guest, timeout=1800):
    guest.wait_until_succeeds(f"{STORAGE} operation status | grep '\"endedAt\":\"'", timeout=timeout)
    return program(guest, "operation status")[1]["operation"]


def power_cut(guest):
    """What the drives had not been told to keep is lost, and nothing in the computer ends."""
    guest.process.kill()
    guest.wait_for_shutdown()


def freeze_when(guest, condition, after=0.0):
    """Stop the job at this moment, so that it is still there when the test acts. The computer
    watches by itself: that is faster than anything from outside."""
    guest.succeed(f"(while ! {condition}; do :; done; sleep {after}; systemctl kill --signal=STOP {UNIT};"
                  " touch /run/frozen) >/dev/null 2>&1 &")


def frozen(guest):
    guest.wait_until_succeeds("test -e /run/frozen", timeout=1800)


def unplug(guest, serial):
    guest.send_monitor_command(f"device_del dev-{serial}")
    guest.wait_until_fails(f"test -e /dev/disk/by-id/virtio-{serial}", timeout=60)


def lose(guest, serial):
    """The drive drops out while the job is frozen, and the job then goes on."""
    frozen(guest)
    unplug(guest, serial)
    guest.succeed(f"systemctl kill --signal=CONT {UNIT}")


def begin_and_cut(guest, disks, kind, serial, condition, after=0.0):
    """Start the job and take the power away when `condition` is true."""
    freeze_when(guest, condition, after)
    begin(guest, kind, serial)
    frozen(guest)
    power_cut(guest)
    if "THREE" in disks:
        unchanged(disks["THREE"])


def in_phase(name):
    return f"grep -q '\"phase\":\"{name}\"' {RECORD}"


def passed(text):
    results.append(text)
    print(f"PASSED {len(results)}: {text}")


def whole(guest, *names):
    """The job ended well, the program says so, and both drives hold everything."""
    operation = ended(guest)
    assert operation["error"] is None and operation["phase"] == "done", operation
    assert protection(guest) == {"state": "protected", "canLose": 1}
    usage = guest.succeed("btrfs filesystem usage -b /persist")
    for wrong in (",single", ",DUP"):
        assert wrong not in usage.replace("GlobalReserve,single", ""), usage
    assert "both" == guest.succeed("cat /run/anima-drives/state").strip()
    guest.succeed("mkdir -p /run/look")  # one of the two is /boot, so a read-only mount is refused
    for part in guest.succeed("lsblk -nrpo PATH,LABEL | awk '$2 ~ /^ANIMA_EFI/ { print $1 }'").split():
        guest.succeed(f"mount {part} /run/look", "test ! -e /run/look/anima-joining -a ! -e /run/look/anima-alone",
                      "test -s /run/look/EFI/BOOT/BOOTX64.EFI", "umount /run/look")
    holds(guest, *names)


def starts_alone(name, serial, path, *names):
    """The computer starts from this drive with nothing else connected."""
    guest, _ = boot(name, first=serial, **{serial: path})
    assert up(guest) == f"alone {serial} missing"
    assert protection(guest) == {"state": "degraded", "canLose": 0}
    holds(guest, *names)
    power_cut(guest)
