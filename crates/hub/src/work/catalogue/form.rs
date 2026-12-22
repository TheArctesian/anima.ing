//! Which Compose file of a recipe an install takes (task H281, R-916; K10 Section 4, version
//! 0.12): the GPU form of a backend that the machine gives, when it says that its setting
//! "Graphics processors" is on, and `compose.yaml` in each other case. Pure: the caller reads the
//! claim and the hardware. The plan and the install both take the file from [`choose`].
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Enum, Object};
use catalogue::gpu::Backend;
use daemon_core::{
    hardware::{BackendName, Hardware},
    wire::Switch,
};

use super::Listed;

/// What the hub reads of the setting "Graphics processors" of a machine, from its newest claim
/// whose `applications` is `on` (K10 Section 4, version 0.12); a claim with `applications` `off`
/// changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    /// That claim says that the setting is on.
    On,
    /// That claim says that the setting is off.
    Off,
    /// That claim has no member: an older daemon or applications program.
    NotSaid,
    /// No such claim of the device in the last 30 seconds, or none since the hub started.
    NoRecentClaim,
}

impl Said {
    /// What the member `graphicsProcessors` of that claim says; `None` when there is no such
    /// claim of the last 30 seconds, `Some(None)` when the claim has no member.
    #[must_use]
    pub const fn of(member: Option<Option<Switch>>) -> Self {
        match member {
            None => Self::NoRecentClaim,
            Some(Some(Switch::On)) => Self::On,
            Some(Some(Switch::Off)) => Self::Off,
            Some(None) => Self::NotSaid,
        }
    }
}

/// Why an install takes its Compose file (K1 `CatalogueInstallFormReason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "CatalogueInstallFormReason")]
pub enum Reason {
    Cuda,
    Rocm,
    NoGpuForm,
    SettingOff,
    SettingNotSaid,
    NoRecentClaim,
    NoUsableGpu,
}

impl Reason {
    /// The fixed text of the reason, for a person.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Cuda => "the GPU form for CUDA: the machine gives a graphics processor of NVIDIA",
            Self::Rocm => "the GPU form for ROCm: the machine gives a graphics processor of AMD",
            Self::NoGpuForm => "compose.yaml: the recipe has no GPU form",
            Self::SettingOff => {
                "compose.yaml: the setting Graphics processors is off at the machine"
            }
            Self::SettingNotSaid => {
                "compose.yaml: the applications program of the machine does not say the setting Graphics processors"
            }
            Self::NoRecentClaim => {
                "compose.yaml: the machine sent no claim with Manage applications on in the last 30 seconds"
            }
            Self::NoUsableGpu => {
                "compose.yaml: the machine gives no graphics processor that a form of this recipe uses"
            }
        }
    }
}

/// The file that an install of a recipe takes on one machine, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    /// The backend of the GPU form; `None` for `compose.yaml`.
    pub backend: Option<Backend>,
    pub reason: Reason,
}

impl Form {
    const fn plain(reason: Reason) -> Self {
        Self {
            backend: None,
            reason,
        }
    }

    /// The name of the file in the recipe folder.
    #[must_use]
    pub const fn file(self) -> &'static str {
        file_of(self.backend)
    }
}

/// The name of the GPU form of `backend` in the recipe folder; `compose.yaml` for `None`.
#[must_use]
pub const fn file_of(backend: Option<Backend>) -> &'static str {
    match backend {
        Some(backend) => backend.file(),
        None => "compose.yaml",
    }
}

/// Which Compose file an install takes, and why (K1 `CatalogueInstallForm`).
pub struct InstallForm(pub Form);

#[Object(name = "CatalogueInstallForm")]
impl InstallForm {
    /// `compose.yaml`, `compose.cuda.yaml` or `compose.rocm.yaml`.
    async fn file(&self) -> &'static str {
        self.0.file()
    }

    /// `cuda` or `rocm`; null for `compose.yaml`.
    async fn backend(&self) -> Option<&'static str> {
        self.0.backend.map(Backend::name)
    }

    async fn code(&self) -> Reason {
        self.0.reason
    }

    /// The fixed text of the code, for a person.
    async fn reason(&self) -> &'static str {
        self.0.reason.text()
    }
}

const fn hardware_name(backend: Backend) -> BackendName {
    match backend {
        Backend::Cuda => BackendName::Cuda,
        Backend::Rocm => BackendName::Rocm,
    }
}

const fn reason_of(backend: Backend) -> Reason {
    match backend {
        Backend::Cuda => Reason::Cuda,
        Backend::Rocm => Reason::Rocm,
    }
}

/// The backends that `hardware` names usable (K8 `capabilities.hardware`: no `state`); none when
/// the machine sent no hardware.
#[must_use]
pub fn usable(hardware: Option<&Hardware>) -> Vec<BackendName> {
    let Some(hardware) = hardware else {
        return Vec::new();
    };
    hardware
        .backends
        .iter()
        .filter(|backend| backend.is_usable())
        .map(|backend| backend.name)
        .collect()
}

/// The file of a recipe with the GPU forms `forms` on a machine whose claim says `said` and whose
/// hardware gives `usable`: CUDA before `ROCm`, and `compose.yaml` when no rule gives a form.
#[must_use]
pub fn choose(forms: &[Backend], said: Said, usable: &[BackendName]) -> Form {
    if forms.is_empty() {
        return Form::plain(Reason::NoGpuForm);
    }
    match said {
        Said::On => {}
        Said::Off => return Form::plain(Reason::SettingOff),
        Said::NotSaid => return Form::plain(Reason::SettingNotSaid),
        Said::NoRecentClaim => return Form::plain(Reason::NoRecentClaim),
    }
    Backend::ALL
        .into_iter()
        .find(|backend| forms.contains(backend) && usable.contains(&hardware_name(*backend)))
        .map_or(Form::plain(Reason::NoUsableGpu), |backend| Form {
            backend: Some(backend),
            reason: reason_of(backend),
        })
}

impl Listed {
    /// The backends of the GPU forms of the recipe, in the order of [`Backend::ALL`].
    #[must_use]
    pub fn form_backends(&self) -> Vec<Backend> {
        self.gpu_forms.iter().map(|form| form.backend).collect()
    }

    /// The text of the GPU form of `backend`; of `compose.yaml` for `None`.
    #[must_use]
    pub fn compose_of(&self, backend: Option<Backend>) -> &str {
        self.gpu_forms
            .iter()
            .find(|gpu| Some(gpu.backend) == backend)
            .map_or(self.compose.as_str(), |gpu| gpu.compose.as_str())
    }
}
