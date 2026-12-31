//! What a file system says on the drive about its last use. Only ext4, XFS and Btrfs refuse to open
//! when they were not closed well. The others open without a word, and their newest files can be
//! missing.
use std::{
    fs::File,
    io::{self, Read as _},
    os::{
        fd::{AsFd, OwnedFd},
        unix::fs::FileExt as _,
    },
};

use rustix::fs::{Mode, OFlags, openat};

/// Where Btrfs keeps the place of a log that was not brought in: a number that is 0 without one.
const BTRFS_LOG: u64 = 0x1_0000 + 96;
const SECTOR: usize = 512;
/// The numbers of two files of NTFS itself.
const NTFS_LOG: u64 = 2;
const NTFS_VOLUME: u64 = 3;
/// The kinds of two parts of such a file.
const VOLUME_STATE: u32 = 0x70;
const CONTENT: u32 = 0x80;
/// The two first pages of the log of NTFS say the same, and the newer one counts.
const LOG_PAGE: u64 = 4096;

/// Whether the drive was in use when it went away. One that cannot be read counts.
pub(super) fn is_unclean(format: &str, device: &str, top: &OwnedFd) -> bool {
    let read = File::open(device).and_then(|device| match format {
        "ext2" | "ext3" | "ext4" => ext(&device),
        "btrfs" => Ok(number(&bytes(&device, BTRFS_LOG, 8)?, 0, 8)? != 0),
        "vfat" => fat(&device),
        "exfat" => Ok(number(&bytes(&device, 0, SECTOR)?, 106, 2)? & 2 != 0),
        "ntfs" => Ok(ntfs(&device)? || sleeps(top)?),
        // XFS always has a log, and the kernel looks at it.
        _ => Ok(false),
    });
    read.unwrap_or(true)
}

fn bytes(device: &File, at: u64, count: usize) -> io::Result<Vec<u8>> {
    let mut bytes = vec![0; count];
    device.read_exact_at(&mut bytes, at)?;
    Ok(bytes)
}

fn strange() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

/// The number in the `count` bytes at `at`, with the lowest byte first.
fn number(bytes: &[u8], at: usize, count: usize) -> io::Result<u64> {
    let end = at.checked_add(count).ok_or_else(strange)?;
    let part = bytes.get(at..end).ok_or_else(strange)?;
    Ok(part
        .iter()
        .rev()
        .fold(0, |sum, byte| sum << 8 | u64::from(*byte)))
}

fn place(bytes: &[u8], at: usize, count: usize) -> io::Result<usize> {
    usize::try_from(number(bytes, at, count)?).map_err(|_| strange())
}

/// Without a log, the kernel takes this mark away while the drive is in use.
fn ext(device: &File) -> io::Result<bool> {
    Ok(number(&bytes(device, 1024, 64)?, 58, 2)? & 1 == 0)
}

/// Linux sets a mark at the start of the drive. Windows and macOS take one away in the table of the
/// files.
fn fat(device: &File) -> io::Result<bool> {
    let start = bytes(device, 0, SECTOR)?;
    let table = number(&start, 11, 2)? * number(&start, 14, 2)?;
    let is_small = number(&start, 22, 2)? != 0;
    let mark = if is_small { 0x25 } else { 0x41 };
    let closed = if !is_small {
        number(&bytes(device, table + 4, 4)?, 0, 4)? & 0x0800_0000 != 0
    } else if start.get(0x36..0x3b) == Some(b"FAT16") {
        number(&bytes(device, table + 2, 2)?, 0, 2)? & 0x8000 != 0
    } else {
        // FAT12 has no room for it.
        true
    };
    Ok(number(&start, mark, 1)? & 1 != 0 || !closed)
}

