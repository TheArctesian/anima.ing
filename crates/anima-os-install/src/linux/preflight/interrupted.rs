//! Only the GPT name changes. The boot loader and installed system use the
//! filesystem labels `ANIMA_EFI` and `ANIMA_OS` throughout installation.
use super::super::{
    Error, Result, command,
    disks::{self, Disk},
    hold::Hold,
};

pub const PENDING: &str = "ANIMA_SETUP";
const CHANGED: Error = Error::Refused(
    "The installation partitions changed. Restart from the USB and review the target again.",
);

pub fn detected(disk: &Disk) -> bool {
    let mut efi = false;
    let mut system = false;
    for part in disk.children().iter().filter(|part| part.kind == "part") {
        if part.partlabel.as_deref() == Some(PENDING) {
            return true;
        }
        efi |= part.label.as_deref() == Some("ANIMA_EFI");
        system |= part.label.as_deref() == Some("ANIMA_OS");
    }
    // Older installers did not mark unfinished work. A single surviving
    // label is a clue for review, never authority to resume or erase.
    efi != system
}

#[derive(PartialEq, Eq)]
pub struct Pending {
    efi: String,
    system: String,
}

fn filesystem(disk: &Disk, number: u32, label: &str, name: &str) -> Result<String> {
    let part = disk
        .children()
        .iter()
        .find(|part| {
            part.kind == "part"
                && part.partn == Some(number)
                && part.label.as_deref() == Some(label)
                && part.partlabel.as_deref() == Some(name)
        })
        .ok_or(CHANGED)?;
    part.uuid.clone().filter(|id| !id.is_empty()).ok_or(CHANGED)
}

fn identify(disk: &Disk) -> Result<Pending> {
    if disk.children.len() != 2 {
        return Err(CHANGED);
    }
    Ok(Pending {
        efi: filesystem(disk, 1, "ANIMA_EFI", PENDING)?,
        system: filesystem(disk, 2, "ANIMA_OS", "Anima")?,
    })
}

impl Pending {
    pub fn read(selected: &Disk) -> Result<Self> {
        identify(disks::validate(selected, &disks::scan()?, true)?)
    }

    pub fn finish(self, selected: &Disk) -> Result<()> {
        let hold = Hold::open(selected, false)?;
        if Self::read(selected)? != self {
            return Err(CHANGED);
        }
        hold.verify()?;
        command::run("parted", &["--script", &selected.path, "name", "1", "ESP"])?;
        command::run("udevadm", &["settle"])?;
        command::run("sync", &[])?;
        hold.verify()
    }
}

#[cfg(test)]
mod tests {
    use super::{Disk, PENDING, detected, identify};
    use serde_json::json;

    fn fixture() -> Disk {
        serde_json::from_value(json!({"path":"/dev/vda","type":"disk","children":[
            {"path":"/dev/vda1","type":"part","partn":1,"partlabel":PENDING,"label":"ANIMA_EFI","uuid":"esp"},
            {"path":"/dev/vda2","type":"part","partn":2,"partlabel":"Anima","label":"ANIMA_OS","uuid":"os"}
        ]})).expect("installer disk")
    }

    #[test]
    fn interruption_before_and_after_formatting_needs_review() {
        let mut disk = fixture();
        assert!(detected(&disk));
        disk.children[0].partlabel = Some("ESP".into());
        assert!(!detected(&disk));
        disk.children[1].label = None;
        assert!(detected(&disk));
        disk.children[0].label = None;
        assert!(!detected(&disk));
        disk.children[0].partlabel = Some(PENDING.into());
        assert!(detected(&disk));
        assert!(identify(&disk).is_err());
    }

    #[test]
    fn a_reformatted_partition_cannot_finish_an_earlier_installation() {
        let mut disk = fixture();
        let expected = identify(&disk).expect("pending installation");
        disk.children[1].uuid = Some("replacement".into());
        assert!(identify(&disk).expect("other installation") != expected);
        disk.children[0].partlabel = Some("ESP".into());
        assert!(identify(&disk).is_err());
    }
}
