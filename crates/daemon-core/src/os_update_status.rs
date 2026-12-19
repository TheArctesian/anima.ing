//! The `osUpdate` member that the output of `anima-os-update remote-status` gives (OS5-R1, R-905,
//! K8 Section 4). The status is the device's own text, so it is parsed, never trusted: each member
//! comes only from a value in its fixed form, and a member that the status does not give stays
//! absent. Pure: the clock is a parameter (CQ-021).
//!
//! What the status gives today: the installed release (`installedVersion`), the staged release
//! (`version` while `phase` is `staged`), the boot state (from `phase`), the owner's choice of
//! unattended activation (`unattended.enabled`) and the newest result of an attempt that held or
//! refused a release (`unattended.last`). It does not give the channel, the time of the last
//! check, the hub's confirmation, the window, the kinds of what holds a restart or a restart
//! deadline, so the member has none of them.

#[cfg(test)]
mod tests;

use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::wire::{BatchOsUpdate, BootState, OsUpdateResult, OsUpdateTry, Unattended, is_time};

/// The member of `status`, the `value` of a `remote-status` that succeeded, at `now`. `None` when
/// the status gives no known `phase`, or when what it gives does not keep K8 Section 4.
#[must_use]
pub fn report(status: &Value, now: DateTime<Utc>) -> Option<BatchOsUpdate> {
    let phase = status.get("phase")?.as_str()?;
    let boot = match phase {
        // After a withdrawal (AOS-027) the device runs its current release, and the phase stays
        // `withdrawn` until a newer release is staged: the report and its refusal still go out.
        "idle" | "current" | "staged" | "withdrawn" => BootState::Current,
        "rolled-back" => BootState::Fallback,
        "booting" => BootState::Unknown,
        _ => return None,
    };
    let unattended = status.get("unattended");
    let report = BatchOsUpdate {
        release: release(status.get("installedVersion")),
        staged: (phase == "staged")
            .then(|| release(status.get("version")))
            .flatten(),
        channel: None,
        checked_at: None,
        boot,
        hub_confirmed: None,
        last: unattended.and_then(|unattended| last(unattended.get("last")?)),
        unattended: unattended
            .and_then(|unattended| unattended.get("enabled")?.as_bool())
            .map(|enabled| Unattended {
                enabled,
                window: None,
                waiting_on: None,
            }),
        restart: None,
    };
    report.fits(now).then_some(report)
}

/// The result of the newest unattended attempt, when it held a quarantined release (OS5-A2) or
/// refused a withdrawn one (AOS-027), with its release and its time. Its other phases are no
/// result of an update.
fn last(receipt: &Value) -> Option<OsUpdateTry> {
    let result = match receipt.get("phase")?.as_str()? {
        "held" => OsUpdateResult::Held,
        "withdrawn" => OsUpdateResult::Refused,
        _ => return None,
    };
    Some(OsUpdateTry {
        version: release(receipt.get("version"))?,
        result,
        at: receipt.get("at")?.as_i64().filter(|at| is_time(*at))?,
    })
}

/// A release: 14 ASCII digits; anything else is not one.
fn release(value: Option<&Value>) -> Option<String> {
    value?
        .as_str()
        .filter(|text| text.len() == 14 && text.bytes().all(|byte| byte.is_ascii_digit()))
        .map(str::to_owned)
}
