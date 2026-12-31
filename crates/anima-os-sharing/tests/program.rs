#![cfg(target_os = "linux")]
//! The program itself.
use std::{
    fs,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

/// The keys of passwords can be in its memory, and a person can start it in a terminal.
#[test]
fn a_crash_writes_no_memory_to_a_file() {
    let mut program = Command::new(env!("CARGO_BIN_EXE_anima-os-sharing"))
        .arg("request")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let limits = format!("/proc/{}/limits", program.id());
    // It waits for its input. Before that it may need a moment to start.
    let closed = (0..100).any(|_| {
        thread::sleep(Duration::from_millis(50));
        let limits = fs::read_to_string(&limits).unwrap();
        let core = limits.lines().find(|line| line.contains("core file"));
        let words: Vec<_> = core.unwrap().split_whitespace().collect();
        words[4..6] == ["0", "0"]
    });
    drop(program.stdin.take());
    program.wait().unwrap();
    assert!(closed);
}
