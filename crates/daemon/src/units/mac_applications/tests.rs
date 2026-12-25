use std::path::{Path, PathBuf};

use super::{
    Engine, Folders, PLIST, PROGRAM, SETTINGS, SETTINGS_PROGRAM, Sources, apple_script, engine,
    off_steps, on_steps, plist_text, script, through_sudo,
};
use crate::units::step::Step;

fn line(step: &Step) -> String {
    std::iter::once(step.program)
        .chain(step.args.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ")
}

fn desktop() -> Engine {
    Engine {
        socket: PathBuf::from("/Users/ada/.docker/run/docker.sock"),
        docker: "/Applications/Docker.app/Contents/Resources/bin/docker",
        compose: "/Applications/Docker.app/Contents/Resources/cli-plugins/docker-compose",
    }
}

fn sources() -> Sources<'static> {
    Sources {
        folder: Path::new("/Users/ada/.local/bin"),
        plist: Path::new("/tmp/plist"),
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
fn h32_on_installs_the_programs_settings_and_launch_daemon_as_root_and_checks_the_signature() {
    let lines: Vec<String> = on_steps(&sources(), &desktop(), 501, Some("anchor apple generic"))
        .iter()
        .map(line)
        .collect();
    let at = |want: &str| {
        lines
            .iter()
            .position(|line| line.ends_with(want))
            .unwrap_or_else(|| panic!("{want}"))
    };
    let copied = at(&format!(
        "-o root -g wheel -m 0755 /Users/ada/.local/bin/anima-hosting-settings {SETTINGS_PROGRAM}"
    ));
    let checked = at(&format!(
        "--verify --strict -R=anchor apple generic {SETTINGS_PROGRAM}"
    ));
    let settings = at(&format!(
        "{SETTINGS_PROGRAM} --enable-user {SETTINGS} /Users/ada/.docker/run/docker.sock /Applications/Docker.app/Contents/Resources/bin/docker /Applications/Docker.app/Contents/Resources/cli-plugins/docker-compose --user 501"
    ));
    let plist = at(&format!("-o root -g wheel -m 0644 /tmp/plist {PLIST}"));
    let start = at(&format!("/bin/launchctl bootstrap system {PLIST}"));
    assert!(copied < checked && checked < settings && settings < plist && plist < start);
    assert!(at(&format!("anima-applications {PROGRAM}")) < checked);
    assert!(!lines.iter().any(|line| line.contains("/Users/ada/Library")));
}

#[test]
fn h32_an_unsigned_daemon_installs_with_no_check_of_a_team() {
    let steps = on_steps(&sources(), &desktop(), 501, None);
    assert!(!steps.iter().any(|step| step.program == "/usr/bin/codesign"));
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
fn h32_the_terminal_runs_each_step_through_sudo_and_the_window_in_one_root_shell() {
    let steps = through_sudo(off_steps());
    assert!(steps.iter().all(|step| step.program == "/usr/bin/sudo"));
    assert!(steps[0].may_fail);
    let text = script(&on_steps(&sources(), &desktop(), 501, None));
    assert!(text.starts_with("set -u\n"));
    assert!(text.contains("'/bin/launchctl' 'bootout' 'system/ing.anima.applications' || true\n"));
    assert!(text.contains("ok=0\n"));
    assert!(text.ends_with(&format!(
        "[ \"$ok\" = 1 ] || '/bin/launchctl' 'bootstrap' 'system' '{PLIST}' || exit 1\n"
    )));
    let quoted = apple_script("echo 'a\"b' \\\nnext", "Anima asks.");
    assert!(quoted.starts_with("do shell script \"echo 'a\\\"b' \\\\\\nnext\""));
    assert!(quoted.ends_with("with administrator privileges"));
}
