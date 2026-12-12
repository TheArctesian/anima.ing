//! Confirm H87's source evidence separately from the ordinary result and H89 payload.

use daemon_core::{
    device_key::KeyId,
    wire::{WorkReport, WorkState},
};
use sqlx::PgConnection;

use crate::work::jobs::{APPLIED_SOURCE_DISPOSABLE, SourceConfirmation};

use super::super::super::store;
use super::super::{DaemonState, Stop, configuration, failed, remote_threads::Holder};

pub(super) async fn confirmed<'a>(
    state: &'a DaemonState,
    conn: &mut PgConnection,
    holder: &Holder,
    (signer, raw, report): (Option<&KeyId>, &[u8], &WorkReport),
) -> Result<Option<SourceConfirmation<'a>>, Stop> {
    if !APPLIED_SOURCE_DISPOSABLE || report.state != WorkState::Done || !unambiguous(raw, report) {
        return Ok(None);
    }
    let current = configuration::capable(conn, holder.device, signer)
        .await
        .map_err(|error| failed(error.into()))?;
    if !current {
        return Ok(None);
    }
    let clock = state.clock.as_ref();
    let expiry = store::lock_token_until(conn, holder.device, holder.token.hash(), clock.now())
        .await
        .map_err(|error| failed(error.into()))?;
    Ok(expiry.map(|expiry| SourceConfirmation { expiry, clock }))
}

// A Value collapses duplicate keys. Preserve ordinary handling, but require the strict typed
// original bytes to attest the same result before either duplicate or malformed input can publish.
fn unambiguous(raw: &[u8], report: &WorkReport) -> bool {
    serde_json::from_slice::<WorkReport>(raw).is_ok_and(|checked| checked == *report)
}
