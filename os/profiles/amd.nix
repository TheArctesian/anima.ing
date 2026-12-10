# AMD GPUs (PCI vendor 0x1002): the amdgpu and radeon firmware. Mesa in the base image has the
# drivers, VA-API and Vulkan (AOS-050).
{ pkgs, ... }: {
  anima.hardwareProfiles = [ "amd" ];
  hardware.firmware = [ (import ./firmware.nix { inherit pkgs; name = "amd"; trees = [ "amdgpu" "radeon" ]; }) ];
}
