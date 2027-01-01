# Does a system on two mirrored drives start by itself when either drive is gone? An experiment for
# OS3-R41: start.nix is not a part of the product. The disks are real installations with a loader,
# a kernel and an initrd, and each start has new firmware settings.
{ pkgs, ... }:
let
  system = (import (pkgs.path + "/nixos/lib/eval-config.nix") {
    system = pkgs.stdenv.hostPlatform.system;
    modules = [ (pkgs.path + "/nixos/modules/testing/test-instrumentation.nix") ./two-drives/start.nix {
      system.stateVersion = "26.05";
      networking.hostName = "anima";
      networking.useDHCP = false;
      boot.loader.systemd-boot.enable = true;
      boot.loader.efi.canTouchEfiVariables = false;
      boot.initrd.availableKernelModules = [ "virtio_pci" "virtio_blk" "virtio_console" ];
      environment.systemPackages = with pkgs; [ btrfs-progs dosfstools parted util-linux ];
      documentation.enable = false;
    } ];
  }).config;
  image = import ./image.nix {
    inherit pkgs;
    systemA = system.system.build.toplevel; systemB = system.system.build.toplevel;
    paramsA = system.boot.kernelParams; paramsB = system.boot.kernelParams;
  };
in pkgs.testers.runNixOSTest {
  name = "anima-os-two-drives";
  nodes = { };
  # About 35 starts, and seven of them wait a minute for a drive that does not come.
  globalTimeout = 7200;
  testScript = ''
    IMAGE = "${image}/anima.qcow2"
    QEMU = "${pkgs.qemu_test}/bin/qemu-system-x86_64"
    QEMU_IMG = "${pkgs.qemu_test}/bin/qemu-img"
    FIRMWARE = "${pkgs.OVMF.firmware}"
    VARIABLES = "${pkgs.OVMF.variables}"
  '' + builtins.readFile ./two-drives/check.py;
}
