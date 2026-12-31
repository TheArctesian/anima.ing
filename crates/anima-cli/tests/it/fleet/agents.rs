//! `anima agents usage` against the scripted hub (AIS-020, AIS-021, AIS-024, CMD-020, CMD-030).

mod hub_sessions;
mod hub_threads;
mod managed;
mod session_changes;
mod terms;
mod workstreams;

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};

const TOKEN: &str = "login-token-for-agent-usage-tests";
const MAC: &str = "0190a000-0000-7000-8002-00000000000a";
const LINUX: &str = "0190a000-0000-7000-8002-000000000009";

fn row(device: Option<(&str, &str)>, source: Option<&str>, cost: Option<f64>) -> Value {
    json!({
        "device": device.map(|(id, name)| json!({ "id": id, "name": name })),
        "source": source, "model": null, "repository": null, "day": null,
        "sessions": 3, "prompts": 12.0, "toolCalls": 41.0, "inputTokens": 1520.0,
        "outputTokens": 18_311.0, "cacheReadTokens": 2_210_450.0, "cacheWriteTokens": 90_112.0,
        "estimatedCostUsd": cost, "unpricedTokens": 300.0,
    })
}

pub fn usage() -> Value {
    json!({ "agentUsage": {
        "firstDay": "2026-10-19", "lastDay": "2026-11-17", "rowsLeftOut": 0,
        "pricesAsOf": "2026-11-17",
        "rows": [
            row(Some((MAC, "mac-office-1")), Some("CLAUDE_CODE"), Some(31.554)),
            row(Some((MAC, "mac-office-1")), Some("CODEX"), None),
        ],
        "total": row(None, None, Some(31.554)),
        "devices": [
            { "device": { "id": LINUX, "name": "linux-pc-home" }, "state": "SYSTEM_UNIT" },
            { "device": { "id": MAC, "name": "mac-office-1" }, "state": "READING" }
        ],
        "accounts": [{
            "shortKey": "3f9a12c4", "source": "CODEX", "profile": "work", "plan": "Pro",
            "reportedAt": "2026-11-17T10:00:00Z",
            "devices": [
                { "id": MAC, "name": "mac-office-1" },
                { "id": LINUX, "name": "linux-pc-home" }
            ],
            "limits": [
                { "window": "five_hour", "usedPercent": 35, "resetsAt": "2026-11-17T12:00:00Z",
                  "reached": false },
                { "window": "weekly", "usedPercent": null, "resetsAt": null, "reached": true }
            ]
        }]
    } })
}

#[tokio::test]
async fn ais_020_agents_usage_shows_each_group_the_total_and_what_the_estimate_is() {
    let hub = FakeHub::start().await;
    hub.answer("AgentUsage", data(usage()));
    let run = hub.operator(TOKEN).run("agents usage").await;
    run.succeeds();
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[0].starts_with("DEVICE"), "{}", run.stdout);
    assert!(
        lines[0].contains("SOURCE") && lines[0].contains("EST. COST (USD)"),
        "{}",
        run.stdout
    );
    let claude = lines[1];
    for shown in [
        "mac-office-1",
        "Claude Code",
        "12",
        "41",
        "1.5k",
        "18.3k",
        "2.2M",
        "90.1k",
        "31.55",
    ] {
        assert!(claude.contains(shown), "{shown}: {}", run.stdout);
    }
    assert!(
        lines[2].contains("Codex") && lines[2].contains("no price"),
        "{}",
        run.stdout
    );
    assert!(lines[3].starts_with("total"), "{}", run.stdout);
    assert_eq!(
        lines[4..],
        [
            "Days 2026-10-19 to 2026-11-17 (UTC).",
            "The cost is an estimate from the public list prices of 2026-11-17; it is not the \
             bill of a subscription.",
            "300 tokens of models with no known price are not in the estimate.",
            "linux-pc-home: This daemon runs as a system unit and cannot see the sessions of a \
             user.",
            "Account 3f9a12c4 (Codex, profile work, Pro) on mac-office-1, linux-pc-home: five_hour 35 % used, \
             resets 2026-11-17T12:00:00Z; weekly reached.",
        ]
    );
    let sent = hub.sent("AgentUsage");
    assert_eq!(sent["by"], json!(["DEVICE", "SOURCE"]));
    assert_eq!(
        sent["filter"],
        json!({ "deviceId": null, "source": null, "repository": null, "firstDay": null,
                "lastDay": null })
    );
}

