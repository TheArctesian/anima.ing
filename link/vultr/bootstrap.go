package vultr

import (
	"encoding/base64"
	"fmt"
	"regexp"
	"strings"
)

// The desktop verifies the signed release record before making a paid request.
// Only the one-use invite goes to the guest. Never send the provider token.
func (r Request) bootstrap() (string, error) {
	if !regexp.MustCompile(`^[0-9]+\.[0-9]+\.[0-9]+$`).MatchString(r.Version) ||
		!regexp.MustCompile("^[a-f0-9]{64}$").MatchString(r.Digest) ||
		!strings.HasPrefix(r.Invite, "anima-invite.1.") || len(r.Invite) > 8192 {
		return "", errInput
	}
	script := fmt.Sprintf(`#!/bin/sh
set -eu
umask 077
useradd --system --create-home --home-dir /var/lib/anima-exit anima-exit
cd /var/lib/anima-exit
install -d -m 700 -o anima-exit state
python3 - <<'PY'
import urllib.request
request = urllib.request.Request("https://releases.anima.ing/linux-x86_64/%s/anima-link",headers={"User-Agent":"Anima-Link (managed VPN enrollment)"})
with urllib.request.urlopen(request, timeout=90) as response:
    with open("link.download","wb") as out:
        out.write(response.read(268435457))
PY
echo '%s  link.download' | sha256sum -c -
install -m 755 link.download /usr/local/bin/anima-link
rm link.download
echo '%s' | base64 -d | runuser -u anima-exit -- /usr/local/bin/anima-link join -state /var/lib/anima-exit/state
cat >/etc/systemd/system/anima-exit.service <<'UNIT'
[Unit]
After=network-online.target
Wants=network-online.target
[Service]
User=anima-exit
ExecStart=/usr/local/bin/anima-link device -state /var/lib/anima-exit/state
Restart=always
RestartSec=5
NoNewPrivileges=yes
PrivateTmp=yes
[Install]
WantedBy=multi-user.target
UNIT
systemctl daemon-reload
systemctl enable --now anima-exit.service
`, r.Version, r.Digest, base64.StdEncoding.EncodeToString([]byte(r.Invite+"\n")))
	return base64.StdEncoding.EncodeToString([]byte(script)), nil
}
