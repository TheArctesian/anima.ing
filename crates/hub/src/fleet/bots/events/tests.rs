//! The pure rules of the events of GitHub (THR-267 to THR-269, THR-280): the mention, the
//! label, the failed run, the gate of "Who may ask", the cursor and the fence.

mod fencing;

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use provider_github::live::activity::{Account, Comment, FailedRun, Labeled, Opened, Thread};
use uuid::Uuid;

use super::{
    found::{Activity, Event, events_for},
    gate::{PENDING_MOST, Verdict, verdict},
    mention::mentions,
    read::{OVERLAP, next_since},
};
use crate::fleet::bots::{
    model::{
        Asker, Bot, Definition, EventKind, Place, Program, Reason, Terms, TriggerKind,
        TriggerOutcome,
    },
    trail,
};

const ASKER: i64 = 501;
const STRANGER: i64 = 999;

fn at(minutes: i64) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2030, 5, 1, 10, 0, 0).unwrap() + TimeDelta::minutes(minutes)
}

fn bot(events: Vec<EventKind>) -> Bot {
    Bot {
        id: Uuid::now_v7().into(),
        definition: Definition {
            name: "fix".to_owned(),
            program: Program::Codex,
            project: Uuid::now_v7().into(),
            repository: Uuid::now_v7().into(),
            place: Place::Hub,
            instructions: "INSTRUCTIONS-MARKER".to_owned(),
            schedule: None,
            events,
            workers: 1,
        },
        askers: vec![Asker {
            account: ASKER,
            login: Some("octo".to_owned()),
        }],
        paused: false,
        skipped_while_paused: 0,
        active_run: None,
        terms: None,
        revision: 1,
        created_at: at(0),
        changed_at: at(0),
    }
}

fn all_kinds() -> Bot {
    bot(vec![
        EventKind::Mention,
        EventKind::Label,
        EventKind::FailedWorkflowRun,
    ])
}

fn account(id: u64, login: &str) -> Account {
    Account {
        id: Some(id),
        login: Some(login.to_owned()),
    }
}

fn comment(id: u64, author: Account, body: &str, minute: i64) -> Comment {
    Comment {
        id,
        on: Thread::Issue(3),
        author,
        body: body.to_owned(),
        created_at: at(minute),
        updated_at: at(minute),
    }
}

fn event(asker: Option<i64>, login: Option<&str>) -> Event {
    Event {
        key: "comment:1".to_owned(),
        kind: TriggerKind::Mention,
        reference: "issue#3".to_owned(),
        asker,
        asker_login: login.map(str::to_owned),
        from_fork: false,
        at: at(1),
    }
}

fn confirmed(mut bot: Bot, place: Place) -> Bot {
    bot.definition.place = place.clone();
    bot.terms = Some(Terms {
        at: at(0),
        revision: 1,
        program: Program::Codex,
        place,
    });
    bot
}

#[test]
fn thr_267_a_mention_counts_as_github_counts_it() {
    for text in [
        "@anima-fix please look",
        "please @anima-fix",
        "(@anima-fix), thanks",
        "@Anima-Fix in capitals",
        "first line\n\n@anima-fix on a later line",
        "` an unclosed backtick then @anima-fix",
        "```\ncode\n```\n@anima-fix after the code",
    ] {
        assert!(mentions(text, "@anima-fix"), "{text:?}");
    }
}

#[test]
fn thr_267_a_near_mention_or_a_mention_in_code_or_a_quote_starts_nothing() {
    for text in [
        "@anima-fixer is a different bot",
        "@anima-fix-two is a different bot",
        "@anima-fi is short",
        "mail me@anima-fix or not",
        "@anima-fix/team is a team",
        "@anima-fix_ is not a login",
        "`@anima-fix` in code",
        "``a ` @anima-fix ``",
        "```\n@anima-fix in a block\n```",
        "~~~~\n@anima-fix\n~~~\nstill in the block\n",
        "> @anima-fix quoted from an earlier request",
        "   > @anima-fix quoted with a margin",
        "\u{FF20}anima-fix with a full-width at sign",
        "@anima-f\u{0456}x with a Cyrillic letter",
        "",
    ] {
        assert!(!mentions(text, "@anima-fix"), "{text:?}");
    }
}

