#!/bin/sh
# From warp-tech/warpgate@da7a82e tests/images/rdp-server/entrypoint.sh (Apache-2.0, see ../NOTICE).
# Anima changed it in 2026: it writes the fingerprint of the certificate where the tests read it.
#
# Runs xrdp and sesman in the foreground (no systemd in a container). The Debian package makes
# the TLS certificate when it is installed.
set -e

mkdir -p /var/run/xrdp
rm -f /var/run/xrdp/*.pid 2>/dev/null || true

# RSA keys for RDP security (the gateway never uses it; xrdp wants the file).
[ -f /etc/xrdp/rsakeys.ini ] || xrdp-keygen xrdp auto >/dev/null 2>&1 || true

# The SHA-256 of the certificate, in the form the hub sends as `cert-fingerprints`.
openssl x509 -in /etc/xrdp/cert.pem -noout -fingerprint -sha256 \
    | sed 's/^[^=]*=/sha256:/' > /fingerprint

echo "rdp-server: starting xrdp-sesman + xrdp on :3389" >&2
xrdp-sesman -n &
# Let sesman open its control socket before xrdp dials it.
sleep 1
exec xrdp -n
