//! The arguments of the two wall programs, and the program inside a wall of Linux.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::Path;

use super::{BWRAP, Wall};

/// Pure: the options of `bwrap` before the program. Its own process numbers and its own
/// `/proc` keep `/proc/<pid>/root` of the hub out of reach, its own IPC keeps shared memory
/// out, and its end follows the end of the holder.
pub(super) fn bwrap(wall: &Wall, mark: Option<(&str, &str)>) -> Vec<OsString> {
    let mut words: Vec<OsString> = [
        "--dev-bind",
        "/",
        "/",
        "--unshare-pid",
        "--unshare-ipc",
        "--die-with-parent",
        "--proc",
        "/proc",
    ]
    .map(OsString::from)
    .into();
    for folder in &wall.hidden {
        words.push("--tmpfs".into());
        words.push(folder.into());
    }
    for file in &wall.fixed {
        words.push("--ro-bind".into());
        words.push(file.into());
        words.push(file.into());
    }
    if let Some((name, value)) = mark {
        words.extend(["--setenv", name, value].map(OsString::from));
    }
    words.push("--".into());
    words
}

/// Pure: the options of `sandbox-exec` before the program. Each path comes as a parameter
/// (`-D`), so no path is written into the profile. A rule with no path is left out: a `deny`
/// with no filter would deny each write or each connection.
pub(super) fn sandbox_exec(wall: &Wall) -> Vec<OsString> {
    let mut parameters: Vec<&Path> = Vec::new();
    let mut profile = String::from("(version 1)\n(allow default)\n");
    for (action, paths, form) in [
        (
            "file-read* file-write*",
            &wall.hidden,
            "(subpath (param \"P{}\"))",
        ),
        ("file-write*", &wall.fixed, "(literal (param \"P{}\"))"),
        (
            "network-outbound",
            &wall.sockets,
            "(remote unix-socket (path-literal (param \"P{}\")))",
        ),
    ] {
        if paths.is_empty() {
            continue;
        }
        let _ = write!(profile, "(deny {action}");
        for path in paths {
            let _ = write!(
                profile,
                " {}",
                form.replace("{}", &parameters.len().to_string())
            );
            parameters.push(path);
        }
        profile.push_str(")\n");
    }
    let mut words: Vec<OsString> = vec!["-p".into(), profile.into()];
    for (at, path) in parameters.into_iter().enumerate() {
        words.push("-D".into());
        let mut parameter = OsString::from(format!("P{at}="));
        parameter.push(path);
        words.push(parameter);
    }
    words
}

/// I/O: the process of the program that the holder started as `outer`: itself when it is no
/// wall of Linux; below a `bwrap` it is the first process of the first process (the wall's own
/// first process of the namespace). `None` when it does not show within a second.
pub(in crate::threads) async fn program_of(outer: u32) -> Option<u32> {
    let exe = std::fs::read_link(format!("/proc/{outer}/exe")).ok();
    if !exe.is_some_and(|exe| BWRAP.iter().any(|path| exe == Path::new(path))) {
        return Some(outer);
    }
    for _ in 0..100 {
        if let Some(program) = first_child(outer).and_then(first_child) {
            return Some(program);
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    None
}

fn first_child(pid: u32) -> Option<u32> {
    std::fs::read_to_string(format!("/proc/{pid}/task/{pid}/children"))
        .ok()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// I/O: whether `bwrap` at `program` can make the namespaces of the wall on this computer: it
/// runs itself with `--version` inside them. A system that refuses unprivileged user
/// namespaces (Ubuntu from version 24.04, through `AppArmor`) gives `false`.
#[cfg(target_os = "linux")]
pub(super) fn namespaces_work(program: &Path) -> bool {
    std::process::Command::new(program)
        .args(["--dev-bind", "/", "/", "--unshare-pid", "--unshare-ipc"])
        .args(["--die-with-parent", "--proc", "/proc", "--"])
        .arg(program)
        .arg("--version")
        .env_clear()
        .current_dir("/")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
