use serde_json::{Value, json};

use super::*;
use crate::cli::{CliError, Command, parse};
use crate::remote_code::policy::Policy;

struct Machine {
    _temp: tempfile::TempDir,
    home: Home,
    user: PathBuf,
}

fn machine() -> Machine {
    let temp = tempfile::tempdir().unwrap();
    let user = temp.path().canonicalize().unwrap();
    let home = Home::at(user.join("daemon"));
    home.ensure().unwrap();
    Machine {
        _temp: temp,
        home,
        user,
    }
}

impl Machine {
    fn policy(&self) -> Policy {
        Policy::read(&self.home, self.user.clone())
    }

    fn folder(&self, name: &str) -> PathBuf {
        let folder = self.user.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn file(&self) -> Value {
        let path = self.home.dir().join(policy::SETTINGS);
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }
}

#[test]
fn th33_the_switch_is_off_by_default_and_the_owner_turns_it() {
    let machine = machine();
    assert!(!machine.policy().starts_enabled(), "off with no file");
    set_switch(machine.home.dir(), true).unwrap();
    assert!(machine.policy().starts_enabled());
    set_switch(machine.home.dir(), false).unwrap();
    assert!(!machine.policy().starts_enabled());
}

#[test]
fn th33_a_change_keeps_the_ceiling_the_targets_and_the_other_setting() {
    let machine = machine();
    let projects = machine.folder("projects");
    let target = json!({
        "project": "00000000-0000-0000-0000-000000000046",
        "folder": projects,
        "program": "codex",
    });
    private_file::write(
        machine.home.dir(),
        policy::SETTINGS,
        &serde_json::to_vec(&json!({"ceiling": "ask", "targets": [target]})).unwrap(),
    )
    .unwrap();
    set_folders(machine.home.dir(), std::slice::from_ref(&projects)).unwrap();
    set_switch(machine.home.dir(), true).unwrap();
    let file = machine.file();
    assert_eq!(file["ceiling"], "ask");
    assert_eq!(file["targets"], json!([target]));
    assert_eq!(file["allowedFolders"], json!([projects]));
    assert_eq!(machine.policy().ceiling(), agent_threads::drive::Mode::Ask);
    set_switch(machine.home.dir(), false).unwrap();
    assert_eq!(machine.file()["allowedFolders"], json!([projects]));
}

#[test]
fn thr_129_a_folder_is_kept_real_and_permits_only_what_is_below_it() {
    let machine = machine();
    let projects = machine.folder("projects");
    let app = machine.folder("projects/app");
    let other = machine.folder("other");
    let through_dots = machine.user.join("other/../projects");
    let kept = set_folders(machine.home.dir(), &[through_dots, projects.clone()]).unwrap();
    assert_eq!(kept, vec![projects.clone()], "real and once");
    set_switch(machine.home.dir(), true).unwrap();
    let policy = machine.policy();
    assert!(policy.permitted_folder(&projects));
    assert!(policy.permitted_folder(&app));
    assert!(!policy.permitted_folder(&other));
    assert!(
        !policy.permitted_folder(&machine.user.join("projects/../other")),
        "a path that is not real is refused"
    );
}

#[cfg(unix)]
#[test]
fn thr_129_a_link_is_kept_as_the_folder_it_names() {
    let machine = machine();
    let projects = machine.folder("projects");
    let link = machine.user.join("link");
    std::os::unix::fs::symlink(&projects, &link).unwrap();
    let kept = set_folders(machine.home.dir(), std::slice::from_ref(&link)).unwrap();
    assert_eq!(kept, vec![projects.clone()]);
    set_switch(machine.home.dir(), true).unwrap();
    assert!(machine.policy().permitted_folder(&projects));
    assert!(
        !machine.policy().permitted_folder(&link),
        "the claim must name the real folder"
    );
}

#[test]
fn thr_129_no_folder_removes_the_list() {
    let machine = machine();
    let projects = machine.folder("projects");
    set_folders(machine.home.dir(), std::slice::from_ref(&projects)).unwrap();
    set_switch(machine.home.dir(), true).unwrap();
    set_folders(machine.home.dir(), &[]).unwrap();
    assert!(machine.policy().starts_enabled());
    assert!(!machine.policy().permitted_folder(&projects));
}

#[test]
fn th33_a_folder_that_is_not_there_or_relative_changes_nothing() {
    let machine = machine();
    let projects = machine.folder("projects");
    set_folders(machine.home.dir(), std::slice::from_ref(&projects)).unwrap();
    let file = machine.user.join("a-file");
    std::fs::write(&file, b"x").unwrap();
    for wrong in [
        PathBuf::from("projects"),
        machine.user.join("missing"),
        file,
    ] {
        let refused = set_folders(machine.home.dir(), &[projects.clone(), wrong.clone()]);
        assert!(
            matches!(refused, Err(StartHereError::Folder(_))),
            "{}",
            wrong.display()
        );
    }
    assert_eq!(machine.file()["allowedFolders"], json!([projects]));
}

#[test]
fn th33_a_settings_file_that_does_not_read_is_not_overwritten() {
    let machine = machine();
    let path = machine.home.dir().join(policy::SETTINGS);
    for text in [&b"{not json"[..], br#"{"threads": true, "unknown": 1}"#] {
        private_file::write(machine.home.dir(), policy::SETTINGS, text).unwrap();
        assert!(matches!(
            set_switch(machine.home.dir(), true),
            Err(StartHereError::Settings(SettingsError::Unreadable))
        ));
        assert_eq!(std::fs::read(&path).unwrap(), text);
        assert!(!machine.policy().starts_enabled(), "a broken file is off");
    }
}

#[cfg(unix)]
#[test]
fn th33_a_settings_file_that_another_can_write_is_refused() {
    use std::os::unix::fs::PermissionsExt as _;
    let machine = machine();
    set_switch(machine.home.dir(), true).unwrap();
    let path = machine.home.dir().join(policy::SETTINGS);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert!(!machine.policy().starts_enabled(), "an exposed file is off");
    assert!(matches!(
        set_switch(machine.home.dir(), false),
        Err(StartHereError::Settings(SettingsError::File(
            PrivateFileError::Exposed
        )))
    ));
}

#[test]
fn th33_threads_here_takes_on_or_off_and_folders_takes_any_number() {
    assert!(matches!(
        parse(words("threads here on")),
        Ok(Command::ThreadsHere { on: true })
    ));
    assert!(matches!(
        parse(words("threads here off")),
        Ok(Command::ThreadsHere { on: false })
    ));
    let Ok(Command::ThreadsFolders(folders)) = parse(words("threads folders /a /b")) else {
        panic!("folders read");
    };
    assert_eq!(folders, [PathBuf::from("/a"), PathBuf::from("/b")]);
    assert!(matches!(
        parse(words("threads folders")),
        Ok(Command::ThreadsFolders(none)) if none.is_empty()
    ));
    for line in [
        "threads here",
        "threads here yes",
        "threads here on now",
        "threads other",
    ] {
        assert!(matches!(parse(words(line)), Err(CliError::Usage)), "{line}");
    }
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}
