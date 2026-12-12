//! The CLI and MCP proposal maps onto one K1 input variant per change.

use super::{Proposal, Value, catalogue_override_prepare, catalogue_override_preview};

pub(super) fn preview(
    proposal: &Proposal,
) -> catalogue_override_preview::CatalogueOverrideProposalInput {
    use catalogue_override_preview::{
        CatalogueOverrideChangeInput, CatalogueOverrideProposalInput, CatalogueOverrideValueInput,
    };

    CatalogueOverrideProposalInput {
        entry_id: proposal.entry_id.clone(),
        recipe_revision: proposal.recipe_revision.clone(),
        device_id: proposal.device_id.to_string(),
        changes: proposal
            .changes
            .iter()
            .map(|change| CatalogueOverrideChangeInput {
                slot: change.slot.clone(),
                value: match &change.value {
                    Value::PublishedPort(port) => {
                        CatalogueOverrideValueInput::PublishedPort(i64::from(*port))
                    }
                    Value::EnvironmentBoolean(enabled) => {
                        CatalogueOverrideValueInput::EnvironmentBoolean(*enabled)
                    }
                    Value::EnvironmentInteger(number) => {
                        CatalogueOverrideValueInput::EnvironmentInteger(i64::from(*number))
                    }
                    Value::EnvironmentChoice(choice) => {
                        CatalogueOverrideValueInput::EnvironmentChoice(choice.clone())
                    }
                },
            })
            .collect(),
    }
}

pub(super) fn prepare(
    proposal: &Proposal,
) -> catalogue_override_prepare::CatalogueOverrideProposalInput {
    use catalogue_override_prepare::{
        CatalogueOverrideChangeInput, CatalogueOverrideProposalInput, CatalogueOverrideValueInput,
    };
    use catalogue_override_preview::CatalogueOverrideValueInput as PreviewValue;

    let input = preview(proposal);
    CatalogueOverrideProposalInput {
        entry_id: input.entry_id,
        recipe_revision: input.recipe_revision,
        device_id: input.device_id,
        changes: input
            .changes
            .into_iter()
            .map(|change| CatalogueOverrideChangeInput {
                slot: change.slot,
                value: match change.value {
                    PreviewValue::PublishedPort(port) => {
                        CatalogueOverrideValueInput::PublishedPort(port)
                    }
                    PreviewValue::EnvironmentBoolean(enabled) => {
                        CatalogueOverrideValueInput::EnvironmentBoolean(enabled)
                    }
                    PreviewValue::EnvironmentInteger(number) => {
                        CatalogueOverrideValueInput::EnvironmentInteger(number)
                    }
                    PreviewValue::EnvironmentChoice(choice) => {
                        CatalogueOverrideValueInput::EnvironmentChoice(choice)
                    }
                },
            })
            .collect(),
    }
}
