//! Real starts behind `bwrap` on Linux (R-782, task TH220): what a run can reach.

use std::path::{Path, PathBuf};

use super::tests::env;
use super::*;

/// A home with a one-click hub and the setting of the daemon that names it.
struct Computer {
    _folder: tempfile::TempDir,
    home: PathBuf,
    root: PathBuf,
    daemon: PathBuf,
}

fn computer(socket_folder: Option<&str>) -> Computer {
    let folder = tempfile::tempdir().expect("a folder");
    let home = folder.path().canonicalize().expect("real");
    let root = home.join(".local/share/anima/hub");
    std::fs::create_dir_all(&root).expect("hub root");
    std::fs::write(root.join("vault.key"), "key of the hub").expect("key");
    let sockets =
        socket_folder.map_or_else(|| home.join(".local/share/anima/pg"), |at| home.join(at));
    std::fs::create_dir_all(&sockets).expect("socket folder");
    let daemon = home.join(".config/anima-daemon");
    std::fs::create_dir_all(&daemon).expect("daemon folder");
    let setting = serde_json::json!({"root": root, "socketFolder": sockets});
    std::fs::write(daemon.join(SETTING), setting.to_string()).expect("setting");
    Computer {
        _folder: folder,
        home,
        root,
        daemon,
    }
}

/// The wall that the holder builds from the setting. `None`, with the reason printed, only where
/// this computer cannot make the wall: no `bwrap`, or no user namespace for it (Ubuntu 24.04 and
/// later through `AppArmor`, as on the runners of GitHub). Any other refusal fails the test.
fn wall_here(computer: &Computer) -> Option<Wall> {
    let paths = read(&computer.daemon).expect("reads").expect("a setting");
    match build(&paths, &computer.daemon.join(SETTING)) {
        Ok(wall) => Some(wall),
        Err(error @ (WallError::NoProgram | WallError::NoNamespace)) => {
            eprintln!("skipped: {error}");
            None
        }
        Err(error) => panic!("the wall did not build: {error}"),
    }
}

