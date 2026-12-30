#![cfg(target_os = "linux")]
//! A planted password and planted names through the real session, and then a search of all that it
//! leaves.
use std::{
    fs,
    io::{ErrorKind, Write as _},
    os::unix::fs::{DirBuilderExt as _, PermissionsExt as _},
    process::{Command, Stdio},
};

use serde_json::{Value, json};

const ROOTS: [&str; 2] = ["/run/current-system", "/persist"];
const HISTORY: &str = "/persist/anima-console-activity";
const PROGRAMS: &str = "/run/current-system/sw/bin";
const ID: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";
const PASSWORD: &str = "planted-pass-word";
const NAME: &str = "planted-private-name";

/// Quotes its input in all that it writes, and writes down how it was called.
const QUOTES: &str = r#"#!/bin/sh
{ printf '%s\n' "$@"; env; } >>/persist/called
input=$(cat)
printf '%s\n' "$input" >&2
echo '{"version":1,"ok":false,"error":{"code":"planted-pass-word","message":"planted-private-name"}}'
exit 1
"#;

struct Appliance;

impl Appliance {
    fn new() -> Self {
        for path in ROOTS {
            assert_eq!(
                fs::symlink_metadata(path).unwrap_err().kind(),
                ErrorKind::NotFound
            );
        }
        let appliance = Self;
        fs::create_dir_all(PROGRAMS).unwrap();
        fs::create_dir_all("/persist").unwrap();
        fs::DirBuilder::new().mode(0o700).create(HISTORY).unwrap();
        for name in [
            "anima-os-folders",
            "anima-os-bring-over",
            "anima-os-sharing",
        ] {
            let path = format!("{PROGRAMS}/{name}");
            fs::write(&path, QUOTES).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        appliance
    }
}

impl Drop for Appliance {
    fn drop(&mut self) {
        for path in ROOTS {
            let _ = fs::remove_dir_all(path);
        }
    }
}

fn requests() -> [(&'static str, Value); 7] {
    let source = json!({"kind":"server","address":"nas","name":NAME,"password":PASSWORD});
    let items = json!([{"path":NAME,"skip":[]}]);
    [
        ("bring-browse", json!({"source":source,"path":NAME})),
        (
            "bring-start",
            json!({"requestId":ID,"source":source,"items":items,"folder":ID}),
        ),
        (
            "folder-file-remove",
            json!({"folder":ID,"path":NAME,"kind":"file","confirm":NAME,"confirmed":true}),
        ),
        ("folder-remove", json!({"folder":ID,"confirm":NAME})),
        (
            "sharing-person-add",
            json!({"name":NAME,"password":PASSWORD,"folders":[]}),
        ),
        (
            "sharing-password-set",
            json!({"person":ID,"password":PASSWORD}),
        ),
        ("activity", json!({})),
    ]
}

#[test]
#[ignore = "requires root and unused appliance paths in a disposable Linux container"]
fn a_planted_password_and_planted_names_stay_nowhere() {
    let _appliance = Appliance::new();
    let mut child = Command::new(env!("CARGO_BIN_EXE_anima-os-session"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let requests = requests();
    // One line that is too long is refused, and the session goes on.
    let long = json!({"id":"long","op":"status","args":{"path":PASSWORD.repeat(20_000)}});
    writeln!(input, "{long}").unwrap();
    for (at, (op, args)) in requests.iter().enumerate() {
        // One change runs at a time, so each request waits for the one before it.
        let request = json!({"id":format!("{at}"),"op":op,"args":args});
        writeln!(input, "{request}").unwrap();
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    drop(input);
    let output = child.wait_with_output().unwrap();
    let answers = String::from_utf8(output.stdout).unwrap();
    assert_eq!(answers.lines().count(), requests.len() + 2);
    assert!(answers.contains("This is too much for one request."));
    let errors = String::from_utf8_lossy(&output.stderr);
    for planted in [PASSWORD, NAME] {
        assert!(!answers.contains(planted) && !errors.contains(planted));
        let left = Command::new("grep")
            .args(["-rlF", planted, "/persist", "/run", "/tmp", "/var/log"])
            .output()
            .unwrap();
        let left = String::from_utf8_lossy(&left.stdout);
        assert!(
            left.lines().all(|path| path.starts_with(PROGRAMS)),
            "{left}"
        );
    }
    let history = fs::read_to_string(format!("{HISTORY}/actions.json")).unwrap();
    for (action, count) in [
        ("start-bring-over", 1),
        ("remove-file", 1),
        ("remove-folder", 1),
        ("add-person", 1),
        ("set-person-password", 1),
    ] {
        assert_eq!(history.matches(action).count(), count, "{action}");
    }
}
