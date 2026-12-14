//! Hostile files: any text goes in, no panic comes out, a YAML alias is never expanded, deep
//! nesting stops at a fixed depth, and no field name that looks like a value is shown.

use std::fmt::Write as _;

use proptest::prelude::*;

use super::{file, read};
use crate::fleet::bots::import::{MOST_DRAFTS, Source, names, preview, readers, timing};

const SOURCES: [Source; 10] = [
    Source::ClaudeCodeAgent,
    Source::CodexAgent,
    Source::GithubWorkflow,
    Source::Hermes,
    Source::Openclaw,
    Source::Orca,
    Source::GrokAgent,
    Source::CopilotAgent,
    Source::OpencodeAgent,
    Source::Anima,
];

#[test]
fn thr_292_a_yaml_alias_bomb_stays_small() {
    let mut bomb = String::from("---\nname: bomb\na: &a [x, x, x, x, x, x, x, x, x, x]\n");
    for level in 1..10 {
        let previous = char::from(b'a' + level - 1);
        let this = char::from(b'a' + level);
        let row = vec![format!("*{previous}"); 10].join(", ");
        writeln!(bomb, "{this}: &{this} [{row}]").expect("a String takes each write");
    }
    bomb.push_str("---\nDo it.\n");
    let preview = read(Source::ClaudeCodeAgent, &[file("bomb.md", &bomb)]);
    assert_eq!(preview.drafts[0].left_out.len(), 10);
    let workflow = bomb
        .replace("---\n", "")
        .replace("Do it.\n", "on: *j\njobs: *j\n");
    let preview = read(Source::GithubWorkflow, &[file("bomb.yml", &workflow)]);
    assert_eq!(preview.drafts.len(), 0);
}

#[test]
fn thr_292_deep_nesting_is_refused_not_followed() {
    let deep = format!(
        "---\nname: {}x{}\n---\nbody",
        "[".repeat(10_000),
        "]".repeat(10_000)
    );
    let preview = read(Source::ClaudeCodeAgent, &[file("deep.md", &deep)]);
    assert_eq!(
        preview.skipped[0].reason,
        "the frontmatter is not valid YAML"
    );
    let json = format!("{}{}", "[".repeat(10_000), "]".repeat(10_000));
    for source in [Source::Hermes, Source::Orca, Source::Anima] {
        let path = match source {
            Source::Hermes => "cron/jobs.json",
            Source::Orca => "dev.orca.bot-sharing/bot.json",
            _ => "bot.json",
        };
        let preview = read(source, &[file(path, &json)]);
        assert!(preview.drafts.is_empty(), "{source:?}");
    }
    let toml = format!("a = {}1{}", "[".repeat(10_000), "]".repeat(10_000));
    let preview = read(Source::CodexAgent, &[file("deep.toml", &toml)]);
    assert_eq!(preview.skipped[0].reason, "the file is not valid TOML");
}

#[test]
fn thr_292_a_field_name_that_looks_like_a_value_is_never_shown() {
    assert_eq!(names::field("mcpServers"), "mcpServers");
    assert_eq!(
        names::field("model_reasoning_effort"),
        "model_reasoning_effort"
    );
    for name in [
        "sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWx",
        "ghp_aBcDeFgHiJkLmNoPqRsTuVwXyZ012345",
        "Bearer xyz",
        "",
        "1password",
        "a".repeat(41).as_str(),
    ] {
        assert_eq!(names::field(name), "a field with an unusual name", "{name}");
    }
}

proptest! {
    /// Any text in any file of any source: no panic, and each draft is valid.
    #[test]
    fn any_text_gives_valid_drafts_or_reasons(
        text in "(---\n)?[ -~\n\t]{0,300}(\n---\n)?[ -~\n]{0,100}",
        index in 0..SOURCES.len(),
        path in "(SOUL\\.md|IDENTITY\\.md|cron/jobs\\.json|a\\.md|a\\.agent\\.md|a\\.toml|a\\.yml|a\\.json|dev\\.orca\\.bot-sharing/bot\\.json)",
    ) {
        let found = preview(SOURCES[index], vec![file(&path, &text)]);
        for draft in found.drafts {
            prop_assert_eq!(crate::fleet::bots::definition::name_refusal(&draft.name), None);
            prop_assert_eq!(crate::fleet::bots::definition::instructions_refusal(&draft.instructions), None);
        }
    }
}

