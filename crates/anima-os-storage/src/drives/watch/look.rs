//! Read the members of the system filesystem from `/sys/fs/btrfs`.
use std::{collections::BTreeMap, fs, path::Path};

use uuid::Uuid;

use super::{Look, Member};
use crate::PERSIST;

const FILESYSTEMS: &str = "/sys/fs/btrfs";

/// The filesystem that is mounted for the saved state of this computer.
pub fn system() -> Option<Uuid> {
    let mounts = fs::read_to_string("/proc/self/mountinfo").ok()?;
    let device = fs::canonicalize(source(&mounts, PERSIST)?).ok()?;
    let name = device.file_name()?;
    fs::read_dir(FILESYSTEMS).ok()?.find_map(|entry| {
        let entry = entry.ok()?;
        let uuid = Uuid::parse_str(entry.file_name().to_str()?).ok()?;
        let member = entry.path().join("devices").join(name);
        member.symlink_metadata().is_ok().then_some(uuid)
    })
}

/// The device of the last mount at this path that is Btrfs.
pub fn source<'a>(mounts: &'a str, path: &str) -> Option<&'a str> {
    mounts.lines().rev().find_map(|line| {
        let (place, kind) = line.split_once(" - ")?;
        let mut kind = kind.split(' ');
        (place.split(' ').nth(4) == Some(path) && kind.next() == Some("btrfs"))
            .then(|| kind.next())?
    })
}

/// `None` when the kernel does not say all of it, which is no news.
pub fn read(filesystem: Uuid) -> Option<Look> {
    at(&Path::new(FILESYSTEMS).join(filesystem.to_string()))
}

pub fn at(folder: &Path) -> Option<Look> {
    let mut members = BTreeMap::new();
    for entry in fs::read_dir(folder.join("devinfo")).ok()? {
        let entry = entry.ok()?;
        let number = entry.file_name().to_str()?.parse().ok()?;
        members.insert(number, member(&entry.path())?);
    }
    // A link to a drive that is gone leads nowhere.
    let links = fs::read_dir(folder.join("devices")).ok()?;
    let connected = links.flatten().filter(|link| link.path().exists()).count();
    Some(Look { members, connected })
}

fn member(folder: &Path) -> Option<Member> {
    let text = |name: &str| fs::read_to_string(folder.join(name)).ok();
    let missing = text("missing")?;
    let writeable = text("writeable")?;
    Some(Member {
        works: missing.trim() == "0" && writeable.trim() == "1",
        errors: errors(&text("error_stats")?),
    })
}

/// The sum of lines such as `write_errs 3`. A missing member has a text with no numbers.
pub fn errors(text: &str) -> u64 {
    text.lines()
        .filter_map(|line| line.split_whitespace().nth(1)?.parse::<u64>().ok())
        .fold(0, u64::saturating_add)
}
