//! Receive private local observations and prefer measured fixes over background estimates.
mod background;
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
    background: Option<tokio::sync::watch::Receiver<Option<LocationReport>>>,
    estimate: Option<LocationReport>,
    precise_until: Option<DateTime<Utc>>,
    #[cfg(windows)]
    home: Home,
    #[cfg(unix)]
    socket: UnixDatagram,
    last: Option<LocationReport>,
}

impl Receiver {
    pub(super) fn start(home: &Home, device: Uuid) -> Option<Self> {
        let mut receiver = Self::open(home)?;
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let (tx, rx) = tokio::sync::watch::channel(None);
            runtime.spawn(background::monitor(home.clone(), device, tx));
            receiver.background = Some(rx);
        }
        Some(receiver)
    }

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
            #[cfg(windows)]
            home: home.clone(),
            last: None,
            background: None,
            estimate: None,
            precise_until: None,
        })
    }

    pub(super) fn acknowledge(&mut self) {
        self.last = None;
        self.estimate = None;
    }

    fn latest(&mut self, id: Uuid, now: DateTime<Utc>) -> Option<LocationReport> {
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
                    && report.valid(now)
                    && self.last.is_none_or(|last| report.at >= last.at)
                {
                    self.last = Some(report);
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
                if device == id
                    && report.valid(now)
                    && self.last.is_none_or(|last| report.at >= last.at)
                {
                    self.last = Some(report);
                }
            }
        }
        if let Some(report) = self.last {
            self.precise_until = report
                .fix
                .map(|_| report.at + chrono::TimeDelta::minutes(4));
        }
        self.last = self.last.filter(|r| r.valid(now));
        if self.last.is_some() || self.precise_until.is_some_and(|until| until > now) {
            return self.last;
        }
        // A batch may be too full or fail in transit. Keep the estimate until the
        // hub acknowledges it, a newer observation replaces it, or it expires.
        if let Some(rx) = &mut self.background
            && rx.has_changed().unwrap_or(false)
        {
            self.estimate = *rx.borrow_and_update();
        }
        self.estimate = self.estimate.filter(|report| report.valid(now));
        self.estimate
    }
}

impl Pusher {
    pub(super) fn include_location(&mut self, batch: &mut Batch, now: DateTime<Utc>) {
        if let Some(receiver) = &mut self.location {
            batch.location = receiver.latest(self.device, now);
            if batch.location.is_some() && !inventory::fits(batch) {
                batch.location = None;
            }
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use chrono::TimeDelta;
    use daemon_core::wire::LocationFix;
    #[test]
    fn device_map_prioritizes_measured_fixes() {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::at(dir.path().join("private"));
        home.ensure().unwrap();
        let mut receiver = Receiver::open(&home).unwrap();
        let id = Uuid::from_u128(42);
        let now = Utc::now();
        let precise = LocationReport {
            at: now,
            fix: Some(LocationFix {
                latitude: 40.,
                longitude: 3.,
                accuracy: 12.,
                source: daemon_core::wire::LocationSource::System,
            }),
        };
        receiver.last = Some(precise);
        let (tx, rx) = tokio::sync::watch::channel(None);
        receiver.background = Some(rx);
        let estimate = LocationReport {
            at: now + TimeDelta::seconds(1),
            fix: Some(LocationFix {
                latitude: 41.,
                longitude: 2.,
                accuracy: 100_000.,
                source: daemon_core::wire::LocationSource::Network,
            }),
        };
        tx.send_replace(Some(estimate));
        assert_eq!(receiver.latest(id, now), Some(precise));
        receiver.acknowledge();
        assert_eq!(receiver.latest(id, now + TimeDelta::minutes(2)), None);
        assert_eq!(
            receiver.latest(id, now + TimeDelta::minutes(4)),
            Some(estimate)
        );
        let retry = now + TimeDelta::seconds(245);
        assert_eq!(receiver.latest(id, retry), Some(estimate));
        let withdrawal = LocationReport {
            at: retry,
            fix: None,
        };
        tx.send_replace(Some(withdrawal));
        assert_eq!(receiver.latest(id, retry), Some(withdrawal));
        assert_eq!(receiver.latest(id, retry), Some(withdrawal));
        receiver.acknowledge();
        assert_eq!(receiver.latest(id, retry), None);
    }

    #[test]
    fn device_map_only_for_local_enrolment_and_until_expiry() {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::at(dir.path().join("private"));
        home.ensure().unwrap();
        let mut receiver = Receiver::open(&home).unwrap();
        let socket = UnixDatagram::unbound().unwrap();
        let id = Uuid::from_u128(42);
        let now = Utc::now();
        let fix = LocationReport {
            at: now,
            fix: Some(LocationFix {
                source: daemon_core::wire::LocationSource::System,
                latitude: 20.0,
                longitude: 40.0,
                accuracy: 20.0,
            }),
        };
        let send = |device: Uuid| {
            socket
                .send_to(
                    &serde_json::to_vec(&(device, fix)).unwrap(),
                    home.dir().join("map.sock"),
                )
                .unwrap();
        };
        send(Uuid::nil());
        assert_eq!(receiver.latest(id, now), None);
        send(id);
        assert_eq!(receiver.latest(id, now), Some(fix));
        assert_eq!(receiver.latest(id, now + TimeDelta::minutes(5)), None);
    }
}
