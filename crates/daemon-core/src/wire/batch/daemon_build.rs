//! What a daemon says about its own program in each batch: whether it has a release version,
//! its source commit, its architecture and how its program is replaced (K8 Section 4, R-897,
//! ROL-051).

use serde::{Deserialize, Serialize};

/// The most bytes of an architecture (K8 Section 4).
const MAX_ARCHITECTURE_BYTES: usize = 32;

/// The digits of a source commit (K8 Section 4).
const COMMIT_DIGITS: usize = 40;

/// The `ID` of `/etc/os-release` on Anima OS (`os/modules/branding.nix`).
const ANIMA_OS_ID: &str = "anima";

/// The `daemonBuild` member of a `Batch`. A daemon older than R-897 sends none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonBuild {
    /// True when the program was built with a release version; the batch then has
    /// `daemonVersion`, and when false it has none.
    #[serde(rename = "versionKnown")]
    pub version_known: bool,
    /// The source commit of the build, 40 lower-case hexadecimal digits; absent when the build
    /// did not know it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// The architecture the program was built for (`x86_64`, `aarch64`).
    pub architecture: String,
    pub updater: Updater,
}

/// How the program of a machine is replaced (K8 Section 4, ROL-015, ROL-044, AOS-030).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Updater {
    /// The second unit of ROL-015 is installed: the daemon can update itself.
    Unit,
    /// No second unit: only a person replaces the program (ROL-044).
    None,
    /// The program is part of the Anima OS image and is replaced with it (AOS-030).
    AnimaOs,
    /// A value this side does not know, read as [`Updater::None`] so that a newer daemon can
    /// talk to an older hub.
    #[serde(other)]
    Unknown,
}

impl Updater {
    /// The updater of a machine whose `/etc/os-release` names `distribution` and whose second
    /// unit is or is not installed. Anima OS wins: its image owns the program.
    #[must_use]
    pub fn of(distribution: Option<&str>, second_unit: bool) -> Self {
        if distribution == Some(ANIMA_OS_ID) {
            Self::AnimaOs
        } else if second_unit {
            Self::Unit
        } else {
            Self::None
        }
    }

    /// The updater as the hub keeps it: an unknown value is `none`.
    #[must_use]
    pub fn known(self) -> Self {
        match self {
            Self::Unknown => Self::None,
            known => known,
        }
    }

    /// The K8 word of a known updater.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self.known() {
            Self::Unit => "unit",
            Self::AnimaOs => "anima_os",
            Self::None | Self::Unknown => "none",
        }
    }

    /// The updater of a K8 word, `None` for any other text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unit" => Some(Self::Unit),
            "none" => Some(Self::None),
            "anima_os" => Some(Self::AnimaOs),
            _ => Option::None,
        }
    }
}

impl DaemonBuild {
    /// The build of this program: `release` is its release version when it has one.
    #[must_use]
    pub fn of(release: Option<&str>, commit: Option<&str>, updater: Updater) -> Self {
        Self {
            version_known: release.is_some(),
            commit: commit.map(str::to_owned),
            architecture: std::env::consts::ARCH.to_owned(),
            updater,
        }
    }

    /// Whether the member keeps K8 Section 4, beside the `daemonVersion` of the same batch.
    #[must_use]
    pub fn fits(&self, daemon_version: Option<&str>) -> bool {
        self.version_known == daemon_version.is_some()
            && self.commit.as_deref().is_none_or(is_commit)
            && is_architecture(&self.architecture)
    }

    /// The member as the hub keeps it, with an unknown updater read as `none`.
    #[must_use]
    pub fn accepted(self) -> Self {
        Self {
            updater: self.updater.known(),
            ..self
        }
    }
}

/// 40 lower-case hexadecimal digits.
fn is_commit(text: &str) -> bool {
    text.len() == COMMIT_DIGITS
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// 1 to 32 bytes of lower-case ASCII letters, digits and `_`.
fn is_architecture(text: &str) -> bool {
    (1..=MAX_ARCHITECTURE_BYTES).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}
