//! The Anima bot file of `botExport` and its import (THR-292): a round trip keeps the name, the
//! program, the instructions, the schedule and the events, and nothing else.

use serde_json::{Value, json};
use uuid::Uuid;

use super::{SECRET, file, read};
use crate::fleet::bots::definition::{self, Draft, DraftSchedule};
use crate::fleet::bots::import::{Source, export};
use crate::fleet::bots::model::{Definition, EventKind, Program, Weekday};

fn definition(schedule: DraftSchedule, events: Vec<EventKind>) -> Definition {
    definition::check(Draft {
        name: "nightly-fixer".to_owned(),
        program: Program::Codex,
        local_model: None,
        project: Uuid::now_v7().to_string(),
        repository: Uuid::now_v7().to_string(),
        place: Some((Uuid::now_v7().to_string(), "/srv/repo".to_owned())),
        any_device: false,
        instructions: "Fix the build.\n\tThen say so.".to_owned(),
        schedule: Some(schedule),
        events,
        workers: 3,
    })
    .expect("a valid definition")
}

fn weekly() -> DraftSchedule {
    DraftSchedule {
        time: Some("03:30".to_owned()),
        days: Some(vec![Weekday::Friday, Weekday::Monday]),
        every_hours: None,
        time_zone: "Europe/Berlin".to_owned(),
    }
}

#[test]
fn thr_292_the_export_holds_the_five_fields_and_never_the_place_or_the_repository() {
    let bot = definition(weekly(), vec![EventKind::Mention, EventKind::Label]);
    let text = export(&bot);
    let value: Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(
        value,
        json!({
            "format": "anima.bot/1",
            "name": "nightly-fixer",
            "program": "codex",
            "instructions": "Fix the build.\n\tThen say so.",
            "schedule": { "time": "03:30", "days": ["MONDAY", "FRIDAY"], "timeZone": "Europe/Berlin" },
            "events": ["MENTION", "LABEL"],
        })
    );
    assert!(!text.contains("/srv/repo"));
    assert!(!text.contains(&bot.repository.to_string()));
}

#[test]
fn thr_292_an_exported_bot_imports_as_the_same_definition() {
    let every = DraftSchedule {
        time: None,
        days: None,
        every_hours: Some(6),
        time_zone: "America/New_York".to_owned(),
    };
    for bot in [
        definition(weekly(), vec![EventKind::FailedWorkflowRun]),
        definition(every, Vec::new()),
    ] {
        let preview = read(Source::Anima, &[file("nightly.json", &export(&bot))]);
        assert!(preview.skipped.is_empty(), "{:?}", preview.skipped);
        let draft = &preview.drafts[0];
        assert_eq!(draft.name, bot.name);
        assert_eq!(draft.program, bot.program);
        assert_eq!(draft.instructions, bot.instructions);
        assert_eq!(draft.schedule, bot.schedule);
        assert_eq!(draft.events, bot.events);
        assert!(draft.left_out.is_empty(), "{:?}", draft.left_out);
    }
}

#[test]
fn thr_292_an_anima_file_with_other_fields_names_them_and_drops_their_values() {
    let text = json!({
        "format": "anima.bot/1", "name": "x", "program": "claude_code", "instructions": "Go.",
        "askers": [SECRET], "place": { "folder": SECRET }, "env": { "K": SECRET },
        "headers": { "A": SECRET }, "mcpServers": { "s": SECRET },
        "schedule": { "time": "25:00", "days": ["MONDAY"], "timeZone": "Europe/Berlin" },
        "events": ["MENTION", "PUSH"],
    });
    let preview = read(Source::Anima, &[file("x.json", &text.to_string())]);
    let draft = &preview.drafts[0];
    assert_eq!(draft.program, Program::ClaudeCode);
    assert_eq!(draft.events, [EventKind::Mention]);
    assert_eq!(draft.schedule, None);
    for name in [
        "askers",
        "place",
        "env",
        "headers",
        "mcpServers",
        "schedule",
        "events",
    ] {
        assert!(draft.left_out.contains(&name.to_owned()), "{name}");
    }
    let other = read(
        Source::Anima,
        &[file("y.json", "{\"format\": \"other/1\"}")],
    );
    assert_eq!(
        other.skipped[0].reason,
        "not an Anima bot file (anima.bot/1)"
    );
}
