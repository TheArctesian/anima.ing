mod random;

use uuid::Uuid;

use super::super::{
    Level,
    merging::{
        Candidate, Checks, Examined, Fault, Github, Pending, Permission, Refusal, Review, Stop,
        Tally, Verdict, verdict,
    },
    model::{Course, Standing},
};
use crate::ids::RepositoryId;

const HEAD: &str = "4f2a";
const FULL_AUTO: (Course, Level) = (Course::Active, Level::FullAuto);

fn repository(number: u128) -> RepositoryId {
    Uuid::from_u128(number).into()
}

fn examined(head: &str, passed: bool) -> Examined {
    Examined {
        head: head.to_owned(),
        passed,
    }
}

fn tally(passed: u32, failed: u32, unfinished: u32) -> Tally {
    Tally {
        passed,
        failed,
        unfinished,
    }
}

/// A pull request that merges.
fn good() -> Candidate {
    Candidate {
        repository: repository(1),
        branch: "dev".to_owned(),
        head: HEAD.to_owned(),
        piece: Some(Standing::Accepted),
        from_fork: false,
        github: Github::Ready,
        checks: Checks {
            head: HEAD.to_owned(),
            required: tally(2, 0, 0),
            all: tally(3, 0, 0),
            complete: true,
        },
        finish_line: None,
        review: Review::Ended(examined(HEAD, true)),
        changes_own_checks: false,
        own_checks_permitted: false,
        branch_broken: false,
        repairs_branch: false,
    }
}

fn permitted() -> Vec<Permission> {
    vec![Permission {
        repository: repository(1),
        branch: "dev".to_owned(),
        own_procedure: false,
    }]
}

/// The verdict in Full auto for the good pull request after `change`.
fn after(change: impl FnOnce(&mut Candidate)) -> Verdict {
    let mut candidate = good();
    change(&mut candidate);
    verdict(&candidate, FULL_AUTO, &permitted())
}

fn merged() -> Verdict {
    Verdict::Merge {
        head: HEAD.to_owned(),
    }
}

#[test]
fn wks_035_the_hub_merges_the_commit_that_it_examined_and_only_in_full_auto() {
    assert_eq!(after(|_| ()), merged());
    for level in [Level::Propose, Level::Work] {
        let person = Verdict::Person(Stop::Level);
        assert_eq!(
            verdict(&good(), (Course::Active, level), &permitted()),
            person
        );
    }
    assert_eq!(
        after(|pull| pull.github = Github::Merged),
        Verdict::AlreadyMerged
    );
}

#[test]
fn wks_034_no_permission_no_piece_and_no_fork_ever_merges() {
    let refused = |refusal| Verdict::Refused(refusal);
    let none = verdict(&good(), FULL_AUTO, &[]);
    assert_eq!(none, refused(Refusal::NoPermission));
    assert_eq!(
        after(|pull| pull.branch = "main".to_owned()),
        refused(Refusal::NoPermission)
    );
    assert_eq!(
        after(|pull| pull.repository = repository(2)),
        refused(Refusal::NoPermission)
    );
    assert_eq!(
        after(|pull| pull.piece = None),
        refused(Refusal::NotOfThisWorkstream)
    );
    assert_eq!(after(|pull| pull.from_fork = true), refused(Refusal::Fork));
    assert_eq!(
        after(|pull| pull.github = Github::Closed),
        refused(Refusal::Closed)
    );
}

#[test]
fn wks_037_a_project_with_a_procedure_of_its_own_is_never_merged_by_the_hub() {
    let mut own = permitted();
    own[0].own_procedure = true;
    let refused = Verdict::Refused(Refusal::OwnProcedure);
    assert_eq!(verdict(&good(), FULL_AUTO, &own), refused);
}

#[test]
fn wks_001_a_paused_or_finished_workstream_merges_nothing() {
    for course in [Course::Paused, Course::Finished] {
        let now = verdict(&good(), (course, Level::FullAuto), &permitted());
        assert_eq!(now, Verdict::Refused(Refusal::NotActive), "{course:?}");
    }
}

