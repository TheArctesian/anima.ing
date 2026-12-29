//! Only the GPT name changes. The boot loader and installed system use the
//! filesystem labels `ANIMA_EFI` and `ANIMA_OS` throughout installation.
use crate::linux::{Error, Result};
use anima_os_disks::{
    command,
    disks::{self, Disk},
    hold::Hold,
    unfinished::PENDING,
};

const CHANGED: Error = Error::Refused(
    "The installation partitions changed. Restart from the USB and review the target again.",
);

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
        Ok(hold.verify()?)
    }
}

#[cfg(test)]
mod tests {
    use super::{Disk, identify};
    use anima_os_disks::unfinished::PENDING;
    use serde_json::json;

    fn fixture() -> Disk {
        serde_json::from_value(json!({"path":"/dev/vda","type":"disk","children":[
            {"path":"/dev/vda1","type":"part","partn":1,"partlabel":PENDING,"label":"ANIMA_EFI","uuid":"esp"},
            {"path":"/dev/vda2","type":"part","partn":2,"partlabel":"Anima","label":"ANIMA_OS","uuid":"os"}
        ]})).expect("installer disk")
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