#[test]
fn thr_267_mentions_and_labels_and_failed_runs_become_events_with_hub_references() {
    let bot = all_kinds();
    let activity = Activity {
        comments: vec![comment(11, account(501, "octo"), "@anima-fix go", 2)],
        opened: vec![Opened {
            id: 900,
            on: Thread::Pull(12),
            author: account(502, "mona"),
            body: "Opened for @anima-fix".to_owned(),
            created_at: at(3),
            updated_at: at(3),
        }],
        labeled: vec![
            Labeled {
                id: 70,
                on: Thread::Issue(4),
                actor: account(501, "octo"),
                label: "Anima-Fix".to_owned(),
                created_at: at(4),
            },
            Labeled {
                id: 71,
                on: Thread::Issue(4),
                actor: account(501, "octo"),
                label: "anima-fixer".to_owned(),
                created_at: at(4),
            },
        ],
        failed: vec![FailedRun {
            id: 123_456,
            attempt: 2,
            repository: Some(1),
            head_repository: Some(1),
            started_by: account(503, "pusher"),
            created_at: at(1),
            updated_at: at(5),
        }],
        repository: Some(1),
    };
    let events = events_for(&bot, &activity);
    let seen: Vec<(&str, &str, Option<i64>)> = (events.iter())
        .map(|e| (e.key.as_str(), e.reference.as_str(), e.asker))
        .collect();
    assert_eq!(
        seen,
        [
            ("comment:11", "issue#3", Some(501)),
            ("opened:900", "pull#12", Some(502)),
            ("label:70", "issue#4", Some(501)),
            ("run:123456:2", "run#123456", Some(503)),
        ]
    );
    assert!(events.iter().all(|e| !e.from_fork));
}

#[test]
fn thr_267_a_bot_hears_only_its_kinds_and_only_after_it_was_made() {
    let only_labels = bot(vec![EventKind::Label]);
    let activity = Activity {
        comments: vec![comment(11, account(501, "octo"), "@anima-fix go", 2)],
        ..Activity::default()
    };
    assert_eq!(events_for(&only_labels, &activity), []);
    let older = Activity {
        comments: vec![comment(11, account(501, "octo"), "@anima-fix go", -1)],
        ..Activity::default()
    };
    assert_eq!(events_for(&all_kinds(), &older), []);
}

#[test]
fn od_thr129_a_failed_run_of_a_fork_is_from_a_fork() {
    let run = |head: Option<u64>| FailedRun {
        id: 5,
        attempt: 1,
        repository: Some(1),
        head_repository: head,
        started_by: account(ASKER.unsigned_abs(), "octo"),
        created_at: at(1),
        updated_at: at(2),
    };
    for (head, ours, fork) in [
        (Some(1), Some(1), false),
        (Some(2), Some(1), true),
        (None, Some(1), true),
        (Some(1), None, true),
    ] {
        let activity = Activity {
            failed: vec![run(head)],
            repository: ours,
            ..Activity::default()
        };
        let events = events_for(&all_kinds(), &activity);
        assert_eq!(events[0].from_fork, fork, "{head:?} {ours:?}");
        let decided = verdict(&all_kinds(), &events[0], 0);
        assert_eq!(decided == Verdict::Refused(Reason::Fork), fork);
    }
}

#[test]
fn thr_268_an_account_out_of_range_or_a_login_of_a_strange_shape_is_not_kept() {
    let activity = Activity {
        comments: vec![
            comment(1, account(1 << 60, "octo"), "@anima-fix a", 1),
            comment(2, account(7, "octo\n@admin"), "@anima-fix b", 1),
            comment(3, account(8, "dependabot[bot]"), "@anima-fix c", 1),
        ],
        ..Activity::default()
    };
    let events = events_for(&all_kinds(), &activity);
    assert_eq!(events[0].asker, None);
    assert_eq!(events[1].asker, Some(7));
    assert_eq!(events[1].asker_login, None);
    assert_eq!(events[2].asker_login.as_deref(), Some("dependabot[bot]"));
}

#[test]
fn thr_268_an_account_not_on_the_list_starts_no_run() {
    let bot = confirmed(all_kinds(), Place::Hub);
    assert_eq!(
        verdict(&bot, &event(Some(STRANGER), Some("mallory")), 0),
        Verdict::Refused(Reason::NotOnList)
    );
    assert_eq!(
        verdict(&bot, &event(None, None), 0),
        Verdict::Refused(Reason::NotOnList)
    );
}

