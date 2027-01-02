//! The clues that an installation on a disk did not finish. The boot loader and the installed
//! system use the filesystem labels `ANIMA_EFI` and `ANIMA_OS`; only the GPT name changes.
use crate::disks::Disk;

pub const PENDING: &str = "ANIMA_SETUP";

/// The disk looks like a target that an installation left half done.
#[must_use]
pub fn detected(disk: &Disk) -> bool {
    let mut efi = false;
    let mut system = false;
    for part in disk.children().iter().filter(|part| part.kind == "part") {
        if part.partlabel.as_deref() == Some(PENDING) {
            return true;
        }
        // The second of two mirrored drives.
        efi |= matches!(part.label.as_deref(), Some("ANIMA_EFI" | "ANIMA_EFI2"));
        system |= part.label.as_deref() == Some("ANIMA_OS");
    }
    // Older installers did not mark unfinished work. A single surviving
    // label is a clue for review, never authority to resume or erase.
    efi != system
}

#[cfg(test)]
mod tests {
    use super::{Disk, PENDING, detected};
    use serde_json::json;

    #[test]
    fn interruption_before_and_after_formatting_needs_review() {
        let mut disk: Disk = serde_json::from_value(json!({"path":"/dev/vda","type":"disk","children":[
            {"path":"/dev/vda1","type":"part","partn":1,"partlabel":PENDING,"label":"ANIMA_EFI","uuid":"esp"},
            {"path":"/dev/vda2","type":"part","partn":2,"partlabel":"Anima","label":"ANIMA_OS","uuid":"os"}
        ]})).expect("installer disk");
        assert!(detected(&disk));
        disk.children[0].partlabel = Some("ESP".into());
        assert!(!detected(&disk));
        disk.children[0].label = Some("ANIMA_EFI2".into());
        assert!(
            !detected(&disk),
            "the second of two mirrored drives is complete"
        );
        disk.children[1].label = None;
        assert!(detected(&disk));
        disk.children[0].label = None;
        assert!(!detected(&disk));
        disk.children[0].partlabel = Some(PENDING.into());
        assert!(detected(&disk));
    }
}
