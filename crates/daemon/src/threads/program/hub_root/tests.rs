use std::ffi::OsString;
use std::path::PathBuf;

use super::*;

fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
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

/// The arguments of each mode of the sandbox (THR-016): full access, accept edits, ask, plan.
const MODES: [&[&str]; 4] = [
    &["--permission-mode", "bypassPermissions"],
    &["--sandbox", "workspace-write"],
    &["--permission-mode", "default"],
    &["--sandbox", "read-only"],
];

#[test]
fn r782_the_hub_folders_follow_the_folders_of_the_person() {
    let linux = hub_folders(&env(&[("HOME", "/home/p")]), false);
    assert_eq!(
        linux.folders,
        [
            PathBuf::from("/home/p/.local/share/anima/hub"),
            PathBuf::from("/home/p/.local/share/anima/pg"),
        ]
    );
    let xdg = env(&[
        ("HOME", "/home/p"),
        ("XDG_DATA_HOME", "/data/p"),
        ("XDG_RUNTIME_DIR", "/run/user/1000"),
    ]);
    assert_eq!(
        hub_folders(&xdg, false).folders,
        [
            PathBuf::from("/data/p/anima/hub"),
            PathBuf::from("/data/p/anima/pg"),
            PathBuf::from("/run/user/1000/anima"),
        ]
    );
    let mac = hub_folders(&env(&[("HOME", "/Users/p")]), true);
    let application = "/Users/p/Library/Application Support/ing.anima.desktop";
    assert_eq!(
        mac.folders,
        [
            PathBuf::from(format!("{application}/hub")),
            PathBuf::from(format!("{application}/pg")),
        ]
    );
    assert!(
        mac.sockets
            .contains(&PathBuf::from(format!("{application}/pg/.s.PGSQL.5432")))
    );
    assert!(
        mac.sockets
            .contains(&PathBuf::from(format!("{application}/pg/link.sock")))
    );
    assert_eq!(
        hub_folders(&env(&[("HOME", "home")]), false),
        HubFolders::default()
    );
    assert_eq!(hub_folders(&env(&[]), true), HubFolders::default());
}

#[test]
fn r782_each_mode_starts_behind_bwrap_with_the_hub_root_empty_on_linux() {
    let hub = hub_folders(&env(&[("HOME", "/home/p")]), false);
    for mode in MODES {
        let args: Vec<String> = mode.iter().map(|arg| (*arg).to_owned()).collect();
        let (program, wall) = walled(("/opt/agent", &args), &hub, false).expect("a wall");
        assert_eq!(program, OsString::from(BWRAP));
        let wall = words(&wall);
        let end = wall
            .iter()
            .position(|word| word == "--")
            .expect("an end of the options");
        let options = &wall[..end];
        for folder in [
            "/home/p/.local/share/anima/hub",
            "/home/p/.local/share/anima/pg",
        ] {
            assert!(
                options.windows(2).any(|pair| pair == ["--tmpfs", folder]),
                "{folder} is not walled in {options:?}"
            );
        }
        assert!(options.contains(&"--unshare-pid".to_owned()));
        assert!(options.windows(2).any(|pair| pair == ["--proc", "/proc"]));
        let mut program_and_args = vec!["/opt/agent".to_owned()];
        program_and_args.extend(args);
        assert_eq!(wall[end + 1..], program_and_args);
    }
}

#[test]
fn r782_each_mode_starts_behind_sandbox_exec_with_the_hub_root_denied_on_macos() {
    let hub = hub_folders(&env(&[("HOME", "/Users/p")]), true);
    for mode in MODES {
        let args: Vec<String> = mode.iter().map(|arg| (*arg).to_owned()).collect();
        let (program, wall) = walled(("/opt/agent", &args), &hub, true).expect("a wall");
        assert_eq!(program, OsString::from(SANDBOX_EXEC));
        let wall = words(&wall);
        assert_eq!(wall[0], "-p");
        let profile = &wall[1];
        assert!(profile.contains("(allow default)"));
        assert!(profile.contains(
            "(deny file-read* file-write* (subpath (param \"P0\")) (subpath (param \"P1\")))"
        ));
        assert!(profile.contains("(remote unix-socket (path-literal (param \"P2\")))"));
        let root = "P0=/Users/p/Library/Application Support/ing.anima.desktop/hub";
        assert!(wall.windows(2).any(|pair| pair == ["-D", root]));
        let mut program_and_args = vec!["/opt/agent".to_owned()];
        program_and_args.extend(args);
        assert_eq!(
            wall[wall.len() - program_and_args.len()..],
            program_and_args
        );
    }
}

#[test]
fn r782_a_computer_with_no_hub_starts_the_program_as_it_is() {
    let none = HubFolders::default();
    assert_eq!(walled(("/opt/agent", &[]), &none, false), None);
    assert_eq!(walled(("/opt/agent", &[]), &none, true), None);
    let folder = tempfile::tempdir().expect("a folder");
    let home = folder.path().to_str().expect("text").to_owned();
    let hub = hub_folders(&env(&[("HOME", &home)]), false);
    assert_eq!(existing(hub), HubFolders::default());
}

/// A real start through `Start` on Linux: the program reads nothing of the hub root, and a
/// file beside it stays readable. Needs `bwrap` and user namespaces; it says so when they lack.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn r782_a_run_on_a_one_click_computer_cannot_read_the_hub_root() {
    if !std::path::Path::new(BWRAP).is_file() {
        eprintln!("skipped: {BWRAP} is not installed");
        return;
    }
    let folder = tempfile::tempdir().expect("a folder");
    let home = folder.path().canonicalize().expect("real");
    let root = home.join(".local/share/anima/hub");
    std::fs::create_dir_all(&root).expect("hub root");
    std::fs::write(root.join("vault.key"), "key of the hub").expect("key");
    std::fs::write(home.join("notes"), "of the person").expect("notes");
    // The root of this test process, as /proc shows it, would lead past the empty folder where
    // Yama permits it (ptrace_scope 0); the own process numbers of the wall hide it also there.
    let script = format!(
        "cat '{key}' || echo refused; cat '/proc/{pid}/root{key}' || echo hidden; cat '{notes}'",
        key = root.join("vault.key").display(),
        pid = std::process::id(),
        notes = home.join("notes").display()
    );
    let args = vec!["-c".to_owned(), script];
    let env = env(&[
        ("HOME", home.to_str().expect("text")),
        ("PATH", "/usr/bin:/bin"),
    ]);
    let start = crate::threads::program::Start {
        program: "/bin/sh",
        args: &args,
        env: &env,
        folder: home.to_str().expect("text"),
    };
    let output = start
        .command()
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .expect("runs");
    let text = String::from_utf8_lossy(&output.stdout);
    if String::from_utf8_lossy(&output.stderr).contains("bwrap:") && !text.contains("refused") {
        eprintln!("skipped: bwrap cannot make a namespace here");
        return;
    }
    assert!(
        !text.contains("key of the hub"),
        "the run read the hub root: {text}"
    );
    assert!(text.contains("refused"));
    assert!(text.contains("hidden"));
    assert!(text.contains("of the person"));
}
