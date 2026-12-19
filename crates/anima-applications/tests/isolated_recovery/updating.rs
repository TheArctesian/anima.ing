//! The copy step of `application_apply` as K10 Section 6.4.6 accepts it, under each fault of
//! task H175.

use super::{
    BIND, LIMIT, NEWER, VOLUME,
    cause::{Cause, Outcome},
    engine::{Engine, Place},
    live, machine,
    transfer::Check,
    update::{Update, Updated, copy_of, update},
};

const NEXT: &str = "sha256:next";

fn request(check: Check) -> Update {
    Update {
        digests: NEXT,
        deadline: 1_000,
        limit: LIMIT,
        check,
    }
}

/// The bytes of the live volume and the live bind folder of the fixture.
const LIVE_BYTES: u64 = 4000 + 28 + 2000 + 3000 + 1000;

struct Case {
    name: &'static str,
    set: fn(&mut Engine, &mut Update),
    outcome: Outcome,
    stops: usize,
}

const CASES: [Case; 6] = [
    Case {
        name: "insufficient disk before the stop",
        set: |engine, _| engine.free_folders = LIVE_BYTES + LIMIT - 1,
        outcome: Outcome::Refused(Cause::LimitDisk),
        stops: 0,
    },
    Case {
        name: "a volume with no size",
        set: |engine, _| engine.faults.unmeasured = true,
        outcome: Outcome::Refused(Cause::CopyNotPossible),
        stops: 0,
    },
    Case {
        name: "timeout during the copy",
        set: |_, request| request.deadline = 2,
        outcome: Outcome::Failed(Cause::LimitSeconds),
        stops: 1,
    },
    Case {
        name: "partial data: the copy command ends early",
        set: |engine, _| engine.faults.fail_after = Some(2),
        outcome: Outcome::Failed(Cause::StepFailed),
        stops: 1,
    },
    Case {
        name: "partial data: a different writer fills the disk during the copy",
        set: |engine, _| {
            engine.free_folders = LIVE_BYTES + LIMIT;
            engine.faults.taken_mid_copy = 15_000;
        },
        outcome: Outcome::Failed(Cause::StepFailed),
        stops: 1,
    },
    Case {
        name: "failed verification: a file is missing from the copy",
        set: |engine, _| engine.faults.lost_file = Some("pg/wal/1"),
        outcome: Outcome::Failed(Cause::StepFailed),
        stops: 1,
    },
];

#[test]
fn h175_a_failed_copy_step_restarts_the_earlier_version_with_its_volumes_and_copy_unchanged() {
    for case in CASES {
        let mut engine = machine();
        let mut asked = request(Check::Digest);
        (case.set)(&mut engine, &mut asked);
        let before = live(&engine);
        let updated = update(&mut engine, &asked);
        assert_eq!(
            updated,
            Updated {
                outcome: case.outcome,
                copied: false
            },
            "{}",
            case.name
        );
        // The project runs again with the digests that ran before, on the same volumes; the
        // old copy, `copies.json` and the kept version are as they were, and no new copy stays.
        assert_eq!(live(&engine), before, "{}", case.name);
        assert_eq!(engine.stops, case.stops, "{}", case.name);
    }
}

#[test]
fn h175_a_checked_copy_replaces_the_old_copy_and_keeps_the_version_that_ran() {
    let mut engine = machine();
    let updated = update(&mut engine, &request(Check::Digest));
    assert_eq!(
        updated,
        Updated {
            outcome: Outcome::Succeeded,
            copied: true
        }
    );
    assert_eq!(engine.project.digests, NEXT);
    assert_eq!(engine.kept.as_deref(), Some(NEWER));
    assert_eq!(
        engine.tree(&copy_of("db")),
        engine.tree(&Place::volume(VOLUME))
    );
    assert_eq!(
        engine.tree(&copy_of("uploads")),
        engine.tree(&Place::folder(BIND))
    );
}

#[test]
fn k10_6_4_6_counts_and_bytes_accept_a_copy_with_a_changed_file_that_a_digest_refuses() {
    for check in [Check::CountAndBytes, Check::Digest] {
        let mut engine = machine();
        engine.faults.changed_file = Some("pg/base/1");
        let before = live(&engine);
        let updated = update(&mut engine, &request(check));
        if check == Check::CountAndBytes {
            // The accepted check keeps a copy that differs from the volume that it measured.
            assert!(updated.copied);
            assert_ne!(
                engine.tree(&copy_of("db")),
                engine.tree(&Place::volume(VOLUME))
            );
        } else {
            assert_eq!(updated.outcome, Outcome::Failed(Cause::StepFailed));
            assert_eq!(live(&engine), before);
        }
    }
}
