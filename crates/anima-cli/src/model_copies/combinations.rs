//! `anima model combinations`: each combination of a variant, a runtime and a machine that a validation was asked
//! for, with its state (task L1-8; RTC-007, CMP-006).

use std::collections::HashMap;

use serde::Serialize;

use super::documents::{
    ModelCombinationReasons, ModelCombinations, model_combination_reasons, model_combinations,
};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

pub type Combination = model_combinations::ModelCombinationsModelCombinations;

#[derive(Debug, clap::Args)]
pub struct CombinationsArgs {
    /// Include the Hub's failure or staleness reason for the exact copy when available.
    #[arg(long)]
    detail: bool,
}

#[derive(Serialize)]
pub struct Detail {
    #[serde(flatten)]
    combination: Combination,
    reason: Option<String>,
}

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

/// Joins the current reasons to the exact runtime combinations.
/// # Errors
/// The hub's refusal; a missing token.
pub async fn describe(hub: &Hub) -> Result<Vec<Detail>, Failure> {
    let (combinations, copies) = tokio::join!(
        fetch(hub),
        hub.run::<ModelCombinationReasons>(model_combination_reasons::Variables),
    );
    let combinations = combinations?;
    let mut reasons: HashMap<_, _> = copies?
        .model_copies
        .into_iter()
        .filter(|copy| {
            matches!(
                copy.state,
                model_combination_reasons::ModelCopyState::DOWNLOADED
            )
        })
        .filter_map(|copy| copy.reason.map(|reason| ((copy.id, copy.place.id), reason)))
        .collect();
    let details = combinations.into_iter().map(|combination| {
        let reason = match combination.state {
            model_combinations::ModelCopyState::DOWNLOADED => {
                reasons.remove(&(combination.copy_id.clone(), combination.device_id.clone()))
            }
            _ => None,
        };
        Detail {
            combination,
            reason,
        }
    });
    Ok(details.collect())
}

impl CombinationsArgs {
    /// Prints one row for each combination, or with `--json` the K1 `ModelCombination` list.
    ///
    /// # Errors
    /// The hub's refusal; a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        if self.detail {
            let details = describe(&hub).await?;
            return invocation.output.data(&details, |details| {
                table(
                    details
                        .iter()
                        .map(|row| (&row.combination, row.reason.as_deref())),
                    true,
                )
            });
        }
        let combinations = fetch(&hub).await?;
        invocation.output.data(&combinations, |combinations| {
            table(combinations.iter().map(|row| (row, None)), false)
        })?;
        if combinations.is_empty() {
            invocation
                .output
                .note("No copy was validated. Validate a loaded copy with anima model validate <copy-id>.");
        }
        Ok(())
    }
}

fn table<'a>(
    combinations: impl IntoIterator<Item = (&'a Combination, Option<&'a str>)>,
    detail: bool,
) -> Table {
    let mut headings = vec![
        "MACHINE",
        "VARIANT",
        "RUNTIME",
        "VERSION",
        "BACKEND",
        "STATE",
        "VALIDATED",
        "COPY",
    ];
    if detail {
        headings.push("REASON");
    }
    let mut table = Table::new(headings);
    for (each, reason) in combinations {
        let mut row = vec![
            each.device_name.as_str().into(),
            each.variant.as_str().into(),
            each.runtime.as_deref().unwrap_or("").into(),
            each.version.as_deref().unwrap_or("").into(),
            each.backend.as_deref().unwrap_or("").into(),
            enum_name(&each.state).into(),
            each.validated_at.as_deref().unwrap_or("").into(),
            each.copy_id.as_str().into(),
        ];
        if detail {
            row.push(reason.unwrap_or("").into());
        }
        table.row(row);
    }
    table
}
