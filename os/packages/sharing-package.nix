{ pkgs, workspaceRoot ? ../.. }:
let
  binary = import ./rust-package.nix {
    inherit pkgs workspaceRoot;
    name = "anima-os-sharing";
    workspaceDependencies = [ "md4" "serde" "serde_json" "tempfile" "thiserror" "tokio" "uuid" "zeroize" ];
  };
in pkgs.writeShellApplication {
  name = "anima-os-sharing";
  runtimeInputs = [ pkgs.coreutils pkgs.iproute2 pkgs.iputils pkgs.nftables pkgs.systemd ];
  text = ''
    exec ${binary}/bin/anima-os-sharing "$@"
  '';
}
