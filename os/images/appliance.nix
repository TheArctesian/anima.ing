{ config, lib, pkgs, daemonPackage, workspaceRoot ? ../.., ... }:
let
  confine = import ../modules/confinement.nix { inherit lib; };
  # Written by os/release/prepare-runtime.sh for a signed release only (OS3-R20).
  releaseVersion = ../payload/RELEASE-VERSION;
in {
  imports = [ ../modules/exit-router.nix ../modules/branding.nix ../modules/hardware.nix ../modules/hardware-check.nix ../modules/fonts.nix ../modules/minimal.nix ../modules/storage.nix ../modules/console.nix ../modules/display.nix ../modules/updates.nix ../modules/naming.nix ../modules/time-zone.nix ../modules/control.nix ../modules/remote.nix ../modules/password-lockout.nix ../modules/containers.nix ../modules/terminal.nix ../modules/resources.nix ../modules/execution.nix ../modules/builds.nix ];
  services.anima-os-control = {
    enable = true;
    publishConsoleSnapshot = true;
    package = import ../packages/control-package.nix { inherit pkgs workspaceRoot; };
  };
  services.anima-os-updates.releaseVersion = lib.mkIf (builtins.pathExists releaseVersion)
    (lib.removeSuffix "\n" (builtins.readFile releaseVersion));
  system.stateVersion = "26.05";
  boot.loader.systemd-boot.enable = true;
  boot.loader.systemd-boot.configurationLimit = 3;
  # The menu shows for 1 s; boot counting selects the fallback after a failed boot.
  boot.loader.timeout = 1;
  boot.loader.efi.canTouchEfiVariables = false;
  boot.initrd.systemd.enable = true;
  boot.initrd.availableKernelModules = [ "virtio_pci" "virtio_blk" "ahci" "nvme" "xhci_pci" "usb_storage" "sd_mod" ];
  boot.kernelParams = [ "console=tty0" "console=ttyS0,115200" "panic=10" ];
  boot.tmp.useTmpfs = true;
  fileSystems = {
    "/" = { device = "/dev/disk/by-label/ANIMA_OS"; fsType = "btrfs"; options = [ "subvol=@root" "compress=zstd" ]; };
    "/nix" = { device = "/dev/disk/by-label/ANIMA_OS"; fsType = "btrfs"; options = [ "subvol=@nix" "compress=zstd" ]; };
    "/var" = { device = "/dev/disk/by-label/ANIMA_OS"; fsType = "btrfs"; options = [ "subvol=@var" "compress=zstd" ]; };
    "/persist" = { device = "/dev/disk/by-label/ANIMA_OS"; fsType = "btrfs"; options = [ "subvol=@persist" "compress=zstd" ]; neededForBoot = true; };
    "/boot" = { device = "/dev/disk/by-label/ANIMA_EFI"; fsType = "vfat"; options = [ "umask=0077" ]; };
    "/home" = { device = "/persist/home"; fsType = "none"; options = [ "bind" ]; depends = [ "/persist" ]; neededForBoot = true; };
    "/etc/NetworkManager/system-connections" = { device = "/persist/network-connections"; fsType = "none"; options = [ "bind" ]; depends = [ "/persist" ]; neededForBoot = true; };
  };
  networking.networkmanager.enable = true;
  networking.networkmanager.dns = "systemd-resolved";
  # NetworkManager owns profiles; the supplicant must not touch /etc after root locks.
  networking.wireless.extraConfig = "update_config=0";
  # A cable with no DHCP made network-online.target, Docker and the boot health check wait 60 s.
  systemd.services.NetworkManager-wait-online.serviceConfig.ExecStart = [ "" "${pkgs.networkmanager}/bin/nm-online -s -q --timeout=10" ];
  services.resolved.enable = true;
  networking.firewall.enable = true;
  users.mutableUsers = false;
  users.users.root.hashedPassword = "!";
  users.users.admin = { isNormalUser = true; extraGroups = [ "wheel" "networkmanager" ]; hashedPasswordFile = "/persist/owner-password"; };
  users.users.anima-daemon = { isSystemUser = true; group = "anima-daemon"; };
  users.groups.anima-daemon = {};
  systemd.tmpfiles.rules = [ "d /var/lib/anima-link 0700 anima-daemon anima-daemon -" "d /var/lib/anima-daemon 0700 anima-daemon anima-daemon -" "d /persist/apps 0750 root root -" ];
  environment.systemPackages = [ (import ../packages/link-package.nix { inherit pkgs; }) daemonPackage.provenance ] ++ (with pkgs; [ daemonPackage btrfs-progs curl jq git vim nano tmux ])
    ++ import ../packages/local-tools.nix { inherit pkgs daemonPackage workspaceRoot; };
  environment.pathsToLink = [ "/share/anima-build" ];
  environment.etc."anima-smoke-image.tar.gz".source = import ./smoke-image.nix { inherit pkgs; };
  services.logind.settings.Login = { HandleLidSwitch = "ignore"; HandleLidSwitchExternalPower = "ignore"; IdleAction = "ignore"; };
  systemd.targets.sleep.enable = false;
  systemd.targets.suspend.enable = false;
  systemd.targets.hibernate.enable = false;
  systemd.services.anima-keymap = {
    wantedBy = [ "multi-user.target" ];
    after = [ "local-fs.target" "systemd-vconsole-setup.service" ];
    before = [ "getty.target" ];
    unitConfig.ConditionPathExists = "/persist/console.map";
    serviceConfig.Type = "oneshot";
    path = [ pkgs.kbd pkgs.coreutils ];
    script = "loadkeys /persist/console.map";
  };
  systemd.services.anima-root-lock = {
    wantedBy = [ "multi-user.target" ];
    after = [ "systemd-tmpfiles-setup.service" ];
    before = [ "anima-daemon.service" ];
    serviceConfig = { Type = "oneshot"; RemainAfterExit = true; TimeoutStartSec = "30s"; };
    path = [ pkgs.util-linux ];
    script = "mount -o remount,bind,ro /";
  };
  systemd.services.anima-daemon = {
    description = "Anima enrolled device monitoring";
    wantedBy = [ "multi-user.target" ];
    # The daemon and the link retry their connections. They do not wait for network-online.target,
    # so the boot health check, ordered after the daemon, does not wait for it either.
    after = [ "anima-root-lock.service" ];
    wants = [ "network-online.target" ];
    requires = [ "anima-root-lock.service" ];
    unitConfig.ConditionPathExists = "/var/lib/anima-daemon/daemon.json";
    environment.ANIMA_DAEMON_HOME = "/var/lib/anima-daemon";
    # Read gateway evidence locally from procfs and sysfs. Do not query internet location providers.
    environment.ANIMA_LOCATION_NETWORK = "0";
    path = [ pkgs.coreutils pkgs.util-linux ];
    serviceConfig = confine { addressFamilies = [ "AF_INET" "AF_INET6" "AF_UNIX" ]; unprivileged = true; } // {
      ExecStart = "${daemonPackage}/bin/anima-daemon run";
      User = "anima-daemon"; Group = "anima-daemon";
      Restart = "on-failure"; RestartSec = 10;
      StateDirectory = "anima-daemon"; StateDirectoryMode = "0700";
      ProtectClock = true;
      SocketBindDeny = "any";
      IPAddressDeny = "any";
      IPAddressAllow = [ "localhost" "100.64.0.0/10" "10.0.0.0/8" "172.16.0.0/12" "192.168.0.0/16" "fc00::/7" ];
    };
  };
  systemd.services.anima-link = {
    environment.ANIMA_OS_UPDATE_LINK = "1";
    description = "Anima persistent private hub link";
    wantedBy = [ "multi-user.target" ];
    wants = [ "network-online.target" ];
    before = [ "anima-daemon.service" ];
    unitConfig.ConditionPathExists = "/var/lib/anima-link/device.json";
    # The link is a user-space WireGuard node: no TUN device and no capability. It reaches the
    # hub, the relays, its peers and the local web interfaces, so it keeps every address, and
    # AF_NETLINK lets it follow the routes of the host.
    serviceConfig = confine {
      writable = [ "/var/lib/anima-link" "/var/lib/anima-daemon" ];
      addressFamilies = [ "AF_INET" "AF_INET6" "AF_UNIX" "AF_NETLINK" ];
      unprivileged = true;
    } // {
      User = "anima-daemon"; Group = "anima-daemon";
      SupplementaryGroups = [ "anima-update-link" ];
      ExecStart = "${import ../packages/link-package.nix { inherit pkgs; }}/bin/anima-link device -state /var/lib/anima-link -daemon-socket /var/lib/anima-daemon/link.sock";
      Restart = "on-failure"; RestartSec = 5;
    };
  };
  services.journald.extraConfig = "SystemMaxUse=128M";
  systemd.targets.reboot.unitConfig = { JobTimeoutSec = "60s"; JobTimeoutAction = "reboot-force"; };
  systemd.settings.Manager = { RuntimeWatchdogSec = "20s"; RebootWatchdogSec = "60s"; };
  environment.etc."anima-preview".text = "AnimaOS supports private device access, Docker hosting, managed workspaces and builds. Podman is available for migration.\n";
}
