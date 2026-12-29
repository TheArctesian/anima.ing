//! `anima code stream decide`: the answer to a question, or a different decision (WKS-023,
//! WKS-024).

use super::documents::{WorkstreamQuestionDecide, workstream_question_decide};
use super::read::{all, missing};
use super::render;
use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Args)]
pub struct DecideArgs {
    /// The ID of the question (see `anima code stream get`).
    question: String,
    /// One of its options, exactly.
    #[arg(long)]
    answer: String,
    /// Why, in at most 2,000 characters: not a secret.
    #[arg(long)]
    reason: Option<String>,
}

impl DecideArgs {
    /// Sends the answer with the revision of the question that it read.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown question; the hub's refusal (VALIDATION for an answer
    /// that is not an option, CONFLICT when the question changed since it was read).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let streams = all(&hub).await?;
        let revision = (streams.iter())
            .flat_map(|stream| &stream.decisions)
            .find(|decision| decision.id == self.question)
            .map(|decision| decision.revision)
            .ok_or_else(|| missing(format!("No question has the ID {}.", self.question)))?;
        let variables = workstream_question_decide::Variables {
            id: self.question,
            revision,
            answer: self.answer,
            reason: self.reason,
        };
        let answer = hub.run::<WorkstreamQuestionDecide>(variables).await?;
        (invocation.output).data(&answer.decide_workstream_question, render::decision)
    }
}
