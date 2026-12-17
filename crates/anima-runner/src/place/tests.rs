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

/// Each file below `folder`, relative to it.
fn files(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(files(&path).into_iter().map(|below| {
                format!("{}/{below}", path.file_name().unwrap_or_default().display())
            }));
        } else {
            found.push(path.file_name().unwrap_or_default().display().to_string());
        }
    }
    found.sort();
    found
}

/// R-771 and TH198 finding 4, moved from the home of TH204 in the hub (TH217): the home of
/// a run is new for each run, so it holds the login file and the git token and nothing that an
/// earlier run left, also no token file of `anima` in `.config/anima`.
#[test]
fn th217_a_new_home_holds_only_the_login_file_and_the_git_token() {
    let (_root, runs, work) = folders();
    let bytes = pipe_bytes(b"{}", Some("ghs_token"));
    let first = prepare(Program::Codex, &runs, &work, &mut bytes.as_slice()).expect("prepared");
    let anima = runs.join(&first.home).join(".config/anima");
    std::fs::create_dir_all(&anima).expect("a folder");
    std::fs::write(anima.join("token"), "CLI-TOKEN-MARKER").expect("written");
    let bytes = pipe_bytes(b"{}", Some("ghs_token"));
    let second = prepare(Program::Codex, &runs, &work, &mut bytes.as_slice()).expect("prepared");
    assert_ne!(first.home, second.home);
    assert_eq!(
        files(&runs.join(&second.home)),
        [GIT_TOKEN_FILE.to_owned(), ".codex/auth.json".to_owned()]
    );
}

/// A home made by `prepare` for Claude Code, and the path of its login file.
fn home_with(sign_in: &[u8]) -> (tempfile::TempDir, PathBuf, String, PathBuf) {
    let (root, runs, work) = folders();
    let bytes = pipe_bytes(sign_in, None);
    let names =
        prepare(Program::ClaudeCode, &runs, &work, &mut bytes.as_slice()).expect("prepared");
    let login = runs.join(&names.home).join(login_file(Program::ClaudeCode));
    (root, runs, names.home, login)
}

fn replace(login: &Path, bytes: &[u8], mode: u32) {
    std::fs::remove_file(login).expect("removed");
    std::fs::write(login, bytes).expect("written");
    std::fs::set_permissions(login, std::fs::Permissions::from_mode(mode)).expect("mode");
}

#[test]
fn th218_the_helper_reads_a_login_file_that_passes_each_check() {
    let (_root, runs, home, login) = home_with(b"{\"old\":1}");
    replace(&login, b"{\"refreshed\":2}", 0o600);
    let bytes = read_sign_in(Program::ClaudeCode, &runs, &home).expect("read");
    assert_eq!(bytes.as_slice(), b"{\"refreshed\":2}");
    assert!(read_sign_in(Program::ClaudeCode, &runs, "../etc").is_err());
    assert!(
        read_sign_in(Program::Codex, &runs, &home).is_err(),
        "the file of the other program is not there"
    );
}

#[test]
fn th218_the_helper_refuses_a_login_file_that_a_hostile_run_left() {
    let bad: [(&[u8], u32); 6] = [
        (b"{\"wide\":1}", 0o644),
        (b"{\"exec\":1}", 0o700),
        (b"[\"not\", \"an object\"]", 0o600),
        (b"{\"a\":1} {\"b\":2}", 0o600),
        (b"", 0o600),
        (b"\xff{}", 0o600),
    ];
    for (bytes, mode) in bad {
        let (_root, runs, home, login) = home_with(b"{\"old\":1}");
        replace(&login, bytes, mode);
        assert!(
            read_sign_in(Program::ClaudeCode, &runs, &home).is_err(),
            "{bytes:?} {mode:o}"
        );
    }
    let (_root, runs, home, login) = home_with(b"{\"old\":1}");
    let mut large = b"{\"a\":\"".to_vec();
    large.resize(SIGN_IN_LARGEST, b'x');
    large.extend_from_slice(b"\"}");
    replace(&login, &large, 0o600);
    assert!(read_sign_in(Program::ClaudeCode, &runs, &home).is_err());
}

