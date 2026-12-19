//! Each hostile input of the daemon side is refused by the second unit and changes no program
//! (ROL-010 to ROL-013, ROL-041; the hostile requests of U3).

use super::machine::TestMachine;
use super::{Bench, TIME, key, program, record};
use crate::update::ledger::RESULT_FILE;
use crate::update::unit::{RECORD_FILE, REQUEST_FILE, SIGNATURE_FILE, STAGED_FILE};

/// Runs the unit and says the cause of its result, if it wrote one; the program must not change.
fn refused(bench: &Bench) -> Option<String> {
    let mut machine = TestMachine::new(&bench.layout);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.2.0\n", "nothing is installed");
    assert_eq!(machine.restarts, 0, "the daemon is not restarted");
    assert!(!bench.layout.pending().exists());
    let result = bench.own(RESULT_FILE)?;
    assert_eq!(result["result"], "refused");
    Some(result["cause"].as_str().unwrap().to_owned())
}

#[test]
fn rol_010_a_record_signed_by_another_key_is_refused() {
    let bench = Bench::new("0.2.0");
    let bytes = program("good", "0.3.0");
    let (record, signature) = release_record::sign(&record("0.3.0", &bytes), &key(), TIME).unwrap();
    bench.put(RECORD_FILE, &record);
    bench.put(SIGNATURE_FILE, signature.as_bytes());
    bench.put(STAGED_FILE, &bytes);
    bench.ask("0.3.0", false, 1);
    assert_eq!(refused(&bench).as_deref(), Some("record_signature"));
}

#[test]
fn rol_010_a_changed_file_is_refused_after_a_good_record() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    bench.put(STAGED_FILE, &program("evil", "0.3.0"));
    assert_eq!(refused(&bench).as_deref(), Some("file_mismatch"));
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    let mut longer = program("good", "0.3.0");
    longer.push(b'!');
    bench.put(STAGED_FILE, &longer);
    assert_eq!(
        refused(&bench).as_deref(),
        Some("file_mismatch"),
        "a longer file"
    );
}

#[test]
fn rol_010_a_request_for_another_version_than_the_record_is_refused() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    bench.ask("0.4.0", false, 2);
    assert_eq!(
        refused(&bench).as_deref(),
        Some("record_signature"),
        "the signature names 0.3.0"
    );
}

#[test]
fn rol_012_a_lower_version_is_refused() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.1.0", "good", 1);
    assert_eq!(refused(&bench).as_deref(), Some("lower_version"));
    let bench = Bench::new("0.2.0");
    bench.stage("0.2.0", "good", 1);
    assert_eq!(
        refused(&bench).as_deref(),
        Some("lower_version"),
        "the same version"
    );
}

#[test]
fn rol_010_a_missing_record_or_signature_is_refused() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    std::fs::remove_file(bench.layout.inbox.join(RECORD_FILE)).unwrap();
    assert_eq!(refused(&bench).as_deref(), Some("record_mismatch"));
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    bench.put(SIGNATURE_FILE, b"\xff\xfe");
    assert_eq!(refused(&bench).as_deref(), Some("record_signature"));
}

#[test]
fn rol_010_a_request_that_is_a_link_a_fifo_too_large_or_not_a_request_is_left() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    let request = bench.layout.inbox.join(REQUEST_FILE);
    let target = bench.layout.own.join("installed.json");
    std::fs::remove_file(&request).unwrap();
    std::os::unix::fs::symlink(&target, &request).unwrap();
    assert_eq!(refused(&bench), None, "a link");
    std::fs::remove_file(&request).unwrap();
    nix::unistd::mkfifo(
        &request,
        nix::sys::stat::Mode::S_IRUSR | nix::sys::stat::Mode::S_IWUSR,
    )
    .unwrap();
    assert_eq!(
        refused(&bench),
        None,
        "a FIFO, not opened for a read that waits"
    );
    std::fs::remove_file(&request).unwrap();
    bench.put(REQUEST_FILE, &vec![b' '; 9000]);
    assert_eq!(refused(&bench), None, "a request of 9000 bytes");
    bench.put(
        REQUEST_FILE,
        br#"{"version":"0.3.0","again":false,"id":5,"path":"/etc/shadow"}"#,
    );
    assert_eq!(refused(&bench), None, "an extra field");
}

#[test]
fn rol_010_a_staged_file_that_is_a_link_is_refused() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    let staged = bench.layout.inbox.join(STAGED_FILE);
    std::fs::remove_file(&staged).unwrap();
    std::os::unix::fs::symlink(bench.layout.current(), &staged).unwrap();
    assert_eq!(refused(&bench).as_deref(), Some("file_mismatch"));
}

#[test]
fn rol_010_a_folder_that_others_can_write_is_not_read() {
    use std::os::unix::fs::PermissionsExt as _;
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    std::fs::set_permissions(&bench.layout.inbox, std::fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(refused(&bench), None);
}
