# Copies on a real USB drive: the first one, a changed one, a drive that is pulled out and a power
# loss in the middle, one file back, and a second server that has only the drive and the key. The
# people of the shared folders come to it with the same passwords.
{ pkgs, workspaceRoot }:
let
  # Both servers use one image, one after the other.
  server = { lib, ... }: {
    _module.args.workspaceRoot = workspaceRoot;
    imports = [ ../../modules/folders.nix ../../modules/backup.nix ../../modules/sharing.nix ];
    virtualisation = {
      memorySize = 2048;
      emptyDiskImages = [ 40960 ];
      qemu.options = [
        "-blockdev driver=raw,node-name=stick,file.driver=file,file.filename=../stick.img"
        "-device qemu-xhci,id=xhci"
        "-device usb-storage,bus=xhci.0,drive=stick,id=stick"
      ];
    };
    environment.systemPackages = [ pkgs.btrfs-progs pkgs.e2fsprogs pkgs.iproute2 pkgs.samba pkgs.util-linux ];
    services.resolved.enable = true;
    networking.hostName = lib.mkForce "attic";
    # The test makes the drive of the system first and starts each run itself.
    systemd.services.anima-folders-broker.wantedBy = lib.mkForce [ ];
    # The daily run at night would start the broker while a part keeps it stopped.
    services.anima-folders.dailyRestorePoints = false;
    systemd.services.anima-sharing-broker.wantedBy = lib.mkForce [ ];
    systemd.services.anima-backup-recover.wantedBy = lib.mkForce [ ];
    systemd.timers.anima-backup.enable = false;
    systemd.timers.anima-backup-test.enable = false;
    systemd.services.anima-workspace-storage = {
      serviceConfig = { Type = "oneshot"; RemainAfterExit = true; };
      script = "${pkgs.btrfs-progs}/bin/btrfs quota enable /persist";
    };
  };