fn ntfs(device: &File) -> io::Result<bool> {
    let start = bytes(device, 0, SECTOR)?;
    let cluster = cluster(&start)?;
    let state = ntfs_file(device, &start, NTFS_VOLUME)?;
    let state = part(&state, VOLUME_STATE)?;
    if number(state, place(state, 20, 2)? + 10, 2)? & 1 != 0 {
        return Ok(true);
    }
    let log = ntfs_file(device, &start, NTFS_LOG)?;
    let log = part(&log, CONTENT)?;
    // Its content is not in the file itself. The list of its places starts with the two lengths of
    // the first entry: how many clusters, and where.
    let list = place(log, 32, 2)?;
    let lengths = place(log, list, 1)?;
    let (count, first) = (lengths & 15, lengths >> 4);
    if number(log, 8, 1)? != 1 || !(1..=8).contains(&first) {
        return Err(strange());
    }
    let at = number(log, list + 1 + count, first)?;
    log_is_open(device, at.checked_mul(cluster).ok_or_else(strange)?)
}

/// The bytes of one cluster. A large one is written as a power of two.
fn cluster(start: &[u8]) -> io::Result<u64> {
    let sectors = match number(start, 13, 1)? {
        count @ 1..=128 => count,
        power @ 244..=255 => 1 << (256 - power),
        _ => return Err(strange()),
    };
    Ok(sectors * number(start, 11, 2)?)
}

/// A file of NTFS itself: its description, not its content.
fn ntfs_file(device: &File, start: &[u8], index: u64) -> io::Result<Vec<u8>> {
    let cluster = cluster(start)?;
    let size = match number(start, 64, 1)? {
        clusters @ 1..=127 => clusters * cluster,
        power @ 240..=247 => 1 << (256 - power),
        _ => return Err(strange()),
    };
    let first = number(start, 48, 8)?.checked_mul(cluster);
    let at = first.and_then(|first| first.checked_add(index * size));
    let size = usize::try_from(size).ok().filter(|size| *size <= 1 << 16);
    let mut file = bytes(device, at.ok_or_else(strange)?, size.ok_or_else(strange)?)?;
    if !file.starts_with(b"FILE") {
        return Err(strange());
    }
    // The last two bytes of each sector are kept at another place.
    let kept = place(&file, 4, 2)?;
    for sector in 1..place(&file, 6, 2)? {
        let from = kept + 2 * sector;
        let true_bytes = file.get(from..from + 2).ok_or_else(strange)?.to_vec();
        let end = sector * SECTOR;
        let spot = file.get_mut(end - 2..end).ok_or_else(strange)?;
        spot.copy_from_slice(&true_bytes);
    }
    Ok(file)
}

fn part(file: &[u8], kind: u32) -> io::Result<&[u8]> {
    let mut at = place(file, 20, 2)?;
    loop {
        let found = number(file, at, 4)?;
        let size = place(file, at + 4, 4)?;
        // The end is a kind of its own, and the kinds are in order.
        if size == 0 || found > u64::from(kind) {
            return Err(strange());
        }
        if found == u64::from(kind) {
            return file.get(at..at + size).ok_or_else(strange);
        }
        at += size;
    }
}

/// Whether Windows had the drive open: its log then has a user and no mark that all is written.
fn log_is_open(device: &File, at: u64) -> io::Result<bool> {
    let mut newest = None;
    for page in [at, at.saturating_add(LOG_PAGE)] {
        let page = bytes(device, page, SECTOR)?;
        if page.starts_with(b"RSTR") || page.starts_with(b"CHKD") {
            let state = place(&page, 24, 2)?;
            let no_user = number(&page, state + 12, 2)? == 0xffff;
            let is_written = number(&page, state + 14, 2)? & 2 != 0;
            newest = newest.max(Some((number(&page, state, 8)?, !no_user && !is_written)));
        } else if !page.starts_with(&[0xff; 4]) {
            return Err(strange());
        }
    }
    // Linux empties the log: then all is written.
    Ok(newest.is_some_and(|(_, is_open)| is_open))
}

/// Whether Windows only sleeps, as after each normal shutdown with its fast start. It has files in
/// its memory then.
fn sleeps(top: impl AsFd) -> io::Result<bool> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = match openat(top, "hiberfil.sys", flags, Mode::empty()) {
        Err(rustix::io::Errno::NOENT) => return Ok(false),
        other => File::from(other?),
    };
    let mut start = Vec::new();
    file.take(4).read_to_end(&mut start)?;
    Ok(start.eq_ignore_ascii_case(b"hibr"))
}

#[cfg(test)]
mod tests;
