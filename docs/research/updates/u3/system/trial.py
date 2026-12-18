#!/usr/bin/env python3
"""U3 research harness: measure the daemon update on real systemd system units in a disposable VM.

    python3 trial.py <work folder> <debian cloud image> [case ...]

The work folder holds the VM's keys, logs and overlay; keep it outside the repository. The image is
opened with snapshot=on, so the image file never changes and each run starts from the same disk; a
reboot inside the VM keeps the overlay. The SSH host key is generated here and pinned (SEC-006).
The harness touches no machine but the VM it starts.
"""
import hashlib
import http.server
import json
import os
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
PORT = 2222
SEED_PORT = 8123
RESULTS = HERE / "results.json"


class Vm:
    def __init__(self, work, image):
        self.work, self.image = work, image
        self.key = work / "client"
        self.host_key = work / "host"
        self.known = work / "known_hosts"
        self.monitor = work / "monitor.sock"
        self.process = None

    def keys(self):
        for path in (self.key, self.host_key):
            if not path.exists():
                subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "u3", "-f", str(path)], check=True)
        host_public = (self.host_key.with_suffix(".pub")).read_text().split()
        self.known.write_text("[127.0.0.1]:%d %s %s\n" % (PORT, host_public[0], host_public[1]))

    def seed(self):
        seed = self.work / "seed"
        seed.mkdir(exist_ok=True)
        indent = "\n".join("      " + line for line in self.host_key.read_text().splitlines())
        (seed / "user-data").write_text(
            "#cloud-config\n"
            "users:\n  - name: u3\n    sudo: ALL=(ALL) NOPASSWD:ALL\n    shell: /bin/bash\n"
            "    ssh_authorized_keys: [\"%s\"]\n"
            "ssh_pwauth: false\nssh_deletekeys: true\nssh_genkeytypes: []\n"
            "ssh_keys:\n  ed25519_private: |\n%s\n  ed25519_public: %s\n"
            % (self.key.with_suffix(".pub").read_text().strip(), indent,
               self.host_key.with_suffix(".pub").read_text().strip()))
        (seed / "vendor-data").write_text("#cloud-config\n")
        (seed / "meta-data").write_text("instance-id: u3-system-unit\nlocal-hostname: u3vm\n")
        handler = lambda *a, **k: http.server.SimpleHTTPRequestHandler(*a, directory=str(seed), **k)
        server = http.server.ThreadingHTTPServer(("127.0.0.1", SEED_PORT), handler)
        http.server.SimpleHTTPRequestHandler.log_message = lambda *a: None
        threading.Thread(target=server.serve_forever, daemon=True).start()

    def boot(self):
        self.keys()
        self.seed()
        self.process = subprocess.Popen([
            "qemu-system-x86_64", "-enable-kvm", "-cpu", "host", "-m", "2048", "-smp", "2",
            "-drive", "file=%s,if=virtio,snapshot=on" % self.image,
            "-nic", "user,model=virtio-net-pci,hostfwd=tcp:127.0.0.1:%d-:22" % PORT,
            "-smbios", "type=1,serial=ds=nocloud;s=http://10.0.2.2:%d/" % SEED_PORT,
            "-display", "none", "-serial", "file:%s" % (self.work / "serial.log"),
            "-monitor", "unix:%s,server,nowait" % self.monitor,
        ], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=open(self.work / "qemu.log", "w"))
        return self.wait_ssh(300)

    def wait_ssh(self, limit):
        started = time.monotonic()
        while time.monotonic() - started < limit:
            if self.ssh("true", check=False, timeout=10).returncode == 0:
                return round(time.monotonic() - started, 1)
            time.sleep(1)
        raise RuntimeError("no SSH")

    def ssh(self, script, check=True, timeout=600):
        command = ["ssh", "-q", "-i", str(self.key), "-p", str(PORT), "-o", "BatchMode=yes",
                   "-o", "StrictHostKeyChecking=yes", "-o", "UserKnownHostsFile=%s" % self.known,
                   "-o", "ConnectTimeout=5", "u3@127.0.0.1", "sudo", "bash", "-s"]
        try:
            result = subprocess.run(command, input=script, text=True, capture_output=True, timeout=timeout)
        except subprocess.TimeoutExpired:
            result = subprocess.CompletedProcess(command, 255, "", "timeout")
        if check and result.returncode != 0:
            raise RuntimeError("VM command failed: %s\n%s" % (script.strip()[:200], result.stderr[-2000:]))
        return result

    def copy(self, files, target):
        subprocess.run(["scp", "-q", "-i", str(self.key), "-P", str(PORT), "-o", "BatchMode=yes",
                        "-o", "StrictHostKeyChecking=yes", "-o", "UserKnownHostsFile=%s" % self.known,
                        *map(str, files), "u3@127.0.0.1:%s" % target], check=True)

    def power_cut(self):
        with socket.socket(socket.AF_UNIX) as stream:
            stream.connect(str(self.monitor))
            stream.sendall(b"system_reset\n")
            time.sleep(0.5)

    def stop(self):
        if self.process:
            self.process.terminate()
            self.process.wait(30)