#[test]
fn th218_the_helper_follows_no_link_and_reads_no_fifo_or_second_name() {
    use std::os::unix::fs::symlink;
    let elsewhere = tempfile::tempdir().expect("a folder");
    let target = elsewhere.path().join("taken.json");
    std::fs::write(&target, b"{\"taken\":1}").expect("written");
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).expect("mode");

    let (_root, runs, home, login) = home_with(b"{\"old\":1}");
    std::fs::remove_file(&login).expect("removed");
    symlink(&target, &login).expect("a link to the file");
    assert!(read_sign_in(Program::ClaudeCode, &runs, &home).is_err());

    let (_root, runs, home, login) = home_with(b"{\"old\":1}");
    let folder = login.parent().expect("the folder").to_path_buf();
    std::fs::remove_dir_all(&folder).expect("removed");
    std::fs::create_dir(elsewhere.path().join("dot")).expect("a folder");
    std::fs::copy(&target, elsewhere.path().join("dot/.credentials.json")).expect("copied");
    symlink(elsewhere.path().join("dot"), &folder).expect("a link to the folder");
    assert!(read_sign_in(Program::ClaudeCode, &runs, &home).is_err());

    let (_root, runs, home, login) = home_with(b"{\"old\":1}");
    std::fs::hard_link(&login, runs.join(&home).join("second")).expect("a second name");
    assert!(read_sign_in(Program::ClaudeCode, &runs, &home).is_err());

    let (_root, runs, home, login) = home_with(b"{\"old\":1}");
    std::fs::remove_file(&login).expect("removed");
    #[cfg(not(target_os = "linux"))]
    assert!(
        std::process::Command::new("/usr/bin/mkfifo")
            .arg(&login)
            .status()
            .expect("mkfifo")
            .success()
    );
    #[cfg(target_os = "linux")]
    rustix::fs::mknodat(
        rustix::fs::CWD,
        &login,
        FileType::Fifo,
        Mode::from_raw_mode(0o600),
        0,
    )
    .expect("a FIFO");
    assert!(
        read_sign_in(Program::ClaudeCode, &runs, &home).is_err(),
        "a FIFO is refused without a wait"
    );
}

#[test]
fn k12_7_4_a_new_token_replaces_the_old_one_and_never_follows_a_link() {
    let (root, runs, work) = folders();
    let bytes = pipe_bytes(b"{\"tokens\":\"x\"}", Some("ghs_old"));
    let names = prepare(Program::Codex, &runs, &work, &mut bytes.as_slice()).expect("prepared");
    let home = runs.join(&names.home);
    renew_token(&runs, &names.home, &mut &b"ghs_new"[..]).expect("renewed");
    assert_eq!(
        std::fs::read(home.join(GIT_TOKEN_FILE)).expect("read"),
        b"ghs_new"
    );
    assert_eq!(mode(&home.join(GIT_TOKEN_FILE)), 0o600);

    let elsewhere = root.path().join("elsewhere");
    std::fs::write(&elsewhere, "kept").expect("written");
    std::fs::remove_file(home.join(GIT_TOKEN_FILE)).expect("removed");
    std::os::unix::fs::symlink(&elsewhere, home.join(GIT_TOKEN_FILE)).expect("linked");
    renew_token(&runs, &names.home, &mut &b"ghs_third"[..]).expect("renewed");
    assert_eq!(std::fs::read(&elsewhere).expect("read"), b"kept");
    assert_eq!(
        std::fs::read(home.join(GIT_TOKEN_FILE)).expect("read"),
        b"ghs_third"
    );
    let left = std::fs::read_dir(&home).expect("listed").count();
    assert_eq!(
        left, 2,
        "the folder of the login, the token and no temporary file"
    );

    assert!(renew_token(&runs, &names.home, &mut &b""[..]).is_err());
    assert!(renew_token(&runs, "../escape", &mut &b"ghs_x"[..]).is_err());
    let long = vec![b'a'; GIT_TOKEN_LARGEST + 1];
    assert!(renew_token(&runs, &names.home, &mut long.as_slice()).is_err());
}
