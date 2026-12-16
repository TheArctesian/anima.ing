# Keep the operator's route adapter separate from the existing Link identity.
{ pkgs, ... }:
let
  archive = pkgs.fetchurl {
    url = "https://github.com/SagerNet/sing-box/releases/download/v1.14.9/sing-box-1.14.9-linux-amd64.tar.gz";
    sha256 = "24cadd90f6907ea0c5786a7dd61a3bfc1aa6b6fd0c4455fcf8737b57f6018f33";
  };
  adapter = pkgs.runCommand "anima-exit-router" { } ''
    mkdir -p $out/bin
    install -m755 ${../payload/anima-exit-router} $out/bin/router
    tar -xzf ${archive} sing-box-1.14.9-linux-amd64/sing-box
    install -m755 sing-box-1.14.9-linux-amd64/sing-box $out/bin/sing-box
  '';
in {
  systemd.services.anima-exit = {
    description = "Anima system VPN route adapter";
    wantedBy = [ "multi-user.target" ];
    after = [ "systemd-user-sessions.service" ];
    serviceConfig = {
      Restart = "on-failure";
      RuntimeDirectory = "anima-exit";
      NoNewPrivileges = true;
      PrivateTmp = true;
      ProtectHome = true;
      ProtectSystem = "strict";
      ReadWritePaths = [ "/run/anima-exit" ];
      CapabilityBoundingSet = [ "CAP_NET_ADMIN" "CAP_NET_RAW" "CAP_CHOWN" "CAP_DAC_OVERRIDE" "CAP_NET_BIND_SERVICE" ];
    };
    script = ''
      exec ${adapter}/bin/router "$(${pkgs.coreutils}/bin/id -u admin)"
    '';
  };
}
