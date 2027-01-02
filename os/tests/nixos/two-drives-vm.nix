# Does the product start by itself on two mirrored drives when either drive is gone (OS3-R41,
# OS3-R42)? The disks are real installations with a loader, a kernel and an initrd, with the start
# rule and the updater of the product, and each start has new firmware settings.
{ pkgs, workspaceRoot }:
let
  system = modules: (import (pkgs.path + "/nixos/lib/eval-config.nix") {
    system = pkgs.stdenv.hostPlatform.system;
    modules = [ (pkgs.path + "/nixos/modules/testing/test-instrumentation.nix") {
      system.stateVersion = "26.05";
      networking.hostName = "anima";
      networking.useDHCP = false;
      boot.loader.systemd-boot.enable = true;
      boot.loader.efi.canTouchEfiVariables = false;
      boot.initrd.systemd.enable = true;
      boot.initrd.availableKernelModules = [ "virtio_pci" "virtio_blk" "virtio_console" ];
      environment.systemPackages = with pkgs; [ btrfs-progs dosfstools parted util-linux ];
      documentation.enable = false;
    } ] ++ modules;
  }).config;
  sleep = "${pkgs.coreutils}/bin/sleep";
  product = system [ ../../modules/start-drives.nix ../../modules/updates.nix {
    # A drive that keeps udev busy for longer than the start rule waits for it.
    boot.initrd.systemd.storePaths = [ sleep ];
    boot.initrd.services.udev.rules = ''
      ACTION=="add", SUBSYSTEM=="block", ENV{DEVTYPE}=="disk", ATTR{serial}=="DRIVE-SLOW", PROGRAM="${sleep} 45"
    '';
    _module.args = { inherit workspaceRoot; };
    services.anima-os-updates.automatic = false;
  } ];
  # The layout of each installation from before the start rule.
  byLabel = system [ {
    fileSystems = builtins.listToAttrs (map (name: {
      name = if name == "root" then "/" else "/${name}";
      value = { device = "/dev/disk/by-label/ANIMA_OS"; fsType = "btrfs"; options = [ "subvol=@${name}" "compress=zstd" ]; };
    }) [ "root" "nix" "var" "persist" ]) // {
      "/boot" = { device = "/dev/disk/by-label/ANIMA_EFI"; fsType = "vfat"; options = [ "umask=0077" ]; };
    };
  } ];
  image = import ./image.nix {
    inherit pkgs;
    systemA = product.system.build.toplevel; systemB = byLabel.system.build.toplevel;
    paramsA = product.boot.kernelParams; paramsB = byLabel.boot.kernelParams;
    systemLabel = "ANIMA_OS"; bootLabel = "ANIMA_EFI";
  };
  # Options for QEMU to start the product with no loader.
  top = product.system.build.toplevel;
  direct = "-kernel ${top}/kernel -initrd ${top}/initrd -append "
    + pkgs.lib.escapeShellArg "init=${top}/init ${toString product.boot.kernelParams}";
in pkgs.testers.runNixOSTest {
  name = "anima-os-two-drives";
  nodes = { };
  # About 65 starts, and 14 of them wait a minute for a drive that does not come.
  globalTimeout = 11000;
  testScript = ''
    IMAGE = "${image}/anima.qcow2"
    QEMU = "${pkgs.qemu_test}/bin/qemu-system-x86_64"
    QEMU_IMG = "${pkgs.qemu_test}/bin/qemu-img"
    FIRMWARE = "${pkgs.OVMF.firmware}"
    VARIABLES = "${pkgs.OVMF.variables}"
    DIRECT = ${builtins.toJSON direct}
  '' + builtins.readFile ./two-drives/check.py + builtins.readFile ./two-drives/check-product.py
    + builtins.readFile ./two-drives/check-doubt.py;
}
