{ pkgs, lib, config, workspaceRoot, ... }:
let
  folders = import ../packages/folders-package.nix { inherit pkgs workspaceRoot; };
  confine = import ./confinement.nix { inherit lib; };
in {
  options.services.anima-folders.dailyRestorePoints = lib.mkOption {
    type = lib.types.bool;
    # Also a server from before this option gets it with its update.
    default = true;
    description = ''
      Whether the server makes a restore point of each shared folder every day, removes daily points
      that are outdated, removes the oldest ones when the drive is nearly full, and erases folders
      that were in Removed for 30 days.'';
  };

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
      # One run waits up to half an hour for maintenance or a copy to end or for a time server. A
      # day with no time server gets no point and counts no day in Removed.
      unitConfig = { StartLimitIntervalSec = "12h"; StartLimitBurst = 6; };
      serviceConfig = confine { } // {
        Type = "oneshot";
        ExecStart = "${folders}/bin/anima-os-folders daily";
        TimeoutStartSec = "6h";
        Restart = "on-failure";
        RestartSec = "1h";
      };
    };
    systemd.services.anima-folders-room = {
      description = "Free space on the drive of the shared folders";
      # It never starts the broker: a server that repairs its drive can have stopped it.
      after = [ "anima-folders-broker.service" ];
      unitConfig.ConditionPathExists = "/run/anima-folders/broker.sock";
      serviceConfig = confine { } // {
        Type = "oneshot";
        ExecStart = "${folders}/bin/anima-os-folders make-room";
        # It waits up to half an hour for the space of deleted points, and one request can wait for
        # an erase.
        TimeoutStartSec = "2h";
      };
    };
    systemd.timers.anima-folders-room = lib.mkIf config.services.anima-folders.dailyRestorePoints {
      wantedBy = [ "timers.target" ];
      # A copy can fill the drive long before the next daily run.
      timerConfig = { OnCalendar = "*:7/15"; RandomizedDelaySec = "1min"; };
    };
    systemd.timers.anima-folders-daily = lib.mkIf config.services.anima-folders.dailyRestorePoints {
      wantedBy = [ "timers.target" ];
      timerConfig = { OnCalendar = "*-*-* 02:30:00"; RandomizedDelaySec = "20min"; Persistent = true; };
    };
  };
}
