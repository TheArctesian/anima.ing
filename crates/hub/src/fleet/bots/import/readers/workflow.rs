//! A workflow of GitHub Actions that runs `anthropics/claude-code-action` (Claude Code) or
//! `openai/codex-action` (Codex). The prompt of the action comes across, with each reference to a
//! secret taken out; its triggers become the events and the schedule of the bot where they fit.
//! Each other input of the action, each `env` and each `secrets.X` stay behind by name. Nothing of
//! the workflow runs.

use super::yaml::{self, Node};
use super::{Outcome, not_of_this_source, other_keys};
use crate::fleet::bots::import::model::{Found, Skip, SourceFile};
use crate::fleet::bots::import::{names, timing};
use crate::fleet::bots::model::{EventKind, Program};

/// The inputs of the action whose text is the prompt, in this order.
const PROMPTS: [&str; 3] = ["prompt", "direct_prompt", "custom_instructions"];
/// GitHub runs a cron of a workflow in UTC.
const GITHUB_ZONE: &str = "UTC";

pub(super) fn read(files: &[SourceFile]) -> Vec<Outcome> {
    files.iter().map(workflow).collect()
}

fn workflow(file: &SourceFile) -> Outcome {
    let path = &file.path;
    if !(names::has_extension(path, "yml") || names::has_extension(path, "yaml")) {
        return not_of_this_source(file);
    }
    let Some(root) = yaml::read(&file.text) else {
        return Err(Skip::new(path, "the file is not valid YAML"));
    };
    let Some((program, step)) = agent_step(&root) else {
        return Err(Skip::new(
            path,
            "the workflow runs neither claude-code-action nor codex-action",
        ));
    };
    let inputs = step.get("with").unwrap_or(&Node::Null);
    let prompt: Vec<&str> = PROMPTS
        .iter()
        .filter_map(|key| inputs.get(key).and_then(Node::text))
        .collect();
    let (instructions, mut left_out) = without_secrets(&prompt.join("\n\n"));
    if instructions.trim().is_empty() {
        return Err(Skip::new(path, "the workflow gives no prompt"));
    }
    let name = (root.get("name").and_then(Node::text)).unwrap_or_else(|| names::stem(path, ""));
    let mut found = Found::new(path, name, program, instructions);
    triggers(root.get("on").unwrap_or(&Node::Null), &mut found);
    left_out.extend(other_keys(inputs.keys(), &PROMPTS));
    left_out.extend(other_keys(root.keys(), &["name", "on", "jobs"]));
    if mentions_env(&root) {
        left_out.push("env".to_owned());
    }
    left_out.extend(secret_names(&file.text));
    found.left_out.extend(left_out);
    Ok(found)
}

/// The program and the step of the first step that uses one of the two actions.
fn agent_step(root: &Node) -> Option<(Program, &Node)> {
    let Some(Node::Map(jobs)) = root.get("jobs") else {
        return None;
    };
    jobs.iter()
        .filter_map(|(_, job)| job.get("steps"))
        .flat_map(Node::items)
        .find_map(|step| {
            let uses = step.get("uses")?.text()?.to_ascii_lowercase();
            let action = uses.split('@').next().unwrap_or_default();
            if action.starts_with("anthropics/claude-code-") {
                Some((Program::ClaudeCode, step))
            } else if action == "openai/codex-action" {
                Some((Program::Codex, step))
            } else {
                None
            }
        })
}

/// The events and the schedule of `on`, and each trigger that a bot cannot hold in "Stays behind".
fn triggers(on: &Node, found: &mut Found) {
    let named: Vec<(&str, &Node)> = match on {
        Node::Text(name) => vec![(name.as_str(), &Node::Null)],
        Node::List(items) => (items.iter())
            .filter_map(|item| Some((item.text()?, &Node::Null)))
            .collect(),
        Node::Map(entries) => (entries.iter())
            .filter_map(|(key, value)| Some((key.text()?, value)))
            .collect(),
        Node::Null | Node::Alias => Vec::new(),
    };
    for (name, value) in named {
        trigger(name, value, found);
    }
}

fn trigger(name: &str, value: &Node, found: &mut Found) {
    let types: Vec<&str> = (value.get("types").map_or_else(Vec::new, Node::items))
        .into_iter()
        .filter_map(Node::text)
        .collect();
    match name {
        "issue_comment" | "pull_request_review_comment" | "pull_request_review" => {
            found.events.push(EventKind::Mention);
        }
        "workflow_run" => found.events.push(EventKind::FailedWorkflowRun),
        "issues" | "pull_request" | "pull_request_target" => activity(name, &types, found),
        "schedule" => {
            let crons = value
                .items()
                .into_iter()
                .filter_map(|item| item.get("cron")?.text());
            for cron in crons {
                match timing::schedule(cron, GITHUB_ZONE) {
                    Some(schedule) if found.schedule.is_none() => found.schedule = Some(schedule),
                    _ => found.left_out.push(timing::left_out(cron)),
                }
            }
        }
        other => found.left_out.push(format!("on.{}", names::field(other))),
    }
}

/// The types of an issue or a pull request: `labeled` is the label of the bot, and `opened` its
/// opening (THR-294). With no types, or with a different type, the trigger stays behind.
fn activity(name: &str, types: &[&str], found: &mut Found) {
    let opened = if name == "issues" {
        EventKind::IssueOpened
    } else {
        EventKind::PullRequestOpened
    };
    let mut held = false;
    let mut other = types.is_empty();
    for kind in types {
        match *kind {
            "labeled" => found.events.push(EventKind::Label),
            "opened" => found.events.push(opened),
            "unlabeled" => continue,
            _ => {
                other = true;
                continue;
            }
        }
        held = true;
    }
    if other || !held {
        found.left_out.push(format!("on.{name}"));
    }
}

/// Whether the workflow, a job or a step sets `env`.
fn mentions_env(root: &Node) -> bool {
    let jobs = match root.get("jobs") {
        Some(Node::Map(jobs)) => jobs.iter().map(|(_, job)| job).collect(),
        _ => Vec::new(),
    };
    let steps = jobs
        .iter()
        .filter_map(|job| job.get("steps"))
        .flat_map(Node::items);
    root.get("env").is_some()
        || jobs.iter().any(|job| job.get("env").is_some())
        || steps.into_iter().any(|step| step.get("env").is_some())
}

/// `secrets.X` for each secret that the text names, once each, never a value.
fn secret_names(text: &str) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut found = Vec::new();
    for (start, _) in text.match_indices("secrets.") {
        let name: String = text[start + "secrets.".len()..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let shown = format!("secrets.{}", names::field(&name));
        if !name.is_empty() && seen.insert(shown.clone()) {
            found.push(shown);
        }
    }
    found
}

/// `text` with each expression `${{ … }}` that names a secret taken out, and the names of those
/// secrets.
fn without_secrets(text: &str) -> (String, Vec<String>) {
    let mut kept = String::with_capacity(text.len());
    let mut taken = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("${{") {
        let Some(length) = rest[start..].find("}}") else {
            break;
        };
        let expression = &rest[start..start + length + 2];
        kept.push_str(&rest[..start]);
        if expression.contains("secrets") {
            taken.extend(secret_names(expression));
            if !expression.contains("secrets.") {
                taken.push("secrets".to_owned());
            }
        } else {
            kept.push_str(expression);
        }
        rest = &rest[start + length + 2..];
    }
    kept.push_str(rest);
    (kept, taken)
}
