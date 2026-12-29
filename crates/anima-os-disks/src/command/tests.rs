use super::{DIAGNOSTIC_LIMIT, Error, Handling, Process, Stuck, excerpt, observe, wait};
use std::{
    io,
    process::ExitStatus,
    time::{Duration, Instant},
};

#[test]
fn excerpt_keeps_the_end_and_is_bounded() {
    let mut bytes = vec![b'a'; 3 * DIAGNOSTIC_LIMIT];
    bytes.extend_from_slice(b"\nfinal error");
    let text = excerpt(&bytes);
    assert!(text.len() <= DIAGNOSTIC_LIMIT + 16);
    assert!(text.ends_with("final error"));
}

#[test]
fn excerpt_withholds_password_hashes_and_control_characters() {
    let text = excerpt(b"bad hash $y$j9T$salt$value\n\x1b[31mred\x07\n");
    assert!(!text.contains("$y$"));
    assert!(text.contains("[line withheld]"));
    assert!(text.contains("[31mred") && !text.contains('\x1b'));
}

#[test]
fn a_read_is_bounded_by_time_and_by_output_and_keeps_its_exit_code() {
    let limit = Duration::from_secs(10);
    let (code, bytes) = observe("sh", &["-c", "echo report; exit 12"], limit).expect("report");
    assert_eq!((code, bytes.as_slice()), (12, b"report\n".as_slice()));
    assert!(matches!(
        observe("sleep", &["30"], Duration::from_millis(100)),
        Err(Error::CommandTimeout("sleep"))
    ));
    assert!(matches!(
        observe("sh", &["-c", "head -c 5000000 /dev/zero; exit 0"], limit),
        Err(Error::Command("sh"))
    ));
}

/// A command stuck in the kernel: it never ends, and waiting for it would never return.
#[derive(Default)]
struct Unkillable {
    killed: bool,
    awaited: bool,
}

impl Process for Unkillable {
    fn poll(&mut self) -> io::Result<Option<ExitStatus>> {
        Ok(None)
    }
    fn kill_group(&mut self) {
        self.killed = true;
    }
    fn reap(&mut self) {
        self.awaited = true;
    }
}

#[test]
fn a_stuck_read_is_left_behind_and_a_stuck_write_is_awaited() {
    let limit = Duration::from_millis(10);
    let start = Instant::now();
    let mut read = Unkillable::default();
    assert!(
        wait(&mut read, limit, Stuck::Leave)
            .expect("no error")
            .is_none()
    );
    assert!(read.killed && !read.awaited);
    assert!(start.elapsed() < Duration::from_secs(5));

    let mut write = Unkillable::default();
    assert!(
        wait(&mut write, limit, Handling::within(limit).stuck)
            .expect("no error")
            .is_none()
    );
    assert!(write.killed && write.awaited);
}

#[test]
fn a_read_with_no_time_left_does_not_start() {
    assert!(matches!(
        observe("a-program-that-does-not-exist", &[], Duration::ZERO),
        Err(Error::CommandTimeout(_))
    ));
}
