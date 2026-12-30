# Shared folders on a real Btrfs drive: the limit, the files account, restore points, a stop in
# the middle of a change and the erase of only what the record knows.
{ pkgs, workspaceRoot }:
let
  # What an application can do with its own rights: volumes with a hostile name, one inside
  # another, one read-only and one very deep, and links to files outside.
  nest = pkgs.writeShellScript "make-nested-volumes" ''
    set -eu
    cd "$1"
    first=$'-r\nID 5 gen 1 top level 5 path x'
    btrfs subvolume create "./$first"
    btrfs subvolume create "./$first/second"
    echo inside > "./$first/second/file"
    ln -s /persist/outside "./$first/second/link"
    # A snapshot has an empty directory that cannot move where the original had a volume; here
    # it is at the depth where the erase moves a directory.
    edge="./$first/$(printf 'e/%.0s' $(seq 63))"
    mkdir -p "$edge"
    btrfs subvolume create "$edge/fourth"
    btrfs subvolume snapshot "./$first" ./copy
    btrfs subvolume create ./copy/fifth
    btrfs subvolume snapshot -r "./$first" ./read-only
    btrfs property set -t subvol "./$first" ro true
    mkdir -p "$(printf 'd/%.0s' $(seq 100))"
    btrfs subvolume create "./$(printf 'd/%.0s' $(seq 100))third"
    btrfs property set -t subvol . ro true
  '';
  # Set the largest error of the kernel clock, as a time server does. Each change of the date sets
  # it back to "not synchronized".
  synchronize = pkgs.writeText "synchronize-clock.py" ''
    import ctypes
    class Timex(ctypes.Structure):
        _fields_ = [("modes", ctypes.c_uint), ("offset", ctypes.c_long), ("freq", ctypes.c_long),
                    ("maxerror", ctypes.c_long), ("rest", ctypes.c_long * 32)]
    timex = Timex(modes=4, maxerror=1000)
    assert ctypes.CDLL(None, use_errno=True).adjtimex(ctypes.byref(timex)) >= 0
  '';
