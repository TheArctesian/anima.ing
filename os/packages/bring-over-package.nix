{ pkgs, workspaceRoot ? ../.. }:
let
  folders = import ./folders-package.nix { inherit pkgs workspaceRoot; };
  binary = import ./rust-package.nix {
    inherit pkgs workspaceRoot;
    name = "anima-os-bring-over";
    workspaceDependencies = [ "serde" "serde_json" "sha2" "tempfile" "thiserror" "tokio" "uuid" "zeroize" ];
  };
in pkgs.writeShellApplication {
  name = "anima-os-bring-over";
  # samba is only the client that lists the shares of an old server.
  runtimeInputs = [ folders pkgs.coreutils pkgs.samba pkgs.systemd pkgs.util-linux ];
  text = ''
    exec ${binary}/bin/anima-os-bring-over "$@"
  '';
}
