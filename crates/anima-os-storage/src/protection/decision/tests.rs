use super::*;

const ALONE: Seen = Seen {
    target: State::Before,
    joined: Joined::No,
    members: 1,
    working: 1,
    balance: Balance::None,
    replace: Replace::Never,
    mirrored: false,
    no_loader_word: false,
};
const DEGRADED: Seen = Seen {
    members: 2,
    ..ALONE
};
const JOINED: Seen = Seen {
    target: State::Ours,
    joined: Joined::Member,
    members: 2,
    working: 2,
    ..ALONE
};
const WHOLE: Seen = Seen {
    mirrored: true,
    ..JOINED
};

const PHASES: [Phase; 8] = [
    Phase::Marking,
    Phase::Erasing,
    Phase::Joining,
    Phase::Balancing,
    Phase::Checking,
    Phase::CopyingBoot,
    Phase::Finishing,
    Phase::Done,
];

#[test]
fn turning_on_goes_through_every_step_in_order() {
    let ours = Seen {
        target: State::Ours,
        ..ALONE
    };
    for (phase, seen, step) in [
        (Phase::Marking, ALONE, Step::Mark),
        (Phase::Erasing, ALONE, Step::Erase),
        (Phase::Joining, ours, Step::Join),
        (Phase::Balancing, JOINED, Step::Balance),
        (Phase::Checking, WHOLE, Step::Scrub),
        (Phase::CopyingBoot, WHOLE, Step::CopyBoot),
        (Phase::Finishing, WHOLE, Step::Finish),
    ] {
        assert_eq!(next(Kind::Protect, phase, &seen), step, "{phase:?}");
    }
}

#[test]
fn no_second_drive_joins_when_the_next_start_would_stop() {
    for target in [State::Before, State::Ours, State::Absent] {
        let seen = Seen {
            target,
            no_loader_word: true,
            ..ALONE
        };
        for phase in [Phase::Marking, Phase::Erasing, Phase::Joining] {
            let step = next(Kind::Protect, phase, &seen);
            assert_eq!(step, Step::Fail(Problem::NoLoaderWord), "{phase:?}");
        }
    }
    let repair = Seen {
        no_loader_word: true,
        ..DEGRADED
    };
    assert_eq!(next(Kind::Replace, Phase::Marking, &repair), Step::Mark);
}

#[test]
fn a_cut_after_a_step_and_before_its_record_repeats_or_goes_on() {
    let ours = Seen {
        target: State::Ours,
        ..ALONE
    };
    // The partitions were made, but the record still says that they are to be made.
    assert_eq!(next(Kind::Protect, Phase::Erasing, &ours), Step::Erase);
    // The drive joined, but the record still says that it is to join. It is never erased again.
    for phase in [Phase::Marking, Phase::Erasing, Phase::Joining] {
        assert_eq!(next(Kind::Protect, phase, &JOINED), Step::Balance);
        assert_eq!(next(Kind::Replace, phase, &WHOLE), Step::Balance);
    }
}

#[test]
fn a_member_is_never_erased_or_joined_again() {
    for kind in [Kind::Protect, Kind::Replace] {
        for phase in PHASES {
            for joined in [Joined::Member, Joined::Filling] {
                let seen = Seen { joined, ..JOINED };
                let step = next(kind, phase, &seen);
                assert!(!matches!(step, Step::Mark | Step::Erase | Step::Join));
            }
        }
    }
}

#[test]
fn nothing_is_written_to_a_drive_that_is_absent_or_changed() {
    for (target, problem) in [
        (State::Absent, Problem::TargetAbsent),
        (State::Foreign, Problem::TargetChanged),
    ] {
        for phase in [Phase::Marking, Phase::Erasing, Phase::Joining] {
            let seen = Seen { target, ..ALONE };
            assert_eq!(next(Kind::Protect, phase, &seen), Step::Fail(problem));
            let seen = Seen { target, ..DEGRADED };
            assert_eq!(next(Kind::Replace, phase, &seen), Step::Fail(problem));
        }
    }
    let old_again = next(Kind::Replace, Phase::Joining, &DEGRADED);
    assert_eq!(old_again, Step::Fail(Problem::TargetChanged));
}

#[test]
fn a_balance_that_came_back_with_the_mount_is_waited_for() {
    for phase in [Phase::Joining, Phase::Balancing, Phase::Checking] {
        let running = Seen {
            balance: Balance::Running(3),
            ..JOINED
        };
        assert_eq!(next(Kind::Protect, phase, &running), Step::AwaitBalance);
        let paused = Seen {
            balance: Balance::Paused,
            ..JOINED
        };
        assert_eq!(next(Kind::Protect, phase, &paused), Step::ResumeBalance);
    }
}

#[test]
fn a_single_chunk_sends_the_job_back_to_the_balance_however_far_it_was() {
    for phase in [Phase::Checking, Phase::CopyingBoot, Phase::Finishing] {
        assert_eq!(next(Kind::Replace, phase, &JOINED), Step::Balance);
    }
}

#[test]
fn a_replace_goes_on_starts_again_or_is_given_up() {
    let at = |joined, replace, target| {
        next(
            Kind::Replace,
            Phase::Joining,
            &Seen {
                target,
                joined,
                replace,
                ..DEGRADED
            },
        )
    };
    let running = at(Joined::Filling, Replace::Running(40), State::Ours);
    assert_eq!(running, Step::AwaitReplace);
    let suspended = at(Joined::Filling, Replace::Suspended, State::Ours);
    assert_eq!(suspended, Step::CancelReplace);
    let away = at(Joined::No, Replace::Suspended, State::Absent);
    assert_eq!(away, Step::CancelReplace);
    // An older replace that finished or was cancelled says nothing about this one.
    for earlier in [Replace::Cancelled, Replace::Finished, Replace::Never] {
        assert_eq!(at(Joined::No, earlier, State::Ours), Step::Join);
    }
}

#[test]
fn a_drive_that_goes_away_ends_the_job_and_names_the_side() {
    let lost = Seen {
        target: State::Absent,
        joined: Joined::No,
        working: 1,
        ..JOINED
    };
    for phase in &PHASES[2..] {
        let step = next(Kind::Protect, *phase, &lost);
        assert_eq!(step, Step::Fail(Problem::TargetLost));
    }
    let replaced = next(Kind::Replace, Phase::Balancing, &lost);
    assert_eq!(replaced, Step::Fail(Problem::TargetLost));
    let source = Seen {
        working: 1,
        ..WHOLE
    };
    for phase in PHASES {
        let step = next(Kind::Replace, phase, &source);
        assert_eq!(step, Step::Fail(Problem::SourceLost));
    }
    let needed = Seen {
        mirrored: false,
        ..source
    };
    let step = next(Kind::Protect, Phase::Balancing, &needed);
    assert_eq!(step, Step::Fail(Problem::SourceNeeded));
}

#[test]
fn a_check_needs_both_drives() {
    assert_eq!(next(Kind::Check, Phase::Checking, &WHOLE), Step::Scrub);
    for seen in [ALONE, DEGRADED] {
        let step = next(Kind::Check, Phase::Checking, &seen);
        assert_eq!(step, Step::Fail(Problem::MemberLost));
    }
}
