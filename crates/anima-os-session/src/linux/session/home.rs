//! Everything the first page shows, in one read. Each part is read beside the others with its own
//! limit, so a part that fails or hangs is only itself unknown.
mod apps;
mod backups;
mod drives;
mod part;
pub(super) mod readings;
mod rules;
pub(super) mod shape;
#[cfg(test)]
mod tests;
pub(super) mod updates;

use super::jobs;
use crate::linux::{
    Error, Result,
    backups::{Program, status as backup_status},
    diagnostics, workloads,
};
use anima_os_maintenance::WorkAdmission;
use backups::Backups;
use part::{Part, Reason};
use serde_json::Value;
use shape::{Admission, Agents, Home, Need, Parts, SCHEMA, Work};
use std::{
    future::Future,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Mutex;

/// The read of the waiting agents has five seconds of its own.
const LIMIT: Duration = Duration::from_secs(6);
const BACKUP_SECONDS: u64 = 5;
/// The most that the client accepts.
const MOST_BYTES: usize = 64 * 1024;

/// The home of this console session, with the last good value of each part.
#[derive(Default)]
pub struct Reader {
    last: Mutex<Option<(Parts, Seen)>>,
}

impl Reader {
    pub async fn read(&self, args: &Value) -> Result<Value> {
        if !args.as_object().is_some_and(serde_json::Map::is_empty) {
            return Err(Error::Refused("Invalid home request."));
        }
        let read = Box::pin(read_parts()).await;
        let (parts, seen) = {
            let mut last = self.last.lock().await;
            let read = or_last(read, last.as_ref());
            *last = Some(read.clone());
            read
        };
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        let host = shape::plain(&host, 64).unwrap_or_else(|| "localhost".to_owned());
        bounded(Home::of(parts, &seen, host, now()))
    }
}

/// What the needs are worked out from beside the parts.
#[derive(Clone)]
struct Seen {
    /// Every workspace was asked for its waiting agents.
    waiting_counted: bool,
    backup_needs: Vec<Need>,
}

/// The read, with the last good value and needs of what could not be read.
fn or_last((parts, mut seen): (Parts, Seen), last: Option<&(Parts, Seen)>) -> (Parts, Seen) {
    let backups_lost = matches!(parts.backups, Part::Unavailable { .. });
    if let Some((_, last)) = last.filter(|_| backups_lost) {
        seen.backup_needs.clone_from(&last.backup_needs);
    }
    (parts.or_last(last.map(|(parts, _)| parts)), seen)
}

async fn read_parts() -> (Parts, Seen) {
    let (readings, apps, drives, agents, records, status, backups, brought) = tokio::join!(
        within(async { readings::read(Path::new(readings::SOURCE), SystemTime::now()) }),
        within(async { Ok(known(apps::apps(&workloads::applications().await?))) }),
        within(drives::read()),
        within(async { Ok(known(agents(&diagnostics::activity::attention().await?)?)) }),
        within(async { Ok(known(jobs::records().await?)) }),
        within(async { Ok(known(updates::status().await?)) }),
        Box::pin(backup_status(&Program::INSTALLED, BACKUP_SECONDS)),
        Box::pin(jobs::brought_over()),
    );
    let waiting_counted = matches!(
        &agents,
        Part::Known {
            value: (_, true),
            ..
        }
    );
    let backups = Backups::of(backups);
    let update = status.value();
    let parts = Parts {
        readings,
        apps,
        drives,
        agents: agents.map(|(agents, _)| agents),
        jobs: records.map(|rows| jobs::list(rows, update, &brought).0),
        work: anima_os_maintenance::work_admission().map_or(failed(), |admission| {
            known(Work {
                admission: match admission {
                    WorkAdmission::Clear => Admission::Open,
                    _ => Admission::Held,
                },
            })
        }),
        updates: match update.map(updates::updates) {
            Some(Some(updates)) => known(updates),
            Some(None) => Part::Unavailable {
                reason: Reason::NotReported,
            },
            None => failed(),
        },
        backups: backups.part,
    };
    let seen = Seen {
        waiting_counted,
        backup_needs: backups.needs,
    };
    (parts, seen)
}

/// The waiting agents, and whether every workspace was asked. No read counts the agents that work,
/// so their count is only the least there can be.
fn agents(attention: &Value) -> Result<(Agents, bool)> {
    let entries = attention["entries"].as_array();
    let counts: Option<Vec<_>> = entries.and_then(|entries| {
        let counts = entries.iter().map(|entry| entry["waitingThreads"].as_u64());
        counts.collect()
    });
    let waiting: u64 = counts
        .ok_or(Error::Refused("Coding session status is unavailable."))?
        .iter()
        .fold(0, |sum, count| sum.saturating_add(*count));
    let agents = Agents {
        working: 0,
        waiting: usize::try_from(waiting).unwrap_or(usize::MAX),
        complete: false,
    };
    Ok((agents, attention["complete"] == true))
}

fn known<T>(value: T) -> Part<T> {
    Part::Known { at: now(), value }
}

async fn within<T>(read: impl Future<Output = Result<Part<T>>>) -> Part<T> {
    match tokio::time::timeout(LIMIT, read).await {
        Ok(Ok(part)) => part,
        _ => failed(),
    }
}

fn failed<T>() -> Part<T> {
    Part::Unavailable {
        reason: Reason::Failed,
    }
}

fn now() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.unwrap_or_default().as_secs()
}

/// The applications least in need of a person leave a home that is too large.
fn bounded(mut home: Home) -> Result<Value> {
    while serde_json::to_vec(&home)?.len() > MOST_BYTES {
        let (Part::Known { value, .. } | Part::Stale { value, .. }) = &mut home.parts.apps else {
            break;
        };
        if value.items.pop().is_none() {
            break;
        }
        value.more += 1;
    }
    Ok(serde_json::to_value(home)?)
}

impl Home {
    fn of(parts: Parts, seen: &Seen, host: String, now: u64) -> Self {
        let needs = rules::needs(&parts, seen);
        let health = rules::health(&parts, &needs, now);
        Self {
            schema: SCHEMA,
            sampled_at: now,
            host,
            health: Part::Known {
                at: now,
                value: health,
            },
            needs_you: Part::Known {
                at: now,
                value: needs,
            },
            parts,
        }
    }
}

impl Parts {
    fn or_last(self, last: Option<&Self>) -> Self {
        Self {
            readings: self.readings.or_last(last.map(|last| &last.readings)),
            apps: self.apps.or_last(last.map(|last| &last.apps)),
            drives: self.drives.or_last(last.map(|last| &last.drives)),
            agents: self.agents.or_last(last.map(|last| &last.agents)),
            jobs: self.jobs.or_last(last.map(|last| &last.jobs)),
            updates: self.updates.or_last(last.map(|last| &last.updates)),
            work: self.work.or_last(last.map(|last| &last.work)),
            backups: self.backups.or_last(last.map(|last| &last.backups)),
        }
    }
}
