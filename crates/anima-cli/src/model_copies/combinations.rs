//! `anima model combinations`: each combination of a variant, a runtime and a machine that a validation was asked
//! for, with its state (task L1-8; RTC-007, CMP-006).

use super::documents::{ModelCombinations, model_combinations};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

pub type Combination = model_combinations::ModelCombinationsModelCombinations;

#[derive(Debug, clap::Args)]
pub struct CombinationsArgs {}

/// The combinations that the hub lists.
///
/// # Errors
/// The hub's refusal; a missing token.
pub async fn fetch(hub: &Hub) -> Result<Vec<Combination>, Failure> {
    Ok(hub
        .run::<ModelCombinations>(model_combinations::Variables)
        .await?
        .model_combinations)
}

impl CombinationsArgs {
    /// Prints one row for each combination, or with `--json` the K1 `ModelCombination` list.
    ///
    /// # Errors
    /// The hub's refusal; a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let combinations = fetch(&hub).await?;
        invocation
            .output
            .data(&combinations, |combinations| table(combinations))?;
        if combinations.is_empty() {
            invocation
                .output
                .note("No copy was validated. Validate a loaded copy with anima model validate <copy-id>.");
        }
        Ok(())
    }
}

fn table(combinations: &[Combination]) -> Table {
    let mut table = Table::new(vec![
        "MACHINE",
        "VARIANT",
        "RUNTIME",
        "VERSION",
        "BACKEND",
        "STATE",
        "VALIDATED",
        "COPY",
    ]);
    for each in combinations {
        table.row(vec![
            each.device_name.as_str().into(),
            each.variant.as_str().into(),
            each.runtime.as_deref().unwrap_or("").into(),
            each.version.as_deref().unwrap_or("").into(),
            each.backend.as_deref().unwrap_or("").into(),
            enum_name(&each.state).into(),
            each.validated_at.as_deref().unwrap_or("").into(),
            each.copy_id.as_str().into(),
        ]);
    }
    table
}
