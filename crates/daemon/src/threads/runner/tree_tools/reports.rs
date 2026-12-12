//! The report of a child at the end of each of its turns (THR-068, THR-202): the runner reads
//! the form from the last message of the turn, makes the checks of "done" of the brief away from
//! its loop, and posts the report to the parent as a letter of the kind report. A report is
//! known by its child and its completed turn, whose count is kept in the record, so a restart,
//! a retry or a write that failed never gives it to the next turn or to a sibling.

use agent_threads::control::Change;
use agent_threads::drive::DriveEvent;
use agent_threads::tree::{
    Delivery, DoneCheck, Envelope, Found, Letter, LetterKind, Report, verdict,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::SOURCE;
use super::checks::{self, Place};
use crate::threads::runner::Runner;
use crate::threads::runner::log::Kind;

/// The most reports that wait for their checks; the oldest goes first, with a line in the log.
const MOST_DUE: usize = 64;

/// A report that waits for its checks of "done".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DueReport {
    pub child: Uuid,
    pub parent: Uuid,
    /// The number of the completed turn of the child that the report is of.
    pub turn: u64,
    /// The text of the child, in the form or with the end of its last message.
    pub text: String,
    /// The child said that it is done.
    pub claimed: bool,
    /// When the report before it of the child was made, or when the child started.
    pub since: DateTime<Utc>,
}

/// The checks of one report ended: the child, its turn and what was found.
pub(in crate::threads::runner) type Checked = (Uuid, u64, Vec<(DoneCheck, Found)>);

impl Runner {
    /// A turn of `thread` ended at `now`: its count goes one up, and a child makes the report of
    /// that turn for its parent.
    pub(in crate::threads::runner) fn turn_ended_in_tree(
        &mut self,
        thread: Uuid,
        now: DateTime<Utc>,
    ) {
        let turn = {
            let count = self.tree.saved.turns.entry(thread).or_default();
            *count += 1;
            *count
        };
        let Some(stored) = self.threads.get(&thread) else {
            return;
        };
        let Some(parent) = stored.row.parent else {
            return;
        };
        let message = last_message(stored.kept().map(|update| &update.change));
        let report = Report::of(message.unwrap_or_default());
        let (text, claimed) = (report.text(message), report.claims_done());
        let started = stored.row.started;
        let since = self
            .tree
            .saved
            .reported
            .insert(thread, now)
            .unwrap_or(started);
        if self.tree.saved.due.len() >= MOST_DUE {
            self.tree.saved.due.pop_front();
            self.note_from(
                SOURCE,
                (Kind::Refusal, Some(thread)),
                "too many reports waited for their checks; the oldest was dropped",
            );
        }
        self.tree.saved.due.push_back(DueReport {
            child: thread,
            parent,
            turn,
            text,
            claimed,
            since,
        });
        self.save();
    }

    /// Starts the checks of the oldest report of each child whose checks do not run now.
    pub(in crate::threads::runner) fn check_due_reports(&mut self) {
        // A finished task is taken from the set, so that the set does not grow.
        while self.tree.tasks.try_join_next().is_some() {}
        let mut starting: Vec<DueReport> = Vec::new();
        for due in &self.tree.saved.due {
            if !self.tree.checking.contains(&due.child)
                && !starting.iter().any(|other| other.child == due.child)
            {
                starting.push(due.clone());
            }
        }
        for due in starting {
            let checks = self
                .tree
                .saved
                .done
                .get(&due.child)
                .cloned()
                .unwrap_or_default();
            let place = self.place_of(&due);
            let sender = self.tree.checked.clone();
            self.tree.checking.insert(due.child);
            self.tree.tasks.spawn(async move {
                let found = checks::found(checks, place).await;
                let _ = sender.send((due.child, due.turn, found)).await;
            });
        }
    }

