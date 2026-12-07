{ config, lib, pkgs, workspaceRoot ? ../.., ... }:
let
  session = import ../packages/session-package.nix { inherit pkgs workspaceRoot; };
  signIn = import ../packages/xrdp-sign-in { inherit pkgs; };

in {
  environment.etc."anima/remote-access.json".text = builtins.toJSON {
    sshUser = "admin";
    rdpUser = "admin";
    vncUser = "admin";
  };
  systemd.services.anima-daemon.after = [ "sshd.service" "xrdp.service" "anima-vnc.service" ];
  services.openssh = {
    enable = true;
    openFirewall = false;
    listenAddresses = [ { addr = "127.0.0.1"; } { addr = "::1"; } ];
    hostKeys = [ { path = "/persist/ssh/ssh_host_ed25519_key"; type = "ed25519"; } ];
    settings = {
      PermitRootLogin = "no";
      AllowUsers = [ "admin" ];
      PasswordAuthentication = true;
      KbdInteractiveAuthentication = false;
    };
  };
  services.xrdp = {
    enable = true;
    package = signIn.package;
    openFirewall = false;
    sslCert = "/persist/rdp/cert.pem";
    sslKey = "/persist/rdp/key.pem";
    defaultWindowManager = "exit 1";
    extraConfDirCommands = ''
      substituteInPlace $out/xrdp.ini \
        --replace-fail 'port=3389' 'port=tcp://127.0.0.1:3389' \
        --replace-fail 'security_layer=negotiate' 'security_layer=tls'
      # Retain global/logging/channel settings, then replace every desktop target.
      sed -i '/^\[Xorg\]/,$d' $out/xrdp.ini
      cat >> $out/xrdp.ini <<'CONSOLE'
      [Anima]
      name=Anima shared console
      lib=libvnc.so
      username=ask
      password=ask
      pamusername=same
      pampassword=same
      ip=127.0.0.1
      port=/run/anima-console/framebuffer.sock
      disabled_encodings_mask=1
      CONSOLE
      # The sign-in window in the console's colours and spacing (os/console/style.css). The
      # patched xrdp draws text in "black", fields in "white", buttons in "grey", field borders
      # in "dark_grey", other borders in "dark_blue" and the accent in "blue". xrdp scales the
      # sizes with the height of the font.
      set_key() {
        sed -i -E "s|^#?$1=.*|$1=$2|" $out/xrdp.ini
        grep -qx "$1=$2" $out/xrdp.ini
      }
      set_key fv1_select 0:${signIn.font}/plex-sans.fv1
      set_key black e6e7e9
      set_key white 16181b
      set_key grey 23262b
      set_key dark_grey 6b737e
      set_key blue 88c0d0
      set_key dark_blue 353941
      set_key ls_top_window_bg_color 101216
      set_key ls_bg_color 1b1d21
      set_key ls_background_image ${signIn.screen}
      set_key ls_background_transform zoom
      set_key ls_logo_filename ${signIn.header}
      set_key ls_logo_transform none
      set_key ls_logo_x_pos 32
      set_key ls_logo_y_pos 32
      set_key ls_width 400
      set_key ls_height 350
      set_key ls_label_x_pos 32
      set_key ls_label_width 88
      set_key ls_input_x_pos 120
      set_key ls_input_width 248
      set_key ls_input_y_pos 114
      set_key ls_btn_ok_x_pos 272
      set_key ls_btn_ok_y_pos 278
      set_key ls_btn_ok_width 96
      set_key ls_btn_ok_height 40
      set_key ls_btn_cancel_x_pos 166
      set_key ls_btn_cancel_y_pos 278
      set_key ls_btn_cancel_width 96
      set_key ls_btn_cancel_height 40
      substituteInPlace $out/sesman.ini \
        --replace-fail 'AllowRootLogin=true' 'AllowRootLogin=false' \
        --replace-fail 'AlwaysGroupCheck=false' 'AlwaysGroupCheck=true' \
        --replace-fail 'TerminalServerUsers=tsusers' 'TerminalServerUsers=wheel'
    '';
  };
  # The module's --port argument overrides the loopback address in xrdp.ini.
  systemd.services.xrdp.serviceConfig.ExecStart = lib.mkForce
    "${config.services.xrdp.package}/bin/xrdp --nodaemon --config ${config.services.xrdp.confDir}/xrdp.ini";
  systemd.services.xrdp.serviceConfig.KillMode = lib.mkForce "control-group";
  systemd.services.xrdp.after = [ "anima-shared-session.service" ];
  systemd.services.xrdp.requires = [ "anima-shared-session.service" ];
  security.pam.services.xrdp-sesman.allowNullPassword = lib.mkForce false;
  systemd.services.anima-remote-access = {
    description = "Initialize private remote access defaults";
    wantedBy = [ "multi-user.target" ];
    after = [ "systemd-tmpfiles-setup.service" ];
    before = [ "anima-link.service" ];
    unitConfig.RequiresMountsFor = "/persist /var/lib/anima-link";
    serviceConfig = {
      Type = "oneshot";
      UMask = "0077";
      StateDirectory = "anima-remote-defaults";
      StateDirectoryMode = "0700";
    };
    script = "${session}/bin/anima-os-session remote-access-init";
  };
  systemd.services.anima-link = {
    requires = [ "anima-remote-access.service" ];
    after = [ "anima-remote-access.service" ];
  };
  systemd.tmpfiles.rules = [
    "d /persist/ssh 0700 root root -"
    "d /persist/rdp 0750 root xrdp -"
  ];
}