in
pkgs.testers.runNixOSTest {
  name = "anima-os-folders";
  nodes.machine = { lib, ... }: {
    _module.args.workspaceRoot = workspaceRoot;
    imports = [ ../../modules/folders.nix ];
    virtualisation = { memorySize = 1024; additionalPaths = [ nest synchronize ]; emptyDiskImages = [ 40960 ]; };
    environment.systemPackages = [ pkgs.btrfs-progs pkgs.acl pkgs.python3 pkgs.util-linux ];
    users.users.person = { isNormalUser = true; extraGroups = [ "anima-files" ]; };
    users.users.stranger.isNormalUser = true;
    # The test makes the drive first.
    systemd.services.anima-folders-broker.wantedBy = lib.mkForce [ ];
    # The execution module turns on the quota on a server.
    systemd.services.anima-workspace-storage = {
      serviceConfig = { Type = "oneshot"; RemainAfterExit = true; };
      script = "${pkgs.btrfs-progs}/bin/btrfs quota enable /persist";
    };
  };
  testScript = ''
    import json

    def ask(words, code=None):
        status, text = machine.execute(f"anima-os-folders {words}")
        reply = json.loads(text)
        if code is None:
            assert status == 0 and reply["ok"], text
            return reply["data"]
        assert status != 0 and reply["error"]["code"] == code, text

    def as_files(command):
        return f"setpriv --reuid=60600 --regid=60600 --clear-groups sh -c '{command}'"

    def start():
        machine.wait_for_unit("multi-user.target")
        machine.succeed("mkdir -p /persist && mount /dev/vdb /persist")
        machine.succeed("systemd-tmpfiles --create --prefix=/persist --prefix=/run/anima-os")
        # Started means ready: no wait for the socket.
        machine.succeed("systemctl start anima-folders-broker.service && test -S /run/anima-folders/broker.sock")

    def synchronize():
        machine.succeed("python3 ${synchronize}")
        machine.succeed("timedatectl show --property=NTPSynchronized | grep yes")

    def days(folder):
        return ask(f"show {folder}")["removed"]["days"]

    machine.wait_for_unit("multi-user.target")
    machine.succeed("mkfs.btrfs -f /dev/vdb")
    start()

    machine.succeed("findmnt -n -o OPTIONS /persist/folders | grep nosuid | grep nodev")

    gib = 1 << 30
    films = ask(f"create --name Films --limit {gib}")["id"]
    path = ask(f"show {films}")["path"]
    machine.succeed(f"test $(stat -c %a:%u:%g {path}) = 2770:60600:60600")

    with subtest("applications and people can change each other's files, and a stranger none"):
        machine.succeed(as_files(f"umask 022; echo app > {path}/app"))
        machine.succeed(f"su person -c 'umask 022; echo person > {path}/person'")
        machine.succeed(as_files(f"echo more >> {path}/person"))
        machine.succeed(f"su person -c 'echo more >> {path}/app'")
        machine.fail(f"su stranger -c 'ls {path}'")
        machine.fail("su person -c 'anima-os-folders list'")

    with subtest("the limit stops the folder and not the server"):
        machine.fail(as_files(f"head -c 1200M /dev/urandom > {path}/big"))
        machine.succeed("head -c 200M /dev/urandom > /persist/other && sync")
        machine.succeed(f"rm {path}/big && sync")
        ask(f"create --name Huge --limit {40 * gib}", "no_space")

    with subtest("a restore point stays as it was and restores beside"):
        point = ask(f"restore-point add {films}")["id"]
        machine.succeed(f"echo changed > {path}/app")
        machine.fail(f"touch /persist/folders/{films}/points/{point}/x")
        machine.fail(f"su person -c 'ls /persist/folders/{films}/points'")
        old = ask(f"restore-point restore {films} {point} --name Old")["id"]
        copy = ask(f"show {old}")["path"]
        machine.succeed(f"grep app {copy}/app && grep changed {path}/app")
        machine.succeed(as_files(f"echo new > {copy}/new"))
        assert ask(f"show {old}")["access"] == []

    with subtest("the point of a copy is hidden, and goes also when its folder is in Removed"):
        aside = ask(f"create --name Copied --limit {gib}")["id"]
        copy = "0199b1c2-9f40-7d11-a2b3-1c2d3e4f5a6b"
        assert ask(f"restore-point add {aside} --temporary {copy}") == {"id": copy, "complete": True}
        assert ask(f"restore-point list {aside}")["points"] == []
        ask(f"remove {aside} --confirm Copied")
        ask(f"restore-point remove {aside} {copy} --confirm Copied")
        machine.succeed(f"test ! -e /persist/folders/{aside}/points/{copy}")
        ask(f"purge {aside} --confirm Copied")

    with subtest("a stop in the middle of a change"):
        for wait in range(1, 12):
            machine.execute(f"anima-os-folders create --name T{wait} --limit {gib} & sleep 0.0{wait}; systemctl kill -s KILL anima-folders-broker.service; wait")
            machine.succeed("systemctl reset-failed anima-folders-broker.service; systemctl restart anima-folders-broker.service")
            kinds = {d["kind"] for d in ask("check")["differences"]}
            assert kinds <= {"missing-files"}, kinds
        # A person can clear what is only in the record. Else the daily run fails each day.
        for left in [d["folder"] for d in ask("check")["differences"]]:
            name = ask(f"show {left}")["name"]
            ask(f"remove {left} --confirm {name}")
            ask(f"purge {left} --confirm {name}")
        assert ask("check")["differences"] == []

    with subtest("only what the record knows is erased"):
        machine.succeed("btrfs subvolume create /persist/folders/mine")
        ask(f"purge {films} --confirm Films", "in_use")
        ask(f"remove {films} --confirm Films")
        machine.fail(f"su person -c 'ls {path}'")
        ask(f"purge {films} --confirm films", "not_confirmed")
        ask(f"purge {films} --confirm Films")
        machine.succeed(f"test ! -e /persist/folders/{films} && test -d /persist/folders/mine")
        assert {"kind": "unknown-folder", "name": "mine"} in ask("check")["differences"]

    with subtest("volumes that an application made inside a folder"):
        machine.succeed("mkdir /persist/outside && echo keep > /persist/outside/keep")
        nested = ask(f"create --name Nested --limit {gib}")["id"]
        path = ask(f"show {nested}")["path"]
        whole = ask(f"restore-point add {nested}")["id"]
        machine.succeed(f"setpriv --reuid=60600 --regid=60600 --clear-groups ${nest} {path}")
        part = ask(f"restore-point add {nested}")["id"]
        complete = {p["id"]: p["complete"] for p in ask(f"restore-point list {nested}")["points"]}
        assert complete == {whole: True, part: False}, complete
        assert {"kind": "nested-volumes", "folder": nested} in ask("check")["differences"]
        ask(f"remove {nested} --confirm Nested")
        ask(f"purge {nested} --confirm Nested")
        machine.succeed(f"test ! -e /persist/folders/{nested} && grep keep /persist/outside/keep")
        machine.fail(f"btrfs subvolume list /persist | grep -e second -e third -e fourth -e fifth -e {nested}")

    with subtest("an erased folder does not come back after a power loss"):
        gone = ask(f"create --name Gone --limit {gib}")["id"]
        ask(f"restore-point add {gone}")
        ask(f"remove {gone} --confirm Gone")
        machine.succeed("sync")
        ask(f"purge {gone} --confirm Gone")
        machine.crash()
        machine.start()
        start()
        machine.fail(f"test -e /persist/folders/{gone}")
        assert gone not in json.dumps(ask("check")) + json.dumps(ask("list"))

    with subtest("no date before a time server set the clock"):
        machine.succeed("date --set '2030-01-01 12:00'")
        aside = ask(f"create --name Aside --limit {gib}")["id"]
        assert ask(f"show {aside}")["createdAt"] is None
        ask(f"remove {aside} --confirm Aside")
        machine.succeed("systemctl start --no-block anima-folders-daily.service")
        machine.sleep(10)
        assert ask(f"show {aside}")["removed"]["lastDay"] is None
        assert ask(f"restore-point list {old}")["points"] == []
        synchronize()
        machine.wait_until_succeeds("systemctl show -p ActiveState anima-folders-daily.service | grep inactive", timeout=60)
        assert ask(f"restore-point list {old}")["points"][0]["kind"] == "daily"
        assert days(aside) == 0

    with subtest("a wrong date counts as one day"):
        machine.succeed("date --set '2090-01-01 12:00'")
        synchronize()
        machine.succeed("systemctl start anima-folders-daily.service")
        assert days(aside) == 1
        machine.succeed("date --set '2030-01-02 12:00'")
        synchronize()
        machine.succeed("systemctl start anima-folders-daily.service")
        assert days(aside) == 1

    with subtest("a busy server delays the daily run and does not lose it"):
        machine.succeed("date --set '2030-01-03 12:00'")
        synchronize()
        machine.succeed("flock /run/anima-os/maintenance.lock sleep 20 >/dev/null 2>&1 & sleep 1")
        machine.succeed("systemctl start anima-folders-daily.service")
        assert days(aside) == 2
        machine.fail("systemctl is-enabled anima-folders-daily.timer")
  '';
}
