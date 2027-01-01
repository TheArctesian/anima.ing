//! Wait for work that can take days, and stop it when a drive of it goes away.
use std::{path::Path, thread, time::Duration};

use anima_os_disks::command::running::Running;
use anima_os_maintenance::Admission;

use super::super::refusal::{Error, Result};
use crate::{PERSIST, btrfs};

const LOOK: Duration = Duration::from_secs(2);
const CANCEL_LIMIT: Duration = Duration::from_secs(120);
/// An update or a restart is over long before this.
const MAINTENANCE_SECONDS: u32 = 3600;

/// The work that the kernel does, by the name of its `btrfs` command.
#[derive(Clone, Copy)]
pub enum Work {
    Balance,
    Replace,
}

impl Work {
    /// The next look at the filesystem says what really happened, so a failure only goes to the
    /// journal.
    pub fn cancel(self) {
        let name = match self {
            Self::Balance => "balance",
            Self::Replace => "replace",
        };
        match btrfs::answer(&[name, "cancel", PERSIST], CANCEL_LIMIT) {
            Ok((0, _)) => {}
            Ok((code, _)) => eprintln!("anima-os-storage: {name} cancel ended with {code}"),
            Err(error) => eprintln!("anima-os-storage: {name} cancel: {error}"),
        }
    }
}

fn all_here(drives: &[String]) -> bool {
    drives.iter().all(|path| Path::new(path).exists())
}

/// Wait for the command. Without one of the drives the kernel would go on and count one copy as
/// two, so the work stops.
pub fn command(mut running: Running, work: Work, drives: &[String]) -> Result<()> {
    let mut cancelled = false;
    loop {
        if let Some((code, _)) = running.ended()? {
            if code != 0 {
                eprintln!("anima-os-storage: the command ended with {code}");
            }
            return Ok(());
        }
        if !cancelled && !all_here(drives) {
            work.cancel();
            cancelled = true;
        }
        thread::sleep(LOOK);
    }
}

/// Wait for work that the kernel took up again by itself at the mount.
pub fn kernel(
    work: Work,
    drives: &[String],
    running: impl Fn() -> crate::Result<bool>,
) -> Result<()> {
    while running()? {
        if !all_here(drives) {
            work.cancel();
            return Ok(());
        }
        thread::sleep(LOOK);
    }
    Ok(())
}

/// Keep updates and restarts away during a short step. Waits for the one that is at work.
pub fn maintenance() -> Result<Admission> {
    for second in 0..MAINTENANCE_SECONDS {
        match Admission::configuration() {
            Ok(guard) => return Ok(guard),
            Err(error) if second == 0 => eprintln!("anima-os-storage: waiting: {error}"),
            Err(_) => {}
        }
        thread::sleep(Duration::from_secs(1));
    }
    Err(Error::Busy(
        "The server stayed in maintenance. Make a new plan, or resume the job when it is over.",
    ))
}
