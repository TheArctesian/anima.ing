//! The pure rules of a bot: the check of a definition, "Who may ask" and the audit entries
//! (THR-263, THR-266, THR-268, THR-280; Section 6.15.1 of agent-threads.md).

use chrono::{TimeZone, Utc};
use proptest::prelude::*;
use uuid::Uuid;

use super::{
    askers,
    definition::{self, Draft, DraftSchedule, INSTRUCTIONS_MAX},
    model::{Bot, EventKind, Place, Program, State, Terms, Weekday, When},
    trail,
};
use crate::fleet::events::TrailEntry;

/// A marker that must never leave the record: no entry, message or refusal may hold it.
const SECRET_LOOKING: &str = "INSTRUCTIONS-MARKER-7f3a do the thing";

fn draft() -> Draft {
    Draft {
        name: "nightly-fixer".to_owned(),
        program: Program::Codex,
        project: Uuid::now_v7().to_string(),
        repository: Uuid::now_v7().to_string(),
        place: None,
        instructions: SECRET_LOOKING.to_owned(),
        schedule: Some(DraftSchedule {
            time: Some("03:30".to_owned()),
            days: Some(vec![Weekday::Friday, Weekday::Monday, Weekday::Monday]),
            every_hours: None,
            time_zone: "Europe/Berlin".to_owned(),
        }),
        events: vec![EventKind::Label, EventKind::Mention, EventKind::Label],
        workers: 3,
    }
}

fn refused_fields(draft: Draft) -> Vec<&'static str> {
    match definition::check(draft) {
        Ok(_) => Vec::new(),
        Err(refusals) => refusals.iter().map(|refusal| refusal.field).collect(),
    }
}

fn bot() -> Bot {
    let at = Utc.with_ymd_and_hms(2026, 12, 8, 9, 0, 0).unwrap();
    Bot {
        id: Uuid::now_v7().into(),
        definition: definition::check(draft()).expect("a valid draft"),
        askers: Vec::new(),
        paused: false,
        skipped_while_paused: 0,
        active_run: None,
        terms: None,
        revision: 1,
        created_at: at,
        changed_at: at,
    }
}

fn shows(entry: &TrailEntry, text: &str) -> bool {
    entry.message.contains(text) || entry.change.to_string().contains(text)
}

#[test]
fn a_valid_draft_keeps_each_kind_and_day_once_in_order() {
    let definition = definition::check(draft()).expect("valid");
    assert_eq!(
        definition.events,
        vec![EventKind::Mention, EventKind::Label]
    );
    let schedule = definition.schedule.expect("a schedule");
    assert_eq!(
        schedule.when,
        When::At {
            time: "03:30".to_owned(),
            days: vec![Weekday::Monday, Weekday::Friday],
        }
    );
    assert_eq!(definition.place, Place::Hub);
}

#[test]
fn the_name_follows_the_rule_of_thr_263() {
    for good in ["a", "fixer-2", "abcdefghijklmnopqrstuvwxyz012345"] {
        assert_eq!(definition::name_refusal(good), None, "{good}");
    }
    for bad in [
        "",
        "2fix",
        "-fix",
        "Fixer",
        "fix_er",
        "fix er",
        "abcdefghijklmnopqrstuvwxyz0123456",
    ] {
        assert!(definition::name_refusal(bad).is_some(), "{bad}");
    }
}

#[test]
fn instructions_hold_1_to_20000_characters_with_no_control_character() {
    let longest = "é".repeat(INSTRUCTIONS_MAX);
    assert_eq!(definition::instructions_refusal(&longest), None);
    assert_eq!(definition::instructions_refusal("line\r\n\tnext"), None);
    let too_long = "a".repeat(INSTRUCTIONS_MAX + 1);
    for bad in [
        "",
        "  \n\t",
        too_long.as_str(),
        "bell\u{7}",
        "nul\u{0}",
        "esc\u{1b}[31m",
    ] {
        assert!(definition::instructions_refusal(bad).is_some());
    }
}

