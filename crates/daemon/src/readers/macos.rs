//! The macOS commands of a reading (MET-002, MET-016, MET-032).

use std::time::Duration;

use chrono::{DateTime, Utc};
use daemon_core::readings::{
    Memory, Reading, apfs,
    batteries::{self, PMSET_ARGS},
    df, macos,
    mounts::ReadOnly,
};

use super::command::{CommandError, FixedCommand};

const fn fixed(program: &'static str, args: &'static [&'static str], seconds: u64) -> FixedCommand {
    FixedCommand {
        program,
        args,
        limit: Duration::from_secs(seconds),
        keep_cut_output: false,
    }
}

const SYSCTL: FixedCommand = fixed(
    "/usr/sbin/sysctl",
    &[
        "-n",
        "hw.memsize",
        "hw.pagesize",
        "vm.loadavg",
        "kern.boottime",
    ],
    1,
);
const VM_STAT: FixedCommand = fixed("/usr/bin/vm_stat", &[], 1);
const DF: FixedCommand = fixed("/bin/df", &["-P", "-k"], 2);
/// With no argument `mount` only lists the mounted file systems.
const MOUNT: FixedCommand = fixed("/sbin/mount", &[], 2);
const NETSTAT: FixedCommand = fixed("/usr/sbin/netstat", &["-ib", "-n"], 2);
const PMSET: FixedCommand = fixed("/usr/bin/pmset", &PMSET_ARGS, 1);
/// Two samples a second apart: the first is the average since boot (see `macos::cpu`).
const TOP: FixedCommand = fixed("/usr/bin/top", &["-l", "2", "-n", "0", "-s", "1"], 5);

pub async fn reading(now: DateTime<Utc>) -> Reading {
    let (sysctl, vm_stat, df_out, mount, netstat, top, pmset) = tokio::join!(
        output(&SYSCTL),
        output(&VM_STAT),
        reading_of(DF.run_in_part()),
        output(&MOUNT),
        output(&NETSTAT),
        output(&TOP),
        output(&PMSET),
    );
    let sysctl = sysctl.map_or_default(|bytes| macos::sysctl(&bytes));
    let used = vm_stat.and_then(|bytes| macos::memory_used_bytes(&bytes, sysctl.page_size));
    let read_only = mount.map_or_default(|bytes| ReadOnly::macos(&bytes));
    let disks = df_out.map_or_default(|bytes| df::disks(&bytes, 1024));
    let (disks, drives) = apfs::containers(read_only.writable_disks(disks));
    Reading {
        cpu: top.and_then(|bytes| macos::cpu(&bytes)),
        memory: sysctl
            .memory_bytes
            .zip(used)
            .map(|(total_bytes, used_bytes)| Memory {
                total_bytes,
                used_bytes,
            }),
        load: sysctl.load,
        uptime_seconds: sysctl.uptime_seconds(now),
        disks,
        interfaces: netstat.map_or_default(|bytes| macos::interfaces(&bytes)),
        // No `lsblk` on macOS: each APFS container is a drive, other mounts stand alone (MET-031).
        drives,
        drive_counters: Vec::new(),
        hub_storage: None,
        batteries: pmset.and_then(|bytes| batteries::pmset(&bytes)),
    }
}

async fn output(command: &FixedCommand) -> Option<Vec<u8>> {
    reading_of(command.run()).await
}

async fn reading_of(run: impl Future<Output = Result<Vec<u8>, CommandError>>) -> Option<Vec<u8>> {
    match run.await {
        Ok(bytes) => Some(bytes),
        Err(error) => {
            tracing::debug!(%error, "a macOS reader gave no reading");
            None
        }
    }
}
