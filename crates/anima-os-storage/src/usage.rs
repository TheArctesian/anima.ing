//! What fills the system filesystem, by kind, and what could not be measured.
mod docker;
#[cfg(test)]
mod tests;

use std::{path::Path, time::Duration};

use serde::{Deserialize, Serialize};

use crate::{
    PERSIST, Result,
    btrfs::{self, Space, Subvolume},
    clock, saved,
};
use docker::Docker;

const LIMIT: Duration = Duration::from_secs(20);

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    schema: u8,
    read_at: String,
    total: u64,
    free: u64,
    kinds: Vec<Share>,
    not_measured: Vec<Gap>,
}

#[derive(Debug, Deserialize, PartialEq, Eq, Serialize)]
struct Share {
    kind: Kind,
    bytes: u64,
    /// Docker reports file sizes, not the compressed size on the drive.
    estimated: bool,
}

/// A kind whose space is inside `other`, and the code of the reason.
#[derive(Debug, Deserialize, PartialEq, Eq, Serialize)]
struct Gap {
    kind: Kind,
    reason: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    Apps,
    AppData,
    Workspaces,
    System,
    Other,
}

/// Measure the system filesystem now. This can take a minute on a busy computer.
///
/// # Errors
/// The caller is not root, or the filesystem does not report its size.
pub fn usage() -> Result<Usage> {
    crate::require_root("Reading space needs local root authority.")?;
    let space = btrfs::space(PERSIST, LIMIT)?;
    let subvolumes = if counts_are_complete() {
        btrfs::subvolumes(PERSIST, LIMIT).map_err(|_| "limits-unreadable")
    } else {
        Err("limits-recounting")
    };
    let docker = docker::read().ok_or("docker-unavailable");
    let (kinds, not_measured) = divide(&space, subvolumes.as_deref().map_err(|why| *why), docker);
    Ok(Usage {
        schema: 1,
        read_at: clock::now(),
        total: space.total,
        free: space.free,
        kinds,
        not_measured,
    })
}

/// Measure now and keep the result for the page.
///
/// # Errors
/// The measurement or the write fails.
pub fn save_usage() -> Result<Usage> {
    let usage = usage()?;
    saved::write(saved::USAGE, &usage)?;
    Ok(usage)
}

/// The last kept measurement.
///
/// # Errors
/// The caller is not root, or the kept file is damaged.
pub fn saved_usage() -> Result<Option<Usage>> {
    crate::require_root("Reading space needs local root authority.")?;
    saved::read(saved::USAGE)
}

/// The kernel marks the counters of the subvolumes while they are wrong, for example during a
/// recount.
fn counts_are_complete() -> bool {
    let Ok(uuid) = btrfs::uuid(PERSIST, LIMIT) else {
        return false;
    };
    let flag = Path::new("/sys/fs/btrfs")
        .join(uuid.to_string())
        .join("qgroups/inconsistent");
    std::fs::read_to_string(flag).is_ok_and(|text| text.trim() == "0")
}

type Measured<T> = std::result::Result<T, &'static str>;

fn divide(
    space: &Space,
    subvolumes: Measured<&[Subvolume]>,
    docker: Measured<Docker>,
) -> (Vec<Share>, Vec<Gap>) {
    let (mut kinds, mut gaps) = (Vec::new(), Vec::new());
    let gap = |kind, reason: &str| Gap {
        kind,
        reason: reason.to_owned(),
    };
    match subvolumes {
        Ok(rows) => {
            kinds.push(Share {
                kind: Kind::System,
                bytes: total(rows, &["@nix", "@root"]),
                estimated: false,
            });
            kinds.push(Share {
                kind: Kind::Workspaces,
                bytes: workspaces(rows),
                estimated: false,
            });
        }
        Err(why) => gaps.extend([Kind::System, Kind::Workspaces].map(|kind| gap(kind, why))),
    }
    // Docker keeps everything in @var, so its estimates may never exceed that subvolume.
    let var = subvolumes.map(|rows| total(rows, &["@var"]));
    match var.and_then(|var| docker.map(|docker| (var, docker))) {
        Ok((var, docker)) => {
            let data = docker.data.min(var);
            kinds.push(Share {
                kind: Kind::Apps,
                bytes: docker.apps.min(var - data),
                estimated: true,
            });
            kinds.push(Share {
                kind: Kind::AppData,
                bytes: data,
                estimated: true,
            });
        }
        Err(why) => gaps.extend([Kind::Apps, Kind::AppData].map(|kind| gap(kind, why))),
    }
    let known: u64 = kinds.iter().map(|share| share.bytes).sum();
    let other = space.total.saturating_sub(space.free).saturating_sub(known);
    kinds.push(Share {
        kind: Kind::Other,
        bytes: other,
        estimated: false,
    });
    (kinds, gaps)
}

fn total(rows: &[Subvolume], paths: &[&str]) -> u64 {
    rows.iter()
        .filter(|row| paths.contains(&row.path.as_str()))
        .map(|row| row.referenced)
        .sum()
}

/// Workspaces start as copies of one image, so only the space of each alone is counted.
fn workspaces(rows: &[Subvolume]) -> u64 {
    const FOLDERS: [&str; 3] = [
        "@persist/anima-workspaces/",
        "@persist/anima-builds/",
        "@persist/anima-source-jobs/",
    ];
    rows.iter()
        .filter(|row| FOLDERS.iter().any(|folder| row.path.starts_with(folder)))
        .map(|row| row.exclusive)
        .sum()
}
