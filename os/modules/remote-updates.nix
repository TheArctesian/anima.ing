{ lib, updater }: {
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
    };
  };
  systemd.services = {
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
