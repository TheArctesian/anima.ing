# The systemd confinement of the Anima services (OS3-R14). Each Anima unit takes its
# serviceConfig keys from this one function and adds only its own resources.
#
# writable:        the paths that the service may write; the rest of the system is read-only.
# capabilities:    the capability bounding set; none when empty.
# addressFamilies: the socket families that the service may open.
# cgroupWrites:    the service writes cgroup files (the hosting-pressure throttle).
# userTools:       the service runs the tools of the users (the Podman migration of
#                  anima-applications runs rootless Podman, which needs the set-user-ID
#                  newuidmap, the home folders and the root capabilities), so it keeps
#                  only the kernel and process protections.
# unprivileged:    the service runs as a plain user and starts no other program, so it also
#                  gets the system-call filter, no writable executable memory, no namespaces,
#                  a private IPC and a hidden /proc.
{ lib }:
{ writable ? [ ], capabilities ? [ ], addressFamilies ? [ "AF_UNIX" ], cgroupWrites ? false, userTools ? false
, unprivileged ? false }:
{
  UMask = "0077";
  ProtectKernelTunables = true;
  ProtectKernelModules = true;
  ProtectKernelLogs = true;
  ProtectHostname = true;
  ProtectControlGroups = !cgroupWrites;
  RestrictAddressFamilies = addressFamilies;
  RestrictRealtime = true;
  LockPersonality = true;
  SystemCallArchitectures = "native";
  LimitCORE = 0;
} // (if userTools then {
  ProtectSystem = "full";
} else {
  # An empty list writes no line, which would keep every capability: "" removes them all.
  CapabilityBoundingSet = if capabilities == [ ] then "" else capabilities;
  NoNewPrivileges = true;
  ProtectSystem = "strict";
  ProtectHome = true;
  PrivateTmp = true;
  RestrictSUIDSGID = true;
} // lib.optionalAttrs (writable != [ ]) { ReadWritePaths = writable; }) // lib.optionalAttrs unprivileged {
  AmbientCapabilities = "";
  RestrictNamespaces = true;
  SystemCallFilter = [ "@system-service" ];
  SystemCallErrorNumber = "EPERM";
  MemoryDenyWriteExecute = true;
  ProtectProc = "invisible";
  PrivateIPC = true;
  RemoveIPC = true;
}
