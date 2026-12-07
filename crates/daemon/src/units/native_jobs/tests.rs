use std::path::Path;

use daemon_core::work::native::{BUILD_USER, HOME, ROOT, SETTINGS};

use super::{
    PLIST, PLIST_TEXT, PROGRAM, Sources, account_steps, free_id, id_of, off_steps, on_steps,
    settings_text,
};
use crate::units::step::Step;

fn line(step: &Step) -> String {
    std::iter::once(step.program)
        .chain(step.args.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn pro_022_the_build_user_gets_the_lowest_id_that_no_user_and_no_group_has() {
    let users = "_www 70\n_mysql 74\nsomeone 400\n_other 401\n";
    let groups = "staff 20\n_custom 402\n";
    assert_eq!(free_id(users, groups), Some(403));
    let full = (400..500)
        .map(|id| format!("u{id} {id}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(free_id(&full, ""), None);
    assert_eq!(id_of(users, "someone"), Some(400));
    assert_eq!(id_of(users, BUILD_USER), None);
}

#[test]
fn pro_068_the_build_user_is_hidden_has_its_own_group_no_shell_and_no_password() {
    let lines: Vec<String> = account_steps(405).iter().map(line).collect();
    assert!(
        lines
            .iter()
            .all(|line| line.starts_with("/usr/bin/sudo /usr/bin/dscl . -create "))
    );
    let user = format!("/Users/{BUILD_USER}");
    for want in [
        format!("{user} UniqueID 405"),
        format!("{user} PrimaryGroupID 405"),
        format!("{user} UserShell /usr/bin/false"),
        format!("{user} NFHomeDirectory {HOME}"),
        format!("{user} Password *"),
        format!("{user} IsHidden 1"),
        format!("/Groups/{BUILD_USER} PrimaryGroupID 405"),
    ] {
        assert!(lines.iter().any(|line| line.ends_with(&want)), "{want}");
    }
    assert!(
        !lines
            .iter()
            .any(|line| line.contains("admin") || line.contains(" 20"))
    );
}

#[test]
fn pro_024_on_puts_the_settings_of_root_and_the_launch_daemon_in_place() {
    let sources = Sources {
        folder: Path::new("/Applications/Anima.app/Contents/MacOS"),
        settings: Path::new("/tmp/settings"),
        plist: Path::new("/tmp/plist"),
    };
    let lines: Vec<String> = on_steps(&sources, 405).iter().map(line).collect();
    let want = [
        format!("-o root -g wheel -m 0711 {ROOT}"),
        format!("-o 405 -g 405 -m 0700 {HOME}"),
        format!("/Applications/Anima.app/Contents/MacOS/anima-jobs {PROGRAM}"),
        format!("-o root -g wheel -m 0644 /tmp/settings {SETTINGS}"),
        format!("-o root -g wheel -m 0644 /tmp/plist {PLIST}"),
        format!("/bin/launchctl bootstrap system {PLIST}"),
    ];
    for want in want {
        assert!(lines.iter().any(|line| line.ends_with(&want)), "{want}");
    }
    assert!(lines.iter().all(|line| line.starts_with("/usr/bin/sudo /")));
    assert!(PLIST_TEXT.contains(&format!("<string>{PROGRAM}</string>")));
}

#[test]
fn pro_066_off_ends_each_process_of_the_build_user_and_removes_the_folder_of_the_jobs() {
    let steps = off_steps(Some(405));
    let lines: Vec<String> = steps.iter().map(line).collect();
    let domain = lines
        .iter()
        .position(|line| line.ends_with("/bin/launchctl bootout user/405"))
        .expect("the end of the jobs of launchd of the build user");
    let kill = lines
        .iter()
        .position(|line| line.ends_with(&format!("-KILL -U {BUILD_USER}")))
        .expect("the end of the processes");
    let remove = lines
        .iter()
        .position(|line| line.ends_with(&format!("/bin/rm -rf -- {ROOT}")))
        .expect("the removal of the folder");
    assert!(domain < kill && kill < remove);
    assert!(
        !off_steps(None)
            .iter()
            .map(line)
            .any(|line| line.contains("user/"))
    );
    assert!(!steps[remove].may_fail);
    assert!(lines.iter().any(|line| line.contains(SETTINGS)));
    assert!(!lines.iter().any(|line| line.contains("dscl")));
}

#[test]
fn pro_024_the_settings_name_the_user_of_the_daemon_and_hide_its_folder() {
    let home = Path::new("/opt/anima/daemon");
    let text = settings_text(501, home);
    let value: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(value["daemonUid"], 501);
    assert_eq!(value["hidden"], serde_json::json!(["/opt/anima/daemon"]));
    assert!(value["limits"]["processes"].is_u64());
}
