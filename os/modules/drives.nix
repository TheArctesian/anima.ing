# Read the health of the drives and what fills them, and keep the last readings for the page.
# These units only read: nothing here writes to a drive, wakes one that sleeps, or starts a test.
{ pkgs, workspaceRoot, ... }:
let
  storage = import ../packages/storage-package.nix { inherit pkgs workspaceRoot; };
  reading = { description, arguments, extra ? { } }: {
    inherit description;
    unitConfig.RequiresMountsFor = "/persist";
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${storage}/bin/anima-os-storage ${arguments} --save";
      # Longer than the program gives itself, so a stuck drive cannot stop it from saving.
      TimeoutStartSec = "3min";
      Nice = 15;
      IOSchedulingClass = "idle";
      UMask = "0077";
      MemoryMax = "256M";
      TasksMax = 64;
      ProtectSystem = "strict";
      ReadWritePaths = [ "/persist/anima-drives" ];
      ProtectHome = true;
      PrivateTmp = true;
      PrivateNetwork = true;
      ProtectKernelTunables = true;
      ProtectKernelModules = true;
      ProtectKernelLogs = true;
      ProtectControlGroups = true;
      ProtectClock = true;
      ProtectHostname = true;
      NoNewPrivileges = true;
      RestrictAddressFamilies = [ "AF_UNIX" ];
      RestrictNamespaces = true;
      RestrictRealtime = true;
      RestrictSUIDSGID = true;
      LockPersonality = true;
      MemoryDenyWriteExecute = true;
      SystemCallArchitectures = "native";
      LimitCORE = 0;
    } // extra;
  };
  every = timer: { wantedBy = [ "timers.target" ]; timerConfig = timer; };
in {
  systemd.tmpfiles.rules = [ "d /persist/anima-drives 0700 root root -" ];
  systemd.services.anima-drive-health = reading {
    description = "Read the health of the drives";
    arguments = "drives";
    extra = {
      CapabilityBoundingSet = [ "CAP_SYS_ADMIN" "CAP_SYS_RAWIO" ];
      # smartctl opens drives for reading only. Closing one opened for writing makes udev read it
      # again, which can wake it.
      DevicePolicy = "closed";
      DeviceAllow = [ "block-* r" "char-nvme r" ];
    };
  };
  systemd.services.anima-drive-usage = reading {
    description = "Measure what fills the system drive";
    arguments = "usage";
    extra = {
      CapabilityBoundingSet = [ "CAP_SYS_ADMIN" ];
      DevicePolicy = "closed";
      DeviceAllow = [ "block-* r" ];
    };
  } // { after = [ "docker.service" "anima-workspace-storage.service" ]; };
  systemd.timers.anima-drive-health = every {
    OnBootSec = "5min";
    OnUnitActiveSec = "6h";
    RandomizedDelaySec = "5min";
  };
  systemd.timers.anima-drive-usage = every {
    OnBootSec = "10min";
    OnUnitActiveSec = "1h";
    RandomizedDelaySec = "5min";
  };
}
