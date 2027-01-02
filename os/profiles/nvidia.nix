# NVIDIA GPUs (PCI vendor 0x10de): the firmware of nouveau and nova, with GSP. The proprietary
# driver is not in a profile (AOS-050).
{ pkgs, ... }: {
  anima.hardwareProfiles = [ "nvidia" ];
  hardware.firmware = [ (import ./firmware.nix { inherit pkgs; name = "nvidia"; trees = [ "nvidia" ]; }) ];
}
