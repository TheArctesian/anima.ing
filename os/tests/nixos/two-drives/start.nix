# An experiment, not a part of the product: no image imports it. It answers one question, whether
# a system on two mirrored drives starts by itself when either drive is gone (two-drives-vm.nix).
{ lib, pkgs, ... }:
let
  label = "ANIMA";
  waitSeconds = 60;
  # After 64-btrfs.rules, which calls a member "not ready" while another one is missing, and
  # before 99-systemd.rules, which reads the result. The links name what choose.sh chose, so no
  # mount follows a label to an old copy.
  rules = ''
    ACTION!="remove", SUBSYSTEM=="block", ENV{ID_FS_TYPE}=="btrfs", ENV{ID_FS_LABEL}=="${label}", TEST!="/run/anima-drives/use-%k", ENV{SYSTEMD_READY}="0"
    ACTION!="remove", SUBSYSTEM=="block", ENV{ID_FS_TYPE}=="btrfs", ENV{ID_FS_LABEL}=="${label}", TEST=="/run/anima-drives/use-%k", ENV{SYSTEMD_READY}="1", SYMLINK+="anima/system"
    ACTION!="remove", SUBSYSTEM=="block", TEST=="/run/anima-drives/boot-%k", SYMLINK+="anima/boot"
  '';
  subvolume = name: {
    device = "/dev/anima/system";
    fsType = "btrfs";
    # "degraded" takes effect only when a drive is missing, and only choose.sh lets that happen.
    # The link can move to the other drive when one drops out, and that must not end the mount.
    options = [ "subvol=@${name}" "compress=zstd" "degraded" "x-systemd.device-timeout=infinity" "x-systemd.device-bound=no" ];
  };
in {
  fileSystems = {
    "/" = subvolume "root";
    "/nix" = subvolume "nix";
    "/var" = subvolume "var";
    "/persist" = subvolume "persist" // { neededForBoot = true; };
    "/boot" = { device = "/dev/anima/boot"; fsType = "vfat"; options = [ "umask=0077" "nofail" ]; };
  };
  services.udev.extraRules = rules;
  boot.initrd = {
    supportedFilesystems = { btrfs = true; vfat = true; };
    services.udev.rules = rules;
    systemd = {
      enable = true;
      initrdBin = with pkgs; [ btrfs-progs gawk util-linux ];
      services.anima-drives = {
        description = "Choose the drives that start Anima OS";
        wantedBy = [ "initrd.target" ];
        after = [ "systemd-udevd.service" "systemd-udev-trigger.service" ];
        conflicts = [ "shutdown.target" "initrd-switch-root.target" ];
        before = [ "shutdown.target" "initrd-switch-root.target" ];
        unitConfig.DefaultDependencies = false;
        serviceConfig = { Type = "oneshot"; RemainAfterExit = true; TimeoutStartSec = "infinity"; };
        script = ''
          LABEL=${label}
          WAIT_SECONDS=${toString waitSeconds}
        '' + lib.readFile ./decide.sh + lib.readFile ./choose.sh;
      };
    };
  };
}
