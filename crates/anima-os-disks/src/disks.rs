use crate::{Error, Result, command, health, release};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    os::unix::fs::{FileTypeExt as _, MetadataExt as _},
    path::Path,
    time::Duration,
};

#[derive(Clone, Deserialize, Serialize)]
pub struct Disk {
    pub path: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub size: u64,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub wwn: Option<String>,
    #[serde(default)]
    pub ro: bool,
    #[serde(default)]
    pub rm: bool,
    pub tran: Option<String>,
    #[serde(rename = "maj:min")]
    pub number: Option<String>,
    pub fstype: Option<String>,
    pub uuid: Option<String>,
    pub partlabel: Option<String>,
    pub parttype: Option<String>,
    /// The identities of the partition and of the table that lists it.
    #[serde(default, skip_serializing)]
    pub partuuid: Option<String>,
    #[serde(default, skip_serializing)]
    pub ptuuid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_data_drives: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anima_labels: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub detected: Vec<String>,
    pub label: Option<String>,
    pub partn: Option<u32>,
    #[serde(default)]
    pub mountpoints: Option<Vec<Option<String>>>,
    #[serde(default)]
    pub children: Vec<Self>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eligible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<bool>,
    #[serde(skip)]
    pub stacks: release::Stacks,
    #[serde(skip)]
    pub health: health::Health,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    path: String,
    #[serde(rename = "maj:min")]
    number: Option<String>,
    size: u64,
    model: Option<String>,
    serial: Option<String>,
}

impl Disk {
    #[must_use]
    pub fn identity(&self) -> Identity {
        Identity {
            path: self.path.clone(),
            number: self.number.clone(),
            size: self.size,
            model: self.model.clone(),
            serial: self.serial.clone(),
        }
    }
    #[must_use]
    pub fn children(&self) -> &[Self] {
        &self.children
    }
    #[must_use]
    pub fn mounted(&self) -> bool {
        self.mountpoints.as_ref().is_some_and(|mounts| {
            mounts
                .iter()
                .any(|m| m.as_ref().is_some_and(|m| !m.is_empty()))
        }) || self.children.iter().any(Self::mounted)
    }
    #[must_use]
    pub fn verdict(&self) -> release::Verdict {
        release::verdict(self)
    }
    pub(crate) fn allowed(&self) -> bool {
        !matches!(self.verdict(), release::Verdict::Excluded(_))
    }
    pub(crate) fn installer_medium(&self) -> bool {
        self.label.as_deref() == Some("ANIMA_INSTALL")
            || self.children.iter().any(Self::installer_medium)
    }
    #[must_use]
    pub fn labeled(&self) -> bool {
        matches!(
            self.label.as_deref(),
            Some("ANIMA_OS" | "ANIMA_EFI" | "ANIMA_EFI2")
        ) || self.children.iter().any(Self::labeled)
    }
}

/// Every disk with its health and the old volumes found on it.
///
/// # Errors
/// The disks cannot be listed.
pub fn inventory() -> Result<Vec<Disk>> {
    let mut disks = scan()?;
    for disk in &mut disks {
        disk.anima_labels = disk.labeled().then_some(true);
        disk.health = health::check(disk);
    }
    release::annotate(&mut disks);
    Ok(disks)
}

/// Every disk, without a judgement of it.
///
/// After stopping the reviewed set, inactive signatures remain until each disk is
/// wiped. Never authorize another stop from those partially erased signatures.
///
/// # Errors
/// The disks cannot be listed, or the list is not a bounded tree of whole disks.
pub fn scan() -> Result<Vec<Disk>> {
    listed(&command::capture("lsblk", LISTING)?)
}

/// Every disk, for a reader that must answer within `limit` also when a disk is stuck.
///
/// # Errors
/// The disks cannot be listed in time, or the list is not a bounded tree of whole disks.
pub fn scan_within(limit: Duration) -> Result<Vec<Disk>> {
    match command::observe("lsblk", LISTING, limit)? {
        (0, bytes) => listed(&bytes),
        _ => Err(Error::Command("lsblk")),
    }
}

const LISTING: &[&str] = &[
    "--json",
    "--tree",
    "--bytes",
    "--paths",
    "--output",
    "PATH,TYPE,SIZE,MODEL,SERIAL,WWN,RO,MOUNTPOINTS,LABEL,MAJ:MIN,TRAN,RM,PARTN,FSTYPE,UUID,PARTLABEL,PARTTYPE,PARTUUID,PTUUID",
];

fn listed(bytes: &[u8]) -> Result<Vec<Disk>> {
    #[derive(Deserialize)]
    struct Inventory {
        blockdevices: Vec<Disk>,
    }
    let inventory: Inventory = serde_json::from_slice(bytes)?;
    if inventory.blockdevices.len() > 128 || inventory.blockdevices.iter().any(|d| d.kind == "part")
    {
        return Err(Error::Refused(
            "Disk inventory is not a bounded dependency tree; refusing installation.",
        ));
    }
    Ok(inventory.blockdevices)
}

