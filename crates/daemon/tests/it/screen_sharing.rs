use std::{
    io::Write as _,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[test]
fn local_host_rejects_invalid_and_unenrolled_requests_with_only_fixed_replies() {
    for (request, expected) in [
        ("not-json\n", "error:request\n"),
        (
            "{\"program\":\"/missing/wayvnc\",\"socket\":\"/missing/link.sock\",\"output\":null}\n",
            "error:enrolment\n",
        ),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_anima-daemon"))
            .arg("screen-sharing-host")
            .env_clear()
            .env("HOME", folder.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(request.as_bytes())
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("invalid local request must exit without a stuck stdin task");
            }
            thread::sleep(Duration::from_millis(20));
        }
        let result = child.wait_with_output().unwrap();
        assert!(!result.status.success());
        assert_eq!(result.stdout, expected.as_bytes());
        assert!(
            result.stderr.is_empty(),
            "internal mode must never print subprocess output"
        );
    }
}
