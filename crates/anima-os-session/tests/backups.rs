#![cfg(target_os = "linux")]
//! A planted recovery key through the real session, and then a search of all that it leaves.
use std::{
    fs,
    io::{ErrorKind, Write as _},
    os::unix::fs::{DirBuilderExt as _, PermissionsExt as _},
    path::Path,
    process::{Command, Stdio},
};

use serde_json::{Value, json};

const ROOTS: [&str; 2] = ["/run/current-system", "/persist"];
const HISTORY: &str = "/persist/anima-console-activity";
const PROGRAM: &str = "/run/current-system/sw/bin/anima-os-backup";
const PLACE: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";
const KEY: &str = "ANMA-PLNT-ED00-SECR-ET00-KEY0-0000-0001";

/// Writes the key to its error output, and writes down how it was called.
const BACKUP: &str = r#"#!/bin/sh
{ printf '%s\n' "$@"; env; } >>/persist/called
cat >&2
echo ANMA-PLNT-ED00-SECR-ET00-KEY0-0000-0001 >&2
case "$2" in
    create) echo '{"version":1,"ok":true,"data":{"recoveryKey":"ANMA-PLNT-ED00-SECR-ET00-KEY0-0000-0001"}}';;
    check) echo '{"version":1,"ok":false,"error":{"code":"key_refused","message":"ANMA-PLNT-ED00-SECR-ET00-KEY0-0000-0001"}}';;
    *) echo 'ANMA-PLNT-ED00-SECR-ET00-KEY0-0000-0001'; exit 1;;
esac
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
        fs::create_dir_all(Path::new(PROGRAM).parent().unwrap()).unwrap();
        fs::create_dir_all("/persist").unwrap();
        fs::DirBuilder::new().mode(0o700).create(HISTORY).unwrap();
        fs::write(PROGRAM, BACKUP).unwrap();
        fs::set_permissions(PROGRAM, fs::Permissions::from_mode(0o755)).unwrap();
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

#[test]
#[ignore = "requires root and unused appliance paths in a disposable Linux container"]
fn a_planted_recovery_key_is_only_in_its_one_answer() {
    let _appliance = Appliance::new();
    let mut child = Command::new(env!("CARGO_BIN_EXE_anima-os-session"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let requests = [
        ("backup-key-create", json!({"place":PLACE})),
        ("backup-key-check", json!({"place":PLACE,"recoveryKey":KEY})),
        ("backup-key-check", json!({"place":KEY,"recoveryKey":KEY})),
        (
            "backup-adopt",
            json!({"fileSystem":"8A1B","name":"Attic","recoveryKey":KEY}),
        ),
        ("activity", json!({})),
    ];
    for (at, (op, args)) in requests.iter().enumerate() {
        // One change runs at a time, so each request waits for the one before it.
        let request = json!({"id":format!("{at}"),"op":op,"args":args});
        writeln!(input, "{request}").unwrap();
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    drop(input);
    let output = child.wait_with_output().unwrap();
    let answers: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(answers.len(), requests.len() + 1);
    for answer in &answers {
        let holds = answer.to_string().contains(KEY);
        assert_eq!(holds, answer["id"] == "0", "{}", answer["id"]);
    }
    assert!(!String::from_utf8_lossy(&output.stderr).contains(KEY));

    let history = fs::read_to_string(format!("{HISTORY}/actions.json")).unwrap();
    assert_eq!(history.matches("check-recovery-key").count(), 2);
    let called = fs::read_to_string("/persist/called").unwrap();
    assert!(called.contains("--key-fd"));
    let left = Command::new("grep")
        .args(["-rlF", KEY, "/persist", "/run", "/tmp", "/var/log"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&left.stdout).trim(), PROGRAM);
}
