//! Private local datagrams from the signed-in desktop. A fix lives in memory only.
pub(crate) mod gpsd;
use super::{Pusher, inventory};

use crate::config::{home::Home, private_file};
use chrono::{DateTime, Utc};
use daemon_core::wire::{Batch, LocationReport};
use std::{
    fs,
    os::unix::{fs::FileTypeExt as _, net::UnixDatagram},
};
use uuid::Uuid;

pub(super) struct Receiver {
    socket: UnixDatagram,
    last: Option<LocationReport>,
}

impl Receiver {
    pub(super) fn open(home: &Home) -> Option<Self> {
        if !private_file::folder_private(home.dir()).ok()? {
            return None;
        }
        let path = home.dir().join("map.sock");
        if let Ok(meta) = fs::symlink_metadata(&path) {
            if !meta.file_type().is_socket() {
                return None;
            }
            fs::remove_file(&path).ok()?;
        }
        let socket = UnixDatagram::bind(path).ok()?;
        socket.set_nonblocking(true).ok()?;
        Some(Self { socket, last: None })
    }

    pub(super) fn acknowledge(&mut self) {
        self.last = None;
    }

    fn latest(&mut self, id: Uuid, now: DateTime<Utc>) -> Option<LocationReport> {
        let mut buf = [0_u8; 1024];
        for _ in 0..32 {
            let Ok(n) = self.socket.recv(&mut buf) else {
                break;
            };
            let Ok((device, report)) = serde_json::from_slice::<(Uuid, LocationReport)>(&buf[..n])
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
        self.last = self.last.filter(|r| r.valid(now));
        self.last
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;
    use daemon_core::wire::LocationFix;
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
