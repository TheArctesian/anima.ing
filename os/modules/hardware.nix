# The hardware that Anima OS supports: x86-64 PCs (operator decision, 2026-12-08). The firmware
# keeps the CPU microcode, the common wired, Wi-Fi and Bluetooth adapters and the GPUs of AMD,
# Intel and NVIDIA. It leaves out the trees of server adapters, network switches and ARM boards.
{ lib, pkgs, ... }:
let
  # Each entry is a folder of linux-firmware 20261019 (checked against the pinned package).
  # mrvl keeps its Wi-Fi files (Surface laptops); only the Prestera switch tree goes.
  serverAndBoardTrees = [
    "qcom" "mellanox" "mrvl/prestera" "netronome" "dpaa2" "liquidio" "ti-connectivity" "ti-keystone"
    "qed" "cxgb3" "cxgb4" "bnx2x" "vxge" "cavium" "qlogic" "ixp4xx"
    "nvidia/tegra*" "amlogic" "meson" "arm" "powervr" "rockchip" "imx" "cnm" "amphion"
  ];
  # The compressed tree from the binary cache, without the folders above. Its links are relative,
  # so a link into a removed folder dangles and is removed with it.
  pcFirmware = pkgs.runCommand "${pkgs.linux-firmware.name}-pc-zstd" {
    allowedReferences = [ ];
    passthru.compressFirmware = false;
  } ''
    cp -a ${pkgs.compressFirmwareZstd pkgs.linux-firmware}/. $out
    chmod -R u+w $out
    cd $out/lib/firmware
    rm -rf ${toString serverAndBoardTrees}
    find . -xtype l -delete
  '';
in {
  # The live ISO profile (all-hardware.nix) turns the whole set on.
  hardware.enableRedistributableFirmware = lib.mkForce false;
  hardware.wirelessRegulatoryDatabase = true;
  hardware.firmware = with pkgs; [ pcFirmware ipw2200-firmware rtl8192su-firmware rtl8761b-firmware zd1211fw ];
  hardware.cpu.amd.updateMicrocode = true;
  hardware.cpu.intel.updateMicrocode = true;
  environment.systemPackages = with pkgs; [ pciutils usbutils iw ethtool ];
}
