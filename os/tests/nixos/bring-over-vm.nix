# Folders from a USB drive and from an old server on the network: a part that is left out, a wrong
# password, a server that is too old, a cut network, a power loss, a file that changes, a source that
# is not what it was, a drive with a bad block, drives that were pulled out, a full folder, a link that
# points out, a cancel, and a password that is in no file after the end.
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
    environment.systemPackages = [ pkgs.samba pkgs.iproute2 ];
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
        emptyDiskImages = [ 20480 512 ];
        qemu.options = [
          "-blockdev driver=raw,node-name=stick,file.driver=file,file.filename=../stick.img"
          "-device qemu-xhci,id=xhci"
          "-device usb-storage,bus=xhci.0,drive=stick,id=stick"
        ];
      };
      environment.systemPackages = [
        pkgs.acl pkgs.btrfs-progs pkgs.e2fsprogs pkgs.iproute2 pkgs.lvm2 pkgs.ntfs3g pkgs.procps
        pkgs.util-linux pkgs.xfsprogs
      ];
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
    import re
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

    def sums(machine, folder):
        # The order of the names depends on the language of the machine.
        return sorted(machine.succeed(f"cd {folder} && sha256sum *").splitlines())

    # A mount without a place is in no list, but its connection is.
    CONNECTED = "ss -Htn state established '( dport = :445 )' | grep ."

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
        server.fail("journalctl --no-pager | grep -wF ann")
        assert ".anima-bring-" not in server.succeed(f"ls -A {path_of(target)}")
        server.wait_until_fails("losetup --list --noheadings | grep .", timeout=30)
        server.wait_until_fails(CONNECTED, timeout=60)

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
        "mkdir /srv/media/Log && head -c 200M /dev/urandom > /srv/media/Log/live && echo rest > /srv/media/Log/rest",
        "chown -R ann:users /srv/media",
    )
    films = sums(attic, "/srv/media/Films")
    # 25 MB in a second, so that the 800 MB of the films take half a minute on each computer.
    attic.succeed("tc qdisc add dev eth1 root tbf rate 200mbit burst 256kb latency 200ms")
    attic.succeed("tc qdisc show dev eth1 | grep tbf")

    boot(first=True)
    stick = server.succeed("lsblk --noheadings --paths --output NAME,TRAN | awk '$2 == \"usb\" {print $1}'").strip()
    server.succeed(f"mkfs.ext4 -q -L Blue {stick} && mkdir -p /mnt && mount {stick} /mnt")
    server.succeed(
        "mkdir -p /mnt/Music/Rock /mnt/Music/Secret",
        "echo hello > /mnt/letter.txt",
        "echo song > /mnt/Music/Rock/song && echo private > /mnt/Music/Secret/diary",
        "chmod 6755 /mnt/Music/Rock/song && ln -s /etc/shadow /mnt/Music/Rock/shadow",
        "mknod /mnt/Music/Rock/disk b 8 0",
        "echo ours > /mnt/Music/Rock/.anima-notes",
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
        assert check["files"] == 1 and check["fits"] and check["warnings"] == [], check
        assert sorted(left["code"] for left in check["left"]) == ["bad_path", "link", "special"], check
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
        assert set(server.succeed(f"ls -A {path_of(whole)}").split()) == {"Music", "letter.txt"}
        server.succeed(f"test $(stat -c %a:%u:%g {path_of(whole)}/letter.txt) = 660:60600:60600")
        nothing_left(whole)
        assert server.succeed(f"sha256sum < {stick}") == before, "the drive was changed"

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
        name = start(login(), {"media/Photos": ["media/Photos/Raw"]}, family)
        # The job waits here, so its password is still in the one file that may have it.
        wait(name, "ready")
        secret = f"/persist/anima-bring-over/{name}.secret"
        assert server.succeed(f"stat -c %a:%u {secret}").strip() == "600:0"
        _, found = server.execute(f"grep -rlF -- {PASSWORD} /persist /run 2>/dev/null")
        assert found.split() == [secret], found
        ask("approve", job=name)
        wait(name, "done")
        server.succeed(f"grep rome {path}/Photos/2019/rome.jpg")
        server.fail(f"test -e {path}/Photos/Raw")
        server.fail(f"test -e {path}/Photos/out -o -L {path}/Photos/out")
        nothing_left(family)

    with subtest("the network is cut for a short time"):
        name = approved(login(), {"media/Films": []}, family)
        in_the_middle(name)
        # What `nothing_left` looks for is there now.
        server.succeed(CONNECTED)
        server.succeed(f"systemctl is-active anima-bring-over@{name}.service")
        # The kernel keeps 15 letters of the name of a program.
        server.fail("ss -Hltnup | grep anima-os-bring")
        attic.block()
        server.sleep(45)
        assert job(name)["state"] == "copying", "the cut came after the end"
        attic.unblock()
        wait(name, "done", 600)
        assert sums(server, f"{path}/Films") == films
        nothing_left(family)
        server.succeed(f"rm -r {path}/Films")

    with subtest("the power goes away in the middle"):
        name = approved(login(), {"media/Films": []}, family)
        in_the_middle(name)
        server.crash()
        boot()
        wait(name, "done", 600)
        assert sums(server, f"{path}/Films") == films
        nothing_left(family)
        server.succeed(f"rm -r {path}/Films")

    with subtest("a file that never rests is left behind, and the person decides"):
        name = start(login(), {"media/Log": []}, family)
        assert wait(name, "ready")["check"]["files"] == 2
        # A program of the old server itself writes, so no other client is told.
        attic.succeed(
            "systemd-run --unit=writer --setenv=PATH=$PATH $(command -v bash) -c "
            "'while :; do printf X | dd of=/srv/media/Log/live bs=1 seek=1000 conv=notrunc; sleep 0.05; done'"
        )
        ask("approve", job=name)
        now = wait(name, "ready", 600)
        assert now["check"]["left"] == [{"path": "media/Log/live", "code": "changing"}], now
        assert now["changed"]["files"] == 2 and now["check"]["files"] == 1, now
        server.fail(f"test -e {path}/Log")
        attic.succeed("systemctl stop writer.service")
        # It can be read now, which is again not what the person agreed to.
        ask("approve", job=name)
        assert wait(name, "ready", 600)["check"]["files"] == 2
        ask("approve", job=name)
        wait(name, "done", 600)
        assert sums(server, f"{path}/Log") == sums(attic, "/srv/media/Log")
        nothing_left(family)
        server.succeed(f"rm -r {path}/Log")

    with subtest("a folder that is empty after the check is not done"):
        name = start(login(), {"media/Log": []}, family)
        wait(name, "ready")
        attic.succeed("mv /srv/media/Log /srv/Log && mkdir /srv/media/Log")
        ask("approve", job=name)
        now = wait(name, "ready")
        assert now["check"]["files"] == 0 and now["changed"]["files"] == 2, now
        server.fail(f"test -e {path}/Log")
        ask("cancel", job=name)
        wait(name, "cancelled")
        nothing_left(family)

    def source(label):
        drives = ask("sources")["drives"]
        return {"kind": "drive", "id": next(drive["id"] for drive in drives if drive["name"] == label)}

    def sector_of(path, block):
        # The place on the drive of one block of 4096 bytes of a file.
        for line in server.succeed(f"filefrag -v {path}").splitlines():
            extent = re.match(r"\s*\d+:\s*(\d+)\.\.\s*(\d+):\s*(\d+)\.\.", line)
            if extent and int(extent[1]) <= block <= int(extent[2]):
                return (int(extent[3]) + block - int(extent[1])) * 8
        raise AssertionError(f"{path} has no such block")

    for kind, make in {"ext4": "mkfs.ext4 -q -F -b 4096", "xfs": "mkfs.xfs -q -f -b size=4096"}.items():
        with subtest(f"a drive with {kind} and a bad block"):
            label = f"Worn-{kind}"
            server.succeed(f"{make} -L {label} /dev/vdc && mount /dev/vdc /mnt && mkdir /mnt/Old")
            server.succeed("for n in a bad c; do head -c 3M /dev/urandom > /mnt/Old/$n; done; sync")
            good = sums(server, "/mnt/Old")
            first = sector_of("/mnt/Old/bad", 384)
            server.succeed("umount /mnt")
            after = first + 8
            size = int(server.succeed("blockdev --getsz /dev/vdc").strip())
            table = f"0 {first} linear /dev/vdc 0\\n{first} 8 error\\n{after} {size - after} linear /dev/vdc {after}\\n"
            server.succeed(f"printf '{table}' | dmsetup create worn && udevadm settle")
            server.fail("dd if=/dev/mapper/worn of=/dev/null bs=4096 iflag=direct")
            name = start(source(label), {"Old": []}, family)
            assert wait(name, "ready")["check"]["files"] == 3
            ask("approve", job=name)
            now = wait(name, "ready", 300)
            assert now["check"]["left"] == [{"path": "Old/bad", "code": "unreadable"}], now
            assert now["changed"]["files"] == 3 and now["check"]["files"] == 2, now
            server.fail(f"test -e {path}/Old")
            ask("approve", job=name)
            wait(name, "done")
            assert sums(server, f"{path}/Old") == [line for line in good if not line.endswith(" bad")]
            nothing_left(family)
            server.succeed(f"dmsetup remove --retry worn && udevadm settle && rm -r {path}/Old")

    # How to make it, what reads it, how it is written, and how it opens without a repair.
    formats = {
        "ext4": ("mkfs.ext4 -q -F -L", "ext4", "", "ro,noload"),
        "xfs": ("mkfs.xfs -q -f -L", "xfs", "", "ro,norecovery"),
        # The newest file is then only in the log.
        "btrfs": ("mkfs.btrfs -q -f -L", "btrfs", "-o commit=300", "ro,rescue=nologreplay"),
        "ntfs": ("mkfs.ntfs -q -F -f -L", "ntfs3", "", "ro"),
    }
    for kind, (make, reader, options, unrepaired) in formats.items():
        with subtest(f"a drive with {kind} that was pulled out"):
            label = f"Pulled-{kind}"
            server.succeed(f"{make} {label} /dev/vdc && mount -t {reader} {options} /dev/vdc /mnt")
            server.succeed(f"mkdir /mnt/{kind} && echo first > /mnt/{kind}/first && sync")
            server.succeed(f"echo newest | dd of=/mnt/{kind}/newest conv=fsync")
            # What the drive holds at this moment is what a person would connect.
            server.succeed("dd if=/dev/vdc of=/persist/pulled bs=1M iflag=direct && umount /mnt")
            server.succeed("dd if=/persist/pulled of=/dev/vdc bs=1M oflag=direct && rm /persist/pulled")
            server.succeed("udevadm trigger --settle /dev/vdc")
            image = server.succeed("sha256sum < /dev/vdc")
            name = start(source(label), {kind: []}, family)
            now = wait(name, "ready")
            assert now["check"]["warnings"] == [{"code": "not_closed_well"}], now
            # Another copy or a look has the drive open at the same time. Like the program, it mounts
            # where nobody else sees it, because a drive with a visible mount is not offered.
            loop = server.succeed("losetup --read-only --find --show /dev/vdc").strip()
            server.succeed(
                "systemd-run --unit=second-look --property=PrivateMounts=yes --setenv=PATH=$PATH $(command -v bash) -c "
                f"'mount -t {reader} -o {unrepaired} {loop} /mnt && exec sleep infinity'"
            )
            holder = "/proc/$(systemctl show --property=MainPID --value second-look.service)/mountinfo"
            server.wait_until_succeeds(f"grep -F ' /mnt ' {holder}", timeout=30)
            server.fail("mountpoint -q /mnt")
            names = [entry["name"] for entry in ask("browse", source=source(label), path="")["entries"]]
            assert kind in names, names
            ask("approve", job=name)
            wait(name, "done")
            server.succeed(f"grep -F ' /mnt ' {holder}")
            server.succeed(f"systemctl stop second-look.service && losetup --detach {loop}")
            server.succeed(f"grep first {path}/{kind}/first")
            nothing_left(family)
            assert server.succeed("sha256sum < /dev/vdc") == image, "the drive was changed"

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
        now = wait(name, "interrupted", 600)
        assert now["error"]["code"] == "no_space" and now["check"]["fits"] is False, now
        server.succeed(f"test -d {path_of(filled)}/.anima-bring-{name}")
        ask("resume", "no_space", job=name)
        # The person raises the limit, and the copy goes on.
        server.succeed(f"anima-os-folders set-limit {filled} {4 * GIB}")
        ask("resume", job=name)
        wait(name, "done", 600)
        assert sums(server, f"{path_of(filled)}/Films") == films
        nothing_left(filled)

    with subtest("the journal names no file, and the old server is as it was"):
        unit = "systemctl show --property=StandardError --value anima-bring-over-recover.service"
        assert server.succeed(unit).strip() == "journal"
        # The unit of a job has its own lines there, so the search looks at the right place.
        server.succeed(f"journalctl --no-pager --unit=anima-bring-over@{name}.service | grep 'Copy of folders'")
        server.fail("journalctl --no-pager --unit='anima-bring-over*' | grep -E 'media|Films|Photos|Music|Blue|attic'")
        # The kernel names the share in its own log, so the search for the user name above is at the
        # right place.
        server.succeed("journalctl --no-pager --dmesg | grep -F /media")
        attic.succeed("test $(ls /srv/media/Films | wc -l) = 20 && grep raw /srv/media/Photos/Raw/big.raw")
        assert sums(attic, "/srv/media/Films") == films
  '';
}