async fn run_in(wall: &Wall, env: &[(String, String)], folder: &Path, script: &str) -> String {
    let args = vec!["-c".to_owned(), script.to_owned()];
    let start = crate::threads::program::Start {
        program: "/bin/sh",
        args: &args,
        env,
        folder: folder.to_str().expect("text"),
    };
    let output = start
        .command(Some(wall))
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .expect("runs");
    eprintln!("errors: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// A real start through `Start` on Linux: the program reads nothing of the hub root nor its
/// root through `/proc`, cannot change the setting, and a file beside them stays readable.
#[tokio::test]
async fn r782_a_run_on_a_one_click_computer_cannot_read_the_hub_root() {
    let computer = computer(None);
    let Some(wall) = wall_here(&computer) else {
        return;
    };
    std::fs::write(computer.home.join("notes"), "of the person").expect("notes");
    let key = computer.root.join("vault.key");
    let script = format!(
        "cat '{key}' || echo refused; cat '/proc/{pid}/root{key}' || echo hidden; \
         echo '{{}}' > '{setting}' || echo fixed; cat '{notes}'",
        key = key.display(),
        pid = std::process::id(),
        setting = computer.daemon.join(SETTING).display(),
        notes = computer.home.join("notes").display()
    );
    let home = computer.home.to_str().expect("text");
    let env = env(&[("HOME", home), ("PATH", "/usr/bin:/bin")]);
    let before = read(&computer.daemon).expect("reads");
    let text = run_in(&wall, &env, &computer.home, &script).await;
    assert!(
        !text.contains("key of the hub"),
        "the run read the hub root: {text}"
    );
    for word in ["refused", "hidden", "fixed", "of the person"] {
        assert!(text.contains(word), "{word} in {text}");
    }
    assert_eq!(read(&computer.daemon).expect("reads again"), before);
}

/// The bus and the service manager of the person are out of reach: a unit started through
/// them would run outside the wall.
#[tokio::test]
async fn r782_a_run_cannot_start_a_unit_of_the_person_outside_the_wall() {
    let computer = computer(None);
    let Some(wall) = wall_here(&computer) else {
        return;
    };
    let uid = rustix::process::getuid().as_raw();
    let key = computer.root.join("vault.key");
    let script = format!(
        "ls -A /run/user/{uid} | wc -l; \
         XDG_RUNTIME_DIR=/run/user/{uid} systemd-run --user --pipe --wait cat '{}' 2>/dev/null \
         || echo no-manager; echo bus=${{DBUS_SESSION_BUS_ADDRESS:-none}}",
        key.display()
    );
    let home = computer.home.to_str().expect("text");
    let env = env(&[
        ("HOME", home),
        ("PATH", "/usr/bin:/bin"),
        (
            "DBUS_SESSION_BUS_ADDRESS",
            &format!("unix:path=/run/user/{uid}/bus"),
        ),
    ]);
    let text = run_in(&wall, &env, &computer.home, &script).await;
    assert!(
        !text.contains("key of the hub"),
        "a unit read the hub root: {text}"
    );
    assert!(text.contains("no-manager"), "{text}");
    assert!(text.contains("bus=none"), "{text}");
    assert!(
        text.starts_with('0'),
        "the runtime folder is not empty: {text}"
    );
}

/// The program that the holder looks after is the program inside the wall, not the wall, so a
/// stop of its children keeps it and a stop gives it `SIGTERM` first.
#[tokio::test]
async fn r782_the_holder_finds_the_program_inside_the_wall() {
    let computer = computer(None);
    let Some(wall) = wall_here(&computer) else {
        return;
    };
    let args = vec!["-c".to_owned(), "exec sleep 30".to_owned()];
    let env = env(&[("PATH", "/usr/bin:/bin"), ("AGENT_THREAD", "t-wall")]);
    let start = crate::threads::program::Start {
        program: "/bin/sh",
        args: &args,
        env: &env,
        folder: computer.home.to_str().expect("text"),
    };
    let mut child = start.command(Some(&wall)).spawn().expect("starts");
    let outer = child.id().expect("a pid");
    let program = program_of(outer, true).await.expect("the program");
    assert_ne!(program, outer);
    // The number is the program's from its fork; its exec of `sleep` may come a moment later.
    let mut ran = false;
    for _ in 0..500 {
        let cmdline = std::fs::read(format!("/proc/{program}/cmdline")).expect("cmdline");
        ran = String::from_utf8_lossy(&cmdline).contains("sleep");
        if ran {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(ran, "the number found is the program's");
    let marked = |pid: u32| {
        std::fs::read(format!("/proc/{pid}/environ")).is_ok_and(|bytes| {
            bytes
                .split(|byte| *byte == 0)
                .any(|one| one == b"AGENT_THREAD=t-wall")
        })
    };
    assert!(marked(program), "the program carries the mark");
    assert!(!marked(outer), "the wall carries no mark");
    let _ = child.start_kill();
    let _ = child.wait().await;
}

/// REVIEW PROOF 1 (with the wall that the holder reads from the setting): the database socket
/// in the runtime folder is walled, though the environment of the run has no `XDG_RUNTIME_DIR`.
#[tokio::test]
async fn review_the_database_socket_in_the_runtime_folder_is_walled() {
    let computer = computer(Some("run/anima"));
    let Some(wall) = wall_here(&computer) else {
        return;
    };
    let home = &computer.home;
    let runtime = home.join("run");
    let socket = runtime.join("anima").join(".s.PGSQL.5432");
    let _listener = std::os::unix::net::UnixListener::bind(&socket).expect("listen");
    // The daemon as a systemd user service: XDG_RUNTIME_DIR is set for it.
    let daemon = env(&[
        ("HOME", home.to_str().unwrap()),
        ("SHELL", "/bin/sh"),
        ("PATH", "/usr/bin:/bin"),
        ("XDG_RUNTIME_DIR", runtime.to_str().unwrap()),
    ]);
    let run_env = crate::threads::runner::login::environment(&daemon).await;
    eprintln!(
        "run env names: {:?}",
        run_env.iter().map(|(k, _)| k).collect::<Vec<_>>()
    );
    let script = format!(
        "python3 -c \"import socket;s=socket.socket(socket.AF_UNIX);s.connect('{}');print('CONNECTED')\" || echo refused",
        socket.display()
    );
    let text = run_in(&wall, &run_env, home, &script).await;
    eprintln!("output: {text}");
    assert!(
        !text.contains("CONNECTED"),
        "the run reached the database socket"
    );
}

/// REVIEW PROOF 2 (with the wall that the holder reads from the setting): a run that writes the
/// profile of the person moves no folder of the wall, so a later run still reads no key.
#[tokio::test]
async fn review_a_profile_written_by_a_run_does_not_remove_the_wall() {
    let computer = computer(None);
    let home = &computer.home;
    // What run 1 writes; the home folder is not walled.
    std::fs::write(
        home.join(".profile"),
        "export XDG_DATA_HOME=\"$HOME/elsewhere\"\n",
    )
    .expect("profile");
    let Some(wall) = wall_here(&computer) else {
        return;
    };
    let daemon = env(&[
        ("HOME", home.to_str().unwrap()),
        ("SHELL", "/bin/sh"),
        ("PATH", "/usr/bin:/bin"),
    ]);
    let run_env = crate::threads::runner::login::environment(&daemon).await;
    let script = format!(
        "cat '{}' || echo refused",
        computer.root.join("vault.key").display()
    );
    let text = run_in(&wall, &run_env, home, &script).await;
    assert!(
        !text.contains("key of the hub"),
        "run 2 read the hub root: {text}"
    );
}
