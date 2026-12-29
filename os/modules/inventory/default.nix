# H348. One fixed query per socket. No input bytes or environment from the
# SSH session reach the system Docker client.
{ lib, pkgs, ... }:
let
  confine = import ../confinement.nix { inherit lib; };
  queries = [ "containers" "storage" "networks" "updates" ];
  units = suffix: make: lib.listToAttrs (map (query:
    lib.nameValuePair "anima-inventory-${query}${suffix}" (make query)
  ) queries);
  reader = query: pkgs.writeShellScript "anima-inventory-${query}" ''
    set -eu
    docker() {
      ${pkgs.coreutils}/bin/env -i HOME=/var/empty ${pkgs.docker}/bin/docker \
        --config /etc/anima/docker-client --host unix:///run/docker.sock "$@"
    }
    # A failed step of an && chain must never emit the completion record.
    ${builtins.replaceStrings ["\n"] [" "] (builtins.readFile (./. + "/${query}.sh"))} || exit 1
    printf '%s\n' ANIMA_INVENTORY_COMPLETE
  '';
  client = pkgs.writeShellApplication {
    name = "anima-inventory";
    runtimeInputs = [ pkgs.socat pkgs.gawk ];
    text = builtins.readFile ./client.sh;
  };
in {
  users.groups.anima-inventory = {};
  users.users.admin.extraGroups = [ "anima-inventory" ];
  environment.systemPackages = [ client ];
  systemd.sockets = units "" (query: {
    wantedBy = [ "sockets.target" ];
    socketConfig = {
      ListenStream = "/run/anima-inventory-${query}.sock";
      SocketMode = "0660";
      SocketGroup = "anima-inventory";
      Accept = true;
      MaxConnections = 4;
    };
  });
  systemd.services = units "@" (query: {
    description = "Anima OS read-only Docker inventory for ${query}";
    serviceConfig = confine {} // {
      ExecStart = reader query;
      StandardInput = "null";
      StandardOutput = "socket";
      StandardError = "null";
      RuntimeMaxSec = "29s";
      MemoryMax = "192M";
      TasksMax = 32;
      InaccessiblePaths = [ "-/persist" "-/var/lib/anima-daemon" "-/var/lib/anima-link" ];
    };
  });
}