def candidates(folder):
    source = (HERE / "program.py").read_text()
    folder.mkdir(exist_ok=True)
    for version, behaviour in (("1.0.0", "good"), ("2.0.0", "good"), ("2.0.0", "silent"),
                               ("2.0.0", "exit0"), ("2.0.0", "crash")):
        text = source.replace('VERSION = "1.0.0"', 'VERSION = "%s"' % version, 1)
        text = text.replace('BEHAVIOUR = "good"', 'BEHAVIOUR = "%s"' % behaviour, 1)
        (folder / ("%s-%s" % (version, behaviour))).write_text(text)
    return sorted(folder.iterdir())


def json_of(vm, path, default=None):
    result = vm.ssh("cat %s 2>/dev/null || true" % path, check=False)
    try:
        return json.loads(result.stdout)
    except ValueError:
        return default


def events(vm):
    text = vm.ssh("cat /var/lib/anima-daemon-update/events.jsonl 2>/dev/null || true", check=False).stdout
    return [json.loads(line) for line in text.splitlines() if line.strip()]


def files(vm):
    script = ("cd /usr/local/lib/anima-daemon; for f in anima-daemon anima-daemon.previous anima-daemon.updater; do "
              "[ -e $f ] && printf '%s %s\\n' $f \"$(grep -m1 -E '^(VERSION|BEHAVIOUR) =' $f | cut -d'\"' -f2)/"
              "$(grep -m1 '^BEHAVIOUR =' $f | cut -d'\"' -f2)\"; done; ls -li . | tail -n +2 | awk '{print $1, $NF}'")
    lines = vm.ssh(script, check=False).stdout.splitlines()
    versions = dict(line.split(" ", 1) for line in lines if line.startswith("anima-daemon") and "/" in line)
    inodes = {}
    for line in lines:
        parts = line.split()
        if len(parts) == 2 and parts[0].isdigit():
            inodes[parts[1]] = parts[0]
    return {"versions": versions, "updater_is_current": inodes.get("anima-daemon.updater") == inodes.get("anima-daemon"),
            "updater_is_previous": inodes.get("anima-daemon.updater") == inodes.get("anima-daemon.previous")}


def daemon(vm):
    text = vm.ssh("systemctl show anima-daemon.service -p ActiveState -p SubState -p NRestarts; "
                  "echo Mark=$(cat /var/lib/anima-daemon/check/good 2>/dev/null | cut -d' ' -f1)", check=False).stdout
    return dict(line.split("=", 1) for line in text.splitlines() if "=" in line)


def unit_active(vm, unit):
    return vm.ssh("systemctl is-active %s || true" % unit, check=False).stdout.strip()


def wait_result(vm, limit, watch=None):
    started = time.monotonic()
    seen = []
    while time.monotonic() - started < limit:
        if watch:
            seen.append((round(time.monotonic() - started, 1), unit_active(vm, "anima-daemon-update.service")))
        result = json_of(vm, "/var/lib/anima-daemon-update/result.json")
        if result:
            return result, seen
        time.sleep(1)
    return None, seen


def span(log, first, last):
    start = next((e for e in log if e["event"] == first), None)
    end = next((e for e in reversed(log) if e["event"] == last), None)
    if not start or not end:
        return None
    if start["boot_id"] == end["boot_id"]:
        return round(end["boot"] - start["boot"], 1)
    return None


def summary(vm, name, result, extra=None):
    log = events(vm)
    record = {"case": name, "result": result, "files": files(vm), "daemon_after": daemon(vm),
              "seconds_request_to_finish": span(log, "request taken", "finished"),
              "seconds_rollback_to_previous_check": span(log, "rolled back files", "previous passed its check"),
              "events": [{k: e[k] for k in e if k != "real"} for e in log]}
    record.update(extra or {})
    print(json.dumps({k: record[k] for k in record if k != "events"}), flush=True)
    return record


