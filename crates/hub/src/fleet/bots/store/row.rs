//! A row of `bots.bots` read back into a bot; a row that the checks could not have written is
//! unreadable, never guessed.

use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use super::super::Error;
use super::super::model::{
    Asker, Bot, Definition, EventKind, HubPause, PauseCause, Place, Program, RunReason, Schedule,
    Terms, Weekday, When,
};
use crate::ids::{AgentAccountId, BotId, DeviceId};

#[derive(FromRow)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a row of bots.bots: each bool is one column, read once into the model"
)]
pub(super) struct Row {
    pub(super) id: BotId,
    pub(super) name: String,
    pub(super) program: String,
    pub(super) local_model: Option<String>,
    pub(super) project_id: Uuid,
    pub(super) repository_id: Uuid,
    pub(super) device_id: Option<DeviceId>,
    pub(super) folder: Option<String>,
    pub(super) any_device: bool,
    pub(super) instructions: String,
    pub(super) schedule_time: Option<String>,
    pub(super) schedule_days: Option<Vec<String>>,
    pub(super) schedule_every_hours: Option<i32>,
    pub(super) schedule_time_zone: Option<String>,
    pub(super) events: Vec<String>,
    pub(super) workers: i32,
    pub(super) paused: bool,
    pub(super) pause_cause: Option<String>,
    pub(super) pause_at: Option<DateTime<Utc>>,
    pub(super) pause_reason: Option<String>,
    pub(super) skipped_while_paused: i32,
    pub(super) active_run: Option<Uuid>,
    pub(super) active_device_id: Option<DeviceId>,
    pub(super) terms_at: Option<DateTime<Utc>>,
    pub(super) terms_revision: Option<i32>,
    pub(super) terms_program: Option<String>,
    pub(super) terms_device_id: Option<DeviceId>,
    pub(super) terms_folder: Option<String>,
    pub(super) terms_any_device: bool,
    pub(super) revision: i32,
    pub(super) created_at: DateTime<Utc>,
    pub(super) changed_at: DateTime<Utc>,
    pub(super) account_id: Option<AgentAccountId>,
    pub(super) hub_sign_in: bool,
}

fn place(device: Option<DeviceId>, folder: Option<String>, any: bool) -> Result<Place, Error> {
    match (device, folder, any) {
        (None, None, false) => Ok(Place::Hub),
        (None, None, true) => Ok(Place::AnyDevice),
        (Some(device), Some(folder), false) => Ok(Place::Node { device, folder }),
        _ => Err(Error::Unreadable),
    }
}

fn schedule(row: &Row) -> Result<Option<Schedule>, Error> {
    let Some(time_zone) = row.schedule_time_zone.clone() else {
        return Ok(None);
    };
    let when = match (
        &row.schedule_time,
        &row.schedule_days,
        row.schedule_every_hours,
    ) {
        (Some(time), Some(days), None) => When::At {
            time: time.clone(),
            days: days
                .iter()
                .map(|day| Weekday::parse(day).ok_or(Error::Unreadable))
                .collect::<Result<_, _>>()?,
        },
        (None, None, Some(hours)) => When::Every { hours },
        _ => return Err(Error::Unreadable),
    };
    Ok(Some(Schedule { when, time_zone }))
}

fn terms(row: &Row) -> Result<Option<Terms>, Error> {
    let (Some(at), Some(revision), Some(program)) = (
        row.terms_at,
        row.terms_revision,
        row.terms_program.as_deref(),
    ) else {
        return Ok(None);
    };
    Ok(Some(Terms {
        at,
        revision,
        program: Program::parse(program).ok_or(Error::Unreadable)?,
        place: place(
            row.terms_device_id,
            row.terms_folder.clone(),
            row.terms_any_device,
        )?,
    }))
}

/// The pause that the hub made. An older release of the hub resumes a bot and leaves the cause, so it
/// is read only for a bot that is paused.
fn hub_pause(row: &Row) -> Result<Option<HubPause>, Error> {
    let Some(cause) = row.pause_cause.as_deref().filter(|_| row.paused) else {
        return Ok(None);
    };
    Ok(Some(HubPause {
        cause: PauseCause::parse(cause).ok_or(Error::Unreadable)?,
        last: (row.pause_reason.as_deref())
            .map(|reason| RunReason::parse(reason).ok_or(Error::Unreadable))
            .transpose()?,
        at: row.pause_at.ok_or(Error::Unreadable)?,
    }))
}

impl Row {
    pub(super) fn into_bot(self, askers: Vec<Asker>) -> Result<Bot, Error> {
        let schedule = schedule(&self)?;
        let terms = terms(&self)?;
        let hub_pause = hub_pause(&self)?;
        let events = (self.events.iter())
            .map(|event| EventKind::parse(event).ok_or(Error::Unreadable))
            .collect::<Result<_, _>>()?;
        Ok(Bot {
            id: self.id,
            definition: Definition {
                name: self.name,
                local_model: self.local_model,
                program: Program::parse(&self.program).ok_or(Error::Unreadable)?,
                project: self.project_id.into(),
                repository: self.repository_id.into(),
                place: place(self.device_id, self.folder, self.any_device)?,
                account: self.account_id,
                instructions: self.instructions,
                schedule,
                events,
                workers: self.workers,
            },
            askers,
            paused: self.paused,
            hub_pause,
            skipped_while_paused: self.skipped_while_paused,
            active_run: self.active_run,
            active_device: self.active_device_id,
            terms,
            hub_sign_in: self.hub_sign_in,
            revision: self.revision,
            created_at: self.created_at,
            changed_at: self.changed_at,
        })
    }
}
