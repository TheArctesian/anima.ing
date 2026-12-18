#!/usr/bin/env python3
"""U6-daemon VM run: the real daemon replaces itself through the second unit on systemd system units.

    python3 trial.py <work folder> <debian cloud image> <programs folder> <signer> <key folder>

<programs folder> holds `anima-daemon-0.3.0`, `-0.4.0`, `-0.5.0` and `-0.7.0`, built by the worktree with the feature
`test-release-key` and the public half of the throwaway key in <key folder> (R-900). <signer> makes
and signs the release records with that key (`signer sign <key folder> <version> <file> <out>`). The work
folder holds the VM's keys, logs and results; keep it outside the repository. The image is opened with
snapshot=on, so it never changes; a reset of the VM keeps the overlay, as a loss of power keeps the disk.
The SSH host key is made here and pinned (SEC-006). The harness touches no machine but the VM that it starts.
"""
import importlib.util
import json
import shutil
import subprocess
import sys
import time
from pathlib import Path

# No __pycache__ in the repository from the import of the U3 harness.
sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
# The VM of the U3 record: boot, pinned SSH, copy, power cut.
_SPEC = importlib.util.spec_from_file_location("u3_trial", ROOT / "docs/research/updates/u3/system/trial.py")
u3 = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(u3)

BROKEN = "#!/bin/sh\n# A release that cannot start.\nexit 3\n"


def releases(work, programs, signer, key):
    folder = work / "u6" / "releases"
    shutil.rmtree(work / "u6", ignore_errors=True)
    folder.mkdir(parents=True)
    broken = work / "broken"
    broken.write_text(BROKEN)
    # 0.3.0 too: the hub serves the previous version of a machine for its rollback (K8 Section 8.3).
    for version, file in (("0.3.0", programs / "anima-daemon-0.3.0"), ("0.4.0", programs / "anima-daemon-0.4.0"), ("0.5.0", programs / "anima-daemon-0.5.0"),
                          ("0.6.0", broken), ("0.7.0", programs / "anima-daemon-0.7.0")):
        subprocess.run([str(signer), "sign", str(key), version, str(file), str(folder / version)], check=True)
    shutil.copy(programs / "anima-daemon-0.3.0", work / "u6" / "anima-daemon-0.3.0")
    shutil.copytree(ROOT / "crates" / "daemon" / "units", work / "u6" / "units")
    for name in ("fakehub.py", "setup.sh"):
        shutil.copy(HERE / name, work / "u6" / name)
    return work / "u6"


class Run:
    def __init__(self, vm):
        self.vm, self.rows, self.started = vm, [], time.monotonic()

    def sh(self, script):
        return self.vm.ssh(script, check=False).stdout

    def hub(self, name, value):
        path = "/var/lib/anima-fakehub/" + name
        if value is None:
            self.sh("rm -f %s" % path)
        else:
            text = value if isinstance(value, str) else json.dumps(value)
            self.sh("printf '%%s' '%s' > %s.tmp && chown anima-daemon: %s.tmp && mv %s.tmp %s"
                    % (text, path, path, path, path))

    def pushes(self):
        text = self.sh("grep '\"route\": \"push\"' /var/lib/anima-fakehub/pushes.jsonl 2>/dev/null | tail -n 400")
        return [json.loads(line) for line in text.splitlines() if line.strip()]

    def last_push(self, version=None):
        rows = [row for row in self.pushes() if version is None or row.get("daemonVersion") == version]
        return rows[-1] if rows else None

    def state(self):
        script = r"""
cd /usr/local/lib/anima-daemon
for f in anima-daemon anima-daemon.previous anima-daemon.updater; do
  [ -e $f ] && printf '%s %s %s\n' $f "$(stat -c %i $f)" "$(./$f --version 2>/dev/null || head -c 40 $f | tr '\n' ' ')"
done
echo "active $(systemctl is-active anima-daemon.service) restarts $(systemctl show -p NRestarts --value anima-daemon.service)"
for f in installed.json result.json tries.json; do echo "$f $(cat /var/lib/anima-daemon-update/$f 2>/dev/null)"; done
echo "state.json $(cat /var/lib/anima-daemon-update/state.json 2>/dev/null | head -c 300)"
echo "mark $(cat /var/lib/anima-daemon/check/good 2>/dev/null)"
"""
        return self.sh(script).strip().splitlines()

    def current(self):
        return self.sh("/usr/local/lib/anima-daemon/anima-daemon --version 2>/dev/null || echo none").strip()

    def wait(self, what, test, limit):
        started = time.monotonic()
        while time.monotonic() - started < limit:
            found = test()
            if found:
                return round(time.monotonic() - started, 1), found
            time.sleep(2)
        raise RuntimeError("timed out: %s\n%s" % (what, "\n".join(self.state())))

    def record(self, case, expected, seconds, push, note=""):
        row = {"case": case, "expected": expected, "seconds": seconds, "push": push,
               "state": self.state(), "note": note, "at": round(time.monotonic() - self.started)}
        self.rows.append(row)
        print(json.dumps(row, indent=1), flush=True)


