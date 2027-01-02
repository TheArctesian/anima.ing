# Existing isolated controller tests; no artifact signing or publication.
let
  workspaceRoot = ./..;
  flake = builtins.getFlake ("path:" + toString ./.);
  pkgs = import flake.inputs.nixpkgs { system = builtins.currentSystem; };
in (import ./tests/nixos/control-build.nix) // {
  applications = import ./packages/applications-package.nix { inherit pkgs workspaceRoot; };
  execution = import ./packages/execution-package.nix { inherit pkgs workspaceRoot; };
  maintenance = import ./packages/maintenance-package.nix { inherit pkgs workspaceRoot; };
  storage = import ./packages/storage-package.nix { inherit pkgs workspaceRoot; };
  display = import ./tests/nixos/display-vm.nix { inherit pkgs workspaceRoot; };
  drives = import ./tests/nixos/drives-vm.nix { inherit pkgs workspaceRoot; };
  folders = import ./tests/nixos/folders-vm.nix { inherit pkgs workspaceRoot; };
  dailyPoints = import ./tests/nixos/daily-points-vm.nix { inherit pkgs workspaceRoot; };
  backup = import ./tests/nixos/backup-vm.nix { inherit pkgs workspaceRoot; };
  bringOver = import ./tests/nixos/bring-over-vm.nix { inherit pkgs workspaceRoot; };
  sharing = import ./tests/nixos/sharing-vm.nix { inherit pkgs workspaceRoot; };
  twoDrives = import ./tests/nixos/two-drives-vm.nix { inherit pkgs workspaceRoot; };
  twoDrivesTurnOn = import ./tests/nixos/two-drives-job-vm.nix { inherit pkgs workspaceRoot; part = "turn-on"; };
  twoDrivesRepair = import ./tests/nixos/two-drives-job-vm.nix { inherit pkgs workspaceRoot; part = "repair"; };
  install = import ./tests/nixos/installer-vm.nix { inherit pkgs workspaceRoot; };
  update = import ./tests/nixos/update-rust-vm.nix { inherit pkgs workspaceRoot; };
  boot = import ./tests/nixos/update-boot-vm.nix { inherit pkgs workspaceRoot; };
}
