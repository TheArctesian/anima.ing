//! The K1 object of a GPU hardware profile of Anima OS (AOS-051, OD-AOS17 A). The facts are
//! those of `Profile` in the crate `anima-os-hardware`, which a test of that crate compares with
//! `os/profiles/*.nix`.

use anima_os_hardware::Profile;
use async_graphql::Object;

/// The fixed text of each profile: where it applies.
pub const NOTICE: &str = "For Anima OS only. The profile adds the firmware and the drivers of one \
    GPU vendor to the system of an Anima OS computer; a change of profiles is a change of the \
    system on that computer.";

/// One profile of `os/profiles/` (K1 `HardwareProfile`).
pub struct HardwareProfile(pub Profile);

/// Each profile, in the order of `os/profiles/default.nix`.
#[must_use]
pub fn hardware_profiles() -> Vec<HardwareProfile> {
    Profile::ALL.into_iter().map(HardwareProfile).collect()
}

/// The PCI vendor identifier as `0x` and four lower-case hexadecimal digits.
#[must_use]
pub fn pci_vendor(profile: Profile) -> String {
    format!("{:#06x}", profile.vendor())
}

#[Object(name = "HardwareProfile")]
impl HardwareProfile {
    /// The name of the profile in `os/profiles/`: `amd`, `intel` or `nvidia`.
    async fn name(&self) -> &'static str {
        self.0.name()
    }

    /// The name of the GPU vendor, for a person.
    async fn vendor(&self) -> &'static str {
        self.0.vendor_name()
    }

    /// The PCI vendor identifier of the GPUs of the profile (`0x1002`).
    async fn pci_vendor(&self) -> String {
        pci_vendor(self.0)
    }

    /// The folders of `linux-firmware` that the module installs.
    async fn firmware(&self) -> &'static [&'static str] {
        self.0.firmware()
    }

    /// The packages that the module adds to the graphics stack of the base image.
    async fn graphics_packages(&self) -> &'static [&'static str] {
        self.0.graphics_packages()
    }

    /// True: each listed profile is a module of `os/profiles/`, which Anima reviews (R-697 (b)).
    async fn reviewed(&self) -> bool {
        true
    }

    /// The fixed text that says that the profile is for Anima OS only.
    async fn notice(&self) -> &'static str {
        NOTICE
    }
}
