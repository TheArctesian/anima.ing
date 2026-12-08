{ pkgs, workspaceRoot, ... }:
let
  storage = import ../packages/storage-package.nix { inherit pkgs workspaceRoot; };
in {
  environment.systemPackages = [ storage ];
  systemd.services.anima-data-volumes = {
    description = "Mount recorded AnimaOS data volumes";
    wantedBy = [ "multi-user.target" ];
    # Docker binds data volumes into containers. It starts only after each recorded volume is
    # mounted, so that a late or absent disk never lets a container write to the empty mount
    # directory on the system disk (OS3-R16). The command waits at most 90 s for a late disk.
    requiredBy = [ "docker.service" ];
    before = [ "docker.service" ];
    after = [ "local-fs.target" "systemd-udevd.service" ];
    unitConfig.RequiresMountsFor = "/persist";
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      TimeoutStartSec = "5min";
      ExecStart = "${storage}/bin/anima-os-storage";
    };
  };
}
