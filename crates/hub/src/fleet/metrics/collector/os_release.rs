//! Distribution identification from os-release and known appliance markers (DEV-016).

use crate::fleet::devices::Distribution;

pub(in crate::fleet::metrics) fn distribution(os_release: &[u8]) -> Option<Distribution> {
    let id = field(os_release, b"ID=")?;
    let edition = match (id, field(os_release, b"VARIANT_ID=")) {
        ("fedora", Some("silverblue")) => "fedora-silverblue",
        ("fedora", Some("kinoite")) => "fedora-kinoite",
        ("fedora", Some("coreos")) => "fedora-coreos",
        _ => id,
    };
    Distribution::new(edition)
}

fn field<'a>(os_release: &'a [u8], key: &[u8]) -> Option<&'a str> {
    let value = os_release
        .split(|byte| *byte == b'\n')
        .filter_map(|line| line.trim_ascii().strip_prefix(key))
        .next_back()?;
    std::str::from_utf8(value).ok().map(unquoted)
}

fn unquoted(value: &str) -> &str {
    ['"', '\'']
        .into_iter()
        .find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote))
        .unwrap_or(value)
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
