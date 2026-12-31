# NVIDIA GPUs (PCI vendor 0x10de): NVIDIA's driver with its open kernel modules (operator,
# 2026-12-31). It drives Turing (GTX 16, RTX 20) and newer. It turns nouveau off, so an older GPU
# has only the picture of the firmware, with no acceleration.
{ config, lib, pkgs, ... }: {
  anima.hardwareProfiles = [ "nvidia" ];
  hardware.firmware = [ (import ./firmware.nix { inherit pkgs; name = "nvidia"; trees = [ "nvidia" ]; }) ];
  # The user-space part is not free software; NVIDIA permits its redistribution.
  nixpkgs.config.allowUnfreePredicate = package: lib.hasPrefix "nvidia-" (lib.getName package);
  # X takes the first driver that finds a screen: the other two serve an older NVIDIA GPU and the
  # GPU of a different vendor. The name "nvidia" is also what turns the driver on in NixOS.
  services.xserver.videoDrivers = [ "nvidia" "modesetting" "fbdev" ];
  hardware.nvidia = {
    open = true;
    modesetting.enable = true;
    nvidiaSettings = false;
    package = config.boot.kernelPackages.nvidiaPackages.stable;
  };
}
