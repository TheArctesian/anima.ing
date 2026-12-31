//! Which facts wake the lead (WKS-044, WKS-045, WKS-047).

use std::collections::HashMap;

use uuid::Uuid;

use super::{piece_id, question, workstream};
use crate::{
    fleet::agent_threads::Activity,
    work::workstreams::{
        Level,
        lead::news::{MESSAGES_MAX, News},
        model::{Course, Linked, Seen, Standing, Workstream},
        store::PieceStart,
    },
};

type Change = fn(&mut Workstream);

const THREAD: Uuid = Uuid::from_u128(700);

fn news(of: &Workstream, does: Option<Activity>) -> News {
    let activity: HashMap<_, _> = does.map(|does| (THREAD, does)).into_iter().collect();
    News::of(of, &activity, (&[], &[]))
}

fn active() -> Workstream {
    workstream(Level::Work, Course::Active)
}

#[test]
fn wks_044_each_change_of_the_person_and_of_github_is_new() {
    let before = active();
    let known = news(&before, None).words();
    let changes: [(&str, Change); 6] = [
        ("brief", |of| {
            of.definition.brief.purpose = "Other".to_owned();
        }),
        ("accepted", |of| of.pieces[1].standing = Standing::Accepted),
        ("dropped", |of| of.pieces[0].standing = Standing::Dropped),
        ("done", |of| of.pieces[0].standing = Standing::Done),
        ("answer", |of| of.decisions.push(question(9, Some("A")))),
        ("pull", |of| {
            of.pieces[0].pull_request = Some(Linked {
                number: 7,
                revision: 1,
                seen: Some(Seen::Failed),
                seen_at: None,
                finishes: false,
            });
        }),
    ];
    assert!(!news(&before, None).is_new_to(&known));
    for (name, change) in changes {
        let mut after = before.clone();
        change(&mut after);
        assert!(news(&after, None).wakes(&known), "{name}");
    }
}

#[test]
fn wks_045_what_the_lead_does_itself_is_no_news() {
    let mut of = active();
    let known = news(&of, None).words();
    of.pieces.push(super::piece(8, Standing::Proposed));
    of.pieces.swap(0, 1);
    of.pieces[2].drop_proposed = Some("Not needed.".to_owned());
    of.decisions.push(question(9, None));
    assert!(!news(&of, None).is_new_to(&known));
}

#[test]
fn wks_047_a_piece_that_works_is_new_for_the_schedule_and_wakes_nobody() {
    let mut of = active();
    of.pieces[0].threads.push(THREAD);
    let known = news(&of, None).still(&news(&active(), None).words());
    let works = news(&of, Some(Activity::Works));
    assert!(works.is_new_to(&known) && !works.wakes(&known));
}

#[test]
fn wks_044_a_fact_that_came_back_is_new_again() {
    let mut of = active();
    of.pieces[0].threads.push(THREAD);
    let stopped = news(&of, Some(Activity::Rests));
    let known = stopped.words();
    assert!(!stopped.wakes(&known));
    let works = news(&of, Some(Activity::Works));
    let still = works.still(&known);
    assert!(news(&of, Some(Activity::Rests)).wakes(&still));
    assert!(news(&of, Some(Activity::Asks)).wakes(&still));
}

#[test]
fn wks_044_a_failed_start_and_the_messages_of_one_prompt_are_new() {
    let of = active();
    let known = news(&of, None).words();
    let start = |failed| PieceStart {
        launch: Uuid::from_u128(5),
        piece: piece_id(1),
        started_at: chrono::DateTime::UNIX_EPOCH,
        failed,
    };
    let none = HashMap::new();
    let with = |starts: &[PieceStart], messages: &[Uuid]| News::of(&of, &none, (messages, starts));
    assert!(!with(&[start(false)], &[]).is_new_to(&known));
    assert!(with(&[start(true)], &[]).wakes(&known));
    let messages: Vec<Uuid> = (1..20).map(Uuid::from_u128).collect();
    let told = with(&[], &messages);
    assert_eq!(told.sentences(&known, 100).len(), MESSAGES_MAX);
}

#[test]
fn wks_044_the_checks_of_a_pull_request_that_run_again_wake_nobody() {
    let seen = |seen| {
        let mut of = active();
        of.pieces[0].pull_request = Some(Linked {
            number: 7,
            revision: 1,
            seen,
            seen_at: None,
            finishes: false,
        });
        news(&of, None)
    };
    let linked = seen(None);
    assert!(
        linked.wakes(&news(&active(), None).words()),
        "the pull request is new"
    );
    let ready = seen(Some(Seen::Open { ready: true }));
    assert!(ready.wakes(&linked.words()));
    let runs = seen(Some(Seen::Open { ready: false }));
    assert!(!runs.is_new_to(&ready.words()));
}