/// TH224, finding 1: a list of many empty jobs copied the soul of the profile into each one
/// before the limit of drafts held. 85,000 jobs fit in 256 KiB; with a soul of 256 KiB that was
/// about 22 GB for one request of a read token.
#[test]
fn th224_a_list_of_many_jobs_gives_at_most_the_drafts_of_one_import() {
    let soul = "s".repeat(64 * 1024);
    let jobs = format!("[{}]", vec!["{}"; 1_000].join(","));
    let profile = [file("SOUL.md", &soul), file("cron/jobs.json", &jobs)];
    let outcomes = readers::read(Source::Hermes, &profile);
    assert_eq!(outcomes.len(), MOST_DRAFTS + 1);
    let small = [file("SOUL.md", "Be brief."), file("cron/jobs.json", &jobs)];
    let found = preview(Source::Hermes, small.to_vec());
    assert_eq!(found.drafts.len(), MOST_DRAFTS);
    assert_eq!(found.skipped[0].reason, "more jobs than one import gives");

    let schedules = vec![r#"{"prompt": "p"}"#; 1_000].join(",");
    let events = vec![r#"{"source": "github", "event": "mentioned"}"#; 1_000].join(",");
    let package = format!(
        r#"{{"schemaVersion": 1, "schedules": [{schedules}], "eventSuggestions": [{events}]}}"#
    );
    let package = [
        file("SOUL.md", &soul),
        file("dev.orca.bot-sharing/bot.json", &package),
    ];
    let outcomes = readers::read(Source::Orca, &package);
    assert_eq!(
        outcomes.len(),
        MOST_DRAFTS + 1,
        "the schedules and one draft of events"
    );
    let joined = outcomes.last().and_then(|last| last.as_ref().ok());
    let joined = joined.map_or(0, |found| found.instructions.len());
    assert!(joined < soul.len() + 3 * MOST_DRAFTS, "{joined}");
}

/// TH224, finding 4: a file of many thousand keys gave as many names, deduplicated in quadratic
/// time on the thread of the request.
#[test]
fn th224_the_fields_that_stay_behind_are_capped() {
    let mut text =
        String::from(r#"{"format": "anima.bot/1", "program": "codex", "instructions": "x""#);
    for n in 0..5_000 {
        write!(text, r#", "k{n}": 0"#).expect("a String takes each write");
    }
    text.push('}');
    let found = read(Source::Anima, &[file("bot.json", &text)]);
    let left_out = &found.drafts[0].left_out;
    assert_eq!(left_out.len(), 101);
    assert_eq!(left_out.last().map(String::as_str), Some("more fields"));

    let mut workflow = String::from(
        "on: push\njobs:\n  a:\n    steps:\n      - uses: anthropics/claude-code-action@v1\n        with:\n          prompt: hi\n# ",
    );
    for n in 0..5_000 {
        write!(workflow, "secrets.a{n} ").expect("a String takes each write");
    }
    let found = read(Source::GithubWorkflow, &[file("a.yml", &workflow)]);
    assert_eq!(found.drafts[0].left_out.len(), 101);
}

/// TH224, finding 5: a key with separators, such as a UUID, and a token where a schedule goes
/// were shown in "Stays behind".
#[test]
fn th224_a_value_where_a_name_or_a_schedule_goes_is_not_shown() {
    for name in ["a23e4567-e89b-12d3-a456-426614174000", "key-1234-5678-9012"] {
        assert_eq!(names::field(name), "a field with an unusual name", "{name}");
    }
    assert_eq!(names::field("gpt-4o-mini"), "gpt-4o-mini");
    for value in ["a1b2c3d4e5f6a7b8c9d0", "0 9 * * deadbeefcafe1234"] {
        assert_eq!(timing::left_out(value), "schedule", "{value}");
    }
    assert_eq!(
        timing::left_out("FREQ=MONTHLY;BYMONTHDAY=1"),
        "schedule FREQ=MONTHLY;BYMONTHDAY=1"
    );
}

/// TH224, finding 6: the time of an Anima bot file went into a cron line as it was, so `* *`
/// with no days gave a run every hour.
#[test]
fn th224_the_time_of_an_anima_file_is_a_clock() {
    let text = r#"{"format": "anima.bot/1", "program": "codex", "instructions": "x",
        "schedule": {"time": "* *:0", "days": [], "timeZone": "UTC"}}"#;
    let found = read(Source::Anima, &[file("bot.json", text)]);
    assert_eq!(found.drafts[0].schedule, None);
    assert!(found.drafts[0].left_out.contains(&"schedule".to_owned()));
}
