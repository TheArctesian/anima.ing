{ config, pkgs, lib, workspaceRoot ? ../.., ... }:
let
  session = import ../packages/session-package.nix { inherit pkgs workspaceRoot; };
  python = import ../packages/console-python.nix { inherit pkgs; };
  source = pkgs.runCommand "anima-local-console-source" {} ''
    mkdir -p $out
    cp ${../console}/app.py ${../console}/signin.py ${../console}/screen.py ${../console}/physical_control.py \
      ${../console}/terminal.py ${../console}/session_lock.py ${../console}/telemetry_snapshot.py \
      ${../console}/remote_status.py ${../console}/auto_lock.py ${../console}/input_idle.py \
      ${../console}/operations.py ${../console}/panel_scale.py ${../console}/physical_record.py \
      ${../display}/scale.py ${../console}/*.js ${../console}/*.html ${../console}/*.css $out/
    cp ${../branding/hero.png} $out/hero.png
    cp ${../branding/wordmark.svg} $out/wordmark.svg
  '';
  privileged = pkgs.writeShellApplication {
    name = "anima-console-privileged";
    runtimeInputs = with pkgs; [ networkmanager systemd util-linux xrandr xinput coreutils ];
    text = ''
      ${lib.optionalString config.services.anima-os-control.enable "export ANIMA_OS_CONTROL=${config.services.anima-os-control.package}/bin/anima-osd"}
      # The bridge reads only the replies on stdout; the reasons of failed steps go to the journal.
      exec ${session}/bin/anima-os-session 2> >(systemd-cat -t anima-os-session)
    '';
  };
  console = pkgs.writeShellApplication {
    name = "anima-console";
    # xprintidle reads the input idle time of the shared display for the automatic lock.
    runtimeInputs = [ python pkgs.xset pkgs.xprintidle ];
    text = ''
      ulimit -c 0
      export QT_FONT_DPI=96
      # The console scales itself from the live panel size (panel_scale.py), not at start.
      export QT_PLUGIN_PATH="${pkgs.qt6.qtbase}/${pkgs.qt6.qtbase.qtPluginPrefix}"
      export QTWEBENGINE_RESOURCES_PATH="${pkgs.qt6.qtwebengine}/resources"
      export QTWEBENGINE_LOCALES_PATH="${pkgs.qt6.qtwebengine}/qtwebengine_locales"
      export QTWEBENGINEPROCESS_PATH="${pkgs.qt6.qtwebengine}/libexec/QtWebEngineProcess"
      exec python3 ${source}/app.py
    '';
  };
in {
  imports = [ ./shared-console.nix ];
  services.xserver.enable = true;
  services.xserver.windowManager.openbox.enable = true;
  services.xserver.displayManager.lightdm.enable = true;
  services.displayManager.defaultSession = "none+openbox";
  services.displayManager.autoLogin = { enable = true; user = "admin"; };
  environment.systemPackages = [ console privileged pkgs.xdotool ];
  fonts.packages = [ pkgs.ibm-plex ];
  systemd.tmpfiles.rules = [ "d /persist/anima-console-activity 0700 root root -" ];
  security.sudo.extraConfig = ''
    Defaults:admin timestamp_timeout=0,passwd_tries=1
  '';
  services.xserver.displayManager.sessionCommands = ''
    ${pkgs.xset}/bin/xset s off -dpms
    ${pkgs.xsetroot}/bin/xsetroot -solid '#1B1D21'
    (while true; do /run/current-system/sw/bin/anima-physical-console; sleep 1; done) &
  '';
  environment.etc."xdg/openbox/rc.xml".text = ''
    <openbox_config xmlns="http://openbox.org/3.4/rc"><applications><application class="*"><decor>no</decor></application></applications><keyboard/><mouse/><menu/></openbox_config>
  '';
}
