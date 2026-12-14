//! A bot package of Orca (THR-292).

use super::{SECRET, at, every, file, read, sorted};
use crate::fleet::bots::import::Source;
use crate::fleet::bots::model::{EventKind, Program, Weekday};

fn package() -> String {
    format!(
        r#"{{"schemaVersion": 1, "name": "Repo Gardener", "purpose": "Keeps the repository tidy.",
  "agentHint": "claude",
  "skills": ["triage"],
  "tools": [{{"id": "t1", "name": "linear", "url": "https://mcp.invalid", "headerNames": ["Authorization"],
              "headers": {{"Authorization": "Bearer {SECRET}"}}}}],
  "connectors": [{{"id": "c1", "env": {{"TOKEN": "{SECRET}"}}}}],
  "mcpServers": {{"x": {{"env": {{"K": "{SECRET}"}}}}}},
  "memory": ["the key is {SECRET}"],
  "schedules": [
    {{"id": "s1", "name": "Weekly", "prompt": "Close stale issues.",
      "rrule": "FREQ=WEEKLY;BYDAY=MO,TH;BYHOUR=8;BYMINUTE=15", "timezone": "Asia/Tokyo", "results": "issue"}},
    {{"id": "s2", "name": "Often", "prompt": "Look around.", "rrule": "FREQ=HOURLY;INTERVAL=3"}},
    {{"id": "s3", "name": "Monthly", "prompt": "Report.", "rrule": "FREQ=MONTHLY;BYMONTHDAY=1"}}
  ],
  "eventSuggestions": [
    {{"id": "e1", "name": "On mention", "prompt": "Answer the mention.", "source": "github", "event": "mentioned", "results": "comment"}},
    {{"id": "e2", "name": "On CI", "prompt": "Fix CI.", "source": "github", "event": "ci_failed", "results": "pr"}},
    {{"id": "e3", "name": "On issue", "prompt": "Label it.", "source": "github", "event": "issue_opened", "results": "comment"}},
    {{"id": "e4", "name": "On push", "prompt": "Build.", "source": "github", "event": "pushed"}}
  ]}}"#
    )
}

#[test]
fn thr_292_an_orca_package_gives_a_draft_for_each_schedule_and_one_for_its_events() {
    let files = [
        file("SOUL.md", "You are the gardener."),
        file("dev.orca.bot-sharing/bot.json", &package()),
    ];
    let preview = read(Source::Orca, &files);
    assert!(preview.skipped.is_empty(), "{:?}", preview.skipped);
    let names: Vec<&str> = preview.drafts.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "repo-gardener-weekly",
            "repo-gardener-often",
            "repo-gardener-monthly",
            "repo-gardener-events"
        ]
    );
    let weekly = &preview.drafts[0];
    assert_eq!(weekly.program, Program::ClaudeCode);
    assert_eq!(
        weekly.instructions,
        "You are the gardener.\n\nClose stale issues."
    );
    assert_eq!(
        weekly.schedule,
        at("08:15", &[Weekday::Monday, Weekday::Thursday], "Asia/Tokyo")
    );
    let package_fields = ["connectors", "mcpServers", "memory", "skills", "tools"];
    let mut expected = package_fields.to_vec();
    expected.push("results");
    expected.sort_unstable();
    assert_eq!(sorted(&weekly.left_out), expected);
    assert_eq!(preview.drafts[1].schedule, every(3, "UTC"));
    assert_eq!(preview.drafts[2].schedule, None);
    assert!(
        (preview.drafts[2].left_out).contains(&"schedule FREQ=MONTHLY;BYMONTHDAY=1".to_owned())
    );
    let events = &preview.drafts[3];
    assert_eq!(
        events.events,
        [
            EventKind::Mention,
            EventKind::FailedWorkflowRun,
            EventKind::IssueOpened
        ]
    );
    assert_eq!(
        events.instructions,
        "You are the gardener.\n\nAnswer the mention.\n\nFix CI.\n\nLabel it."
    );
    assert!(events.left_out.contains(&"event pushed".to_owned()));
}

#[test]
fn thr_292_an_orca_package_of_another_version_is_skipped() {
    let text = format!("{{\"schemaVersion\": 2, \"name\": \"{SECRET}\"}}");
    let preview = read(
        Source::Orca,
        &[file("dev.orca.bot-sharing/bot.json", &text)],
    );
    assert_eq!(preview.drafts.len(), 0);
    assert_eq!(
        preview.skipped[0].reason,
        "not a bot package of schema version 1"
    );
}
