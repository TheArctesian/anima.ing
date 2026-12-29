//! The Linux sources of a reading (MET-002, MET-027, MET-032).

use std::time::Duration;

use daemon_core::readings::{
    Drive, Reading, df,
    drives::{self, LSBLK_ARGS, LSBLK_OLD_ARGS},
    linux,
    mounts::ReadOnly,
};

use super::command::FixedCommand;

mod files;
use files::Files;

/// A hung network mount must not stall the sampling.
const QUICK: Duration = Duration::from_millis(1500);

const DF: FixedCommand = FixedCommand {
    program: "df",
    args: &["-P", "-B1"],
    limit: QUICK,
    keep_cut_output: false,
};

const LSBLK: FixedCommand = FixedCommand {
    program: "lsblk",
    args: &LSBLK_ARGS,
    limit: QUICK,
    keep_cut_output: false,
};

/// For util-linux before 2.37, which refuses `MOUNTPOINTS` (MET-027).
const LSBLK_OLD: FixedCommand = FixedCommand {
    program: "lsblk",
    args: &LSBLK_OLD_ARGS,
    limit: QUICK,
    keep_cut_output: false,
};

pub async fn reading() -> Reading {
    let files = files::now().await;
    let disks = match DF.run_in_part().await {
        Ok(output) => Some(output),
        Err(error) => {
            tracing::debug!(%error, "df gave no reading");
            None
        }
    };
    assemble(files, disks.as_deref(), drive_list().await)
}

/// The pure part of a reading: the parsers on the bytes of the files and the output of `df`.
fn assemble(files: Files, df_output: Option<&[u8]>, drives: Option<Vec<Drive>>) -> Reading {
    let [stat, meminfo, net, uptime, loadavg, diskstats, mount_table] = files.proc;
    let read_only = mount_table.map_or_default(|bytes| ReadOnly::linux(&bytes));
    Reading {
        cpu: stat.and_then(|bytes| linux::cpu(&bytes)),
        memory: meminfo.and_then(|bytes| linux::memory(&bytes)),
        load: loadavg.and_then(|bytes| linux::load_average(&bytes)),
        uptime_seconds: uptime.and_then(|bytes| linux::uptime_seconds(&bytes)),
        disks: df_output.map_or_default(|output| read_only.writable_disks(df::disks(output, 1))),
        interfaces: net.map_or_default(|bytes| linux::interfaces(&bytes)),
        drives: drives.map(|drives| read_only.writable_drives(drives)),
        drive_counters: diskstats.map_or_default(|bytes| linux::drive_counters(&bytes)),
        hub_storage: None,
        batteries: files.batteries,
    }
}

async fn drive_list() -> Option<Vec<Drive>> {
    let output = match LSBLK.run().await {
        Ok(output) => Ok(output),
        Err(_) => LSBLK_OLD.run().await,
    };
    match output {
        Ok(output) => drives::drives(&output),
        Err(error) => {
            tracing::debug!(%error, "lsblk gave no drives");
            None
        }
    }
}

#[cfg(test)]
mod tests;