in pkgs.testers.runNixOSTest {
  name = "anima-os-backup";
  nodes = {
    old = server;
    new = server;
    # The router of the home, and a computer in it.
    laptop = {
      networking.firewall.enable = false;
      environment.systemPackages = [ pkgs.samba ];
    };
  };
  testScript = { nodes, ... }: ''
    import json
    import shlex

    GIB = 1 << 30
    ROUTER = "${(pkgs.lib.head nodes.laptop.networking.interfaces.eth1.ipv4.addresses).address}"
    HOME = "${(pkgs.lib.head nodes.new.networking.interfaces.eth1.ipv4.addresses).address}"
    PASSWORD = "correct-horse-4711"

    def ask(machine, words, code=None, typed=""):
        machine.succeed(f"cat > /run/typed <<'END'\n{typed}\nEND")
        status, text = machine.execute(f"anima-os-backup {words} --json < /run/typed")
        reply = json.loads(text)
        if code is None:
            assert status == 0 and reply["ok"], text
            return reply["data"]
        assert status != 0 and reply["error"]["code"] == code, text

    def sharing(machine, action, **fields):
        sent = shlex.quote(json.dumps({"action": action, **fields}))
        return json.loads(machine.succeed(f"printf %s {sent} | anima-os-sharing request"))["data"]

    def choose_home(machine):
        machine.succeed(f"ip route replace default via {ROUTER} dev eth1 metric 10")
        # The router may need a moment to answer.
        def seen(_):
            return any(n["interface"] == "eth1" and n["router"] for n in sharing(machine, "list")["networks"])
        retry(seen, 60)
        found = next(n for n in sharing(machine, "list")["networks"] if n["interface"] == "eth1")
        sharing(machine, "set-network", network={"interface": "eth1", "router": found["router"]})
        retry(lambda _: sharing(machine, "list")["state"] == "on", 60)

    def opens(share, password=PASSWORD, command="ls"):
        login = shlex.quote(f"Anna%{password}")
        return laptop.execute(f"timeout 20 smbclient {shlex.quote(f'//{HOME}/{share}')} -U {login} -c {shlex.quote(command)}")[0] == 0

    def folders(machine, words):
        return json.loads(machine.succeed(f"anima-os-folders {words}"))["data"]

    def start(machine, first=False):
        machine.start()
        machine.wait_for_unit("multi-user.target")
        if first:
            machine.succeed("mkfs.btrfs -f /dev/vdb")
        machine.succeed("mkdir -p /persist && mount /dev/vdb /persist")
        machine.succeed("systemd-tmpfiles --create --prefix=/persist --prefix=/run")
        machine.succeed("systemctl start anima-folders-broker.service anima-sharing-broker.service")
        # What a time server leaves.
        machine.succeed("mkdir -p /run/systemd/timesync && touch /run/systemd/timesync/synchronized")
        machine.succeed("systemctl start anima-backup-recover.service")
        machine.wait_until_succeeds("lsblk --noheadings --output TRAN | grep usb", timeout=60)

    def points(machine, folder):
        # The list for a person hides the point of a copy.
        return machine.succeed(f"ls /persist/folders/{folder}/points 2>/dev/null || true").split()

    def nothing_mounted(machine):
        machine.fail("grep anima-backup /proc/self/mountinfo")

    def in_the_middle(machine, unit, words):
        machine.succeed(f"systemd-run --unit={unit} /run/current-system/sw/bin/anima-os-backup {words}")
        machine.wait_until_succeeds("anima-os-backup status | grep -q '\"running\"'", timeout=60)
        machine.sleep(2)
        machine.succeed(f"systemctl is-active {unit}")

    with open(old.state_dir.parent / "stick.img", "wb") as image:
        image.truncate(12 * GIB)

    laptop.start()
    laptop.wait_for_unit("multi-user.target")
    start(old, first=True)
    stick = old.succeed("lsblk --noheadings --paths --output NAME,TRAN | awk '$2 == \"usb\" {print $1}'").strip()
    old.succeed(f"mkfs.ext4 -q {stick} && udevadm settle")
    uuid = old.succeed(f"blkid -s UUID -o value {stick}").strip()

    photos = folders(old, f"create --name Photos --limit {8 * GIB}")["id"]
    path = folders(old, f"show {photos}")["path"]
    old.succeed(f"mkdir {path}/2026 && echo sand > {path}/2026/beach.jpg && chown -R 60600:60600 {path}/2026")

    films = folders(old, f"create --name Films --limit {GIB}")["id"]
    old.succeed(f"echo reel > {folders(old, f'show {films}')['path']}/reel")
    rights = [{"id": photos, "right": "write"}, {"id": films, "right": "read"}]
    sharing(old, "add-person", name="Anna", password=PASSWORD, folders=rights)
    choose_home(old)
    nt = json.loads(old.succeed("cat /persist/anima-sharing/people.json"))["people"][0]["key"]

    with subtest("no unit works before a person chose a place"):
        old.succeed("systemctl start anima-backup.service")
        old.succeed("systemctl show -p ConditionResult anima-backup.service | grep no")

    with subtest("only the USB drive can be chosen"):
        drives = ask(old, "place list")["candidates"]
        assert [d["fileSystem"] for d in drives if d["problem"] is None] == [uuid], drives
        system = old.succeed("blkid -s UUID -o value /dev/vdb").strip()
        ask(old, "place add --input-fd 0", "target_away", json.dumps({"fileSystem": system, "name": "No"}))

    with subtest("copies are off until the key is typed back"):
        place = ask(old, "place add --input-fd 0", typed=json.dumps({"fileSystem": uuid, "name": "Blue"}))["place"]["id"]
        key = ask(old, f"recovery create {place}")["recoveryKey"]
        old.succeed("systemctl start anima-backup.service")
        assert ask(old, "copies")["copies"] == []
        ask(old, f"recovery check {place} --key-fd 0", typed=key)
        old.fail(f"grep -rqF -- {key} /persist /run/anima-backup /run/anima-jobs")

    with subtest("the first copy, with the rights of the unit"):
        old.succeed("systemctl start anima-backup.service")
        copies = ask(old, "copies")["copies"]
        assert len(copies) == 3 and all(copy["complete"] for copy in copies), copies
        assert points(old, photos) == []
        nothing_mounted(old)
        assert ask(old, "status")["state"] == "ok"

    with subtest("the monthly test brings files back"):
        ask(old, f"test --place {place}")
        assert ask(old, "status")["places"][0]["test"]["state"] == "files_checked"
        old.fail(f"grep -rqiF --exclude-dir=anima-sharing -- {nt} /persist /run/anima-backup /run/anima-jobs")

    with subtest("one file of an earlier copy comes back beside the live folder"):
        thing = f"folder:{photos}"
        first = next(copy["copy"] for copy in copies if copy["thing"] == thing)
        old.succeed(f"echo changed > {path}/2026/beach.jpg")
        ask(old, f"run {thing} --place {place}")
        done = ask(old, f"restore {first} {thing} --path /2026/beach.jpg")
        old.succeed(f"grep sand {done['path']}/beach.jpg && grep changed {path}/2026/beach.jpg")
        whole = ask(old, f"restore {first} {thing}")["path"]
        old.succeed(f"test $(stat -c %a:%u:%g {whole}/2026) = $(stat -c %a:%u:%g {path}/2026)")

    old.succeed(f"head -c 3G /dev/urandom > {path}/film && sync")

    with subtest("the drive is pulled out in the middle"):
        in_the_middle(old, "pulled", f"run {thing} --place {place}")
        old.send_monitor_command("device_del stick")
        old.wait_until_succeeds("systemctl is-failed pulled", timeout=300)
        old.succeed("systemctl show -p ExecMainStatus pulled | grep -x ExecMainStatus=4")
        assert points(old, photos) == []
        nothing_mounted(old)
        assert ask(old, "status")["state"] == "target_away"
        old.send_monitor_command("device_add usb-storage,bus=xhci.0,drive=stick,id=stick")
        old.wait_for_file(f"/dev/disk/by-uuid/{uuid}", timeout=60)

    with subtest("the power goes away in the middle"):
        in_the_middle(old, "cut", f"run {thing} --place {place}")
        assert len(points(old, photos)) == 1
        old.crash()
        start(old)
        assert points(old, photos) == []
        job = "0199b1c2-9f40-7d11-a2b3-1c2d3e4f5a6b"
        ask(old, f"run --all --place {place} --job {job}")
        assert ask(old, f"run --all --place {place} --job {job}") == {"job": job, "alreadyStarted": True}
        assert ask(old, "status")["state"] == "ok"
        film = old.succeed(f"sha256sum < {path}/film")

    old.shutdown()
    start(new, first=True)

    with subtest("a second server needs only the drive and the key"):
        asked = {"fileSystem": uuid, "name": "Old server", "recoveryKey": "-".join(["0000"] * 8)}
        ask(new, "adopt --input-fd 0", "key_refused", json.dumps(asked))
        adopted = ask(new, "adopt --input-fd 0", typed=json.dumps(asked | {"recoveryKey": key}))
        found = {thing["name"]: thing for thing in adopted["things"]}
        assert {"Photos", "Server settings"} <= set(found), adopted
        back = ask(new, f"restore {found['Photos']['copy']} {thing}")["path"]
        assert new.succeed(f"sha256sum < {back}/film") == film
        new.succeed(f"grep changed {back}/2026/beach.jpg")
        new.fail(f"grep -rqF -- {key} /persist")

    with subtest("the keys of the people are only in the encrypted copy"):
        settings = found["Server settings"]["copy"]
        assert [e["name"] for e in ask(new, f"files {settings} /")["entries"]] == ["settings.json"]
        ask(new, f"files {settings} /persist/anima-sharing/people.json", "bad_request")
        restored = ask(new, f"restore {settings} server")["path"]
        assert new.succeed(f"ls -A {restored}").split() == ["settings.json"]
        new.fail(f"grep -rqiF -- {nt} /persist /run/anima-backup /run/anima-jobs")
        new.fail(f"journalctl | grep -iF -- {nt}")
        # The drive itself, below the file system.
        # One pass counts both words. The first one is a folder of restic, so the search works.
        found = new.succeed(
            f"tr -s '\\0' '\\n' < {stick} | grep -oaiF -e snapshots -e {nt} | tr a-z A-Z | sort | uniq -c",
            timeout=1800)
        assert "SNAPSHOTS" in found and nt.upper() not in found, found

    with subtest("the people open what came back, with the same passwords, at home only"):
        # It did not come from the old server.
        folders(new, f"create --name Films --limit {GIB}")
        shown = ask(new, f"people {settings}")
        assert shown["present"] == 0 and [p["name"] for p in shown["people"]] == ["Anna"], shown
        came = {folder["name"]: folder["folder"] for folder in shown["people"][0]["folders"]}
        assert came["Films"] is None and came["Photos"], came
        assert ask(new, f"restore-people {settings}")["state"] == "no_network"
        assert sharing(new, "list")["network"] is None
        new.succeed("systemctl show -P ActiveState anima-samba.service | grep -x inactive")
        choose_home(new)
        assert opens(came["Photos"]["name"])
        laptop.succeed("echo from-anna > /tmp/anna")
        assert opens(came["Photos"]["name"], command="put /tmp/anna anna")
        new.succeed(f"grep from-anna {back}/anna")
        assert not opens(came["Photos"]["name"], "wrong-horse-4711")
        assert not opens("Films")
        ask(new, f"restore-people {settings}", "needs_person")
        assert len(sharing(new, "list")["people"]) == 1

    with subtest("the old copies change only when the old server is off"):
        taken = adopted["place"]["id"]
        ask(new, f"run server --place {taken}", "needs_person")
        ask(new, f"place take-over {taken}", "bad_request")
        ask(new, f"place take-over {taken} --old-server-off")
        ask(new, f"run server --place {taken}")
        nothing_mounted(new)
  '';
}