#[test]
fn a_schedule_takes_a_time_and_days_or_hours_not_both() {
    let with = |schedule: DraftSchedule| Draft {
        schedule: Some(schedule),
        ..draft()
    };
    let zone = || "UTC".to_owned();
    let both = DraftSchedule {
        time: Some("01:00".to_owned()),
        days: Some(vec![Weekday::Monday]),
        every_hours: Some(2),
        time_zone: zone(),
    };
    assert_eq!(refused_fields(with(both)), vec!["schedule"]);
    let neither = DraftSchedule {
        time_zone: zone(),
        ..DraftSchedule::default()
    };
    assert_eq!(refused_fields(with(neither)), vec!["schedule"]);
    for (time, field) in [
        ("24:00", "schedule.time"),
        ("3:30", "schedule.time"),
        ("03:60", "schedule.time"),
    ] {
        let schedule = DraftSchedule {
            time: Some(time.to_owned()),
            days: Some(vec![Weekday::Monday]),
            every_hours: None,
            time_zone: zone(),
        };
        assert_eq!(refused_fields(with(schedule)), vec![field], "{time}");
    }
    let no_days = DraftSchedule {
        time: Some("01:00".to_owned()),
        days: Some(Vec::new()),
        every_hours: None,
        time_zone: zone(),
    };
    assert_eq!(refused_fields(with(no_days)), vec!["schedule.days"]);
    for (hours, accepted) in [(0, false), (1, true), (168, true), (169, false)] {
        let every = DraftSchedule {
            every_hours: Some(hours),
            time_zone: zone(),
            ..DraftSchedule::default()
        };
        assert_eq!(refused_fields(with(every)).is_empty(), accepted, "{hours}");
    }
    let zone_bad = DraftSchedule {
        every_hours: Some(2),
        time_zone: "Mars/Olympus".to_owned(),
        ..DraftSchedule::default()
    };
    assert_eq!(refused_fields(with(zone_bad)), vec!["schedule.timeZone"]);
}

#[test]
fn a_bot_needs_a_schedule_or_an_event_and_no_negative_workers() {
    let idle = Draft {
        schedule: None,
        events: Vec::new(),
        workers: -1,
        ..draft()
    };
    assert_eq!(refused_fields(idle), vec!["events", "workers"]);
    let events_only = Draft {
        schedule: None,
        workers: 0,
        ..draft()
    };
    assert_eq!(refused_fields(events_only), Vec::<&str>::new());
}

#[test]
fn a_node_needs_a_device_id_and_an_absolute_folder() {
    let node = |device: &str, folder: &str| Draft {
        place: Some((device.to_owned(), folder.to_owned())),
        ..draft()
    };
    let device = Uuid::now_v7().to_string();
    assert_eq!(
        refused_fields(node(&device, "/home/a/repo")),
        Vec::<&str>::new()
    );
    assert_eq!(
        refused_fields(node("nope", "/home/a/repo")),
        vec!["place.deviceId"]
    );
    assert_eq!(refused_fields(node(&device, "repo")), vec!["place.folder"]);
    assert_eq!(
        refused_fields(node(&device, "/a\u{0}b")),
        vec!["place.folder"]
    );
}

#[test]
fn ids_that_are_not_uuids_are_refused_by_field() {
    let wrong = Draft {
        project: "1".to_owned(),
        repository: "x".to_owned(),
        ..draft()
    };
    assert_eq!(refused_fields(wrong), vec!["projectId", "repositoryId"]);
}

