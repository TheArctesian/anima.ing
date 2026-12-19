//! The way back with data: the counterexample of the in-place copy back of K10 Section 6.4.9,
//! and the restore into isolated storage that task H175 proposes, under each fault.

use super::{
    LIMIT, VOLUME, WRITTEN_AFTER_THE_UPDATE,
    cause::{Cause, Outcome},
    engine::{Attempt, Engine, Place, Tree},
    files, live, machine,
    restore::{Restore, destination, in_place, isolated},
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

/// What a test changes on the machine or in the item before the item runs.
type Set = fn(&mut Engine, &mut Restore);

struct Case {
    name: &'static str,
    set: Set,
    outcome: Outcome,
    /// The record of the attempt after the item: none when the item was refused before it.
    record: Option<Attempt>,
}

#[test]
fn k10_6_4_9_an_interrupted_copy_back_has_already_emptied_the_live_volume() {
    let faults: [(&str, Set, Cause); 3] = [
        (
            "timeout",
            |_, request| request.deadline = 1,
            Cause::LimitSeconds,
        ),
        (
            "partial data",
            |engine, _| engine.faults.fail_after = Some(1),
            Cause::StepFailed,
        ),
        (
            "disk full",
            |engine, _| {
                engine.free_volumes = 0;
                engine.faults.taken_mid_copy = 6_028;
            },
            Cause::StepFailed,
        ),
    ];
    for (name, set, cause) in faults {
        let mut engine = machine();
        let mut asked = request("in-place");
        set(&mut engine, &mut asked);
        let before = engine.tree(&Place::volume(VOLUME));
        let back = in_place(&mut engine, &asked);
        assert_eq!(back.outcome, Outcome::Failed(cause), "{name}");
        assert!(!back.data_restored, "{name}");
        assert!(!engine.project.running, "{name}");
        // The live volume holds neither the data of the newer version nor the copy: the copy
        // stays, so the operator can ask again, but the data that the newer version wrote is
        // gone from each place.
        let after = engine.tree(&Place::volume(VOLUME));
        assert_ne!(after, before, "{name}");
        assert_ne!(after, engine.tree(&copy_of("db")), "{name}");
        assert!(
            engine
                .trees
                .values()
                .all(|tree| !tree.files.contains_key(WRITTEN_AFTER_THE_UPDATE)),
            "{name}"
        );
    }
}

#[test]
fn k10_6_4_9_a_copy_back_that_succeeds_replaces_the_data_of_the_newer_version() {
    let mut engine = machine();
    let back = in_place(&mut engine, &request("in-place"));
    assert_eq!(back.outcome, Outcome::Succeeded);
    assert!(back.data_restored);
    assert!(engine.project.running);
    // R-689 accepted this loss (stage 2 Section 17.7): each change after the update is gone.
    assert_eq!(
        engine.tree(&Place::volume(VOLUME)),
        engine.tree(&copy_of("db"))
    );
}

const CASES: [Case; 8] = [
    Case {
        name: "insufficient disk before any place is made",
        set: |engine, _| engine.free_volumes = 6_000 + LIMIT - 1,
        outcome: Outcome::Refused(Cause::LimitDisk),
        record: None,
    },
    Case {
        name: "the free disk of the engine cannot be measured",
        set: |engine, _| engine.faults.unmeasured = true,
        outcome: Outcome::Refused(Cause::CopyNotPossible),
        record: None,
    },
    Case {
        name: "the copy does not agree with copies.json",
        set: |engine, _| {
            let copy = engine.trees.get_mut(&copy_of("uploads")).expect("a copy");
            copy.files.insert("a.png".to_owned(), vec![b'q'; 3000]);
        },
        outcome: Outcome::Refused(Cause::CopyUnverified),
        record: None,
    },
    Case {
        name: "timeout during the restore",
        set: |_, request| request.deadline = 1,
        outcome: Outcome::Failed(Cause::LimitSeconds),
        record: Some(Attempt::Failed),
    },
    Case {
        name: "partial data: the copy command ends early",
        set: |engine, _| engine.faults.fail_after = Some(1),
        outcome: Outcome::Failed(Cause::StepFailed),
        record: Some(Attempt::Failed),
    },
    Case {
        name: "partial data: a different writer fills the disk during the restore",
        set: |engine, _| {
            engine.free_volumes = 16_000;
            engine.faults.taken_mid_copy = 12_000;
        },
        outcome: Outcome::Failed(Cause::StepFailed),
        record: Some(Attempt::Failed),
    },
    Case {
        name: "failed verification: a file is missing",
        set: |engine, _| engine.faults.lost_file = Some("pg/wal/1"),
        outcome: Outcome::Failed(Cause::RestoreUnverified),
        record: Some(Attempt::Failed),
    },
    Case {
        name: "failed verification: a file changed with the same length",
        set: |engine, _| engine.faults.changed_file = Some("a.png"),
        outcome: Outcome::Failed(Cause::RestoreUnverified),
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
        assert_eq!(restored.outcome, case.outcome, "{}", case.name);
        assert!(!restored.verified, "{}", case.name);
        // Nothing switched: the project was never stopped and runs the same version on the
        // same places, and the copy and the kept version stay for a later attempt.
        assert_eq!(live(&engine), before, "{}", case.name);
        assert_eq!(engine.stops, 0, "{}", case.name);
        assert!(restore_places(&engine).is_empty(), "{}", case.name);
        assert!(engine.helpers.is_empty(), "{}", case.name);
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
    assert_eq!(restored.outcome, Outcome::Succeeded);
    assert!(restored.verified);
    assert_eq!(live(&engine), before);
    assert_eq!(engine.stops, 0);
    assert!(engine.helpers.is_empty());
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
    // Found at the creation, after the record of the attempt: a failure, not a refusal.
    assert_eq!(restored.outcome, Outcome::Failed(Cause::NameTaken));
    assert_eq!(engine.trees.get(&taken), Some(&other));
    assert_eq!(live(&engine), before);
    assert_eq!(restore_places(&engine), [&taken]);
}

#[test]
fn h175_a_new_attempt_removes_the_leftovers_of_a_lost_one_and_a_replay_of_the_lost_one_is_refused()
{
    let mut engine = machine();
    // The program stopped during the copy of attempt "lost": its container, its place and its
    // record stay. The container mounts the place, so the place goes only after the container.
    let leftover = destination("lost", "db", &Place::volume(VOLUME));
    let partial = Tree {
        attempt: Some("lost".to_owned()),
        files: files(&[("pg/base/1", &[b'o'; 100])]),
    };
    engine.trees.insert(leftover.clone(), partial);
    engine.create_helper("lost", &leftover);
    engine.attempts.insert("lost".to_owned(), Attempt::Started);
    let restored = isolated(&mut engine, &request("retry"));
    assert_eq!(restored.outcome, Outcome::Succeeded);
    assert!(!engine.trees.contains_key(&leftover));
    assert!(engine.helpers.is_empty());
    assert_eq!(engine.attempts.get("lost"), Some(&Attempt::Failed));
    let trees = engine.trees.clone();
    let replay = isolated(&mut engine, &request("lost"));
    assert_eq!(replay.outcome, Outcome::Refused(Cause::NameTaken));
    assert_eq!(engine.trees, trees);
}