/// The live disk that matches the reviewed one.
///
/// # Errors
/// The disk changed, became busy, or, with `labels`, another disk has an old installation.
pub fn validate<'a>(selected: &Disk, devices: &'a [Disk], labels: bool) -> Result<&'a Disk> {
    let candidates: Vec<_> = devices.iter().filter(|d| d.path == selected.path).collect();
    // The world-wide name tells apart disks that report no serial.
    if candidates.len() != 1
        || candidates[0].identity() != selected.identity()
        || !candidates[0].allowed()
        || candidates[0].wwn != selected.wwn
    {
        return Err(Error::Refused(
            "Selected disk changed or became busy; review disk selection again.",
        ));
    }
    if labels {
        check_labels(devices, &[selected])?;
    }
    validate_node(selected)?;
    Ok(candidates[0])
}

pub(crate) fn validate_node(selected: &Disk) -> Result<()> {
    let path = Path::new(&selected.path);
    let metadata = fs::symlink_metadata(path)?;
    if !path.is_absolute() || !metadata.file_type().is_block_device() {
        return Err(Error::Refused(
            "Target must be a real whole block device, not a link or file.",
        ));
    }
    let number = format!(
        "{}:{}",
        rustix::fs::major(metadata.rdev()),
        rustix::fs::minor(metadata.rdev())
    );
    if selected.number.as_deref() != Some(number.as_str()) {
        return Err(Error::Refused(
            "Block device identity changed; no further disk writes are allowed.",
        ));
    }
    Ok(())
}

// Before any release, only confirmed disks may carry an old installation.
// By the time we partition the system, all other labels must be gone.
fn check_labels(devices: &[Disk], selected: &[&Disk]) -> Result<()> {
    if devices
        .iter()
        .any(|disk| disk.labeled() && !selected.iter().any(|d| d.path == disk.path))
    {
        return Err(Error::Refused(
            "Another drive has Anima OS labels. Select it for erasure or disconnect it and rescan.",
        ));
    }
    Ok(())
}

pub(crate) fn validate_all<'a>(
    system: &Disk,
    data: &[Disk],
    devices: &'a [Disk],
) -> Result<Vec<&'a Disk>> {
    let mut current = Vec::new();
    let mut seen = HashSet::new();
    for disk in std::iter::once(system).chain(data) {
        if !seen.insert(&disk.path) {
            return Err(Error::Refused(
                "A disk cannot have multiple installation roles.",
            ));
        }
        let live = validate(disk, devices, false)?;
        if live.labeled() && !disk.labeled() {
            return Err(Error::Refused(
                "A previous Anima installation appeared after review. Rescan the drives.",
            ));
        }
        current.push(live);
    }
    check_labels(devices, &current)?;
    Ok(current)
}

/// The paths of the `count` partitions just written to a disk, in order.
///
/// # Errors
/// The disk changed, or its partitions are missing or misnumbered.
pub fn partitions(selected: &Disk, count: usize) -> Result<Vec<String>> {
    for _ in 0..20 {
        let devices = scan()?;
        let device = validate(selected, &devices, false)?;
        let mut parts: Vec<_> = device
            .children
            .iter()
            .filter(|disk| disk.kind == "part")
            .collect();
        if parts.len() == count {
            parts.sort_by_key(|disk| disk.partn);
            for (index, part) in parts.iter().enumerate() {
                if part.partn.and_then(|number| usize::try_from(number).ok()) != Some(index + 1) {
                    return Err(Error::Refused(
                        "The selected partition numbers are invalid.",
                    ));
                }
                validate_node(part)?;
            }
            return Ok(parts.iter().map(|disk| disk.path.clone()).collect());
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    Err(Error::Refused(
        "The newly selected partitions did not appear; installation stopped.",
    ))
}

#[cfg(test)]
mod tests {
    use super::{Disk, check_labels};
    use serde_json::json;

    #[test]
    fn old_install_on_a_data_disk_requires_consent_and_removal_before_system_format() {
        for label in ["ANIMA_EFI", "ANIMA_OS"] {
            let disks = serde_json::from_value::<Vec<Disk>>(json!([
                {"path":"/dev/a","type":"disk"},
                {"path":"/dev/b","type":"disk","children":[
                    {"path":"/dev/b1","type":"part","label":label}
                ]}
            ]))
            .expect("fixture disks");
            assert!(check_labels(&disks, &[&disks[0], &disks[1]]).is_ok());
            assert!(check_labels(&disks, &[&disks[0]]).is_err());
            assert!(check_labels(&disks, &[&disks[1]]).is_ok());
        }
    }
}
