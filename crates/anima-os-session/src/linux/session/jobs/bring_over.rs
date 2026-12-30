//! The bring-over work as rows of the one job list. A row has no name of a file or a server.
use crate::linux::{
    Result, owner,
    session::home::{
        readings::percent,
        shape::{Job, JobState},
    },
};
use anima_os_jobs::Row;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

const OWNER: &str = "bring-over";
const KIND: &str = "bring_over";

pub enum BroughtOver {
    /// This system has no bring-over program.
    Absent,
    /// The program gave no answer that can be trusted.
    Unread,
    Read {
        jobs: Vec<Job>,
        /// Every job of the answer, also one that has ended.
        told: Vec<Uuid>,
        /// False when a job was not one that this version knows.
        whole: bool,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: Uuid,
    state: State,
    check: Option<Amount>,
    done: Option<Amount>,
    created_at: Option<u64>,
    /// A person cancelled it, and it did not end yet. An older program does not say so.
    cancelling: Option<bool>,
    #[serde(default)]
    error: Value,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Checking,
    Ready,
    Copying,
    Paused,
    Done,
    Failed,
    Cancelled,
    Interrupted,
}

#[derive(Deserialize)]
struct Amount {
    bytes: Option<u64>,
}

impl BroughtOver {
    pub fn of(answer: Result<Value>) -> Self {
        let answer = match answer {
            Ok(answer) => answer,
            Err(error) if owner::absent(&error) => return Self::Absent,
            Err(_) => return Self::Unread,
        };
        let Some(entries) = answer["jobs"].as_array() else {
            return Self::Unread;
        };
        let known: Vec<_> = entries
            .iter()
            .filter_map(|entry| Entry::deserialize(entry).ok())
            .collect();
        // The program counts the records that it cannot read. An older one does not.
        let unreadable = &answer["unreadable"];
        let all = unreadable.is_null() || *unreadable == 0;
        Self::Read {
            whole: all && known.len() == entries.len(),
            jobs: known.iter().filter_map(shown).collect(),
            told: known.iter().map(|entry| entry.id).collect(),
        }
    }

    /// Nothing is missing from the list. A system without the program has no such work.
    pub const fn whole(&self) -> bool {
        match self {
            Self::Absent => true,
            Self::Unread => false,
            Self::Read { whole, .. } => *whole,
        }
    }

    pub fn jobs(&self) -> &[Job] {
        match self {
            Self::Read { jobs, .. } => jobs,
            Self::Absent | Self::Unread => &[],
        }
    }

    /// The program also keeps a record of each job, and its answer stands in place of that. A
    /// record that the answer leaves out keeps its row, so that no work disappears.
    pub fn stands_for(&self, row: &Row) -> bool {
        matches!(
            (self, row),
            (Self::Read { told, .. }, Row::Job(job))
                if recorded(job) && told.contains(&job.record.id)
        )
    }
}

/// The row of a record of this program, without its subject, which holds private names.
pub fn unnamed(job: &anima_os_jobs::Job, row: Job) -> Job {
    if recorded(job) {
        Job {
            kind: KIND.to_owned(),
            subject: None,
            ..row
        }
    } else {
        row
    }
}

fn recorded(job: &anima_os_jobs::Job) -> bool {
    job.record.owner.as_str() == OWNER
}

fn shown(entry: &Entry) -> Option<Job> {
    let cancelling = entry.cancelling == Some(true);
    let (state, step) = match entry.state {
        State::Done | State::Cancelled => return None,
        // A cancel that stopped half way needs the person too.
        State::Failed => (JobState::Failed, None),
        State::Interrupted => (JobState::Interrupted, None),
        // The person has decided already, whatever the work waited for.
        _ if cancelling => (JobState::Running, Some("cancelling")),
        State::Checking => (JobState::Running, Some("checking")),
        State::Copying => (JobState::Running, Some("copying")),
        // A person paused it, so it is not work that waits for a decision.
        State::Paused => (JobState::Queued, Some("paused")),
        // The check found nothing of the choice, so there is nothing to agree to.
        State::Ready if entry.error["code"] == "not_found" => {
            (JobState::Waiting, Some("nothing-left"))
        }
        State::Ready => (JobState::Waiting, Some("ready-to-copy")),
    };
    let bytes = |amount: &Option<Amount>| amount.as_ref().and_then(|amount| amount.bytes);
    let amounts = bytes(&entry.done).zip(bytes(&entry.check));
    Some(Job {
        id: entry.id.to_string(),
        kind: KIND.to_owned(),
        subject: None,
        state,
        step: step.map(str::to_owned),
        percent: amounts
            .filter(|_| !cancelling && matches!(entry.state, State::Copying | State::Paused))
            .and_then(|(done, total)| percent(done, total)),
        since: entry.created_at,
    })
}

#[cfg(test)]
mod tests;
