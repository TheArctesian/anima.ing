//! The import of the bots of other apps (THR-292, task TH222): one fixture for each source holds
//! a secret value in an `env`, a `headers`, an `mcpServers` and a reference to a secret of GitHub;
//! no draft and no skip may hold the value, and only the allowed fields come across.

mod agents;
mod anima;
mod hostile;
mod link;
mod orca;
mod profiles;
mod timing;
mod workflows;

use super::{Preview, Refused, Source, SourceFile, check, preview};
use crate::fleet::bots::model::{Schedule, Weekday, When};

/// A made-up secret value that each fixture holds where a secret may be.
pub(super) const SECRET: &str = "zq-secret-4417-value";

pub(super) fn file(path: &str, text: &str) -> SourceFile {
    SourceFile {
        path: path.to_owned(),
        text: text.to_owned(),
    }
}

/// The preview of `files`, checked: no draft and no skip holds [`SECRET`].
pub(super) fn read(source: Source, files: &[SourceFile]) -> Preview {
    let preview = preview(source, files.to_vec());
    let shown = format!("{preview:?}");
    assert!(!shown.contains(SECRET), "the preview holds the secret");
    assert!(
        !shown.contains("zq-secret"),
        "the preview holds a part of the secret"
    );
    preview
}

/// The names in a fixed order: a JSON object keeps no order of its keys.
pub(super) fn sorted(names: &[String]) -> Vec<&str> {
    let mut names: Vec<&str> = names.iter().map(String::as_str).collect();
    names.sort_unstable();
    names
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a reader gives an optional schedule, and the tests compare with it"
)]
pub(super) fn at(time: &str, days: &[Weekday], zone: &str) -> Option<Schedule> {
    Some(Schedule {
        when: When::At {
            time: time.to_owned(),
            days: days.to_vec(),
        },
        time_zone: zone.to_owned(),
    })
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a reader gives an optional schedule, and the tests compare with it"
)]
pub(super) fn every(hours: i32, zone: &str) -> Option<Schedule> {
    Some(Schedule {
        when: When::Every { hours },
        time_zone: zone.to_owned(),
    })
}

#[test]
fn thr_292_a_file_that_may_hold_a_secret_is_never_parsed() {
    let secret = format!("ANTHROPIC_API_KEY={SECRET}\n");
    let files = [
        ".env",
        ".env.local",
        "auth.json",
        "auth-profiles.json",
        "github_token.md",
        "my-credentials.toml",
        "server.pem",
        "deploy.KEY",
        "credentials/agent.md",
        "sessions/today.md",
        "vault/soul.md",
    ]
    .map(|path| file(path, &secret));
    for source in [Source::ClaudeCodeAgent, Source::Hermes, Source::Anima] {
        let preview = read(source, &files);
        assert_eq!(preview.drafts.len(), 0);
        assert_eq!(preview.skipped.len(), files.len());
        for skip in &preview.skipped {
            assert_eq!(skip.reason, "not read: may hold a secret");
        }
    }
}

#[test]
fn thr_292_the_limits_of_k1_are_checked_before_any_file_is_read() {
    let one = |size: usize| file("a.md", &"x".repeat(size));
    assert_eq!(check(&[one(256 * 1024)]), Ok(()));
    assert_eq!(check(&[one(256 * 1024 + 1)]), Err(Refused::FileTooLarge));
    let many: Vec<SourceFile> = (0..201).map(|_| one(1)).collect();
    assert_eq!(check(&many), Err(Refused::TooManyFiles));
    assert_eq!(check(&many[..200]), Ok(()));
    let heavy: Vec<SourceFile> = (0..9).map(|_| one(256 * 1024)).collect();
    assert_eq!(check(&heavy), Err(Refused::TooManyBytes));
    for path in [
        "",
        "/etc/passwd",
        "a/../b.md",
        "./a.md",
        "a//b.md",
        "a\\b.md",
        "a\u{7}.md",
    ] {
        assert_eq!(check(&[file(path, "x")]), Err(Refused::BadPath), "{path:?}");
    }
    assert_eq!(check(&[file(".claude/agents/a.md", "x")]), Ok(()));
}

#[test]
fn thr_292_names_become_valid_bot_names_once_each() {
    let agent =
        |path: &str, name: &str| file(path, &format!("---\nname: {name}\n---\nDo the work.\n"));
    let files = [
        agent("a.md", "Code Reviewer!"),
        agent("b.md", "code reviewer"),
        agent("c.md", "42 Things"),
        agent("d.md", "\"!!!\""),
        agent(
            "e.md",
            "A Very Long Name That Goes On And On Past The Limit",
        ),
        agent("f.md", "Ünïcødé Bøt"),
    ];
    let names: Vec<String> = read(Source::ClaudeCodeAgent, &files)
        .drafts
        .into_iter()
        .map(|draft| draft.name)
        .collect();
    assert_eq!(
        names,
        [
            "code-reviewer",
            "code-reviewer-2",
            "bot-42-things",
            "bot",
            "a-very-long-name-that-goes-on-an",
            "n-c-d-b-t",
        ]
    );
    for name in &names {
        assert_eq!(
            crate::fleet::bots::definition::name_refusal(name),
            None,
            "{name}"
        );
    }
}

#[test]
fn thr_292_instructions_lose_control_characters_and_a_long_text_is_skipped() {
    let text = "---\nname: x\n---\nline one\r\nline\u{7} two\u{1b}[31m\ttab\n";
    let preview = read(Source::ClaudeCodeAgent, &[file("x.md", text)]);
    assert_eq!(
        preview.drafts[0].instructions,
        "line one\nline two[31m\ttab"
    );
    let long = format!("---\nname: y\n---\n{}", "é".repeat(20_001));
    let preview = read(Source::ClaudeCodeAgent, &[file("y.md", &long)]);
    assert_eq!(preview.drafts.len(), 0);
    assert_eq!(
        preview.skipped[0].reason,
        "instructions longer than 20,000 characters"
    );
    let empty = read(
        Source::ClaudeCodeAgent,
        &[file("z.md", "---\nname: z\n---\n \n")],
    );
    assert_eq!(empty.skipped[0].reason, "no instructions");
}
