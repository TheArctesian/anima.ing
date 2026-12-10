//! The requests of a program in the offer of a session, and the answer of a person to one (K10
//! Section 6.5, as the daemon maps them): rules have the selectors `s0`, `s1` …, choices `c0`,
//! `c1` …. A request that the offer cannot show is left out.

use agent_threads::drive::{Answer as ProgramAnswer, Request, RequestKind};
use serde::Deserialize;
use serde_json::{Value, json};

/// The largest request in the offer (as the daemon, K10 Section 6.5).
const REQUEST_MOST: usize = 16 * 1024;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Decision {
    AllowOnce,
    AllowSession,
    Decline,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Answered {
    Approval {
        decision: Decision,
        #[serde(default)]
        selector: Option<String>,
    },
    Question {
        answers: Vec<Selection>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Selection {
    key: String,
    values: Vec<Picked>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Picked {
    Choice {
        id: String,
    },
    FreeText {
        #[expect(
            dead_code,
            reason = "a free text is parsed only to be refused: no question of a run offers one"
        )]
        text: String,
    },
}

fn selector_index(value: &str, prefix: char) -> Option<usize> {
    value.strip_prefix(prefix)?.parse().ok()
}

/// The answer for the program of a person's answer to `request`; `None` when it does not fit.
pub(super) fn program_answer(request: &Request, answer: &Answered) -> Option<ProgramAnswer> {
    match answer {
        Answered::Approval {
            decision: Decision::AllowOnce,
            selector: None,
        } if request.kind != RequestKind::Question => Some(ProgramAnswer::Allow),
        Answered::Approval {
            decision: Decision::Decline,
            selector: None,
        } if request.kind != RequestKind::Question => Some(ProgramAnswer::Deny {
            message: "Declined by the operator".to_owned(),
        }),
        Answered::Approval {
            decision: Decision::AllowSession,
            selector: Some(selector),
        } if request.kind != RequestKind::Question => {
            let rule = selector_index(selector, 's')?;
            (rule < request.offered.len()).then_some(ProgramAnswer::AllowForSession { rule })
        }
        Answered::Question { answers } if request.kind == RequestKind::Question => {
            choices(request, answers)
        }
        Answered::Approval { .. } | Answered::Question { .. } => None,
    }
}

fn choices(request: &Request, answers: &[Selection]) -> Option<ProgramAnswer> {
    let mut chosen = Vec::new();
    for selection in answers {
        let question = request.questions.iter().find(|q| q.key == selection.key)?;
        for picked in &selection.values {
            let Picked::Choice { id } = picked else {
                return None;
            };
            let text = question.choices.get(selector_index(id, 'c')?)?;
            chosen.push((question.key.clone(), text.clone()));
        }
    }
    (!chosen.is_empty()).then_some(ProgramAnswer::Choose { answers: chosen })
}

/// The request of the offer for `request` of the program; `None` for one that the offer cannot
/// show: a tool with no input, an empty subject, details or list of questions, or one over its
/// bound (the hub refuses each such offer, K10 Section 6.5).
pub(super) fn offered(id: &str, request: &Request) -> Option<Value> {
    if !opaque(id) || request.subject.is_empty() {
        return None;
    }
    let value = if request.kind == RequestKind::Question {
        question(id, request)?
    } else {
        approval(id, request)?
    };
    (serde_json::to_vec(&value).ok()?.len() <= REQUEST_MOST).then_some(value)
}

fn question(id: &str, request: &Request) -> Option<Value> {
    let questions: Vec<Value> = request
        .questions
        .iter()
        .map(|question| {
            let choices: Vec<Value> = question
                .choices
                .iter()
                .enumerate()
                .map(|(at, label)| json!({"id": format!("c{at}"), "label": label}))
                .collect();
            json!({"key": question.key, "text": question.text, "choices": choices,
                "many": question.many, "freeText": false})
        })
        .collect();
    (!questions.is_empty()).then(|| {
        json!({"kind": "question", "id": id, "subject": request.subject, "questions": questions})
    })
}

fn approval(id: &str, request: &Request) -> Option<Value> {
    let mut decisions = vec!["allow_once", "decline"];
    let mut rules = Vec::new();
    if !request.offered.is_empty() && request.offered.len() == request.session_rules.len() {
        decisions.push("allow_session");
        rules = request
            .session_rules
            .iter()
            .enumerate()
            .map(|(at, label)| json!({"selector": format!("s{at}"), "label": label}))
            .collect();
    }
    let details = match request.kind {
        RequestKind::Command => request.subject.clone(),
        RequestKind::FileChange => request.diff.clone()?,
        RequestKind::Tool if !request.input.is_null() => {
            serde_json::to_string(&request.input).ok()?
        }
        RequestKind::Tool | RequestKind::Question => return None,
    };
    (!details.is_empty()).then(|| {
        json!({"kind": "approval", "id": id, "subject": request.subject, "details": details,
            "decisions": decisions, "rules": rules})
    })
}

fn opaque(value: &str) -> bool {
    !value.is_empty() && value.len() <= 256 && !value.chars().any(char::is_control)
}
