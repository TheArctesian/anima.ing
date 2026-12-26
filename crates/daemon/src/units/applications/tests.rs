use std::path::Path;

use super::{Accepted, Programs, UNIT_TEXT, accepted, off_steps, on_steps, programs, update_steps};
use crate::units::root_shell::shown;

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
    let lines: Vec<String> = on_steps(DEBIAN, Accepted::Person(1000))
        .iter()
        .map(shown)
        .collect();
    assert_eq!(
        lines,
        [
            "/usr/bin/install -D -o root -g root -m 0755 /var/lib/anima-hosting-setup/anima-applications /usr/local/libexec/anima/anima-applications",
            "/usr/bin/install -D -o root -g root -m 0755 /var/lib/anima-hosting-setup/anima-hosting-settings /usr/local/libexec/anima/anima-hosting-settings",
            "/usr/bin/install -d -o root -g root -m 0700 /var/lib/anima-applications",
            "/usr/bin/install -D -o root -g root -m 0600 /var/lib/anima-hosting-setup/config.json /etc/anima/docker-client/config.json",
            "/usr/bin/install -D -o root -g root -m 0644 /var/lib/anima-hosting-setup/anima-applications.service /etc/systemd/system/anima-applications.service",
            "/usr/local/libexec/anima/anima-hosting-settings --enable /var/lib/anima-applications /usr/bin/docker /usr/libexec/docker/cli-plugins/docker-compose --user 1000",
            "/usr/bin/systemctl daemon-reload",
            "/usr/bin/systemctl enable --now anima-applications.service",
        ]
    );
}

#[test]
fn h32_the_system_account_is_the_default_of_the_settings() {
    let steps = on_steps(DEBIAN, Accepted::SystemAccount);
    let settings = shown(&steps[5]);
    assert_eq!(
        settings,
        "/usr/local/libexec/anima/anima-hosting-settings --enable /var/lib/anima-applications /usr/bin/docker /usr/libexec/docker/cli-plugins/docker-compose"
    );
}

#[test]
fn h32_off_stops_the_unit_and_removes_the_settings_and_the_pair_but_no_application() {
    let steps = off_steps();
    let lines: Vec<String> = steps.iter().map(shown).collect();
    assert_eq!(
        lines,
        [
            "/usr/bin/systemctl disable --now anima-applications.service",
            "/usr/bin/rm -f /etc/systemd/system/anima-applications.service /usr/local/libexec/anima/anima-applications /usr/local/libexec/anima/anima-hosting-settings /var/lib/anima-applications/settings.json /var/lib/anima-applications/control/hub-pair.json",
            "/usr/bin/systemctl daemon-reload",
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

#[test]
fn h32_root_installs_only_its_own_copies_and_an_update_keeps_the_settings() {
    let on = on_steps(DEBIAN, Accepted::Person(1000));
    for step in on.iter().chain(&update_steps()) {
        if step.args.iter().any(|arg| arg == "-D") {
            let source = &step.args[step.args.len() - 2];
            assert!(
                source.starts_with("/var/lib/anima-hosting-setup/"),
                "{source}"
            );
        }
    }
    let lines: Vec<String> = update_steps().iter().map(shown).collect();
    assert!(
        !lines
            .iter()
            .any(|line| line.contains("--enable") || line.contains(" /var/lib/anima-applications"))
    );
    assert_eq!(
        lines.last().map(String::as_str),
        Some("/usr/bin/systemctl restart anima-applications.service")
    );
}

#[test]
fn h32_the_desktop_reads_one_fixed_word_for_each_result() {
    use super::offer::Error;
    use super::words::{answer, error_word};
    use crate::units::launcher::offer::Offer;
    assert_eq!(answer(true, &Offer::Done), "on");
    assert_eq!(answer(false, &Offer::Done), "off");
    assert_eq!(answer(true, &Offer::NotNeeded), "already-on");
    assert_eq!(answer(false, &Offer::Declined), "declined");
    assert_eq!(error_word(&Error::DockerRight), "docker-right");
    assert_eq!(error_word(&Error::NotBeside("x".into())), "not-beside");
    assert_eq!(
        error_word(&Error::Dialog(super::dialog::DialogError::NoPkexec)),
        "no-dialog"
    );
}

#[test]
fn h32_the_installer_prints_the_same_commands_when_nobody_gives_the_password() {
    let installer = include_str!("../../../../../deploy/bin/anima-install");
    for step in off_steps() {
        let name = step.program.rsplit('/').next().unwrap_or_default();
        let printed = format!("  sudo {name} {}\n", step.args.join(" "));
        assert!(installer.contains(&printed), "{printed}");
    }
}

#[test]
fn h347_hosting_has_a_dedicated_identity_and_preserves_the_desktop_login() {
    let mut steps = on_steps(DEBIAN, Accepted::Person(1000));
    super::isolation::provision(&mut steps, 1000);
    let settings = steps
        .iter()
        .find(|s| s.args.iter().any(|a| a == "--enable"))
        .unwrap();
    assert_eq!(settings.program, "/bin/sh");
    assert!(settings.args[1].contains("id -u anima-host"));
    assert!(!settings.args.iter().any(|a| a == "1000"));
    assert!(steps.iter().all(|s| !shown(s).contains("usermod")));
    let unit = super::isolation::unit(1000);
    assert!(unit.contains("User=anima-host\n"));
    assert!(unit.contains("NoNewPrivileges=yes"));
    assert!(unit.contains("ProtectHome=yes"));
    assert!(unit.contains("PartOf=anima-applications.service"));
    assert!(!unit.contains("SupplementaryGroups"));
    let cleanup = super::isolation::remove();
    assert_eq!(
        cleanup[0].args,
        ["disable", "--now", "anima-host-worker.service"]
    );
    assert!(!shown(&cleanup[1]).contains("/var/lib/"));
}
