# NVIDIA GPUs (PCI vendor 0x10de): NVIDIA's driver with its open kernel modules (operator,
# 2026-12-31). It drives Turing (GTX 16, RTX 20) and newer; nouveau drives an older GPU. Each start
# chooses between them (os/modules/display-choice.nix).
{ config, lib, pkgs, ... }: {
  anima.hardwareProfiles = [ "nvidia" ];
  hardware.firmware = [ (import ./firmware.nix { inherit pkgs; name = "nvidia"; trees = [ "nvidia" ]; }) ];
  # The user-space part is not free software; NVIDIA permits its redistribution.
  nixpkgs.config.allowUnfreePredicate = package: lib.hasPrefix "nvidia-" (lib.getName package);
  # This name is what turns the driver on in NixOS.
  services.xserver.videoDrivers = [ "nvidia" ];
  hardware.nvidia = {
    open = true;
    modesetting.enable = true;
    nvidiaSettings = false;
    package = config.boot.kernelPackages.nvidiaPackages.stable;
  };
}
