//! H89 evidence enters only after W7 verification of the exact signed bytes.

use chrono::{DateTime, Utc};
use daemon_core::{
    device_key::KeyId,
    wire::{
        DaemonToken, WorkState,
        application_configuration::{MAX_BYTES, Projection},
    },
};
use serde::Deserialize;
use serde_json::{Value, value::RawValue};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ids::DeviceId, work::jobs::ConfigurationReport};

use super::super::{device_key::store, store as enrollment};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Advertisement {
    #[serde(default)]
    application_configuration_v1: bool,
    /// HOST-070: the daemon and its applications program can cancel an `application_apply`
    /// (K10 Section 6.4.6, version 0.13).
    #[serde(default)]
    application_apply_cancel_v1: bool,
}

pub(super) fn advertised(raw: &[u8]) -> bool {
    serde_json::from_slice::<Advertisement>(raw)
        .is_ok_and(|claim| claim.application_configuration_v1)
}

/// The claim says that its holder can cancel an `application_apply`; it needs no signer, as
/// the mark carries no evidence.
pub(super) fn cancels(raw: &[u8]) -> bool {
    serde_json::from_slice::<Advertisement>(raw)
        .is_ok_and(|claim| claim.application_apply_cancel_v1)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Critical<'a> {
    id: Uuid,
    attempt: u32,
    state: WorkState,
    #[serde(borrow)]
    application_configuration: Option<&'a RawValue>,
}

/// Remove the private field even when it cannot serve as proof. The older generic report path
/// still processes its ordinary fields and does not receive the private member.
pub(super) fn extract(raw: &[u8], ordinary: &mut Value) -> Option<Projection> {
    ordinary
        .as_object_mut()?
        .remove("applicationConfiguration")?;
    let report: Critical<'_> = serde_json::from_slice(raw).ok()?;
    let private = report.application_configuration?.get();
    if private.len() > MAX_BYTES
        || report.state != WorkState::Done
        || ordinary["id"].as_str()?.parse::<Uuid>().ok()? != report.id
        || ordinary["attempt"].as_u64()? != u64::from(report.attempt)
    {
        return None;
    }
    let typed: Projection = serde_json::from_str(private).ok()?;
    typed.valid(compose_rules::forms::is_name).then_some(typed)
}

pub(super) async fn capable(
    conn: &mut PgConnection,
    device: DeviceId,
    key: Option<&KeyId>,
) -> Result<bool, sqlx::Error> {
    match key {
        Some(key) => store::still_confirmed(conn, device, key).await,
        None => Ok(false),
    }
}

pub(super) async fn confirmed<'a>(
    conn: &mut PgConnection,
    device: DeviceId,
    (key, projection): (Option<&'a KeyId>, Option<&'a Projection>),
    (token, now): (&DaemonToken, DateTime<Utc>),
) -> Result<Option<ConfigurationReport<'a>>, sqlx::Error> {
    let (Some(key), Some(projection)) = (key, projection) else {
        return Ok(None);
    };
    if !store::still_confirmed(conn, device, key).await? {
        return Ok(None);
    }
    Ok(
        enrollment::lock_token_until(conn, device, token.hash(), now)
            .await?
            .map(|evidence_until| ConfigurationReport {
                confirmed_key: key,
                projection,
                evidence_until,
            }),
    )
}
