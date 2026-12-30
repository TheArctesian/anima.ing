# Copies of folders from a USB drive or an old server into a shared folder. Nothing runs until a
# person starts a copy, nothing listens on the network, and the source is never changed.
{ pkgs, lib, workspaceRoot, ... }:
let
  bringOver = import ../packages/bring-over-package.nix { inherit pkgs workspaceRoot; };
  confine = import ./confinement.nix { inherit lib; };
  unit = { description, command }: {
    inherit description;
    wants = [ "anima-folders-broker.service" ];
    after = [ "anima-folders-broker.service" "systemd-tmpfiles-setup.service" ];
    # A system update must not stop a copy in the middle.
    restartIfChanged = false;
    unitConfig.RequiresMountsFor = "/persist/folders";
    serviceConfig = confine {
      writable = [
        "/persist/anima-bring-over" "/run/anima-bring-over" "/persist/anima-jobs" "/run/anima-jobs"
        "/persist/folders" "/run/anima-os"
      ];
      # Open the drive or the share; write in the folder of the files account and give it the files.
      capabilities = [ "CAP_SYS_ADMIN" "CAP_DAC_OVERRIDE" "CAP_CHOWN" "CAP_FOWNER" "CAP_FSETID" ];
      # The kernel and the client of the old server use the network.
      addressFamilies = [ "AF_UNIX" "AF_INET" "AF_INET6" ];
    } // {
      ExecStart = "${bringOver}/bin/anima-os-bring-over ${command}";
      TimeoutStopSec = "1min";
      PrivateMounts = true;
      # The folders in a shared folder have the set-group-ID bit.
      RestrictSUIDSGID = false;
      # Only the own network, as the program itself demands (is_private in anima-os-bring-over).
      IPAddressDeny = "any";
      IPAddressAllow = [ "10.0.0.0/8" "172.16.0.0/12" "192.168.0.0/16" "169.254.0.0/16" "fc00::/7" "fe80::/10" ];
      # A drive is only read. The loop device in front of it refuses each write too.
      DevicePolicy = "closed";
      DeviceAllow = [ "block-* r" "/dev/loop-control rw" "block-loop rw" ];
      # The answer names folders of people. The records hold what a person must know.
      StandardOutput = "null";
      # The program writes only codes, kinds of errors and the numbers of jobs. The kernel writes the
      # address and the share of an old server to its own log, and no user name and no password.
      StandardError = "journal";
      Nice = 15;
      IOSchedulingClass = "idle";
      CPUWeight = 20;
      MemoryHigh = "512M";
      MemoryMax = "1G";
      OOMScoreAdjust = 500;
      TasksMax = 64;
    };
  };
in {
  environment.systemPackages = [ bringOver ];
  # The unit may not load it, and /dev/loop-control must be there when the unit starts.
  boot.kernelModules = [ "loop" ];
  systemd.tmpfiles.rules = [
    "d /persist/anima-bring-over 0700 root root -"
    "d /run/anima-bring-over 0700 root root -"
    "d /persist/anima-jobs 0700 root root -"
    "d /run/anima-jobs 0700 root root -"
  ];
  systemd.services."anima-bring-over@" = lib.recursiveUpdate
    (unit { description = "Copy of folders from a drive or an old server"; command = "run %i"; }) {
      # The program ends well when a copy waits, ends or is interrupted. It fails only when it was
      # killed or could not use its records. The pause is shorter than START_LIMIT of the program, so
      # that a copy which only waits for its next try is not shown as interrupted.
      unitConfig = { StartLimitIntervalSec = "1h"; StartLimitBurst = 20; };
      serviceConfig = { Type = "exec"; Restart = "on-failure"; RestartSec = 30; };
    };
  systemd.services.anima-bring-over-recover = lib.recursiveUpdate
    (unit { description = "Go on with copies after a start of the server"; command = "recover"; }) {
      wantedBy = [ "multi-user.target" ];
      serviceConfig = { Type = "oneshot"; TimeoutStartSec = "10min"; };
    };
}