def drop_in(vm, unit, text):
    vm.ssh("mkdir -p /etc/systemd/system/%s.d && printf '%s\\n' >/etc/systemd/system/%s.d/u3.conf && "
           "systemctl daemon-reload && systemctl restart %s" % (unit, text, unit, unit))


def simple(candidate, limit=420, before=None, after_start=None, name=None):
    def case(vm):
        vm.ssh("/opt/u3/install.sh reset")
        extra = before(vm) if before else {}
        # A power cut loses each file that is not on the disk yet: the drop-ins too.
        vm.ssh("sync")
        vm.ssh("/opt/u3/install.sh ask %s" % candidate)
        if after_start:
            extra.update(after_start(vm) or {})
        result, _ = wait_result(vm, limit)
        return summary(vm, name or candidate, result, extra)
    return case


def first_start(vm, limit=30):
    started = time.monotonic()
    while time.monotonic() - started < limit:
        if any(e["event"] == "start" for e in events(vm)):
            return round(time.monotonic() - started, 1)
        time.sleep(0.5)
    raise RuntimeError("the candidate never started")


def person_stop(vm):
    first_start(vm)
    time.sleep(5)
    vm.ssh("systemctl stop anima-daemon.service")
    time.sleep(0.5)
    return {"update_unit_after_daemon_stop": unit_active(vm, "anima-daemon-update.service")}


def reboot_during_check(vm):
    first_start(vm)
    time.sleep(30)
    before = events(vm)
    vm.ssh("systemctl reboot", check=False, timeout=10)
    asked = time.monotonic()
    time.sleep(5)
    ssh_after = vm.wait_ssh(300)
    return {"seconds_reboot_to_ssh": round(time.monotonic() - asked, 1),
            "elapsed_before_reboot_s": json_of(vm, "/var/lib/anima-daemon-update/state.json", {}).get("elapsed"),
            "events_before_reboot": len(before), "ssh_wait": ssh_after,
            "update_unit_after_boot": unit_active(vm, "anima-daemon-update.service")}


def power_cut_during_check(vm):
    started = time.monotonic()
    while time.monotonic() - started < 60:
        if any(e["event"] == "failed start" for e in events(vm)):
            break
        time.sleep(0.5)
    vm.power_cut()
    cut = time.monotonic()
    time.sleep(5)
    vm.wait_ssh(300)
    return {"seconds_power_cut_to_ssh": round(time.monotonic() - cut, 1),
            "update_unit_after_boot": unit_active(vm, "anima-daemon-update.service")}


def probes(vm):
    # A copy, not a link: rename(2) of two links of one file does nothing and succeeds.
    vm.ssh("/opt/u3/install.sh reset && cp /opt/u3/candidates/1.0.0-good /usr/local/lib/anima-daemon/anima-daemon.previous "
           "&& systemctl restart anima-daemon.service && sleep 3")
    run = ("systemd-run --quiet --wait --pipe --collect %s /usr/bin/python3 "
           "/usr/local/lib/anima-daemon/anima-daemon %s")
    write = {
        "daemon_unit_itself": json_of(vm, "/var/lib/anima-daemon/probe-1.0.0.json"),
        "root_with_protect_system_strict": json.loads(vm.ssh(run % ("-p ProtectSystem=strict", "probe-write")).stdout),
        "daemon_account_without_sandbox": json.loads(vm.ssh(run % ("-p User=anima-daemon", "probe-write")).stdout),
    }
    vm.ssh("/opt/u3/install.sh reset")
    network = {"update_unit_itself": None}
    vm.ssh("/opt/u3/install.sh ask 2.0.0-good")
    wait_result(vm, 60)
    network["update_unit_itself"] = json_of(vm, "/var/lib/anima-daemon-update/network-probe.json")
    for name, properties in (("no_sandbox", ""), ("private_network_only", "-p PrivateNetwork=yes"),
                             ("ip_address_deny_only", "-p IPAddressDeny=any"),
                             ("address_families_only", "-p RestrictAddressFamilies=AF_UNIX")):
        network[name] = json.loads(vm.ssh(run % (properties, "probe-net")).stdout)
    systemctl_as_daemon = vm.ssh(
        "systemd-run --quiet --wait --pipe --collect -p User=anima-daemon -p NoNewPrivileges=yes "
        "/usr/bin/systemctl start --no-ask-password anima-daemon-update.service 2>&1; echo status=$?", check=False).stdout
    record = {"case": "probes", "write": write, "network": network,
              "daemon_account_starts_update_unit": systemctl_as_daemon.strip().splitlines()[-2:]}
    print(json.dumps(record), flush=True)
    vm.ssh("/opt/u3/install.sh reset")
    return record


