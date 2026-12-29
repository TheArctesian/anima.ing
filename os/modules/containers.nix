{ lib, pkgs, workspaceRoot, ... }:
let
  applications = import ../packages/applications-package.nix { inherit pkgs workspaceRoot; };
  confine = import ./confinement.nix { inherit lib; };
  containerd = pkgs.docker.docker-containerd;
  containerdRoot = "/var/lib/docker/containerd";
  containerdRuntime = "/run/docker/containerd";
  applicationRoot = "/persist/anima-applications";
  applicationSettings = "${applicationRoot}/settings.json";
  applicationClient = "${applicationRoot}/docker-client";
  registryCertificates = "${applicationRoot}/registry-certificates";
  containerdSettings = (pkgs.formats.toml { }).generate "containerd.toml" {
    version = 2;
    root = "${containerdRoot}/daemon";
    state = "${containerdRuntime}/daemon";
    grpc.address = "${containerdRuntime}/containerd.sock";
    disabled_plugins = [
      "io.containerd.grpc.v1.cri"
      "io.containerd.cri.v1.images"
      "io.containerd.cri.v1.runtime"
      "io.containerd.podsandbox.controller.v1.podsandbox"
    ];
    required_plugins = [ "io.containerd.grpc.v1.diff" "io.containerd.grpc.v1.tasks" ];
    plugins."io.containerd.internal.v1.opt".path = "${containerdRoot}/opt";
  };
  containerdConfiguration = pkgs.runCommand "containerd-config-checked.toml" { nativeBuildInputs = [ containerd ]; } ''
    containerd -c ${containerdSettings} config dump >/dev/null
    ln -s ${containerdSettings} $out
  '';
  dockerConfiguration = ''
    configuration=/etc/anima/docker-client
    if [ -e ${applicationClient}/config.json ] || [ -L ${applicationClient}/config.json ]; then
      configuration=${applicationClient}
    fi
  '';
  serveApplications = pkgs.writeShellScript "anima-applications-serve" ''
    ${dockerConfiguration}
    exec ${applications}/bin/anima-applications serve ${applicationSettings} "$configuration" ${applicationRoot} /run/anima-applications
  '';
  enableHosting = pkgs.writeShellApplication {
    name = "anima-enable-hosting";
    runtimeInputs = [ pkgs.systemd ];
    text = ''
      if [ "$#" -ne 1 ] || [ "$1" != --enable ]; then
        echo "Usage: sudo anima-enable-hosting --enable" >&2
        echo "Allows the enrolled Hub to manage Anima applications on this node's system Docker engine." >&2
        exit 2
      fi
      ${applications}/bin/anima-hosting-settings --enable ${applicationRoot} \
        /run/current-system/sw/bin/docker /run/current-system/sw/bin/docker-compose
      if ! systemctl start anima-applications.service; then
        echo "Hosting settings were saved. After resolving the service error, run sudo systemctl start anima-applications.service." >&2
        exit 1
      fi
      echo "Hosting settings saved. Check anima-applications.service and the node's Hosting status in Anima."
    '';
  };
  applicationTerminal = pkgs.writeShellScriptBin "anima-application-terminal" ''
    set -eu
    [ "$#" -eq 2 ] || exit 2
    case "$1" in
      target) operation=console-target ;;
      open) operation=console-terminal ;;
      *) exit 2 ;;
    esac
    ${dockerConfiguration}
    exec ${applications}/bin/anima-applications "$operation" ${applicationSettings} "$configuration" ${applicationRoot} "$2"
  '';
