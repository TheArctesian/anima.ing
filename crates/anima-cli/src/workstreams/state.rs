//! `anima code stream pause`, `resume`, `finish`, `stop` and `delete`.

use super::documents::{
    WorkstreamDelete, WorkstreamSetState, WorkstreamStop, workstream_delete, workstream_set_state,
    workstream_stop,
};
use super::read::find;
use super::render;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;

#[derive(Debug, clap::Args)]
pub struct StreamArgs {
    /// The workstream's ID or name.
    stream: String,
}

impl StreamArgs {
    async fn set(
        self,
        invocation: &Invocation,
        state: workstream_set_state::WorkstreamState,
    ) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let stream = find(&hub, &self.stream).await?;
        let variables = workstream_set_state::Variables {
            id: stream.id,
            revision: stream.revision,
            state,
        };
        let answer = hub.run::<WorkstreamSetState>(variables).await?;
        (invocation.output).data(&answer.set_workstream_state, render::stream)
    }

    /// Pauses the workstream.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown workstream; the hub's refusal.
    pub async fn pause(self, invocation: &Invocation) -> Result<(), Failure> {
        let paused = workstream_set_state::WorkstreamState::PAUSED;
        self.set(invocation, paused).await
    }

    /// Makes the workstream active.
    ///
    /// # Errors
    /// As [`StreamArgs::pause`].
    pub async fn resume(self, invocation: &Invocation) -> Result<(), Failure> {
        let active = workstream_set_state::WorkstreamState::ACTIVE;
        self.set(invocation, active).await
    }

    /// Finishes the workstream.
    ///
    /// # Errors
    /// As [`StreamArgs::pause`].
    pub async fn finish(self, invocation: &Invocation) -> Result<(), Failure> {
        let finished = workstream_set_state::WorkstreamState::FINISHED;
        self.set(invocation, finished).await
    }

    /// Stops everything (WKS-029). It asks no question: a stop must be quick, and it deletes nothing.
    ///
    /// # Errors
    /// As [`StreamArgs::pause`].
    pub async fn stop(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = find(&hub, &self.stream).await?.id;
        let variables = workstream_stop::Variables { id };
        let answer = hub.run::<WorkstreamStop>(variables).await?;
        (invocation.output).data(&answer.stop_workstream, |stop| {
            let threads = |ids: &[String]| match ids {
                [] => "none".to_owned(),
                ids => ids.join(", "),
            };
            let mut table = Table::record();
            table.pair("Name", stop.workstream.name.as_str());
            table.pair("State", format!("{:?}", stop.workstream.state));
            table.pair("Stop sent", threads(&stop.stopped_thread_ids));
            table.pair("Waits for its computer", threads(&stop.waiting_thread_ids));
            table.pair(
                "Stop it at its computer",
                threads(&stop.not_stopped_thread_ids),
            );
            table
        })
    }
}

#[derive(Debug, clap::Args)]
pub struct DeleteArgs {
    /// The workstream's ID or name.
    stream: String,
    /// The name of the workstream, typed again; asked for when left out.
    #[arg(long)]
    confirm: Option<String>,
}

impl DeleteArgs {
    /// Deletes the record. Threads, branches and pull requests stay.
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask and `--confirm` is not set; the hub's refusal
    /// (VALIDATION for a different name, CONFLICT while a thread of it works).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let stream = find(&hub, &self.stream).await?;
        let confirm = match self.confirm {
            Some(name) => name,
            None => invocation.prompter.ask(
                &format!("Type the name of workstream {} to delete it", stream.name),
                "--confirm",
            )?,
        };
        let variables = workstream_delete::Variables {
            id: stream.id,
            confirm,
        };
        let answer = hub.run::<WorkstreamDelete>(variables).await?;
        (invocation.output).data(&answer.delete_workstream, |id| {
            let mut table = Table::record();
            table.pair("Deleted", id.as_str());
            table
        })
    }
}
