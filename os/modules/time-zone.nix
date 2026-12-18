# The device time zone (OS5-A6, OD-AOS21): an IANA name in /persist/anima-time-zone, applied at
# each start. A missing file or a name that the image has no zone for gives UTC. The unattended
# update window (03:00 for 120 minutes) is in this time. The root stays read-only: /etc/localtime
# points into /run, where this unit links the chosen zone of the image.
{ pkgs, ... }:
let
  apply = pkgs.writeShellScript "anima-time-zone" ''
    set -eu
    zone=UTC
    if [ -f /persist/anima-time-zone ]; then
      # One short line of letters, digits, "_", "+", "-" and "/" with no ".." and no leading "/".
      name=$(${pkgs.coreutils}/bin/head -c 64 /persist/anima-time-zone | ${pkgs.coreutils}/bin/tr -d '\n')
      case "$name" in
        ""|/*|*..*|*[!A-Za-z0-9_+/-]*) echo "anima-time-zone: the saved time zone is not valid; UTC is used" ;;
        *) if [ -f "/etc/zoneinfo/$name" ]; then zone=$name; else echo "anima-time-zone: no zone $name in this image; UTC is used"; fi ;;
      esac
    fi
    ${pkgs.coreutils}/bin/mkdir -p /run/anima-time-zone
    ${pkgs.coreutils}/bin/ln -sfn "/etc/zoneinfo/$zone" /run/anima-time-zone/localtime.next
    ${pkgs.coreutils}/bin/mv -T /run/anima-time-zone/localtime.next /run/anima-time-zone/localtime
    echo "anima-time-zone: $zone"
  '';
in
{
  time.timeZone = null;
  environment.etc.localtime.source = "/run/anima-time-zone/localtime";
  systemd.services.anima-time-zone = {
    description = "Apply the device time zone";
    wantedBy = [ "sysinit.target" ];
    before = [ "sysinit.target" "time-set.target" ];
    after = [ "local-fs.target" ];
    unitConfig.DefaultDependencies = false;
    serviceConfig = { Type = "oneshot"; RemainAfterExit = true; ExecStart = apply; };
  };
}
