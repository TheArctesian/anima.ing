# The hardware that Anima OS supports: x86-64 PCs (operator decision, 2026-12-08). The firmware
# keeps the CPU microcode and the common wired, Wi-Fi and Bluetooth adapters. It leaves out the
# trees of server adapters, network switches and ARM boards. The firmware of each GPU vendor is in
# its hardware profile (`os/profiles/`, AOS-050); a system has only the profiles of its set.
{ config, lib, pkgs, ... }:
let
  # Each entry is a folder of linux-firmware 20261019 (checked against the pinned package).
  # mrvl keeps its Wi-Fi files (Surface laptops); only the Prestera switch tree goes.
  serverAndBoardTrees = [
    "qcom" "mellanox" "mrvl/prestera" "netronome" "dpaa2" "liquidio" "ti-connectivity" "ti-keystone"
    "qed" "cxgb3" "cxgb4" "bnx2x" "vxge" "cavium" "qlogic" "ixp4xx"
    "amlogic" "meson" "arm" "powervr" "rockchip" "imx" "cnm" "amphion"
  ];
  # The trees of the hardware profiles.
  gpuTrees = [ "amdgpu" "radeon" "i915" "xe" "nvidia" ];
  profiles = import ../profiles { inherit lib; };
  # The compressed tree from the binary cache, without the folders above. Its links are relative,
  # so a link into a removed folder dangles and is removed with it.
  pcFirmware = pkgs.runCommand "${pkgs.linux-firmware.name}-pc-zstd" {
    allowedReferences = [ ];
    passthru.compressFirmware = false;
  } ''
    cp -a ${pkgs.compressFirmwareZstd pkgs.linux-firmware}/. $out
    chmod -R u+w $out
    cd $out/lib/firmware
    rm -rf ${toString (serverAndBoardTrees ++ gpuTrees)}
    find . -xtype l -delete
  '';
in {
  options.anima.hardwareProfiles = lib.mkOption {
    type = lib.types.listOf (lib.types.enum profiles.names);
    default = [ ];
    description = "The hardware profiles of this system; each profile module adds its own name.";
  };
  # The set of this system, which the start check and the updater read.
  config.environment.etc."anima-hardware-profiles".text =
    profiles.setName (builtins.filter (name: builtins.elem name config.anima.hardwareProfiles) profiles.names) + "\n";
  # The live ISO profile (all-hardware.nix) turns the whole set on.
  config.hardware.enableRedistributableFirmware = lib.mkForce false;
  config.hardware.wirelessRegulatoryDatabase = true;
  config.hardware.firmware = with pkgs; [ pcFirmware ipw2200-firmware rtl8192su-firmware rtl8761b-firmware zd1211fw ];
  config.hardware.cpu.amd.updateMicrocode = true;
  config.hardware.cpu.intel.updateMicrocode = true;
  config.environment.systemPackages = with pkgs; [ pciutils usbutils iw ethtool ];
}