#[test]
fn askers_are_digits_from_1_to_2_pow_53_at_most_100() {
    let list = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
    assert_eq!(askers::parse(&list(&["42", "7", "42"])), Ok(vec![7, 42]));
    assert_eq!(
        askers::parse(&list(&["9007199254740992"])),
        Ok(vec![1 << 53])
    );
    for bad in [
        "0",
        "-1",
        "+1",
        "1e3",
        "",
        "octocat",
        "9007199254740993",
        "12345678901234567",
    ] {
        assert!(askers::parse(&list(&[bad])).is_err(), "{bad}");
    }
    let many: Vec<String> = (1..=101).map(|id: i32| id.to_string()).collect();
    assert!(askers::parse(&many).is_err());
    assert!(askers::parse(&many[..100]).is_ok());
}

#[test]
fn the_difference_names_added_and_removed_accounts() {
    assert_eq!(
        askers::difference(&[1, 2, 3], &[2, 3, 4]),
        (vec![4], vec![1])
    );
}

#[test]
fn a_bot_waits_for_its_terms_and_a_pause_comes_first() {
    let mut bot = bot();
    assert_eq!(
        bot.state(),
        (
            State::Waiting,
            Some(super::model::Reason::TermsNotConfirmed)
        )
    );
    bot.terms = Some(Terms {
        at: bot.created_at,
        revision: 1,
        program: Program::Codex,
        place: Place::Hub,
    });
    assert_eq!(bot.state(), (State::Active, None));
    bot.paused = true;
    assert_eq!(bot.state(), (State::Paused, None));
    assert_eq!(bot.handle(), "@anima-nightly-fixer");
}

#[test]
fn no_audit_entry_holds_the_instructions() {
    let before = bot();
    let mut after = before.clone();
    after.definition.instructions = format!("{SECRET_LOOKING} and more");
    after.revision = 2;
    let terms = Terms {
        at: before.created_at,
        revision: 1,
        program: Program::Codex,
        place: Place::Hub,
    };
    let entries = [
        trail::made(&before),
        trail::changed(&before, &after),
        trail::paused(&before),
        trail::resumed(&before, 3),
        trail::stopped(&before, Some(Uuid::now_v7()), 2),
        trail::deleted(&before),
        trail::askers_set(&before, (&[5], &[6])),
        trail::confirmed(&before, &terms, false),
    ];
    for entry in &entries {
        assert!(!shows(entry, "INSTRUCTIONS-MARKER"), "{}", entry.change);
        assert!(
            entry.change["action"]
                .as_str()
                .is_some_and(|a| a.starts_with("bot."))
        );
    }
    let changed = &entries[1].change;
    assert_eq!(changed["changed"], serde_json::json!(["instructions"]));
}

proptest! {
    /// The check takes any text and never repeats it in a refusal (THR-280).
    #[test]
    fn the_check_never_repeats_the_input(
        name in ".{0,40}",
        instructions in ".{0,64}",
        folder in ".{0,40}",
        zone in ".{0,24}",
        time in ".{0,8}",
    ) {
        let text = format!("Q{instructions}");
        let input = Draft {
            name: name.clone(),
            instructions: text.clone(),
            place: Some((Uuid::now_v7().to_string(), folder)),
            schedule: Some(DraftSchedule {
                time: Some(time),
                days: Some(vec![Weekday::Sunday]),
                every_hours: None,
                time_zone: zone,
            }),
            ..draft()
        };
        if let Err(refusals) = definition::check(input) {
            for refusal in refusals {
                prop_assert!(!refusal.message.contains(&text));
                prop_assert!(name.len() < 4 || !refusal.message.contains(&name));
            }
        }
    }

    /// Each accepted account is an ID from 1 to 2^53 and the list is sorted with no repeat.
    #[test]
    fn askers_parse_any_text_safely(ids in proptest::collection::vec("[0-9a-z+-]{0,20}", 0..8)) {
        if let Ok(parsed) = askers::parse(&ids) {
            prop_assert!(parsed.windows(2).all(|pair| pair[0] < pair[1]));
            prop_assert!(parsed.iter().all(|id| (1..=1_i64 << 53).contains(id)));
        }
    }
}
