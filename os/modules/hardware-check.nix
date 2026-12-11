# The hardware check at each start (AOS-050): it compares the GPUs with the hardware profiles of
# this system and writes the report, with its warnings of AOS-048, to /run/anima-hardware/check.json.
# A change of system follows the approval of AOS-010; this check never changes the system.
{ pkgs, workspaceRoot ? ../.., ... }:
let
  package = import ../packages/hardware-package.nix { inherit pkgs workspaceRoot; };
in {
  environment.systemPackages = [ package ];
  systemd.services.anima-hardware-check = {
    description = "Compare the GPUs with the hardware profiles of this system";
    wantedBy = [ "multi-user.target" ];
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = "${package}/bin/anima-os-hardware check";
      StandardOutput = "file:/run/anima-hardware/check.json";
      RuntimeDirectory = "anima-hardware";
      RuntimeDirectoryPreserve = true;
      RuntimeDirectoryMode = "0755";
      DynamicUser = true;
      ProtectSystem = "strict";
      ProtectHome = true;
      PrivateNetwork = true;
      NoNewPrivileges = true;
      CapabilityBoundingSet = "";
    };
  };
}
