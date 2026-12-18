//! Convert provider requests and selected answers without granting extra permissions.
use super::{Answer, Choice, Decision, Question, Request, Rule, Value};
use agent_threads::drive::{Answer as ProviderAnswer, Request as ProviderRequest, RequestKind};
use uuid::Uuid;
pub(crate) fn selected(source: &ProviderRequest, answer: &Answer) -> Option<ProviderAnswer> {
    match answer {
        Answer::Approval {
            decision: Decision::AllowOnce,
            ..
        } => Some(ProviderAnswer::Allow),
        Answer::Approval {
            decision: Decision::Decline,
            ..
        } => Some(ProviderAnswer::Deny {
            message: "Declined by the operator".to_owned(),
        }),
        Answer::Approval {
            decision: Decision::AllowSession,
            selector: Some(selector),
        } => {
            let rule = selector_index(selector, 's')?;
            (rule < source.offered.len()).then_some(ProviderAnswer::AllowForSession { rule })
        }
        Answer::Question { answers } => choices_of(source, answers),
        Answer::Approval { .. } => None,
    }
}

fn choices_of(
    source: &ProviderRequest,
    answers: &[crate::remote_code::command::Selection],
) -> Option<ProviderAnswer> {
    let mut answers_for_program = Vec::new();
    for selection in answers {
        let question = source.questions.iter().find(|q| q.key == selection.key)?;
        for value in &selection.values {
            let Value::Choice { id } = value else {
                return None;
            };
            let text = question.choices.get(selector_index(id, 'c')?)?;
            answers_for_program.push((question.key.clone(), text.clone()));
        }
    }
    Some(ProviderAnswer::Choose {
        answers: answers_for_program,
    })
}

fn selector_index(value: &str, prefix: char) -> Option<usize> {
    value.strip_prefix(prefix)?.parse().ok()
}

pub(crate) fn request(id: Uuid, source: &ProviderRequest) -> Option<Request> {
    let id = id.to_string();
    let subject = source.subject.clone();
    let request = if source.kind == RequestKind::Question {
        let questions = source
            .questions
            .iter()
            .map(|question| Question {
                key: question.key.clone(),
                text: question.text.clone(),
                many: question.many,
                free_text: false,
                choices: question
                    .choices
                    .iter()
                    .enumerate()
                    .map(|(at, label)| Choice {
                        id: format!("c{at}"),
                        label: label.clone(),
                    })
                    .collect(),
            })
            .collect();
        Request::Question {
            id,
            subject,
            questions,
        }
    } else {
        let mut decisions = vec![Decision::AllowOnce, Decision::Decline];
        let mut rules = Vec::new();
        if !source.offered.is_empty() && source.offered.len() == source.session_rules.len() {
            decisions.push(Decision::AllowSession);
            rules.extend(
                source
                    .session_rules
                    .iter()
                    .enumerate()
                    .map(|(at, label)| Rule {
                        selector: format!("s{at}"),
                        label: label.clone(),
                    }),
            );
        }
        let details = match source.kind {
            RequestKind::Command => source.subject.clone(),
            RequestKind::FileChange => source.diff.clone()?,
            RequestKind::Tool if !source.input.is_null() => {
                serde_json::to_string(&source.input).ok()?
            }
            RequestKind::Tool | RequestKind::Question => return None,
        };
        Request::Approval {
            id,
            subject,
            details,
            decisions,
            rules,
        }
    };
    (serde_json::to_vec(&request).ok()?.len() <= 16 * 1024).then_some(request)
}
