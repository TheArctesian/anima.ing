//! `anima code stream tell`: a message to the lead of a workstream (WKS-048).

use super::documents::{WorkstreamTell, workstream_tell};
use super::read::find;
use super::render;
use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Args)]
pub struct TellArgs {
    /// The workstream's ID or name.
    stream: String,
    /// What the lead must know, in at most 2,000 characters: not a secret.
    text: String,
    /// The UUID of an earlier `tell` whose answer did not come: the hub writes nothing again.
    #[arg(long)]
    request: Option<uuid::Uuid>,
}

impl TellArgs {
    /// Sends the message. The next run of the lead gets it one time.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown workstream; the hub's refusal (VALIDATION for a workstream
    /// that is finished or has no lead).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let variables = workstream_tell::Variables {
            workstream: find(&hub, &self.stream).await?.id,
            request: (self.request.unwrap_or_else(uuid::Uuid::now_v7)).to_string(),
            text: self.text,
        };
        let answer = hub.run::<WorkstreamTell>(variables).await?;
        (invocation.output).data(&answer.tell_workstream_lead, render::stream)
    }
}