#[test]
fn wks_005_only_an_accepted_piece_merges() {
    for standing in [Standing::Proposed, Standing::Dropped, Standing::Done] {
        let now = after(|pull| pull.piece = Some(standing));
        assert_eq!(now, Verdict::Refused(Refusal::NotAccepted), "{standing:?}");
    }
}

#[test]
fn wks_035_a_check_of_an_old_commit_or_a_part_of_the_checks_proves_nothing() {
    let wait = Verdict::Wait(Pending::Checks);
    assert_eq!(after(|pull| pull.checks.head = "old".to_owned()), wait);
    assert_eq!(after(|pull| pull.checks.complete = false), wait);
    assert_eq!(after(|pull| pull.checks.required = tally(1, 0, 1)), wait);
    let failed = after(|pull| pull.checks.required = tally(1, 1, 0));
    assert_eq!(failed, Verdict::Correct(Fault::Checks));
    let review = after(|pull| pull.review = Review::Ended(examined("old", true)));
    assert_eq!(review, Verdict::Wait(Pending::Review));
}

#[test]
fn wks_035_with_no_required_check_each_check_decides_and_then_the_finish_line() {
    let all = |all: Tally| {
        after(|pull| {
            pull.checks.required = Tally::default();
            pull.checks.all = all;
        })
    };
    assert_eq!(all(tally(3, 0, 0)), merged());
    assert_eq!(all(tally(3, 1, 0)), Verdict::Correct(Fault::Checks));
    let line = |finish_line: Option<Examined>| {
        after(|pull| {
            pull.checks.required = Tally::default();
            pull.checks.all = Tally::default();
            pull.finish_line = finish_line;
        })
    };
    assert_eq!(line(Some(examined(HEAD, true))), merged());
    assert_eq!(
        line(Some(examined(HEAD, false))),
        Verdict::Correct(Fault::Checks)
    );
    assert_eq!(
        line(Some(examined("old", true))),
        Verdict::Wait(Pending::Checks)
    );
    assert_eq!(line(None), Verdict::Person(Stop::NothingChecked));
}

#[test]
fn wks_035_a_review_that_blocks_goes_back_to_the_agent() {
    let blocks = after(|pull| pull.review = Review::Ended(examined(HEAD, false)));
    assert_eq!(blocks, Verdict::Correct(Fault::Review));
    let runs = after(|pull| pull.review = Review::Unfinished);
    assert_eq!(runs, Verdict::Wait(Pending::Review));
    assert_eq!(after(|pull| pull.review = Review::Off), merged());
}

#[test]
fn wks_036_a_moved_branch_is_updated_and_a_conflict_goes_to_the_agent() {
    assert_eq!(after(|pull| pull.github = Github::Behind), Verdict::Update);
    let conflict = after(|pull| pull.github = Github::Conflict);
    assert_eq!(conflict, Verdict::Correct(Fault::Conflict));
}

#[test]
fn wks_038_only_a_repair_goes_into_a_broken_branch() {
    let other = after(|pull| pull.branch_broken = true);
    assert_eq!(other, Verdict::Wait(Pending::Repair));
    let repair = after(|pull| {
        pull.branch_broken = true;
        pull.repairs_branch = true;
    });
    assert_eq!(repair, merged());
}

#[test]
fn wks_040_a_change_of_its_own_checks_and_a_rule_of_the_repository_need_the_person() {
    let own = after(|pull| pull.changes_own_checks = true);
    assert_eq!(own, Verdict::Person(Stop::OwnChecks));
    let permitted = after(|pull| {
        pull.changes_own_checks = true;
        pull.own_checks_permitted = true;
    });
    assert_eq!(permitted, merged());
    let rule = after(|pull| pull.github = Github::Blocked);
    assert_eq!(rule, Verdict::Person(Stop::Repository));
}
