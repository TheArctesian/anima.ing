{ pkgs, workspaceRoot }:
import ./rust-package.nix {
  inherit pkgs workspaceRoot;
  name = "anima-os-hardware";
  workspaceDependencies = [ "clap" "serde_json" "thiserror" "tempfile" ];
  # The tests compare the profile list with the NixOS profile modules.
  extraSourceCommands = ''
    mkdir -p $out/os/profiles
    cp ${workspaceRoot + "/os/profiles"}/*.nix $out/os/profiles/
  '';
}
