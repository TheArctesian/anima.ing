//! How the program of a thread ended, in one word for the hub (THR-296): the ends that are not an exit
//! code, and the request of a person that comes before each of them.

use agent_threads::control::{Change, ProgramEnd};
use agent_threads::drive::Prompt;

use super::{Driver, Step, Thread};

impl Thread {
    /// The first prompt, when it did not go because nobody is signed in to the program.
    #[must_use]
    pub fn unsent(&self) -> Option<Prompt> {
        match &self.driver {
            Driver::Acp(acp) => acp.unsent().cloned(),
            Driver::Claude(_) | Driver::Codex(_) => None,
        }
    }

    /// The end of a program that the runner ended because nobody is signed in to it: its signal
    /// says nothing to the person.
    pub(super) fn nobody_signed_in(&self) -> Option<String> {
        match &self.driver {
            Driver::Acp(acp) => acp.nobody_signed_in(),
            Driver::Claude(_) | Driver::Codex(_) => None,
        }
    }

    /// A different thread has the first prompt now: it never goes two times.
    pub fn sent_elsewhere(&mut self) -> Step {
        if let Driver::Acp(acp) = &mut self.driver {
            acp.sent_elsewhere();
        }
        self.row.signed_out = false;
        self.row_change()
    }

    /// The thread was not running when the runner started: its holder ended (THR-049).
    pub fn lost(&mut self) -> Vec<Step> {
        self.ended_with(
            "The holder of the program ended; the thread stopped.".to_owned(),
            None,
        )
    }

    /// The program ended, for a reason that the runner knows better than the exit code.
    pub fn ended_because(&mut self, why: String) -> Vec<Step> {
        self.ended_with(why, Some(ProgramEnd::Error))
    }

    /// The end with the words `why`, and with `end` where nobody asked for it.
    fn ended_with(&mut self, why: String, end: Option<ProgramEnd>) -> Vec<Step> {
        let mut steps = self.exited(None, None);
        self.row.ended = Some(why);
        self.row.end = self.row.end.or(end);
        if let Some(Step::Change(Change::State { row, .. })) = steps.last_mut() {
            row.ended.clone_from(&self.row.ended);
            row.end = self.row.end;
        }
        steps
    }

    /// Somebody asked the runner to end the program: its end is then no fault of the program.
    pub const fn end_asked(&mut self) {
        self.row.end = Some(ProgramEnd::Asked);
    }

    /// The runner ends the program because it cannot work; a request of a person still comes first.
    pub const fn end_failed(&mut self) {
        if !matches!(self.row.end, Some(ProgramEnd::Asked)) {
            self.row.end = Some(ProgramEnd::Error);
        }
    }
}

/// How a program with this exit ended. A cause that the runner knew before the exit comes first: the end
/// of a program that the runner ends is often a signal.
pub(super) const fn ended_as(
    known: Option<ProgramEnd>,
    exit: (Option<i32>, Option<i32>),
) -> Option<ProgramEnd> {
    match (known, exit) {
        (Some(known), _) => Some(known),
        (_, (Some(0), _)) => Some(ProgramEnd::Finished),
        (_, (Some(_), _)) => Some(ProgramEnd::Error),
        (_, (None, Some(_))) => Some(ProgramEnd::Killed),
        (_, (None, None)) => None,
    }
}
