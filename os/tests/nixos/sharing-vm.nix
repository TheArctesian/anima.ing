# Folders on the home network: who can open them, from where, and what ends when access is taken
# away. The laptop is also the router of the home. The stranger is on another network of the same
# server, with private addresses too. An agent, a container and the private link are on the server.
{ pkgs, workspaceRoot }:
let
  # Read one open file again and again, and count the reads that the server answered.
  hold = pkgs.writeText "hold.py" ''
    import os, sys, time
    file = os.open(sys.argv[1], os.O_RDONLY)
    count = 0
    while True:
        assert os.pread(file, 16, 0)
        count += 1
        with open("/tmp/reads", "w") as told:
            told.write(str(count))
        time.sleep(0.1)
  '';
  # Ask the network for a name, as an Apple computer does. The answer comes to this socket.
  look = pkgs.writeText "look.py" ''
    import socket, sys
    own, name, kind = sys.argv[1], sys.argv[2], int(sys.argv[3])
    asker = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    asker.bind((own, 0))
    asker.settimeout(3)
    name = b"".join(bytes([len(part)]) + part.encode() for part in name.split(".")) + b"\0"
    asker.sendto(b"\0\1\0\0\0\1\0\0\0\0\0\0" + name + kind.to_bytes(2) + b"\0\1", ("224.0.0.251", 5353))
    assert int.from_bytes(asker.recv(4096)[6:8]) > 0
  '';
  # Open names as they are. The tools of Samba take ".." out of a name before they send it.
  raw = pkgs.writeText "raw.py" ''
    import sys, uuid
    from smbprotocol.connection import Connection
    from smbprotocol.exceptions import SMBResponseException
    from smbprotocol.open import CreateDisposition, FileAttributes, FilePipePrinterAccessMask, ImpersonationLevel, Open, ShareAccess
    from smbprotocol.session import Session
    from smbprotocol.tree import TreeConnect
    address, name, password, point = sys.argv[1:]
    connection = Connection(uuid.uuid4(), address, 445)
    connection.connect()
    session = Session(connection, name, password)
    session.connect()
    tree = TreeConnect(session, rf"\\{address}\Films")
    tree.connect()
    def opens(path, how=CreateDisposition.FILE_OPEN):
        try:
            Open(tree, path).create(
                ImpersonationLevel.Impersonation, FilePipePrinterAccessMask.FILE_READ_DATA,
                FileAttributes.FILE_ATTRIBUTE_NORMAL, ShareAccess.FILE_SHARE_READ, how, 0)
        except SMBResponseException as error:
            print(path, error)
            return False
        return True
    assert opens("anna") and opens("season\\one")
    wrong = [path for path in (
        "..", r"..\data\anna", rf"..\points\{point}\anna", r"..\..\..\..\etc\hostname", "../../../../etc/hostname",
        r"season\..\..\data\anna", r"season\..\..\..\..\anima-sharing\people.json", r"\..\..\..\..\etc\hostname",
        r".anima-bring-x\file", r".anima-bring-x\deep\er\file", r"season\.anima-inner\file", r".anima-bring-x\deep:note",
        r"passwd", r"etc\hostname", r"inside\one",
    ) if opens(path)]
    wrong += [path for path in (r"..\new", r"season\..\..\new", r".anima-new", "season/.anima-new")
              if opens(path, CreateDisposition.FILE_OPEN_IF)]
    assert not wrong, wrong
  '';
  computer = network: {
    virtualisation.vlans = [ network ];
    networking.firewall.enable = false;
    boot.supportedFilesystems = [ "cifs" ];
    environment.systemPackages = [ pkgs.cifs-utils pkgs.netcat (pkgs.python3.withPackages (python: [ python.smbprotocol ])) pkgs.samba pkgs.tcpdump ];
  };
