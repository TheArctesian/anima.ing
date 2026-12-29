//! Everything the first page shows, in one read. Each part is read beside the others with its own
//! limit, so a part that fails or hangs is only itself unknown.
mod apps;
mod drives;
mod part;
pub(super) mod readings;
mod rules;
pub(super) mod shape;
#[cfg(test)]
mod tests;
pub(super) mod updates;

use super::jobs;
use crate::linux::{Error, Result, diagnostics, workloads};
use anima_os_maintenance::WorkAdmission;
use part::{Part, Reason};
use serde_json::Value;
use shape::{Admission, Agents, Home, Parts, SCHEMA, Work};
use std::{
    future::Future,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Mutex;

/// The read of the waiting agents has five seconds of its own.
const LIMIT: Duration = Duration::from_secs(6);
/// The most that the client accepts.
const MOST_BYTES: usize = 64 * 1024;

/// The home of this console session, with the last good value of each part.
#[derive(Default)]
pub struct Reader {
    last: Mutex<Option<Parts>>,
}

impl Reader {
    pub async fn read(&self, args: &Value) -> Result<Value> {
        if !args.as_object().is_some_and(serde_json::Map::is_empty) {
            return Err(Error::Refused("Invalid home request."));
        }
        let (parts, waiting_counted) = read_parts().await;
        let parts = {
            let mut last = self.last.lock().await;
            let parts = parts.or_last(last.as_ref());
            *last = Some(parts.clone());
            parts
        };
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        let host = shape::plain(&host, 64).unwrap_or_else(|| "localhost".to_owned());
        bounded(Home::of(parts, waiting_counted, host, now()))
    }
}

async fn read_parts() -> (Parts, bool) {
    let (readings, apps, drives, agents, records, status) = tokio::join!(
        within(async { readings::read(Path::new(readings::SOURCE), SystemTime::now()) }),
        within(async { Ok(known(apps::apps(&workloads::applications().await?))) }),
        within(drives::read()),
        within(async { Ok(known(agents(&diagnostics::activity::attention().await?)?)) }),
        within(async { Ok(known(jobs::records().await?)) }),
        within(async { Ok(known(updates::status().await?)) }),
    );
    let waiting_counted = matches!(
        &agents,
        Part::Known {
            value: (_, true),
            ..
        }
    );
    let update = status.value();
    let parts = Parts {
        readings,
        apps,
        drives,
        agents: agents.map(|(agents, _)| agents),
        jobs: records.map(|rows| jobs::list(rows, update).0),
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
        backups: Part::Unsupported,
    };
    (parts, waiting_counted)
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
    fn of(parts: Parts, waiting_counted: bool, host: String, now: u64) -> Self {
        let needs = rules::needs(&parts, waiting_counted);
        let health = rules::health(&parts, &needs);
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
            backups: self.backups,
        }
    }
}