def hostile(vm):
    """Requests that the daemon side controls; each is refused and nothing changes (ROL-010, ROL-011)."""
    cases = {
        "malformed": "printf 'not json' >R",
        "extra_field": "printf '{\"version\":\"2.0.0\",\"sha256\":\"%s\",\"size\":1,\"path\":\"/bin/sh\"}' $(printf %064d 0) >R",
        "symlink_request": "ln -s /etc/shadow R",
        "fifo_request": "mkfifo R",
        "oversize": "head -c 9000 /dev/zero >R",
        "wrong_digest": "cp /opt/u3/candidates/2.0.0-good staged && printf '{\"version\":\"2.0.0\",\"sha256\":\"%s\",\"size\":%s}' "
                        "$(printf %064d 0) $(stat -c %s staged) >R",
        "lower_version": "cp /opt/u3/candidates/1.0.0-good staged && printf '{\"version\":\"0.9.0\",\"sha256\":\"%s\",\"size\":%s}' "
                         "$(sha256sum staged | cut -d\" \" -f1) $(stat -c %s staged) >R",
        "third_try": "cp /opt/u3/candidates/2.0.0-good staged && printf '{\"version\":\"2.0.0\",\"sha256\":\"%s\",\"size\":%s}' "
                     "$(sha256sum staged | cut -d\" \" -f1) $(stat -c %s staged) >R",
    }
    outcomes = {}
    for name, script in cases.items():
        vm.ssh("/opt/u3/install.sh reset")
        if name == "third_try":
            vm.ssh("echo '{\"2.0.0\": 2}' >/var/lib/anima-daemon-update/tries.json")
        vm.ssh("cd /var/lib/anima-daemon/update && runuser -u anima-daemon -- sh -c '%s && mv -T R request'"
               % script.replace("'", "'\\''"))
        result, _ = wait_result(vm, 15)
        outcomes[name] = {"result": result, "files": files(vm)["versions"], "daemon": daemon(vm).get("Mark")}
    record = {"case": "hostile requests", "outcomes": outcomes}
    print(json.dumps(record), flush=True)
    return record


def fuzz(rounds=20000, seed=897):
    """Property test on the host: the request and mark parsers never raise and accept only exact forms."""
    import importlib.util
    import random
    spec = importlib.util.spec_from_file_location("program", HERE / "program.py")
    program = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(program)
    rng = random.Random(seed)
    good = json.dumps({"version": "2.0.0", "sha256": "a" * 64, "size": 10}).encode()
    accepted = 0
    for _ in range(rounds):
        raw = bytearray(good)
        for _ in range(rng.randint(0, 4)):
            choice = rng.random()
            if choice < 0.4 and raw:
                raw[rng.randrange(len(raw))] = rng.randrange(256)
            elif choice < 0.7:
                raw.insert(rng.randrange(len(raw) + 1), rng.randrange(256))
            elif raw:
                del raw[rng.randrange(len(raw))]
        request, problem = program.parse_request(bytes(raw))
        assert (request is None) != (problem is None)
        if request is not None:
            accepted += 1
            assert set(request) == {"version", "sha256", "size"}
            assert program.parse_version(request["version"]) is not None
            assert type(request["size"]) is int and 0 < request["size"] <= program.MAX_PROGRAM
    for raw in (b"", b"\xff" * 9, b"[]", b"null", b'{"version":"2.0.0","sha256":"' + b"A" * 64 + b'","size":1}',
                b'{"version":"02.0.0","sha256":"' + b"a" * 64 + b'","size":1}',
                b'{"version":"2.0.0","sha256":"' + b"a" * 64 + b'","size":true}',
                b'{"version":"2.0.0","sha256":"' + b"a" * 64 + b'","size":1e3}'):
        assert program.parse_request(raw)[0] is None, raw
    record = {"case": "parser property test", "rounds": rounds, "seed": seed, "accepted_mutations": accepted,
              "raised": 0}
    print(json.dumps(record), flush=True)
    return record


