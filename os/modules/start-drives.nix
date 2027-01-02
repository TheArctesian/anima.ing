# Which drives start Anima OS (AOS-036, OS3-R42). The system mounts only the drive that started the
# computer and, when two drives mirror it, the other member if that one is current. The scripts
# choose in the initrd; /dev/anima/system and /dev/anima/boot name what they chose.
{ config, lib, pkgs, ... }:
let
  cfg = config.anima.startDrives;
  label = "ANIMA_OS";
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
  # A start that stops must stay stopped, and a wait for a drive or a person has no limit here.
  waits = { Type = "oneshot"; RemainAfterExit = true; TimeoutStartSec = "infinity"; };
in {
  options.anima.startDrives = {
    aloneWithoutPerson = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Start on one of two drives with no person there when the other is missing; false waits for a person at the screen.";
    };
    waitSeconds = lib.mkOption {
      type = lib.types.ints.positive;
      default = 60;
      description = "How long the start waits for a missing drive.";
    };
  };
  config = {
    fileSystems = {
      "/" = subvolume "root";
      "/nix" = subvolume "nix";
      "/var" = subvolume "var";
      "/persist" = subvolume "persist" // { neededForBoot = true; };
      # Without it the system still starts, and the updater refuses to work.
      "/boot" = { device = "/dev/anima/boot"; fsType = "vfat"; options = [ "umask=0077" "nofail" ]; };
    };
    # The updater refuses to go back to a system without this rule while two drives are in use.
    system.systemBuilderCommands = ''
      printf '1\n' > "$out/anima-start-drives"
    '';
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
          serviceConfig = waits;
          script = ''
            LABEL=${label}
            WAIT_SECONDS=${toString cfg.waitSeconds}
            ALONE_WITHOUT_PERSON=${lib.boolToString cfg.aloneWithoutPerson}
          '' + lib.concatMapStrings lib.readFile [ ./start-drives/stop.sh ./start-drives/decide.sh ./start-drives/drives.sh ./start-drives/choose.sh ];
        };
        services.anima-start-system = {
          description = "Check that the chosen drive holds the system that the loader asks for";
          requiredBy = [ "initrd-find-nixos-closure.service" ];
          before = [ "initrd-find-nixos-closure.service" "shutdown.target" ];
          conflicts = [ "shutdown.target" ];
          unitConfig = { DefaultDependencies = false; RequiresMountsFor = "/sysroot/nix/store"; };
          serviceConfig = waits;
          script = lib.concatMapStrings lib.readFile [ ./start-drives/stop.sh ./start-drives/system.sh ];
        };
      };
    };
  };
}
