# The device time zone (OS5-A6, OD-AOS21, OD-AOS22). The zone in use is an IANA name in
# /persist/anima-time-zone, applied at each start and after each change. The device finds it by
# itself: after it has a network, each day and at each network change, it asks one HTTPS lookup
# for the zone of its public address. An owner's zone (`anima-time-zone set ZONE`, which also
# writes /persist/anima-time-zone.owner) always wins: detection never writes over it. Until a
# zone is known, and for a missing file or a name the image has no zone for, the device uses UTC.
# The root stays read-only: /etc/localtime points into /run, where the apply unit links the zone.
#
# Threat model: the lookup sends the public address of the device (as each HTTPS request does)
# and the fixed User-Agent "AnimaOS-TimeZone/1"; no identity, no host name, no cookie. A hostile
# or wrong answer can only name a zone that the image holds: the answer is read up to 64 bytes,
# must match the name rules below and must exist under /etc/zoneinfo, or it is dropped and the
# zone stays as it was. It can move the 03:00 window to the 03:00 of a different valid zone; it
# cannot stop updates, read a file or run a command. The answer is never logged beyond its name.
{ config, lib, pkgs, ... }:
let
  cfg = config.services.anima-time-zone;
  # The rules of a zone name, shared by apply, detect and set: a short relative name of letters,
  # digits, "_", "+", "-" and "/", with no "..", that names a file of the image's zoneinfo.
  valid = ''
    valid() {
      case "$1" in
        ""|/*|*..*|*[!A-Za-z0-9_+/-]*) return 1 ;;
      esac
      [ "''${#1}" -le 64 ] && [ -f "/etc/zoneinfo/$1" ]
    }
  '';
  read = file: ''${pkgs.coreutils}/bin/head -c 65 ${file} | ${pkgs.coreutils}/bin/head -n 1 | ${pkgs.coreutils}/bin/tr -d '\r\n' '';
  write = ''
    write() {
      printf '%s\n' "$1" > /persist/anima-time-zone.next
      ${pkgs.coreutils}/bin/chmod 0644 /persist/anima-time-zone.next
      ${pkgs.coreutils}/bin/sync /persist/anima-time-zone.next
      ${pkgs.coreutils}/bin/mv -T /persist/anima-time-zone.next /persist/anima-time-zone
    }
  '';
  apply = pkgs.writeShellScript "anima-time-zone-apply" ''
    set -eu
    ${valid}
    zone=UTC
    if [ -f /persist/anima-time-zone ]; then
      name=$(${read "/persist/anima-time-zone"})
      if valid "$name"; then zone=$name; else echo "anima-time-zone: the saved time zone is not valid; UTC is used"; fi
    fi
    ${pkgs.coreutils}/bin/mkdir -p /run/anima-time-zone
    ${pkgs.coreutils}/bin/ln -sfn "/etc/zoneinfo/$zone" /run/anima-time-zone/localtime.next
    ${pkgs.coreutils}/bin/mv -T /run/anima-time-zone/localtime.next /run/anima-time-zone/localtime
    echo "anima-time-zone: $zone"
  '';
  detect = pkgs.writeShellScript "anima-time-zone-detect" ''
    set -eu -o pipefail
    ${valid}
    ${write}
    [ -e /persist/anima-time-zone.owner ] && { echo "anima-time-zone: the owner chose the zone"; exit 0; }
    answer=$(${pkgs.curl}/bin/curl --silent --fail --proto =https --tlsv1.2 --max-redirs 0 \
      --connect-timeout 10 --max-time 20 --max-filesize 64 --user-agent AnimaOS-TimeZone/1 \
      ${lib.escapeShellArg cfg.lookup} | ${pkgs.coreutils}/bin/head -c 65 | ${pkgs.coreutils}/bin/head -n 1 \
      | ${pkgs.coreutils}/bin/tr -d '\r\n') || { echo "anima-time-zone: the lookup did not answer; the zone stays"; exit 0; }
    if ! valid "$answer"; then echo "anima-time-zone: the lookup gave no zone of this image; the zone stays"; exit 0; fi
    current=$( [ -f /persist/anima-time-zone ] && ${read "/persist/anima-time-zone"} || true )
    [ "$answer" = "$current" ] && exit 0
    write "$answer"
    ${pkgs.systemd}/bin/systemctl restart anima-time-zone.service
    echo "anima-time-zone: detected $answer"
  '';
  owner = pkgs.writeShellScriptBin "anima-time-zone" ''
    set -eu
    ${valid}
    ${write}
    [ "$(${pkgs.coreutils}/bin/id -u)" = 0 ] || { echo "Local owner authentication required." >&2; exit 1; }
    case "''${1:-}" in
      set)
        valid "''${2:-}" || { echo "Choose a time zone of this image, for example Europe/Berlin." >&2; exit 2; }
        write "$2"; : > /persist/anima-time-zone.owner
        ${pkgs.systemd}/bin/systemctl restart anima-time-zone.service ;;
      auto)
        ${pkgs.coreutils}/bin/rm -f /persist/anima-time-zone.owner
        ${pkgs.systemd}/bin/systemctl start anima-time-zone-detect.service ;;
      *) echo "Choose anima-time-zone set ZONE or anima-time-zone auto." >&2; exit 2 ;;
    esac
  '';
in
{
  options.services.anima-time-zone.lookup = lib.mkOption {
    type = lib.types.str;
    default = "https://ipapi.co/timezone/";
    description = "The HTTPS address that answers with the IANA time zone of the caller's public address, as plain text.";
  };
  config = {
    time.timeZone = null;
    environment.etc.localtime.source = "/run/anima-time-zone/localtime";
    environment.systemPackages = [ owner ];
    systemd.services.anima-time-zone = {
      description = "Apply the device time zone";
      wantedBy = [ "sysinit.target" ];
      before = [ "sysinit.target" "time-set.target" ];
      after = [ "local-fs.target" ];
      # No start limit: `anima-time-zone set` and the lookup start it again at each change, and a
      # few changes within 10 s must not leave the zone of the change before.
      unitConfig = { DefaultDependencies = false; StartLimitIntervalSec = 0; };
      serviceConfig = { Type = "oneshot"; RemainAfterExit = true; ExecStart = apply; };
    };
    systemd.services.anima-time-zone-detect = {
      description = "Find the device time zone from its network";
      wants = [ "network-online.target" ];
      after = [ "network-online.target" "anima-time-zone.service" ];
      serviceConfig = { Type = "oneshot"; ExecStart = detect; TimeoutStartSec = "1min"; };
    };
    systemd.timers.anima-time-zone-detect = {
      wantedBy = [ "timers.target" ];
      timerConfig = { OnBootSec = "2min"; OnUnitActiveSec = "1d"; RandomizedDelaySec = "10min"; };
    };
    # A new network can be a new place: look again when a connection comes up.
    networking.networkmanager.dispatcherScripts = lib.mkIf config.networking.networkmanager.enable [{
      type = "basic";
      source = pkgs.writeShellScript "anima-time-zone-network" ''
        [ "$2" = up ] && ${pkgs.systemd}/bin/systemctl start --no-block anima-time-zone-detect.service || true
      '';
    }];
  };
}
