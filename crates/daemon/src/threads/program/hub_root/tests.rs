use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::*;

pub(super) fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

fn words(list: &[OsString]) -> Vec<String> {
    list.iter()
        .map(|word| word.to_string_lossy().into_owned())
        .collect()
}

fn paths(root: &str, socket_folder: &str) -> HubPaths {
    HubPaths {
        root: PathBuf::from(root),
        socket_folder: PathBuf::from(socket_folder),
    }
}

/// The arguments of each mode of the sandbox (THR-016): full access, accept edits, ask, plan.
const MODES: [&[&str]; 4] = [
    &["--permission-mode", "bypassPermissions"],
    &["--sandbox", "workspace-write"],
    &["--permission-mode", "default"],
    &["--sandbox", "read-only"],
];

#[test]
fn r782_the_setting_names_two_absolute_plain_folders() {
    let good =
        br#"{"root": "/home/p/.local/share/anima/hub", "socketFolder": "/run/user/1000/anima"}"#;
    assert_eq!(
        parse(good),
        Some(paths(
            "/home/p/.local/share/anima/hub",
            "/run/user/1000/anima"
        ))
    );
    for bad in [
        &br#"{"root": "anima/hub", "socketFolder": "/run/user/1000/anima"}"#[..],
        br#"{"root": "/home/p/../q/hub", "socketFolder": "/run/user/1000/anima"}"#,
        br#"{"root": "/", "socketFolder": "/run/user/1000/anima"}"#,
        br#"{"root": "/home/p/hub"}"#,
        b"not json",
    ] {
        assert_eq!(parse(bad), None, "{}", String::from_utf8_lossy(bad));
    }
}

#[test]
fn r782_the_wall_covers_the_whole_anima_folder_and_a_custom_folder_as_it_is() {
    let linux = paths("/home/p/.local/share/anima/hub", "/run/user/1000/anima");
    assert_eq!(
        covered(&linux),
        [
            PathBuf::from("/home/p/.local/share/anima"),
            PathBuf::from("/run/user/1000/anima")
        ]
    );
    let no_runtime = paths(
        "/home/p/.local/share/anima/hub",
        "/home/p/.local/share/anima/pg",
    );
    assert_eq!(
        covered(&no_runtime),
        [PathBuf::from("/home/p/.local/share/anima")]
    );
    let application = "/Users/p/Library/Application Support/ing.anima.desktop";
    let mac = paths(&format!("{application}/hub"), &format!("{application}/pg"));
    assert_eq!(covered(&mac), [PathBuf::from(application)]);
    let custom = paths("/srv/hub", "/srv/sockets");
    assert_eq!(
        covered(&custom),
        [PathBuf::from("/srv/hub"), PathBuf::from("/srv/sockets")]
    );
    assert!(sockets(&mac).contains(&PathBuf::from(format!("{application}/pg/.s.PGSQL.5432"))));
}

fn wall(program: &str) -> Wall {
    Wall {
        program: PathBuf::from(program),
        hidden: vec![
            PathBuf::from("/run/user/1000"),
            PathBuf::from("/home/p/.local/share/anima"),
        ],
        fixed: vec![PathBuf::from(
            "/home/p/.config/anima-daemon/one-click-hub.json",
        )],
        sockets: vec![PathBuf::from("/run/user/1000/anima/.s.PGSQL.5432")],
    }
}

#[test]
fn r782_each_mode_starts_behind_bwrap_with_the_hub_and_the_runtime_folder_empty() {
    let wall = wall("/usr/bin/bwrap");
    for mode in MODES {
        let args: Vec<String> = mode.iter().map(|arg| (*arg).to_owned()).collect();
        let (program, given) = wall.command(("/opt/agent", &args), Some(("AGENT_THREAD", "t1")));
        assert_eq!(program, OsString::from("/usr/bin/bwrap"));
        let given = words(&given);
        let end = given.iter().position(|word| word == "--").expect("an end");
        let options = &given[..end];
        for folder in ["/run/user/1000", "/home/p/.local/share/anima"] {
            assert!(
                options.windows(2).any(|pair| pair == ["--tmpfs", folder]),
                "{folder} is not walled in {options:?}"
            );
        }
        let setting = "/home/p/.config/anima-daemon/one-click-hub.json";
        assert!(
            options
                .windows(3)
                .any(|three| three == ["--ro-bind", setting, setting])
        );
        for option in ["--unshare-pid", "--unshare-ipc", "--die-with-parent"] {
            assert!(options.contains(&option.to_owned()), "{option}");
        }
        assert!(
            options
                .windows(3)
                .any(|three| three == ["--setenv", "AGENT_THREAD", "t1"])
        );
        let mut program_and_args = vec!["/opt/agent".to_owned()];
        program_and_args.extend(args);
        assert_eq!(given[end + 1..], program_and_args);
    }
    assert!(wall.carries_the_mark());
}

