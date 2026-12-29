//! The outputs of commands that failed or were cut (MET-002).

use super::*;

#[test]
fn met_002_cut_output_leaves_its_source_out_and_the_others_count() {
    let mut cut = ok(PROC_MEMINFO);
    cut.cut = true;
    let read = reading(&with(linux_outputs(), Source::Meminfo, &cut), at());
    assert_eq!(read.memory, None);
    assert!(read.cpu.is_some());
    assert!(read.load.is_some());
    assert_eq!(read.disks.len(), 7);
}

#[test]
fn met_002_a_failed_or_missing_exit_status_leaves_its_source_out() {
    for exit_status in [Some(1), Some(127), None] {
        let failed = CommandOutput {
            exit_status,
            ..ok(PROC_MEMINFO)
        };
        let read = reading(&with(linux_outputs(), Source::Meminfo, &failed), at());
        assert!(read.memory.is_none(), "{exit_status:?}");
        assert!(read.cpu.is_some(), "{exit_status:?}");
    }
}

#[test]
fn met_002_df_that_cannot_read_one_mount_still_gives_the_others() {
    let disks = |exit_status, stdout: &[u8]| {
        let output = CommandOutput {
            exit_status,
            ..ok(stdout)
        };
        reading(&with(linux_outputs(), Source::DiskBytes, &output), at()).disks
    };
    let all = disks(Some(0), DF_LINUX);
    assert_eq!(disks(Some(1), DF_LINUX), all);
    assert_eq!(all.len(), 7);
    assert!(disks(None, DF_LINUX).is_empty(), "the command was stopped");
    assert!(disks(Some(127), b"").is_empty(), "the device has no df");
}

#[test]
fn met_002_macos_memory_needs_both_sysctl_and_vm_stat() {
    let failed = CommandOutput {
        exit_status: Some(1),
        ..ok(VM_STAT)
    };
    let read = reading(&with(macos_outputs(), Source::VmStat, &failed), at());
    assert_eq!(read.memory, None);
    assert!(read.load.is_some(), "sysctl still counts");
    let failed = CommandOutput {
        exit_status: Some(1),
        ..ok(SYSCTL)
    };
    let read = reading(&with(macos_outputs(), Source::Sysctl, &failed), at());
    assert_eq!(
        (read.memory, read.load, read.uptime_seconds),
        (None, None, None)
    );
    assert!(read.cpu.is_some(), "top still counts");
}
