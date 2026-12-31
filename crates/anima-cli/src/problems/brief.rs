//! `anima problem brief`.

use chrono::Utc;
use problem_brief::{SUBJECT, for_agent, for_person};
use text_fence::Mark;

use super::collect::collect;
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Args)]
pub struct BriefArgs {
    /// The device's ID or its exact name.
    device: String,
    /// Print the text that an agent gets: each text of a device is in a fence (PRB-010).
    #[arg(long)]
    for_agent: bool,
}

impl BriefArgs {
    /// Prints the brief as text or, with `--json`, as its fields.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal of the device or the
    /// device list. A refusal of another read is a line of the brief.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = resolve(&hub, &self.device).await?;
        let now = Utc::now();
        let brief = problem_brief::brief(collect(&hub, &id, now).await?, now);
        if invocation.output.json() {
            let value = serde_json::to_value(&brief).map_err(|error| Failure::Write {
                reason: error.to_string(),
            })?;
            return invocation.output.raw(&value);
        }
        if self.for_agent {
            return invocation.output.file(&for_agent(&brief, &mark()?));
        }
        invocation.output.file(&for_person(&brief))
    }
}

fn mark() -> Result<Mark, Failure> {
    let mut random = [0; 16];
    getrandom::fill(&mut random).map_err(|error| Failure::Unavailable {
        message: format!("The system gave no random bytes: {error}."),
    })?;
    Ok(Mark::new(SUBJECT, random))
}
