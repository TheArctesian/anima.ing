//! Receive private local observations and prefer measured fixes over background estimates.
#[cfg(unix)]
pub(crate) mod gpsd;
use super::{Pusher, inventory};

use crate::config::{home::Home, private_file};
use chrono::{DateTime, Utc};
use daemon_core::wire::{Batch, LocationReport};
#[cfg(unix)]
use std::{
    fs,
    os::unix::{fs::FileTypeExt as _, net::UnixDatagram},
};
use uuid::Uuid;

pub(super) struct Receiver {
    precise_until: Option<DateTime<Utc>>,
    // Keep only a timestamp after acknowledgement. Delayed packets cannot undo a withdrawal.
    newest: Option<DateTime<Utc>>,
    home: Home,
    withdrawing: bool,
    #[cfg(unix)]
    socket: UnixDatagram,
    last: Option<LocationReport>,
}

impl Receiver {
    pub(super) fn open(home: &Home) -> Option<Self> {
        if !private_file::folder_private(home.dir()).ok()? {
            return None;
        }
        #[cfg(unix)]
        let socket = {
            let path = home.dir().join("map.sock");
            if let Ok(meta) = fs::symlink_metadata(&path) {
                if !meta.file_type().is_socket() {
                    return None;
                }
                fs::remove_file(&path).ok()?;
            }
            let socket = UnixDatagram::bind(path).ok()?;
            socket.set_nonblocking(true).ok()?;
            socket
        };
        Some(Self {
            #[cfg(unix)]
            socket,
            home: home.clone(),
            withdrawing: false,
            last: None,
            precise_until: None,
            newest: None,
        })
    }

    pub(super) fn acknowledge(&mut self) {
        if self.withdrawing {
            self.withdrawing = false;
            remove(&self.home.dir().join("map-sending"));
        }
        self.last = None;
    }

    pub(super) fn policy(&self, id: Uuid, enabled: bool) {
        let path = self.home.dir().join("map-disabled");
        if enabled {
            if path.exists() {
                remove(&path);
            }
        } else if private_file::read(&path)
            .ok()
            .flatten()
            .is_none_or(|v| v.as_slice() != id.as_bytes())
            && private_file::write(self.home.dir(), "map-disabled", id.as_bytes()).is_err()
        {
            tracing::warn!("Could not persist location opt-out");
        }
    }

    fn withdrawal(&mut self, id: Uuid, now: DateTime<Utc>) -> Option<LocationReport> {
        let sending = self.home.dir().join("map-sending");
        if !sending.exists() {
            std::fs::rename(self.home.dir().join("map-withdrawal"), &sending).ok()?;
        }
        let bytes = private_file::read(&sending).ok()??;
        if let Ok((device, report)) = serde_json::from_slice::<(Uuid, LocationReport)>(&bytes)
            && device == id
            && report.fix.is_none()
            && report.valid(now)
        {
            self.withdrawing = true;
            self.newest = Some(self.newest.map_or(report.at, |at| at.max(report.at)));
            self.precise_until = None;
            return Some(report);
        }
        remove(&sending);
        None
    }

    fn accept(&mut self, report: LocationReport, now: DateTime<Utc>) {
        if !report.valid(now) {
            return;
        }
        if let Some(at) = self.newest
            && (report.at < at || (report.at == at && report.fix.is_some()))
        {
            return;
        }
        self.newest = Some(report.at);
        self.last = Some(report);
    }

    fn latest(&mut self, id: Uuid, now: DateTime<Utc>) -> Option<LocationReport> {
        if let Some(withdrawal) = self.withdrawal(id, now) {
            return Some(withdrawal);
        }
        #[cfg(windows)]
        {
            let path = self.home.dir().join("map-fix");
            let inbox = self.home.dir().join("map-reading");
            if std::fs::rename(path, &inbox).is_ok() {
                let data = private_file::read(&inbox);
                let _ = std::fs::remove_file(inbox);
                if let Ok(Some(bytes)) = data
                    && let Ok((device, report)) =
                        serde_json::from_slice::<(Uuid, LocationReport)>(&bytes)
                    && device == id
                {
                    self.accept(report, now);
                }
            }
        }
        #[cfg(unix)]
        {
            let mut buf = [0_u8; 1024];
            for _ in 0..32 {
                let Ok(n) = self.socket.recv(&mut buf) else {
                    break;
                };
                let Ok((device, report)) =
                    serde_json::from_slice::<(Uuid, LocationReport)>(&buf[..n])
                else {
                    continue;
                };
                if device == id {
                    self.accept(report, now);
                }
            }
        }
        if let Some(report) = self.last {
            self.precise_until = report
                .fix
                .map(|_| report.at + chrono::TimeDelta::minutes(4));
        }
        self.last = self.last.filter(|r| r.valid(now));
        self.last
    }

    fn measured(&self, now: DateTime<Utc>) -> bool {
        self.precise_until.is_some_and(|until| until > now)
    }
}

fn remove(path: &std::path::Path) {
    if let Err(error) = std::fs::remove_file(path)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!("Could not retire location preference");
    }
}

impl Pusher {
    pub(super) fn include_location(&mut self, batch: &mut Batch, now: DateTime<Utc>) {
        batch.location = self
            .location
            .as_mut()
            .and_then(|r| r.latest(self.device, now));
        if self.location_disabled {
            batch.location = batch.location.filter(|report| report.fix.is_none());
            if let Some(receiver) = &mut self.location {
                receiver.last = None;
                receiver.precise_until = None;
            }
            return;
        }
        if batch.location.is_none() && !self.location.as_ref().is_some_and(|r| r.measured(now)) {
            batch.location = self.estimate.report(now);
        }
        if batch.location.is_some() && !inventory::fits(batch) {
            batch.location = None;
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
