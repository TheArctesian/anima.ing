//! What an application needs of a machine (HOST-058), and whether the licence of its upstream
//! project lets Anima.ing run it for a fee (HOST-059).

use serde::Deserialize;

/// Whether the application uses a graphics processor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gpu {
    #[default]
    None,
    /// It runs without one, and faster with one.
    Optional,
    /// It does not run without one.
    Required,
}

/// The least that a machine gives the application.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Needs {
    /// System memory, in MiB.
    pub memory_mib: u32,
    /// Free disk, in GiB; absent when the upstream project names none.
    pub disk_gib: Option<u32>,
    #[serde(default)]
    pub gpu: Gpu,
    /// Video memory, in MiB; only for an application that uses a graphics processor.
    pub gpu_memory_mib: Option<u32>,
}

impl Needs {
    /// No value is zero, and video memory is named only with a graphics processor.
    #[must_use]
    pub fn is_described(&self) -> bool {
        self.memory_mib > 0
            && self.disk_gib.is_none_or(|gib| gib > 0)
            && match self.gpu_memory_mib {
                None => true,
                Some(mib) => mib > 0 && self.gpu != Gpu::None,
            }
    }
}

/// The licence of the upstream project, as a person read it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaidHosting {
    /// The SPDX identifier of the licence, or its own name.
    pub license: String,
    /// The licence lets Anima.ing run the application for a fee (Anima Cloud).
    pub allowed: bool,
    /// A condition in words, for example to keep the branding of the project.
    pub note: Option<String>,
    /// The day of the read of the licence file, `YYYY-MM-DD`.
    pub read: String,
}

impl PaidHosting {
    /// The licence and a given note are not empty.
    #[must_use]
    pub fn is_described(&self) -> bool {
        !self.license.trim().is_empty()
            && self
                .note
                .as_deref()
                .is_none_or(|note| !note.trim().is_empty())
    }
}
