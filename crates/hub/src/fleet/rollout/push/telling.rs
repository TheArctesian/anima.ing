//! The `update` member of the answer to a push (K8 Section 8.2, ROL-009): the version that the
//! rollouts of the hub ask of the machine. The hub repeats it with each push.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::super::{
    Error,
    aim::{Planned, again_spent, aiming},
    instruction::{Aim, Instruction, instruction},
    model::Release,
    store,
};
use crate::ids::DeviceId;

/// What the hub tells `device` now, in the answer to the push that it just took; `None` when it
/// tells nothing. A pushing machine is connected and its token is good.
///
/// # Errors
///
/// The database failed.
pub async fn instruct(
    db: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Option<Instruction>, Error> {
    let Some(recorded) = store::machine(db, device).await? else {
        return Ok(None);
    };
    let machine = recorded.machine(now, false);
    let last = machine.said.and_then(|said| said.last);
    let spent = recorded
        .again
        .as_ref()
        .is_some_and(|again| again_spent(again, machine.installed, last, now));
    let again = recorded
        .again
        .as_ref()
        .filter(|_| !spent)
        .map(|again| again.version);
    let planned: Vec<Planned> = store::newest(db)
        .await?
        .iter()
        .map(store::RecordedRollout::planned)
        .collect();
    let aim = aiming(device, machine.installed, again, &planned).aim;
    let held: Vec<Release> = store::held(db)
        .await?
        .into_iter()
        .map(|held| held.release)
        .collect();
    let told = aim.and_then(|aim| instruction(&machine, aim, &held));
    let sends_again = matches!(aim, Some(Aim::Forward { again: true, .. }))
        && told.is_some_and(|told| told.again);
    store::told(
        db,
        device,
        (told.map(|told| told.version), sends_again, spent),
        now,
    )
    .await?;
    Ok(told)
}