    /// What the checks of `due` may read: the folder and the worktree of the child, and
    /// whether the person approved since its report before.
    fn place_of(&self, due: &DueReport) -> Place {
        let row = self.threads.get(&due.child).map(|thread| &thread.row);
        let folder = row.map_or_else(std::path::PathBuf::default, |row| row.folder.clone());
        let git = row.and_then(|row| {
            let repository = self.git.repository_of(due.child, &row.folder)?;
            let engine = self.git.engine().ok()?.clone();
            Some((engine, due.child, repository))
        });
        let approved = self
            .tree
            .saved
            .approved
            .get(&due.child)
            .is_some_and(|at| *at > due.since);
        Place {
            folder,
            git,
            approved,
        }
    }

    /// The checks of the report of `turn` of `child` ended: the report goes to the parent as a
    /// letter of the kind report, with the line of the runner outside its fence.
    pub(in crate::threads::runner) fn report_checked(&mut self, (child, turn, found): Checked) {
        self.tree.checking.remove(&child);
        let Some(at) = self
            .tree
            .saved
            .due
            .iter()
            .position(|due| due.child == child && due.turn == turn)
        else {
            return;
        };
        let Some(due) = self.tree.saved.due.remove(at) else {
            return;
        };
        let line = format!("report of turn {turn}: {}", verdict(due.claimed, &found));
        let envelope = Envelope::seal((child, due.parent), turn, LetterKind::Report, &due.text)
            .with_checked(&line);
        let letter = Letter {
            id: Uuid::now_v7(),
            envelope,
            state: Delivery::Queued,
            posted: Utc::now(),
            why: None,
        };
        if self.tree.mail.post(letter).is_err() {
            self.note_from(
                SOURCE,
                (Kind::Refusal, Some(child)),
                "a report was not kept: too many letters wait",
            );
        } else {
            self.note_from(
                SOURCE,
                (Kind::Prompt, Some(child)),
                "a child reported the end of its turn",
            );
        }
        self.save();
    }

    /// The person approves the work of the child `thread` (THR-202).
    pub(in crate::threads::runner) fn approve_done(
        &mut self,
        thread: Uuid,
    ) -> agent_threads::control::Outcome {
        use agent_threads::control::{Outcome, Refusal};
        if self
            .threads
            .get(&thread)
            .and_then(|stored| stored.row.parent)
            .is_none()
        {
            return Outcome::Refused {
                why: Refusal::UnknownThread,
            };
        }
        self.tree.saved.approved.insert(thread, Utc::now());
        self.note(
            Kind::Answer,
            Some(thread),
            "the person approved the work of a child",
        );
        self.save();
        Outcome::Ok
    }
}

/// The last whole reply of the agent in the turn that just ended, not of a sub agent.
fn last_message<'a>(changes: impl DoubleEndedIterator<Item = &'a Change>) -> Option<&'a str> {
    for change in changes.rev() {
        match change {
            Change::Said {
                event: DriveEvent::Message { text, parent: None },
            } => return Some(text),
            Change::Said {
                event: DriveEvent::TurnStarted { .. },
            } => return None,
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::last_message;
    use agent_threads::control::Change;
    use agent_threads::drive::DriveEvent;

    fn said(event: DriveEvent) -> Change {
        Change::Said { event }
    }

    #[test]
    fn thr_068_the_report_is_read_from_the_last_reply_of_the_turn_that_ended() {
        let message = |text: &str, parent: Option<&str>| {
            said(DriveEvent::Message {
                text: text.to_owned(),
                parent: parent.map(str::to_owned),
            })
        };
        let changes = [
            message("an old turn", None),
            said(DriveEvent::TurnStarted { turn: None }),
            message("first", None),
            message("Now true: x", None),
            message("of a sub agent", Some("call-1")),
        ];
        assert_eq!(last_message(changes.iter()), Some("Now true: x"));
        let quiet = [
            message("an old turn", None),
            said(DriveEvent::TurnStarted { turn: None }),
        ];
        assert_eq!(
            last_message(quiet.iter()),
            None,
            "a turn with no reply of its own"
        );
    }
}
