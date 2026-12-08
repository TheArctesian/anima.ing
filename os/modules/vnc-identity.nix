{ lib, pkgs, ... }:
let
  identity = pkgs.writeShellApplication {
    name = "anima-vnc-identity";
    runtimeInputs = [ pkgs.openssl pkgs.coreutils pkgs.util-linux ];
    text = builtins.readFile ./vnc-identity.sh;
  };
  confine = import ./confinement.nix { inherit lib; };
in {
  systemd.tmpfiles.rules = [ "d /persist/vnc 0700 root root -" ];
  systemd.services.anima-vnc-identity = {
    description = "Persistent private VNC server identity";
    after = [ "systemd-tmpfiles-setup.service" ];
    unitConfig.RequiresMountsFor = "/persist";
    # The identity is root-owned in a root-owned folder, so no capability is needed.
    serviceConfig = confine { writable = [ "/persist/vnc" ]; } // {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = "${identity}/bin/anima-vnc-identity";
    };
  };
}