CASES = {
    "good": simple("2.0.0-good"),
    "exit0": simple("2.0.0-exit0"),
    "exit0-restart-on-failure": simple("2.0.0-exit0", name="exit0-restart-on-failure",
                                       before=lambda vm: drop_in(vm, "anima-daemon.service", "[Service]\\nRestart=on-failure") or {}),
    "crash": simple("2.0.0-crash"),
    "crash-default-start-limit": simple("2.0.0-crash", name="crash-default-start-limit",
                                        before=lambda vm: drop_in(vm, "anima-daemon.service",
                                                                  "[Unit]\\nStartLimitIntervalSec=10s\\nStartLimitBurst=5") or {}),
    "crash-tight-start-limit": simple("2.0.0-crash", name="crash-tight-start-limit",
                                      before=lambda vm: drop_in(vm, "anima-daemon.service",
                                                                "[Unit]\\nStartLimitIntervalSec=120s\\nStartLimitBurst=2") or {}),
    "crash-tight-start-limit-no-reset": simple(
        "2.0.0-crash", name="crash-tight-start-limit-no-reset",
        before=lambda vm: (drop_in(vm, "anima-daemon.service", "[Unit]\\nStartLimitIntervalSec=120s\\nStartLimitBurst=2"),
                           vm.ssh("mkdir -p /etc/systemd/system/anima-daemon-update.service.d && printf '[Service]\\nEnvironment=U3_NO_RESET=1\\n' "
                                  ">/etc/systemd/system/anima-daemon-update.service.d/u3.conf && systemctl daemon-reload")) and {}),
    "silent": simple("2.0.0-silent"),
    "person-stop": simple("2.0.0-silent", name="person-stop", after_start=person_stop),
    "reboot-silent": simple("2.0.0-silent", name="reboot-silent", after_start=reboot_during_check),
    "power-cut-crash": simple("2.0.0-crash", name="power-cut-crash", after_start=power_cut_during_check),
    # Negative control: the replacement unit runs the file that it replaces, so after the start of the
    # machine the new version makes the decision (ROL-030 forbids it).
    "power-cut-crash-updater-is-current": simple(
        "2.0.0-crash", name="power-cut-crash-updater-is-current", limit=120, after_start=power_cut_during_check,
        before=lambda vm: vm.ssh("mkdir -p /etc/systemd/system/anima-daemon-update.service.d && printf "
                                 "'[Service]\\nExecStart=\\nExecStart=/usr/local/lib/anima-daemon/anima-daemon update\\n' "
                                 ">/etc/systemd/system/anima-daemon-update.service.d/u3.conf && systemctl daemon-reload") and {}),
}


def main():
    if sys.argv[1:] == ["fuzz"]:
        fuzz()
        return
    work, image = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    chosen = sys.argv[3:] or ["fuzz", "probes", "hostile", *CASES]
    work.mkdir(parents=True, exist_ok=True)
    vm = Vm(work, image)
    records = json.loads(RESULTS.read_text()) if RESULTS.exists() and sys.argv[3:] else []
    try:
        booted = vm.boot()
        vm.ssh("mkdir -p /opt/u3/candidates && chown u3 /opt/u3 /opt/u3/candidates")
        vm.copy([HERE / name for name in ("anima-daemon.unit", "anima-daemon-update.unit",
                                          "anima-daemon-update.path.unit", "install.sh")], "/opt/u3/")
        vm.copy(candidates(work / "candidates"), "/opt/u3/candidates/")
        vm.ssh("chown -R root:root /opt/u3 && chmod 0755 /opt/u3/install.sh && /opt/u3/install.sh setup && sync")
        host = vm.ssh("systemctl --version | head -1; uname -r; . /etc/os-release; echo $PRETTY_NAME").stdout.split("\n")
        environment = {"case": "environment", "systemd": host[0], "kernel": host[1], "os": host[2],
                       "seconds_first_boot_to_ssh": booted,
                       "program_sha256": hashlib.sha256((HERE / "program.py").read_bytes()).hexdigest()}
        print(json.dumps(environment), flush=True)
        records = [r for r in records if r["case"] not in chosen and r["case"] != "environment"] + [environment]
        for name in chosen:
            started = time.monotonic()
            special = {"fuzz": lambda _: fuzz(), "probes": probes, "hostile": hostile}
            record = special.get(name, CASES.get(name))(vm)
            record["case"] = name
            record["seconds_case"] = round(time.monotonic() - started, 1)
            records.append(record)
            RESULTS.write_text(json.dumps(records, indent=1) + "\n")
    finally:
        vm.stop()


if __name__ == "__main__":
    main()
