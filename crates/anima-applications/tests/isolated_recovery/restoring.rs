//! The way back with data: the counterexample of the in-place copy back of K10 Section 6.4.9,
//! and the restore into isolated storage that task H175 proposes, under each fault.

use super::{
    LIMIT, VOLUME, WRITTEN_AFTER_THE_UPDATE,
    cause::Cause,
    engine::{Attempt, Engine, Place, Tree},
    files, live, machine,
    restore::{Restore, Restored, destination, in_place, isolated},
    restore_places,
    transfer::Check,
    update::copy_of,
};

fn request(attempt: &'static str) -> Restore {
    Restore {
        attempt,
        deadline: 1_000,
        limit: LIMIT,
        check: Check::Digest,
    }
}

const fn refused(cause: Cause) -> Restored {
    Restored {
        cause: Some(cause),
        done: false,
    }
}

/// What a test changes on the machine or in the item before the item runs.
type Set = fn(&mut Engine, &mut Restore);

struct Case {
    name: &'static str,
    set: Set,
    cause: Cause,
    /// The record of the attempt after the item: none when the item was refused before it.
    record: Option<Attempt>,
}

#[test]
fn k10_6_4_9_an_interrupted_copy_back_has_already_emptied_the_live_volume() {
    let faults: [(&str, Set); 3] = [
        ("timeout", |_, request| request.deadline = 1),
        ("partial data", |engine, _| {
            engine.faults.fail_after = Some(1);
        }),
        ("disk full", |engine, _| {
            engine.free_volumes = 0;
            engine.faults.taken_mid_copy = 6_028;
        }),
    ];
    for (name, set) in faults {
        let mut engine = machine();
        let mut asked = request("in-place");
        set(&mut engine, &mut asked);
        let before = engine.tree(&Place::volume(VOLUME));
        let restored = in_place(&mut engine, &asked);
        assert!(!restored.done, "{name}");
        assert!(!engine.project.running, "{name}");
        // The copy is still there, so the operator can ask again; but the newer version's own
        // data is gone from each place, and no step can bring it back.
        assert_ne!(engine.tree(&Place::volume(VOLUME)), before, "{name}");
        assert!(
            engine
                .trees
                .values()
                .all(|tree| !tree.files.contains_key(WRITTEN_AFTER_THE_UPDATE)),
            "{name}"
        );
    }
}

const CASES: [Case; 8] = [
    Case {
        name: "insufficient disk before any place is made",
        set: |engine, _| engine.free_volumes = 6_000 + LIMIT - 1,
        cause: Cause::LimitDisk,
        record: None,
    },
    Case {
        name: "the free disk of the engine cannot be measured",
        set: |engine, _| engine.faults.unmeasured = true,
        cause: Cause::CopyNotPossible,
        record: None,
    },
    Case {
        name: "the copy does not agree with copies.json",
        set: |engine, _| {
            let copy = engine.trees.get_mut(&copy_of("uploads")).expect("a copy");
            copy.files.insert("a.png".to_owned(), vec![b'q'; 3000]);
        },
        cause: Cause::CopyUnverified,
        record: None,
    },
    Case {
        name: "timeout during the restore",
        set: |_, request| request.deadline = 1,
        cause: Cause::LimitSeconds,
        record: Some(Attempt::Failed),
    },
    Case {
        name: "partial data: the copy command ends early",
        set: |engine, _| engine.faults.fail_after = Some(1),
        cause: Cause::StepFailed,
        record: Some(Attempt::Failed),
    },
    Case {
        name: "partial data: a different writer fills the disk during the restore",
        set: |engine, _| {
            engine.free_volumes = 16_000;
            engine.faults.taken_mid_copy = 12_000;
        },
        cause: Cause::StepFailed,
        record: Some(Attempt::Failed),
    },
    Case {
        name: "failed verification: a file is missing",
        set: |engine, _| engine.faults.lost_file = Some("pg/wal/1"),
        cause: Cause::RestoreUnverified,
        record: Some(Attempt::Failed),
    },
    Case {
        name: "failed verification: a file changed with the same length",
        set: |engine, _| engine.faults.changed_file = Some("a.png"),
        cause: Cause::RestoreUnverified,
        record: Some(Attempt::Failed),
    },
];

