# Does the job of two-drive protection (OS3-R42) end well from every place where it can stop? The
# computers start from a real loader and use the units of the product.
#
# Two tests that can run at the same time: "turn-on" and "repair".
{ pkgs, workspaceRoot, part ? "turn-on" }:
assert builtins.elem part [ "turn-on" "repair" ];
let
  storage = import ../../packages/storage-package.nix { inherit pkgs workspaceRoot; };
  session = import ../../packages/session-package.nix { inherit pkgs workspaceRoot; };
  # No container runs. A restart asks for them.
  docker = pkgs.writeShellScriptBin "docker" "exit 0";
  inherit (pkgs) lib;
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
      environment.systemPackages = [ storage pkgs.btrfs-progs pkgs.util-linux ];
      documentation.enable = false;
    } ] ++ modules;
  }).config;
  product = system [ ../../modules/start-drives.nix ../../modules/drives.nix ../../modules/updates.nix {
    _module.args = { inherit workspaceRoot; };
    services.anima-os-updates.automatic = false;
    # For a restart as the console asks for it, in "repair".
    environment.systemPackages = lib.optionals (part == "repair") [ session docker ];
    systemd.tmpfiles.rules = [
      "d /persist/anima-admission/reservations 0700 root root -"
      "d /persist/anima-console-activity 0700 root root -"
    ];
  } ];
  # An entry of a system from before the start rule, which the job must remove.
  byLabel = system [ {
    fileSystems = builtins.listToAttrs (map (name: {
      name = if name == "root" then "/" else "/${name}";
      value = { device = "/dev/disk/by-label/ANIMA_OS"; fsType = "btrfs"; options = [ "subvol=@${name}" "compress=zstd" ]; };
    }) [ "root" "nix" "var" "persist" ]);
  } ];
  image = import ./image.nix {
    inherit pkgs;
    systemA = product.system.build.toplevel; systemB = byLabel.system.build.toplevel;
    paramsA = product.boot.kernelParams; paramsB = byLabel.boot.kernelParams;
    systemLabel = "ANIMA_OS"; bootLabel = "ANIMA_EFI";
  };
in pkgs.testers.runNixOSTest {
  name = "anima-os-two-drives-${part}";
  nodes = { };
  # Each has 30 to 40 starts. Those on one of two drives wait a minute, and one plan must grow old.
  globalTimeout = 10200;
  testScript = ''
    IMAGE = "${image}/anima.qcow2"
    QEMU = "${pkgs.qemu_test}/bin/qemu-system-x86_64"
    QEMU_IMG = "${pkgs.qemu_test}/bin/qemu-img"
    QEMU_IO = "${pkgs.qemu_test}/bin/qemu-io"
    FIRMWARE = "${pkgs.OVMF.firmware}"
    VARIABLES = "${pkgs.OVMF.variables}"
  '' + builtins.readFile ./two-drives-job/computer.py + builtins.readFile (./two-drives-job + "/${part}.py");
}