in pkgs.testers.runNixOSTest {
  name = "anima-os-sharing";
  nodes = {
    laptop = computer 1;
    stranger = computer 2;
    server = { lib, ... }: {
      _module.args.workspaceRoot = workspaceRoot;
      imports = [ ../../modules/folders.nix ../../modules/sharing.nix ];
      virtualisation = { memorySize = 2048; vlans = [ 1 2 ]; emptyDiskImages = [ 20480 ]; };
      # The appliance has it too. It can use the port of Avahi.
      services.resolved.enable = true;
      users.mutableUsers = false;
      users.users.root.hashedPassword = "!";
      users.allowNoPasswordLogin = true;
      environment.systemPackages = [ pkgs.btrfs-progs pkgs.iproute2 pkgs.jq pkgs.netcat pkgs.nftables pkgs.python3 pkgs.samba ];
      # The test makes the drive of the system first.
      systemd.services.anima-folders-broker.wantedBy = lib.mkForce [ ];
      systemd.services.anima-sharing-broker.wantedBy = lib.mkForce [ ];
      systemd.services.anima-workspace-storage = {
        serviceConfig = { Type = "oneshot"; RemainAfterExit = true; };
        script = "${pkgs.btrfs-progs}/bin/btrfs quota enable /persist";
      };
    };
  };
  testScript = { nodes, ... }: ''
    import json
    import shlex
    import uuid

    GIB = 1 << 30
    HOME = "${(pkgs.lib.head nodes.server.networking.interfaces.eth1.ipv4.addresses).address}"
    OTHER = "${(pkgs.lib.head nodes.server.networking.interfaces.eth2.ipv4.addresses).address}"
    ROUTER = "${(pkgs.lib.head nodes.laptop.networking.interfaces.eth1.ipv4.addresses).address}"
    STRANGER = "${(pkgs.lib.head nodes.stranger.networking.interfaces.eth1.ipv4.addresses).address}"
    ANNA = ("Anna", "correct-horse-4711")
    BEN = ("Ben", "green-tea-and-rain")
    EVE = ("Eve", "seven-grey-stones")
    ZOE = ("Zoë O'Neil", "battery-staple-0815")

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
        """End what a failed part can leave, and make the people, the folders and the network of the start."""
        print(server.execute("journalctl --no-pager -n 80 -u 'anima-shar*' -u anima-samba -u anima-folders-broker")[1])
        print(server.execute("nft list table inet anima_shares; ss -Hltnp; cat /run/anima-sharing/samba/smb.conf")[1])
        laptop.execute("systemctl stop hold tap; umount -fl /mnt")
        laptop.execute(f"ip link set eth1 address {ORIGINAL}")
        server.start()
        server.wait_for_unit("multi-user.target")
        if server.execute("mountpoint -q /persist")[0] != 0:
            boot()
        server.execute("systemctl stop other; ip link set eth1 up")
        server.execute("systemctl kill --signal=CONT anima-sharing-broker.service anima-folders-broker.service")
        server.succeed(f"ip route replace default via {ROUTER} dev eth1 metric 10")
        server.succeed("systemctl start firewall.service")
        server.succeed("systemctl restart anima-folders-broker.service anima-sharing-broker.service")
        settle()

    def settle():
        server.execute(f"anima-os-folders undelete {films}")
        server.execute(f"anima-os-folders rename {films} Films")
        ask("set-network", network=home)
        known = {person["name"]: person["id"] for person in ask("list")["people"]}
        for who, wanted in ((ANNA, {films: "write", photos: "read"}), (ZOE, {films: "read", photos: "write"})):
            if who[0] in known:
                ask("set-password", id=known[who[0]], password=who[1])
                ask("set-folders", id=known[who[0]], folders=rights(wanted))
            else:
                person(who, wanted)
        state("on")

    def rights(grants):
        return [{"id": folder, "right": right} for folder, right in grants.items()]

    def identity(who):
        return {person["name"]: person["id"] for person in ask("list")["people"]}[who[0]]

    def told(answer, code):
        status, text = answer
        reply = json.loads(text)
        if code is None:
            assert status == 0 and reply["ok"], text
            return reply["data"]
        assert status != 0 and reply["error"]["code"] == code, text

    def ask(action, code=None, **fields):
        sent = shlex.quote(json.dumps({"action": action, **fields}))
        return told(server.execute(f"printf %s {sent} | anima-os-sharing request"), code)

    def folders(words, code=None):
        return told(server.execute(f"anima-os-folders {words}"), code)

    def person(who, grants, code=None):
        return ask("add-person", code, name=who[0], password=who[1], folders=rights(grants), requestId=str(uuid.uuid4()))

    def smb(share, who, command, address=HOME, more=""):
        login = "-N" if who is None else "-U " + shlex.quote(f"{who[0]}%{who[1]}")
        # It ends with 0 also when a command in the share is refused, so the words count.
        return (f"out=$(timeout 20 smbclient {shlex.quote(f'//{address}/{share}')} {login} {more}"
                f" -c {shlex.quote(command)} 2>&1); code=$?; echo \"$out\"; test $code = 0 && ! echo \"$out\" | grep -q NT_STATUS_")

    def closed(machine, address, port=445):
        machine.fail(f"nc -z -w 3 {address} {port}")

    def nothing_listens():
        server.fail("ss -Hltn '( sport = :445 or sport = :139 or sport = :5357 )' | grep .")
        server.fail("ss -Hlunp '( sport = :3702 or sport = :5353 )' | grep -v systemd-resolve | grep .")
        server.fail("systemctl is-active anima-samba.service")
        closed(laptop, HOME)

    def boot(first=False):
        server.start()
        server.wait_for_unit("multi-user.target")
        if first:
            server.succeed("mkfs.btrfs -f /dev/vdb")
        server.succeed("mkdir -p /persist && mount /dev/vdb /persist")
        server.succeed("systemd-tmpfiles --create --prefix=/persist --prefix=/run")
        server.succeed(f"ip route replace default via {ROUTER} dev eth1 metric 10")
        server.succeed("systemctl start anima-folders-broker.service anima-sharing-broker.service")
        # An agent and a container: each has a network of its own, and the server is its router.
        for number, card in enumerate(("anaw0", "docker0"), start=31):
            server.succeed(
                f"ip netns add {card}",
                f"ip link add {card} type veth peer name eth0 netns {card}",
                f"ip addr add 172.{number}.0.1/24 dev {card} && ip link set {card} up",
                f"ip -n {card} addr add 172.{number}.0.2/24 dev eth0 && ip -n {card} link set eth0 up",
                f"ip -n {card} route add default via 172.{number}.0.1",
                f"ip netns exec {card} ping -c 1 -W 5 {HOME}",
            )

    def state(wanted, seconds=60):
        def reached(_):
            return ask("list")["state"] == wanted
        retry(reached, seconds)

    def only_home():
        laptop.succeed(smb("Films", ANNA, "ls"))
        stranger.succeed(f"ping -c 1 {OTHER}")
        for address in (OTHER, HOME):
            closed(stranger, address)
        closed(stranger, OTHER, 5357)
        for card, address in (("anaw0", "172.31.0.1"), ("docker0", "172.32.0.1")):
            for target in (address, HOME):
                server.fail(f"ip netns exec {card} nc -z -w 3 {target} 445")
        # The private link ends in a program of the server.
        for target in ("127.0.0.1", "::1", HOME):
            server.fail(f"nc -z -w 3 {target} 445")

    laptop.start()
    stranger.start()
    laptop.wait_for_unit("multi-user.target")
    ORIGINAL = laptop.succeed("cat /sys/class/net/eth1/address").strip()
    stranger.wait_for_unit("multi-user.target")
    # The network of the stranger is not at the home card. It gets a way there through the server.
    stranger.succeed(f"ip route replace {HOME}/32 via {OTHER} dev eth1")
    boot(first=True)
    films = folders(f"create --name Films --limit {GIB}")["id"]
    photos = folders(f"create --name Photos --limit {GIB}")["id"]
    path = folders(f"show {films}")["path"]

    @part("no port is open before the first share")
    def before():
        nothing_listens()
        assert ask("list")["state"] == "off"
        ask("set-folders", "not_found", id=str(uuid.uuid4()), folders=[])

    # What all parts need: Anna, who may change Films, and the home network that a person chose.
    cards = {card["interface"]: card for card in ask("list")["networks"]}
    home = {"interface": "eth1", "router": cards["eth1"]["router"]}
    assert home["router"] == ORIGINAL, cards
    ask("set-network", "changed", network={**home, "router": "52:54:00:00:00:99"})
    answer = person(ANNA, {films: "write"})
    assert answer["state"] == "no_network", answer
    nothing_listens()
    answer = ask("set-network", network=home)
    print(server.execute("journalctl --no-pager -n 80 -u 'anima-shar*' -u anima-samba")[1])
    assert answer["state"] == "on", answer
    assert person(ZOE, {films: "read", photos: "write"})["state"] == "on"
    laptop.succeed("echo from-anna > /tmp/anna && echo from-zoe > /tmp/zoe")

    @part("only a real network card can be home")
    def candidates():
        assert not {"anaw0", "docker0", "lo"} & cards.keys(), cards

    @part("Samba knows each word of its configuration")
    def words():
        words = server.succeed("testparm -s /run/anima-sharing/samba/smb.conf 2>&1")
        assert "nknown" not in words and "gnoring" not in words, words

    laptop.succeed(smb("Films", ANNA, "put /tmp/anna anna; mkdir season; put /tmp/anna season/one"))
    laptop.succeed(smb("Photos", ZOE, "put /tmp/zoe zoe"))
    laptop.succeed("yes nobody-may-read-this-line | head -c 100000 > /tmp/marked")
    laptop.succeed(smb("Films", ANNA, "put /tmp/marked marked"))
    point = folders(f"restore-point add {films}")["id"]

    SIGNS_IN = "a name and a password open the own folders, and nothing else does"

    @part("a name and a password open the own folders, and nothing else does")
    def signs_in():
        laptop.succeed(smb("Films", ANNA, "put /tmp/anna anna; put /tmp/anna season/one; get anna /tmp/back"))
        laptop.succeed("grep from-anna /tmp/back")
        laptop.succeed(smb("films", ("ANNA", ANNA[1]), "ls anna"))
        laptop.succeed(smb("Films", ZOE, "get anna /tmp/back"))
        for command in ("put /tmp/zoe zoe", "del anna", "rename anna other", "mkdir more"):
            laptop.fail(smb("Films", ZOE, command))
        laptop.succeed(smb("Photos", ZOE, "put /tmp/zoe zoe"))
        laptop.fail(smb("Photos", ANNA, "ls"))
        server.succeed(f"grep from-anna {path}/anna && test ! -e {path}/zoe")
        for who in ((ANNA[0], "wrong-password-1"), (ANNA[0], ""), ("Anna", ZOE[1]), None, ("guest", ""),
                    ("nobody", ""), ("root", ANNA[1]), ("anima-files", ANNA[1]), ("anima-person-02", ANNA[1])):
            laptop.fail(smb("Films", who, "ls"))
            laptop.fail(smb("IPC$", who, "help"))
        listed = laptop.succeed("smbclient -g -L //" + HOME + " -U " + shlex.quote("%".join(ANNA)))
        assert "Disk|Films|" in listed and "Photos" not in listed, listed
        for name in ("homes", "global", "printers", "print$", "anima-person-01", "root"):
            laptop.fail(smb(name, ANNA, "ls"))
        person(("Max", "Max-password-2026"), {films: "read"}, "weak_password")

    @part("a sign-in that failed leaves its name and address, and no password")
    def trace():
        wrong = "a-wrong-one-that-is-not-told"
        laptop.fail(smb("Films", ("Anna", wrong), "ls"))
        server.wait_until_succeeds(f"journalctl -u anima-samba.service | grep -i 'anna.*wrong_password.*{ROUTER}'", timeout=20)
        server.fail(f"journalctl --no-pager | grep -F -- {wrong}")

    @part("nobody changes a password over the network")
    def no_change_of_password():
        new = "a-new-one-from-the-laptop"
        kept = server.succeed("cat /run/anima-sharing/keys/smbpasswd")
        laptop.fail(f"printf '%s\\n' {ANNA[1]} {new} {new} | timeout 30 smbpasswd -s -r {HOME} -U Anna")
        assert kept == server.succeed("cat /run/anima-sharing/keys/smbpasswd")
        laptop.fail(smb("Films", ("Anna", new), "ls"))
        laptop.succeed(smb("Films", ANNA, "ls"))
        # What gets into that file in another way does not stay.
        server.succeed("sed -i s/^anima-person-01:/anima-person-09:/ /run/anima-sharing/keys/smbpasswd")
        server.wait_until_succeeds("grep ^anima-person-01: /run/anima-sharing/keys/smbpasswd", timeout=40)
        laptop.wait_until_succeeds(smb("Films", ANNA, "ls"), timeout=30)

    @part("a fault in a program at the network does not reach the server")
    def sandbox():
        for unit, wanted in (("anima-samba", "anima-samba anima-sharing systemd"), ("anima-sharing-windows", ""), ("anima-sharing-apple", "avahi-daemon avahi.conf")):
            server.wait_for_unit(f"{unit}.service")
            process = server.succeed(f"systemctl show -P MainPID {unit}.service").strip()
            seen = server.succeed(f"nsenter --target {process} --mount ls /run").split()
            assert seen == wanted.split(), (unit, seen)
            server.succeed(f"test -z \"$(nsenter --target {process} --mount ls /persist | grep -v ^folders$)\"")
            server.fail(f"nsenter --target {process} --mount cat /etc/shadow | grep .")
            # Set the user and the group, and listen at a low port.
            allowed = "4c0" if unit == "anima-samba" else "0"
            assert server.succeed(f"grep CapBnd /proc/{process}/status").split()[1].lstrip("0") == allowed.lstrip("0"), unit
        server.fail("ps -o user= -C avahi-daemon,wsdd | grep root")
        process = server.succeed("systemctl show -P MainPID anima-samba.service").strip()
        assert server.succeed(f"nsenter --target {process} --mount ls /run/systemd /run/anima-sharing").split() == [
            "/run/anima-sharing:", "keys", "samba", "/run/systemd:", "notify"]

    @part("each file belongs to the account of the folders", SIGNS_IN)
    def owner():
        server.succeed(f"test $(stat -c %a:%u:%g {path}/anna) = 660:60600:60600")
        server.succeed(f"test $(stat -c %a:%u:%g {path}/season) = 2770:60600:60600")
        server.succeed(f"test $(stat -c %a:%u:%g {path}/season/one) = 660:60600:60600")
        assert server.succeed("find /persist/folders -uid +60699 -uid -60732") == ""
        accounts = server.succeed("getent shadow | grep ^anima-person-").splitlines()
        assert len(accounts) == 32 and all(line.split(":")[1] == "!" for line in accounts), accounts
        server.succeed("test $(getent passwd | grep ^anima-person- | grep -c /nologin$) = 32")

    @part("only SMB 3, and nothing of a file can be read on the way")
    def protocol():
        for version in ("SMB3_00", "SMB3_11"):
            laptop.succeed(smb("Films", ANNA, "ls", more=f"--option='client max protocol={version}'"))
        for version in ("SMB2_10", "SMB2_02", "NT1"):
            laptop.fail(smb("Films", ANNA, "ls", more=f"--option='client min protocol={version}' --option='client max protocol={version}'"))
        marker = "nobody-may-read-this-line"
        laptop.succeed("systemd-run --unit=tap tcpdump -i eth1 -U -s 0 -w /tmp/tap port 445 && sleep 2")
        # The client asks for no protection. The server gives it all the same.
        laptop.succeed(smb("Films", ANNA, "put /tmp/marked marked; get marked /tmp/marked2", more="--client-protection=off"))
        laptop.succeed("sleep 2 && systemctl stop tap && cmp /tmp/marked /tmp/marked2")
        # The head of an encrypted message is there, and the text is not.
        laptop.succeed("grep -aqP '\\xfdSMB' /tmp/tap")
        laptop.fail(f"grep -aq {marker} /tmp/tap")

    @part("nothing leads out of a folder", SIGNS_IN)
    def inside():
        server.succeed(
            f"ln -s /etc {path}/etc && ln -s /etc/passwd {path}/passwd",
            f"ln -s ../points/{point} {path}/point && ln -s {path}/season {path}/inside",
            f"mkdir -p {path}/.anima-bring-x/deep/er {path}/season/.anima-inner",
            f"tee {path}/.anima-bring-x/file {path}/.anima-bring-x/deep/er/file {path}/season/.anima-inner/file <<< hidden",
            f"chown -hR 60600:60600 {path}",
        )
        for command in ("get passwd /tmp/out", "ls etc/*", "get etc/hostname /tmp/out", "ls point/*", "ls inside/*",
                        f"ls ../points/{point}/*", "get ../../../anima-sharing/people.json /tmp/out",
                        "ls .anima-bring-x/*", "get .anima-bring-x/file /tmp/out", "get .ANIMA-bring-x/file /tmp/out",
                        "get .anima-bring-x/deep/er/file /tmp/out", "ls .anima-bring-x/deep/*", "get season/.anima-inner/file /tmp/out",
                        "put /tmp/anna .anima-new", "mkdir .anima-new", "rename anna .anima-new", "rename .anima-bring-x seen"):
            laptop.fail(smb("Films", ANNA, command))
        assert ".anima" not in laptop.succeed(smb("Films", ANNA, "ls"))
        server.succeed(f"test -f {path}/anna && grep hidden {path}/.anima-bring-x/file")
        laptop.succeed("python3 ${raw} " + shlex.join([HOME, *ANNA, point]) + " >&2")
        server.fail("find /persist/folders | grep -E 'anima-new|/new$'")

    @part("a stream beside a file has the rights of the file", SIGNS_IN)
    def streams():
        laptop.succeed(smb("Films", ANNA, "put /tmp/zoe anna:note; get anna:note /tmp/back") + " && grep from-zoe /tmp/back")
        laptop.succeed(smb("Films", ANNA, "get anna /tmp/back") + " && grep from-anna /tmp/back")
        laptop.succeed(smb("Films", ZOE, "get anna:note /tmp/back"))
        laptop.fail(smb("Films", ZOE, "put /tmp/anna anna:note"))
        laptop.fail(smb("Films", ZOE, "put /tmp/anna anna:other"))
        laptop.fail(smb("Films", ANNA, "put /tmp/anna .anima-bring-x/file:note"))
        server.succeed(f"test $(stat -c %u {path}/anna) = 60600")

    @part("the home network passes, and no other")
    def networks():
        only_home()
        rules = server.succeed("nft list table inet anima_shares")
        assert "eth1" in rules and "eth2" not in rules, rules

    @part("no address of IPv6 is open or announced")
    def no_ipv6():
        server.succeed("ip addr add 2001:db8::2/64 dev eth1 nodad")
        laptop.succeed("ip addr replace 2001:db8::1/64 dev eth1 nodad && ping -c 1 -W 5 2001:db8::2")
        local = server.succeed("ip -6 -o addr show dev eth1 scope link").split()[3].split("/")[0]
        laptop.succeed(f"ping -c 1 -W 5 {local}%eth1")
        for address in ("2001:db8::2", f"{local}%eth1"):
            closed(laptop, address)
        laptop.wait_until_succeeds(f"python3 ${look} {ROUTER} server.local 1", timeout=60)
        laptop.fail(f"python3 ${look} {ROUTER} server.local 28")
        server.succeed("ip addr del 2001:db8::2/64 dev eth1")
        state("on")

    @part("each of the two checks holds alone", "the home network passes, and no other")
    def checks():
        # Without the firewall of NixOS the table still stands.
        server.succeed("systemctl stop firewall.service && iptables -P INPUT ACCEPT")
        only_home()
        server.succeed("systemctl start firewall.service")
        only_home()
        # Without the table the firewall still drops agents and containers. Samba does not run then,
        # so another program listens.
        server.succeed("systemctl stop anima-sharing-broker.service && nft delete table inet anima_shares")
        server.fail("systemctl is-active anima-samba.service")
        server.succeed("systemd-run --unit=other python3 -m http.server 445")
        laptop.wait_until_succeeds(f"nc -z -w 3 {HOME} 445", timeout=30)
        for card in ("anaw0", "docker0"):
            server.fail(f"ip netns exec {card} nc -z -w 3 {HOME} 445")
        server.succeed("systemctl stop other && systemctl start anima-sharing-broker.service")
        state("on")
        only_home()

    @part("no table, no Samba")
    def table():
        server.succeed("systemctl kill --signal=STOP --kill-whom=main anima-sharing-broker.service")
        server.succeed("systemctl stop anima-samba.service && nft delete table inet anima_shares")
        server.fail("systemctl start anima-samba.service")
        server.succeed("systemctl kill --signal=CONT --kill-whom=main anima-sharing-broker.service")
        state("on")
        # The program sees that the table is gone, ends Samba and starts it behind a new table.
        first = server.succeed("systemctl show -P MainPID anima-samba.service")
        server.succeed("nft delete table inet anima_shares")
        server.wait_until_succeeds("nft list table inet anima_shares | grep eth1", timeout=60)
        state("on")
        assert first != server.succeed("systemctl show -P MainPID anima-samba.service")
        only_home()

    @part("computers at home find the server, and others do not")
    def discovery():
        server.succeed("systemctl is-active systemd-resolved.service")
        laptop.wait_until_succeeds(f"python3 ${look} {ROUTER} _smb._tcp.local 12", timeout=60)
        server.succeed("systemctl restart systemd-resolved.service")
        laptop.wait_until_succeeds(f"python3 ${look} {ROUTER} _smb._tcp.local 12", timeout=60)
        server.succeed("systemctl is-active anima-sharing-apple.service")
        stranger.fail(f"python3 ${look} {STRANGER} _smb._tcp.local 12")
        laptop.wait_until_succeeds(f"nc -z -w 3 {HOME} 5357", timeout=60)

    def mounted(who, share="Films", file="marked"):
        laptop.succeed(f"printf 'username=%s\\npassword=%s\\n' {shlex.quote(who[0])} {shlex.quote(who[1])} > /tmp/login")
        laptop.succeed(f"mkdir -p /mnt && mount -t cifs //{HOME}/{share} /mnt -o credentials=/tmp/login,vers=3.1.1,soft,cache=none,actimeo=0,echo_interval=2")
        laptop.succeed(f"rm -f /tmp/reads && systemd-run --collect --unit=hold python3 ${hold} /mnt/{file}")
        laptop.wait_until_succeeds("test $(cat /tmp/reads) -gt 5", timeout=30)

    def ended():
        # At the moment of the answer nothing is open, and no read of the open file succeeds later.
        server.fail("ss -Htn state established '( sport = :445 )' | grep .")
        reads = laptop.succeed("cat /tmp/reads")
        laptop.succeed("sleep 5")
        assert reads == laptop.succeed("cat /tmp/reads")
        laptop.execute("systemctl stop hold; umount -fl /mnt")

    grants = rights({films: "write", photos: "read"})

    @part("what is added ends no connection")
    def added():
        mounted(ANNA)
        person(BEN, {photos: "read"})
        ask("set-folders", id=identity(ANNA), folders=grants)
        reads = int(laptop.succeed("cat /tmp/reads"))
        laptop.wait_until_succeeds(f"test $(cat /tmp/reads) -gt {reads + 20}", timeout=30)
        laptop.succeed(smb("Photos", ANNA, "ls zoe"))
        laptop.succeed(smb("Photos", BEN, "ls zoe"))

    @part("a folder that is taken away ends an open connection")
    def taken():
        ask("set-folders", id=identity(ANNA), folders=grants[1:])
        ended()
        laptop.fail(smb("Films", ANNA, "ls"))
        laptop.succeed(smb("Photos", ANNA, "ls"))
        ask("set-folders", id=identity(ANNA), folders=grants)

    @part("a folder in Removed ends an open connection, and comes back when it is put back")
    def removed():
        mounted(ANNA)
        folders(f"remove {films} --confirm Films")
        ended()
        laptop.fail(smb("Films", ANNA, "ls"))
        folders(f"undelete {films}")
        laptop.succeed(smb("Films", ANNA, "ls anna"))
        folders(f"restore-point restore {films} {point} --name Copy")
        laptop.fail(smb("Copy", ANNA, "ls"))

    @part("the share has the name of the folder, but never a name of Samba")
    def names():
        folders(f"rename {films} Cinema")
        laptop.fail(smb("Films", ANNA, "ls"))
        laptop.succeed(smb("Cinema", ANNA, "ls anna"))
        folders(f"rename {films} homes")
        for name in ("homes", "Cinema", "anima-person-01"):
            laptop.fail(smb(name, ANNA, "ls"))
        shown = {folder["id"]: folder["state"] for folder in ask("list")["folders"]}
        assert shown[films] == "bad_name" and shown[photos] == "ready", shown
        person(EVE, {films: "read"}, "bad_folder_name")
        folders(f"rename {films} Films")

    @part("a new password ends the old one")
    def password():
        global ANNA
        mounted(ANNA)
        ask("set-password", id=identity(ANNA), password="nine-blue-lamps-42")
        ended()
        laptop.fail(smb("Films", ANNA, "ls"))
        ANNA = (ANNA[0], "nine-blue-lamps-42")
        laptop.succeed(smb("Films", ANNA, "ls"))

    @part("a strange network gets nothing, and the way home needs no person")
    def strange():
        def move(address):
            # Another router with the same address: the cable goes out, and in again.
            server.succeed("ip link set eth1 down")
            laptop.succeed(f"ip link set eth1 address {address}")
            server.succeed(f"ip link set eth1 up && ip route replace default via {ROUTER} dev eth1 metric 10")
            laptop.wait_until_succeeds(f"ping -c 1 -W 2 {HOME}", timeout=30)
        move("52:54:00:aa:bb:cc")
        state("away")
        nothing_listens()
        move(ORIGINAL)
        state("on")
        laptop.succeed(smb("Films", ANNA, "ls"))

    @part("another router with no change of the link closes all")
    def another_router():
        mounted(ANNA)
        laptop.succeed("ip link set eth1 address 52:54:00:aa:bb:cd")
        state("away")
        nothing_listens()
        ended()
        # One wrong answer does not stay.
        laptop.succeed(f"ip link set eth1 address {ORIGINAL}")
        state("on")
        laptop.wait_until_succeeds(smb("Films", ANNA, "ls"), timeout=30)

    @part("a folder is never told to be closed while that is not known")
    def not_known():
        server.succeed("systemctl kill --signal=STOP --kill-whom=main anima-sharing-broker.service")
        folders(f"rename {films} Cinema", "still_shared")
        server.succeed("systemctl kill --signal=CONT --kill-whom=main anima-sharing-broker.service")
        state("on")
        laptop.wait_until_succeeds(smb("Cinema", ANNA, "ls"), timeout=30)
        folders(f"rename {films} Films")

    @part("a restart opens the same shares")
    def restart():
        server.shutdown()
        boot()
        state("on")
        laptop.succeed(smb("Films", ANNA, "get anna /tmp/back"))
        laptop.fail(smb("Films", (ANNA[0], "correct-horse-4711"), "ls"))
        only_home()

    @part("a broker that is killed takes Samba with it, and both come back")
    def killed():
        first = server.succeed("systemctl show -P MainPID anima-samba.service")
        server.succeed("systemctl kill --signal=KILL --kill-whom=main anima-sharing-broker.service")
        server.wait_until_succeeds(
            f"systemctl is-active anima-samba.service && test $(systemctl show -P MainPID anima-samba.service) != {first}",
            timeout=60)
        state("on")
        laptop.succeed(smb("Films", ANNA, "ls"))

    @part("a person who is removed has nothing left, and the next one inherits nothing")
    def leaves():
        mounted(ANNA)
        ask("remove-person", "not_confirmed", id=identity(ANNA), confirm="anna")
        ask("remove-person", id=identity(ANNA), confirm="Anna")
        ended()
        laptop.fail(smb("Films", ANNA, "ls"))
        person(EVE, {photos: "read"})
        # Eve has the account that Anna had.
        server.succeed("grep '^!anima-person-01 = \"Eve\"$' /run/anima-sharing/samba/people")
        laptop.succeed(smb("Photos", EVE, "ls"))
        laptop.fail(smb("Films", EVE, "ls"))

    @part("no port is open after the last share")
    def after():
        for known in ask("list")["people"]:
            ask("set-folders", id=known["id"], folders=[])
        assert ask("list")["state"] == "off"
        nothing_listens()

    @part("no password is anywhere")
    def secrets():
        for password in (ANNA[1], ZOE[1], BEN[1], "correct-horse-4711"):
            server.fail(f"grep -rqF -- {password} /persist /run /tmp /var/log /var/lib/anima-samba")
            server.fail(f"journalctl --no-pager | grep -F -- {password}")
        assert "key" not in json.dumps(ask("list"))

    assert not failed, "These parts failed:\n" + "\n".join(f"{name}: {why}" for name, why in failed.items())
  '';
}
