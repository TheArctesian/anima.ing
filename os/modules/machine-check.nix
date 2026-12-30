# The checks of this machine for the daemon of the image (AOS-048, K8 Section 4 `machineCheck`):
# each connection gets the output of the fixed command `anima-osd check --states`, which holds
# identifiers and states only, and no request crosses the socket.
{ config, lib, ... }:
let
  cfg = config.services.anima-os-control;
  readers = if config.users.groups ? anima-daemon then "anima-daemon" else "root";
in {
  config = lib.mkIf cfg.enable {
    systemd.sockets.anima-machine-check = {
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = "/run/anima-machine-check.sock";
        SocketMode = "0660";
        SocketGroup = readers;
        Accept = true;
        MaxConnections = 1;
        # No trigger limit, as for the status socket of the updater.
        TriggerLimitIntervalSec = "0";
      };
    };
    systemd.services."anima-machine-check@" = {
      description = "One read of the checks of this machine";
      serviceConfig = {
        ExecStart = "${cfg.package}/bin/anima-osd check --states";
        StandardInput = "null";
        StandardOutput = "socket";
        StandardError = "journal";
        RuntimeMaxSec = "60s";
        UMask = "0077";
        # No ProtectSystem: it would show each disk as read-only, which the disk check reports.
        NoNewPrivileges = true;
        ProtectHome = true;
        RestrictAddressFamilies = [ "AF_UNIX" ];
      };
    };
  };
}
