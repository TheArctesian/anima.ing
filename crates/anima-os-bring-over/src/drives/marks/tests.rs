//! Small images with only the places that count. The machine test has real ones.
use std::path::Path;

use super::*;

fn put(image: &mut Vec<u8>, at: usize, bytes: &[u8]) {
    if image.len() < at + bytes.len() {
        image.resize(at + bytes.len(), 0);
    }
    image[at..at + bytes.len()].copy_from_slice(bytes);
}

fn image(places: &[(usize, &[u8])]) -> Vec<u8> {
    let mut image = vec![0; 0x2_0000];
    for (at, bytes) in places {
        put(&mut image, *at, bytes);
    }
    image
}

fn looked(format: &str, image: &[u8], top: &Path) -> bool {
    let folder = tempfile::tempdir().unwrap();
    let device = folder.path().join("drive");
    std::fs::write(&device, image).unwrap();
    let top = File::open(top).unwrap().into();
    is_unclean(format, device.to_str().unwrap(), &top)
}

#[track_caller]
fn is(format: &str, image: &[u8], unclean: bool) {
    let top = tempfile::tempdir().unwrap();
    assert_eq!(looked(format, image, top.path()), unclean, "{format}");
}

#[test]
fn a_drive_that_cannot_be_read_is_unclean() {
    for format in ["ext2", "ext4", "btrfs", "vfat", "exfat", "ntfs"] {
        is(format, b"", true);
    }
    is("ntfs", &image(&[]), true);
}

#[test]
fn a_log_of_btrfs_is_seen() {
    is(
        "btrfs",
        &image(&[(0x1_005f, &[1]), (0x1_0068, &[1])]),
        false,
    );
    is("btrfs", &image(&[(0x1_0062, &[1])]), true);
}

#[test]
fn a_mark_of_ext_and_exfat_is_seen() {
    is("ext2", &image(&[(1024 + 58, &[1, 0])]), false);
    is("ext2", &image(&[(1024 + 58, &[0, 0])]), true);
    is("exfat", &image(&[(106, &[1, 0])]), false);
    is("exfat", &image(&[(106, &[2, 0])]), true);
}

#[test]
fn both_marks_of_fat_are_seen() {
    // 512 bytes in a sector, and 32 sectors before the table.
    let start: (usize, &[u8]) = (11, &[0, 2, 1, 32, 0]);
    let table = 32 * 512;
    let large = |mark: u8, closed: u8| {
        image(&[
            start,
            (0x41, &[mark]),
            (table + 4, &[0xff, 0xff, 0xff, closed]),
        ])
    };
    is("vfat", &large(0, 0x0f), false);
    is("vfat", &large(1, 0x0f), true);
    is("vfat", &large(0, 0x07), true);
    let small = |name: &[u8], mark: u8, closed: u8| {
        let size: (usize, &[u8]) = (22, &[9, 0]);
        image(&[
            start,
            size,
            (0x25, &[mark]),
            (0x36, name),
            (table + 2, &[0xff, closed]),
        ])
    };
    is("vfat", &small(b"FAT16   ", 0, 0xff), false);
    is("vfat", &small(b"FAT16   ", 1, 0xff), true);
    is("vfat", &small(b"FAT16   ", 0, 0x7f), true);
    is("vfat", &small(b"FAT12   ", 0, 0x0f), false);
    is("vfat", &small(b"FAT12   ", 1, 0x0f), true);
}

/// A page of the log: its number, its user, and its mark.
fn page(number: u8, user: u16, mark: u8) -> Vec<u8> {
    let mut page = image(&[(0, b"RSTR"), (24, &[0x30, 0]), (0x30, &[number])]);
    put(&mut page, 0x30 + 12, &user.to_le_bytes());
    put(&mut page, 0x30 + 14, &[mark, 0]);
    page.truncate(4096);
    page
}

/// Clusters of 4096 bytes, files of 1024 bytes from cluster 4, and the log at cluster 16.
fn windows(state: u8, log: &[Vec<u8>; 2]) -> Vec<u8> {
    let mut image = image(&[(11, &[0, 2, 8]), (48, &[4]), (64, &[0xf6])]);
    let file = |image: &mut Vec<u8>, index: usize, part: &[u8]| {
        let at = 4 * 4096 + index * 1024;
        put(image, at, b"FILE");
        put(image, at + 4, &[48, 0, 3, 0]);
        put(image, at + 20, &[56, 0]);
        // Another part comes first, up to the end of the first sector. What is kept of this end
        // is the size of the wanted part.
        put(image, at + 56, &[0x10, 0, 0, 0]);
        let before = 506 - 56;
        put(
            image,
            at + 60,
            &u32::try_from(before).unwrap().to_le_bytes(),
        );
        put(image, at + 506, part);
        let kept = image[at + 510..at + 512].to_vec();
        put(image, at + 50, &kept);
        put(image, at + 510, &[7, 7]);
        put(image, at + 1022, &[7, 7]);
    };
    let mut volume = vec![0; 48];
    put(&mut volume, 0, &[0x70, 0, 0, 0, 48, 0, 0, 0]);
    put(&mut volume, 20, &[24, 0]);
    put(&mut volume, 24 + 8, &[3, 1, state, 0]);
    file(&mut image, 3, &volume);
    let mut content = vec![0; 72];
    put(&mut content, 0, &[0x80, 0, 0, 0, 72, 0, 0, 0, 1]);
    put(&mut content, 32, &[64, 0]);
    // Two bytes for the length, one for the place.
    put(&mut content, 64, &[0x12, 0, 2, 16]);
    file(&mut image, 2, &content);
    put(&mut image, 16 * 4096, &log.concat());
    image
}

const NO_USER: u16 = 0xffff;

#[test]
fn the_state_of_ntfs_is_read() {
    let empty = || [vec![0xff; 4096], vec![0xff; 4096]];
    is("ntfs", &windows(0, &empty()), false);
    is("ntfs", &windows(1, &empty()), true);
    is(
        "ntfs",
        &windows(0, &[page(1, NO_USER, 0), page(2, NO_USER, 0)]),
        false,
    );
    is("ntfs", &windows(0, &[page(1, 0, 2), page(2, 0, 2)]), false);
    is("ntfs", &windows(0, &[page(1, 0, 0), page(2, 0, 0)]), true);
    // Only the newer page counts.
    is("ntfs", &windows(0, &[page(9, 0, 0), page(2, 0, 2)]), true);
    is("ntfs", &windows(0, &[page(1, 0, 0), page(2, 0, 2)]), false);
    is("ntfs", &windows(0, &[vec![0; 4096], vec![0; 4096]]), true);
}

#[test]
fn a_windows_that_only_sleeps_is_seen() {
    let image = windows(0, &[vec![0xff; 4096], vec![0xff; 4096]]);
    let top = tempfile::tempdir().unwrap();
    for (start, unclean) in [("hibr", true), ("HIBR", true), ("wake", false), ("", false)] {
        std::fs::write(top.path().join("hiberfil.sys"), start).unwrap();
        assert_eq!(looked("ntfs", &image, top.path()), unclean, "{start}");
    }
}
