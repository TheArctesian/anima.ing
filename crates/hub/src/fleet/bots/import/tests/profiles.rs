//! A profile of Hermes Agent and an `OpenClaw` workspace (THR-292).

use super::{SECRET, at, every, file, read, sorted};
use crate::fleet::bots::import::Source;
use crate::fleet::bots::model::{Program, Weekday};

const SOUL: &str = "You are a careful maintainer.";

fn jobs() -> String {
    format!(
        r#"{{"jobs": [
  {{"id": "a1", "name": "Morning Triage", "prompt": "Triage new issues.",
   "schedule": "every monday 9am", "timezone": "Europe/Berlin",
   "deliver": "telegram:{SECRET}", "skills": ["github"],
   "env": {{"GITHUB_TOKEN": "{SECRET}"}}, "headers": {{"Authorization": "{SECRET}"}},
   "mcpServers": {{"x": {{"env": {{"K": "{SECRET}"}}}}}}, "enabled": true}},
  {{"id": "b2", "name": "sweep", "prompt": "Sweep stale branches.", "schedule": "0 */4 * * *"}},
  {{"id": "c3", "name": "monthly", "prompt": "Write the report.", "schedule": "0 9 1 * *"}},
  {{"id": "d4", "name": "backup", "script": "backup.sh {SECRET}", "schedule": "every 2h"}},
  {{"id": "e5", "name": "quiet", "prompt": "x", "no_agent": true}},
  {{"id": "f6", "name": "off", "prompt": "Nothing.", "enabled": false}}
]}}"#
    )
}

#[test]
fn thr_292_a_hermes_profile_gives_one_draft_for_each_agent_job() {
    let files = [
        file("SOUL.md", SOUL),
        file("cron/jobs.json", &jobs()),
        file(".env", &format!("ANTHROPIC_API_KEY={SECRET}")),
        file(
            "auth-profiles.json",
            &format!("{{\"token\": \"{SECRET}\"}}"),
        ),
        file("config.yaml", &format!("api_key: {SECRET}")),
        file("sessions/one.json", SECRET),
    ];
    let preview = read(Source::Hermes, &files);
    let names: Vec<&str> = preview.drafts.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["morning-triage", "sweep", "monthly"]);
    let triage = &preview.drafts[0];
    assert_eq!(triage.program, Program::ClaudeCode);
    assert_eq!(triage.origin, "cron/jobs.json");
    assert_eq!(triage.instructions, format!("{SOUL}\n\nTriage new issues."));
    assert_eq!(
        triage.schedule,
        at("09:00", &[Weekday::Monday], "Europe/Berlin")
    );
    assert_eq!(
        sorted(&triage.left_out),
        ["deliver", "env", "headers", "mcpServers", "skills"]
    );
    assert_eq!(preview.drafts[1].schedule, every(4, "UTC"));
    assert_eq!(preview.drafts[2].schedule, None);
    assert_eq!(preview.drafts[2].left_out, ["schedule 0 9 1 * *"]);
    let reasons: Vec<(&str, &str)> = (preview.skipped.iter())
        .map(|s| (s.origin.as_str(), s.reason.as_str()))
        .collect();
    assert_eq!(
        reasons,
        [
            (".env", "not read: may hold a secret"),
            ("auth-profiles.json", "not read: may hold a secret"),
            ("sessions/one.json", "not read: may hold a secret"),
            ("config.yaml", "not a file of this source"),
            ("cron/jobs.json", "a job runs a script, not an agent"),
            ("cron/jobs.json", "a job runs a script, not an agent"),
            ("cron/jobs.json", "a job is turned off in the source"),
        ]
    );
}

#[test]
fn thr_292_a_profile_with_no_job_gives_one_draft_from_its_soul() {
    let preview = read(Source::Hermes, &[file("SOUL.md", SOUL)]);
    let draft = &preview.drafts[0];
    assert_eq!(draft.name, "hermes");
    assert_eq!(draft.instructions, SOUL);
    assert_eq!(draft.schedule, None);
    let broken = read(
        Source::Hermes,
        &[
            file("SOUL.md", SOUL),
            file("cron/jobs.json", &format!("{{{SECRET}")),
        ],
    );
    assert_eq!(broken.drafts.len(), 0);
    assert_eq!(
        broken.skipped[0].reason,
        "the file is not valid JSON of jobs"
    );
}

#[test]
fn thr_292_an_openclaw_workspace_takes_its_name_from_identity_and_jobs_from_cron() {
    let identity = "# Identity\n\n- **Name:** Claw Keeper\n- **Vibe:** calm\n";
    let jobs = format!(
        r#"{{"version": 1, "jobs": [{{"id": "j1", "enabled": true,
  "schedule": {{"kind": "cron", "expr": "0 7 * * *", "tz": "America/Los_Angeles"}},
  "payload": {{"kind": "agentTurn", "message": "Check the inbox."}},
  "sessionTarget": "isolated", "delivery": {{"to": "{SECRET}"}}}},
 {{"id": "j2", "schedule": {{"kind": "every", "everyMs": 7200000}},
  "payload": {{"kind": "agentTurn", "message": "Ping."}}}}]}}"#
    );
    let files = [
        file("SOUL.md", SOUL),
        file("IDENTITY.md", identity),
        file("cron/jobs.json", &jobs),
    ];
    let preview = read(Source::Openclaw, &files);
    assert!(preview.skipped.is_empty(), "{:?}", preview.skipped);
    let first = &preview.drafts[0];
    assert_eq!(first.name, "j1");
    assert_eq!(first.instructions, format!("{SOUL}\n\nCheck the inbox."));
    let all = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];
    assert_eq!(first.schedule, at("07:00", &all, "America/Los_Angeles"));
    assert_eq!(sorted(&first.left_out), ["delivery", "sessionTarget"]);
    assert_eq!(preview.drafts[1].schedule, every(2, "UTC"));
    let soul_only = read(
        Source::Openclaw,
        &[file("SOUL.md", SOUL), file("IDENTITY.md", identity)],
    );
    assert_eq!(soul_only.drafts[0].name, "claw-keeper");
}
