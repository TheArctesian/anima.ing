# D18-ATLAS-NODE. Only the daemon can trigger one fixed lookup. The service
# reads no request bytes and has neither the daemon's identity nor its state.
{ lib, pkgs, ... }:
let
  confine = import ../confinement.nix { inherit lib; };
  socket = "/run/anima-location.sock";
  lookup = pkgs.writeShellScript "anima-location" ''
    set -eu
    reply=$(${pkgs.curl}/bin/curl -q --silent --fail --noproxy '*' --proto '=https' \
      --max-time 6 --max-filesize 16384 --location --max-redirs 0 https://ip.guide/)
    printf '%s' "$reply" | ${pkgs.jq}/bin/jq -ces '
      select(length == 1) | .[0].location |
      select((.latitude | type) == "number" and (.longitude | type) == "number") |
      [.latitude, .longitude, (.city | type == "string")]'
  '';
in {
  systemd.services.anima-daemon.environment.ANIMA_LOCATION_NETWORK = "appliance";
  systemd.sockets.anima-location = {
    wantedBy = [ "sockets.target" ];
    socketConfig = {
      ListenStream = socket;
      SocketMode = "0660";
      SocketGroup = "anima-daemon";
      Accept = true;
      MaxConnections = 1;
    };
  };
  systemd.services."anima-location@" = {
    description = "One approximate network location for Anima OS";
    serviceConfig = confine { unprivileged = true; addressFamilies = [ "AF_INET" "AF_INET6" "AF_UNIX" ]; } // {
      ExecStart = lookup;
      DynamicUser = true;
      User = "anima-location";
      StandardInput = "null";
      StandardOutput = "socket";
      StandardError = "null";
      RuntimeMaxSec = "8s";
      SocketBindDeny = "any";
      InaccessiblePaths = [ "-/var/lib/anima-daemon" "-/var/lib/anima-link" "-/persist" ];
    };
  };
}
