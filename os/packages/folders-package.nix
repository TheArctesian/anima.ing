{ pkgs, workspaceRoot ? ../.. }:
let
  binary = import ./rust-package.nix {
    inherit pkgs workspaceRoot;
    name = "anima-os-folders";
    workspaceDependencies = [ "serde" "serde_json" "thiserror" "uuid" "tokio" "tempfile" ];
  };
in pkgs.writeShellApplication {
  name = "anima-os-folders";
  runtimeInputs = [ pkgs.acl pkgs.btrfs-progs pkgs.coreutils pkgs.systemd ];
  text = ''
    exec ${binary}/bin/anima-os-folders "$@"
  '';
}
