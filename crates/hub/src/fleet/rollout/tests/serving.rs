//! What the two update routes give a daemon (K8 Section 8.3), and the bounded read of a body.

use std::path::PathBuf;

use daemon_core::wire::UpdateRequest;
use proptest::prelude::*;

use super::{NEW, OLD, release, version};
use crate::fleet::{
    builds::Version,
    rollout::{
        Said, Target,
        release::{FileTurns, Gathered, Kept, program_file, record_answer, served},
    },
};

fn kept(text: &str, target: Target) -> Kept {
    let mut held = release(text, "0.0.0");
    held.target = target;
    Kept {
        release: held,
        restore_needed: false,
        record: b"{ \"format\": 1 }\n".to_vec(),
        signature: "untrusted comment: signature\nRW...\n".to_owned(),
        file: PathBuf::from("/nonexistent/anima-daemon"),
        size: 4,
    }
}

fn shelf() -> Vec<Kept> {
    vec![
        kept(NEW, Target::LinuxX8664),
        kept(OLD, Target::LinuxX8664),
        kept(NEW, Target::DarwinUniversal),
    ]
}

fn said(previous: Option<&str>) -> Said {
    Said {
        target: Some(Target::LinuxX8664),
        switch_on: true,
        previous: previous.map(version),
        busy: false,
        last: None,
    }
}

fn request(text: &str, target: &str) -> UpdateRequest {
    UpdateRequest {
        version: text.to_owned(),
        target: target.to_owned(),
    }
}

/// What the hub tells the device now, and the version that it runs.
fn facts(told: Option<&str>, installed: &str) -> (Option<Version>, Option<Version>) {
    (told.map(version), Some(version(installed)))
}

#[test]
fn k8_8_3_a_device_gets_the_version_that_the_hub_tells_it_now() {
    let held = shelf();
    let given = served(
        &request(NEW, "linux-x86_64"),
        facts(Some(NEW), OLD),
        Some(&said(None)),
        &held,
    );
    assert_eq!(given, Some(&held[0]));
}

#[test]
fn rol_031_a_device_gets_its_previous_version_for_a_rollback() {
    let held = shelf();
    let given = served(
        &request(OLD, "linux-x86_64"),
        facts(None, NEW),
        Some(&said(Some(OLD))),
        &held,
    );
    assert_eq!(given, Some(&held[1]));
}

#[test]
fn k8_8_3_each_other_request_is_no_release() {
    let held = shelf();
    let now = facts(Some(NEW), OLD);
    let refused = [
        // A version that the hub does not tell and that is not the previous version.
        served(&request(OLD, "linux-x86_64"), now, Some(&said(None)), &held),
        // The target of a different machine: a daemon token reads no other target.
        served(
            &request(NEW, "darwin-universal"),
            now,
            Some(&said(None)),
            &held,
        ),
        // Text that names no release.
        served(
            &request("0.3", "linux-x86_64"),
            now,
            Some(&said(None)),
            &held,
        ),
        served(
            &request(NEW, "linux-aarch64"),
            now,
            Some(&said(None)),
            &held,
        ),
        // A version that the hub tells but does not hold.
        served(
            &request("0.9.0", "linux-x86_64"),
            facts(Some("0.9.0"), OLD),
            Some(&said(None)),
            &held,
        ),
    ];
    assert_eq!(refused, [None; 5]);
}

#[test]
fn r_908_a_daemon_with_no_update_member_gets_the_newest_release_of_its_target() {
    let held = shelf();
    for target in ["linux-x86_64", "darwin-universal"] {
        let given = served(&request(NEW, target), facts(None, OLD), None, &held);
        assert_eq!(given.map(|kept| kept.release.version), Some(version(NEW)));
    }
    // The version that it runs already is not lower than its daemonVersion.
    let same = served(&request(NEW, "linux-x86_64"), facts(None, NEW), None, &held);
    assert_eq!(same, Some(&held[0]));
}

#[test]
fn rol_012_a_daemon_with_no_update_member_gets_no_lower_version_and_no_older_release() {
    let held = shelf();
    let refused = [
        // Lower than the version that the daemon runs (ROL-012).
        served(&request(OLD, "linux-x86_64"), facts(None, NEW), None, &held),
        // Not lower, but not the release that the hub would tell: a newer one is kept.
        served(&request(OLD, "linux-x86_64"), facts(None, OLD), None, &held),
        // Higher than the newest kept release: the hub keeps none of it.
        served(
            &request("9.0.0", "linux-x86_64"),
            facts(None, OLD),
            None,
            &held,
        ),
        // A daemon whose version the hub does not know, as after no batch.
        served(&request(NEW, "linux-x86_64"), (None, None), None, &held),
    ];
    assert_eq!(refused, [None; 4]);
}

#[test]
fn the_record_answer_carries_the_signed_bytes_and_the_signature() {
    let held = kept(NEW, Target::LinuxX8664);
    let answer = record_answer(&held).unwrap();
    let (bytes, signature) = answer.parts().unwrap();
    assert_eq!(bytes, held.record);
    assert_eq!(signature, held.signature);
}

#[tokio::test]
async fn a_program_file_whose_length_is_not_the_size_of_the_record_does_not_go_out() {
    let folder = tempfile::tempdir().unwrap();
    let mut held = kept(NEW, Target::LinuxX8664);
    held.file = folder.path().join("anima-daemon");
    std::fs::write(&held.file, b"abcd").unwrap();
    let (_, length) = program_file(&held).await.unwrap();
    assert_eq!(length, 4);
    std::fs::write(&held.file, b"abcde").unwrap();
    let changed = program_file(&held).await.unwrap_err();
    assert_eq!(changed.kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn k8_8_3_two_files_go_out_at_once_and_a_third_request_waits_for_none() {
    let turns = FileTurns::default();
    let first = turns.take().unwrap();
    let _second = turns.take().unwrap();
    assert!(turns.take().is_none());
    drop(first);
    assert!(turns.take().is_some());
}

proptest! {
    /// A body in any chunks is kept whole when it fits its limit, and refused at the chunk that
    /// passes the limit; a length that the sender gives plays no part.
    #[test]
    fn a_body_is_kept_whole_or_refused_at_its_limit(
        chunks in prop::collection::vec(prop::collection::vec(any::<u8>(), 0..64), 0..16),
        limit in 0usize..512,
    ) {
        let mut gathered = Gathered::new(limit);
        let mut sent = Vec::new();
        let mut taken = true;
        for chunk in &chunks {
            sent.extend_from_slice(chunk);
            if !gathered.push(chunk) {
                taken = false;
                break;
            }
        }
        prop_assert_eq!(taken, sent.len() <= limit);
        if taken {
            prop_assert_eq!(gathered.into_bytes(), sent);
        }
    }
}
