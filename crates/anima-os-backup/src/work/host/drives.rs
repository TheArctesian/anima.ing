//! The USB drives in the answer of `lsblk`.
use serde::Deserialize;

/// The formats that the server can write.
pub(super) const FORMATS: [&str; 5] = ["ext4", "btrfs", "xfs", "exfat", "vfat"];
/// The small start partition that a Mac or a PC puts on a drive.
const START_PARTITION: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";

/// One file system on a USB drive, or a drive with none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundDrive {
    pub file_system: Option<String>,
    pub model: Option<String>,
    pub label: Option<String>,
    pub format: Option<String>,
    pub size_bytes: u64,
    /// The server uses the drive already, for itself or for data.
    pub in_use: bool,
}

impl FoundDrive {
    #[must_use]
    pub fn can_be_written(&self) -> bool {
        let known = |format: &str| FORMATS.contains(&format);
        self.file_system.is_some() && self.format.as_deref().is_some_and(known)
    }
}

#[derive(Deserialize)]
struct Listed {
    blockdevices: Vec<Block>,
}

#[derive(Deserialize)]
struct Block {
    #[serde(default)]
    tran: Option<String>,
    #[serde(rename = "type")]
    kind: String,
    model: Option<String>,
    size: u64,
    fstype: Option<String>,
    label: Option<String>,
    uuid: Option<String>,
    parttype: Option<String>,
    #[serde(default)]
    mountpoints: Vec<Option<String>>,
    #[serde(default)]
    children: Vec<Self>,
}

impl Block {
    fn all(&self) -> Vec<&Self> {
        let below = self.children.iter().flat_map(Self::all);
        std::iter::once(self).chain(below).collect()
    }

    fn mounted(&self) -> bool {
        self.mountpoints.iter().any(Option::is_some)
    }
}

/// `None` when this is not the answer of `lsblk`.
pub(super) fn read(answer: &[u8]) -> Option<Vec<FoundDrive>> {
    let listed: Listed = serde_json::from_slice(answer).ok()?;
    let all: Vec<&Block> = listed.blockdevices.iter().flat_map(Block::all).collect();
    // A file system over several drives shows its mount at one of them only.
    let used = |uuid: &str| {
        let same = all
            .iter()
            .filter(|block| block.uuid.as_deref() == Some(uuid));
        same.clone().count() > 1 || same.clone().any(|block| block.mounted())
    };
    let usb = |disk: &&Block| disk.kind == "disk" && disk.tran.as_deref() == Some("usb");
    let mut found = Vec::new();
    for disk in listed
        .blockdevices
        .iter()
        .filter(usb)
        .filter(|disk| disk.size > 0)
    {
        let parts = disk.all();
        let mounted = parts.iter().any(|part| part.mounted());
        let drive = |part: &Block| FoundDrive {
            file_system: part.uuid.clone(),
            model: disk.model.as_deref().map(|model| model.trim().to_owned()),
            label: part.label.clone(),
            format: part.fstype.clone(),
            size_bytes: part.size,
            in_use: mounted || part.uuid.as_deref().is_some_and(used),
        };
        let before = found.len();
        let holds_files = |part: &&&Block| {
            part.fstype.is_some()
                && part.children.is_empty()
                && part.parttype.as_deref() != Some(START_PARTITION)
        };
        found.extend(parts.iter().filter(holds_files).map(|part| drive(part)));
        if found.len() == before {
            found.push(FoundDrive {
                file_system: None,
                ..drive(disk)
            });
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(blocks: &str) -> Vec<FoundDrive> {
        read(format!(r#"{{"blockdevices":[{blocks}]}}"#).as_bytes()).unwrap()
    }

    fn block(kind: &str, uuid: &str, mount: &str, children: &str) -> String {
        format!(
            r#"{{"type":"{kind}","tran":"usb","model":"Stick ","size":64,"fstype":"ext4",
            "label":null,"uuid":"{uuid}","parttype":null,"mountpoints":[{mount}],"children":[{children}]}}"#
        )
    }

    #[test]
    fn a_free_usb_drive_is_found_by_its_partition() {
        let mac = block("part", "67E3-17ED", "null", "").replace(
            r#""parttype":null"#,
            &format!(r#""parttype":"{START_PARTITION}""#),
        );
        let part = block("part", "aa", "null", "");
        let drives = found(&block("disk", "", "null", &format!("{mac},{part}")));
        assert_eq!(drives.len(), 1);
        assert_eq!(drives[0].file_system.as_deref(), Some("aa"));
        assert_eq!(drives[0].model.as_deref(), Some("Stick"));
        assert!(drives[0].can_be_written() && !drives[0].in_use);
    }

    #[test]
    fn a_drive_that_the_server_uses_is_in_use() {
        let other = block("part", "aa", "null", "");
        let system = block("part", "bb", r#""/persist""#, "");
        let drives = found(&block("disk", "", "null", &format!("{other},{system}")));
        assert!(drives.iter().all(|drive| drive.in_use), "{drives:?}");

        let internal = block("disk", "cc", r#""/persist""#, "").replace("usb", "sata");
        let member = block("disk", "cc", "null", "");
        let drives = found(&format!("{internal},{member}"));
        assert_eq!(drives.len(), 1, "an internal drive is never offered");
        assert!(drives[0].in_use, "a second drive of the system disk");
    }

    #[test]
    fn a_drive_with_no_file_system_is_shown_and_cannot_be_written() {
        let blank = block("disk", "", "null", "").replace(r#""ext4""#, "null");
        let drives = found(&blank);
        assert_eq!(drives.len(), 1);
        assert!(!drives[0].can_be_written());
        let windows = found(&block("disk", "aa", "null", "").replace("ext4", "ntfs"));
        assert!(!windows[0].can_be_written());
    }
}
