{ pkgs, config, lib, workspaceRoot ? ../.., ... }:
let
  binary = config.services.anima-os-updates.package;
  unattended = config.services.anima-os-updates.unattended;
  # The daemon holds its restart locks as its own user; root removes stale ones (AOS-046).
  lockGroup = if config.users.groups ? anima-daemon then "anima-daemon" else "root";
  updater = pkgs.writeShellApplication {
    name = "anima-os-update";
    runtimeInputs = with pkgs; [ openssl xz nix systemd util-linux coreutils ];
    text = ''
      export ANIMA_BLESS_BOOT=${pkgs.systemd}/lib/systemd/systemd-bless-boot
      exec ${binary}/bin/anima-os-update "$@"
    '';
  };
in {
  imports = [ (import ./remote-updates.nix { inherit lib updater; statusGroup = lockGroup; }) ];
  options.services.anima-os-updates.automatic = lib.mkOption {
    type = lib.types.bool;
    default = true;
    description = "Automatically verify and stage updates; the unattended options decide when the device restarts into one.";
  };
  options.services.anima-os-updates.releaseVersion = lib.mkOption {
    type = lib.types.nullOr (lib.types.strMatching "[0-9]{14}");
    default = null;
    description = "Signed release version of this image; the updater refuses older releases (OS3-R15).";
  };
  # OS5-A2: restart into a verified staged update with no person, inside the window, when no
  # live session and no restart lock holds the device (AOS-016, AOS-046, Decision 27, ROL-059).
  # The owner can turn it off for this device with `anima-os-update unattended off`.
  options.services.anima-os-updates.unattended = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Default of unattended activation; the owner's choice in /persist wins.";
    };
    window.start = lib.mkOption {
      type = lib.types.strMatching "([01][0-9]|2[0-3]):[0-5][0-9]";
      default = "03:00";
      description = "Local start of the daily window for an unattended restart.";
    };
    window.minutes = lib.mkOption {
      type = lib.types.ints.between 1 1440;
      default = 120;
      description = "Length of the daily window in minutes; 1440 is always open.";
    };
    sessionPorts = lib.mkOption {
      type = lib.types.listOf lib.types.port;
      default = [ 22 3389 5900 ];
      description = "Local ports of remote sessions (SSH, RDP, VNC) that hold an unattended restart.";
    };
  };
  options.services.anima-os-updates.package = lib.mkOption {
    type = lib.types.package;
    default = import ../packages/update-package.nix { inherit pkgs workspaceRoot; };
    description = "Source-built Rust update controller with the configured release verification key.";
  };
  config = {
  environment.systemPackages = [ updater ];
  environment.etc."anima/unattended-update.json".text = builtins.toJSON {
    enabled = unattended.enable;
    window = { inherit (unattended.window) start minutes; };
    inherit (unattended) sessionPorts;
  };
  systemd.tmpfiles.rules = [
    "d /run/anima-restart-locks 1770 root ${lockGroup} -"
    "d /persist/anima-admission 0700 root root -"
  ];
  systemd.timers.anima-update-unattended = lib.mkIf config.services.anima-os-updates.automatic {
    wantedBy = [ "timers.target" ];
    timerConfig = { OnCalendar = "*:0/5"; AccuracySec = "30s"; };
  };
  systemd.services.anima-update-unattended = lib.mkIf config.services.anima-os-updates.automatic {
    description = "Restart into a verified Anima OS update when the device permits it";
    after = [ "anima-update-health.service" "anima-update-check.service" ];
    unitConfig.WantsMountsFor = "/boot";
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${updater}/bin/anima-os-update unattended";
      # Above the stop of the containers that stay off (60 s each) and the feed check.
      TimeoutStartSec = "15min";
    };
  };
  environment.etc."anima-release-version" = lib.mkIf (config.services.anima-os-updates.releaseVersion != null) {
    text = config.services.anima-os-updates.releaseVersion + "\n";
  };
  systemd.timers.anima-update-check = lib.mkIf config.services.anima-os-updates.automatic {
    wantedBy = [ "timers.target" ];
    timerConfig = {
      OnBootSec = "15min";
      OnUnitInactiveSec = "4h";
      RandomizedDelaySec = "15min";
    };
  };
  systemd.services.anima-update-check = lib.mkIf config.services.anima-os-updates.automatic {
    description = "Verify and stage an Anima OS update";
    wants = [ "network-online.target" ];
    after = [ "network-online.target" "anima-update-health.service" ];
    unitConfig.WantsMountsFor = "/boot";
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${updater}/bin/anima-os-update automatic";
      TimeoutStartSec = "2h";
      Nice = 10;
      IOSchedulingClass = "idle";
    };
  };
  systemd.services.systemd-bless-boot.enable = false;
  systemd.timers.anima-update-window = {
    wantedBy = [ "timers.target" ];
    timerConfig = { OnCalendar = "minutely"; AccuracySec = "1s"; };
  };
  systemd.services.anima-update-window = {
    description = "Apply a staged OS update during its approved window";
    after = [ "anima-update-health.service" ];
    # The updater removes this marker at a terminal phase, so the minute timer stops (OS3-R15).
    unitConfig.ConditionPathExists = "/persist/anima-updates/activation-window.armed";
    unitConfig.WantsMountsFor = "/boot";
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${updater}/bin/anima-os-update attempt-window";
      TimeoutStartSec = "3min";
    };
  };
  systemd.services.anima-update-health = {
    wantedBy = [ "multi-user.target" ];
    # Local facts only: the hub daemon waits for network-online, so health does not wait for it.
    after = [ "anima-root-lock.service" "anima-execution-recovery.service" "NetworkManager.service" "display-manager.service" ];
    # A missing boot partition does not stop the start, so nothing else waits for this mount.
    unitConfig.WantsMountsFor = "/boot";
    onFailure = [ "anima-update-failure.service" ];
    onSuccess = [ "anima-boot-copy.service" ];
    # The gate tries again each 30 s for up to 10 minutes (AOS-026); the limit is above that.
    serviceConfig = { Type = "oneshot"; TimeoutStartSec = "12min"; ExecStart = "${updater}/bin/anima-os-update health"; };
  };
  # After each start that the check above accepts, so also after a blessed update and a rollback. It
  # does nothing on one drive. A copy that fails is recorded for a warning and holds nothing up.
  systemd.services.anima-boot-copy = {
    description = "Copy the boot files of the proven system to the other drive";
    unitConfig.WantsMountsFor = "/boot";
    # A drive that is still joining gets its boot files from the job, when its data is complete.
    unitConfig.ConditionPathExists = "!/boot/anima-joining";
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${updater}/bin/anima-os-update boot-copy";
      # Not proven, or an update is at work: the next start copies.
      SuccessExitStatus = [ 3 4 ];
      TimeoutStartSec = "10min";
      PrivateMounts = true;
      Nice = 10;
      IOSchedulingClass = "idle";
    };
  };
  systemd.services.anima-update-failure = {
    serviceConfig.Type = "oneshot";
    script = ''${updater}/bin/anima-os-update failure'';
  };
  };
}