in
{
  imports = [ ./inventory ];
  system.systemBuilderCommands = ''
    printf '1\n' > "$out/anima-hosting-cutover"
    printf '2\n' > "$out/anima-hosting-cutover-captured"
  '';
  virtualisation.docker = {
    enable = true;
    enableOnBoot = true;
    autoPrune.enable = false;
    daemon.settings = {
      containerd = "${containerdRuntime}/containerd.sock";
      live-restore = true;
      log-driver = "local";
      log-opts = { max-size = "10m"; max-file = "3"; };
    };
  };
  # Docker's bundled containerd with its existing data paths. The unit is written here, not by
  # virtualisation.containerd, so that the image holds one containerd and no CNI plugins.
  systemd.services.containerd = {
    description = "containerd - container runtime";
    wantedBy = [ "multi-user.target" ];
    after = [ "network.target" "local-fs.target" "dbus.service" "anima-root-lock.service" ];
    unitConfig = { RequiresMountsFor = containerdRoot; StartLimitBurst = "16"; StartLimitIntervalSec = "120s"; };
    path = [ containerd pkgs.docker.docker-runc pkgs.iptables ];
    serviceConfig = {
      ExecStart = "${containerd}/bin/containerd --config ${containerdConfiguration}";
      Delegate = "yes";
      KillMode = "process";
      Type = "notify";
      Restart = "always";
      RestartSec = "10";
      RestartMode = "direct";
      TimeoutStartSec = "5min";
      # The limits of the upstream unit.
      LimitNPROC = "infinity";
      LimitCORE = "infinity";
      TasksMax = "infinity";
      OOMScoreAdjust = "-999";
      StateDirectory = "docker/containerd";
      StateDirectoryMode = "0711";
      RuntimeDirectory = "docker/containerd";
      RuntimeDirectoryMode = "0700";
      RuntimeDirectoryPreserve = "yes";
    };
  };
  systemd.services.docker = {
    after = [ "containerd.service" "systemd-tmpfiles-setup.service" ];
    requires = [ "containerd.service" ];
    unitConfig.RequiresMountsFor = registryCertificates;
    # Keep pending dependants queued while Docker retries a transient startup failure.
    serviceConfig.RestartMode = "direct";
  };
  # The migration to Docker reads each Podman store with the Podman of the same configuration
  # (crates/anima-applications/src/migration/legacy.rs, HT-371). Keep that engine until the
  # migration is retired; Podman 5 uses netavark, so no CNI plugins.
  virtualisation.podman = { enable = true; dockerCompat = false; };
  virtualisation.containers.containersConf.cniPlugins = lib.mkForce [ ];
  systemd.tmpfiles.rules = [
    "d /run/anima-os 0700 root root -"
    "d ${applicationRoot} 0700 root root -"
    "d ${applicationRoot}/imports 0700 root root -"
    "d ${applicationClient} 0700 root root -"
    "d ${registryCertificates} 0700 root root -"
    "d /persist/anima-admission 0700 root root -"
    "d /persist/anima-admission/reservations 0700 root root -"
  ];
  environment.systemPackages = [
    pkgs.docker-compose
    pkgs.util-linux
    applications
    applicationTerminal
    enableHosting
  ];
  environment.etc."docker/certs.d".source = registryCertificates;
  environment.etc."anima/docker-client/config.json" = {
    text = "{}";
    mode = "0600";
  };
  # Hosting is on from the first start (R-876): the settings of a new node are
  # written once, as `anima-enable-hosting --enable` writes them. A node that keeps the pairing of
  # an earlier hub without its settings stays for the administrator to review.
  systemd.services.anima-hosting-setup = {
    description = "Turn on AnimaOS Hosting on a new node";
    wantedBy = [ "multi-user.target" ];
    before = [ "anima-applications.service" ];
    after = [ "local-fs.target" "systemd-tmpfiles-setup.service" ];
    unitConfig = {
      ConditionPathExists = [ "!${applicationSettings}" "!${applicationRoot}/control/hub-pair.json" ];
      RequiresMountsFor = applicationRoot;
    };
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${applications}/bin/anima-hosting-settings --enable ${applicationRoot} /run/current-system/sw/bin/docker /run/current-system/sw/bin/docker-compose";
    };
  };
  systemd.services.anima-applications = {
    description = "AnimaOS Docker applications";
    wantedBy = [ "multi-user.target" ];
    after = [ "docker.service" "anima-hosting-setup.service" ];
    requires = [ "docker.service" ];
    wants = [ "anima-hosting-setup.service" ];
    unitConfig = {
      ConditionPathExists = applicationSettings;
      RequiresMountsFor = applicationRoot;
      StartLimitIntervalSec = "2min";
      StartLimitBurst = 5;
    };
    # The Podman migration (HT-371) runs rootless Podman of each user from this service, so it
    # keeps the set-user-ID newuidmap, the home folders, the root capabilities and the cgroup
    # tree, where Podman moves its pause process.
    serviceConfig = confine {
      addressFamilies = [ "AF_UNIX" "AF_INET" "AF_INET6" "AF_NETLINK" ];
      cgroupWrites = true;
      userTools = true;
    } // {
      User = "root";
      RuntimeDirectory = "anima-applications";
      RuntimeDirectoryMode = "0755";
      Restart = "on-abnormal";
      RestartForceExitStatus = "75"; # EX_TEMPFAIL from the bounded startup probes.
      RestartSec = "5s";
      ExecStart = serveApplications;
    };
  };
}
