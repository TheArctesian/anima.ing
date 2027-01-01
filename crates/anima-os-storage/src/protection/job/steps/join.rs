//! Make the prepared drive a member, and begin to fill it in the same moment.
use anima_os_disks::command::running;

use super::super::{
    super::{
        record::{Change, Operation, Phase},
        refusal::Result,
    },
    boot, disk,
    observe::Now,
    watch::{self, Work},
};
use super::{balanced, members, write_down_members};
use crate::PERSIST;

pub fn join(operation: &mut Operation, change: &Change) -> Result<()> {
    let guard = watch::maintenance()?;
    if !boot::marked(Now::read()?.source(change)?, change.layout.system)? {
        boot::mark(Now::read()?.source(change)?, change.layout.system)?;
    }
    let (hold, system) = disk::ready(change, operation.filesystem)?;
    let mut drives = members()?;
    drives.push(system.clone());
    if let Some(missing) = change.replaces {
        let missing = missing.to_string();
        hold.verify()?;
        let running = running::start(
            "btrfs",
            &["replace", "start", "-B", "-r", &missing, &system, PERSIST],
        )?;
        drop(guard);
        return watch::command(running, Work::Replace, &drives);
    }
    disk::add(&hold, &system)?;
    // At once: until it runs, new files can get their only copy on the new drive.
    let convert = [
        "balance",
        "start",
        "-dconvert=raid1",
        "-mconvert=raid1",
        PERSIST,
    ];
    let running = running::start("btrfs", &convert)?;
    operation.reach(Phase::Balancing)?;
    drop(guard);
    write_down_members()?;
    watch::command(running, Work::Balance, &drives)?;
    balanced(operation)
}
