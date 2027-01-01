{ pkgs, workspaceRoot }:
let
  binary = import ./rust-package.nix {
    inherit pkgs workspaceRoot;
    name = "anima-os-storage";
    workspaceDependencies = [ "serde" "serde_json" "thiserror" "uuid" "chrono" "sha2" "tokio" "tempfile" ];
  };
in pkgs.writeShellApplication {
  name = "anima-os-storage";
  runtimeInputs = [ pkgs.coreutils pkgs.util-linux pkgs.btrfs-progs pkgs.smartmontools pkgs.docker-client pkgs.dosfstools pkgs.systemd ];
  text = ''
    exec ${binary}/bin/anima-os-storage "$@"
  '';
}
