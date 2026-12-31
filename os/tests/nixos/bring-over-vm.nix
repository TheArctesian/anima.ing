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
  # A part that fails can wait for some minutes, and the next ones still run.
  globalTimeout = 2 * 60 * 60;
  nodes = {
    attic = old "SMB3";
    ancient = old "SMB2_10";
    server = { lib, ... }: {
      _module.args.workspaceRoot = workspaceRoot;
      imports = [ ../../modules/folders.nix ../../modules/bring-over.nix ];
      virtualisation = {
        memorySize = 2048;
        # The folders of all parts promise their whole limit. The file of the drive takes only what
        # is written.
        emptyDiskImages = [ 102400 512 ];
        qemu.options = [
          "-blockdev driver=raw,node-name=stick,file.driver=file,file.filename=../stick.img"
          "-device qemu-xhci,id=xhci"
          "-device usb-storage,bus=xhci.0,drive=stick,id=stick"
        ];
      };
      environment.systemPackages = [
        pkgs.acl pkgs.btrfs-progs pkgs.dosfstools pkgs.e2fsprogs pkgs.exfatprogs pkgs.iproute2
        pkgs.lvm2 pkgs.ntfs3g pkgs.procps pkgs.util-linux pkgs.xfsprogs
      ];
      # The test makes the drive of the system first.
      systemd.services.anima-folders-broker.wantedBy = lib.mkForce [ ];
      # The daily run at night would start the broker while a part keeps it stopped.
      services.anima-folders.dailyRestorePoints = false;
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
    import traceback
    import uuid

    MIB = 1 << 20
    GIB = 1 << 30
    PASSWORD = "correct-horse-4711"
    # A job in one of these waits for a person or is over.
    RESTS = ("ready", "paused", "interrupted", "done", "failed", "cancelled")
    failed: list[str] = []

    def ask(words, code=None, **fields):
        sent = shlex.quote(json.dumps(fields))
        status, text = server.execute(f"printf %s {sent} | anima-os-bring-over {words}")
        assert text.startswith("{"), f"{words}: exit {status}, answer {text!r}"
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
        answer = ask("status")
        found = [job for job in answer["jobs"] if job["id"] == name]
        assert len(found) == 1 and answer["unreadable"] == 0, answer
        return found[0]

    def wait(name, state, seconds=180):
        # A job that goes on never shows that it rests, also not in the moment before its unit works.
        def reached(last):
            now = job(name)
            moves = now["state"] not in RESTS or now["cancelling"]
            assert now["state"] == state or moves and not last, f"not {state}: {now}"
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
        # Without the password file and with no part of a copy that a person did not get. The last
        # part looks at the whole journal.
        server.fail(f"grep -rqF -- {PASSWORD} /persist /run /tmp")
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

    def look():
        # What a reader of the log needs after a failure.
        for machine, command in [
            (server, "printf '{}' | anima-os-bring-over status"),
            (server, "journalctl --no-pager --lines 60 --unit 'anima-bring-over*' --unit anima-folders-broker"),
            (server, "journalctl --no-pager --lines 40 _TRANSPORT=kernel"),
            (server, "lsblk --output NAME,TYPE,FSTYPE,LABEL,UUID,MOUNTPOINTS; losetup --list; ss -tn"),
            (server, "ls -lA /persist/anima-bring-over /persist/folders/*/data; df -h /persist"),
            (attic, "journalctl --no-pager --lines 20 --unit samba-smbd; ls -lA /srv/media"),
        ]:
            print(f"after the failure: {command}\n{machine.execute(f'({command}) 2>&1 || true', timeout=60)[1]}")

    def clean():
        # The next part must not meet anything of this one. This does not ask the program under test.
        attic.unblock()
        attic.succeed(
            "systemctl stop writer.service 2>/dev/null || true",
            "if test -d /srv/Log; then rm -rf /srv/media/Log && mv /srv/Log /srv/media/Log; fi",
        )
        server.succeed(
            "systemctl stop 'anima-bring-over@*.service' second-look.service 2>/dev/null || true",
            "systemctl reset-failed",
            "rm -rf /persist/anima-bring-over/* /run/anima-bring-over/* /persist/anima-jobs/bring-over /run/anima-jobs/bring-over",
            "rm -rf /persist/folders/*/data/.anima-bring-*",
            "if mountpoint -q /mnt; then umount /mnt; fi",
            "if test -e /dev/mapper/worn; then dmsetup remove --retry worn; fi",
            "losetup --detach-all; rm -f /persist/pulled; udevadm settle",
            "systemctl start anima-folders-broker.service",
            timeout=120,
        )

    def restore():
        try:
            look()
            clean()
        except Exception as error:
            print(f"the server starts again, because it could not be cleaned: {error}")
            server.crash()
            boot()
            clean()

    def part(name):
        # Run a part of the test now. When it fails, the others still run, and the end names it.
        def run(steps):
            try:
                with subtest(name):
                    steps()
            except Exception as error:
                lines = driver.tests.splitlines()
                numbers = [frame.lineno for frame in traceback.extract_tb(error.__traceback__) if frame.filename == "<string>"]
                places = [f"{number}: {lines[number - 1].strip()}" for number in numbers if number]
                failed.append("\n    ".join([name, *places[1:], f"{type(error).__name__}: {error}"]))
                print("failed so far:\n" + "\n".join(failed))
                restore()
            return steps
        return run

    with open(server.state_dir.parent / "stick.img", "wb") as image:
        image.truncate(512 * MIB)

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
    blue = {"kind": "drive", "id": server.succeed(f"blkid -s UUID -o value {stick}").strip()}
    before = server.succeed(f"sha256sum < {stick}")

    def fresh(name, limit=2 * GIB):
        # Each part has a folder of its own.
        made = folder(name, limit)
        return made, path_of(made)

    @part("only the USB drive is offered")
    def offered():
        drives = ask("sources")["drives"]
        assert [drive["name"] for drive in drives if drive["usable"]] == ["Blue"], drives
        assert blue["id"] in [drive["id"] for drive in drives], drives
        system = server.succeed("blkid -s UUID -o value /dev/vdb").strip()
        assert system not in [drive["id"] for drive in drives]
        ask("browse", "not_found", source={"kind": "drive", "id": system}, path="")
        assert "Music" in [entry["name"] for entry in ask("browse", source=blue, path="")["entries"]]

    @part("a drive with a part left out")
    def left_out():
        family, path = fresh("Family")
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
        # Root may enter the top of a folder, and nothing below has that entry.
        top = server.succeed(f"getfacl -cp {path}").splitlines()
        assert "user:root:--x" in top, top
        inside = [line for line in top if line not in ("user:root:--x", "mask::rwx")]
        assert server.succeed(f"getfacl -cp {path}/Music").splitlines() == inside, inside
        nothing_left(family)
        assert server.succeed(f"sha256sum < {stick}") == before, "the drive was changed"

    @part("everything of a drive, with its loose files")
    def whole_drive():
        whole, path = fresh("Whole")
        name = start(blue, {"": ["Music/Secret"]}, whole)
        now = wait(name, "ready")
        assert now["items"] == [""] and now["skipped"] == ["Music/Secret"], now
        assert {"path": "lost+found", "code": "system"} in now["check"]["left"], now
        ask("approve", job=name)
        wait(name, "done")
        assert set(server.succeed(f"ls -A {path}").split()) == {"Music", "letter.txt"}
        server.succeed(f"test $(stat -c %a:%u:%g {path}/letter.txt) = 660:60600:60600")
        nothing_left(whole)
        assert server.succeed(f"sha256sum < {stick}") == before, "the drive was changed"

    @part("a name is never replaced")
    def name_taken():
        taken, path = fresh("Taken")
        server.succeed(f"mkdir {path}/Music && echo mine > {path}/Music/mine")
        name = start(blue, {"Music": []}, taken)
        assert wait(name, "failed")["error"]["code"] == "name_taken"
        server.succeed(f"test $(ls {path}/Music) = mine")
        nothing_left(taken)

    @part("who may not be asked, and who does not answer")
    def refused():
        ask("probe", "not_private", address="8.8.8.8")
        assert ask("probe", address="attic")["services"] == ["smb"]
        ask("probe", "old_protocol", address="ancient")
        ask("browse", "old_protocol", source=login("ancient"), path="")
        ask("browse", "sign_in_refused", source=login(password="wrong-horse"), path="")
        ask("browse", "sign_in_refused", source=login(password="wrong-horse"), path="media")
        assert [entry["name"] for entry in ask("browse", source=login(), path="")["entries"]] == ["media"]
        listed = [entry["name"] for entry in ask("browse", source=login(), path="media")["entries"]]
        assert {"Films", "Photos"} <= set(listed), listed

    @part("an old server with a part left out")
    def old_server():
        photos, path = fresh("Photos")
        name = start(login(), {"media/Photos": ["media/Photos/Raw"]}, photos)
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
        nothing_left(photos)

    @part("the network is cut for a short time")
    def cut_network():
        cut, path = fresh("Cut")
        name = approved(login(), {"media/Films": []}, cut)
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
        nothing_left(cut)

    @part("the power goes away in the middle")
    def power_loss():
        power, path = fresh("Power")
        name = approved(login(), {"media/Films": []}, power)
        in_the_middle(name)
        server.crash()
        boot()
        wait(name, "done", 600)
        assert sums(server, f"{path}/Films") == films
        nothing_left(power)

    @part("a file that never rests is left behind, and the person decides")
    def never_rests():
        log, path = fresh("Log")
        name = start(login(), {"media/Log": []}, log)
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
        nothing_left(log)

    @part("a folder that is empty after the check is not done")
    def empty_now():
        empty, path = fresh("Empty")
        name = start(login(), {"media/Log": []}, empty)
        wait(name, "ready")
        attic.succeed("mv /srv/media/Log /srv/Log && mkdir /srv/media/Log && chown ann:users /srv/media/Log")
        ask("approve", job=name)
        now = wait(name, "ready")
        assert now["check"]["files"] == 0 and now["changed"]["files"] == 2, now
        server.fail(f"test -e {path}/Log")
        ask("cancel", job=name)
        wait(name, "cancelled")
        nothing_left(empty)

    def source(label):
        drives = ask("sources")["drives"]
        found = [drive for drive in drives if drive["name"] == label]
        assert len(found) == 1 and found[0]["usable"], drives
        return {"kind": "drive", "id": found[0]["id"]}

    def sector_of(path, block):
        # The place on the drive of one block of 4096 bytes of a file.
        shown = server.succeed(f"filefrag -v {path}")
        for line in shown.splitlines():
            extent = re.match(r"\s*\d+:\s*(\d+)\.\.\s*(\d+):\s*(\d+)\.\.", line)
            if extent and int(extent[1]) <= block <= int(extent[2]):
                return (int(extent[3]) + block - int(extent[1])) * 8
        raise AssertionError(f"no block {block} in {shown}")

    def bad_block(kind, make):
        label = f"Worn-{kind}"
        worn, path = fresh(label)
        server.succeed(f"wipefs -qa /dev/vdc && {make} -L {label} /dev/vdc && mount /dev/vdc /mnt && mkdir /mnt/Old")
        server.succeed("for n in a bad c; do head -c 3M /dev/urandom > /mnt/Old/$n; done; sync")
        good = sums(server, "/mnt/Old")
        first = sector_of("/mnt/Old/bad", 384)
        server.succeed("umount /mnt")
        after = first + 8
        size = int(server.succeed("blockdev --getsz /dev/vdc").strip())
        table = f"0 {first} linear /dev/vdc 0\\n{first} 8 error\\n{after} {size - after} linear /dev/vdc {after}\\n"
        server.succeed(f"printf '{table}' | dmsetup create worn && udevadm settle")
        server.fail("dd if=/dev/mapper/worn of=/dev/null bs=4096 iflag=direct")
        name = start(source(label), {"Old": []}, worn)
        assert wait(name, "ready")["check"]["files"] == 3
        ask("approve", job=name)
        now = wait(name, "ready", 300)
        assert now["check"]["left"] == [{"path": "Old/bad", "code": "unreadable"}], now
        assert now["changed"]["files"] == 3 and now["check"]["files"] == 2, now
        server.fail(f"test -e {path}/Old")
        ask("approve", job=name)
        wait(name, "done")
        assert sums(server, f"{path}/Old") == [line for line in good if not line.endswith(" bad")]
        nothing_left(worn)
        server.succeed("dmsetup remove --retry worn && udevadm settle")

    @part("a drive with ext4 and a bad block")
    def bad_ext4():
        bad_block("ext4", "mkfs.ext4 -q -F -b 4096")

    @part("a drive with XFS and a bad block")
    def bad_xfs():
        bad_block("xfs", "mkfs.xfs -q -f -b size=4096")

    def pull_out(kind, make, reader, options=""):
        # What the drive holds at this moment is what a person would connect.
        label = f"OUT-{kind}".upper()
        pulled, path = fresh(label)
        # A mark of the last file system beside the new one would hide both.
        server.succeed(f"wipefs -qa /dev/vdc && {make} {label} /dev/vdc && mount -t {reader} {options} /dev/vdc /mnt")
        server.succeed(f"mkdir /mnt/{kind} && echo first > /mnt/{kind}/first && sync")
        server.succeed(f"echo newest | dd of=/mnt/{kind}/newest conv=fsync")
        server.succeed("dd if=/dev/vdc of=/persist/pulled bs=1M iflag=direct && umount /mnt")
        server.succeed("dd if=/persist/pulled of=/dev/vdc bs=1M oflag=direct && rm /persist/pulled")
        server.succeed("udevadm trigger --settle /dev/vdc")
        return label, pulled, path

    def ejected_first(kind, make):
        label, pulled, path = pull_out(kind, make, kind)
        image = server.succeed("sha256sum < /dev/vdc")
        name = start(source(label), {kind: []}, pulled)
        now = wait(name, "failed")
        assert now["error"]["code"] == "not_closed_well", now
        ask("browse", "not_closed_well", source=source(label), path="")
        server.fail(f"test -e {path}/{kind}")
        nothing_left(pulled)
        assert server.succeed("sha256sum < /dev/vdc") == image, "the drive was changed"
        # The computer that the drive came from brings its log in.
        server.succeed(f"mount -t {kind} /dev/vdc /mnt && umount /mnt && udevadm trigger --settle /dev/vdc")
        name = start(source(label), {kind: []}, pulled)
        now = wait(name, "ready")
        assert now["check"]["warnings"] == [] and now["check"]["files"] == 2, now
        ask("approve", job=name)
        wait(name, "done")
        server.succeed(f"grep first {path}/{kind}/first && grep newest {path}/{kind}/newest")
        nothing_left(pulled)

    def warned(kind, reader, unrepaired, drive):
        label, pulled, path = drive
        image = server.succeed("sha256sum < /dev/vdc")
        name = start(source(label), {kind: []}, pulled)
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
        nothing_left(pulled)
        assert server.succeed("sha256sum < /dev/vdc") == image, "the drive was changed"

    def on_drive(at, count):
        shown = server.succeed(f"od -An -v -tu1 -j{at} -N{count} /dev/vdc")
        return bytes(int(byte) for byte in shown.split())

    def mark(at, bit):
        # Linux takes the mark of these formats away with each sync, so the drive gets it here.
        byte = on_drive(at, 1)[0] | bit
        server.succeed(f"printf '\\{byte:03o}' | dd of=/dev/vdc bs=1 seek={at} conv=notrunc,fsync")
        assert on_drive(at, 1)[0] == byte

    def ntfs_state():
        # The place of the state in the file $Volume, which is the fourth of 1024 bytes each.
        first = on_drive(0, 512)
        at = int.from_bytes(first[48:56], "little") * first[13] * 512 + 3 * 1024
        file = on_drive(at, 1024)
        assert file[:4] == b"FILE" and first[64] == 0xF6, file[:64]
        here = int.from_bytes(file[20:22], "little")
        while file[here] != 0x70:
            assert file[here] < 0x70, file
            here += int.from_bytes(file[here + 4:here + 8], "little")
        return at + here + int.from_bytes(file[here + 20:here + 22], "little") + 10

    @part("a drive with ext4 that was pulled out")
    def pulled_ext4():
        ejected_first("ext4", "mkfs.ext4 -q -F -L")

    @part("a drive with XFS that was pulled out")
    def pulled_xfs():
        ejected_first("xfs", "mkfs.xfs -q -f -L")

    @part("a drive with Btrfs that was pulled out")
    def pulled_btrfs():
        # The newest file is then only in the log.
        drive = pull_out("btrfs", "mkfs.btrfs -q -f -L", "btrfs", "-o commit=300")
        warned("btrfs", "btrfs", "ro,rescue=nologreplay", drive)

    @part("a drive with NTFS that was pulled out")
    def pulled_ntfs():
        drive = pull_out("ntfs", "mkfs.ntfs -q -F -f -L", "ntfs3")
        mark(ntfs_state(), 1)
        warned("ntfs", "ntfs3", "ro", drive)

    @part("a drive with exFAT that was pulled out")
    def pulled_exfat():
        drive = pull_out("exfat", "mkfs.exfat -L", "exfat")
        mark(106, 2)
        warned("exfat", "exfat", "ro", drive)

    @part("a drive with FAT that was pulled out")
    def pulled_fat():
        # Linux keeps the mark of this one as long as the drive is in use.
        warned("vfat", "vfat", "ro", pull_out("vfat", "mkfs.vfat -I --mbr=n -n", "vfat"))

    @part("drives that were closed well give no warning")
    def closed_well():
        kinds = {
            "ntfs": ("mkfs.ntfs -q -F -f -L", "ntfs3"),
            "exfat": ("mkfs.exfat -L", "exfat"),
            "vfat": ("mkfs.vfat -I --mbr=n -n", "vfat"),
        }
        target, _ = fresh("Closed")
        for kind, (make, reader) in kinds.items():
            label = f"IN-{kind}".upper()
            server.succeed(f"wipefs -qa /dev/vdc && {make} {label} /dev/vdc && mount -t {reader} /dev/vdc /mnt")
            server.succeed(f"mkdir /mnt/{kind} && echo first > /mnt/{kind}/first && umount /mnt")
            server.succeed("udevadm trigger --settle /dev/vdc")
            name = start(source(label), {kind: []}, target)
            now = wait(name, "ready")
            assert now["check"]["warnings"] == [] and now["check"]["files"] == 1, now
            ask("cancel", job=name)
            wait(name, "cancelled")
        nothing_left(target)

    @part("pause, go on and cancel")
    def pause_and_cancel():
        paused, path = fresh("Paused")
        name = approved(login(), {"media/Films": []}, paused)
        in_the_middle(name)
        ask("pause", job=name)
        wait(name, "paused")
        server.succeed(f"test -d {path}/.anima-bring-{name}")
        ask("resume", job=name)
        in_the_middle(name)
        ask("cancel", job=name)
        wait(name, "cancelled")
        server.fail(f"test -e {path}/Films")
        nothing_left(paused)

    @part("a folder that is too small from the start")
    def too_small():
        small, path = fresh("Small", GIB)
        server.succeed(f"head -c 600M /dev/urandom > {path}/other && sync")
        name = start(login(), {"media/Films": []}, small)
        assert wait(name, "ready")["check"]["fits"] is False
        ask("approve", "no_space", job=name)
        ask("cancel", job=name)
        wait(name, "cancelled")
        nothing_left(small)

    @part("a folder that gets full during the copy")
    def filled_up():
        filled, path = fresh("Filled", GIB)
        name = approved(login(), {"media/Films": []}, filled)
        in_the_middle(name)
        server.execute(f"head -c 600M /dev/urandom > {path}/other; sync")
        now = wait(name, "interrupted", 600)
        assert now["error"]["code"] == "no_space" and now["check"]["fits"] is False, now
        server.succeed(f"test -d {path}/.anima-bring-{name}")
        # What the program removed at its stop can come free later, and somebody else takes it.
        server.execute(f"head -c 200M /dev/urandom >> {path}/other; sync")
        ask("resume", "no_space", job=name)
        # The person raises the limit, and the copy goes on.
        server.succeed(f"anima-os-folders set-limit {filled} {4 * GIB}")
        ask("resume", job=name)
        wait(name, "done", 600)
        assert sums(server, f"{path}/Films") == films
        nothing_left(filled)

    @part("the journal holds no password and names no file")
    def journal():
        server.succeed("journalctl --sync")
        server.fail(f"grep -rqF -- {PASSWORD} /var/log")
        server.fail(f"journalctl --no-pager | grep -F -- {PASSWORD}")
        server.fail("journalctl --no-pager | grep -wF ann")
        unit = "systemctl show --property=StandardError --value anima-bring-over-recover.service"
        assert server.succeed(unit).strip() == "journal"
        # The unit of a job has its own lines there, so the search looks at the right place.
        server.succeed("journalctl --no-pager --unit='anima-bring-over@*' | grep 'Copy of folders'")
        server.fail("journalctl --no-pager --unit='anima-bring-over*' | grep -E 'media|Films|Photos|Music|Blue|attic'")
        # The kernel names the share in its own log, so the search for the user name above is at the
        # right place.
        server.succeed("journalctl --no-pager _TRANSPORT=kernel | grep -F /media")

    @part("the old server is as it was")
    def unchanged():
        attic.succeed("test $(ls /srv/media/Films | wc -l) = 20 && grep raw /srv/media/Photos/Raw/big.raw")
        assert sums(attic, "/srv/media/Films") == films

    if failed:
        raise AssertionError(f"{len(failed)} parts failed:\n" + "\n".join(failed))
  '';
}
