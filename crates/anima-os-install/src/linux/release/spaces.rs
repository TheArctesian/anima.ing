//! The Windows SDK assigns both protective and data partition types to
//! Storage Spaces. A single visible partition cannot establish pool membership.
use super::Disk;

// PARTITION_SPACES[_DATA]_GUID in diskguid.h and the MBR equivalents in ntdddisk.h.
const TYPES: [&str; 4] = [
    "e75caf8f-f680-4cee-afa3-b001e56efc2d",
    "e7addcb4-dc34-4539-9a76-ebbd07be6f7e",
    "0xe7",
    "0xd7",
];

pub(super) fn detected(disk: &Disk) -> bool {
    disk.parttype
        .as_deref()
        .is_some_and(|kind| TYPES.iter().any(|id| kind.eq_ignore_ascii_case(id)))
        || disk.children().iter().any(detected)
}

#[cfg(test)]
mod tests {
    use super::{Disk, detected};
    use serde_json::json;

    fn disk(kind: &str) -> Disk {
        serde_json::from_value(json!({
            "type":"disk", "path":"/dev/vda", "size":68_719_476_736_u64,
            "children":[
                {"type":"part","path":"/dev/vda1","fstype":"ntfs"},
                {"type":"part","path":"/dev/vda2","parttype":kind}
            ]
        }))
        .expect("Windows disk fixture")
    }

    #[test]
    fn protective_and_data_members_block_the_entire_disk() {
        for kind in [
            "E75CAF8F-F680-4CEE-AFA3-B001E56EFC2D",
            "e7addcb4-dc34-4539-9a76-ebbd07be6f7e",
            "0xE7",
            "0xd7",
        ] {
            assert!(detected(&disk(kind)), "{kind}");
        }
    }

    #[test]
    fn windows_basic_data_and_arbitrary_labels_are_not_pool_evidence() {
        let mut basic = disk("EBD0A0A2-B9E5-4433-87C0-68B6B72699C7");
        basic.children[1].partlabel = Some("Storage Spaces".into());
        assert!(!detected(&basic));
    }
}
