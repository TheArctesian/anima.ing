{ pkgs, lib, config, workspaceRoot, ... }:
let
  folders = import ../packages/folders-package.nix { inherit pkgs workspaceRoot; };
  confine = import ./confinement.nix { inherit lib; };
in {
  options.services.anima-folders.dailyRestorePoints = lib.mkEnableOption ''
    the daily restore point of each shared folder, the removal of outdated daily points and the
    erase of folders that were in Removed for 30 days'';

  config = {
    environment.systemPackages = [ folders ];
    # The account of the files in shared folders (FILES_ID in anima-os-folders).
    users.users.anima-files = { isSystemUser = true; uid = 60600; group = "anima-files"; };
    users.groups.anima-files.gid = 60600;
    systemd.tmpfiles.rules = [
      "d /persist/folders 0750 root anima-files -"
      "d /persist/anima-folders 0700 root root -"
      "d /run/anima-os 0700 root root -"
    ];
    # A file in a shared folder can never act as a device or as a set-user-ID program.
    # It is not in fileSystems, because tmpfiles makes the directory after local-fs.target.
    systemd.mounts = [ {
      what = "/persist/folders";
      where = "/persist/folders";
      type = "none";
      options = "bind,nosuid,nodev";
      unitConfig = { DefaultDependencies = false; RequiresMountsFor = "/persist"; };
      requires = [ "systemd-tmpfiles-setup.service" ];
      after = [ "systemd-tmpfiles-setup.service" ];
      conflicts = [ "umount.target" ];
      before = [ "umount.target" ];
    } ];
    systemd.services.anima-folders-broker = {
      description = "Shared folders, their limits and their restore points";
      wantedBy = [ "multi-user.target" ];
      wants = [ "anima-workspace-storage.service" ];
      # That unit turns on the Btrfs quota, without which no folder limit can be set.
      after = [ "anima-workspace-storage.service" "systemd-tmpfiles-setup.service" ];
      unitConfig.RequiresMountsFor = "/persist/folders";
      serviceConfig = confine {
        writable = [ "/persist/folders" "/persist/anima-folders" "/run/anima-os" ];
        # Subvolume and quota calls; then the owner, the mode and the access list of files that
        # belong to anima-files.
        capabilities = [ "CAP_SYS_ADMIN" "CAP_CHOWN" "CAP_FOWNER" "CAP_FSETID" "CAP_DAC_OVERRIDE" ];
      } // {
        ExecStart = "${folders}/bin/anima-os-folders broker";
        # Ready when its socket is open. The first request waits until each limit is set again.
        Type = "notify";
        TimeoutStartSec = "5min";
        # New files in a folder take its group through the set-group-ID bit.
        RestrictSUIDSGID = false;
        RuntimeDirectory = "anima-folders";
        RuntimeDirectoryMode = "0700";
        Restart = "on-failure";
        RestartSec = 5;
        MemoryMax = "128M";
        TasksMax = 32;
        Nice = 10;
      };
    };
    systemd.services.anima-folders-daily = {
      description = "Daily restore points of the shared folders";
      requires = [ "anima-folders-broker.service" ];
      after = [ "anima-folders-broker.service" ];
      # One run waits up to half an hour for maintenance to end or for a time server. A day with
      # no time server gets no point and counts no day in Removed.
      unitConfig = { StartLimitIntervalSec = "12h"; StartLimitBurst = 6; };
      serviceConfig = confine { } // {
        Type = "oneshot";
        ExecStart = "${folders}/bin/anima-os-folders daily";
        TimeoutStartSec = "6h";
        Restart = "on-failure";
        RestartSec = "1h";
      };
    };
    systemd.timers.anima-folders-daily = lib.mkIf config.services.anima-folders.dailyRestorePoints {
      wantedBy = [ "timers.target" ];
      timerConfig = { OnCalendar = "*-*-* 02:30:00"; RandomizedDelaySec = "20min"; Persistent = true; };
    };
  };
}
