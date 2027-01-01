//! Read what a plan depends on. Nothing here changes a drive.
use std::{path::Path, time::Duration};

use anima_os_disks::{
    condition::Health,
    disks::{self, Disk},
    release::erasable,
    smart::{self, Outcome},
};

use super::{
    super::{
        entries, filesystem,
        filesystem::Filesystem,
        new_drive::Target,
        record::{self, Recorded},
        start,
    },
    Facts, space,
};
use crate::{PERSIST, RECORD_NAME, Result, drives, records};

const SMART_LIMIT: Duration = Duration::from_secs(20);

pub fn read(id: &str) -> Result<Facts> {
    let disks = disks::inventory()?;
    let filesystem = Filesystem::read(&disks)?;
    let earlier = drives::saved_health();
    let health = |disk: &Disk| {
        let now = match smart::read(disk, SMART_LIMIT) {
            Outcome::Read(reading) => reading.condition.health,
            Outcome::Asleep => Health::Unknown,
        };
        // A drive that said it fails and then sleeps or falls silent has not recovered.
        let before = earlier.get(&drives::drive_id(disk)).copied();
        match before {
            Some(Health::Replace) if now == Health::Unknown => Health::Replace,
            _ => now,
        }
    };
    let worst = |chosen: &dyn Fn(&Disk) -> bool| {
        let chosen = disks.iter().filter(|disk| chosen(disk)).map(health);
        chosen.max().unwrap_or(Health::Unknown)
    };
    let named = |disk: &Disk| drives::is_drive(disk) && drives::drive_id(disk) == id;
    let wanted = worst(&named);
    let in_use = worst(&|disk| {
        let mut working = filesystem
            .working()
            .filter_map(|member| member.path.as_deref());
        working.any(|path| filesystem::holds(disk, path))
    });
    Ok(Facts {
        volumes: records::read(&Path::new(PERSIST).join(RECORD_NAME))?.unwrap_or_default(),
        start: start::read(),
        rule: entries::running_has_rule()?,
        chunks: filesystem::chunks()?,
        wanted,
        in_use,
        recorded: recorded(&filesystem)?,
        no_loader_word: start::no_loader_word(),
        expected: disks
            .iter()
            .find(|disk| named(disk))
            .map_or_default(erasable::expected),
        unfinished: record::operation()?
            .filter(|operation| operation.failed() && operation.filesystem == filesystem.uuid)
            .and_then(|operation| operation.change),
        filesystem,
        disks,
    })
}

/// The members of the mirror. A drive that joined and was lost before the mirror was whole is known
/// only from its job.
fn recorded(filesystem: &Filesystem) -> Result<Vec<Recorded>> {
    let mut recorded = record::mirror()?.unwrap_or_default();
    let unknown = filesystem
        .missing()
        .find(|member| recorded.iter().all(|known| known.devid != member.devid));
    let change = record::operation()?.and_then(|operation| operation.change);
    if let (Some(member), Some(change)) = (unknown, change) {
        recorded.push(Recorded {
            devid: member.devid,
            model: change.target.model,
            serial: Some(change.target.serial),
            bytes: space::bytes(change.layout.system_mib),
        });
    }
    Ok(recorded)
}

/// The name by which a plan asked for this drive, or `None` when it is not here any more.
pub fn id_of(target: &Target) -> Result<Option<String>> {
    Ok(target.find(&disks::scan()?).map(drives::drive_id))
}