def last_is(run, version, result, cause=None, tries=None, daemon=None):
    def test():
        for row in reversed(run.pushes()[-6:]):
            last = (row.get("update") or {}).get("last") or {}
            if (last.get("version") == version and last.get("result") == result
                    and (cause is None or last.get("cause") == cause)
                    and (tries is None or last.get("tries") == tries)
                    and (daemon is None or row.get("daemonVersion") == daemon)):
                return row
        return None
    return test


def cases(run):
    took, push = run.wait("the first push with an update member", lambda: (
        (lambda row: row if row and row.get("update") is not None else None)(run.last_push("0.3.0"))), 180)
    if push.get("updater") != "unit":
        raise RuntimeError("the batch does not say updater unit (U29): %s" % push)
    run.record("baseline", "0.3.0 reports the update member and updater unit: the second unit is found", took, push)

    run.hub("want.json", {"version": "0.4.0"})
    took, push = run.wait("0.4.0 installed", last_is(run, "0.4.0", "installed", daemon="0.4.0"), 300)
    run.record("update", "0.4.0 installed after its check; previous 0.3.0; updater is 0.4.0", took, push)

    run.hub("want.json", {"version": "0.3.0"})
    took, push = run.wait("rolled back to 0.3.0", last_is(run, "0.4.0", "rolled_back", "asked", daemon="0.3.0"), 300)
    run.record("rollback asked", "0.3.0 again; last names 0.4.0, the version left, rolled_back asked; "
               "the updater stays 0.4.0 (U11 F2)", took, push)
    updater = run.sh("/usr/local/lib/anima-daemon/anima-daemon.updater --version").strip()
    if updater != "anima-daemon 0.4.0":
        raise RuntimeError("a rollback lowered the updater (U11 F2): %s" % updater)

    run.hub("refuse.txt", "0.5.0")
    run.hub("want.json", {"version": "0.5.0"})
    took, push = run.wait("no_check, try 1", last_is(run, "0.5.0", "rolled_back", "no_check", 1), 600)
    run.record("no check, try 1", "0.5.0 never has a push accepted: back to 0.3.0 after 3 minutes", took, push)
    took, push = run.wait("no_check, try 2", last_is(run, "0.5.0", "rolled_back", "no_check", 2), 600)
    run.record("no check, try 2", "the hub repeats the instruction; the second try ends the same", took, push)
    time.sleep(90)
    kept = run.sh("/usr/local/lib/anima-daemon/anima-daemon.previous --version").strip()
    run.record("tries spent", "no third try (ROL-032): 0.3.0 runs, tries stay 2, the previous file is still 0.4.0",
               90, run.last_push(), "current: %s; previous file: %s" % (run.current(), kept))
    if kept != "anima-daemon 0.4.0":
        raise RuntimeError("a failed try lost the previous program (ROL-017): %s" % kept)

    run.hub("want.json", {"version": "0.6.0"})
    took, push = run.wait("start_failed", last_is(run, "0.6.0", "rolled_back", "start_failed", 1), 600)
    run.hub("want.json", None)
    run.record("start failed", "a release that exits at once: back to 0.3.0 after 3 failed starts", took, push)

    run.hub("want.json", {"version": "0.5.0", "again": True})
    took, _ = run.wait("0.5.0 in its check", lambda: "0.5.0" in run.current() and
                       "active" == run.sh("systemctl is-active anima-daemon").strip(), 300)
    time.sleep(5)
    run.sh("systemctl stop anima-daemon.service")
    stopped, _ = run.wait("the previous version back", lambda: "0.3.0" in run.current(), 120)
    time.sleep(20)
    run.record("person stop", "the previous version back, the daemon stays stopped, no try (R-899)", took + stopped,
               run.last_push(), "active after 20 s: " + run.sh("systemctl is-active anima-daemon").strip())
    run.hub("want.json", None)
    run.sh("systemctl start anima-daemon.service")
    run.wait("0.3.0 pushes again", lambda: (run.last_push() or {}).get("daemonVersion") == "0.3.0", 120)

    run.hub("want.json", {"version": "0.5.0", "again": True})
    took, _ = run.wait("0.5.0 in its check", lambda: "0.5.0" in run.current() and
                       "active" == run.sh("systemctl is-active anima-daemon").strip(), 300)
    time.sleep(5)
    before = run.state()
    run.vm.power_cut()
    boot = run.vm.wait_ssh(300)
    run.hub("refuse.txt", None)
    took2, push = run.wait("0.5.0 installed after the power cut", last_is(run, "0.5.0", "installed", daemon="0.5.0"), 600)
    run.record("power cut in the check", "the trial continues after the boot and 0.5.0 passes", took + boot + took2,
               push, "before the cut: %s" % before)
    previous = run.sh("/usr/local/lib/anima-daemon/anima-daemon.previous --version").strip()
    if previous != "anima-daemon 0.3.0" or "older" in run.sh("ls /usr/local/lib/anima-daemon"):
        raise RuntimeError("the previous program is %s" % previous)
    crash_window(run)


