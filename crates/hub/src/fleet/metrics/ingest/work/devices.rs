//! Device reports require the enrolled credential before entering the K10 lease transaction.

use axum::{http::StatusCode, response::Response};
use daemon_core::wire::{DeviceReported, RefusalCode, WorkReport};
use serde::Deserialize as _;
use serde_json::Value;

use super::{ClientAddr, DaemonState, Stop, failed, refusals, remote_threads};
use crate::{
    ids::OperatorId,
    work::jobs::{Reporting, device_work},
};

pub(super) async fn report(
    state: &DaemonState,
    holder: &remote_threads::Holder,
    body: &Value,
    client: ClientAddr,
) -> Result<Response, Stop> {
    let refused = |code| Stop::Refused(code, Some(holder.device));
    if body.as_object().is_none_or(|fields| {
        !fields.keys().all(|field| {
            matches!(
                field.as_str(),
                "id" | "attempt" | "state" | "device" | "log" | "result" | "progress"
            )
        })
    }) {
        return Err(refused(RefusalCode::Malformed));
    }
    let report = WorkReport::deserialize(body).map_err(|_| refused(RefusalCode::Malformed))?;
    let (mut tx, _) = match holder.locked(state).await {
        Ok(locked) => locked,
        Err(error) => return Ok(remote_threads::response(&error)),
    };
    let owner = match holder.owner(&mut tx).await {
        Ok(owner) => owner,
        Err(error) => return Ok(remote_threads::response(&error)),
    };
    let worker = device_work::worker(OperatorId::from(owner.account), holder.device);
    let answer = device_work::report_in(&mut tx, worker, &report, (client, state.clock.as_ref()))
        .await
        .map_err(failed)?;
    tx.commit().await.map_err(|error| failed(error.into()))?;
    match answer {
        Reporting::Reported(receipt) => {
            let permit_ms = if report.state.is_final() {
                None
            } else {
                let remaining = (receipt.lease.until - state.clock.now())
                    .num_milliseconds()
                    .min(crate::clock::lease::LEASE.num_milliseconds());
                u32::try_from(remaining).ok().filter(|value| *value > 0)
            };
            Ok(refusals::json(
                StatusCode::OK,
                &DeviceReported { receipt, permit_ms },
            ))
        }
        Reporting::NotHolder => Err(refused(RefusalCode::NotHolder)),
        Reporting::Malformed => Err(refused(RefusalCode::Malformed)),
        Reporting::Off => Err(refused(RefusalCode::WorkOff)),
    }
}
