# People who open shared folders on the home network over SMB 3 (OS3-R38). Samba and the two programs
# that announce it run only while a folder is shared with somebody and the server is at home:
# anima-os-sharing starts and ends them. The ports have two checks: the firewall of NixOS below,
# and the table `inet anima_shares`, which that program loads.
{ config, lib, pkgs, workspaceRoot, ... }:
let
  sharing = import ../packages/sharing-package.nix { inherit pkgs workspaceRoot; };
  confine = import ./confinement.nix { inherit lib; };
  people = lib.genList (number: {
    name = "anima-person-${lib.fixedWidthNumber 2 (number + 1)}";
    # FIRST_ACCOUNT and SLOTS in anima-os-sharing.
    uid = 60700 + number;
  }) 32;
  private = [ "10.0.0.0/8" "172.16.0.0/12" "192.168.0.0/16" "fc00::/7" "fe80::/10" ];
  # What Samba and its announcers have in common: they end with the unit that they stand on.
  network = { on, description }: {
    inherit description;
    bindsTo = [ on ];
    after = [ on ];
  };
  atHome = {
    IPAddressDeny = "any";
    PrivateDevices = true;
    ProtectClock = true;
    RestrictNamespaces = true;
    MemoryDenyWriteExecute = true;
    SystemCallFilter = [ "@system-service" ];
    SystemCallErrorNumber = "EPERM";
    # Each program reads other secrets of the server neither by a fault nor for a stranger.
    InaccessiblePaths = [ "-/var/lib/anima-link" "-/var/lib/anima-daemon" "-/var/lib/docker" ];
  };
