//! Distribution identification from os-release and known appliance markers (DEV-016).

use daemon_core::inventory::os_release_distribution;

use crate::fleet::devices::Distribution;

pub(in crate::fleet::metrics) fn distribution(os_release: &[u8]) -> Option<Distribution> {
    os_release_distribution(os_release).and_then(Distribution::new)
}

/// Files specific to an appliance whose base distribution may still own os-release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Appliance {
    Proxmox,
    TrueNas,
    Unraid,
}

impl Appliance {
    pub(crate) const ALL: [Self; 3] = [Self::Proxmox, Self::TrueNas, Self::Unraid];

    pub(crate) const fn marker(self) -> &'static str {
        match self {
            Self::Proxmox => "/usr/bin/pveversion",
            Self::TrueNas => "/usr/lib/systemd/system/middlewared.service",
            Self::Unraid => "/etc/unraid-version",
        }
    }

    pub(crate) fn applies_to(self, distribution: Option<&Distribution>) -> bool {
        matches!(
            (self, distribution.map(Distribution::as_str)),
            (Self::Proxmox | Self::TrueNas, Some("debian"))
                | (Self::Unraid, None | Some("slackware"))
        )
    }

    pub(crate) fn distribution(self) -> Option<Distribution> {
        Distribution::new(match self {
            Self::Proxmox => "proxmox",
            Self::TrueNas => "truenas",
            Self::Unraid => "unraid",
        })
    }
}
