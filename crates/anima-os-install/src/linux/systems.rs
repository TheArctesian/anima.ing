//! The installed system for the GPUs of this computer (AOS-050, OD-AOS14 A).

use super::{Error, Result};
use anima_os_hardware::{Detection, detect, pci};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// The set of hardware profiles that this computer needs, and the system of that set.
pub struct Choice {
    pub detection: Detection,
    pub system: PathBuf,
}

impl Choice {
    pub fn json(&self) -> serde_json::Value {
        let mut value = self.detection.json();
        value["system"] = serde_json::json!(self.system);
        value
    }
}

/// Reads the catalogue of the installation media (set name to system) and the PCI devices.
pub fn choose(catalogue: &Path) -> Result<Choice> {
    let systems: BTreeMap<String, PathBuf> = serde_json::from_slice(&std::fs::read(catalogue)?)?;
    let detection = detect(&pci::read(Path::new(pci::DEVICES))?);
    pick(&systems, detection)
}

fn pick(systems: &BTreeMap<String, PathBuf>, detection: Detection) -> Result<Choice> {
    let system = systems
        .get(&detection.profiles.to_string())
        .cloned()
        .ok_or(Error::Refused(
            "The installation media hold no system for the GPUs of this computer.",
        ))?;
    Ok(Choice { detection, system })
}

#[cfg(test)]
mod tests {
    use super::pick;
    use anima_os_hardware::{detect, pci::PciDevice};
    use std::{collections::BTreeMap, path::PathBuf};

    fn catalogue() -> BTreeMap<String, PathBuf> {
        ["base", "amd", "intel-nvidia"]
            .into_iter()
            .map(|set| (set.to_owned(), PathBuf::from(format!("/nix/store/{set}"))))
            .collect()
    }

    #[test]
    fn picks_the_system_of_the_detected_set() {
        let laptop = [
            PciDevice {
                vendor: 0x8086,
                device: 0,
                class: 0x03_0000,
            },
            PciDevice {
                vendor: 0x10de,
                device: 0,
                class: 0x03_0200,
            },
        ];
        let choice = pick(&catalogue(), detect(&laptop)).unwrap();
        assert_eq!(choice.system, PathBuf::from("/nix/store/intel-nvidia"));
        assert_eq!(choice.json()["set"], "intel-nvidia");
    }

    #[test]
    fn refuses_a_set_that_the_media_do_not_hold() {
        let nvidia = [PciDevice {
            vendor: 0x10de,
            device: 0,
            class: 0x03_0000,
        }];
        assert!(pick(&catalogue(), detect(&nvidia)).is_err());
    }
}
