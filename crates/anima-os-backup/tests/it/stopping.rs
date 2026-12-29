//! Restores that must not touch live files, and runs that must end.
use std::{
    fs,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

use anima_os_backup::{CopySource, Failure, Reason, Restored};

use crate::fake::{COPY, Fake, copy_id, manifest};

/// `$6` is the folder after `--target`.
const RESTORED: &str = r#"
if [ "$3" = ls ]; then
  if [ "$6" = '/docs/notes[1].txt' ] || [ "$6" = /docs/lost.txt ]; then
    echo "{\"message_type\":\"node\",\"name\":\"x\",\"type\":\"file\",\"path\":\"$6\"}"
  fi
  exit 0
fi
echo text > "$6/notes[1].txt"
echo '{"message_type":"status","percent_done":1,"total_bytes":5,"bytes_restored":5}'
echo '{"message_type":"summary","total_files":1,"files_restored":1,"total_bytes":5,"bytes_restored":5}'"#;

fn restore(fake: &Fake, path: &str) -> Result<Restored, Failure> {
    let copy = copy_id();
    let beside = fake.path("beside");
    let mut progress = |_| ();
    fake.repository()
        .restore((&copy, path), &beside, &mut progress)
}

#[test]
fn one_file_is_restored_into_a_new_folder() {
    let fake = Fake::new(RESTORED);
    let restored = restore(&fake, "/docs/notes[1].txt").unwrap();
    assert_eq!((restored.files, restored.bytes), (1, 5));
    assert!(fake.path("beside/notes[1].txt").is_file());
    let beside = fake.path("beside");
    assert_eq!(
        fake.arguments(),
        format!(
            "--json\n--no-lock\nls\n--\n{COPY}\n/docs/notes[1].txt\n--json\n--no-lock\nrestore\n{COPY}:/docs\n--target\n{}\n--overwrite\nnever\n--include\n/notes\\[1\\].txt\n",
            beside.display()
        )
    );
}

#[test]
fn a_restore_never_uses_a_folder_that_exists() {
    let fake = Fake::new(RESTORED);
    fs::create_dir(fake.path("beside")).unwrap();
    fs::write(fake.path("beside/live"), "live").unwrap();
    let failure = restore(&fake, "/docs/notes[1].txt").unwrap_err();
    assert_eq!(failure.reason, Reason::BadRequest);
    assert_eq!(fs::read(fake.path("beside/live")).unwrap(), b"live");
    assert_eq!(fake.arguments(), "");
}

#[test]
fn a_path_that_steps_up_is_refused() {
    let fake = Fake::new(RESTORED);
    for path in ["/docs/../../etc/passwd", "docs/a", ""] {
        assert!(restore(&fake, path).is_err(), "{path}");
    }
    assert_eq!(fake.arguments(), "");
}

#[test]
fn a_restore_that_does_not_finish_leaves_nothing() {
    let error = r#"echo '{"message_type":"error","error":{"message":"disk"},"during":"restore","item":"/a"}' >&2"#;
    let part = Fake::new(&format!("{RESTORED}\n{error}\nexit 1"));
    let failure = restore(&part, "/docs/notes[1].txt").unwrap_err();
    assert_eq!(failure.reason, Reason::Incomplete);
    assert!(!part.path("beside").exists());

    // restic succeeds with an empty answer for a path that the copy does not hold.
    let nothing = Fake::new(RESTORED);
    let failure = restore(&nothing, "/docs/other.txt").unwrap_err();
    assert_eq!(failure.reason, Reason::BadRequest);
    assert!(!nothing.arguments().contains("restore"));
    // A success that did not bring the file back is not a success.
    let failure = restore(&nothing, "/docs/lost.txt").unwrap_err();
    assert_eq!(failure.reason, Reason::Internal);
    assert!(!nothing.path("beside").exists());
}

fn stop(fake: &Fake, limit: Duration, cancel: &AtomicBool) -> (Reason, Duration) {
    let source = CopySource {
        manifest: &manifest("server"),
        manifest_file: &fake.path("manifest.json"),
        server: "attic",
        paths: &[fake.path("source")],
        limit,
    };
    let progress = &mut |_| ();
    let started = Instant::now();
    let failure = fake
        .engine
        .at(&fake.place, cancel)
        .copy(&source, progress)
        .unwrap_err();
    (failure.reason, started.elapsed())
}

/// restic answers an interrupt with status 130, after it removes its lock.
const WAITS: &str = r#"trap 'echo x > "$here/unlocked"; exit 130' INT
echo > "$here/started"
while :; do /bin/sleep 0.05; done"#;

#[test]
fn a_cancel_lets_restic_remove_its_lock() {
    let fake = Fake::new(WAITS);
    let cancel = AtomicBool::new(false);
    let (reason, took) = thread::scope(|scope| {
        scope.spawn(|| {
            while !fake.path("started").exists() {
                thread::sleep(Duration::from_millis(10));
            }
            cancel.store(true, Ordering::Relaxed);
        });
        stop(&fake, Duration::from_secs(60), &cancel)
    });
    assert_eq!(reason, Reason::Cancelled);
    assert!(fake.path("unlocked").exists());
    assert!(took < Duration::from_secs(15), "{took:?}");
}

#[test]
fn a_run_past_its_limit_is_stopped() {
    let fake = Fake::new(WAITS);
    let (reason, took) = stop(&fake, Duration::from_millis(500), &AtomicBool::new(false));
    assert_eq!(reason, Reason::Incomplete);
    assert!(took < Duration::from_secs(15), "{took:?}");
}

#[test]
fn output_without_an_end_is_stopped() {
    let fake = Fake::new("while :; do printf '%01000d' 0 || exit 1; done");
    let (reason, took) = stop(&fake, Duration::from_secs(60), &AtomicBool::new(false));
    assert_eq!(reason, Reason::Internal);
    assert!(took < Duration::from_secs(30), "{took:?}");
}
