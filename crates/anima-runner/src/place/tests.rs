use std::{os::unix::fs::PermissionsExt as _, path::PathBuf};

use super::*;

fn folders() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("a folder");
    let (runs, work) = (root.path().join("runs"), root.path().join("work"));
    std::fs::create_dir(&runs).expect("runs");
    std::fs::create_dir(&work).expect("work");
    (root, runs, work)
}

fn mode(path: &Path) -> u32 {
    std::fs::symlink_metadata(path)
        .expect("present")
        .permissions()
        .mode()
        & 0o7777
}

#[test]
fn k12_7_1_the_home_holds_the_sign_in_and_the_token_privately() {
    let (_root, runs, work) = folders();
    let bytes = pipe_bytes(b"{\"tokens\":\"x\"}", Some("ghs_token"));
    let names = prepare(Program::Codex, &runs, &work, &mut bytes.as_slice()).expect("prepared");
    assert!(plain_name(&names.home) && plain_name(&names.workspace));
    assert_ne!(names.home, names.workspace);
    let home = runs.join(&names.home);
    assert_eq!(mode(&home), 0o700);
    assert_eq!(mode(&work.join(&names.workspace)), 0o700);
    assert_eq!(mode(&home.join(".codex")), 0o700);
    assert_eq!(mode(&home.join(".codex/auth.json")), 0o600);
    assert_eq!(
        std::fs::read(home.join(".codex/auth.json")).expect("read"),
        b"{\"tokens\":\"x\"}"
    );
    assert_eq!(
        std::fs::read(home.join(GIT_TOKEN_FILE)).expect("read"),
        b"ghs_token"
    );
    assert_eq!(
        clean(&runs, &work, &names),
        Deleted {
            home: true,
            workspace: true
        }
    );
    assert!(gone(&runs, &work, &names));
}

#[test]
fn k12_7_1_no_token_writes_no_token_file() {
    let (_root, runs, work) = folders();
    let bytes = pipe_bytes(b"{}", None);
    let names =
        prepare(Program::ClaudeCode, &runs, &work, &mut bytes.as_slice()).expect("prepared");
    let home = runs.join(&names.home);
    assert!(home.join(".claude/.credentials.json").is_file());
    assert!(!home.join(GIT_TOKEN_FILE).exists());
}

#[test]
fn k12_7_1_a_pipe_that_lies_about_a_length_is_refused_before_any_folder() {
    let (_root, runs, work) = folders();
    let mut lying = u32::MAX.to_be_bytes().to_vec();
    lying.extend_from_slice(b"short");
    assert!(prepare(Program::Codex, &runs, &work, &mut lying.as_slice()).is_err());
    let truncated = &pipe_bytes(b"{}", Some("t"))[..9];
    assert!(prepare(Program::Codex, &runs, &work, &mut &truncated[..]).is_err());
    let empty = pipe_bytes(b"", None);
    assert!(prepare(Program::Codex, &runs, &work, &mut empty.as_slice()).is_err());
    assert_eq!(std::fs::read_dir(&runs).expect("runs").count(), 0);
}

#[test]
fn k12_7_6_clean_never_follows_a_name_out_of_its_folder() {
    let (root, runs, work) = folders();
    let outside = root.path().join("outside");
    std::fs::create_dir(&outside).expect("a folder");
    let names = Names {
        home: "../outside".to_owned(),
        workspace: fresh_name().expect("a name"),
    };
    assert_eq!(
        clean(&runs, &work, &names),
        Deleted {
            home: false,
            workspace: true
        }
    );
    assert!(outside.exists());
    assert!(!gone(&runs, &work, &names));
}

#[test]
fn k12_7_6_a_folder_that_is_left_fails_the_check() {
    let (_root, runs, work) = folders();
    let bytes = pipe_bytes(b"{}", None);
    let names = prepare(Program::Codex, &runs, &work, &mut bytes.as_slice()).expect("prepared");
    assert!(!gone(&runs, &work, &names));
    std::fs::remove_dir_all(runs.join(&names.home)).expect("deleted");
    assert!(!gone(&runs, &work, &names), "the workspace is left");
}
