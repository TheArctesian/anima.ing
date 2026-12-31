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
    from smbprotocol.exceptions import SMBLinkRedirectionError, SMBResponseException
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
        # The second one: the server opened nothing and said that there is a link, and where it leads.
        except (SMBResponseException, SMBLinkRedirectionError) as error:
            print(path, error)
            return False
        return True
    assert opens("anna") and opens("season\\one") and opens("raw", CreateDisposition.FILE_OPEN_IF)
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
  # Leave the folder with an open file that nobody else may open. Then nobody holds it any more. At
  # the end the computer goes away with no word, and the file is open again.
  leave = pkgs.writeText "leave.py" ''
    import os, sys, uuid
    from smbprotocol.connection import Connection
    from smbprotocol.exceptions import SMBResponseException
    from smbprotocol.open import CreateDisposition, FileAttributes, FilePipePrinterAccessMask, ImpersonationLevel, Open
    from smbprotocol.session import Session
    from smbprotocol.tree import TreeConnect
    address, name, password = sys.argv[1:]
    connection = Connection(uuid.uuid4(), address, 445)
    connection.connect()
    session = Session(connection, name, password)
    session.connect()
    def hold_alone():
        tree = TreeConnect(session, rf"\\{address}\Films")
        tree.connect()
        Open(tree, "anna").create(
            ImpersonationLevel.Impersonation, FilePipePrinterAccessMask.FILE_READ_DATA,
            FileAttributes.FILE_ATTRIBUTE_NORMAL, 0, CreateDisposition.FILE_OPEN, 0)
        return tree
    tree = hold_alone()
    wrong = 0
    for step in (tree.disconnect, hold_alone):
        try:
            step()
        except SMBResponseException as error:
            print(step.__name__, error, flush=True)
            wrong = 1
    os._exit(wrong)
  '';
  computer = network: {
    virtualisation.vlans = [ network ];
    networking.firewall.enable = false;
    # As root, smbpasswd first opens a file of its own here, and ends without it.
    systemd.tmpfiles.rules = [ "d /var/lib/samba/private 0700 root root -" ];
    boot.supportedFilesystems = [ "cifs" ];
    # Without this file smbpasswd ends before it asks the server.
    environment.etc."samba/smb.conf".text = "[global]\n";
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
      # The daily run would start the broker before the drive is there.
      services.anima-folders.dailyRestorePoints = false;
      # A port that is open to everybody. A machine that reaches it, and not the port of Samba at the
      # same address, shows that the way is there and that a rule closed the port.
      networking.firewall.allowedTCPPorts = [ 8099 ];
      systemd.services.open-to-all = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig = { DynamicUser = true; WorkingDirectory = "/var/empty"; };
        script = "exec ${pkgs.python3}/bin/python3 -m http.server --bind :: 8099";
      };
      systemd.services.anima-workspace-storage = {
        serviceConfig = { Type = "oneshot"; RemainAfterExit = true; };
        script = "${pkgs.btrfs-progs}/bin/btrfs quota enable /persist";
      };
    };
  };
  testScript = { nodes, ... }: ''
    import json
    import shlex
    import time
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
    KEYS = "/run/anima-sharing/keys/smbpasswd"
    # In the namespace of a unit there is no /run/current-system, so a program needs its whole path.
    LS, CAT = "${pkgs.coreutils}/bin/ls", "${pkgs.coreutils}/bin/cat"
    ARPING = "${pkgs.iputils}/bin/arping"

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
                try:
                    recover()
                except Exception as stuck:
                    failed[f"the way back after: {name}"] = f"{type(stuck).__name__}: {stuck}"
                    print(f"NO WAY BACK: {stuck}")
        return run

    def attempt(machine, *commands):
        """Each command by itself: the shell of the driver ends at the first one that fails."""
        for command in commands:
            print(machine.execute(command)[1])

    def recover():
        """End what a failed part can leave, and make the people, the folders and the network of the start."""
        server.start()
        server.wait_for_unit("multi-user.target", timeout=300)
        attempt(server, "journalctl --no-pager -n 80 -u 'anima-shar*' -u anima-samba -u anima-folders-broker",
                "nft list table inet anima_shares", "ss -Hltnp", "cat /run/anima-sharing/samba/smb.conf")
        attempt(laptop, "systemctl stop hold", "systemctl stop tap", "umount -fl /mnt",
                "sysctl net.ipv4.conf.eth1.arp_ignore=0", f"ip link set eth1 address {ORIGINAL}")
        if server.execute("mountpoint -q /persist")[0] != 0:
            boot()
        attempt(server, "systemctl stop other", "systemctl stop heard", "ip link set eth1 up",
                f"ip neigh del {ROUTER} dev eth1", "systemctl kill --signal=CONT anima-sharing-broker.service")
        server.succeed(f"ip route replace default via {ROUTER} dev eth1 metric 10")
        server.succeed("systemctl start firewall.service")
        server.succeed("systemctl restart anima-folders-broker.service anima-sharing-broker.service")
        settle()

    def settle():
        server.execute(f"anima-os-folders undelete {films}")
        server.execute(f"anima-os-folders rename {films} Films")
        ask("set-network", network=home)
        known = {person["name"]: person["id"] for person in ask("list")["people"]}
        for who, wanted in ((ANNA, OF_ANNA), (ZOE, {films: "read", photos: "write"})):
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
        # It ends with 0 also when a command in the share is refused, so the words count. The shell of
        # the driver ends at the first error, and a refusal must still show its words.
        return (f"code=0; out=$(timeout 20 smbclient {shlex.quote(f'//{address}/{share}')} {login} {more}"
                f" -c {shlex.quote(command)} 2>&1) || code=$?; echo \"$out\"; [[ $code = 0 && $out != *NT_STATUS_* ]]")

    def refused(command, cut=False):
        """The server answered, and its answer is no. Silence, or no Samba at all, is not that."""
        status, text = laptop.execute(command)
        assert status != 0 and "NT_STATUS_" in text, text
        for silent in ("IO_TIMEOUT", "CONNECTION_REFUSED", "HOST_UNREACHABLE", "NETWORK_UNREACHABLE",
                       "CONNECTION_RESET", "CONNECTION_DISCONNECTED"):
            assert cut or f"NT_STATUS_{silent}" not in text, text

    def closed(machine, address, port=445, within=""):
        machine.succeed(f"{within} nc -z -w 3 {address} 8099")
        machine.fail(f"{within} nc -z -w 3 {address} {port}")

    def samba_is_stopped():
        assert server.succeed("systemctl show -P ActiveState anima-samba.service").strip() in ("inactive", "failed")

    def nothing_listens():
        tcp, udp = server.succeed("ss -Hltn"), server.succeed("ss -Hlunp")
        assert ":8099 " in tcp and "systemd-resolve" in udp, (tcp, udp)
        for port in (139, 445, 5357):
            assert f":{port} " not in tcp, tcp
        for line in udp.splitlines():
            assert "systemd-resolve" in line or not any(f":{port} " in line for port in (3702, 5353)), udp
        samba_is_stopped()
        closed(laptop, HOME)

    def processes(unit):
        group = server.succeed(f"systemctl show -P ControlGroup {unit}.service").strip()
        found = server.succeed(f"cat /sys/fs/cgroup{group}/cgroup.procs").split()
        assert found, unit
        return found

    def main_process(unit):
        found = server.succeed(f"systemctl show -P MainPID {unit}.service").strip()
        assert found != "0", unit
        return found

    def boot(first=False):
        server.start()
        server.wait_for_unit("multi-user.target")
        if first:
            server.succeed("mkfs.btrfs -f /dev/vdb")
        server.succeed("mkdir -p /persist && mount /dev/vdb /persist")
        server.succeed("systemd-tmpfiles --create --prefix=/persist --prefix=/run")
        server.succeed(f"ip route replace default via {ROUTER} dev eth1 metric 10")
        server.succeed("systemctl start anima-folders-broker.service anima-sharing-broker.service")
        server.wait_for_open_port(8099)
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
            # The program does not answer while it starts.
            status, text = server.execute("echo '{\"action\":\"list\"}' | anima-os-sharing request")
            return status == 0 and json.loads(text)["data"]["state"] == wanted
        retry(reached, seconds)

    def samba_is_new(first):
        """Another process than the first one listens."""
        server.wait_until_succeeds(
            f"systemctl is-active anima-samba.service && test $(systemctl show -P MainPID anima-samba.service) != {first}",
            timeout=60)

    def only_home():
        laptop.succeed(smb("Films", ANNA, "ls"))
        stranger.succeed(f"ping -c 1 {OTHER}")
        for address in (OTHER, HOME):
            closed(stranger, address)
        closed(stranger, OTHER, 5357)
        for card, address in (("anaw0", "172.31.0.1"), ("docker0", "172.32.0.1")):
            for target in (address, HOME):
                closed(server, target, within=f"ip netns exec {card}")
        # The private link ends in a program of the server.
        for target in ("127.0.0.1", "::1", HOME):
            closed(server, target)

    laptop.start()
    stranger.start()
    laptop.wait_for_unit("multi-user.target")
    def mounted(who, share="Films", file="marked"):
        laptop.succeed(f"printf 'username=%s\\npassword=%s\\n' {shlex.quote(who[0])} {shlex.quote(who[1])} > /tmp/login")
        laptop.succeed(f"mkdir -p /mnt && mount -t cifs //{HOME}/{share} /mnt -o credentials=/tmp/login,vers=3.1.1,soft,cache=none,actimeo=0,echo_interval=2")
        laptop.succeed(f"rm -f /tmp/reads && systemd-run --collect --unit=hold python3 ${hold} /mnt/{file}")
        connected.clear()
        reading(5)
        connected.update(connections())
        assert connected

    connected: set[str] = set()

    def connections():
        """The computers with their ports that are connected to Samba now."""
        lines = server.succeed("ss -Htn state established '( sport = :445 )'").splitlines()
        return {line.split()[-1] for line in lines}

    def reading(more):
        reads = int(laptop.execute("cat /tmp/reads")[1] or 0)
        laptop.wait_until_succeeds(f"test $(cat /tmp/reads) -gt {reads + more}", timeout=30)
        # The laptop can connect again between two reads, and then no read fails.
        assert connected <= connections(), connected

    def ended():
        # At the moment of the answer the connection is gone, and no read of the open file succeeds
        # later. The laptop tries again at once from another port, and that brings it nothing.
        assert not connections() & connected, connected
        connected.clear()
        reads = laptop.succeed("cat /tmp/reads")
        laptop.succeed("sleep 5")
        assert reads == laptop.succeed("cat /tmp/reads")
        attempt(laptop, "systemctl stop hold", "umount -fl /mnt")

    ORIGINAL = laptop.succeed("cat /sys/class/net/eth1/address").strip()
    stranger.wait_for_unit("multi-user.target")
    # The network of the stranger is not at the home card. It gets a way there through the server.
    stranger.succeed(f"ip route replace {HOME}/32 via {OTHER} dev eth1")
    boot(first=True)
    films = folders(f"create --name Films --limit {GIB}")["id"]
    photos = folders(f"create --name Photos --limit {GIB}")["id"]
    path = folders(f"show {films}")["path"]

    # What recover() needs: the network and the rights that each part begins with.
    cards = {card["interface"]: card for card in ask("list")["networks"]}
    home = {"interface": "eth1", "router": cards["eth1"]["router"]}
    assert home["router"] == ORIGINAL, cards
    OF_ANNA = {films: "write"}
    laptop.succeed("echo from-anna > /tmp/anna && echo from-zoe > /tmp/zoe")
    laptop.succeed("python3 -c 'print(\"nobody-may-read-this-line\\n\" * 4000)' > /tmp/marked")
    FIRST_PASSWORD = ANNA[1]
    point = ""

    BEFORE = "no port is open before the first share"

    @part(BEFORE)
    def before():
        nothing_listens()
        assert ask("list")["state"] == "off"
        ask("set-folders", "not_found", id=str(uuid.uuid4()), folders=[])

    @part("nothing is shared before a person chose the home network", BEFORE)
    def chosen():
        ask("set-network", "changed", network={**home, "router": "52:54:00:00:00:99"})
        answer = person(ANNA, OF_ANNA)
        assert answer["state"] == "no_network", answer
        nothing_listens()
        answer = ask("set-network", network=home)
        assert answer["state"] == "on", answer
        assert person(ZOE, {films: "read", photos: "write"})["state"] == "on"

    @part("only a real network card can be home")
    def candidates():
        assert not {"anaw0", "docker0", "lo"} & cards.keys(), cards

    @part("Samba knows each word of its configuration")
    def words():
        words = server.succeed("testparm -s /run/anima-sharing/samba/smb.conf 2>&1")
        assert "nknown" not in words and "gnoring" not in words, words
        assert "[Films]" in words and "Loaded services file OK" in words, words

    FILLED = "people put files into their folders"

    @part(FILLED)
    def filled():
        laptop.succeed(smb("Films", ANNA, "put /tmp/anna anna; mkdir season; put /tmp/anna season/one"))
        laptop.succeed(smb("Films", ANNA, "put /tmp/marked marked"))
        laptop.succeed(smb("Photos", ZOE, "put /tmp/zoe zoe"))

    POINT = "a folder with files of people gets a restore point"

    @part(POINT, FILLED)
    def restore_point():
        global point
        point = folders(f"restore-point add {films}")["id"]

    SIGNS_IN = "a name and a password open the own folders, and nothing else does"

    @part(SIGNS_IN, FILLED)
    def signs_in():
        laptop.succeed(smb("Films", ANNA, "put /tmp/anna anna; put /tmp/anna season/one; get anna /tmp/back"))
        laptop.succeed("grep from-anna /tmp/back")
        laptop.succeed(smb("films", ("ANNA", ANNA[1]), "ls anna"))
        laptop.succeed(smb("Films", ANNA, "put /tmp/anna two; rename two three; del three; mkdir more; rmdir more"))
        laptop.succeed(smb("IPC$", ANNA, "help"))
        laptop.succeed(smb("Films", ZOE, "get anna /tmp/back"))
        for command in ("put /tmp/zoe zoe", "del anna", "rename anna other", "mkdir more"):
            refused(smb("Films", ZOE, command))
        laptop.succeed(smb("Photos", ZOE, "put /tmp/zoe zoe"))
        refused(smb("Photos", ANNA, "ls"))
        server.succeed(f"grep from-anna {path}/anna && test ! -e {path}/zoe")
        for who in ((ANNA[0], "wrong-password-1"), (ANNA[0], ""), ("Anna", ZOE[1]), None, ("guest", ""),
                    ("nobody", ""), ("root", ANNA[1]), ("anima-files", ANNA[1]), ("anima-person-02", ANNA[1])):
            refused(smb("Films", who, "ls"))
            refused(smb("IPC$", who, "help"))
        listed = laptop.succeed("smbclient -g -L //" + HOME + " -U " + shlex.quote("%".join(ANNA)))
        assert "Disk|Films|" in listed and "Photos" not in listed, listed
        for name in ("homes", "global", "printers", "print$", "anima-person-01", "root"):
            refused(smb(name, ANNA, "ls"))
        person(("Max", "Max-password-2026"), {films: "read"}, "weak_password")

    @part("a sign-in that failed leaves its name and address, and no password")
    def trace():
        wrong = "a-wrong-one-that-is-not-told"
        refused(smb("Films", ("Anna", wrong), "ls"))
        server.wait_until_succeeds(f"journalctl -u anima-samba.service | grep -i 'anna.*wrong_password.*{ROUTER}'", timeout=20)
        journal = server.succeed("journalctl --no-pager")
        assert ROUTER in journal and wrong not in journal

    @part("nobody changes a password over the network")
    def no_change_of_password():
        new = "a-new-one-from-the-laptop"
        kept = server.succeed("cat /run/anima-sharing/keys/smbpasswd")
        # Only the server gives this answer, and only to a person who knows the old password.
        refusals = ("NT_STATUS_PASSWORD_RESTRICTION", "password update rule has been violated")
        for old, is_known in (("a-wrong-old-password", False), (ANNA[1], True)):
            status, text = laptop.execute(f"printf '%s\\n' {old} {new} {new} | timeout 30 smbpasswd -s -r {HOME} -U Anna 2>&1")
            print(text)
            assert status != 0 and HOME in text and "secrets.tdb" not in text, text
            assert any(refusal in text for refusal in refusals) == is_known, (old, text)
        assert kept == server.succeed("cat /run/anima-sharing/keys/smbpasswd")
        refused(smb("Films", ("Anna", new), "ls"))
        laptop.succeed(smb("Films", ANNA, "ls"))
        # What gets into that file in another way does not stay.
        server.succeed("sed -i s/^anima-person-01:/anima-person-09:/ /run/anima-sharing/keys/smbpasswd")
        server.wait_until_succeeds("grep ^anima-person-01: /run/anima-sharing/keys/smbpasswd", timeout=40)
        laptop.wait_until_succeeds(smb("Films", ANNA, "ls"), timeout=30)

    @part("what Samba leaves in the directory of its passwords stops nothing")
    def left():
        for number, make in enumerate((
            f"mkfifo {KEYS}", f"ln -s /dev/zero {KEYS}", f"truncate -s 1T {KEYS}",
            # The broker may not look into this one. It ends, and systemd makes the directory again.
            f"mkdir -p {KEYS}/deep && chown -R anima-files {KEYS} && chmod 700 {KEYS}",
        )):
            broker = main_process("anima-sharing-broker")
            server.succeed(f"rm -rf {KEYS} && {make}")
            server.wait_until_succeeds(
                f"test ! -L {KEYS} && test -f {KEYS} && test $(stat -c %s {KEYS}) -lt 20000 && grep ^anima-person-01: {KEYS}",
                timeout=90)
            laptop.wait_until_succeeds(smb("Films", ANNA, "ls"), timeout=60)
            assert (broker != main_process("anima-sharing-broker")) == (number == 3), make
            state("on")

    @part("a fault in a program at the network does not reach the server")
    def sandbox():
        server.succeed("test -s /etc/shadow && test -d /persist/anima-sharing && test -d /run/systemd/system")
        for unit, wanted, allowed in (
            # Set the user and the group, and listen at a low port.
            ("anima-samba", {"anima-samba", "anima-sharing"}, 0x4C0),
            ("anima-sharing-windows", set(), 0),
            ("anima-sharing-apple", {"avahi-daemon", "avahi.conf"}, 0),
        ):
            server.wait_for_unit(f"{unit}.service", timeout=60)
            within = f"nsenter --target {main_process(unit)} --mount"
            # First a read that works, so that an empty answer below means something.
            assert "root:" in server.succeed(f"{within} {CAT} /etc/passwd"), unit
            assert server.succeed(f"{within} {CAT} /etc/shadow") == "", unit
            seen = set(server.succeed(f"{within} {LS} -A /run").split())
            assert seen - {"systemd"} == wanted, (unit, seen)
            # systemd makes the first one in each such unit. Nothing may be in it.
            inner = server.succeed(f"{within} {LS} -A /run/systemd").split() if "systemd" in seen else []
            assert set(inner) - {"incoming"} == ({"notify"} if unit == "anima-samba" else set()), (unit, inner)
            if "incoming" in inner:
                assert server.succeed(f"{within} {LS} -A /run/systemd/incoming") == "", unit
            # The two that announce see no folder.
            seen = server.succeed(f"{within} {LS} /persist").split()
            assert seen == (["folders"] if unit == "anima-samba" else []), (unit, seen)
            checked = []
            for process in processes(unit):
                code, status = server.execute(f"cat /proc/{process}/limits /proc/{process}/status")
                if code != 0:
                    # Samba ends the process of a connection that is gone.
                    continue
                fields = {line.split(":")[0]: line.split()[1:] for line in status.splitlines()}
                assert int(fields["CapBnd"][0], 16) == allowed, (unit, status)
                assert unit == "anima-samba" or "0" not in fields["Uid"], (unit, status)
                # No memory with keys in a file.
                assert "Max core file size 0 0 bytes" in " ".join(status.split()), (unit, status)
                checked.append(process)
            assert main_process(unit) in checked, (unit, checked)
        within = f"nsenter --target {main_process('anima-samba')} --mount"
        assert set(server.succeed(f"{within} {LS} -A /run/anima-sharing").split()) == {"keys", "samba"}
        assert server.succeed("find /var/log/samba/cores -type f") == ""
        # The one file that a program of another account reads.
        apple = f"nsenter --target {main_process('anima-sharing-apple')} --mount"
        assert "eth1" in server.succeed(f"{apple} {CAT} /run/avahi.conf")
        server.succeed("test $(stat -c %a /run/anima-sharing/avahi.conf) = 644")

    @part("each file belongs to the account of the folders", SIGNS_IN)
    def owner():
        server.succeed(f"test $(stat -c %a:%u:%g {path}/anna) = 660:60600:60600")
        server.succeed(f"test $(stat -c %a:%u:%g {path}/season) = 2770:60600:60600")
        server.succeed(f"test $(stat -c %a:%u:%g {path}/season/one) = 660:60600:60600")
        assert f"{path}/anna" in server.succeed("find /persist/folders -uid +60599 -uid -60601").splitlines()
        assert server.succeed("find /persist/folders -uid +60699 -uid -60732") == ""
        accounts = server.succeed("getent shadow | grep ^anima-person-").splitlines()
        assert len(accounts) == 32 and all(line.split(":")[1] == "!" for line in accounts), accounts
        server.succeed("test $(getent passwd | grep ^anima-person- | grep -c /nologin$) = 32")

    @part("only SMB 3, and nothing of a file can be read on the way", FILLED)
    def protocol():
        for version in ("SMB3_00", "SMB3_11"):
            laptop.succeed(smb("Films", ANNA, "ls", more=f"--option='client max protocol={version}'"))
        for version in ("SMB2_10", "SMB2_02", "NT1"):
            refused(smb("Films", ANNA, "ls", more=f"--option='client min protocol={version}' --option='client max protocol={version}'"), cut=True)
        marker = "nobody-may-read-this-line"
        laptop.succeed("systemd-run --unit=tap tcpdump -i eth1 -U -s 0 -w /tmp/tap port 445 && sleep 2")
        # The client asks for no protection. The server gives it all the same.
        laptop.succeed(smb("Films", ANNA, "put /tmp/marked marked; get marked /tmp/marked2", more="--client-protection=off"))
        laptop.succeed("sleep 2 && systemctl stop tap && cmp /tmp/marked /tmp/marked2")
        # The head of an encrypted message is there, and the text is not. In UTF-8 that byte is no sign.
        laptop.succeed("LC_ALL=C grep -aqP '\\xfdSMB' /tmp/tap")
        laptop.succeed(f"grep -aq {marker} /tmp/marked")
        laptop.fail(f"grep -aq {marker} /tmp/tap")

    @part("nothing leads out of a folder", SIGNS_IN, POINT)
    def inside():
        server.succeed(
            f"ln -s /etc {path}/etc && ln -s /etc/passwd {path}/passwd",
            f"ln -s ../points/{point} {path}/point && ln -s {path}/season {path}/inside",
            f"mkdir -p {path}/.anima-bring-x/deep/er {path}/season/.anima-inner",
            f"echo hidden | tee {path}/.anima-bring-x/file {path}/.anima-bring-x/deep/er/file {path}/season/.anima-inner/file",
            f"chown -hR 60600:60600 {path}",
        )
        laptop.succeed(smb("Films", ANNA, "ls season/*; get season/one /tmp/out"))
        for command in ("get passwd /tmp/out", "ls etc/*", "get etc/hostname /tmp/out", "ls point/*", "ls inside/*",
                        f"ls ../points/{point}/*", "get ../../../anima-sharing/people.json /tmp/out",
                        "ls .anima-bring-x/*", "get .anima-bring-x/file /tmp/out", "get .ANIMA-bring-x/file /tmp/out",
                        "get .anima-bring-x/deep/er/file /tmp/out", "ls .anima-bring-x/deep/*", "get season/.anima-inner/file /tmp/out",
                        "put /tmp/anna .anima-new", "mkdir .anima-new", "rename anna .anima-new", "rename .anima-bring-x seen"):
            refused(smb("Films", ANNA, command))
        listed = laptop.succeed(smb("Films", ANNA, "ls"))
        assert "season" in listed and ".anima" not in listed, listed
        server.succeed(f"test -f {path}/anna && grep hidden {path}/.anima-bring-x/file")
        laptop.succeed("python3 ${raw} " + shlex.join([HOME, *ANNA, point]) + " >&2")
        found = server.succeed("find /persist/folders").splitlines()
        assert f"{path}/anna" in found, found
        assert not [name for name in found if name.endswith(("anima-new", "/new"))], found

    @part("a stream beside a file has the rights of the file", SIGNS_IN)
    def streams():
        laptop.succeed(smb("Films", ANNA, "put /tmp/zoe anna:note; get anna:note /tmp/back") + " && grep from-zoe /tmp/back")
        laptop.succeed(smb("Films", ANNA, "get anna /tmp/back") + " && grep from-anna /tmp/back")
        laptop.succeed(smb("Films", ZOE, "get anna:note /tmp/back"))
        refused(smb("Films", ZOE, "put /tmp/anna anna:note"))
        refused(smb("Films", ZOE, "put /tmp/anna anna:other"))
        refused(smb("Films", ANNA, "put /tmp/anna .anima-bring-x/file:note"))
        server.succeed(f"test $(stat -c %u {path}/anna) = 60600")

    @part("a computer that leaves a folder holds no file in it", FILLED)
    def gone():
        since = server.succeed("date +%s").strip()
        status, text = laptop.execute(f"timeout 60 python3 ${leave} {shlex.join([HOME, *ANNA])} 2>&1")
        # The second one finds a file that the first one still held when it went away.
        again, more = laptop.execute(f"sleep 3; timeout 60 python3 ${leave} {shlex.join([HOME, *ANNA])} 2>&1")
        journal = server.succeed(f"sleep 2; journalctl --no-pager -u anima-samba.service --since @{since}")
        assert "PANIC" not in journal and "NT_STATUS_INTERNAL_ERROR" not in journal, (text, more, journal)
        assert (status, again) == (0, 0), (text, more)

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
        samba_is_stopped()
        server.succeed("systemd-run --unit=other python3 -m http.server 445")
        laptop.wait_until_succeeds(f"nc -z -w 3 {HOME} 445", timeout=30)
        for card in ("anaw0", "docker0"):
            closed(server, HOME, within=f"ip netns exec {card}")
        server.succeed("systemctl stop other && systemctl start anima-sharing-broker.service")
        state("on")
        only_home()

    @part("no table, no Samba", FILLED)
    def table():
        server.succeed("systemctl kill --signal=STOP --kill-whom=main anima-sharing-broker.service")
        server.succeed("systemctl restart anima-samba.service")
        server.succeed("systemctl stop anima-samba.service && nft delete table inet anima_shares")
        server.fail("systemctl start anima-samba.service")
        samba_is_stopped()
        server.succeed("systemctl kill --signal=CONT --kill-whom=main anima-sharing-broker.service")
        # Its last word was "on", so only Samba itself shows that it saw the change.
        samba_is_new(0)
        state("on")
        # The program sees that the table is gone, ends Samba and starts it behind a new table.
        first = main_process("anima-samba")
        mounted(ANNA)
        server.succeed("nft delete table inet anima_shares")
        attempt(server, "nft list tables")
        try:
            samba_is_new(first)
        finally:
            attempt(server, "nft list tables")
        # The laptop may come back, but through the new table.
        assert not connections() & connected, connected
        attempt(laptop, "systemctl stop hold", "umount -fl /mnt")
        server.succeed("nft list table inet anima_shares | grep eth1")
        state("on")
        only_home()

    @part("computers at home find the server, and others do not")
    def discovery():
        server.succeed("systemctl is-active systemd-resolved.service")
        laptop.wait_until_succeeds(f"python3 ${look} {ROUTER} _smb._tcp.local 12", timeout=60)
        server.succeed("systemctl restart systemd-resolved.service")
        laptop.wait_until_succeeds(f"python3 ${look} {ROUTER} _smb._tcp.local 12", timeout=60)
        server.succeed("systemctl is-active anima-sharing-apple.service")
        # The question of the stranger comes to the server, and nobody answers it.
        server.succeed("systemd-run --unit=heard ${pkgs.tcpdump}/bin/tcpdump -l -n -i eth2 udp port 5353 && sleep 3")
        stranger.fail(f"python3 ${look} {STRANGER} _smb._tcp.local 12")
        server.wait_until_succeeds(f"journalctl -u heard | grep -F 'IP {STRANGER}.'", timeout=20)
        server.succeed("systemctl stop heard")
        assert f"IP {OTHER}." not in server.succeed("journalctl --no-pager -u heard")
        laptop.wait_until_succeeds(f"nc -z -w 3 {HOME} 5357", timeout=60)

    ADDED = "what is added ends no connection"
    grants = rights({films: "write", photos: "read"})

    @part(ADDED, FILLED)
    def added():
        global OF_ANNA
        mounted(ANNA)
        person(BEN, {photos: "read"})
        ask("set-folders", id=identity(ANNA), folders=grants)
        OF_ANNA = {films: "write", photos: "read"}
        # The program that reads ends at the first error, and nothing starts it again.
        reading(20)
        # Samba reads the new files a moment after the answer.
        laptop.wait_until_succeeds(smb("Photos", ANNA, "ls zoe"), timeout=20)
        laptop.wait_until_succeeds(smb("Photos", BEN, "ls zoe"), timeout=20)

    @part("a folder that is taken away ends an open connection", ADDED)
    def taken():
        reading(5)
        ask("set-folders", id=identity(ANNA), folders=grants[1:])
        ended()
        refused(smb("Films", ANNA, "ls"))
        laptop.succeed(smb("Photos", ANNA, "ls"))
        ask("set-folders", id=identity(ANNA), folders=grants)

    @part("a folder in Removed ends an open connection, and comes back when it is put back", FILLED, POINT)
    def removed():
        mounted(ANNA)
        folders(f"remove {films} --confirm Films")
        ended()
        refused(smb("Films", ANNA, "ls"))
        folders(f"undelete {films}")
        laptop.wait_until_succeeds(smb("Films", ANNA, "ls anna"), timeout=20)
        folders(f"restore-point restore {films} {point} --name Copy")
        refused(smb("Copy", ANNA, "ls"))

    @part("the share has the name of the folder, but never a name of Samba", FILLED)
    def names():
        folders(f"rename {films} Cinema")
        refused(smb("Films", ANNA, "ls"))
        laptop.succeed(smb("Cinema", ANNA, "ls anna"))
        folders(f"rename {films} homes")
        for name in ("homes", "Cinema", "anima-person-01"):
            refused(smb(name, ANNA, "ls"))
        shown = {folder["id"]: folder["state"] for folder in ask("list")["folders"]}
        assert shown[films] == "bad_name" and shown[photos] == "ready", shown
        person(EVE, {films: "read"}, "bad_folder_name")
        folders(f"rename {films} Films")

    @part("a new password ends the old one", FILLED)
    def password():
        global ANNA
        mounted(ANNA)
        ask("set-password", id=identity(ANNA), password="nine-blue-lamps-42")
        ended()
        refused(smb("Films", ANNA, "ls"))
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

    @part("another router with no change of the link closes all", FILLED)
    def another_router():
        mounted(ANNA)
        laptop.succeed("ip link set eth1 address 52:54:00:aa:bb:cd")
        state("away")
        # The server learns the new address of the laptop.
        laptop.wait_until_succeeds(f"ping -c 1 -W 2 {HOME}", timeout=60)
        nothing_listens()
        ended()
        # One wrong answer does not stay.
        laptop.succeed(f"ip link set eth1 address {ORIGINAL}")
        state("on")
        laptop.wait_until_succeeds(smb("Films", ANNA, "ls"), timeout=30)

    @part("a silent router is borne for a while, however many ask", FILLED)
    def silent():
        mounted(ANNA)
        question = f"{ARPING} -c 1 -w 2 -I eth1 {ROUTER}"
        server.succeed(question)
        # Only the question of the broker stays without an answer. The connection of the laptop needs
        # its hardware address, which the server would ask for again too.
        server.succeed(f"ip neigh replace {ROUTER} lladdr {ORIGINAL} dev eth1 nud permanent")
        laptop.succeed("sysctl net.ipv4.conf.eth1.arp_ignore=8")
        began = time.monotonic()
        server.fail(question)
        states = [ask("list")["state"] for _ in range(6)]
        passed = time.monotonic() - began
        assert passed < 40, f"The machine is too slow for this check: {passed}"
        assert states == ["on"] * 6, states
        reading(5)
        state("away", 120)
        ended()
        nothing_listens()
        laptop.succeed("sysctl net.ipv4.conf.eth1.arp_ignore=0")
        server.succeed(f"ip neigh del {ROUTER} dev eth1")
        state("on")
        laptop.wait_until_succeeds(smb("Films", ANNA, "ls"), timeout=30)

    @part("a password that the server suggests is good")
    def suggested():
        first, second = (ask("suggest-password")["password"] for _ in range(2))
        assert first != second and len(first) == 19
        guest = ("Guest of the house", first)
        person(guest, {photos: "read"})
        laptop.wait_until_succeeds(smb("Photos", guest, "ls"), timeout=20)
        refused(smb("Photos", (guest[0], second), "ls"))
        ask("remove-person", id=identity(guest), confirm=guest[0])

    @part("a folder is never told to be closed while that is not known")
    def not_known():
        server.succeed("systemctl kill --signal=STOP --kill-whom=main anima-sharing-broker.service")
        folders(f"rename {films} Cinema", "still_shared")
        seen = folders("list")
        assert "Films" in [folder["name"] for folder in seen["folders"]], seen
        assert seen["changeSeconds"] is not None, seen
        server.succeed("systemctl kill --signal=CONT --kill-whom=main anima-sharing-broker.service")
        state("on")
        laptop.wait_until_succeeds(smb("Cinema", ANNA, "ls"), timeout=30)
        # The folder broker asks again by itself.
        retry(lambda _: "Cinema" in [folder["name"] for folder in folders("list")["folders"]], 120)
        folders(f"rename {films} Films")

    @part("a restart opens the same shares", FILLED)
    def restart():
        server.shutdown()
        boot()
        state("on")
        laptop.succeed(smb("Films", ANNA, "get anna /tmp/back"))
        if ANNA[1] != FIRST_PASSWORD:
            refused(smb("Films", (ANNA[0], FIRST_PASSWORD), "ls"))
        only_home()

    @part("a broker that is killed takes Samba with it, and both come back")
    def killed():
        first = main_process("anima-samba")
        server.succeed("systemctl kill --signal=KILL --kill-whom=main anima-sharing-broker.service")
        samba_is_new(first)
        state("on")
        laptop.succeed(smb("Films", ANNA, "ls"))

    @part("a person who is removed has nothing left, and the next one inherits nothing", FILLED)
    def leaves():
        mounted(ANNA)
        ask("remove-person", "not_confirmed", id=identity(ANNA), confirm="anna")
        ask("remove-person", id=identity(ANNA), confirm="Anna")
        ended()
        refused(smb("Films", ANNA, "ls"))
        person(EVE, {photos: "read"})
        # Eve has the account that Anna had.
        server.succeed("grep '^!anima-person-01 = \"Eve\"$' /run/anima-sharing/samba/people")
        laptop.wait_until_succeeds(smb("Photos", EVE, "ls"), timeout=20)
        refused(smb("Films", EVE, "ls"))

    @part("no port is open after the last share")
    def after():
        for known in ask("list")["people"]:
            ask("set-folders", id=known["id"], folders=[])
        assert ask("list")["state"] == "off"
        nothing_listens()

    @part("no password is anywhere")
    def secrets():
        places = ("/persist/anima-sharing", "/run/anima-sharing", "/tmp", "/var/log", "/var/lib/anima-samba")
        for place in places:
            server.succeed(f"echo a-word-to-find > {place}/seen")
        server.succeed("logger a-word-to-find")
        server.wait_until_succeeds("journalctl --no-pager | grep -F a-word-to-find", timeout=20)
        # It ends with an error at a socket, so its words count.
        search = "grep -rlF -e {} /persist /run /tmp /var/log /var/lib/anima-samba"
        found = server.execute(search.format("a-word-to-find"))[1].split()
        assert {f"{place}/seen" for place in places} <= set(found), found
        journal = server.succeed("journalctl --no-pager")
        for password in (ANNA[1], ZOE[1], BEN[1], EVE[1], FIRST_PASSWORD):
            assert server.execute(search.format(password))[1] == ""
            assert password not in journal
        assert "key" not in json.dumps(ask("list"))

    assert not failed, "These parts failed:\n" + "\n".join(f"{name}: {why}" for name, why in failed.items())
  '';
}
