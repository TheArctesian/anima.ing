//! When the hub deletes a server by itself (CVM-032): at a time, or when it did nothing for a
//! while. What is idle needs facts of other domains, so the loop is in `schema`, which hands
//! them over; the rules are here.

use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

use super::{
    CloudServers, Error,
    model::{CloudServer, Stage},
    store,
};
use crate::{
    fleet::{
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
        link::graphql::Record,
    },
    ids::CloudServerId,
};

/// A processor that is busier than this in one minute does something.
const IDLE_PERCENT: f64 = 5.0;
/// After a refusal of the provider.
const TRY_AGAIN: TimeDelta = TimeDelta::minutes(10);
const LONGEST_HOURS: i32 = 8760;

/// What a person or an agent chose. Neither value is no end: the server stays until it is deleted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Ending {
    pub after_hours: Option<i32>,
    pub idle_minutes: Option<i32>,
}

impl Ending {
    pub(super) fn checked(self) -> Result<Self, Error> {
        if (self.after_hours).is_some_and(|hours| !(1..=LONGEST_HOURS).contains(&hours)) {
            return Err(Error::Input {
                field: "deleteAfterHours",
                message: "Give 1 to 8760 hours.",
            });
        }
        if (self.idle_minutes).is_some_and(|minutes| !(30..=4320).contains(&minutes)) {
            return Err(Error::Input {
                field: "idleMinutes",
                message: "Give 30 to 4320 minutes.",
            });
        }
        Ok(self)
    }

    pub(super) fn delete_at(self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        (self.after_hours).map(|hours| now + TimeDelta::hours(hours.into()))
    }

    /// When it was chosen; `None` for no end.
    pub(super) fn set_at(self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        (self != Self::default()).then_some(now)
    }
}

/// Why the hub deletes a server now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Due {
    Time,
    /// It is due when it did nothing since this time.
    IdleSince(DateTime<Utc>),
}

/// What a server did since a time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Activity {
    /// The busiest minute of its processor in percent; `None` when minutes are missing.
    pub busiest_minute: Option<f64>,
    /// An open session, a job that runs or an agent thread that is not at rest.
    pub at_work: bool,
}

impl Activity {
    /// A server that the hub knows too little about is never idle.
    pub(crate) fn is_idle(self) -> bool {
        !self.at_work && (self.busiest_minute).is_some_and(|percent| percent < IDLE_PERCENT)
    }
}

pub(crate) fn due(server: &CloudServer, now: DateTime<Utc>) -> Option<Due> {
    if (server.end_tried_at).is_some_and(|tried| now - tried < TRY_AGAIN) {
        return None;
    }
    if server.delete_at.is_some_and(|at| at <= now) {
        return Some(Due::Time);
    }
    let since = now - TimeDelta::minutes(server.idle_minutes?.into());
    let long_enough = server.end_set_at? <= since;
    (server.state == Stage::Joined && long_enough).then_some(Due::IdleSince(since))
}

impl CloudServers {
    /// Replaces when the hub deletes the server by itself.
    pub(super) async fn end(
        &self,
        id: CloudServerId,
        ending: Ending,
        by: Record,
    ) -> Result<CloudServer, Error> {
        let ending = ending.checked()?;
        let mut tx = self.db.begin().await?;
        let server = store::set_end(&mut tx, id, ending, by.now).await?;
        let server = server.ok_or(Error::no_server())?;
        let entry = TrailEntry {
            source: Source::Access,
            severity: Severity::Info,
            device: None,
            message: format!(
                "Changed when Anima deletes the server {} by itself.",
                server.name
            ),
            action: AuditAction::Update,
            target: AuditTarget::CloudServer(server.id),
            change: json!({
                "name": server.name, "deleteAt": server.delete_at, "idleMinutes": server.idle_minutes,
            }),
        };
        by.trail().write(&mut tx, entry).await?;
        tx.commit().await?;
        Ok(server)
    }

    /// The servers with an end, as they are now.
    pub(crate) async fn with_end(&self) -> Result<Vec<CloudServer>, Error> {
        Ok(store::with_end(&self.db).await?)
    }

    /// Keeps why the server could not be deleted. The first time it is an event too, because the
    /// provider bills the server until somebody acts.
    pub(crate) async fn end_failed(
        &self,
        server: &CloudServer,
        error: &Error,
        by: Record,
    ) -> Result<(), Error> {
        let words = error.words();
        let mut tx = self.db.begin().await?;
        store::set_end_fault(&mut tx, server.id, &words, by.now).await?;
        if server.end_fault.is_none() {
            let entry = TrailEntry {
                source: Source::Access,
                severity: Severity::Error,
                device: None,
                message: format!(
                    "The server {} should be deleted and is not: {words} The provider bills it. Anima tries again each 10 minutes.",
                    server.name
                ),
                action: AuditAction::Update,
                target: AuditTarget::CloudServer(server.id),
                change: json!({ "name": server.name, "deleted": false }),
            };
            by.trail().write(&mut tx, entry).await?;
        }
        Ok(tx.commit().await?)
    }
}
