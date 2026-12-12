//! The calls of the tree of threads (TH82 to TH84).

use uuid::Uuid;

use crate::control::Action;

pub(super) fn calls() -> [Action; 4] {
    let thread = Uuid::nil();
    [
        Action::Letters { thread },
        Action::ReleaseTree { thread },
        Action::AnswerLimit {
            thread,
            raise: true,
        },
        Action::ApproveDone { thread },
    ]
}
