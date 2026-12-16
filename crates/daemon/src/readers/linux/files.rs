//! The files of one Linux reading: seven `/proc` files and the power supplies (MET-002, MET-032).

use std::path::Path;
use std::time::Duration;

use daemon_core::readings::{
    Battery,
    batteries::{self, POWER_SUPPLY, SUPPLY_FILES},
};

use crate::readers::command::blocking::{self, Busy};

/// Less than the 2 seconds of the sampling, so that a hung file costs one sample and no more.
const LIMIT: Duration = Duration::from_millis(1500);

static BUSY: Busy = Busy::new(false);

/// Where a reading finds its files; a test points it at a fake tree.
pub(super) struct Roots<'a> {
    pub proc: &'a Path,
    pub power_supply: &'a Path,
}

/// The files of one reading, as bytes; a file that cannot be read is `None`.
#[derive(Default)]
pub(super) struct Files {
    pub proc: [Option<Vec<u8>>; 7],
    pub batteries: Option<Vec<Battery>>,
}

pub(super) const PROC_FILES: [&str; 7] = [
    "stat",
    "meminfo",
    "net/dev",
    "uptime",
    "loadavg",
    "diskstats",
    "mounts",
];

/// One blocking job; late means that all files are unknown (see [`blocking::within`]).
pub(super) async fn now() -> Files {
    blocking::within(&BUSY, LIMIT, || {
        read(&Roots {
            proc: Path::new("/proc"),
            power_supply: Path::new(POWER_SUPPLY),
        })
    })
    .await
}

pub(super) fn read(roots: &Roots<'_>) -> Files {
    Files {
        proc: PROC_FILES.map(|name| std::fs::read(roots.proc.join(name)).ok()),
        batteries: battery_list(roots.power_supply),
    }
}

fn battery_list(power_supply: &Path) -> Option<Vec<Battery>> {
    let entries = match std::fs::read_dir(power_supply) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::debug!(%error, "the power supplies gave no batteries");
            return None;
        }
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let texts: Vec<(&str, String)> = SUPPLY_FILES
            .iter()
            .filter_map(|file| {
                let text = std::fs::read_to_string(entry.path().join(file)).ok()?;
                Some((*file, text))
            })
            .collect();
        let files: Vec<(&str, &str)> = texts.iter().map(|(f, t)| (*f, t.as_str())).collect();
        found.extend(batteries::linux_battery(&name, &files));
    }
    Some(batteries::batteries(found))
}
