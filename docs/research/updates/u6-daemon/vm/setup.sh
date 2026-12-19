#!/bin/bash
# U6-daemon VM run: installs the daemon of release 0.3.0 with the shipped system units, the fake hub on the
# link socket, and enrols the daemon. Run as root on the disposable VM only, from /opt/u6.
set -euo pipefail
here=/opt/u6
programs=/usr/local/lib/anima-daemon

id anima-daemon >/dev/null 2>&1 || useradd --system --home-dir /var/lib/anima-daemon --shell /usr/sbin/nologin anima-daemon
install -d -m 0755 "$programs"
install -d -o anima-daemon -g anima-daemon -m 0700 /var/lib/anima-daemon /var/lib/anima-fakehub
cp -r "$here/releases" /var/lib/anima-fakehub/releases
chown -R anima-daemon:anima-daemon /var/lib/anima-fakehub
install -m 0755 "$here/anima-daemon-0.3.0" "$programs/anima-daemon"
ln -f "$programs/anima-daemon" "$programs/anima-daemon.updater"

# The shipped units; the daemon unit runs the program of the update layout (U3 record, task U28).
sed 's#^ExecStart=/usr/local/bin/anima-daemon run#ExecStart=/usr/local/lib/anima-daemon/anima-daemon run#' \
  "$here/units/anima-daemon.system.unit" >/etc/systemd/system/anima-daemon.service
grep -qx 'ExecStart=/usr/local/lib/anima-daemon/anima-daemon run' /etc/systemd/system/anima-daemon.service
install -m 0644 "$here/units/anima-daemon-update.system.unit" /etc/systemd/system/anima-daemon-update.service
install -m 0644 "$here/units/anima-daemon-update.system.path" /etc/systemd/system/anima-daemon-update.path
install -m 0755 "$here/fakehub.py" /usr/local/lib/anima-fakehub.py
cat >/etc/systemd/system/anima-fakehub.service <<'UNIT'
[Unit]
Description=U6-daemon VM run: the fake hub on the link socket
Before=anima-daemon.service
[Service]
User=anima-daemon
Group=anima-daemon
ExecStart=/usr/bin/python3 /usr/local/lib/anima-fakehub.py
Restart=always
RestartSec=1
[Install]
WantedBy=multi-user.target
UNIT
systemctl daemon-reload
systemctl enable --now anima-fakehub.service
systemctl enable anima-daemon-update.service
systemctl enable --now anima-daemon-update.path
for _ in $(seq 50); do [ -S /var/lib/anima-daemon/link.sock ] && break; sleep 0.2; done

# A code of 16 random bytes (K8 Section 3); the fake hub takes any code.
code="anima_enrol_$(head -c 16 /dev/urandom | base64 -w0 | tr '+/' '-_' | tr -d '=')"
printf '%s\n' "$code" | runuser -u anima-daemon -- env ANIMA_DAEMON_HOME=/var/lib/anima-daemon \
  "$programs/anima-daemon" enrol - --hub unix:/var/lib/anima-daemon/link.sock
systemctl enable --now anima-daemon.service
