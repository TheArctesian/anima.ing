//! `holdDeviceUpdate` and `tryDeviceUpdateAgain` (ROL-028, ROL-032).

use async_graphql::{Context, ID, Result};
use serde_json::json;

use super::{super::store, device_update, failed, types::DeviceUpdate};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, pool},
    fleet::{
        access::person_only,
        devices,
        events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    },
    ids::DeviceId,
};

/// The device of `id` and its name; `NOT_FOUND` for each other id.
async fn device_of(ctx: &Context<'_>, id: &ID) -> Result<(DeviceId, String)> {
    let not_found = || coded("No such device.", ErrorCode::NotFound);
    let device: DeviceId = id.parse().map_err(|_| not_found())?;
    let found = devices::get(pool(ctx)?, device)
        .await
        .map_err(|_| not_found())?;
    Ok((device, found.name))
}

fn entry(device: DeviceId, name: &str, message: String, change: serde_json::Value) -> TrailEntry {
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device, name.to_owned())),
        message,
        action: AuditAction::Update,
        target: AuditTarget::Device(device),
        change,
    }
}

pub(super) async fn hold(ctx: &Context<'_>, id: &ID, held: bool) -> Result<DeviceUpdate> {
    person_only(ctx)?;
    let (device, name) = device_of(ctx, id).await?;
    let trail = Trail::from_context(ctx)?;
    let now = trail.now;
    let mut tx = begin(ctx).await?;
    store::hold(&mut tx, device, held).await.map_err(failed)?;
    let message = if held {
        format!("{name} is held out of each daemon rollout.")
    } else {
        format!("{name} takes part in the daemon rollouts again.")
    };
    trail
        .write(
            &mut tx,
            entry(device, &name, message, json!({ "updateHeld": held })),
        )
        .await
        .map_err(failed)?;
    commit(tx).await?;
    device_update(pool(ctx)?, device, now).await
}

pub(super) async fn try_again(ctx: &Context<'_>, id: &ID) -> Result<DeviceUpdate> {
    person_only(ctx)?;
    let (device, name) = device_of(ctx, id).await?;
    let trail = Trail::from_context(ctx)?;
    let now = trail.now;
    let mut tx = begin(ctx).await?;
    let Some(version) = store::ask_again(&mut tx, device, now)
        .await
        .map_err(failed)?
    else {
        return Err(coded(
            "The machine has no try that rolled back or was refused.",
            ErrorCode::Conflict,
        ));
    };
    let message = format!("{name} may try daemon {version} again.");
    trail
        .write(
            &mut tx,
            entry(
                device,
                &name,
                message,
                json!({ "tryAgain": version.to_string() }),
            ),
        )
        .await
        .map_err(failed)?;
    commit(tx).await?;
    device_update(pool(ctx)?, device, now).await
}