# The state of the trial as the second unit writes it just before the rename of a rollback.
ROLLED_BACK = (
    "python3 -c \"import json; p='/var/lib/anima-daemon-update/state.json'; s=json.load(open(p)); "
    "s['phase']='rolled_back'; s['ending']='no_check'; open(p+'.t','w').write(json.dumps(s))\" "
    "&& mv /var/lib/anima-daemon-update/state.json.t /var/lib/anima-daemon-update/state.json"
)
# The rename of a rollback, by hand, as the reviewed code did it before its state.
RENAMED = ("cd /usr/local/lib/anima-daemon && ln -f anima-daemon.previous anima-daemon.link "
           "&& mv -T anima-daemon.link anima-daemon")


def kept_programs(run, case):
    found = (run.current(), run.sh("/usr/local/lib/anima-daemon/anima-daemon.previous --version").strip(),
             "older" in run.sh("ls /usr/local/lib/anima-daemon"))
    if found != ("anima-daemon 0.5.0", "anima-daemon 0.3.0", False):
        raise RuntimeError("%s: the programs are %s" % (case, found))


def crash_window(run):
    """U11 F1: the second unit is killed in the check of a silent 0.7.0 (systemd starts it again
    after 5 s), once after it wrote `rolled_back` and before the rename, once after the rename and
    before the state. Each must roll back once, to 0.5.0, and keep 0.3.0 as the previous version."""
    run.hub("refuse.txt", "0.7.0")
    for case, (between, cause) in (("killed before the rename", (ROLLED_BACK, "tries 1")),
                                   ("killed after the rename", (RENAMED, "tries 2"))):
        run.hub("want.json", {"version": "0.7.0"})
        took, _ = run.wait("0.7.0 in its check", lambda: "0.7.0" in run.current(), 300)
        time.sleep(5)
        run.hub("want.json", None)
        run.sh("systemctl kill -s KILL anima-daemon-update.service && " + between)
        tries = int(cause.split()[1])
        took2, push = run.wait(case, last_is(run, "0.7.0", "rolled_back", "no_check", tries, daemon="0.5.0"), 400)
        run.record(case, "one rollback to 0.5.0; the previous version stays 0.3.0 (U11 F1)", took + 5 + took2, push)
        kept_programs(run, case)
    run.hub("refuse.txt", None)


def main():
    work, image, programs, signer, key = (Path(arg).resolve() for arg in sys.argv[1:6])
    work.mkdir(parents=True, exist_ok=True)
    staged = releases(work, programs, signer, key)
    vm = u3.Vm(work, image)
    run = Run(vm)
    try:
        print("boot", vm.boot(), flush=True)
        archive = shutil.make_archive(str(work / "u6"), "gztar", root_dir=staged)
        vm.copy([archive], "/tmp/u6.tar.gz")
        vm.ssh("rm -rf /opt/u6 && mkdir -p /opt/u6 && tar -xzf /tmp/u6.tar.gz -C /opt/u6")
        print(vm.ssh("bash /opt/u6/setup.sh 2>&1").stdout[-2000:], flush=True)
        cases(run)
    finally:
        (work / "results.json").write_text(json.dumps(run.rows, indent=1) + "\n")
        journal = vm.ssh("journalctl -o short-monotonic -u anima-daemon-update -u anima-daemon -u anima-fakehub "
                         "--no-pager | tail -n 3000", check=False).stdout
        (work / "journal.txt").write_text(journal)
        vm.stop()


if __name__ == "__main__":
    main()
