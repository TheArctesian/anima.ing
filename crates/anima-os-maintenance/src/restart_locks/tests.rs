use super::{Closure, RestartLock, held_in, parse_job, valid_job};
use proptest::prelude::*;
use std::{fs, io::Write as _, os::unix::fs::symlink};

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().expect("temporary folder")
}

#[test]
fn a_held_lock_names_its_job_until_it_is_dropped() {
    let folder = folder();
    let lock = RestartLock::hold_in(folder.path(), "artifact upload 0192f6b0")
        .expect("hold")
        .expect("folder exists");
    assert_eq!(
        held_in(folder.path()).expect("held"),
        ["artifact upload 0192f6b0"]
    );
    drop(lock);
    assert_eq!(held_in(folder.path()).expect("held"), Vec::<String>::new());
    assert_eq!(fs::read_dir(folder.path()).expect("list").count(), 0);
}

#[test]
fn a_system_without_the_folder_gives_no_lock_and_holds_nothing() {
    let missing = folder().path().join("absent");
    assert!(
        RestartLock::hold_in(&missing, "build")
            .expect("hold")
            .is_none()
    );
    assert_eq!(held_in(&missing).expect("held"), Vec::<String>::new());
}

#[test]
fn an_entry_whose_holder_died_is_stale_and_removed() {
    let folder = folder();
    let stale = folder
        .path()
        .join("0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e.lock");
    fs::write(&stale, br#"{"schema":1,"job":"gone"}"#).expect("write");
    assert_eq!(held_in(folder.path()).expect("held"), Vec::<String>::new());
    assert!(!stale.exists());
}

#[test]
fn a_held_lock_with_an_unreadable_record_still_holds_the_restart() {
    let folder = folder();
    let path = folder
        .path()
        .join("0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e.lock");
    let mut file = fs::File::create(&path).expect("create");
    file.write_all(b"\xff not json").expect("write");
    file.lock().expect("lock");
    assert_eq!(held_in(folder.path()).expect("held"), ["unnamed work"]);
}

#[test]
fn links_and_foreign_names_never_hold_and_are_not_followed() {
    let folder = folder();
    let target = folder.path().join("target");
    fs::write(&target, b"keep").expect("write");
    symlink(
        &target,
        folder
            .path()
            .join("0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e.lock"),
    )
    .expect("link");
    fs::write(folder.path().join("notes.lock"), b"x").expect("write");
    assert_eq!(held_in(folder.path()).expect("held"), Vec::<String>::new());
    assert_eq!(fs::read(&target).expect("target"), b"keep");
    assert!(folder.path().join("notes.lock").exists());
}

#[test]
fn a_closed_folder_gives_no_new_lock_until_the_closure_ends() {
    let folder = folder();
    let closure = Closure::close_in(folder.path()).expect("close");
    let refused = RestartLock::hold_in(folder.path(), "build").expect_err("closed");
    assert!(refused.to_string().contains("preparing a restart"));
    drop(closure);
    assert!(
        RestartLock::hold_in(folder.path(), "build")
            .expect("hold")
            .is_some()
    );
}

#[test]
fn a_kept_closure_stays_for_the_restart() {
    let folder = folder();
    Closure::close_in(folder.path()).expect("close").keep();
    assert!(RestartLock::hold_in(folder.path(), "build").is_err());
    // The next preparation reuses the marker that the earlier restart left.
    drop(Closure::close_in(folder.path()).expect("close again"));
    assert!(
        RestartLock::hold_in(folder.path(), "build")
            .expect("hold")
            .is_some()
    );
}

#[test]
fn too_many_entries_defer_the_restart() {
    let folder = folder();
    for index in 0..300 {
        fs::write(folder.path().join(format!("junk-{index}")), b"").expect("write");
    }
    assert!(held_in(folder.path()).is_err());
}

#[test]
fn job_names_are_short_and_printable() {
    assert!(valid_job("agent workspace 0192f6b0"));
    for invalid in [
        "",
        " lead",
        "trail ",
        "line\nbreak",
        "token=abc",
        &"x".repeat(65),
    ] {
        assert!(!valid_job(invalid), "{invalid:?}");
    }
}

proptest! {
    #[test]
    fn any_record_bytes_give_a_valid_job_or_none(bytes in proptest::collection::vec(any::<u8>(), 0..400)) {
        if let Some(job) = parse_job(Some(&bytes)) {
            prop_assert!(valid_job(&job));
            prop_assert!(bytes.len() <= 256);
        }
    }

    #[test]
    fn a_written_record_reads_back(job in "[a-z0-9][a-z0-9 :#._-]{0,62}[a-z0-9]") {
        let bytes = serde_json::to_vec(&super::Record { schema: 1, job: job.clone() }).expect("encode");
        prop_assert_eq!(parse_job(Some(&bytes)), Some(job));
    }
}
