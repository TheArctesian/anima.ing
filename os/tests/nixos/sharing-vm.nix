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
  # Ask the network for file servers, as an Apple computer does. The answer comes to this socket.
  look = pkgs.writeText "look.py" ''
    import socket, sys
    asker = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    asker.bind((sys.argv[1], 0))
    asker.settimeout(3)
    name = b"".join(bytes([len(part)]) + part for part in (b"_smb", b"_tcp", b"local")) + b"\0"
    asker.sendto(b"\0\1\0\0\0\1\0\0\0\0\0\0" + name + b"\0\x0c\0\1", ("224.0.0.251", 5353))
    assert b"_smb" in asker.recv(4096)
  '';
  computer = network: {
    virtualisation.vlans = [ network ];
    networking.firewall.enable = false;
    boot.supportedFilesystems = [ "cifs" ];
    environment.systemPackages = [ pkgs.cifs-utils pkgs.netcat pkgs.python3 pkgs.samba pkgs.tcpdump ];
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
      users.mutableUsers = false;
      users.users.root.hashedPassword = "!";
      users.allowNoPasswordLogin = true;
      environment.systemPackages = [ pkgs.btrfs-progs pkgs.iproute2 pkgs.netcat pkgs.nftables pkgs.python3 pkgs.samba ];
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
    ZOE = ("Zoë O'Neil", "battery-staple-0815")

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
        wanted = [{"id": folder, "right": right} for folder, right in grants.items()]
        return ask("add-person", code, name=who[0], password=who[1], folders=wanted, requestId=str(uuid.uuid4()))

    def smb(share, who, command, address=HOME, more=""):
        login = "-N" if who is None else "-U " + shlex.quote(f"{who[0]}%{who[1]}")
        # It ends with 0 also when a command in the share is refused, so the words count.
        return (f"out=$(timeout 20 smbclient {shlex.quote(f'//{address}/{share}')} {login} {more}"
                f" -c {shlex.quote(command)} 2>&1); code=$?; echo \"$out\"; test $code = 0 && ! echo \"$out\" | grep -q NT_STATUS_")

    def closed(machine, address, port=445):
        machine.fail(f"nc -z -w 3 {address} {port}")

    def nothing_listens():
        server.fail("ss -Hltn '( sport = :445 or sport = :139 or sport = :5357 )' | grep .")
        server.fail("ss -Hlun '( sport = :3702 or sport = :5353 )' | grep -v 127.0.0. | grep .")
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
    stranger.wait_for_unit("multi-user.target")
    # The network of the stranger is not at the home card. It gets a way there through the server.
    stranger.succeed(f"ip route replace {HOME}/32 via {OTHER} dev eth1")
    boot(first=True)
    films = folders(f"create --name Films --limit {GIB}")["id"]
    photos = folders(f"create --name Photos --limit {GIB}")["id"]
    path = folders(f"show {films}")["path"]

    with subtest("no port is open before the first share"):
        nothing_listens()
        assert ask("list")["state"] == "off"
        ask("set-folders", "not_found", id=str(uuid.uuid4()), folders=[])

    with subtest("a person chooses the home network, and only one that the server is on"):
        cards = {card["interface"]: card for card in ask("list")["networks"]}
        assert not {"anaw0", "docker0", "lo"} & cards.keys(), cards
        home = {"interface": "eth1", "router": cards["eth1"]["router"]}
        assert home["router"] in laptop.succeed("cat /sys/class/net/eth1/address")
        ask("set-network", "changed", network={**home, "router": "52:54:00:00:00:99"})
        anna = person(ANNA, {films: "write"})
        assert anna["state"] == "no_network", anna
        nothing_listens()
        assert ask("set-network", network=home)["state"] == "on"
        # Samba knows each word of its configuration.
        words = server.succeed("testparm -s /run/anima-sharing/smb.conf 2>&1")
        assert "nknown" not in words and "gnoring" not in words, words

    with subtest("a name and a password open the own folders, and nothing else does"):
        assert person(ZOE, {films: "read", photos: "write"})["state"] == "on"
        laptop.succeed("echo from-anna > /tmp/anna && echo from-zoe > /tmp/zoe")
        laptop.succeed(smb("Films", ANNA, "put /tmp/anna anna; mkdir season; put /tmp/anna season/one; get anna /tmp/back"))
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

    with subtest("each file belongs to the account of the folders"):
        server.succeed(f"test $(stat -c %a:%u:%g {path}/anna) = 660:60600:60600")
        server.succeed(f"test $(stat -c %a:%u:%g {path}/season) = 2770:60600:60600")
        server.succeed(f"test $(stat -c %a:%u:%g {path}/season/one) = 660:60600:60600")
        assert server.succeed("find /persist/folders -uid +60699 -uid -60732") == ""
        accounts = server.succeed("getent shadow | grep ^anima-person-").splitlines()
        assert len(accounts) == 32 and all(line.split(":")[1] == "!" for line in accounts), accounts
        server.succeed("test $(getent passwd | grep ^anima-person- | grep -c /nologin$) = 32")

    with subtest("only SMB 3, and nothing of a file can be read on the way"):
        for version in ("SMB3_00", "SMB3_11"):
            laptop.succeed(smb("Films", ANNA, "ls", more=f"--option='client max protocol={version}'"))
        for version in ("SMB2_10", "SMB2_02", "NT1"):
            laptop.fail(smb("Films", ANNA, "ls", more=f"--option='client min protocol={version}' --option='client max protocol={version}'"))
        marker = "nobody-may-read-this-line"
        laptop.succeed(f"yes {marker} | head -c 100000 > /tmp/marked")
        laptop.succeed("systemd-run --unit=tap tcpdump -i eth1 -U -s 0 -w /tmp/tap port 445 && sleep 2")
        # The client asks for no protection. The server gives it all the same.
        laptop.succeed(smb("Films", ANNA, "put /tmp/marked marked; get marked /tmp/marked2", more="--client-protection=off"))
        laptop.succeed("sleep 2 && systemctl stop tap && cmp /tmp/marked /tmp/marked2")
        # The head of an encrypted message is there, and the text is not.
        laptop.succeed("grep -aqP '\\xfdSMB' /tmp/tap")
        laptop.fail(f"grep -aq {marker} /tmp/tap")

    with subtest("nothing leads out of a folder"):
        point = folders(f"restore-point add {films}")["id"]
        server.succeed(
            f"ln -s /etc {path}/etc && ln -s /etc/passwd {path}/passwd",
            f"ln -s ../points/{point} {path}/point && ln -s {path}/season {path}/inside",
            f"mkdir {path}/.anima-bring-x && echo hidden > {path}/.anima-bring-x/file",
            f"chown -hR 60600:60600 {path}",
        )
        for command in ("get passwd /tmp/out", "ls etc/*", "get etc/hostname /tmp/out", "ls point/*", "ls inside/*",
                        f"ls ../points/{point}/*", "get ../../../anima-sharing/people.json /tmp/out",
                        "ls .anima-bring-x/*", "get .anima-bring-x/file /tmp/out", "get .ANIMA-bring-x/file /tmp/out",
                        "put /tmp/anna .anima-new", "mkdir .anima-new", "rename anna .anima-new", "rename .anima-bring-x seen"):
            laptop.fail(smb("Films", ANNA, command))
        assert ".anima" not in laptop.succeed(smb("Films", ANNA, "ls"))
        server.succeed(f"test -f {path}/anna && grep hidden {path}/.anima-bring-x/file")
        server.fail(f"ls -A {path} | grep anima-new")

    with subtest("the home network passes, and no other"):
        only_home()
        rules = server.succeed("nft list table inet anima_shares")
        assert "eth1" in rules and "eth2" not in rules, rules

    with subtest("each of the two checks holds alone"):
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

    with subtest("no table, no Samba"):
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

    with subtest("computers at home find the server, and others do not"):
        laptop.wait_until_succeeds(f"python3 ${look} {ROUTER}", timeout=60)
        stranger.fail(f"python3 ${look} {STRANGER}")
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

    everything = {films: "write", photos: "read"}
    grants = [{"id": folder, "right": right} for folder, right in everything.items()]

    with subtest("what is added ends no connection"):
        mounted(ANNA)
        ben = person(("Ben", "ben-has-a-password"), {photos: "read"})["id"]
        ask("set-folders", id=anna["id"], folders=grants)
        reads = int(laptop.succeed("cat /tmp/reads"))
        laptop.wait_until_succeeds(f"test $(cat /tmp/reads) -gt {reads + 20}", timeout=30)
        laptop.succeed(smb("Photos", ANNA, "ls zoe"))
        laptop.succeed(smb("Photos", ("Ben", "ben-has-a-password"), "ls zoe"))

    with subtest("a folder that is taken away ends an open connection"):
        ask("set-folders", id=anna["id"], folders=grants[1:])
        ended()
        laptop.fail(smb("Films", ANNA, "ls"))
        laptop.succeed(smb("Photos", ANNA, "ls"))
        ask("set-folders", id=anna["id"], folders=grants)

    with subtest("a folder in Removed ends an open connection, and comes back when it is put back"):
        mounted(ANNA)
        folders(f"remove {films} --confirm Films")
        ended()
        laptop.fail(smb("Films", ANNA, "ls"))
        folders(f"undelete {films}")
        laptop.succeed(smb("Films", ANNA, "ls anna"))
        copy = folders(f"restore-point restore {films} {point} --name Copy")["id"]
        laptop.fail(smb("Copy", ANNA, "ls"))

    with subtest("the share has the name of the folder, but never a name of Samba"):
        folders(f"rename {films} Cinema")
        laptop.fail(smb("Films", ANNA, "ls"))
        laptop.succeed(smb("Cinema", ANNA, "ls anna"))
        folders(f"rename {films} homes")
        for name in ("homes", "Cinema", "anima-person-01"):
            laptop.fail(smb(name, ANNA, "ls"))
        shown = {folder["id"]: folder["state"] for folder in ask("list")["folders"]}
        assert shown == {films: "bad_name", photos: "ready", copy: "ready"}, shown
        person(("Eve", "eve-has-a-password"), {films: "read"}, "bad_folder_name")
        folders(f"rename {films} Films")

    with subtest("a new password ends the old one"):
        mounted(ANNA)
        ask("set-password", id=anna["id"], password="another-password-1")
        ended()
        laptop.fail(smb("Films", ANNA, "ls"))
        ANNA = (ANNA[0], "another-password-1")
        laptop.succeed(smb("Films", ANNA, "ls"))

    with subtest("a strange network gets nothing, and the way home needs no person"):
        original = laptop.succeed("cat /sys/class/net/eth1/address").strip()
        def move(address):
            # Another router with the same address: the cable goes out, and in again.
            server.succeed("ip link set eth1 down")
            laptop.succeed(f"ip link set eth1 address {address}")
            server.succeed(f"ip link set eth1 up && ip route replace default via {ROUTER} dev eth1 metric 10")
            laptop.wait_until_succeeds(f"ping -c 1 -W 2 {HOME}", timeout=30)
        move("52:54:00:aa:bb:cc")
        state("away")
        nothing_listens()
        move(original)
        state("on")
        laptop.succeed(smb("Films", ANNA, "ls"))

    with subtest("a restart opens the same shares"):
        server.shutdown()
        boot()
        state("on")
        laptop.succeed(smb("Films", ANNA, "get anna /tmp/back"))
        laptop.fail(smb("Films", (ANNA[0], "correct-horse-4711"), "ls"))
        only_home()

    with subtest("a broker that is killed takes Samba with it, and both come back"):
        first = server.succeed("systemctl show -P MainPID anima-samba.service")
        server.succeed("systemctl kill --signal=KILL --kill-whom=main anima-sharing-broker.service")
        server.wait_until_succeeds(
            f"systemctl is-active anima-samba.service && test $(systemctl show -P MainPID anima-samba.service) != {first}",
            timeout=60)
        state("on")
        laptop.succeed(smb("Films", ANNA, "ls"))

    with subtest("a person who is removed has nothing left, and the next one inherits nothing"):
        mounted(ANNA)
        ask("remove-person", "not_confirmed", id=anna["id"], confirm="anna")
        ask("remove-person", id=anna["id"], confirm="Anna")
        ended()
        laptop.fail(smb("Films", ANNA, "ls"))
        eve = ("Eve", "eve-has-a-password")
        person(eve, {photos: "read"})
        # Eve has the account that Anna had.
        server.succeed("grep '^!anima-person-01 = \"Eve\"$' /run/anima-sharing/people")
        laptop.succeed(smb("Photos", eve, "ls"))
        laptop.fail(smb("Films", eve, "ls"))

    with subtest("no port is open after the last share"):
        for known in ask("list")["people"]:
            ask("set-folders", id=known["id"], folders=[])
        assert ask("list")["state"] == "off"
        nothing_listens()

    with subtest("no password is anywhere"):
        for password in (ANNA[1], ZOE[1], "correct-horse-4711"):
            server.fail(f"grep -rqF -- {password} /persist /run /tmp /var/log /var/lib/anima-samba")
            server.fail(f"journalctl --no-pager | grep -F -- {password}")
        assert "key" not in json.dumps(ask("list"))
        assert ben
  '';
}
