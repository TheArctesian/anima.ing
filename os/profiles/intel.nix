# Intel GPUs (PCI vendor 0x8086): the i915 and xe firmware (GuC, HuC, DMC) and the VA-API driver
# for Broadwell and later (AOS-050).
{ pkgs, ... }: {
  anima.hardwareProfiles = [ "intel" ];
  hardware.firmware = [ (import ./firmware.nix { inherit pkgs; name = "intel"; trees = [ "i915" "xe" ]; }) ];
  hardware.graphics.extraPackages = [ pkgs.intel-media-driver ];
}