#[test]
fn r782_each_mode_starts_behind_sandbox_exec_with_the_hub_denied() {
    let wall = wall(SANDBOX_EXEC);
    assert!(!wall.carries_the_mark());
    for mode in MODES {
        let args: Vec<String> = mode.iter().map(|arg| (*arg).to_owned()).collect();
        let (program, given) = wall.command(("/opt/agent", &args), None);
        assert_eq!(program, OsString::from(SANDBOX_EXEC));
        let given = words(&given);
        assert_eq!(given[0], "-p");
        let profile = &given[1];
        assert!(profile.contains(
            "(deny file-read* file-write* (subpath (param \"P0\")) (subpath (param \"P1\")))"
        ));
        assert!(profile.contains("(deny file-write* (literal (param \"P2\")))"));
        assert!(profile.contains(
            "(deny network-outbound (remote unix-socket (path-literal (param \"P3\"))))"
        ));
        assert!(
            given
                .windows(2)
                .any(|pair| pair == ["-D", "P1=/home/p/.local/share/anima"])
        );
        let mut program_and_args = vec!["/opt/agent".to_owned()];
        program_and_args.extend(args);
        assert_eq!(
            given[given.len() - program_and_args.len()..],
            program_and_args
        );
    }
    // A rule with no path would deny each write or each connection.
    let bare = Wall {
        sockets: Vec::new(),
        fixed: Vec::new(),
        ..wall
    };
    let profile = words(&bare.command(("/opt/agent", &[]), None).1)[1].clone();
    assert!(!profile.contains("(deny network-outbound"));
    assert!(!profile.contains("(deny file-write*)"));
}

#[test]
fn r782_a_setting_that_is_a_link_a_pipe_or_too_long_does_not_read() {
    let folder = tempfile::tempdir().expect("a folder");
    assert_eq!(read(folder.path()), Ok(None));
    let elsewhere = folder.path().join("elsewhere.json");
    std::fs::write(
        &elsewhere,
        br#"{"root": "/a/hub", "socketFolder": "/a/pg"}"#,
    )
    .expect("file");
    std::os::unix::fs::symlink(&elsewhere, folder.path().join(SETTING)).expect("link");
    assert_eq!(read(folder.path()), Err(WallError::Setting));
    std::fs::remove_file(folder.path().join(SETTING)).expect("removed");
    rustix::fs::mknodat(
        rustix::fs::CWD,
        folder.path().join(SETTING),
        rustix::fs::FileType::Fifo,
        rustix::fs::Mode::from_raw_mode(0o600),
        0,
    )
    .expect("a pipe");
    assert_eq!(read(folder.path()), Err(WallError::Setting));
    std::fs::remove_file(folder.path().join(SETTING)).expect("removed");
    let long = format!(
        r#"{{"root": "/a/hub", "socketFolder": "/a/pg", "more": "{}"}}"#,
        "x".repeat(20_000)
    );
    std::fs::write(folder.path().join(SETTING), long).expect("long");
    assert_eq!(read(folder.path()), Err(WallError::Setting));
}

#[test]
fn r782_a_folder_of_the_hub_that_a_run_moved_refuses_the_start() {
    let folder = tempfile::tempdir().expect("a folder");
    let home = folder.path().canonicalize().expect("real");
    let gone = paths(
        home.join("moved/anima/hub").to_str().expect("text"),
        home.join("moved/anima/pg").to_str().expect("text"),
    );
    let built = build(&gone, &home.join(SETTING));
    assert!(
        matches!(built, Err(WallError::Missing | WallError::NoProgram)),
        "{built:?}"
    );
}

/// Each refusal of the wall is a fixed sentence with no path in it (LOG-007).
#[test]
fn r782_a_refusal_of_the_wall_names_no_path() {
    for error in [
        WallError::Setting,
        WallError::Missing,
        WallError::NoProgram,
        WallError::NoNamespace,
    ] {
        let text = error.to_string();
        assert!(!text.contains('/'), "{text}");
    }
    assert!(WallError::NoNamespace.to_string().contains("AppArmor"));
}

/// A wall program that cannot make the namespaces is no wall: the start is refused.
#[cfg(target_os = "linux")]
#[test]
fn r782_a_wall_program_that_fails_its_namespaces_is_no_wall() {
    assert!(!wall::namespaces_work(Path::new("/bin/false")));
    assert!(!wall::namespaces_work(Path::new("/no/such/bwrap")));
}
