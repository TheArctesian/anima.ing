//! One thread update as one line for `anima agents watch`; `stream::line` cleans control characters.

use std::fmt::Write as _;

use agent_threads::control::{Change, RunState};
use agent_threads::drive::{DriveEvent, RequestKind, StepState};

const WIDTH: usize = 200;

fn short(text: &str) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() > WIDTH {
        format!("{}…", one.chars().take(WIDTH).collect::<String>())
    } else {
        one
    }
}

const fn state_words(state: RunState) -> &'static str {
    match state {
        RunState::Starting => "starting",
        RunState::Working => "working",
        RunState::NeedsYou => "needs you",
        RunState::Idle => "your turn",
        RunState::Stopped => "stopped",
        RunState::Unknown => "unknown",
    }
}

const fn kind_words(kind: RequestKind) -> &'static str {
    match kind {
        RequestKind::Command => "run a command",
        RequestKind::FileChange => "change a file",
        RequestKind::Tool => "use a tool",
        RequestKind::Question => "answer a question",
    }
}

/// The line of a change, or `None` for a change that says nothing to a person (a piece of a
/// reply that the whole reply repeats).
#[must_use]
pub fn text(change: &Change) -> Option<String> {
    Some(match change {
        Change::Prompt {
            text,
            source,
            images,
            files,
        } => {
            let mut with = String::new();
            if *images > 0 {
                let _ = write!(with, " [{images} image(s)]");
            }
            if !files.is_empty() {
                let _ = write!(with, " [files: {}]", files.join(", "));
            }
            format!("prompt ({source}): {}{with}", short(text))
        }
        Change::Asked { request, detail } => {
            let changes = detail.diff.as_deref().map(short);
            format!(
                "NEEDS YOU: may it {}? {}{} (request {request})",
                kind_words(detail.kind),
                short(&detail.subject),
                changes.map_or_else(String::new, |changes| format!(" [changes: {changes}]")),
            )
        }
        Change::Closed { request, why } => format!("request {request} closed: {why}"),
        Change::State { state, row } => match &row.ended {
            Some(why) if *state == RunState::Stopped => format!("stopped: {why}"),
            _ => format!("state: {}", state_words(*state)),
        },
        Change::Said { event } => said(event)?,
    })
}

const fn step_mark(state: StepState) -> &'static str {
    match state {
        StepState::Pending => " ",
        StepState::InProgress => ">",
        StepState::Completed => "x",
    }
}

fn said(event: &DriveEvent) -> Option<String> {
    Some(match event {
        DriveEvent::Session { id, model, .. } => {
            format!(
                "session {id} ({})",
                model.as_deref().unwrap_or("model not named")
            )
        }
        DriveEvent::Message { text, .. } => format!("reply: {}", short(text)),
        DriveEvent::ToolCall { name, input, .. } => format!("tool {name}: {}", short(input)),
        DriveEvent::ToolOutput { output, failed, .. } => {
            let word = if *failed { "failed" } else { "result" };
            format!("{word}: {}", short(output))
        }
        DriveEvent::TurnEnded {
            outcome, detail, ..
        } => {
            let outcome = serde_json::to_value(outcome).ok()?;
            match detail {
                Some(detail) => format!("turn ended: {} ({})", outcome.as_str()?, short(detail)),
                None => format!("turn ended: {}", outcome.as_str()?),
            }
        }
        DriveEvent::Notice { text } => format!("notice: {}", short(text)),
        DriveEvent::TurnDiff { diff, .. } => format!("diff of the turn: {}", short(diff)),
        DriveEvent::Plan { steps, .. } => format!(
            "plan: {}",
            short(
                &steps
                    .iter()
                    .map(|step| format!("[{}] {}", step_mark(step.state), step.step))
                    .collect::<Vec<_>>()
                    .join("; ")
            )
        ),
        DriveEvent::Usage { usage } => match (usage.context, usage.window) {
            (Some(context), Some(window)) => {
                format!("use: {context} of {window} tokens in context")
            }
            _ => format!("use: {} in, {} out", usage.input, usage.output),
        },
        DriveEvent::Unknown {
            what,
            stops_turn: true,
        } => {
            format!("the runner does not know {what}; the turn was stopped")
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_says_that_it_needs_the_person_with_its_id() {
        let detail: agent_threads::drive::Request = serde_json::from_value(serde_json::json!({
            "id": "r", "kind": "command", "tool": "Bash", "subject": "rm -rf\nbuild",
            "diff": null, "session_rules": [], "questions": []
        }))
        .expect("a request");
        let request = uuid::Uuid::nil();
        let line = text(&Change::Asked { request, detail }).expect("a line");
        assert_eq!(
            line,
            format!("NEEDS YOU: may it run a command? rm -rf build (request {request})")
        );
    }

    #[test]
    fn a_request_with_a_change_of_a_file_shows_the_change() {
        let detail: agent_threads::drive::Request = serde_json::from_value(serde_json::json!({
            "id": "r", "kind": "file_change", "tool": "Edit", "subject": "Edit",
            "diff": "/work/a\n- old\n+ new", "session_rules": [], "questions": []
        }))
        .expect("a request");
        let request = uuid::Uuid::nil();
        let line = text(&Change::Asked { request, detail }).expect("a line");
        assert!(
            line.contains("Edit [changes: /work/a - old + new]"),
            "{line}"
        );
    }

    #[test]
    fn th102_th103_a_plan_and_a_use_are_one_line_each() {
        let plan = Change::Said {
            event: DriveEvent::Plan {
                explanation: None,
                steps: vec![
                    agent_threads::drive::PlanStep {
                        step: "Read".to_owned(),
                        state: StepState::Completed,
                    },
                    agent_threads::drive::PlanStep {
                        step: "Change".to_owned(),
                        state: StepState::InProgress,
                    },
                ],
            },
        };
        assert_eq!(text(&plan).as_deref(), Some("plan: [x] Read; [>] Change"));
        let usage = Change::Said {
            event: DriveEvent::Usage {
                usage: agent_threads::drive::Usage {
                    context: Some(30),
                    window: Some(1000),
                    input: 5,
                    output: 6,
                    cost_usd: None,
                    session_total: false,
                    provider_session: None,
                },
            },
        };
        assert_eq!(
            text(&usage).as_deref(),
            Some("use: 30 of 1000 tokens in context")
        );
    }
}
