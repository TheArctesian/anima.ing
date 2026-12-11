//! THR-292, TH222: `anima code bot import` and `export` against the scripted hub. Every value is
//! made up; `SECRET` stands for a value that must never leave this computer.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{BOT, listed, sent, signed_in};
use crate::kit::fake_hub::{FakeHub, data};

const SECRET: &str = "zq-made-up-secret-9051";

fn preview() -> Value {
    data(json!({ "botImportPreview": {
        "drafts": [{ "origin": "fix.md", "name": "fix", "program": "claude_code",
                     "instructions": "Fix the failing tests.", "schedule": null,
                     "events": [], "leftOut": ["model"] }],
        "skipped": [{ "origin": "notes.md", "reason": "no instructions" }],
    } }))
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("folder");
    fs::write(path, text).expect("file");
}

/// A repository with a Claude Code agent, files that may hold a secret, and a link out.
fn repository() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary folder");
    let agents = root.path().join(".claude/agents");
    write(
        &agents.join("fix.md"),
        "---\nname: fix\n---\nFix the failing tests.\n",
    );
    write(&agents.join("notes.txt"), SECRET);
    write(&agents.join("token-bot.md"), SECRET);
    write(&agents.join("credentials/inner.md"), SECRET);
    write(&root.path().join("outside.md"), SECRET);
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.path().join("outside.md"), agents.join("linked.md"))
        .expect("link");
    root
}

#[tokio::test]
async fn th222_import_sends_only_the_files_of_the_source_and_no_secret() {
    let hub = FakeHub::start().await;
    hub.answer("BotImportPreview", preview());
    let root = repository();
    let folder = root.path().to_string_lossy().into_owned();
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "import",
            "claude-code-agent",
            &folder,
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let input = &sent(&hub, "BotImportPreview")["input"];
    assert_eq!(input["source"], "CLAUDE_CODE_AGENT");
    assert_eq!(
        input["files"],
        json!([{ "path": "fix.md",
        "text": "---\nname: fix\n---\nFix the failing tests.\n" }])
    );
    for seen in hub.seen() {
        assert!(!seen.variables.to_string().contains(SECRET));
    }
    assert!(!run.stdout.contains(SECRET) && !run.stderr.contains(SECRET));
    let shown: Value = serde_json::from_str(&run.stdout).expect("JSON");
    assert_eq!(shown["drafts"][0]["name"], "fix");
    let skipped = shown["skipped"].to_string();
    assert!(
        skipped.contains("token-bot.md") && skipped.contains("may hold a secret"),
        "{skipped}"
    );
    #[cfg(unix)]
    assert!(
        skipped.contains("linked.md") && skipped.contains("does not follow"),
        "{skipped}"
    );
}

#[tokio::test]
async fn th222_import_prints_the_drafts_and_what_stays_behind() {
    let hub = FakeHub::start().await;
    hub.answer("BotImportPreview", preview());
    let root = repository();
    let file = root.path().join(".claude/agents/fix.md");
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "import",
            "claude-code-agent",
            &file.to_string_lossy(),
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    for shown in [
        "fix.md",
        "claude_code",
        "model",
        "notes.md",
        "not imported: no instructions",
    ] {
        assert!(run.stdout.contains(shown), "{shown}: {}", run.stdout);
    }
}

#[tokio::test]
async fn th222_import_reads_a_link_or_a_repository_through_the_hub_only() {
    let hub = FakeHub::start().await;
    hub.answer("BotImportPreview", preview());
    let link = "https://github.com/octo/tools/tree/main/.claude/agents";
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "import",
            "claude-code-agent",
            "--link",
            link,
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let input = &sent(&hub, "BotImportPreview")["input"];
    assert_eq!(input["link"], link);
    assert_eq!(input["files"], json!([]));
    assert!(input["repositoryId"].is_null());
}

#[tokio::test]
async fn th222_import_with_no_place_to_read_is_a_usage_failure() {
    let hub = FakeHub::start().await;
    let run = signed_in()
        .run(&["code", "bot", "import", "orca", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 2, "{run:?}");
    assert!(hub.seen().is_empty());
}

#[tokio::test]
async fn th222_export_prints_the_file_or_writes_a_new_one() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let file = "{\n  \"format\": \"anima.bot/1\",\n  \"name\": \"nightly\"\n}";
    hub.answer("BotExport", data(json!({ "botExport": file })));
    let printed = signed_in()
        .run(&["code", "bot", "export", "nightly", "--hub", &hub.origin])
        .await;
    assert_eq!(printed.code, 0, "{printed:?}");
    assert!(printed.stdout.contains("anima.bot/1"), "{printed:?}");
    assert_eq!(sent(&hub, "BotExport")["id"], BOT);

    let folder = tempfile::tempdir().expect("temporary folder");
    let out = folder.path().join("nightly.json");
    let out_text = out.to_string_lossy().into_owned();
    let written = signed_in()
        .run(&[
            "code",
            "bot",
            "export",
            "nightly",
            "--out",
            &out_text,
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(written.code, 0, "{written:?}");
    assert_eq!(fs::read_to_string(&out).expect("file"), format!("{file}\n"));
    let again = signed_in()
        .run(&[
            "code",
            "bot",
            "export",
            "nightly",
            "--out",
            &out_text,
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_ne!(
        again.code, 0,
        "an existing file is never replaced: {again:?}"
    );
}
