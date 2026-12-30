//! Which drive holds a folder. An unplugged drive leaves its empty folder behind on the system
//! disk, so a path alone does not say where copies go.
use std::{
    fs,
    os::unix::ffi::OsStringExt as _,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::failure::Failure;

/// What stays the same when a drive or a share is mounted again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriveId {
    FileSystem(String),
    Share(String),
}

/// The drive on which a folder must be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Drive {
    Named(DriveId),
    /// The person chose the system disk, or a folder that is not a drive, on purpose.
    AnyOnPurpose,
}

/// Where the system lists its mounts and the identifiers of its file systems.
#[derive(Debug, Clone)]
pub struct Mounts {
    pub table: PathBuf,
    pub by_uuid: PathBuf,
}

impl Default for Mounts {
    fn default() -> Self {
        Self {
            table: "/proc/self/mountinfo".into(),
            by_uuid: "/dev/disk/by-uuid".into(),
        }
    }
}

struct Mount {
    point: PathBuf,
    kind: String,
    source: String,
}

impl Mounts {
    /// The drive of `folder`, which must not be the drive of `system`.
    pub(crate) fn drive(&self, folder: &Path, system: &Path) -> Result<DriveId, Failure> {
        const UNKNOWN: Failure = Failure::refused("The drive of this folder cannot be recognised.");
        let table = fs::read_to_string(&self.table)
            .map_err(|_| Failure::internal("The list of drives cannot be read."))?;
        let mounts: Vec<Mount> = table.lines().filter_map(mount).collect();
        let found = holder(&mounts, folder).ok_or(UNKNOWN)?;
        // Each subvolume of the system disk is a mount of its own, but all have one source.
        if holder(&mounts, system).ok_or(UNKNOWN)?.source == found.source {
            return Err(Failure::refused("This folder is on the system disk."));
        }
        if matches!(&*found.kind, "nfs" | "nfs4" | "cifs" | "smb3") {
            return Ok(DriveId::Share(found.source.clone()));
        }
        self.uuid(Path::new(&found.source))
            .map(DriveId::FileSystem)
            .ok_or(UNKNOWN)
    }

    fn uuid(&self, source: &Path) -> Option<String> {
        let device = source.canonicalize().ok()?;
        fs::read_dir(&self.by_uuid)
            .ok()?
            .filter_map(Result::ok)
            .find(|link| link.path().canonicalize().is_ok_and(|to| to == device))
            .and_then(|link| link.file_name().into_string().ok())
    }
}

/// The mount that holds the nearest part of `folder` that exists. Of two mounts at one point, the
/// later one is on top.
fn holder<'a>(mounts: &'a [Mount], folder: &Path) -> Option<&'a Mount> {
    let real = folder
        .ancestors()
        .find_map(|part| part.canonicalize().ok())?;
    mounts
        .iter()
        .filter(|mount| real.starts_with(&mount.point))
        .max_by_key(|mount| mount.point.components().count())
}

/// One line of `mountinfo` (proc(5)): the point is the fifth field; the kind and the source
/// follow a lone hyphen, after a number of optional fields that varies.
fn mount(line: &str) -> Option<Mount> {
    let (place, about) = line.split_once(" - ")?;
    let mut about = about.split(' ');
    let kind = about.next()?.to_owned();
    if kind == "autofs" {
        return None;
    }
    Some(Mount {
        point: plain(place.split(' ').nth(4)?),
        kind,
        source: plain(about.next()?).into_os_string().into_string().ok()?,
    })
}

/// The kernel writes a space, a tab, a line end and a backslash as a backslash and three digits.
fn plain(field: &str) -> PathBuf {
    let mut rest = field.as_bytes();
    let mut bytes = Vec::with_capacity(rest.len());
    while let Some((&first, after)) = rest.split_first() {
        let code = after
            .get(..3)
            .filter(|_| first == b'\\')
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 8).ok());
        bytes.push(code.unwrap_or(first));
        rest = if code.is_some() { &after[3..] } else { after };
    }
    std::ffi::OsString::from_vec(bytes).into()
}
