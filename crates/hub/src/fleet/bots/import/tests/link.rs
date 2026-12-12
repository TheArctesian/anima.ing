//! The link of K1 `BotImportInput.link`: only a file or a folder of a repository on GitHub, parsed
//! strictly, so that the hub never fetches another host.

use proptest::prelude::*;

use crate::fleet::bots::import::Source;
use crate::fleet::bots::import::link::{Kind, Link, parse};

#[test]
fn thr_292_a_blob_or_tree_link_names_the_repository_ref_and_path() {
    assert_eq!(
        parse("https://github.com/acme/repo/blob/main/.github/workflows/claude.yml"),
        Some(Link {
            repository: "acme/repo".to_owned(),
            kind: Kind::File,
            git_ref: "main".to_owned(),
            path: ".github/workflows/claude.yml".to_owned(),
        })
    );
    assert_eq!(
        parse("https://github.com/acme/repo/tree/v1.2/.claude/agents/"),
        Some(Link {
            repository: "acme/repo".to_owned(),
            kind: Kind::Folder,
            git_ref: "v1.2".to_owned(),
            path: ".claude/agents".to_owned(),
        })
    );
    let root = parse("https://github.com/acme/repo/tree/main").expect("the root");
    assert_eq!(root.path, "");
}

#[test]
fn thr_292_any_other_address_is_refused() {
    for text in [
        "http://github.com/acme/repo/blob/main/a.md",
        "https://github.com.evil.invalid/acme/repo/blob/main/a.md",
        "https://github.com@evil.invalid/acme/repo/blob/main/a.md",
        "https://evil.invalid/https://github.com/acme/repo/blob/main/a.md",
        "https://raw.githubusercontent.com/acme/repo/main/a.md",
        "https://github.com/acme/repo",
        "https://github.com/acme/repo/blob/main",
        "https://github.com/acme/repo/raw/main/a.md",
        "https://github.com/acme/repo/blob/main/../secrets.md",
        "https://github.com/acme/repo/blob/main/a.md?token=x",
        "https://github.com/acme/repo/blob/main/a.md#L1",
        "https://github.com/acme/repo/blob/main/a%2e%2e/b.md",
        "https://github.com/acme/repo/blob/main//a.md",
        "https://github.com/ac_me/repo/blob/main/a.md",
        "https://github.com/acme/repo/blob/main/a b.md",
        " https://github.com/acme/repo/blob/main/a.md",
        "HTTPS://GITHUB.COM/acme/repo/blob/main/a.md",
    ] {
        assert_eq!(parse(text), None, "{text}");
    }
    let long = format!(
        "https://github.com/acme/repo/blob/main/{}",
        "a/".repeat(1_100)
    );
    assert_eq!(parse(&long), None);
}

proptest! {
    /// Any text: no panic, and an accepted link is on GitHub with no `..` and no query.
    #[test]
    fn a_parsed_link_never_leaves_github(text in "https://github\\.com/[ -~]{0,80}") {
        if let Some(link) = parse(&text) {
            prop_assert!(!link.path.split('/').any(|segment| segment == ".."));
            prop_assert!(!text.contains(['?', '#', '%', '\\']));
            prop_assert_eq!(link.repository.split('/').count(), 2);
        }
    }
}

/// R-NEW-importfolders (OD-THR161): an API key reads only the folder of an agent or a workflow,
/// and a file of the source directly in it; a login token is not limited here.
#[test]
fn r_importfolders_an_api_key_reads_only_the_folder_of_an_agent_or_a_workflow() {
    let agents = [
        (Source::ClaudeCodeAgent, ".claude/agents", "review.md"),
        (Source::CodexAgent, ".codex/agents", "review.toml"),
        (Source::GithubWorkflow, ".github/workflows", "claude.yml"),
        (Source::GrokAgent, ".grok/agents", "review.md"),
        (Source::CopilotAgent, ".github/agents", "review.agent.md"),
        (Source::OpencodeAgent, ".opencode/agents", "review.md"),
    ];
    for (source, folder, file) in agents {
        let inside = [
            (folder.to_owned(), false),
            (format!("apps/web/{folder}"), false),
            (format!("{folder}/{file}"), true),
        ];
        let outside = [
            (String::new(), false),
            ("docs".to_owned(), false),
            ("docs/runbook.md".to_owned(), true),
            (format!("{folder}/deeper/{file}"), true),
            (format!("x{folder}/{file}"), true),
            (format!("{folder}/notes.txt"), true),
            (folder.to_owned(), true),
        ];
        let read = |(path, file): &(String, bool)| source.key_may_read(path, *file);
        assert!(inside.iter().all(read), "{source:?}");
        assert!(!outside.iter().any(read), "{source:?}");
    }
}

/// R-NEW-importfolders: for a profile or a package, a folder (the hub reads only its fixed files)
/// or one of its fixed files; no Anima bot file, which has no fixed place.
#[test]
fn r_importfolders_an_api_key_reads_only_the_fixed_files_of_a_profile_or_a_package() {
    let (h, c, o) = (Source::Hermes, Source::Openclaw, Source::Orca);
    let cases = [
        (vec![h, c, o], "", false, true),
        (vec![h, c, o], "profiles/work", false, true),
        (vec![h, c, o], "profiles/work/SOUL.md", true, true),
        (vec![h, c, o], "docs/runbook.md", true, false),
        (vec![h, c, o], "SOUL.md.bak", true, false),
        (vec![h, c], "p/cron/jobs.json", true, true),
        (vec![h, c], "p/xcron/jobs.json", true, false),
        (vec![h, c], "p/config.json", true, false),
        (vec![c], "IDENTITY.md", true, true),
        (vec![h], "IDENTITY.md", true, false),
        (vec![o], "dev.orca.bot-sharing/bot.json", true, true),
        (vec![o], "bot.json", true, false),
        (vec![Source::Anima], "", false, false),
        (vec![Source::Anima], "bots/triage.json", true, false),
    ];
    for (sources, path, file, may) in cases {
        for source in sources {
            assert_eq!(source.key_may_read(path, file), may, "{source:?} {path}");
        }
    }
}
