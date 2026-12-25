//! H347: the desktop account may have Docker rights. Only the hosting worker, a
//! locked system account, can open the applications socket. No login groups change.
use super::{REMOVE, SETTINGS, SYSTEMCTL, UNIT_FILE};
use crate::units::step::Step;

pub(crate) const WORKER: &str = "anima-host-worker";
pub(crate) const ACCOUNT: &str = "anima-host";
pub(crate) const RECORD: &str = "/etc/anima/hosting-users";
pub(super) const SERVICE: &str = "anima-host-worker.service";
pub(crate) const FILE: &str = "/etc/systemd/system/anima-host-worker.service";
pub(super) const BINARY: &str = "/usr/local/libexec/anima/anima-host-worker";
const ACCOUNT_SETUP: &str = r#"set -eu
record=/etc/anima/hosting-users
if ! id -u anima-host >/dev/null 2>&1; then
    /usr/sbin/useradd --system --no-create-home --home-dir /var/lib/anima-host --shell /usr/sbin/nologin anima-host
elif ! test -f "$record"; then
    exit 1
fi
worker=$(id -u anima-host)
test "$worker" -ne 0 && test "$worker" -ne "$1" || exit 1
if test -f "$record"; then
    test "$(cat "$record")" = "$1:$worker"
else
    umask 022
    printf '%s:%s\n' "$1" "$worker" > "$record"
fi
"#;

pub(super) fn unit(uid: u32) -> String {
    format!(
        r"[Unit]
Description=Anima hosting worker
After=anima-applications.service
Requires=anima-applications.service
PartOf=anima-applications.service

[Service]
User=anima-host
StateDirectory=anima-host
StateDirectoryMode=0700
UMask=0077
ExecStartPre=+/usr/bin/install -d -o {uid} -g root -m 0711 /run/anima-host-owner
ExecStart={BINARY} hosting-worker
Restart=on-failure
RestartSec=10
ProtectHome=yes
ProtectSystem=strict
NoNewPrivileges=yes
PrivateTmp=yes
PrivateDevices=yes
CapabilityBoundingSet=
RestrictSUIDSGID=yes
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6

[Install]
WantedBy=anima-applications.service
"
    )
}

fn copies() -> [Step; 2] {
    [
        super::copy("0755", WORKER, BINARY),
        super::copy("0644", SERVICE, FILE),
    ]
}

pub(super) fn provision(steps: &mut Vec<Step>, uid: u32) {
    let at = steps
        .iter()
        .position(|s| s.program == SETTINGS)
        .expect("the settings step");
    let mut configure = steps.remove(at);
    configure.args.truncate(4);
    let mut args = vec![
        "-ec".to_owned(),
        r#"exec "$@" --user "$(id -u anima-host)""#.to_owned(),
        "settings".to_owned(),
        SETTINGS.to_owned(),
    ];
    args.extend(configure.args);
    configure.program = "/bin/sh";
    configure.args = args;
    let mut account = Step::new(
        "/bin/sh",
        &["-ec", ACCOUNT_SETUP, "hosting", &uid.to_string()],
    );
    account.undo = &[UNIT_FILE];
    let mut enable = Step::new(SYSTEMCTL, &["enable", SERVICE]);
    enable.undo = &[UNIT_FILE];
    let [program, service] = copies();
    steps.splice(at..at, [account, program, service, configure, enable]);
}

pub(super) fn refresh(steps: &mut Vec<Step>) {
    steps.splice(0..0, copies());
    steps.push(Step::new(SYSTEMCTL, &["enable", "--now", SERVICE]));
}

pub(super) fn remove() -> [Step; 2] {
    // Keep the UID reservation and journal. Reuse is limited to the original owner.
    [
        Step::new(SYSTEMCTL, &["disable", "--now", SERVICE]),
        Step::new(REMOVE, &["-f", FILE, BINARY]),
    ]
}
