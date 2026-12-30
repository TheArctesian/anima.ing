# Encrypted copies of the shared folders and the server settings on a USB drive. Nothing runs until
# a person chose a place, and nothing is copied until its recovery key is typed back.
{ pkgs, lib, workspaceRoot, ... }:
let
  backup = import ../packages/backup-package.nix { inherit pkgs workspaceRoot; };
  confine = import ./confinement.nix { inherit lib; };
  unit = { description, command }: {
    inherit description;
    wants = [ "anima-folders-broker.service" ];
    after = [ "anima-folders-broker.service" "systemd-tmpfiles-setup.service" ];
    # A system update must not stop a copy in the middle.
    restartIfChanged = false;
    unitConfig = {
      ConditionPathExists = "/persist/anima-backup/config.json";
      RequiresMountsFor = "/persist/folders";
    };
    serviceConfig = confine {
      writable = [
        "/persist/anima-backup" "/run/anima-backup" "/persist/anima-jobs" "/run/anima-jobs" "/persist/folders"
      ];
      # Mount the drive; read the files of every person; give restored files their owner and mode.
      capabilities = [
        "CAP_SYS_ADMIN" "CAP_DAC_OVERRIDE" "CAP_DAC_READ_SEARCH" "CAP_CHOWN" "CAP_FOWNER" "CAP_FSETID"
      ];
    } // {
      Type = "oneshot";
      ExecStart = "${backup}/bin/anima-os-backup ${command}";
      # The program ends each copy, restore and check itself after its own limit.
      TimeoutStartSec = "infinity";
      # restic removes its lock at the drive.
      TimeoutStopSec = "2min";
      # The folders in a shared folder have the set-group-ID bit, and a restore sets it again.
      RestrictSUIDSGID = false;
      # The answer names folders and drives of people. The records hold what a person must know.
      StandardOutput = "null";
      Nice = 15;
      IOSchedulingClass = "idle";
      CPUWeight = 20;
      MemoryHigh = "1G";
      OOMScoreAdjust = 500;
      TasksMax = 128;
    };
  };
in {
  environment.systemPackages = [ backup ];
  systemd.tmpfiles.rules = [
    "d /persist/anima-backup 0700 root root -"
    "d /run/anima-backup 0700 root root -"
    "d /persist/anima-jobs 0700 root root -"
    "d /run/anima-jobs 0700 root root -"
  ];
  systemd.services = {
    anima-backup = unit { description = "Copies that are due"; command = "run --due"; };
    anima-backup-test = unit { description = "Monthly test of the copies"; command = "test --due"; };
    # Before the others, so that a copy after a power loss finds nothing of the earlier one.
    anima-backup-recover = unit {
      description = "Clean up after a copy that did not end";
      command = "recover";
    } // { wantedBy = [ "multi-user.target" ]; };
  };
  systemd.timers = {
    # The program knows the time of the nightly copy, and tries again when the drive was away.
    anima-backup = {
      wantedBy = [ "timers.target" ];
      timerConfig = { OnCalendar = "*:0/15"; RandomizedDelaySec = "1min"; };
    };
    anima-backup-test = {
      wantedBy = [ "timers.target" ];
      # A server that is off at this time looks after its next start.
      timerConfig = { OnCalendar = "*-*-* 13:00:00"; RandomizedDelaySec = "1h"; Persistent = true; };
    };
  };
}
