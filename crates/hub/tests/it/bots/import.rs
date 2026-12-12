//! THR-292, task TH222: `botImportPreview` and `botExport` through K1. A fixture for each source
//! holds a secret in an `env`, a `headers`, an `mcpServers` and a reference to a secret of GitHub:
//! no answer, error, log line, event, event log row or audit entry holds its value.

use std::fmt::Write as _;

use anima_hub::fleet::events::process_log;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Bots, code};
use crate::logs::Capture;
use crate::projects::forge::{forge, tokens::key};

const SECRET: &str = "zq-import-secret-5521";
const PREVIEW: &str = "query($input: BotImportInput!) { botImportPreview(input: $input) { \
    drafts { origin name program instructions schedule { time days everyHours timeZone } events \
    leftOut } skipped { origin reason } } }";
const EXPORT: &str = "query($id: ID!) { botExport(id: $id) }";

fn files(pairs: &[(&str, String)]) -> Value {
    Value::Array(
        (pairs.iter())
            .map(|(path, text)| json!({ "path": path, "text": text }))
            .collect(),
    )
}

/// One set of files for each source, each with the secret where only a name may come across.
fn fixtures() -> Vec<(&'static str, Value)> {
    let leaky = format!(
        "env:\n  KEY: {SECRET}\nheaders:\n  Authorization: Bearer {SECRET}\nmcpServers:\n  x:\n    \
         env:\n      T: {SECRET}\napi_key: ${{{{ secrets.ANTHROPIC_API_KEY }}}}\n"
    );
    let agent = format!("---\nname: Reviewer\n{leaky}---\nReview it.\n");
    let workflow = format!(
        "on: issue_comment\n{leaky}jobs:\n  c:\n    steps:\n      - uses: anthropics/claude-code-action@v1\n        \
         with:\n          anthropic_api_key: ${{{{ secrets.ANTHROPIC_API_KEY }}}}\n          \
         claude_args: --x {SECRET}\n          prompt: Answer.\n"
    );
    let job = format!(
        "[{{\"name\": \"daily\", \"prompt\": \"Go.\", \"schedule\": \"0 9 * * *\", \"env\": {{\"K\": \"{SECRET}\"}}, \
         \"headers\": {{\"A\": \"{SECRET}\"}}, \"mcpServers\": {{\"s\": \"{SECRET}\"}}}}]"
    );
    let orca = format!(
        "{{\"schemaVersion\": 1, \"name\": \"g\", \"purpose\": \"Tidy.\", \"tools\": [{{\"headers\": {{\"A\": \"{SECRET}\"}}}}], \
         \"mcpServers\": {{\"env\": \"{SECRET}\"}}, \"schedules\": [{{\"name\": \"w\", \"prompt\": \"Go.\", \"rrule\": \"FREQ=HOURLY\"}}]}}"
    );
    let anima = json!({ "format": "anima.bot/1", "name": "a", "program": "codex",
        "instructions": "Go.", "env": { "K": SECRET }, "headers": { "A": SECRET },
        "mcpServers": { "s": SECRET }, "events": ["MENTION"] })
    .to_string();
    let codex = format!(
        "name = \"c\"\ndeveloper_instructions = \"Go.\"\n[mcp_servers.s]\nenv = {{ K = \"{SECRET}\" }}\n\
         http_headers = {{ A = \"{SECRET}\" }}\n"
    );
    let secret_file = (".env", format!("ANTHROPIC_API_KEY={SECRET}"));
    vec![
        (
            "CLAUDE_CODE_AGENT",
            files(&[("r.md", agent.clone()), secret_file.clone()]),
        ),
        ("GROK_AGENT", files(&[("r.md", agent.clone())])),
        ("COPILOT_AGENT", files(&[("r.agent.md", agent.clone())])),
        ("OPENCODE_AGENT", files(&[("r.md", agent)])),
        ("CODEX_AGENT", files(&[("c.toml", codex)])),
        ("GITHUB_WORKFLOW", files(&[("claude.yml", workflow)])),
        (
            "HERMES",
            files(&[
                ("SOUL.md", "Be kind.".to_owned()),
                ("cron/jobs.json", job.clone()),
                secret_file.clone(),
                ("auth.json", SECRET.to_owned()),
            ]),
        ),
        (
            "OPENCLAW",
            files(&[("SOUL.md", "Be kind.".to_owned()), ("cron/jobs.json", job)]),
        ),
        ("ORCA", files(&[("dev.orca.bot-sharing/bot.json", orca)])),
        ("ANIMA", files(&[("a.json", anima), secret_file])),
    ]
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th222_no_answer_log_event_or_audit_entry_holds_a_value_that_stays_behind(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let bots = Bots::new(&pool).await;
    let mut signals = bots.hub.bus.subscribe();
    let mut answers = String::new();
    for (source, files) in fixtures() {
        let input = json!({ "input": { "source": source, "files": files } });
        let answer = bots.post(PREVIEW, input).await;
        let drafts = answer["data"]["botImportPreview"]["drafts"].as_array();
        assert!(drafts.is_some_and(|d| !d.is_empty()), "{source}: {answer}");
        writeln!(answers, "{answer}").unwrap();
    }
    let refused = json!({ "input": { "source": "ANIMA", "files": [{ "path": format!("../{SECRET}"), "text": SECRET }] } });
    let refused = bots.post(PREVIEW, refused).await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");
    writeln!(answers, "{refused}").unwrap();
    assert!(!answers.contains(SECRET), "an answer holds the secret");
    assert!(answers.contains("mcpServers") && answers.contains("secrets.ANTHROPIC_API_KEY"));
    assert!(answers.contains("not read: may hold a secret"));
    let mut written = capture.text();
    while let Ok(signal) = signals.try_recv() {
        writeln!(written, "{signal:?}").unwrap();
    }
    assert!(
        !written.contains(SECRET),
        "a log line or an event holds the secret"
    );
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT message FROM events.event_log UNION ALL \
         SELECT action || ' ' || change::text FROM events.audit_log",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(
        stored.iter().all(|row| !row.contains(SECRET)),
        "a stored row holds the secret"
    );
    let bots_made: i64 = sqlx::query_scalar("SELECT count(*) FROM bots.bots")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(bots_made, 0, "a preview makes no bot");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th222_one_source_of_files_and_the_limits_of_k1(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let one = json!([{ "path": "a.json", "text": "{}" }]);
    let link = "https://github.com/acme/repo/tree/main/.claude/agents";
    for input in [
        json!({ "source": "ANIMA" }),
        json!({ "source": "ANIMA", "files": one, "link": link }),
        json!({ "source": "ANIMA", "repositoryId": super::REPOSITORY, "link": link }),
        json!({ "source": "ANIMA", "link": "https://evil.invalid/acme/repo/tree/main/x" }),
        json!({ "source": "ANIMA", "files": [{ "path": "a.json", "text": "x".repeat(256 * 1024 + 1) }] }),
        json!({ "source": "ANIMA", "files": vec![json!({ "path": "a.json", "text": "{}" }); 201] }),
    ] {
        let answer = bots.post(PREVIEW, json!({ "input": input })).await;
        assert_eq!(code(&answer), "VALIDATION", "{answer}");
    }
    let unknown = json!({ "input": { "source": "CLAUDE_CODE_AGENT", "link": "https://github.com/nobody/nothing/tree/main/x" } });
    assert_eq!(code(&bots.post(PREVIEW, unknown).await), "NOT_FOUND");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th222_an_exported_bot_imports_as_the_same_bot(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let made = bots.make("nightly", "Fix the build.").await;
    let exported = bots.post(EXPORT, json!({ "id": made["id"] })).await;
    let text = exported["data"]["botExport"]
        .as_str()
        .unwrap_or_else(|| panic!("{exported}"));
    let file: Value = serde_json::from_str(text).unwrap();
    assert_eq!(
        file,
        json!({ "format": "anima.bot/1", "name": "nightly", "program": "codex",
            "instructions": "Fix the build.",
            "schedule": { "time": "03:30", "days": ["MONDAY", "FRIDAY"], "timeZone": "Europe/Berlin" },
            "events": ["MENTION"] })
    );
    let input = json!({ "input": { "source": "ANIMA", "files": [{ "path": "nightly.json", "text": text }] } });
    let preview = bots.post(PREVIEW, input).await;
    let draft = &preview["data"]["botImportPreview"]["drafts"][0];
    for field in ["name", "program", "instructions", "schedule", "events"] {
        assert_eq!(draft[field], made[field], "{field}");
    }
    assert_eq!(draft["leftOut"], json!([]));
    let unknown = json!({ "id": "0190b000-0000-7000-8000-0000000000ff" });
    assert_eq!(code(&bots.post(EXPORT, unknown).await), "NOT_FOUND");
}

fn github_file(path: &str, text: &str) -> Value {
    json!({ "type": "file", "encoding": "base64", "size": text.len(),
        "name": path.rsplit('/').next().unwrap(), "path": path, "content": STANDARD.encode(text),
        "sha": "a".repeat(40), "download_url": "https://raw.example.invalid/x" })
}

fn entry(path: &str, kind: &str) -> Value {
    json!({ "type": kind, "size": 10, "name": path.rsplit('/').next().unwrap(), "path": path,
        "sha": "b".repeat(40), "download_url": (kind == "file").then_some("https://raw.example.invalid/x") })
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th222_a_repository_and_a_link_are_read_through_the_github_app(pool: PgPool) {
    let forge = forge(&pool).await;
    let agent =
        format!("---\nname: Reviewer\nmcpServers:\n  x:\n    env: {SECRET}\n---\nReview it.\n");
    forge.ok(
        "/contents/.claude/agents",
        &json!([
            entry(".claude/agents/review.md", "file"),
            entry(".claude/agents/github_token.md", "file"),
            entry(".claude/agents/linked.md", "symlink"),
            entry(".claude/agents/README.txt", "file"),
        ]),
    );
    forge.ok(
        "/contents/.claude/agents/review.md",
        &github_file(".claude/agents/review.md", &agent),
    );
    let input =
        json!({ "input": { "source": "CLAUDE_CODE_AGENT", "repositoryId": forge.repository } });
    let answer = forge.kit.post(PREVIEW, input).await;
    let preview = &answer["data"]["botImportPreview"];
    assert_eq!(preview["drafts"][0]["name"], "reviewer", "{answer}");
    assert_eq!(preview["drafts"][0]["leftOut"], json!(["mcpServers"]));
    assert_eq!(
        preview["skipped"],
        json!([
            { "origin": ".claude/agents/github_token.md", "reason": "not read: may hold a secret" },
            { "origin": ".claude/agents/linked.md", "reason": "a link, which the hub does not follow" },
        ])
    );
    assert_eq!(
        forge.heard("/contents/.claude/agents/github_token.md"),
        Vec::<String>::new()
    );
    assert_eq!(
        forge.heard("/contents/.claude/agents/README.txt"),
        Vec::<String>::new()
    );
    let link = "https://github.com/OCTO/widgets/blob/main/.claude/agents/review.md";
    let input = json!({ "input": { "source": "CLAUDE_CODE_AGENT", "link": link } });
    let answer = forge.kit.post(PREVIEW, input).await;
    assert_eq!(
        answer["data"]["botImportPreview"]["drafts"][0]["name"], "reviewer",
        "{answer}"
    );
    let read = forge.heard("/contents/.claude/agents/review.md");
    assert!(
        read.last()
            .is_some_and(|heard| heard.ends_with("?ref=main")),
        "{read:?}"
    );
    assert!(!answer.to_string().contains(SECRET));
    let missing = json!({ "input": { "source": "CODEX_AGENT", "repositoryId": forge.repository } });
    assert_eq!(code(&forge.kit.post(PREVIEW, missing).await), "NOT_FOUND");
}

/// R-NEW-importfolders (OD-THR161, finding 2 of TH224): an API key reads only the folder or the
/// files of the source. A link outside is FORBIDDEN before anything is fetched; a login token
/// reads it as before.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_importfolders_an_api_key_reads_only_the_agent_folder_of_its_source(pool: PgPool) {
    let forge = forge(&pool).await;
    let private = "# Runbook\n\nPRIVATE-TEXT-8812\n";
    forge.ok(
        "/contents/docs/runbook.md",
        &github_file("docs/runbook.md", private),
    );
    let agent = "---\nname: Reviewer\n---\nReview it.\n";
    forge.ok(
        "/contents/.claude/agents/review.md",
        &github_file(".claude/agents/review.md", agent),
    );
    let read_key = key(&forge, "READ").await;
    let outside = "https://github.com/OCTO/widgets/blob/main/docs/runbook.md";
    let input = json!({ "input": { "source": "CLAUDE_CODE_AGENT", "link": outside } });
    let refused = forge
        .kit
        .hub
        .post(Some(&read_key), PREVIEW, input.clone())
        .await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    assert!(!refused.to_string().contains("PRIVATE-TEXT"));
    assert_eq!(
        forge.heard("/contents/docs/runbook.md"),
        Vec::<String>::new()
    );
    for source in ["HERMES", "ORCA", "ANIMA", "GITHUB_WORKFLOW"] {
        let input = json!({ "input": { "source": source, "link": outside } });
        let refused = forge.kit.hub.post(Some(&read_key), PREVIEW, input).await;
        assert_eq!(code(&refused), "FORBIDDEN", "{source}: {refused}");
    }
    let whole = json!({ "input": { "source": "ANIMA", "repositoryId": forge.repository } });
    let refused = forge.kit.hub.post(Some(&read_key), PREVIEW, whole).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    assert_eq!(
        forge.heard("/contents/docs/runbook.md"),
        Vec::<String>::new()
    );

    let inside = "https://github.com/OCTO/widgets/blob/main/.claude/agents/review.md";
    let agent_input = json!({ "input": { "source": "CLAUDE_CODE_AGENT", "link": inside } });
    let answer = forge
        .kit
        .hub
        .post(Some(&read_key), PREVIEW, agent_input)
        .await;
    assert_eq!(
        answer["data"]["botImportPreview"]["drafts"][0]["name"], "reviewer",
        "{answer}"
    );

    let answer = forge.kit.post(PREVIEW, input).await;
    let instructions = &answer["data"]["botImportPreview"]["drafts"][0]["instructions"];
    assert!(
        instructions
            .as_str()
            .is_some_and(|text| text.contains("PRIVATE-TEXT-8812")),
        "a login token reads each path, as codeFile does: {answer}"
    );
}
