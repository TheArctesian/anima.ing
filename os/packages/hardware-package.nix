{ pkgs, workspaceRoot }:
import ./rust-package.nix {
  inherit pkgs workspaceRoot;
  name = "anima-os-hardware";
  workspaceDependencies = [ "clap" "serde_json" "thiserror" "tempfile" ];
}