#[tokio::test]
async fn ais_020_agents_usage_sends_the_filter_and_days_and_prints_k1_json() {
    let hub = FakeHub::start().await;
    hub.answer("AgentUsage", data(usage()));
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "agents usage --device {MAC} --source codex --repository github.com/example/anima \
             --days 7 --until 2026-11-17 --by model,day --by model --json"
        ))
        .await;
    run.succeeds();
    assert_eq!(run.json(), usage()["agentUsage"]);
    assert_eq!(run.stderr, "", "no note with --json");
    let sent = hub.sent("AgentUsage");
    assert_eq!(sent["by"], json!(["MODEL", "DAY"]), "each once");
    assert_eq!(
        sent["filter"],
        json!({ "deviceId": MAC, "source": "CODEX", "repository": "github.com/example/anima",
                "firstDay": "2026-11-11", "lastDay": "2026-11-17" })
    );
}

#[tokio::test]
async fn au_20_agents_usage_takes_the_source_grok_and_names_its_rows_grok() {
    let hub = FakeHub::start().await;
    let mut answer = usage();
    answer["agentUsage"]["rows"] = json!([row(Some((MAC, "mac-office-1")), Some("GROK"), None)]);
    hub.answer("AgentUsage", data(answer));
    let run = hub.operator(TOKEN).run("agents usage --source grok").await;
    run.succeeds();
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(
        lines[1].contains("Grok") && lines[1].contains("no price"),
        "{}",
        run.stdout
    );
    assert_eq!(hub.sent("AgentUsage")["filter"]["source"], json!("GROK"));
}

#[tokio::test]
async fn ais_020_agents_usage_refuses_days_with_since_or_a_bad_until() {
    let hub = FakeHub::start().await;
    for flags in [
        "--days 3 --since 2026-11-01",
        "--days 3 --until 17.11.2026",
        "--days 0 --until 2026-11-17",
    ] {
        hub.operator(TOKEN)
            .run(&format!("agents usage {flags}"))
            .await
            .exits(2);
    }
    assert!(hub.operations().is_empty(), "nothing was asked of the hub");
}

fn sessions() -> Value {
    let session = |source: &str, last: &str, recent: bool, cost: Option<f64>| {
        json!({
            "id": last, "device": { "id": MAC, "name": "mac-office-1" }, "source": source,
            "model": "claude-opus-4-5", "repository": "github.com/example/anima",
            "startedAt": "2026-11-17T08:00:00Z", "lastUseAt": last, "recent": recent,
            "prompts": 12.0, "toolCalls": 41.0, "inputTokens": 1520.0, "outputTokens": 18_311.0,
            "cacheReadTokens": 0.0, "cacheWriteTokens": 0.0, "estimatedCostUsd": cost,
            "unpricedTokens": 0.0,
        })
    };
    json!({ "agentSessions": {
        "firstDay": "2026-10-19", "lastDay": "2026-11-17", "sessionsLeftOut": 2,
        "sessions": [
            session("CLAUDE_CODE", "2026-11-17T09:50:00Z", true, Some(0.42)),
            session("CODEX", "2026-11-16T09:00:00Z", false, None),
        ]
    } })
}

#[tokio::test]
async fn ais_025_agents_sessions_lists_each_session_and_never_says_one_runs_now() {
    let hub = FakeHub::start().await;
    hub.answer("AgentSessions", data(sessions()));
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "agents sessions --device {MAC} --source codex --limit 20"
        ))
        .await;
    run.succeeds().prints(&[
        "2 more sessions are not shown",
        "does not say that a session runs now",
    ]);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[0].starts_with("LAST USE"), "{}", run.stdout);
    assert!(
        lines[1].contains("(recent)") && lines[1].contains("0.42"),
        "{}",
        run.stdout
    );
    assert!(
        lines[2].contains("Codex") && lines[2].contains("no price"),
        "{}",
        run.stdout
    );
    assert!(!lines[2].contains("(recent)"), "{}", run.stdout);
    let sent = hub.sent("AgentSessions");
    assert_eq!(sent["first"], json!(20));
    assert_eq!(sent["filter"]["deviceId"], json!(MAC));
    assert_eq!(sent["filter"]["source"], json!("CODEX"));
}

#[tokio::test]
async fn ais_025_agents_sessions_prints_k1_json() {
    let hub = FakeHub::start().await;
    hub.answer("AgentSessions", data(sessions()));
    let run = hub.operator(TOKEN).run("agents sessions --json").await;
    assert_eq!(run.succeeds().json(), sessions()["agentSessions"]);
    assert_eq!(hub.sent("AgentSessions")["first"], json!(50));
}
