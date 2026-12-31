//! The program itself: its words, its descriptors and its exit status. Each request here is
//! refused before the program looks for a record of the system.
use std::{
    io::Write as _,
    process::{Command, Stdio},
};

use serde_json::Value;

fn ask(words: &[&str], input: &str) -> (i32, Value) {
    let mut program = Command::new(env!("CARGO_BIN_EXE_anima-os-backup"))
        .args(words)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // The program can end without reading it.
    let _ = program.stdin.take().unwrap().write_all(input.as_bytes());
    let ended = program.wait_with_output().unwrap();
    let answer = serde_json::from_slice(&ended.stdout).unwrap();
    (ended.status.code().unwrap(), answer)
}

#[test]
fn words_that_are_no_command_are_refused_in_json() {
    let (status, answer) = ask(&["erase", "--json"], "");
    assert_eq!((status, &answer["ok"]), (2, &Value::Bool(false)));
    assert_eq!(answer["error"]["code"], "bad_request");
}

#[test]
fn a_request_is_read_from_the_standard_input() {
    let long = format!(r#"{{"fileSystem":"a","name":"{}"}}"#, "a".repeat(20_000));
    let extra = r#"{"fileSystem":"a","name":"b","format":true}"#;
    // The name is not valid, so this one is refused only after it was read.
    let read = r#"{"fileSystem":"a","name":""}"#;
    let message = |input: &str| {
        let (status, answer) = ask(&["place", "add", "--input-fd", "0"], input);
        assert_eq!(status, 2);
        answer["error"]["message"].as_str().unwrap().to_owned()
    };
    for refused in ["", "{}", extra, &long] {
        assert_eq!(message(refused), "The request is not valid.");
    }
    assert_eq!(message(read), "Choose a name of 1 to 64 characters.");
}

/// The keys of passwords can be in its memory, and a person can start it in a terminal.
#[cfg(target_os = "linux")]
#[test]
fn a_crash_writes_no_memory_to_a_file() {
    let mut program = Command::new(env!("CARGO_BIN_EXE_anima-os-backup"))
        .args(["place", "add", "--input-fd", "0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let limits = format!("/proc/{}/limits", program.id());
    // It waits for its input. Before that it may need a moment to start.
    let closed = (0..100).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let limits = std::fs::read_to_string(&limits).unwrap();
        let core = limits.lines().find(|line| line.contains("core file"));
        let words: Vec<_> = core.unwrap().split_whitespace().collect();
        words[4..6] == ["0", "0"]
    });
    drop(program.stdin.take());
    program.wait().unwrap();
    assert!(closed);
}
