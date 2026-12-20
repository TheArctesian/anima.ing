//! Translates a reviewed recipe and exact device selection into the H65 install intent.

use async_graphql::{Context, ID, InputObject, Result};

use super::{super::store::CatalogueIntent, bad};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool},
    fleet::devices,
    ids::DeviceId,
    work::catalogue,
};

#[derive(InputObject)]
pub(super) struct HostingCatalogueIntentInput {
    device_id: ID,
    entry_id: String,
    recipe_revision: String,
}

pub(super) async fn catalogue_intent(
    ctx: &Context<'_>,
    input: HostingCatalogueIntentInput,
) -> Result<CatalogueIntent> {
    let device_id = input
        .device_id
        .parse::<DeviceId>()
        .map_err(|_| bad("deviceId", "That device ID is invalid."))?;
    let recipe = catalogue::entry(&input.entry_id)
        .ok_or_else(|| coded("That catalogue entry is unavailable.", ErrorCode::NotFound))?;
    if recipe.revision != input.recipe_revision {
        return Err(coded(
            "The recipe changed. Read the catalogue entry again.",
            ErrorCode::Conflict,
        ));
    }
    let install = catalogue::install(Some(recipe), catalogue::Ask::default());
    if let Some(refusal) = install.refusal {
        return Err(coded(refusal.reason(), ErrorCode::Conflict));
    }
    let device = devices::get(pool(ctx)?, device_id)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => {
                coded("That machine is unavailable.", ErrorCode::NotFound)
            }
            other => internal(other),
        })?;
    // HOST-064 (task H315): the request takes `compose.yaml`, so its images need a build for the
    // processor of the machine.
    let mut conn = pool(ctx)?.acquire().await.map_err(internal)?;
    let fit = catalogue::platform_on(&mut conn, recipe, None, device_id)
        .await
        .map_err(internal)?;
    if let Some(refusal) = fit.refusal() {
        return Err(coded(refusal.reason(), ErrorCode::Conflict));
    }
    Ok(CatalogueIntent {
        device_id,
        device_name: device.name,
        device_revision: device.updated_at,
        entry_id: input.entry_id,
        entry_name: recipe.entry.name.clone(),
        entry_version: recipe.entry.version.clone(),
        recipe_revision: recipe.revision.clone(),
        needs_open_to_network: install.needs_open_to_network,
    })
}
