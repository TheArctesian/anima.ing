use std::path::Path;

use super::{Accepted, Programs, Sources, UNIT_TEXT, accepted, off_steps, on_steps, programs};
use crate::units::launcher::{Elevation, shown};

fn sources() -> Sources<'static> {
    Sources {
        folder: Path::new("/opt/anima"),
        unit: Path::new("/tmp/.tmpUnit"),
        client: Path::new("/tmp/.tmpClient"),
    }
}

const DEBIAN: Programs = Programs {
    docker: "/usr/bin/docker",
    compose: "/usr/libexec/docker/cli-plugins/docker-compose",
};

#[test]
fn h32_the_plug_in_of_compose_comes_before_the_old_program_and_a_missing_one_stops_the_step() {
    let found = programs(|path| {
        matches!(
            path,
            "/usr/bin/docker"
                | "/usr/bin/docker-compose"
                | "/usr/lib/docker/cli-plugins/docker-compose"
        )
    });
    assert_eq!(
        found,
        Some(Programs {
            docker: "/usr/bin/docker",
            compose: "/usr/lib/docker/cli-plugins/docker-compose",
        })
    );
    assert_eq!(programs(|path| path == "/usr/bin/docker"), None);
}

#[test]
fn h32_a_person_names_their_own_daemon_and_root_names_one_only_with_the_system_unit() {
    assert_eq!(accepted(1000, false), Some(Accepted::Person(1000)));
    assert_eq!(accepted(1000, true), Some(Accepted::SystemAccount));
    assert_eq!(accepted(0, true), Some(Accepted::SystemAccount));
    assert_eq!(accepted(0, false), None);
}

#[test]
fn h32_on_installs_the_programs_as_root_and_names_the_user_of_the_daemon() {
    let lines: Vec<String> = on_steps(Elevation::Sudo, &sources(), DEBIAN, Accepted::Person(1000))
        .iter()
        .map(shown)
        .collect();
    assert_eq!(
        lines,
        [
            "/usr/bin/sudo /usr/bin/install -D -o root -g root -m 0755 /opt/anima/anima-applications /usr/local/libexec/anima/anima-applications",
            "/usr/bin/sudo /usr/bin/install -D -o root -g root -m 0755 /opt/anima/anima-hosting-settings /usr/local/libexec/anima/anima-hosting-settings",
            "/usr/bin/sudo /usr/bin/install -d -o root -g root -m 0700 /var/lib/anima-applications",
            "/usr/bin/sudo /usr/bin/install -D -o root -g root -m 0600 /tmp/.tmpClient /etc/anima/docker-client/config.json",
            "/usr/bin/sudo /usr/bin/install -D -o root -g root -m 0644 /tmp/.tmpUnit /etc/systemd/system/anima-applications.service",
            "/usr/bin/sudo /usr/local/libexec/anima/anima-hosting-settings --enable /var/lib/anima-applications /usr/bin/docker /usr/libexec/docker/cli-plugins/docker-compose --user 1000",
            "/usr/bin/sudo /usr/bin/systemctl daemon-reload",
            "/usr/bin/sudo /usr/bin/systemctl enable --now anima-applications.service",
        ]
    );
}

#[test]
fn h32_the_system_account_is_the_default_of_the_settings_and_root_needs_no_sudo() {
    let steps = on_steps(Elevation::Root, &sources(), DEBIAN, Accepted::SystemAccount);
    let settings = shown(&steps[5]);
    assert_eq!(
        settings,
        "/usr/local/libexec/anima/anima-hosting-settings --enable /var/lib/anima-applications /usr/bin/docker /usr/libexec/docker/cli-plugins/docker-compose"
    );
    assert!(steps.iter().all(|step| step.program != "/usr/bin/sudo"));
}

#[test]
fn h32_off_stops_the_unit_and_removes_the_settings_and_the_pair_but_no_application() {
    let steps = off_steps(Elevation::Sudo);
    let lines: Vec<String> = steps.iter().map(shown).collect();
    assert_eq!(
        lines,
        [
            "/usr/bin/sudo /usr/bin/systemctl disable --now anima-applications.service",
            "/usr/bin/sudo /usr/bin/rm -f /etc/systemd/system/anima-applications.service /usr/local/libexec/anima/anima-applications /usr/local/libexec/anima/anima-hosting-settings /var/lib/anima-applications/settings.json /var/lib/anima-applications/control/hub-pair.json",
            "/usr/bin/sudo /usr/bin/systemctl daemon-reload",
        ]
    );
    assert!(steps[0].may_fail, "a unit that is stopped already");
}

#[test]
fn h32_the_unit_serves_the_socket_that_the_daemon_reaches() {
    let start = UNIT_TEXT
        .lines()
        .find(|line| line.starts_with("ExecStart="))
        .expect("a start line");
    let socket = Path::new(anima_applications_wire::SOCKET)
        .parent()
        .expect("a folder");
    assert!(
        start.ends_with(&format!(" {}", socket.display())),
        "{start}"
    );
    assert!(UNIT_TEXT.contains("\nRuntimeDirectory=anima-applications\n"));
    assert!(UNIT_TEXT.contains("\nUser=root\n"));
}
