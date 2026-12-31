//! A request of a program as a person away from the machine sees it, and that person's answer
//! (K10 Section 6.5 D). The daemon and the runner of the hub both publish and apply them here.
//!
//! [`requests`] gives what may go in an offer; [`Answer::for_program`] is the one way
//! from an answer to the program, and it refuses an answer that the offer did not permit.
//!
//! The daemon keeps digests of the JSON of these types, so the order of their members is part of
//! the contract.

mod program;
#[cfg(test)]
mod tests;

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

pub use program::requests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    AllowOnce,
    AllowSession,
    Decline,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub selector: String,
    pub label: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Question {
    pub key: String,
    pub text: String,
    pub choices: Vec<Choice>,
    pub many: bool,
    pub free_text: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Approval {
        id: String,
        subject: String,
        details: String,
        decisions: Vec<Decision>,
        rules: Vec<Rule>,
    },
    Question {
        id: String,
        subject: String,
        questions: Vec<Question>,
    },
}

/// No `Debug`: a free text is content of the person (LOG-007).
#[derive(Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Value {
    Choice { id: String },
    FreeText { text: String },
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub key: String,
    pub values: Vec<Value>,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Answer {
    Approval {
        decision: Decision,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "present_selector"
        )]
        selector: Option<String>,
    },
    Question {
        answers: Vec<Selection>,
    },
}

impl Request {
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Approval { id, .. } | Self::Question { id, .. } => id,
        }
    }

    /// Whether `answer` is one that this request permits: an offered decision with the selector
    /// it needs and no other, or a fitting selection for each question exactly once.
    #[must_use]
    pub fn accepts(&self, answer: &Answer) -> bool {
        match (self, answer) {
            (
                Self::Approval {
                    decisions, rules, ..
                },
                Answer::Approval { decision, selector },
            ) => {
                decisions.contains(decision)
                    && match (decision, selector) {
                        (Decision::AllowSession, Some(selector)) => {
                            rules
                                .iter()
                                .filter(|rule| rule.selector == *selector)
                                .count()
                                == 1
                        }
                        (Decision::Decline | Decision::AllowOnce, None) => true,
                        _ => false,
                    }
            }
            (Self::Question { questions, .. }, Answer::Question { answers }) => {
                questions.len() == answers.len()
                    && questions
                        .iter()
                        .map(|question| &question.key)
                        .collect::<HashSet<_>>()
                        .len()
                        == questions.len()
                    && questions.iter().all(|question| {
                        let mut selected =
                            answers.iter().filter(|answer| answer.key == question.key);
                        selected
                            .next()
                            .is_some_and(|selection| question.accepts(selection))
                            && selected.next().is_none()
                    })
            }
            _ => false,
        }
    }
}

impl Question {
    fn accepts(&self, selection: &Selection) -> bool {
        !selection.values.is_empty()
            && (self.many || selection.values.len() == 1)
            && selection.values.iter().collect::<HashSet<_>>().len() == selection.values.len()
            && selection.values.iter().all(|value| match value {
                Value::Choice { id } => {
                    self.choices
                        .iter()
                        .filter(|choice| choice.id == *id)
                        .count()
                        == 1
                }
                Value::FreeText { .. } => self.free_text,
            })
    }
}

impl Answer {
    #[must_use]
    pub const fn declines(&self) -> bool {
        matches!(
            self,
            Self::Approval {
                decision: Decision::Decline,
                ..
            }
        )
    }
}

fn present_selector<'de, D: serde::Deserializer<'de>>(
    decoder: D,
) -> Result<Option<String>, D::Error> {
    String::deserialize(decoder).map(Some)
}
