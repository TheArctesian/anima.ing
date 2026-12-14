//! A profile of Hermes Agent and an `OpenClaw` workspace: `SOUL.md` is the base of the
//! instructions, `cron/jobs.json` holds the jobs, and `OpenClaw` names itself in `IDENTITY.md`. Each
//! job gives one draft: its prompt after the soul, its schedule where it fits, in its time zone. A
//! job that runs a script is skipped; `deliver`, `skills` and each other field stay behind. With
//! no job, the soul gives one draft with no schedule. `.env`, the `auth*` JSON files and `config.yaml` are
//! never read (`names::may_hold_a_secret`, and they are not files of this source).

use serde_json::Value;

use super::frontmatter;
use super::{Outcome, not_of_this_source, other_keys};
use crate::fleet::bots::import::model::{Found, Skip, SourceFile};
use crate::fleet::bots::import::{MOST_DRAFTS, names, timing};
use crate::fleet::bots::model::Program;

/// The fields of a job that come across, or that decide whether it does.
const ALLOWED: [&str; 11] = [
    "id", "name", "prompt", "message", "payload", "schedule", "timezone", "tz", "enabled",
    "script", "no_agent",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Hermes,
    Openclaw,
}

/// The files of the profile that matter.
#[derive(Default)]
struct Profile<'a> {
    soul: Option<&'a SourceFile>,
    identity: Option<&'a SourceFile>,
    jobs: Option<&'a SourceFile>,
}

pub(super) fn read(files: &[SourceFile], kind: Kind) -> Vec<Outcome> {
    let mut profile = Profile::default();
    let mut outcomes = Vec::new();
    for file in files {
        match names::file_name(&file.path) {
            "SOUL.md" => profile.soul = Some(file),
            "IDENTITY.md" if kind == Kind::Openclaw => profile.identity = Some(file),
            _ if file.path.ends_with("cron/jobs.json") => profile.jobs = Some(file),
            _ => outcomes.push(not_of_this_source(file)),
        }
    }
    let named = profile.identity.and_then(|file| identity(&file.text));
    let name = named.as_deref().unwrap_or(match kind {
        Kind::Hermes => "hermes",
        Kind::Openclaw => "openclaw",
    });
    let soul = profile.soul.map(|file| file.text.as_str());
    let jobs = match profile.jobs.map(jobs) {
        Some(Ok(jobs)) => jobs,
        Some(Err(skip)) => return [outcomes, vec![Err(skip)]].concat(),
        None => Vec::new(),
    };
    let origin = profile.jobs.map(|file| file.path.as_str());
    if let (Some(origin), false) = (origin, jobs.is_empty()) {
        let taken = jobs.iter().take(MOST_DRAFTS);
        outcomes.extend(taken.map(|job| draft(origin, job, (name, soul))));
        if jobs.len() > MOST_DRAFTS {
            outcomes.push(Err(Skip::new(origin, "more jobs than one import gives")));
        }
    } else if let Some(file) = profile.soul {
        let found = Found::new(&file.path, name, Program::ClaudeCode, file.text.clone());
        outcomes.push(Ok(found));
    }
    outcomes
}

/// The name in `IDENTITY.md`: its frontmatter `name`, else a line `Name: …`.
fn identity(text: &str) -> Option<String> {
    let page = frontmatter::read(text)?;
    if let Some(name) = page.fields.get("name").and_then(|name| name.text()) {
        return Some(name.to_owned());
    }
    page.body.lines().find_map(|line| {
        let line = line.trim_start_matches(['-', '*', ' ', '\t']).trim();
        let (key, value) = line.split_once(':')?;
        let key = key.trim_matches(['*', '_', ' ']);
        let value = value.trim_matches(['*', '_', ' ']);
        (key.eq_ignore_ascii_case("name") && !value.is_empty()).then(|| value.to_owned())
    })
}

/// The jobs of `cron/jobs.json`: an array, or an object with an array `jobs`.
fn jobs(file: &SourceFile) -> Result<Vec<Value>, Skip> {
    let unread = || Skip::new(&file.path, "the file is not valid JSON of jobs");
    let value: Value = serde_json::from_str(&file.text).map_err(|_| unread())?;
    let list = match value {
        Value::Array(list) => list,
        Value::Object(mut object) => match object.remove("jobs") {
            Some(Value::Array(list)) => list,
            _ => return Err(unread()),
        },
        _ => return Err(unread()),
    };
    Ok(list)
}

fn text<'a>(job: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|key| job.pointer(key)?.as_str())
}

fn draft(origin: &str, job: &Value, (profile, soul): (&str, Option<&str>)) -> Outcome {
    let Some(fields) = job.as_object() else {
        return Err(Skip::new(origin, "a job is not an object"));
    };
    let runs_a_script = text(job, &["/script"]).is_some_and(|script| !script.trim().is_empty())
        || job.get("no_agent").and_then(Value::as_bool) == Some(true);
    if runs_a_script {
        return Err(Skip::new(origin, "a job runs a script, not an agent"));
    }
    if job.get("enabled").and_then(Value::as_bool) == Some(false) {
        return Err(Skip::new(origin, "a job is turned off in the source"));
    }
    let prompt = text(
        job,
        &["/prompt", "/payload/message", "/payload/text", "/message"],
    );
    let instructions = match (soul, prompt.unwrap_or_default()) {
        (Some(soul), prompt) => format!("{soul}\n\n{prompt}"),
        (None, prompt) => prompt.to_owned(),
    };
    let name = text(job, &["/name", "/id"]).unwrap_or(profile);
    let mut found = Found::new(origin, name, Program::ClaudeCode, instructions);
    schedule(job, &mut found);
    found.left_out.extend(other_keys(
        fields.keys().map(|key| Some(key.as_str())),
        &ALLOWED,
    ));
    Ok(found)
}

/// The schedule of a job: a text, or an object with `expr` or `cron`, or `OpenClaw`'s
/// `{ "kind": "every", "everyMs": … }` in whole hours; its zone is `timezone` or `tz`, else UTC.
fn schedule(job: &Value, found: &mut Found) {
    let zone = text(
        job,
        &["/timezone", "/tz", "/schedule/tz", "/schedule/timezone"],
    );
    let zone = match zone {
        Some(zone) => timing::zone(zone),
        None => Some("UTC".to_owned()),
    };
    let every = (job.pointer("/schedule/everyMs").and_then(Value::as_u64))
        .filter(|ms| ms % 3_600_000 == 0)
        .map(|ms| format!("every {}h", ms / 3_600_000));
    let expression = text(job, &["/schedule", "/schedule/expr", "/schedule/cron"]);
    let Some(expression) = expression.map(str::to_owned).or(every) else {
        if job.get("schedule").is_some() {
            found.left_out.push("schedule".to_owned());
        }
        return;
    };
    match zone.and_then(|zone| timing::schedule(&expression, &zone)) {
        Some(schedule) => found.schedule = Some(schedule),
        None => found.left_out.push(timing::left_out(&expression)),
    }
}