#[test]
fn thr_268_a_login_that_copies_an_account_on_the_list_starts_no_run() {
    let bot = confirmed(all_kinds(), Place::Hub);
    let spoof = event(Some(STRANGER), Some("octo"));
    assert_eq!(
        verdict(&bot, &spoof, 0),
        Verdict::Refused(Reason::NotOnList)
    );
    let renamed = event(Some(ASKER), Some("someone-else"));
    assert_eq!(
        verdict(&bot, &renamed, 0),
        Verdict::Waits(Some(Reason::HubSignInMissing))
    );
}

#[test]
fn thr_279_a_paused_bot_skips_an_event_of_an_account_on_the_list() {
    let mut bot = all_kinds();
    bot.paused = true;
    assert_eq!(
        verdict(&bot, &event(Some(ASKER), None), 0),
        Verdict::Skipped
    );
    assert_eq!(
        verdict(&bot, &event(Some(STRANGER), None), 0),
        Verdict::Refused(Reason::NotOnList)
    );
    assert_eq!(
        Verdict::Skipped.trigger(),
        Some((TriggerOutcome::Skipped, Reason::Paused))
    );
}

#[test]
fn thr_265_a_bot_keeps_at_most_20_pending_events() {
    let bot = all_kinds();
    let asked = event(Some(ASKER), None);
    assert_eq!(
        verdict(&bot, &asked, PENDING_MOST - 1),
        Verdict::Waits(Some(Reason::TermsNotConfirmed))
    );
    assert_eq!(
        verdict(&bot, &asked, PENDING_MOST),
        Verdict::Refused(Reason::PendingFull)
    );
}

#[test]
fn thr_265_an_event_that_passes_waits_with_the_reason_that_k1_has() {
    let asked = event(Some(ASKER), None);
    let unconfirmed = all_kinds();
    assert_eq!(
        verdict(&unconfirmed, &asked, 0).trigger(),
        Some((TriggerOutcome::Waiting, Reason::TermsNotConfirmed))
    );
    let hub = confirmed(all_kinds(), Place::Hub);
    assert_eq!(
        verdict(&hub, &asked, 0).trigger(),
        Some((TriggerOutcome::Waiting, Reason::HubSignInMissing))
    );
    let node = Place::Node {
        device: Uuid::now_v7().into(),
        folder: "/srv/repo".to_owned(),
    };
    let on_node = confirmed(all_kinds(), node);
    assert_eq!(verdict(&on_node, &asked, 0), Verdict::Waits(None));
    assert_eq!(verdict(&on_node, &asked, 0).trigger(), None);
}

#[test]
fn thr_280_the_trigger_entry_holds_digits_and_no_login_or_text() {
    let bot = all_kinds();
    let asked = event(Some(ASKER), Some("octo-login-marker"));
    let decided = verdict(&bot, &asked, 0);
    let entry = trail::triggered(&bot, &asked, Uuid::now_v7().into(), decided);
    let all = format!("{} {}", entry.message, entry.change);
    assert!(!all.contains("octo-login-marker"), "{all}");
    assert!(!all.contains("INSTRUCTIONS-MARKER"), "{all}");
    assert_eq!(entry.change["author"], "501");
    assert_eq!(entry.change["reference"], "issue#3");
    assert_eq!(entry.change["outcome"], "waiting");
    assert_eq!(entry.change["reason"], "terms_not_confirmed");
    assert_eq!(entry.change["action"], "bot.trigger");
}

#[test]
fn thr_267_the_cursor_goes_on_from_a_full_page_and_starts_before_now_otherwise() {
    let since = at(0);
    let now = at(30);
    assert_eq!(next_since(since, Some(at(10)), true, now), at(10));
    assert_eq!(
        next_since(since, Some(since), true, now),
        since + TimeDelta::seconds(1)
    );
    assert_eq!(next_since(since, Some(at(10)), false, now), now - OVERLAP);
    assert_eq!(next_since(at(40), None, false, now), at(40));
}

proptest::proptest! {
    #[test]
    fn thr_267_the_mention_reader_takes_any_text(text in "\\PC{0,200}") {
        let _ = mentions(&text, "@anima-fix");
    }

    #[test]
    fn thr_267_a_mention_with_space_around_it_always_counts(
        before in "[a-z ]{0,20}",
        after in "[a-z ]{0,20}",
    ) {
        let text = format!("{before} @anima-fix {after}");
        proptest::prop_assert!(mentions(&text, "@anima-fix"));
    }
}
