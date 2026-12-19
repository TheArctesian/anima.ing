#!/bin/bash
# U28 research: makes a legacy daemon installation on a disposable VM, as `anima-daemon install
# --system` leaves it, and reads its state. Run as root inside the VM only; never on a real machine.
#   machine.sh setup      the account, the folder with an enrolment, the legacy program and unit
#   machine.sh state      one JSON line: the daemon unit, the layout and a digest of the folder
set -euo pipefail
here=/opt/u28
home=/var/lib/anima-daemon

setup() {
  useradd --system --user-group --no-create-home --home-dir "$home" --shell /usr/sbin/nologin anima-daemon
  install -d -o anima-daemon -g anima-daemon -m 0700 "$home" "$home/threads" "$home/threads/work"
  # Stand-ins for each kind of file the daemon keeps; none is a real secret.
  head -c 48 /dev/urandom | base64 >"$home/token"
  printf '{"hub":"https://hub.example","device":"00000000-0000-4000-8000-000000000028"}\n' >"$home/daemon.json"
  head -c 32 /dev/urandom >"$home/device-key"
  head -c 65536 /dev/urandom >"$home/buffer.jsonl"
  head -c 20971520 /dev/urandom >"$home/threads/work/large-file"
  printf 'a workspace\n' >"$home/threads/work/notes.txt"
  chown -R anima-daemon:anima-daemon "$home"
  find "$home" -type f -exec chmod 0600 {} +
  install -m 0755 "$here/programs/legacy" /usr/local/bin/anima-daemon
  # The unit text of `install --system` for /usr/local/bin/anima-daemon is the template itself,
  # with one line that a person added by hand and one drop-in file of the site.
  sed 's|^\[Service\]$|[Service]\nEnvironment=SITE_NOTE=added-by-hand|' "$here/anima-daemon.system.unit" \
    >/etc/systemd/system/anima-daemon.service
  install -d /etc/systemd/system/anima-daemon.service.d
  printf '[Service]\nIPAddressAllow=192.0.2.0/24\n' >/etc/systemd/system/anima-daemon.service.d/site.conf
  systemctl daemon-reload
  systemctl enable --now anima-daemon.service
}

state() {
  local listing digest exec files
  listing=$(cd "$home" && find . -path ./check -prune -o -printf '%p %m %u %g %i %s\n' | sort)
  digest=$( (printf '%s\n' "$listing"; cd "$home" && find . -path ./check -prune -o -type f -print0 \
    | sort -z | xargs -0 sha256sum) | sha256sum | cut -c1-64)
  files=$(printf '%s\n' "$listing" | wc -l)
  exec=$(systemctl show anima-daemon.service -p ExecStart --value | sed -n 's/.*path=\([^ ;]*\).*/\1/p')
  python3 - "$digest" "$files" "$exec" <<'PY'
import json, os, subprocess, sys
def show(unit, *names):
    out = subprocess.run(["systemctl", "show", unit, *("-p" + n for n in names)], capture_output=True, text=True).stdout
    return dict(line.split("=", 1) for line in out.splitlines() if "=" in line)
def mode(path):
    try:
        s = os.lstat(path)
        return {"mode": oct(s.st_mode & 0o7777), "uid": s.st_uid, "inode": s.st_ino}
    except FileNotFoundError:
        return None
journal = None
try:
    journal = json.load(open("/var/lib/anima-daemon-bootstrap/journal.json")).get("phase")
except (FileNotFoundError, ValueError):
    pass
print(json.dumps({
    "home_digest": sys.argv[1], "home_entries": int(sys.argv[2]), "exec": sys.argv[3],
    "daemon": show("anima-daemon.service", "ActiveState", "InvocationID", "NRestarts", "DropInPaths"),
    "update_path": show("anima-daemon-update.path", "ActiveState", "UnitFileState"),
    "update_unit": show("anima-daemon-update.service", "ActiveState", "UnitFileState"),
    "program": mode("/usr/local/lib/anima-daemon/anima-daemon"),
    "updater": mode("/usr/local/lib/anima-daemon/anima-daemon.updater"),
    "legacy_program": mode("/usr/local/bin/anima-daemon"),
    "home": mode("/var/lib/anima-daemon"),
    "token": mode("/var/lib/anima-daemon/token"),
    "journal": journal,
}))
PY
}

"$@"
