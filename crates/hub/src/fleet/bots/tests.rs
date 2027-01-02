//! The pure rules of a bot: the check of a definition, its state and "Who may ask" (THR-263,
//! THR-266, THR-268, THR-280).

use chrono::{TimeZone, Utc};
use uuid::Uuid;

mod any_device;
mod hostile;

use super::{
    definition::{self, Draft, DraftSchedule},
    model::{Bot, EventKind, Place, Program, State, Terms, Weekday, When},
};

fn draft() -> Draft {
    Draft {
        name: "nightly-fixer".to_owned(),
        program: Program::Codex,
        local_model: None,
        account: None,
        project: Uuid::now_v7().to_string(),
        repository: Uuid::now_v7().to_string(),
        place: None,
        any_device: false,
        instructions: "Do the thing.".to_owned(),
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

pub(in crate::fleet::bots) fn bot() -> Bot {
    let at = Utc.with_ymd_and_hms(2026, 12, 8, 9, 0, 0).unwrap();
    Bot {
        id: Uuid::now_v7().into(),
        definition: definition::check(draft()).expect("a valid draft"),
        askers: Vec::new(),
        paused: false,
        hub_pause: None,
        skipped_while_paused: 0,
        active_run: None,
        active_device: None,
        terms: None,
        hub_sign_in: true,
        revision: 1,
        created_at: at,
        changed_at: at,
    }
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
