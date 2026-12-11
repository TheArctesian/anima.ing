//! Results of background discovery and project creation.

use agent_threads::drive::Program;
use tokio::sync::mpsc;

use super::record::RecordSave;
use super::{Runner, accounts, git_reads, models, projects};
use crate::threads::local_terminal::ScriptCompletion;

pub(super) enum Completed {
    Models(Program, models::Listed),
    Account(accounts::Answered),
    Project(Result<projects::Created, tokio::task::JoinError>),
    GitRead(Box<git_reads::Completed>),
}

pub(super) async fn next(
    models: &mut mpsc::Receiver<(Program, models::Listed)>,
    accounts: &mut mpsc::Receiver<accounts::Answered>,
    projects: &mut projects::Creations,
    git_reads: &mut mpsc::Receiver<git_reads::Completed>,
) -> Completed {
    tokio::select! {
        Some((program, listed)) = models.recv() => Completed::Models(program, listed),
        Some(asked) = accounts.recv() => Completed::Account(asked),
        Some(created) = projects.join_next() => Completed::Project(created),
        Some(read) = git_reads.recv() => Completed::GitRead(Box::new(read)),
    }
}

impl Runner {
    pub(super) fn record_script_completion(&mut self, result: &ScriptCompletion) {
        let Some(session) = result.key.session else {
            return;
        };
        let thread = result.key.thread;
        if self.project_runs.finish(thread, session, result.status)
            && !matches!(self.save_record(), RecordSave::Synced)
        {
            self.project_runs.unconfirm(thread, session);
        }
    }

    pub(super) fn completed(&mut self, result: Completed) {
        match result {
            Completed::Models(program, listed) => self.models_asked(program, listed),
            Completed::Account(asked) => self.account_asked(asked, chrono::Utc::now()),
            Completed::Project(Ok(created)) => self.project_created(created),
            Completed::Project(Err(_)) => {
                tracing::warn!("a project preparation task did not finish");
            }
            Completed::GitRead(read) => self.git_read_completed(*read),
        }
    }
}
