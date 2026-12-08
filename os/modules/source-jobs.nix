{ binary, confine }:
{
  systemd.services.anima-source-jobs = {
    description = "Enrolled daemon source-job lifecycle boundary";
    wantedBy = [ "multi-user.target" ];
    requires = [ "anima-execution-recovery.service" "anima-build-leases.service" ];
    after = [ "anima-execution-recovery.service" "anima-build-leases.service" ];
    serviceConfig = confine {
      writable = [
        "/persist/anima-source-jobs" "/persist/anima-work-policy"
        "/persist/anima-workspaces" "/persist/anima-builds"
        "/persist/anima-admission" "/run/anima-os"
      ];
    } // {
      ExecStart = "${binary}/bin/anima-os-execution source-job-broker";
      User = "root";
      Group = "anima-daemon";
      RuntimeDirectory = "anima-source-jobs";
      RuntimeDirectoryMode = "0750";
      Restart = "on-failure";
      RestartSec = 5;
      MemoryMax = "256M";
      TasksMax = 64;
      CPUQuota = "25%";
      Nice = 10;
    };
  };
  systemd.services.anima-source-cleanup = {
    description = "Reconcile durable source-job storage releases";
    wantedBy = [ "multi-user.target" ];
    requires = [ "anima-execution-recovery.service" "docker.service" ];
    after = [ "anima-execution-recovery.service" "docker.service" ];
    serviceConfig = confine {
      writable = [
        "/persist/anima-source-jobs" "/persist/anima-workspaces" "/persist/anima-builds"
        "/persist/anima-admission" "/run/anima-os"
      ];
      capabilities = [ "CAP_SYS_ADMIN" "CAP_DAC_OVERRIDE" ];
    } // {
      ExecStart = "${binary}/bin/anima-os-execution source-job-cleanup";
      User = "root";
      Slice = "anima-agents.slice";
      Restart = "on-failure";
      RestartSec = 5;
      MemoryMax = "128M";
      TasksMax = 32;
      CPUQuota = "25%";
      Nice = 19;
      IOSchedulingClass = "idle";
    };
  };
  systemd.services.anima-daemon.wants = [ "anima-source-jobs.service" ];
}
