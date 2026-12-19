{ lib, updater, statusGroup }: {
  security.sudo.extraRules = [{
    users = [ "admin" ];
    commands = (map (action: {
      command = "/run/current-system/sw/bin/anima-os-update remote-${action}";
      options = [ "NOPASSWD" ];
    }) [ "status" "check" "download" ]) ++ (map (action: {
      command = "/run/current-system/sw/bin/anima-os-update ^remote-${action} --review [a-f0-9]{64}$";
      options = [ "NOPASSWD" ];
    }) [ "activate" "rollback" ]);
  }];
  # Only the appliance link service receives this supplemental group.
  users.groups.anima-update-link = {};
  systemd.sockets.anima-update-link = {
    wantedBy = [ "sockets.target" ];
    socketConfig = {
      ListenStream = "/run/anima-update-link.sock";
      SocketMode = "0660";
      SocketGroup = "anima-update-link";
      Accept = true;
      MaxConnections = 4;
      # No trigger limit: above 200 starts in 2 s systemd fails the socket (trigger-limit-hit)
      # until a restart, so one member of the group could stop it. MaxConnections bounds the work.
      TriggerLimitIntervalSec = "0";
    };
  };
  # The status for the daemon of the image (R-905, K8 Section 4 `osUpdate`): each connection
  # gets the output of the fixed command `remote-status`, and no request crosses the socket.
  systemd.sockets.anima-update-status = {
    wantedBy = [ "sockets.target" ];
    socketConfig = {
      ListenStream = "/run/anima-update-status.sock";
      SocketMode = "0660";
      SocketGroup = statusGroup;
      Accept = true;
      MaxConnections = 2;
      # No trigger limit, as for the link socket above.
      TriggerLimitIntervalSec = "0";
    };
  };
  systemd.services = {
    "anima-update-status@" = {
      description = "One read of the Anima OS update status";
      serviceConfig = {
        ExecStart = "${updater}/bin/anima-os-update remote-status";
        StandardInput = "null";
        StandardOutput = "socket";
        StandardError = "journal";
        RuntimeMaxSec = "30s";
        UMask = "0077";
        NoNewPrivileges = true;
        ProtectHome = true;
        RestrictAddressFamilies = [ "AF_UNIX" ];
      };
    };
    "anima-update-link@" = {
      description = "One private Anima OS update request";
      serviceConfig = {
        ExecStart = "${updater}/bin/anima-os-update remote-link";
        StandardInput = "socket";
        StandardOutput = "socket";
        StandardError = "journal";
        RuntimeMaxSec = "30s";
        UMask = "0077";
        NoNewPrivileges = true;
        ProtectHome = true;
        RestrictAddressFamilies = [ "AF_UNIX" ];
      };
    };
  } // lib.genAttrs
    (map (action: "anima-update-remote-${action}") [ "check" "download" "activate@" "rollback@" ])
    (name: let
      reviewed = lib.hasSuffix "@" name;
      action = lib.removeSuffix "@" (lib.removePrefix "anima-update-remote-" name);
      needsNetwork = builtins.elem action [ "check" "download" ];
    in {
      description = "Owner-requested remote Anima OS update";
      wants = lib.optional needsNetwork "network-online.target";
      after = lib.optional needsNetwork "network-online.target";
      serviceConfig = {
        Type = "oneshot";
        ExecStart = "${updater}/bin/anima-os-update remote-${action}-run"
          + lib.optionalString reviewed " --review %i";
        TimeoutStartSec = "2h";
        UMask = "0077";
      };
    });
}
