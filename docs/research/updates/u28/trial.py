#!/usr/bin/env python3
"""U28 research harness: the bootstrap of a legacy daemon on a disposable VM.

    python3 trial.py <work folder> <debian cloud image> <bootstrapper> <fixture folder>

<bootstrapper> is `anima-daemon` built with `--features test-release-key` and the public key of
<fixture>/public.key (R-900 item 2); <fixture> holds one signed release folder for each new program
(`cargo test -p anima-daemon u28_vm_fixture -- --ignored`, see `crates/daemon/src/bootstrap/tests/keys.rs`).
The VM is the one of the U3 system-unit record (snapshot=on, pinned SSH host key); the harness
touches no machine but the VM that it starts. Each case runs on the same VM, in order, because each
one starts from the state that the one before left: a legacy install, until the case that keeps
the new daemon.
"""
import json
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.dont_write_bytecode = True  # no __pycache__ in the folder of the U3 record
sys.path.insert(0, str(HERE.parent / "u3" / "system"))
import trial as u3  # noqa: E402  (the U3 VM: boot, SSH with a pinned host key, copy)
from trial import Vm  # noqa: E402

# Ports of their own, so that a U3 or U6 run of another session on this computer is not touched.
u3.PORT, u3.SEED_PORT = 2228, 8128

RESULTS = HERE / "results.json"
BOOTSTRAP = "/opt/u28/bin/anima-daemon bootstrap --version 0.9.0"


def state(vm):
    return json.loads(vm.ssh("/opt/u28/machine.sh state").stdout)


def bootstrap(vm, release, extra=""):
    started = time.monotonic()
    result = vm.ssh("%s --from /opt/u28/releases/%s %s" % (BOOTSTRAP, release, extra), check=False, timeout=900)
    return {"exit": result.returncode, "said": result.stderr.strip()[-600:],
            "seconds": round(time.monotonic() - started, 1)}


def journal_lines(vm, since):
    text = vm.ssh("journalctl -q -o cat -u anima-daemon.service --since '@%d' | tail -n 20" % since, check=False).stdout
    return [line for line in text.splitlines() if line.startswith(("legacy", "new"))]


def case(vm, release, extra=""):
    before = state(vm)
    since = int(vm.ssh("date +%s").stdout)
    run = bootstrap(vm, release, extra)
    after = state(vm)
    return {"release": release, **run, "before": before, "after": after,
            "home_kept": before["home_digest"] == after["home_digest"],
            "legacy_restarted": before["daemon"]["InvocationID"] != after["daemon"]["InvocationID"],
            "daemon_lines": journal_lines(vm, since)}


def interrupted(vm):
    """A stop of the bootstrap (SIGKILL) during the check; the next run rolls back, then installs."""
    vm.ssh("(setsid %s --from /opt/u28/releases/silent >/tmp/cut.log 2>&1 &)" % BOOTSTRAP)
    for _ in range(60):
        if state(vm)["journal"] == "checking":
            break
        time.sleep(1)
    cut = state(vm)
    vm.ssh("pkill -KILL -f 'anima-daemon bootstrap' || true")
    plan = bootstrap(vm, "good", "--plan")
    record = case(vm, "good")
    record.update({"cut": cut, "plan_after_cut": plan})
    return record


def reboot(vm):
    before = state(vm)
    vm.ssh("systemctl reboot", check=False, timeout=10)
    time.sleep(5)
    seconds = vm.wait_ssh(300)
    for _ in range(30):
        after = state(vm)
        if after["daemon"]["ActiveState"] == "active":
            break
        time.sleep(1)
    return {"before": before, "after": after, "seconds_to_ssh": seconds,
            "home_kept": before["home_digest"] == after["home_digest"],
            "update_unit_ran": vm.ssh("journalctl -q -b -u anima-daemon-update.service | wc -l").stdout.strip()}


CASES = [
    ("plan", lambda vm: case(vm, "good", "--plan")),
    ("foreign_key", lambda vm: case(vm, "foreign")),
    ("changed_program", lambda vm: case(vm, "tampered")),
    ("crashes", lambda vm: case(vm, "crash")),
    ("exits_with_0", lambda vm: case(vm, "exit0")),
    ("never_checks", lambda vm: case(vm, "silent")),
    ("cut_then_good", interrupted),
    ("second_run", lambda vm: case(vm, "good")),
    ("reboot", reboot),
]


def main():
    work, image, bootstrapper, fixture = map(Path, sys.argv[1:5])
    work.mkdir(parents=True, exist_ok=True)
    vm = Vm(work, image)
    records = []
    try:
        booted = vm.boot()
        vm.ssh("mkdir -p /opt/u28/bin /opt/u28/programs /opt/u28/releases && chown -R u3 /opt/u28")
        vm.copy([HERE / "machine.sh", ROOT / "crates/daemon/units/anima-daemon.system.unit"], "/opt/u28/")
        vm.copy(sorted((HERE / "programs").iterdir()), "/opt/u28/programs/")
        vm.copy([bootstrapper], "/opt/u28/bin/anima-daemon")
        bundle = work / "releases.tar"
        subprocess.run(["tar", "-cf", str(bundle), "-C", str(fixture),
                        *sorted(p.name for p in fixture.iterdir() if p.is_dir())], check=True)
        vm.copy([bundle], "/opt/u28/")
        vm.ssh("tar -xf /opt/u28/releases.tar -C /opt/u28/releases && chown -R root:root /opt/u28 && chmod 0755 /opt/u28/machine.sh /opt/u28/bin/anima-daemon "
               "/opt/u28/programs/* && /opt/u28/machine.sh setup && sync")
        host = vm.ssh("systemctl --version | head -1; uname -r; . /etc/os-release; echo $PRETTY_NAME").stdout.split("\n")
        records.append({"case": "environment", "systemd": host[0], "kernel": host[1], "os": host[2],
                        "seconds_first_boot_to_ssh": booted, "legacy": state(vm)})
        print(json.dumps(records[-1]), flush=True)
        for name, run in CASES:
            started = time.monotonic()
            record = run(vm)
            record["case"] = name
            record["seconds_case"] = round(time.monotonic() - started, 1)
            print(json.dumps({k: record.get(k) for k in ("case", "exit", "said", "home_kept")}), flush=True)
            records.append(record)
            RESULTS.write_text(json.dumps(records, indent=1) + "\n")
    finally:
        vm.stop()


if __name__ == "__main__":
    main()