in {
  assertions = [ {
    assertion = config.networking.firewall.enable && !config.networking.nftables.enable;
    message = "Sharing on the home network needs the firewall of NixOS, with iptables: its rules are below.";
  } ];
  environment.systemPackages = [ sharing ];

  # The root of the system is read-only, so the accounts are there from the start. They own no file
  # and run no program: Samba proves who a person is, and works on files as anima-files. No password
  # fits, there is no shell, and SSH, RDP and VNC take only the owner.
  users.groups.anima-people.gid = 60700;
  users.users = lib.listToAttrs (map (person: lib.nameValuePair person.name {
    inherit (person) uid;
    description = "A person of the shared folders";
    isSystemUser = true;
    group = "anima-people";
    hashedPassword = "!";
    home = "/var/empty";
    shell = "${pkgs.shadow}/bin/nologin";
  }) people) // {
    avahi = { isSystemUser = true; group = "avahi"; home = "/var/empty"; };
  };
  users.groups.avahi = { };

  systemd.tmpfiles.rules = [
    "d /persist/anima-sharing 0700 root root -"
    "d /run/avahi-daemon 0755 avahi avahi -"
  ];

  # The first check: only private addresses, and never a network of containers, agents or a tunnel.
  # The second one knows which card is the home network. Without a share nothing listens here, and
  # the second one drops all.
  networking.firewall.extraCommands = ''
    for card in docker+ br-+ veth+ anaw+ podman+ wg+ tun+ tailscale+; do
      ip46tables -A nixos-fw -i "$card" -p tcp -m multiport --dports 445,5357 -j DROP
      ip46tables -A nixos-fw -i "$card" -p udp -m multiport --dports 3702,5353 -j DROP
    done
    for network in 10.0.0.0/8 172.16.0.0/12 192.168.0.0/16; do
      iptables -A nixos-fw -s "$network" -p tcp -m multiport --dports 445,5357 -j nixos-fw-accept
      iptables -A nixos-fw -s "$network" -p udp -m multiport --dports 3702,5353 -j nixos-fw-accept
    done
    ${lib.optionalString config.networking.enableIPv6 ''
      for network in fc00::/7 fe80::/10; do
        ip6tables -A nixos-fw -s "$network" -p tcp -m multiport --dports 445,5357 -j nixos-fw-accept
        ip6tables -A nixos-fw -s "$network" -p udp -m multiport --dports 3702,5353 -j nixos-fw-accept
      done
    ''}
  '';

  systemd.services.anima-sharing-broker = {
    description = "People and shared folders on the home network";
    wantedBy = [ "multi-user.target" ];
    after = [ "anima-folders-broker.service" "firewall.service" "systemd-tmpfiles-setup.service" ];
    unitConfig.RequiresMountsFor = "/persist";
    serviceConfig = confine {
      writable = [ "/persist/anima-sharing" ];
      # The table of the gate, and the question to the router.
      capabilities = [ "CAP_NET_ADMIN" "CAP_NET_RAW" ];
      addressFamilies = [ "AF_UNIX" "AF_NETLINK" "AF_PACKET" "AF_INET" ];
    } // {
      ExecStart = "${sharing}/bin/anima-os-sharing broker";
      # Ready when its socket is open. Samba starts only after that.
      Type = "notify";
      # The files of Samba, with the keys of the passwords. They go when this unit ends.
      RuntimeDirectory = "anima-sharing";
      RuntimeDirectoryMode = "0700";
      Restart = "always";
      RestartSec = 2;
      MemoryMax = "128M";
      TasksMax = 32;
    };
  };

  # Only anima-os-sharing starts it.
  systemd.services.anima-samba = network {
    on = "anima-sharing-broker.service";
    description = "Shared folders over SMB 3 on the home network";
  } // {
    wants = [ "anima-sharing-apple.service" "anima-sharing-windows.service" ];
    unitConfig = {
      RequiresMountsFor = "/persist/folders";
      # The program tries again while the server is at home, however often it failed.
      StartLimitIntervalSec = 0;
    };
    serviceConfig = confine {
      writable = [ "/persist/folders" ];
      # Become the files account for each person, and listen at port 445. Without the right to pass
      # the modes of files, a fault in Samba reaches what anima-files and root own.
      capabilities = [ "CAP_SETUID" "CAP_SETGID" "CAP_NET_BIND_SERVICE" ];
      addressFamilies = [ "AF_UNIX" "AF_INET" "AF_INET6" "AF_NETLINK" ];
    } // atHome // {
      # No table, no Samba. "+": Samba itself may not read the table.
      ExecStartPre = "+${sharing}/bin/anima-os-sharing require-gate";
      ExecStart = "${pkgs.samba}/sbin/smbd --foreground --no-process-group --debug-stdout --configfile=/run/anima-sharing/smb.conf";
      ExecReload = "${pkgs.coreutils}/bin/kill -HUP $MAINPID";
      Type = "notify";
      # A change that takes access away waits for this.
      TimeoutStopSec = 5;
      IPAddressAllow = private;
      # Of /persist it sees only the folders: not the people, the records and the applications.
      TemporaryFileSystem = "/persist:ro";
      BindPaths = "/persist/folders";
      StateDirectory = "anima-samba";
      StateDirectoryMode = "0700";
      RuntimeDirectory = "anima-samba";
      RuntimeDirectoryMode = "0755";
      # The folders in a shared folder have the set-group-ID bit.
      RestrictSUIDSGID = false;
      LimitNOFILE = 16384;
      MemoryHigh = "1G";
      TasksMax = 512;
    };
  };

  # Windows looks for servers with WS-Discovery.
  systemd.services.anima-sharing-windows = network {
    on = "anima-samba.service";
    description = "Show this server to Windows computers at home";
  } // {
    serviceConfig = confine {
      addressFamilies = [ "AF_UNIX" "AF_INET" "AF_INET6" "AF_NETLINK" ];
      unprivileged = true;
    } // atHome // {
      DynamicUser = true;
      EnvironmentFile = "/run/anima-sharing/wsdd.env";
      ExecStart = "${pkgs.wsdd}/bin/wsdd --shortlog --workgroup WORKGROUP --interface \${INTERFACE}";
      IPAddressAllow = private ++ [ "multicast" ];
      Restart = "on-failure";
      RestartSec = 10;
      MemoryMax = "128M";
      TasksMax = 16;
    };
  };

  # Apple and Linux computers look for servers with mDNS.
  environment.etc."avahi/services/anima-smb.service".text = ''
    <?xml version="1.0" standalone='no'?>
    <!DOCTYPE service-group SYSTEM "avahi-service.dtd">
    <service-group>
      <name replace-wildcards="yes">%h</name>
      <service><type>_smb._tcp</type><port>445</port></service>
      <service><type>_device-info._tcp</type><port>0</port><txt-record>model=MacSamba</txt-record></service>
    </service-group>
  '';
  systemd.services.anima-sharing-apple = network {
    on = "anima-samba.service";
    description = "Show this server to Apple and Linux computers at home";
  } // {
    serviceConfig = confine {
      writable = [ "/run/avahi-daemon" ];
      # It becomes the account avahi and closes itself in a directory (avahi-daemon/caps.c).
      capabilities = [ "CAP_SETUID" "CAP_SETGID" "CAP_SYS_CHROOT" ];
      addressFamilies = [ "AF_UNIX" "AF_INET" "AF_INET6" "AF_NETLINK" ];
    } // atHome // {
      ExecStart = "${pkgs.avahi}/sbin/avahi-daemon --file=/run/anima-sharing/avahi.conf";
      SystemCallFilter = [ "@system-service" "chroot" ];
      IPAddressAllow = private ++ [ "multicast" ];
      Restart = "on-failure";
      RestartSec = 10;
      MemoryMax = "64M";
      TasksMax = 16;
    };
  };
}
