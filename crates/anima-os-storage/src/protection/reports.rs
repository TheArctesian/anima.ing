//! Read what the `btrfs` program prints. No I/O here. A report that does not say what it should is
//! `None`, never a good result.
#[cfg(test)]
mod tests;

use uuid::Uuid;

/// One line of `btrfs filesystem show --raw`. Number 0 is the target of a replace at work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub devid: u64,
    pub bytes: u64,
    /// Absent when the program could not open the device.
    pub path: Option<String>,
}

/// The filesystem and the members that it expects.
pub fn listing(text: &str) -> Option<(Uuid, Vec<Listed>)> {
    let (_, rest) = text.split_once(" uuid: ")?;
    let uuid = Uuid::parse_str(rest.split_whitespace().next()?).ok()?;
    let members = text
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("devid "))
        .map(listed)
        .collect::<Option<Vec<_>>>()?;
    (!members.is_empty()).then_some((uuid, members))
}

/// `devid    2 size 1000 used 10 path /dev/vdb2`, with ` MISSING` at the end for a missing one.
fn listed(line: &str) -> Option<Listed> {
    let (numbers, path) = line.split_once(" path")?;
    let mut words = numbers.split_whitespace();
    let devid = words.nth(1)?.parse().ok()?;
    let bytes = words.nth(1)?.parse().ok()?;
    let path = path.trim();
    let there = path.starts_with("/dev/") && !path.ends_with("MISSING");
    Some(Listed {
        devid,
        bytes,
        path: there.then(|| path.to_owned()),
    })
}

/// The line `generation    1600` of `btrfs inspect-internal dump-super`.
pub fn generation(text: &str) -> Option<u64> {
    text.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        (words.next() == Some("generation")).then(|| words.next()?.parse().ok())?
    })
}

/// How the blocks are kept, from `btrfs filesystem usage -b`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunks {
    /// Stored bytes, each counted once however many copies it has.
    pub used: u64,
    /// Every chunk has its two copies on two drives.
    pub mirrored: bool,
}

pub fn chunks(text: &str) -> Option<Chunks> {
    let groups = text
        .lines()
        .filter_map(|line| line.split_once(": Size:"))
        .map(|(name, sizes)| {
            let (_, profile) = name.trim().split_once(',')?;
            let (_, used) = sizes.split_once("Used:")?;
            let used = used.split([' ', ',', '(']).next()?.parse::<u64>().ok()?;
            Some((profile, used))
        })
        .collect::<Option<Vec<_>>>()?;
    if groups.is_empty() {
        return None;
    }
    Some(Chunks {
        used: groups.iter().map(|(_, used)| used).sum(),
        mirrored: groups.iter().all(|(profile, _)| *profile == "RAID1"),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Balance {
    None,
    /// At work, with the percentage that is done.
    Running(u8),
    Paused,
}

/// `btrfs balance status` also ends with 1 when it found a balance, so only its text counts.
pub fn balance(text: &str) -> Option<Balance> {
    let first = text.lines().next()?;
    if first.starts_with("No balance found") {
        return Some(Balance::None);
    }
    if !first.starts_with("Balance on ") {
        return None;
    }
    if first.contains("is paused") {
        return Some(Balance::Paused);
    }
    let left = text
        .split_once("% left")
        .and_then(|(before, _)| before.split_whitespace().last())
        .and_then(whole);
    first
        .contains("is running")
        .then(|| Balance::Running(100 - left.unwrap_or(100)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Replace {
    Never,
    Running(u8),
    Finished,
    Cancelled,
    /// Stopped with its place kept, because a drive of it was not there at the mount.
    Suspended,
}

/// `btrfs replace status -1`. A finished or cancelled one can be an old one.
pub fn replace(text: &str) -> Option<Replace> {
    let text = text.trim();
    if text.starts_with("Never started") {
        Some(Replace::Never)
    } else if text.contains("canceled on") {
        Some(Replace::Cancelled)
    } else if text.contains("suspended on") {
        Some(Replace::Suspended)
    } else if text.contains("finished on") {
        Some(Replace::Finished)
    } else {
        let (done, _) = text.split_once("% done")?;
        Some(Replace::Running(whole(done.split_whitespace().last()?)?))
    }
}

/// What a whole scrub found, from `btrfs scrub start -B -R`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scrubbed {
    pub corrected: u64,
    pub uncorrectable: u64,
}

pub fn scrubbed(text: &str) -> Option<Scrubbed> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.trim().strip_prefix(name)?.strip_prefix(':'))
            .map(str::trim)
    };
    let count = |name: &str| field(name)?.parse::<u64>().ok();
    if field("Status")? != "finished" {
        return None;
    }
    Some(Scrubbed {
        // The next write replaces a damaged superblock, and scrub does not count it as corrected.
        corrected: count("corrected_errors")?.saturating_add(count("super_errors")?),
        uncorrectable: count("uncorrectable_errors")?,
    })
}

/// How far a scrub is, from `btrfs scrub status`, or `None` while none runs.
pub fn scrub_progress(text: &str) -> Option<u8> {
    let running = text
        .lines()
        .any(|line| line.starts_with("Status:") && line.ends_with("running"));
    let (before, _) = text.split_once("%)")?;
    running.then(|| whole(before.rsplit('(').next()?))?
}

/// The whole part of a percentage such as `41.7`.
fn whole(percent: &str) -> Option<u8> {
    let whole = percent.trim_end_matches('%').split('.').next()?;
    whole.parse::<u8>().ok().filter(|percent| *percent <= 100)
}
