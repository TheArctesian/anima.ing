# Read the health of the drives and what fills them, and keep the last readings for the page. Those
# two units only read: they write to no drive, wake none that sleeps, and start no test.
#
# anima-drive-operation carries out the job of two-drive protection (OS3-R42). It erases a drive only
# when root confirmed it by model and serial number in a plan, and it goes on by itself after a restart.
{ pkgs, workspaceRoot, ... }:
let
  storage = import ../packages/storage-package.nix { inherit pkgs workspaceRoot; };
  confined = {
    Nice = 15;
    IOSchedulingClass = "idle";
    UMask = "0077";
    MemoryMax = "256M";
    TasksMax = 64;
    ProtectSystem = "strict";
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
  };
  reading = { description, arguments, extra ? { } }: {
    inherit description;
    unitConfig.RequiresMountsFor = "/persist";
    serviceConfig = confined // {
      Type = "oneshot";
      ExecStart = "${storage}/bin/anima-os-storage ${arguments} --save";
      # Longer than the program gives itself, so a stuck drive cannot stop it from saving.
      TimeoutStartSec = "3min";
      ReadWritePaths = [ "/persist/anima-drives" ];
    } // extra;
  };
  program = "${storage}/bin/anima-os-storage";
  # A switch to a new version must neither stop a job nor look like a stop of the system.
  across = { restartIfChanged = false; stopIfChanged = false; };
  every = timer: { wantedBy = [ "timers.target" ]; timerConfig = timer; };
in {
  systemd.tmpfiles.rules = [
    "d /persist/anima-drives 0700 root root -"
    "d /run/anima-os 0700 root root -"
  ];
  # A stop that was not clean can leave one drive a write behind. Started before what writes much, so
  # that it stops after it.
  systemd.services.anima-drive-in-step = across // {
    description = "Remember whether both system drives are equal";
    wantedBy = [ "multi-user.target" ];
    before = [ "docker.service" "anima-drive-operation.service" ];
    unitConfig = { RequiresMountsFor = "/persist"; ConditionPathExists = "/run/anima-drives/state"; };
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = "${program} operation started";
      ExecStop = "${program} operation stopping";
      UMask = "0077";
      TimeoutSec = "2min";
    };
  };
  systemd.services.anima-drive-operation = across // {
    description = "Turn on or repair the protection with two system drives";
    # Also at every start, to go on with a job. It waits for updates, and no target waits for it.
    wantedBy = [ "multi-user.target" ];
    after = [ "anima-drive-in-step.service" ];
    wants = [ "anima-drive-in-step.service" ];
    unitConfig.RequiresMountsFor = "/persist";
    # The one place that names the copy of the boot files. The updater of the running system does it.
    environment.ANIMA_BOOT_COPY = "/run/current-system/sw/bin/anima-os-update boot-copy";
    serviceConfig = {
      Type = "exec";
      ExecStart = "${program} operation run";
      # The boot partitions are mounted for a moment, which no other program needs to see.
      PrivateMounts = true;
      UMask = "0077";
      Nice = 10;
      LimitCORE = 0;
    };
  };
  systemd.services.anima-drive-health = reading {
    description = "Read the health of the drives";
    arguments = "drives";
    extra = {
      # It keeps the reading in /run when the system drive takes no more writes.
      ReadWritePaths = [ "/persist/anima-drives" "/run/anima-os" ];
      CapabilityBoundingSet = [ "CAP_SYS_ADMIN" "CAP_SYS_RAWIO" ];
      # smartctl opens drives for reading only. Closing one opened for writing makes udev read it
      # again, which can wake it.
      DevicePolicy = "closed";
      DeviceAllow = [ "block-* r" "char-nvme r" ];
    };
  };
  # Starts the reading above when a system drive is lost or has errors. It only looks at what the
  # kernel has in memory, and it is one long run so that no start of a unit is logged each minute.
  systemd.services.anima-drive-watch = {
    description = "Notice a system drive that fails";
    wantedBy = [ "multi-user.target" ];
    unitConfig = { RequiresMountsFor = "/persist"; ConditionPathExists = "/run/anima-drives/state"; };
    serviceConfig = confined // {
      Type = "exec";
      ExecStart = "${program} drives --watch";
      Restart = "on-failure";
      RestartSec = "10min";
      MemoryMax = "64M";
      CapabilityBoundingSet = "";
      DevicePolicy = "closed";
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
