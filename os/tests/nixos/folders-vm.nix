# Shared folders on a real Btrfs drive: the limit, the files account, restore points, a stop in
# the middle of a change, the files that a person looks through, and the erase of only what the
# record knows.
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
  # The two longest paths, with each byte written as six.
  longest = pkgs.writeText "longest-request.py" ''
    import json, sys
    path = chr(1) * 4096
    print(json.dumps({"action": "move-file", "id": sys.argv[1], "from": path, "to": path}))
  '';
in
pkgs.testers.runNixOSTest {
  name = "anima-os-folders";
  nodes.machine = { lib, ... }: {
    _module.args.workspaceRoot = workspaceRoot;
    imports = [ ../../modules/folders.nix ];
    virtualisation = { memorySize = 1024; additionalPaths = [ nest synchronize longest ]; emptyDiskImages = [ 40960 ]; };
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
    import shlex

    # The parts that did not pass, and why. The others still run, so that one run shows everything.
    failed: dict[str, str] = {}

    def part(name, *needs):
        def run(body):
            missing = [need for need in needs if need in failed]
            if missing:
                failed[name] = f"did not run, because it needs: {missing}"
                return
            try:
                with subtest(name):
                    body()
            except Exception as error:
                failed[name] = f"{type(error).__name__}: {error}"
                print(f"FAILED PART: {name}: {failed[name]}")
                recover()
        return run

    def recover():
        """End what a failed part can leave: a machine that is off, a mount, a lock, a stopped broker."""
        machine.start()
        machine.wait_for_unit("multi-user.target")
        print(machine.execute("journalctl --no-pager -n 60 -u anima-folders-broker -u anima-folders-daily")[1])
        if machine.execute("mountpoint -q /persist")[0] != 0:
            start()
            return
        machine.execute("systemctl stop --no-block anima-folders-daily.service")
        machine.execute("systemctl kill -s CONT anima-folders-broker.service")
        machine.execute("umount /persist/folders/*/data/drive")
        machine.succeed("timeout 60 flock /run/anima-os/maintenance.lock true")
        machine.execute("systemctl reset-failed anima-folders-broker.service")
        machine.succeed("systemctl restart anima-folders-broker.service")

    def ask(words, code=None):
        return checked(machine.execute(f"anima-os-folders {words}"), code)

    def request(action, code=None, **fields):
        sent = shlex.quote(json.dumps({"action": action, **fields}))
        return checked(machine.execute(f"printf %s {sent} | anima-os-folders request"), code)

    def checked(answer, code):
        status, text = answer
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
    machine.succeed("mkdir /persist/elsewhere && echo keep > /persist/elsewhere/keep")
    # A name that no command line would survive.
    odd = "--a\n'$(id)'"
    aside = ""

    BELOW = ["default:user::rwx", "default:group::rwx", "default:other::---"]
    INSIDE = ["user::rwx", "group::rwx", "other::---", *BELOW]
    TOP = ["user::rwx", "user:root:--x", "group::rwx", "mask::rwx", "other::---", *BELOW]

    def access(directory):
        return machine.succeed(f"getfacl -cp {directory}").split()

    @part("root without the right to pass modes can enter a folder, and not list it")
    def enters():
        # Such as Samba, when it closes a share.
        weak = "setpriv --bounding-set=-dac_override,-dac_read_search --inh-caps=-dac_override,-dac_read_search "
        assert access(path) == TOP, access(path)
        machine.succeed(f"{weak} bash -c 'cd {path}'")
        machine.fail(f"{weak} ls {path}")
        machine.fail(f"{weak} touch {path}/new")
        # A folder of an earlier version gets the entry when the broker starts, also in Removed.
        old = ask(f"create --name Earlier --limit {gib}")["id"]
        ask(f"remove {old} --confirm Earlier")
        place = f"/persist/folders/{old}/data"
        for each in (path, place):
            machine.succeed(f"setfacl --remove u:0,m {each} && chmod 2770 {each}")
            assert access(each) == INSIDE, access(each)
        machine.fail(f"{weak} bash -c 'cd {path}'")
        machine.succeed("systemctl restart anima-folders-broker.service")
        # The first answer comes after that work.
        ask("list")
        assert access(path) == TOP and access(place) == TOP, access(place)
        machine.succeed(f"test $(stat -c %a:%u:%g {path}) = 2770:60600:60600")
        machine.succeed(f"test $(stat -c %a:%u:%g /persist/folders/{films}) = 750:0:60600")
        ask(f"purge {old} --confirm Earlier")

    @part("applications and people can change each other's files, and a stranger none")
    def works_together():
        machine.succeed(as_files(f"umask 022; echo app > {path}/app"))
        machine.succeed(f"su person -c 'umask 022; echo person > {path}/person'")
        machine.succeed(as_files(f"echo more >> {path}/person"))
        machine.succeed(f"su person -c 'echo more >> {path}/app'")
        machine.fail(f"su stranger -c 'ls {path}'")
        machine.fail("su person -c 'anima-os-folders list'")

    @part("a person looks through the files of a folder and changes them")
    def looks_through():
        browse = ask(f"create --name Browse --limit {gib}")["id"]
        place = ask(f"show {browse}")["path"]
        request("make-directory", id=browse, path="Season 1")
        request("make-directory", "name_taken", id=browse, path="Season 1")
        season = f"\"{place}/Season 1\""
        machine.succeed(f"test $(stat -c %a:%u:%g {season}) = 2770:60600:60600")
        assert access(season) == INSIDE and access(place) == TOP, access(place)
        machine.succeed(as_files(f"umask 022; echo app > {season}/app"))
        machine.succeed(f"su person -c 'umask 022; echo person > {season}/person'")
        machine.succeed(as_files(f"ln -s /persist/elsewhere {place}/out"))

        # The file of another account.
        request("move-file", id=browse, **{"from": "Season 1/person", "to": odd})
        request("move-file", "name_taken", id=browse, **{"from": "Season 1/app", "to": odd})
        request("move-file", "bad_path", id=browse, **{"from": "Season 1/app", "to": "out/app"})
        request("move-file", "bad_path", id=browse, **{"from": "Season 1", "to": "Season 1/in"})
        listed = request("list-files", id=browse, path="")
        kinds = [(entry["name"], entry["kind"]) for entry in listed["entries"]]
        assert kinds == [("Season 1", "folder"), (odd, "file"), ("out", "other")], listed
        request("list-files", "bad_path", id=browse, path="out")
        request("list-files", "bad_path", id=browse, path="../../..")
        request("list-files", "not_a_folder", id=browse, path="Season 1/app")

        # A mount is another drive. The broker starts again to be sure that it sees this one.
        machine.succeed(f"mkdir {place}/drive && mount --bind /persist/elsewhere {place}/drive")
        machine.succeed("systemctl restart anima-folders-broker.service")
        request("list-files", "bad_path", id=browse, path="drive")
        request("remove-file", "bad_path", id=browse, path="drive", kind="folder", confirm="drive")
        machine.succeed(f"umount {place}/drive && rmdir {place}/drive")
        # The same with a whole volume of another place, which must stay read-only.
        machine.succeed("btrfs subvolume create /persist/foreign && echo keep > /persist/foreign/keep")
        machine.succeed("btrfs property set -t subvol /persist/foreign ro true")
        machine.succeed(f"mkdir {place}/drive && mount --bind /persist/foreign {place}/drive")
        machine.succeed("systemctl restart anima-folders-broker.service")
        request("remove-file", "bad_path", id=browse, path="drive", kind="folder", confirm="drive")
        machine.succeed("btrfs property get -t subvol /persist/foreign ro | grep ro=true && grep keep /persist/foreign/keep")
        machine.succeed(f"umount {place}/drive && rmdir {place}/drive")

        machine.succeed("flock /run/anima-os/maintenance.lock sleep 10 >/dev/null 2>&1 & sleep 1")
        request("list-files", id=browse, path="Season 1")
        request("make-directory", "busy", id=browse, path="Season 2")
        machine.succeed("flock /run/anima-os/maintenance.lock true")

    @part("a person erases a file, a link and a tree, and nothing outside")
    def erases():
        browse = ask(f"create --name Erase --limit {gib}")["id"]
        place = ask(f"show {browse}")["path"]
        request("make-directory", id=browse, path="Season 1")
        machine.succeed(as_files(f"echo app > \"{place}/Season 1/app\"; echo b > {place}/b; ln -s /persist/elsewhere {place}/out"))
        request("move-file", id=browse, **{"from": "b", "to": odd})
        request("remove-file", "bad_path", id=browse, path="out/keep", kind="file", confirm="keep")
        request("remove-file", "not_confirmed", id=browse, path=odd, kind="file", confirm="a")
        request("remove-file", "changed", id=browse, path=odd, kind="folder", confirm=odd)
        request("remove-file", "changed", id=browse, path="Season 1", kind="file", confirm="Season 1")
        request("remove-file", id=browse, path=odd, kind="file", confirm=odd)
        request("remove-file", id=browse, path="out", kind="other", confirm="out")
        late = {"action": "remove-file", "id": browse, "path": "Season 1", "kind": "folder", "confirm": "Season 1"}
        deep = f"{place}/tree/" + "d/" * 100
        machine.succeed(as_files(f"mkdir -p {deep} && ln -s /persist/elsewhere {deep}out"))
        machine.succeed(as_files(f"btrfs subvolume create {deep}volume && echo x > {deep}volume/file"))
        machine.succeed(as_files(f"cd {deep}volume && mkdir -p " + "e/" * 150 + "end"))
        machine.succeed(as_files(f"btrfs property set -t subvol {deep}volume ro true"))
        machine.succeed(f"su person -c 'mkdir -m 700 {place}/tree/own && echo x > {place}/tree/own/file'")
        request("remove-file", id=browse, path="tree", kind="folder", confirm="tree")
        machine.succeed(f"test ! -e {place}/tree && test ! -e /persist/folders/{browse}/nested")
        machine.succeed("grep keep /persist/elsewhere/keep")
        # Nobody waits for this erase when the broker comes to it.
        machine.succeed("systemctl kill -s STOP anima-folders-broker.service")
        machine.fail(f"printf %s {shlex.quote(json.dumps(late))} | timeout -s KILL 2 anima-os-folders request")
        machine.succeed("systemctl kill -s CONT anima-folders-broker.service")
        left = request("list-files", id=browse, path="")["entries"]
        assert [entry["name"] for entry in left] == ["Season 1"], left
        ask(f"remove {browse} --confirm Erase")
        request("list-files", "in_use", id=browse, path="")
        request("remove-file", "in_use", id=browse, path="Season 1", kind="folder", confirm="Season 1")
        ask(f"purge {browse} --confirm Erase")

    @part("a repeated request, a wrong one and a broker that does not run")
    def asks_again():
        again = {"name": "Again", "limitBytes": gib, "requestId": "0199b1c2-9f40-7d11-a2b3-1c2d3e4f5a6c"}
        made = request("create", **again)["id"]
        assert request("create", **again)["id"] == made
        ask(f"create --name Again --limit {gib}", "name_taken")
        machine.succeed(f"python3 ${longest} {made} > /tmp/long")
        checked(machine.execute("anima-os-folders request < /tmp/long"), "bad_path")
        checked(machine.execute("head -c 70000 /dev/zero | anima-os-folders request"), "bad_request")
        machine.succeed("systemctl stop anima-folders-broker.service")
        request("list", "not_running")
        machine.succeed("systemctl start anima-folders-broker.service")
        ask(f"remove {made} --confirm Again")
        assert ask(f"show {made}")["removed"]["eraseBegan"] is False
        ask(f"purge {made} --confirm Again")

    @part("the limit stops the folder and not the server")
    def fills_up():
        machine.fail(as_files(f"head -c 1200M /dev/urandom > {path}/big"))
        machine.succeed("head -c 200M /dev/urandom > /persist/other && sync")
        machine.succeed(f"rm {path}/big && sync")
        ask(f"create --name Huge --limit {40 * gib}", "no_space")

    @part("a restore point stays as it was and restores beside")
    def restores():
        machine.succeed(as_files(f"echo app > {path}/app"))
        point = ask(f"restore-point add {films}")["id"]
        machine.succeed(f"echo changed > {path}/app")
        machine.fail(f"touch /persist/folders/{films}/points/{point}/x")
        machine.fail(f"su person -c 'ls /persist/folders/{films}/points'")
        old = ask(f"restore-point restore {films} {point} --name Old")["id"]
        copy = ask(f"show {old}")["path"]
        machine.succeed(f"grep app {copy}/app && grep changed {path}/app")
        assert access(copy) == TOP, access(copy)
        machine.succeed(as_files(f"echo new > {copy}/new"))
        assert ask(f"show {old}")["access"] == []

    @part("a restore leaves out a copy that was not complete when its point was made")
    def restores_during_a_copy():
        machine.succeed(as_files(f"mkdir -p {path}/.anima-bring-1/in/" + "d/" * 100 + f" && echo x > {path}/.anima-bring-1/in/file"))
        machine.succeed(as_files(f"ln -s /persist/elsewhere {path}/.anima-bring-1/link"))
        assert request("list-files", id=films, path="")["hidden"] == 1
        during = ask(f"restore-point add {films}")["id"]
        clean = ask(f"restore-point restore {films} {during} --name Clean")["id"]
        listed = request("list-files", id=clean, path="")
        assert listed["hidden"] == 0 and listed["entries"], listed
        machine.succeed(f"test -d /persist/folders/{films}/points/{during}/.anima-bring-1/in")
        machine.succeed(f"test ! -e /persist/folders/{clean}/nested && grep keep /persist/elsewhere/keep")
        clean_path = ask(f"show {clean}")["path"]
        machine.succeed(f"test $(stat -c %a:%u:%g {clean_path}) = 2770:60600:60600")
        machine.succeed(as_files(f"echo new > {clean_path}/new"))
        machine.succeed(f"rm -r {path}/.anima-bring-1")
        ask(f"remove {clean} --confirm Clean")
        ask(f"purge {clean} --confirm Clean")

    @part("the point of a copy is hidden, and goes also when its folder is in Removed")
    def hides_the_point_of_a_copy():
        aside = ask(f"create --name Copied --limit {gib}")["id"]
        copy = "0199b1c2-9f40-7d11-a2b3-1c2d3e4f5a6b"
        assert ask(f"restore-point add {aside} --temporary {copy}") == {"id": copy, "complete": True}
        assert ask(f"restore-point list {aside}")["points"] == []
        assert ask(f"show {aside}")["lastPointAt"] is None
        ask(f"remove {aside} --confirm Copied")
        ask(f"restore-point remove {aside} {copy} --confirm Copied")
        machine.succeed(f"test ! -e /persist/folders/{aside}/points/{copy}")
        ask(f"purge {aside} --confirm Copied")

    @part("a stop in the middle of a change")
    def stops_in_a_change():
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

    @part("only what the record knows is erased")
    def erases_only_its_own():
        machine.succeed("btrfs subvolume create /persist/folders/mine")
        ask(f"purge {films} --confirm Films", "in_use")
        ask(f"remove {films} --confirm Films")
        machine.fail(f"su person -c 'ls {path}'")
        ask(f"purge {films} --confirm films", "not_confirmed")
        ask(f"purge {films} --confirm Films")
        machine.succeed(f"test ! -e /persist/folders/{films} && test -d /persist/folders/mine")
        assert {"kind": "unknown-folder", "name": "mine"} in ask("check")["differences"]

    @part("volumes that an application made inside a folder")
    def takes_volumes_apart():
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

    @part("an erased folder does not come back after a power loss")
    def loses_power():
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

    @part("no date before a time server set the clock")
    def waits_for_the_clock():
        machine.succeed("date --set '2030-01-01 12:00'")
        global aside
        watched = ask(f"create --name Watched --limit {gib}")["id"]
        aside = ask(f"create --name Aside --limit {gib}")["id"]
        assert ask(f"show {aside}")["createdAt"] is None
        ask(f"remove {aside} --confirm Aside")
        machine.succeed("systemctl start --no-block anima-folders-daily.service")
        machine.sleep(10)
        assert ask(f"show {aside}")["removed"]["lastDay"] is None
        assert ask(f"restore-point list {watched}")["points"] == []
        synchronize()
        machine.wait_until_succeeds("systemctl show -p ActiveState anima-folders-daily.service | grep inactive", timeout=60)
        assert ask(f"restore-point list {watched}")["points"][0]["kind"] == "daily"
        assert days(aside) == 0

    @part("a wrong date counts as one day", "no date before a time server set the clock")
    def counts_a_wrong_date_once():
        machine.succeed("date --set '2090-01-01 12:00'")
        synchronize()
        machine.succeed("systemctl start anima-folders-daily.service")
        assert days(aside) == 1
        machine.succeed("date --set '2030-01-02 12:00'")
        synchronize()
        machine.succeed("systemctl start anima-folders-daily.service")
        assert days(aside) == 1

    @part("a busy server delays the daily run and does not lose it", "no date before a time server set the clock", "a wrong date counts as one day")
    def waits_for_maintenance():
        machine.succeed("date --set '2030-01-03 12:00'")
        synchronize()
        machine.succeed("flock /run/anima-os/maintenance.lock sleep 20 >/dev/null 2>&1 & sleep 1")
        machine.succeed("systemctl start anima-folders-daily.service")
        assert days(aside) == 2
        machine.fail("systemctl is-enabled anima-folders-daily.timer")

    assert not failed, "These parts failed:\n" + "\n".join(f"{name}: {why}" for name, why in failed.items())
  '';
}