#[test]
fn h175_each_fault_of_an_isolated_restore_leaves_the_running_application_and_its_volumes_unchanged()
{
    for case in CASES {
        let mut engine = machine();
        let mut asked = request("a1");
        (case.set)(&mut engine, &mut asked);
        let before = live(&engine);
        let restored = isolated(&mut engine, &asked);
        assert_eq!(restored, refused(case.cause), "{}", case.name);
        // Nothing switched: the project was never stopped and runs the same version on the
        // same places, and the copy and the kept version stay for a later attempt.
        assert_eq!(live(&engine), before, "{}", case.name);
        assert_eq!(engine.stops, 0, "{}", case.name);
        assert!(restore_places(&engine).is_empty(), "{}", case.name);
        assert_eq!(
            engine.attempts.get("a1").copied(),
            case.record,
            "{}",
            case.name
        );
    }
}

#[test]
fn h175_a_verified_isolated_restore_switches_nothing() {
    let mut engine = machine();
    let before = live(&engine);
    let restored = isolated(&mut engine, &request("a1"));
    assert_eq!(
        restored,
        Restored {
            cause: None,
            done: true
        }
    );
    assert_eq!(live(&engine), before);
    assert_eq!(engine.stops, 0);
    assert_eq!(engine.attempts.get("a1"), Some(&Attempt::Verified));
    let manifest = engine.manifest.clone().expect("the copy stays");
    for (key, (source, _)) in &manifest.folders {
        let target = destination("a1", key, source);
        assert_eq!(engine.tree(&target), engine.tree(&copy_of(key)), "{key}");
        assert!(
            !engine.project.mounts.values().any(|place| *place == target),
            "{key}"
        );
    }
}

#[test]
fn h175_a_reused_volume_name_is_refused_and_that_volume_is_not_written() {
    let mut engine = machine();
    let taken = destination("a1", "db", &Place::volume(VOLUME));
    let other = Tree {
        attempt: None,
        files: files(&[("of-a-different-owner", b"kept")]),
    };
    engine.trees.insert(taken.clone(), other.clone());
    let before = live(&engine);
    let restored = isolated(&mut engine, &request("a1"));
    assert_eq!(restored, refused(Cause::NameTaken));
    assert_eq!(engine.trees.get(&taken), Some(&other));
    assert_eq!(live(&engine), before);
    assert_eq!(restore_places(&engine), [&taken]);
}

#[test]
fn h175_a_new_attempt_removes_the_leftovers_of_a_lost_one_and_a_replay_of_the_lost_one_is_refused()
{
    let mut engine = machine();
    // The program stopped during the copy of attempt "lost": its place and record stay.
    let leftover = destination("lost", "db", &Place::volume(VOLUME));
    let partial = Tree {
        attempt: Some("lost".to_owned()),
        files: files(&[("pg/base/1", &[b'o'; 100])]),
    };
    engine.trees.insert(leftover.clone(), partial);
    engine.attempts.insert("lost".to_owned(), Attempt::Started);
    let restored = isolated(&mut engine, &request("retry"));
    assert_eq!(
        restored,
        Restored {
            cause: None,
            done: true
        }
    );
    assert!(!engine.trees.contains_key(&leftover));
    assert_eq!(engine.attempts.get("lost"), Some(&Attempt::Failed));
    let trees = engine.trees.clone();
    assert_eq!(
        isolated(&mut engine, &request("lost")),
        refused(Cause::NameTaken)
    );
    assert_eq!(engine.trees, trees);
}
