//! The GPU forms of a recipe (task H280, R-NEW-gpuapps): a whole Compose file for one kind of
//! graphics processor, beside `compose.yaml`. The install takes it on a machine with that kind
//! and "Graphics processors" on (contract K10 Section 6.4.2, version 0.11).

use compose_rules::Settings;

use crate::{
    Code,
    entry::{Anima, Gpu},
    file,
};

/// The kind of graphics processor that a form is for, as the hardware of a machine names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Backend {
    /// NVIDIA, through the NVIDIA container toolkit (`gpus: all`).
    Cuda,
    /// AMD, through the devices `/dev/kfd` and `/dev/dri`.
    Rocm,
}

impl Backend {
    pub const ALL: [Self; 2] = [Self::Cuda, Self::Rocm];

    /// The name of the file of the form in the recipe folder.
    #[must_use]
    pub const fn file(self) -> &'static str {
        match self {
            Self::Cuda => "compose.cuda.yaml",
            Self::Rocm => "compose.rocm.yaml",
        }
    }

    /// The name of the backend, as `capabilities.hardware` gives it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cuda => "cuda",
            Self::Rocm => "rocm",
        }
    }
}

/// One GPU form: its backend and the text of its Compose file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuForm {
    pub backend: Backend,
    pub compose: String,
}

/// The static test of one form: each finding of `compose.yaml` that applies to it, and that it
/// needs the setting and runs the services of `compose.yaml` on the same ports.
pub(crate) fn check(
    anima: &Anima,
    plain: &file::Checked,
    form: &GpuForm,
    environment: &str,
) -> (Vec<Code>, Vec<(String, String)>) {
    let backend = form.backend;
    let checked = file::check(anima, &form.compose, environment, true);
    let mut codes: Vec<Code> = checked
        .codes
        .into_iter()
        .map(|code| Code::InGpuForm(backend, Box::new(code)))
        .collect();
    if checked.passed {
        let without = Settings {
            open_to_network: true,
            ..Settings::default()
        };
        if compose_rules::check(&form.compose, environment, &without).is_ok() {
            codes.push(Code::GpuFormNotNeeded(backend));
        }
        if checked.services != plain.services || checked.published != plain.published {
            codes.push(Code::GpuFormNotMatched(backend));
        }
    }
    (codes, checked.used)
}

/// A form is not for an entry whose needs say that it uses no graphics processor. An entry
/// with no needs (the upstream project names no memory) may have one.
pub(crate) fn permitted(anima: &Anima, forms: &[GpuForm]) -> Option<Code> {
    let without = anima
        .needs
        .as_ref()
        .is_some_and(|needs| needs.gpu == Gpu::None);
    (!forms.is_empty() && without).then_some(Code::GpuFormNotPermitted)
}
