use std::path::{Path, PathBuf};

use super::{
    Engine, Folders, PLIST, PROGRAM, SETTINGS, SETTINGS_PROGRAM, apple_script, engine,
    has_other_engine, off_steps, on_steps, plist_text, signature_steps, update_steps,
};
use crate::units::root_shell::{script, shown as line};

fn desktop() -> Engine {
    Engine {
        socket: PathBuf::from("/Users/ada/.docker/run/docker.sock"),
        docker: "/Applications/Docker.app/Contents/Resources/bin/docker",
        compose: "/Applications/Docker.app/Contents/Resources/cli-plugins/docker-compose",
    }
}

#[test]
fn h32_a_mac_takes_the_socket_of_docker_desktop_of_the_user_and_its_programs() {
    let home = Path::new("/Users/ada");
    let found = engine(
        home,
        |socket| socket == Path::new("/Users/ada/.docker/run/docker.sock"),
        |path| path.starts_with("/Applications/Docker.app/"),
    );
    assert_eq!(found, Some(desktop()));
    let colima = engine(
        home,
        |socket| socket.ends_with(".colima/default/docker.sock"),
        |path| path.starts_with("/opt/homebrew/"),
    )
    .expect("the engine of Colima");
    assert_eq!(colima.docker, "/opt/homebrew/bin/docker");
    assert_eq!(engine(home, |_| false, |_| true), None);
    assert_eq!(engine(home, |_| true, |_| false), None);
}

#[test]
fn h32_docker_desktop_does_not_start_when_the_person_can_use_a_different_engine() {
    let home = Path::new("/Users/ada");
    let only = |there: &'static str| has_other_engine(home, move |path| path == Path::new(there));
    assert!(only("/Users/ada/.orbstack/run/docker.sock"));
    assert!(only("/Applications/OrbStack.app"));
    assert!(only("/Users/ada/.colima/default/colima.yaml"));
    assert!(!only("/Users/ada/.docker/run/docker.sock"));
    assert!(!only("/Applications/Docker.app"));
}

const STAGED: &str = "/Library/PrivilegedHelperTools/ing.anima.hosting-setup";

#[test]
fn h32_on_installs_the_programs_settings_and_launch_daemon_from_the_copies_of_root() {
    let lines: Vec<String> = on_steps(&desktop(), 501).iter().map(line).collect();
    let at = |want: &str| {
        lines
            .iter()
            .position(|line| line.ends_with(want))
            .unwrap_or_else(|| panic!("{want}"))
    };
    let copied = at(&format!(
        "-o root -g wheel -m 0755 {STAGED}/anima-hosting-settings {SETTINGS_PROGRAM}"
    ));
    let settings = at(&format!(
        "{SETTINGS_PROGRAM} --enable-user {SETTINGS} /Users/ada/.docker/run/docker.sock /Applications/Docker.app/Contents/Resources/bin/docker /Applications/Docker.app/Contents/Resources/cli-plugins/docker-compose --user 501"
    ));
    let plist = at(&format!(
        "-o root -g wheel -m 0644 {STAGED}/applications.plist {PLIST}"
    ));
    let start = at(&format!("/bin/launchctl bootstrap system {PLIST}"));
    assert!(copied < settings && settings < plist && plist < start);
    assert!(at(&format!("{STAGED}/anima-applications {PROGRAM}")) < settings);
    assert!(!lines.iter().any(|line| line.contains("/Users/ada/Library")));
}

#[test]
fn h32_the_signature_is_checked_on_the_copies_of_root() {
    let lines = signature_steps("anchor apple generic").map(|step| line(&step));
    for (line, name) in lines
        .iter()
        .zip(["anima-applications", "anima-hosting-settings"])
    {
        assert!(line.ends_with(&format!(
            "--verify --strict -R=anchor apple generic {STAGED}/{name}"
        )));
    }
}

#[test]
fn h32_an_update_replaces_the_programs_while_they_are_stopped_and_keeps_the_settings() {
    let lines: Vec<String> = update_steps().iter().map(line).collect();
    assert!(lines[0].contains(" bootout "));
    assert!(lines[1].ends_with(PROGRAM));
    assert!(lines.last().expect("a start").contains(" bootstrap "));
    assert!(!lines.iter().any(|line| line.contains(SETTINGS)));
}

#[test]
fn h32_off_stops_the_launch_daemon_and_removes_the_programs_and_the_settings_only() {
    let steps = off_steps();
    assert!(steps[0].may_fail);
    assert_eq!(
        line(&steps[1]),
        format!("/bin/rm -f {PLIST} {PROGRAM} {SETTINGS_PROGRAM} {SETTINGS}")
    );
    assert!(!steps.iter().map(line).any(|line| line.contains("/Users/")));
}

#[test]
fn h32_the_launch_daemon_runs_as_the_user_with_the_folders_below_the_home_folder() {
    let folders = Folders::of(Path::new("/Users/ada"));
    let text = plist_text("ada", &folders).expect("a plist");
    assert!(text.contains("<key>UserName</key>\n    <string>ada</string>"));
    assert!(text.contains(
        "<string>/Users/ada/Library/Application Support/anima-applications/applications</string>"
    ));
    assert!(text.contains(&format!("<string>{PROGRAM}</string>")));
    assert!(text.contains(&format!("<string>{SETTINGS}</string>")));
    assert!(!text.contains("{{"));
    assert_eq!(plist_text("ada</string>", &folders), None);
    assert_eq!(plist_text("", &folders), None);
    let odd = Folders::of(Path::new("/Users/a&b"));
    assert!(
        plist_text("ab", &odd)
            .expect("a plist")
            .contains("/Users/a&amp;b/")
    );
}

#[test]
fn h32_a_home_folder_too_long_for_a_socket_is_refused() {
    let usual = Folders::of(Path::new("/Users/ada"));
    assert!(usual.control_socket().is_some());
    let long = Folders::of(&Path::new("/Users").join("a".repeat(40)));
    assert_eq!(long.control_socket(), None);
}

#[test]
fn h32_the_window_of_the_system_gets_the_script_as_one_text() {
    let text = script(&on_steps(&desktop(), 501), &[]);
    assert!(text.contains("'/bin/launchctl' 'bootout' 'system/ing.anima.applications' || true\n"));
    assert!(text.contains(&format!("{{ '/bin/rm' '-f' '{PLIST}'; fail ")));
    let quoted = apple_script("echo 'a\"b' \\\nnext", "Anima asks.");
    assert!(quoted.starts_with("do shell script \"echo 'a\\\"b' \\\\\\nnext\""));
    assert!(quoted.ends_with("with administrator privileges"));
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
