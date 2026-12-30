//! How much of a workstream the lead reads, from all of it to the least, and the words that say what
//! was cut. Pure.

use std::borrow::Cow;

/// The most repositories. The caller gives one more when there are more.
pub(super) const REPOSITORIES_MAX: usize = 200;
const MORE_REPOSITORIES: &str = "The projects have more than 200 repositories. Only 200 are here.";

/// How much of the pieces and the decisions the text holds.
#[derive(Clone, Copy)]
pub(super) struct Room {
    /// The most characters of each text of a piece that goes on, or of an open question.
    pub(super) open: usize,
    /// The same for a piece that ended and a question that has its answer.
    pub(super) ended: usize,
    /// The most pieces, the most decisions and the most repositories.
    pub(super) rows: usize,
    /// What the lead must know of the cut.
    says: Option<&'static str>,
}

/// From the whole text to the least. The last one fits each workstream that the hub can hold.
pub(super) const ROOMS: [Room; 4] = [
    Room {
        open: usize::MAX,
        ended: usize::MAX,
        rows: usize::MAX,
        says: None,
    },
    Room {
        open: usize::MAX,
        ended: 200,
        rows: usize::MAX,
        says: Some(
            "The workstream is too large to show in full. Each text of a piece or a decision that ended is cut to 200 characters.",
        ),
    },
    Room {
        open: 1000,
        ended: 200,
        rows: usize::MAX,
        says: Some(
            "The workstream is too large to show in full. Each text of a piece or a decision is cut to 1000 characters, or to 200 when it ended.",
        ),
    },
    Room {
        open: 200,
        ended: 200,
        rows: 40,
        says: Some(
            "The workstream is too large to show in full. At most 40 pieces, 40 decisions and 40 repositories are here, the pieces that did not end first. Each of their texts is cut to 200 characters.",
        ),
    },
];

impl Room {
    /// What the lead must know of the cut, when the caller gave `given` repositories.
    pub(super) fn notice(self, given: usize) -> Option<Cow<'static, str>> {
        let more = (given > REPOSITORIES_MAX).then_some(MORE_REPOSITORIES);
        match (self.says, more) {
            (Some(says), Some(more)) if self.rows > REPOSITORIES_MAX => {
                Some(Cow::Owned(format!("{says} {more}")))
            }
            (says, more) => says.or(more).map(Cow::Borrowed),
        }
    }
}
