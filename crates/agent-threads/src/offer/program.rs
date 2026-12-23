//! Between a request of a program and its form in an offer: rules have the selectors `s0`, `s1` …,
//! choices `c0`, `c1` ….

use std::collections::HashSet;

use super::{Answer, Choice, Decision, Question, Request, Rule, Selection, Value};
use crate::drive::{Answer as ProgramAnswer, Request as ProgramRequest, RequestKind};

/// The largest request in an offer.
const MOST_BYTES: usize = 16 * 1024;
/// The room for the requests of one offer. The hub takes an offer of at most 64 KiB with what is
/// around the requests: the IDs of the upload, the actions and the targets of a stop.
const ROOM: usize = 60 * 1024;
/// The longest key of a question that the hub takes.
const MOST_KEY_BYTES: usize = 256;

/// The requests of an offer from the `open` ones, oldest first, each with its ID.
///
/// The hub refuses a whole offer that is too large, so the first one with no room and each later
/// one wait until an earlier one closes. A request that was offered then stays offered: a smaller
/// later one never takes a place that it must give back. One that no offer can show takes no room.
pub fn requests<'a>(open: impl IntoIterator<Item = (String, &'a ProgramRequest)>) -> Vec<Request> {
    let mut left = ROOM;
    open.into_iter()
        .filter_map(|(id, request)| Request::sized(id, request))
        .map_while(|(offered, bytes)| {
            left = left.checked_sub(bytes)?;
            Some(offered)
        })
        .collect()
}

impl Request {
    /// The form of `request` in an offer, under `id`. `None` for one that an offer cannot show: a
    /// tool with no input, an empty subject or details, no questions or one that the hub refuses,
    /// a NUL in a text, or one over its bound.
    /// The hub refuses a whole offer for one such request, so it must be left out.
    pub(super) fn of_program(id: String, request: &ProgramRequest) -> Option<Self> {
        Self::sized(id, request).map(|(offered, _)| offered)
    }

    /// [`Self::of_program`] with the bytes that it takes in an offer, its comma included.
    fn sized(id: String, request: &ProgramRequest) -> Option<(Self, usize)> {
        if request.subject.is_empty() || has_nul(request) {
            return None;
        }
        let offered = if request.kind == RequestKind::Question {
            question(id, request)?
        } else {
            approval(id, request)?
        };
        let bytes = serde_json::to_vec(&offered).ok()?.len();
        (bytes <= MOST_BYTES).then_some((offered, bytes + 1))
    }
}

impl Answer {
    /// The answer for the program; `None` when an offer of `request` does not permit it.
    #[must_use]
    pub fn for_program(&self, request: &ProgramRequest) -> Option<ProgramAnswer> {
        if !Request::of_program(String::new(), request)?.accepts(self) {
            return None;
        }
        match self {
            Self::Approval {
                decision: Decision::AllowOnce,
                ..
            } => Some(ProgramAnswer::Allow),
            Self::Approval {
                decision: Decision::Decline,
                ..
            } => Some(ProgramAnswer::Deny {
                message: "Declined by the operator".to_owned(),
            }),
            Self::Approval {
                decision: Decision::AllowSession,
                selector,
            } => Some(ProgramAnswer::AllowForSession {
                rule: index(selector.as_deref()?, 's')?,
            }),
            Self::Question { answers } => chosen(request, answers),
        }
    }
}

/// The hub keeps an offer as `jsonb`, which cannot hold U+0000. The input of a tool can have it:
/// its details are JSON, where it is already escaped.
fn has_nul(request: &ProgramRequest) -> bool {
    let of_questions = request
        .questions
        .iter()
        .flat_map(|question| std::iter::once(&question.text).chain(&question.choices));
    std::iter::once(&request.subject)
        .chain(&request.diff)
        .chain(&request.session_rules)
        .chain(of_questions)
        .any(|text| text.contains('\0'))
}

impl Question {
    /// Whether the hub takes this question: a key it can hold, a text and something to choose.
    fn shown(&self) -> bool {
        !self.key.is_empty()
            && self.key.len() <= MOST_KEY_BYTES
            && !self.key.chars().any(char::is_control)
            && !self.text.is_empty()
            && !self.choices.is_empty()
    }
}

fn question(id: String, request: &ProgramRequest) -> Option<Request> {
    let questions: Vec<Question> = request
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
    let keys: HashSet<_> = questions.iter().map(|question| &question.key).collect();
    let shown = !questions.is_empty()
        && keys.len() == questions.len()
        && questions.iter().all(Question::shown);
    shown.then(|| Request::Question {
        id,
        subject: request.subject.clone(),
        questions,
    })
}

fn approval(id: String, request: &ProgramRequest) -> Option<Request> {
    let mut decisions = vec![Decision::AllowOnce, Decision::Decline];
    let mut rules = Vec::new();
    if !request.offered.is_empty() && request.offered.len() == request.session_rules.len() {
        decisions.push(Decision::AllowSession);
        rules.extend(
            request
                .session_rules
                .iter()
                .enumerate()
                .map(|(at, label)| Rule {
                    selector: format!("s{at}"),
                    label: label.clone(),
                }),
        );
    }
    let details = match request.kind {
        RequestKind::Command => request.subject.clone(),
        RequestKind::FileChange => request.diff.clone()?,
        RequestKind::Tool if !request.input.is_null() => {
            serde_json::to_string(&request.input).ok()?
        }
        RequestKind::Tool | RequestKind::Question => return None,
    };
    (!details.is_empty()).then(|| Request::Approval {
        id,
        subject: request.subject.clone(),
        details,
        decisions,
        rules,
    })
}

fn chosen(request: &ProgramRequest, answers: &[Selection]) -> Option<ProgramAnswer> {
    let mut chosen = Vec::new();
    for selection in answers {
        let question = request.questions.iter().find(|q| q.key == selection.key)?;
        for value in &selection.values {
            let Value::Choice { id } = value else {
                return None;
            };
            let label = question.choices.get(index(id, 'c')?)?;
            chosen.push((question.key.clone(), label.clone()));
        }
    }
    Some(ProgramAnswer::Choose { answers: chosen })
}

fn index(name: &str, prefix: char) -> Option<usize> {
    name.strip_prefix(prefix)?.parse().ok()
}
