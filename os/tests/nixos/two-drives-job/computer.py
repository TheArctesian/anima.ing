# Computers and drives for check.py. IMAGE, QEMU, QEMU_IMG, FIRMWARE and VARIABLES come from
# two-drives-job-vm.nix.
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


def fork(source, name):
    """A new drive that starts as a copy of `source`; `source` itself never changes again."""
    target = work / f"{name}.qcow2"
    subprocess.run([QEMU_IMG, "create", "-q", "-f", "qcow2", "-F", "qcow2", "-b", str(source), str(target)], check=True)
    return target


def boot(name, first="ONE", **drives):
    """Start a computer with new firmware settings. Each drive is named by its serial number."""
    variables = work / f"{name}.vars"
    variables.write_bytes(pathlib.Path(VARIABLES).read_bytes())
    disks = {serial: fork(path, f"{name}-{serial}") for serial, path in drives.items()}
    command = [QEMU, "-machine q35,accel=kvm -cpu host -m 2048 -smp 2 -nic none",
               f"-drive if=pflash,format=raw,unit=0,readonly=on,file={FIRMWARE}",
               f"-drive if=pflash,format=raw,unit=1,file={variables}"]
    for number, (serial, path) in enumerate(disks.items(), 1):
        slow = "" if serial == "ONE" else f",throttling.bps-write={SLOW}"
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
    """Nothing at all was written to this drive since its last start."""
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


def begin_and_cut(guest, kind, serial, condition, after=0.0):
    """Start the job and take the power away when `condition` is true. The computer does both by
    itself: that is faster than anything from outside, and no answer is lost."""
    code, shown = plan(guest, kind, serial)
    assert code == 0 and shown["erase"][0]["serial"] == serial, (code, shown)
    request = json.dumps(confirm(shown))
    guest.succeed(
        f"(while ! {condition}; do :; done; sleep {after}; echo o > /proc/sysrq-trigger) >/dev/null 2>&1 &",
        f"(sleep 2; echo '{request}' | {STORAGE} {kind} apply) >/dev/null 2>&1 &")
    guest.wait_for_shutdown()


def in_phase(name):
    return f"grep -q '\"phase\":\"{name}\"' {RECORD}"


def passed(text):
    results.append(text)
    print(f"PASSED {len(results)}: {text}")
