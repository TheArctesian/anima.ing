#!/bin/bash
# U3 research: installs the proposed units and the fixture program on a disposable VM, as root.
# `install.sh setup` once; `install.sh reset` before each case. Never run it on a real machine.
set -euo pipefail
here=/opt/u3
programs=/usr/local/lib/anima-daemon

reset() {
  systemctl stop anima-daemon-update.service anima-daemon.service 2>/dev/null || true
  rm -rf /etc/systemd/system/anima-daemon.service.d /etc/systemd/system/anima-daemon-update.service.d
  systemctl daemon-reload
  systemctl reset-failed anima-daemon.service anima-daemon-update.service 2>/dev/null || true
  rm -f "$programs"/anima-daemon.previous "$programs"/*.link "$programs"/*.new "$programs"/probe
  install -m 0755 "$here/candidates/1.0.0-good" "$programs/anima-daemon"
  ln -f "$programs/anima-daemon" "$programs/anima-daemon.updater"
  rm -rf /var/lib/anima-daemon-update/* /var/lib/anima-daemon/update/* /var/lib/anima-daemon/check/*
  install -d -m 0755 /var/lib/anima-daemon-update
  echo '{"version": "1.0.0"}' >/var/lib/anima-daemon-update/version.json
  systemctl start anima-daemon.service anima-daemon-update.path
  for _ in $(seq 100); do
    if grep -q '^1.0.0 ' /var/lib/anima-daemon/check/good 2>/dev/null; then return 0; fi
    sleep 0.1
  done
  echo "the baseline daemon did not pass its check" >&2
  return 1
}

setup() {
  id anima-daemon >/dev/null 2>&1 || useradd --system --home-dir /var/lib/anima-daemon --shell /usr/sbin/nologin anima-daemon
  install -d -m 0755 "$programs"
  install -d -o anima-daemon -g anima-daemon -m 0700 /var/lib/anima-daemon /var/lib/anima-daemon/update /var/lib/anima-daemon/check
  install -m 0644 "$here/anima-daemon.unit" /etc/systemd/system/anima-daemon.service
  install -m 0644 "$here/anima-daemon-update.unit" /etc/systemd/system/anima-daemon-update.service
  install -m 0644 "$here/anima-daemon-update.path.unit" /etc/systemd/system/anima-daemon-update.path
  install -m 0755 "$here/candidates/1.0.0-good" "$programs/anima-daemon"
  ln -f "$programs/anima-daemon" "$programs/anima-daemon.updater"
  systemctl daemon-reload
  systemctl enable anima-daemon.service anima-daemon-update.service anima-daemon-update.path
  # A listener in the VM's own network namespace, for the network probes.
  systemd-run --unit=u3-listener --property=Restart=always python3 -m http.server 7777 --bind 0.0.0.0 >/dev/null
  reset
}

# The daemon's side of a request: as the daemon account, stage the file, then rename the request into place.
ask() {
  local candidate="$here/candidates/$1"
  local size digest
  size=$(stat -c %s "$candidate")
  digest=$(sha256sum "$candidate" | cut -d' ' -f1)
  runuser -u anima-daemon -- sh -c "cp '$candidate' /var/lib/anima-daemon/update/staged.tmp &&
    mv /var/lib/anima-daemon/update/staged.tmp /var/lib/anima-daemon/update/staged &&
    printf '{\"version\": \"%s\", \"sha256\": \"%s\", \"size\": %s}' '${1%%-*}' '$digest' '$size' >/var/lib/anima-daemon/update/request.tmp &&
    mv /var/lib/anima-daemon/update/request.tmp /var/lib/anima-daemon/update/request"
}

"$@"
