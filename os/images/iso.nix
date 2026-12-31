{ lib, pkgs, modulesPath, installedSystems, workspaceRoot ? ../.., ... }:
let
  installerProgram = import ../packages/installer-package.nix { inherit pkgs workspaceRoot; };
  # The installed system of each set of hardware profiles; the installer takes the one of the GPUs.
  systems = pkgs.writeText "anima-install-systems.json" (builtins.toJSON installedSystems);
  installer = pkgs.writeShellApplication {
    name = "anima-install";
    runtimeInputs = [ installerProgram pkgs.util-linux ];
    text = ''
      exec 9>/run/anima-installer.lock
      flock --nonblock 9 || { echo "Another installer is open. Close it before starting installation." >&2; exit 1; }
      exec ${installerProgram}/bin/anima-os-install install --systems ${systems}
    '';
  };
  gui = import ../installer/calamares.nix { inherit pkgs lib systems installerProgram; };
in {
  imports = [ "${modulesPath}/installer/cd-dvd/installation-cd-graphical-base.nix" ../modules/branding.nix ../modules/hardware.nix ../modules/fonts.nix ../modules/minimal.nix ./live-desktop.nix ../modules/display.nix
    ../profiles/amd.nix ../profiles/intel.nix ../profiles/nvidia.nix ];
  networking.hostName = lib.mkForce "anima-live";
  # NetworkManager enables wpa_supplicant for its D-Bus Wi-Fi backend.
  # Forcing wireless off also removes that service and leaves adapters unavailable.
  networking.networkmanager.enable = true;
  networking.useDHCP = lib.mkForce false;
  services.openssh.enable = lib.mkForce false;
  services.getty.autologinUser = lib.mkForce "root";
  boot.kernelParams = [ "console=tty0" "console=ttyS0,115200" ];
  environment.systemPackages = with pkgs; [
    jq util-linux lvm2 mdadm parted e2fsprogs ntfs3g btrfs-progs cryptsetup dosfstools
    installer installerProgram mkpasswd ckbcomp nano gui.launcher gui.desktop gui.calamares networkmanagerapplet xdotool
  ];
  environment.etc."anima-install-systems.json".source = systems;
  image.baseName = lib.mkForce "anima-os-x86_64";
  image.fileName = lib.mkForce "anima-os-x86_64.iso";
  boot.supportedFilesystems.zfs = lib.mkForce false;
  system.installer.channel.enable = false;
  # The installation media default is 10 s. 3 s is time to choose Safe graphics.
  boot.loader.timeout = lib.mkForce 3;
  # For a GPU whose kernel driver shows no picture. The installer keeps `nomodeset` in the
  # installed system, and each update keeps it after that.
  specialisation.safe-graphics.configuration = {
    isoImage.configurationName = "(Safe graphics)";
    boot.kernelParams = lib.mkAfter [ "nomodeset" "plymouth.enable=0" "systemd.show_status=true" "console=tty0" ];
  };
  # The media start on each GPU, so they keep nouveau and the firmware of the NVIDIA profile, and not
  # NVIDIA's driver, which turns nouveau off.
  services.xserver.videoDrivers = lib.mkForce [ "modesetting" "fbdev" ];
  isoImage.grubTheme = pkgs.runCommand "anima-grub-theme" {} ''
    mkdir -p $out
    cp ${../branding/grub-theme.txt} $out/theme.txt
    cp ${pkgs.grub2}/share/grub/unicode.pf2 $out/unicode.pf2
  '';
  isoImage.efiSplashImage = ../branding/boot.png;
  isoImage.splashImage = ../branding/boot.png;
  isoImage.volumeID = "ANIMA_INSTALL";
  isoImage.squashfsCompression = "zstd -Xcompression-level 19";
  isoImage.storeContents = builtins.attrValues installedSystems;
  services.xserver.windowManager.openbox.enable = true;
  services.xserver.displayManager.lightdm.enable = true;
  services.displayManager.defaultSession = "none+openbox";
  programs.nm-applet.enable = false;
  users.users.nixos.name = "anima";
  services.displayManager.autoLogin = { enable = true; user = "anima"; };
  # Start the installer as soon as openbox manages the screen, at most 5 s after the session.
  services.xserver.displayManager.sessionCommands = ''
    (
      for attempt in $(seq 50); do
        ${pkgs.xprop}/bin/xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q 'window id' && break
        sleep 0.1
      done
      ${gui.launcher}/bin/anima-setup
    ) &
  '';
  system.activationScripts.animaDesktop = {
    deps = [ "users" "groups" ];
    text = ''
    mkdir -p /home/anima/Desktop /home/anima/.config/autostart
    cp ${gui.desktop}/share/applications/anima-setup.desktop /home/anima/Desktop/
    cp ${gui.desktop}/share/applications/anima-setup.desktop /home/anima/.config/autostart/
    chmod +x /home/anima/Desktop/anima-setup.desktop
    chown -R anima:users /home/anima/Desktop /home/anima/.config
  '';
  };
  system.stateVersion = "26.05";
}
