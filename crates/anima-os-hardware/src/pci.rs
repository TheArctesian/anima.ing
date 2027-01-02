//! The PCI devices of this computer, as Linux lists them in sysfs.

use std::{io, path::Path};

/// The sysfs folder that holds one folder for each PCI device.
pub const DEVICES: &str = "/sys/bus/pci/devices";

/// One PCI device: its vendor, its identifier and its 24-bit class code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PciDevice {
    pub vendor: u16,
    pub device: u16,
    pub class: u32,
}

impl PciDevice {
    /// A display controller (base class 0x03): VGA, XGA, 3D or other.
    #[must_use]
    pub const fn is_display(self) -> bool {
        self.class >> 16 == 0x03
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The PCI devices could not be read: {0}")]
    Io(#[from] io::Error),
    #[error("The PCI device {device} has an invalid {field}.")]
    Invalid { device: String, field: &'static str },
}

/// Reads each device under `root`. A computer with no PCI bus has no devices.
///
/// # Errors
/// A device folder that cannot be read, or a vendor or class that is not a hexadecimal number.
pub fn read(root: &Path) -> Result<Vec<PciDevice>, Error> {
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut devices = Vec::new();
    for entry in entries {
        let folder = entry?.path();
        let device = folder
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let short = |field: &'static str| {
            hexadecimal(&folder.join(field))?
                .and_then(|value| u16::try_from(value).ok())
                .ok_or_else(|| Error::Invalid {
                    device: device.clone(),
                    field,
                })
        };
        let (vendor, identifier) = (short("vendor")?, short("device")?);
        let class = hexadecimal(&folder.join("class"))?
            .filter(|value| *value <= 0xff_ffff)
            .ok_or_else(|| Error::Invalid {
                device: device.clone(),
                field: "class",
            })?;
        devices.push(PciDevice {
            vendor,
            device: identifier,
            class,
        });
    }
    Ok(devices)
}

/// The value of a sysfs file such as `0x1002`, or `None` when it is not one.
fn hexadecimal(path: &Path) -> Result<Option<u32>, Error> {
    let text = std::fs::read_to_string(path)?;
    Ok(text
        .trim()
        .strip_prefix("0x")
        .and_then(|digits| u32::from_str_radix(digits, 16).ok()))
}

#[cfg(test)]
mod tests {
    use super::{Error, PciDevice, read};
    use std::fs;

    fn device(root: &std::path::Path, name: &str, vendor: &str, class: &str) {
        let folder = root.join(name);
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("vendor"), vendor).unwrap();
        fs::write(folder.join("device"), "0x744c\n").unwrap();
        fs::write(folder.join("class"), class).unwrap();
    }

    #[test]
    fn reads_the_vendor_and_class_of_each_device() {
        let root = tempfile::tempdir().unwrap();
        device(root.path(), "0000:c1:00.0", "0x1002\n", "0x030000\n");
        let devices = read(root.path()).unwrap();
        assert_eq!(
            devices,
            [PciDevice {
                vendor: 0x1002,
                device: 0x744c,
                class: 0x03_0000
            }]
        );
        assert!(devices[0].is_display());
    }

    #[test]
    fn a_computer_without_a_pci_bus_has_no_devices() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(read(&root.path().join("missing")).unwrap(), []);
    }

    #[test]
    fn refuses_a_vendor_that_is_not_a_number() {
        let root = tempfile::tempdir().unwrap();
        device(root.path(), "0000:00:02.0", "intel\n", "0x030000\n");
        assert!(matches!(
            read(root.path()),
            Err(Error::Invalid {
                field: "vendor",
                ..
            })
        ));
    }
}
