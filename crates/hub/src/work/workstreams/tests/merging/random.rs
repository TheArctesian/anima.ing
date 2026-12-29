//! Random facts for a merge with no person (WKS-035).

use proptest::prelude::*;

use super::{
    Candidate, Checks, Course, Github, HEAD, Level, Review, Standing, Tally, Verdict, examined,
    permitted, repository, tally, verdict,
};

fn head() -> impl Strategy<Value = String> {
    prop_oneof![4 => Just(HEAD.to_owned()), 1 => Just("old".to_owned())]
}

fn counts() -> impl Strategy<Value = Tally> {
    (0..3_u32, 0..2_u32, 0..2_u32)
        .prop_map(|(passed, failed, unfinished)| tally(passed, failed, unfinished))
}

fn pieces() -> impl Strategy<Value = Option<Standing>> {
    prop_oneof![
        6 => Just(Some(Standing::Accepted)),
        1 => Just(Some(Standing::Proposed)),
        1 => Just(Some(Standing::Dropped)),
        1 => Just(Some(Standing::Done)),
        1 => Just(None),
    ]
}

fn courses() -> impl Strategy<Value = Course> {
    prop_oneof![
        4 => Just(Course::Active),
        1 => Just(Course::Paused),
        1 => Just(Course::Finished),
    ]
}

fn candidates() -> impl Strategy<Value = Candidate> {
    let github = prop_oneof![
        5 => Just(Github::Ready),
        1 => Just(Github::Behind),
        1 => Just(Github::Conflict),
        1 => Just(Github::Draft),
        1 => Just(Github::Blocked),
        1 => Just(Github::Unknown),
        1 => Just(Github::Merged),
        1 => Just(Github::Closed),
    ];
    let result = || (head(), any::<bool>()).prop_map(|(head, passed)| examined(&head, passed));
    let review = prop_oneof![
        Just(Review::Off),
        Just(Review::Unfinished),
        result().prop_map(Review::Ended),
    ];
    let branch = prop_oneof![Just("dev".to_owned()), Just("main".to_owned())];
    (
        (1..3_u128, branch, github, review, pieces()),
        (head(), counts(), counts(), any::<bool>()),
        proptest::option::of(result()),
        any::<[bool; 5]>(),
    )
        .prop_map(
            |((id, branch, github, review, piece), checks, finish_line, yes)| Candidate {
                repository: repository(id),
                branch,
                head: HEAD.to_owned(),
                piece,
                from_fork: yes[0],
                github,
                checks: Checks {
                    head: checks.0,
                    required: checks.1,
                    all: checks.2,
                    complete: checks.3,
                },
                finish_line,
                review,
                changes_own_checks: yes[1],
                own_checks_permitted: yes[2],
                branch_broken: yes[3],
                repairs_branch: yes[4],
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4096))]

    /// Whatever the facts are, a merge has an active workstream, a permission for the hub, an
    /// accepted piece, a check that passed for this
    /// commit and none that failed, and no review that blocks (Section 7 of the plan).
    #[test]
    fn wks_035_no_merge_without_each_fact(
        pull in candidates(),
        course in courses(),
        own_procedure in any::<bool>(),
    ) {
        let mut permissions = permitted();
        permissions[0].own_procedure = own_procedure;
        let now = verdict(&pull, (course, Level::FullAuto), &permissions);
        if let Verdict::Merge { head } = now {
            prop_assert!(course == Course::Active && !own_procedure);
            prop_assert_eq!(&head, &pull.head);
            prop_assert!(pull.piece == Some(Standing::Accepted) && !pull.from_fork);
            prop_assert!(pull.repository == repository(1) && pull.branch == "dev");
            prop_assert_eq!(pull.github, Github::Ready);
            prop_assert!(pull.checks.complete && pull.checks.head == head);
            prop_assert!(pull.checks.required.failed == 0 && pull.checks.required.unfinished == 0);
            let line = pull.finish_line.as_ref();
            prop_assert!(pull.checks.required.passed > 0
                || (pull.checks.all.passed > 0 && pull.checks.all.failed == 0)
                || line.is_some_and(|line| line.passed && line.head == head));
            let reviewed = match &pull.review {
                Review::Off => true,
                Review::Unfinished => false,
                Review::Ended(review) => review.passed && review.head == head,
            };
            prop_assert!(reviewed);
            prop_assert!(!pull.changes_own_checks || pull.own_checks_permitted);
            prop_assert!(!pull.branch_broken || pull.repairs_branch);
        }
    }
}
