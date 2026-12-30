# Folders from a USB drive and from an old server on the network: a part that is left out, a wrong
# password, a server that is too old, a cut network, a power loss, a changed byte, a full folder, a
# link that points out, a cancel, and a password that is in no file after the end.
{ pkgs, workspaceRoot }:
let
  # The version of SMB is the only difference between the two old servers.
  old = protocol: { pkgs, ... }: {
    virtualisation = { memorySize = 768; diskSize = 6144; };
    services.samba = {
      enable = true;
      openFirewall = true;
      settings = {
        global = {
          "server min protocol" = "SMB2_02";
          "server max protocol" = protocol;
          "map to guest" = "Never";
        };
        media = {
          path = "/srv/media";
          "read only" = "no";
          "valid users" = "ann";
        };
      };
    };
    users.users.ann.isNormalUser = true;
    systemd.tmpfiles.rules = [ "d /srv/media 0755 ann users -" ];
    environment.systemPackages = [ pkgs.samba ];
  };
in pkgs.testers.runNixOSTest {
  name = "anima-os-bring-over";
  nodes = {
    attic = old "SMB3";
    ancient = old "SMB2_10";
    server = { lib, ... }: {
      _module.args.workspaceRoot = workspaceRoot;
      imports = [ ../../modules/folders.nix ../../modules/bring-over.nix ];
      virtualisation = {
        memorySize = 2048;
        emptyDiskImages = [ 20480 ];
        qemu.options = [
          "-blockdev driver=raw,node-name=stick,file.driver=file,file.filename=../stick.img"
          "-device qemu-xhci,id=xhci"
          "-device usb-storage,bus=xhci.0,drive=stick,id=stick"
        ];
      };
      environment.systemPackages = [ pkgs.acl pkgs.btrfs-progs pkgs.e2fsprogs pkgs.util-linux ];
      # The test makes the drive of the system first.
      systemd.services.anima-folders-broker.wantedBy = lib.mkForce [ ];
      systemd.services.anima-bring-over-recover.wantedBy = lib.mkForce [ ];
      systemd.services.anima-workspace-storage = {
        serviceConfig = { Type = "oneshot"; RemainAfterExit = true; };
        script = "${pkgs.btrfs-progs}/bin/btrfs quota enable /persist";
      };
    };
  };
  testScript = ''
    import json
    import shlex
    import uuid

    MIB = 1 << 20
    GIB = 1 << 30
    PASSWORD = "correct-horse-4711"

    def ask(words, code=None, **fields):
        sent = shlex.quote(json.dumps(fields))
        status, text = server.execute(f"printf %s {sent} | anima-os-bring-over {words}")
        reply = json.loads(text)
        if code is None:
            assert status == 0 and reply["ok"], text
            return reply["data"]
        assert status == 1 and reply["error"]["code"] == code, text

    def folder(name, limit):
        made = json.loads(server.succeed(f"anima-os-folders create --name {name} --limit {limit}"))
        return made["data"]["id"]

    def path_of(folder):
        return json.loads(server.succeed(f"anima-os-folders show {folder}"))["data"]["path"]

    def login(address="attic", password=PASSWORD):
        return {"kind": "server", "address": address, "name": "ann", "password": password}

    def job(name):
        return next(job for job in ask("status")["jobs"] if job["id"] == name)

    def wait(name, state, seconds=180):
        def reached(_):
            now = job(name)
            assert now["state"] == state or now["state"] not in ("done", "failed", "cancelled"), now
            return now["state"] == state
        retry(reached, seconds)
        return job(name)

    def start(source, picks, target):
        items = [{"path": path, "skip": skip} for path, skip in picks.items()]
        return ask("start", requestId=str(uuid.uuid4()), source=source, items=items, folder=target)["job"]

    def approved(source, picks, target):
        name = start(source, picks, target)
        wait(name, "ready")
        ask("approve", job=name)
        return name

    def in_the_middle(name):
        def some(_):
            done = job(name)["done"]
            return done is not None and done["bytes"] > 50 * MIB
        retry(some, 120)
        assert job(name)["state"] == "copying"

    def nothing_left(target):
        # Without the password file and with no part of a copy that a person did not get.
        server.fail(f"grep -rqF -- {PASSWORD} /persist /run /tmp /var/log")
        server.fail(f"journalctl --no-pager | grep -F -- {PASSWORD}")
        server.succeed(f"test -z \"$(find {path_of(target)} -maxdepth 1 -name '.anima-bring-*')\"")
        server.wait_until_fails("losetup --list --noheadings | grep .", timeout=30)
        server.fail("grep -q cifs /proc/self/mountinfo")

    def boot(first=False):
        server.start()
        server.wait_for_unit("multi-user.target")
        if first:
            server.succeed("mkfs.btrfs -f /dev/vdb")
        server.succeed("mkdir -p /persist && mount /dev/vdb /persist")
        server.succeed("systemd-tmpfiles --create --prefix=/persist --prefix=/run")
        server.succeed("systemctl start anima-folders-broker.service anima-bring-over-recover.service")
        server.wait_until_succeeds("lsblk --noheadings --output TRAN | grep usb", timeout=60)

    with open(server.state_dir.parent / "stick.img", "wb") as image:
        image.truncate(2 * GIB)

    for machine in (attic, ancient):
        machine.start()
        machine.wait_for_unit("samba-smbd.service")
        machine.succeed(f"printf '%s\\n%s\\n' {PASSWORD} {PASSWORD} | smbpasswd -s -a ann")
        machine.wait_for_open_port(445)
    attic.succeed(
        "mkdir -p /srv/media/Photos/2019 /srv/media/Photos/Raw /srv/media/Films",
        "echo rome > /srv/media/Photos/2019/rome.jpg",
        "echo raw > /srv/media/Photos/Raw/big.raw",
        "ln -s /etc /srv/media/Photos/out",
        "for n in $(seq 20); do head -c 40M /dev/urandom > /srv/media/Films/$n; done",
        "chown -R ann:users /srv/media",
    )
    films = attic.succeed("cd /srv/media/Films && sha256sum * | sort")

    boot(first=True)
    stick = server.succeed("lsblk --noheadings --paths --output NAME,TRAN | awk '$2 == \"usb\" {print $1}'").strip()
    server.succeed(f"mkfs.ext4 -q -L Blue {stick} && mkdir -p /mnt && mount {stick} /mnt")
    server.succeed(
        "mkdir -p /mnt/Music/Rock /mnt/Music/Secret",
        "echo hello > /mnt/letter.txt",
        "echo song > /mnt/Music/Rock/song && echo private > /mnt/Music/Secret/diary",
        "chmod 6755 /mnt/Music/Rock/song && ln -s /etc/shadow /mnt/Music/Rock/shadow",
        "mknod /mnt/Music/Rock/disk b 8 0",
        "umount /mnt && udevadm settle",
    )
    before = server.succeed(f"sha256sum < {stick}")
    family = folder("Family", 4 * GIB)
    path = path_of(family)

    with subtest("only the USB drive is offered"):
        drives = ask("sources")["drives"]
        assert [drive["name"] for drive in drives if drive["usable"]] == ["Blue"], drives
        system = server.succeed("blkid -s UUID -o value /dev/vdb").strip()
        assert system not in [drive["id"] for drive in drives]
        ask("browse", "not_found", source={"kind": "drive", "id": system}, path="")
        blue = {"kind": "drive", "id": next(drive["id"] for drive in drives if drive["usable"])}
        assert "Music" in [entry["name"] for entry in ask("browse", source=blue, path="")["entries"]]

    with subtest("a drive with a part left out"):
        name = start(blue, {"Music": ["Music/Secret"]}, family)
        check = wait(name, "ready")["check"]
        assert check["files"] == 1 and check["fits"], check
        assert sorted(left["code"] for left in check["left"]) == ["link", "special"], check
        server.succeed(f"test -z \"$(ls -A {path})\"")
        ask("approve", job=name)
        wait(name, "done")
        server.succeed(f"grep song {path}/Music/Rock/song && test $(ls {path}/Music) = Rock")
        server.succeed(f"test $(stat -c %a:%u:%g {path}/Music/Rock/song) = 660:60600:60600")
        server.succeed(f"test $(stat -c %a:%u:%g {path}/Music/Rock) = 2770:60600:60600")
        assert server.succeed(f"getfacl -cp {path}/Music") == server.succeed(f"getfacl -cp {path}")
        nothing_left(family)
        assert server.succeed(f"sha256sum < {stick}") == before, "the drive was changed"

    with subtest("everything of a drive, with its loose files"):
        whole = folder("Whole", GIB)
        name = start(blue, {"": ["Music/Secret"]}, whole)
        now = wait(name, "ready")
        assert now["items"] == [""] and now["skipped"] == ["Music/Secret"], now
        assert {"path": "lost+found", "code": "system"} in now["check"]["left"], now
        ask("approve", job=name)
        wait(name, "done")
        assert server.succeed(f"ls -A {path_of(whole)}").split() == ["Music", "letter.txt"]
        server.succeed(f"test $(stat -c %a:%u:%g {path_of(whole)}/letter.txt) = 660:60600:60600")
        nothing_left(whole)

    with subtest("a name is never replaced"):
        name = start(blue, {"Music": []}, family)
        assert wait(name, "failed")["error"]["code"] == "name_taken"

    with subtest("who may not be asked, and who does not answer"):
        ask("probe", "not_private", address="8.8.8.8")
        assert ask("probe", address="attic")["services"] == ["smb"]
        ask("probe", "old_protocol", address="ancient")
        ask("browse", "old_protocol", source=login("ancient"), path="")
        ask("browse", "sign_in_refused", source=login(password="wrong-horse"), path="")
        ask("browse", "sign_in_refused", source=login(password="wrong-horse"), path="media")
        assert [entry["name"] for entry in ask("browse", source=login(), path="")["entries"]] == ["media"]
        listed = [entry["name"] for entry in ask("browse", source=login(), path="media")["entries"]]
        assert {"Films", "Photos"} <= set(listed), listed

    with subtest("an old server with a part left out"):
        name = approved(login(), {"media/Photos": ["media/Photos/Raw"]}, family)
        server.succeed(f"test $(stat -c %a /persist/anima-bring-over/{name}.secret) = 600")
        wait(name, "done")
        server.succeed(f"grep rome {path}/Photos/2019/rome.jpg")
        server.fail(f"test -e {path}/Photos/Raw")
        server.fail(f"test -e {path}/Photos/out -o -L {path}/Photos/out")
        nothing_left(family)

    with subtest("the network is cut for a short time"):
        name = approved(login(), {"media/Films": []}, family)
        in_the_middle(name)
        attic.block()
        server.sleep(45)
        attic.unblock()
        wait(name, "done", 600)
        assert server.succeed(f"cd {path}/Films && sha256sum * | sort") == films
        nothing_left(family)
        server.succeed(f"rm -r {path}/Films")

    with subtest("the power goes away in the middle"):
        name = approved(login(), {"media/Films": []}, family)
        in_the_middle(name)
        server.crash()
        boot()
        wait(name, "done", 600)
        assert server.succeed(f"cd {path}/Films && sha256sum * | sort") == films
        nothing_left(family)
        server.succeed(f"rm -r {path}/Films")

    with subtest("a file that changes is read again, and never half"):
        name = approved(login(), {"media/Films": []}, family)
        in_the_middle(name)
        attic.succeed("printf X | dd of=/srv/media/Films/9 bs=1 seek=1000 conv=notrunc")
        wait(name, "done", 600)
        ours = server.succeed(f"cd {path}/Films && sha256sum * | sort")
        # The file was copied whole before the change or whole after it.
        assert ours in (films, attic.succeed("cd /srv/media/Films && sha256sum * | sort"))
        server.succeed(f"rm -r {path}/Films")

    with subtest("pause, go on and cancel"):
        name = approved(login(), {"media/Films": []}, family)
        in_the_middle(name)
        ask("pause", job=name)
        wait(name, "paused")
        server.succeed(f"test -d {path}/.anima-bring-{name}")
        ask("resume", job=name)
        in_the_middle(name)
        ask("cancel", job=name)
        wait(name, "cancelled")
        server.fail(f"test -e {path}/Films")
        nothing_left(family)

    with subtest("a full folder"):
        small = folder("Small", 300 * MIB)
        name = start(login(), {"media/Films": []}, small)
        assert wait(name, "ready")["check"]["fits"] is False
        ask("approve", "no_space", job=name)
        ask("cancel", job=name)
        wait(name, "cancelled")
        # It fits at the check, and something else fills the folder during the copy.
        filled = folder("Filled", GIB)
        name = approved(login(), {"media/Films": []}, filled)
        in_the_middle(name)
        server.execute(f"head -c 600M /dev/urandom > {path_of(filled)}/other; sync")
        assert wait(name, "failed", 600)["error"]["code"] == "no_space"
        server.succeed(f"test $(ls -A {path_of(filled)}) = other")
        nothing_left(filled)

    with subtest("the units listen nowhere and the old server is as it was"):
        server.fail("ss -Hltnup | grep bring-over")
        attic.succeed("test $(ls /srv/media/Films | wc -l) = 20 && grep raw /srv/media/Photos/Raw/big.raw")
  '';
}
