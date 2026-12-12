//! `anima model validate <copy-id>`: the machine of the copy sends a fixed request to the server that holds it ready
//! and the hub records the answer (task L1-8; PULL-011, CMP-006). Load the copy first.

use super::documents::{ModelCopyValidate, model_copy_validate};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

#[derive(Debug, clap::Args)]
pub struct ValidateArgs {
    /// The ID of the copy, as anima model copies gives it.
    copy: String,
}

impl ValidateArgs {
    /// Prints the copy, `VALIDATING`, or with `--json` the K1 `ModelCopy`.
    ///
    /// # Errors
    /// The hub's refusal: `NOT_FOUND` for an unknown copy, `VALIDATION` for a copy that is not downloaded or
    /// validated, or that no server of its machine holds ready.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let copy = hub
            .run::<ModelCopyValidate>(model_copy_validate::Variables { id: self.copy })
            .await?
            .validate_model_copy;
        invocation.output.data(&copy, |copy| {
            let mut table = Table::record();
            table.pair("Machine", copy.place.name.as_str());
            table.pair("Address", copy.address.as_str());
            table.pair("State", enum_name(&copy.state).as_str());
            table.pair("ID", copy.id.as_str());
            table
        })?;
        invocation
            .output
            .note("Follow runtime validation with anima model combinations --detail.");
        Ok(())
    }
}
