use super::captures::*;
use crate::readings::{Disk, Drive, DriveKind, apfs, df, mounts::ReadOnly};

fn mounts(disks: &[Disk]) -> Vec<&str> {
    disks.iter().map(|disk| disk.mount.as_str()).collect()
}

#[test]
fn met_002_a_read_only_composefs_root_is_not_a_disk_of_linux() {
    let read_only = ReadOnly::linux(PROC_MOUNTS_BAZZITE);
    let disks = read_only.writable_disks(df::disks(DF_BAZZITE, 1));
    assert_eq!(mounts(&disks), ["/var", "/boot"]);
}

#[test]
fn met_002_linux_mount_points_are_unescaped_and_the_last_mount_over_a_point_wins() {
    let read_only = ReadOnly::linux(PROC_MOUNTS_BAZZITE);
    assert!(read_only.is_read_only("/mnt/Backup Drive"));
    assert!(!read_only.is_read_only("/mnt/remounted"));
    assert!(!read_only.is_read_only("/not/listed"));
}

#[test]
fn met_002_in_the_sandbox_of_the_unit_only_a_read_only_file_system_is_left_out() {
    let read_only = ReadOnly::linux_file_systems(MOUNTINFO_SANDBOX);
    for disk in ["/", "/boot/efi", "/var/tmp"] {
        assert!(!read_only.is_read_only(disk), "{disk}");
    }
    assert!(read_only.is_read_only("/mnt/Install CD"));
}

#[test]
fn met_027_a_drive_lists_only_its_writable_mounts() {
    let drive = Drive {
        name: "nvme0n1".to_owned(),
        kind: DriveKind::Nvme,
        size_bytes: 2_000_398_934_016,
        mounts: vec!["/boot".to_owned(), "/sysroot".to_owned(), "/var".to_owned()],
    };
    let drives = ReadOnly::linux(PROC_MOUNTS_BAZZITE).writable_drives(vec![drive]);
    assert_eq!(drives[0].mounts, ["/boot", "/var"]);
}

#[test]
fn met_031_mounted_disk_images_of_macos_are_neither_disks_nor_drives() {
    let read_only = ReadOnly::macos(MOUNT_MACOS);
    let (disks, drives) =
        apfs::containers(read_only.writable_disks(df::disks(DF_MACOS_IMAGES, 1024)));
    assert_eq!(mounts(&disks), ["/System/Volumes/Data"]);
    let names: Vec<String> = drives
        .unwrap()
        .into_iter()
        .map(|drive| drive.name)
        .collect();
    assert_eq!(names, ["disk3"]);
}

#[test]
fn met_002_with_no_mount_table_every_disk_stays() {
    let disks = ReadOnly::default().writable_disks(df::disks(DF_BAZZITE, 1));
    assert_eq!(disks.len(), 4);
}
