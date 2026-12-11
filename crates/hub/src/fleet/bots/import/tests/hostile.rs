//! Hostile files: any text goes in, no panic comes out, a YAML alias is never expanded, deep
//! nesting stops at a fixed depth, and no field name that looks like a value is shown.

use std::fmt::Write as _;

use proptest::prelude::*;

use super::{file, read};
use crate::fleet::bots::import::{Source, names, preview};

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
