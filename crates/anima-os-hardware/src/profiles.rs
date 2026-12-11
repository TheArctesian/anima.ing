//! The GPU hardware profiles (AOS-050): the set that the PCI devices need, and how it differs
//! from the set of the installed system.

#[cfg(test)]
mod modules_tests;
#[cfg(test)]
mod tests;

use crate::pci::PciDevice;
use std::{collections::BTreeSet, fmt, str::FromStr};

/// The firmware and drivers of one GPU vendor; `os/profiles/<name>.nix` defines each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Profile {
    Amd,
    Intel,
    Nvidia,
}

impl Profile {
    pub const ALL: [Self; 3] = [Self::Amd, Self::Intel, Self::Nvidia];

    /// The name of the profile in `os/profiles/` and in the name of a set.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Amd => "amd",
            Self::Intel => "intel",
            Self::Nvidia => "nvidia",
        }
    }

    /// The PCI vendor identifier of the GPUs of this profile: its hardware match (AOS-051).
    #[must_use]
    pub const fn vendor(self) -> u16 {
        match self {
            Self::Amd => 0x1002,
            Self::Intel => 0x8086,
            Self::Nvidia => 0x10de,
        }
    }

    /// The name of the GPU vendor as the operator reads it.
    #[must_use]
    pub const fn vendor_name(self) -> &'static str {
        match self {
            Self::Amd => "AMD",
            Self::Intel => "Intel",
            Self::Nvidia => "NVIDIA",
        }
    }

    /// The folders of `linux-firmware` that the module of the profile installs.
    #[must_use]
    pub const fn firmware(self) -> &'static [&'static str] {
        match self {
            Self::Amd => &["amdgpu", "radeon"],
            Self::Intel => &["i915", "xe"],
            Self::Nvidia => &["nvidia"],
        }
    }

    /// The packages that the module of the profile adds to the graphics stack of the base image.
    #[must_use]
    pub const fn graphics_packages(self) -> &'static [&'static str] {
        match self {
            Self::Intel => &["intel-media-driver"],
            Self::Amd | Self::Nvidia => &[],
        }
    }

    fn for_vendor(vendor: u16) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|profile| profile.vendor() == vendor)
    }
}

/// Display controllers that the kernel drives with no firmware: the virtual GPUs of QEMU,
/// virtio, QXL and `VMware`, and the management chips of servers (ASPEED, Matrox).
const NEEDS_NO_PROFILE: [u16; 6] = [0x1234, 0x1af4, 0x1b36, 0x15ad, 0x1a03, 0x102b];

/// A set of profiles. Its name orders the profiles and joins them with `-`; the empty set is `base`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileSet(BTreeSet<Profile>);

impl ProfileSet {
    /// Every profile: the set of the live system and of a system installed before the profiles.
    #[must_use]
    pub fn every() -> Self {
        Self(Profile::ALL.into_iter().collect())
    }

    #[must_use]
    pub fn contains(&self, profile: Profile) -> bool {
        self.0.contains(&profile)
    }

    pub fn profiles(&self) -> impl Iterator<Item = Profile> + '_ {
        self.0.iter().copied()
    }
}

impl FromIterator<Profile> for ProfileSet {
    fn from_iter<T: IntoIterator<Item = Profile>>(profiles: T) -> Self {
        Self(profiles.into_iter().collect())
    }
}

impl fmt::Display for ProfileSet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return formatter.write_str("base");
        }
        let names: Vec<_> = self.profiles().map(Profile::name).collect();
        formatter.write_str(&names.join("-"))
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a set of hardware profiles.")]
pub struct UnknownSet(pub String);

impl FromStr for ProfileSet {
    type Err = UnknownSet;

    /// Reads only the name that `Display` writes, so that one set has one name.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let name = text.trim();
        if name == "base" {
            return Ok(Self::default());
        }
        let set: Self = name
            .split('-')
            .map(|part| {
                Profile::ALL
                    .into_iter()
                    .find(|profile| profile.name() == part)
            })
            .collect::<Option<_>>()
            .ok_or_else(|| UnknownSet(name.to_owned()))?;
        if set.to_string() == name {
            Ok(set)
        } else {
            Err(UnknownSet(name.to_owned()))
        }
    }
}

/// What the hardware check found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Detection {
    /// The profiles that the GPUs need.
    pub profiles: ProfileSet,
    /// The vendors of GPUs that no profile supports, in order, each once.
    pub unsupported: Vec<u16>,
}

impl Detection {
    /// The detection as the installer and the start check report it.
    #[must_use]
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "set": self.profiles.to_string(),
            "profiles": self.profiles.profiles().map(Profile::name).collect::<Vec<_>>(),
            "unsupported": self.unsupported.iter().map(|vendor| format!("{vendor:#06x}")).collect::<Vec<_>>(),
        })
    }
}

/// The profiles that the display controllers among `devices` need.
#[must_use]
pub fn detect(devices: &[PciDevice]) -> Detection {
    let mut detection = Detection::default();
    for device in devices.iter().filter(|device| device.is_display()) {
        match Profile::for_vendor(device.vendor) {
            Some(profile) => {
                detection.profiles.0.insert(profile);
            }
            None if NEEDS_NO_PROFILE.contains(&device.vendor) => {}
            None => detection.unsupported.push(device.vendor),
        }
    }
    detection.unsupported.sort_unstable();
    detection.unsupported.dedup();
    detection
}

/// A difference between the installed profiles and the hardware: an OS warning of AOS-048.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// A GPU is present and the installed system has no profile for it.
    Missing(Profile),
    /// The installed system has a profile and no GPU uses it.
    Unused(Profile),
    /// A GPU of this vendor is present and no profile supports it.
    Unsupported(u16),
}

impl Warning {
    /// The stable identifier of the warning.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Missing(_) => "os.hardware.profile-missing",
            Self::Unused(_) => "os.hardware.profile-unused",
            Self::Unsupported(_) => "os.hardware.gpu-unsupported",
        }
    }

    /// The reason in one line.
    #[must_use]
    pub fn reason(self) -> String {
        match self {
            Self::Missing(profile) => format!(
                "A {} GPU is present, and the installed system has no {} profile. Change to the system of this hardware.",
                profile.name(),
                profile.name()
            ),
            Self::Unused(profile) => format!(
                "The installed system has the {} profile, and no {} GPU is present. Change to the smaller system of this hardware.",
                profile.name(),
                profile.name()
            ),
            Self::Unsupported(vendor) => {
                format!("A GPU of PCI vendor {vendor:#06x} is present, and no profile supports it.")
            }
        }
    }
}

/// The warnings for a system that has `installed` on hardware that needs `found`.
#[must_use]
pub fn compare(installed: &ProfileSet, found: &Detection) -> Vec<Warning> {
    let missing = found
        .profiles
        .profiles()
        .filter(|profile| !installed.contains(*profile))
        .map(Warning::Missing);
    let unused = installed
        .profiles()
        .filter(|profile| !found.profiles.contains(*profile))
        .map(Warning::Unused);
    let unsupported = found.unsupported.iter().copied().map(Warning::Unsupported);
    missing.chain(unused).chain(unsupported).collect()
}
