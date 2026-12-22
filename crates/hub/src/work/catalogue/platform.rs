//! The processor fit of HOST-064 (task H315, OD-HOST-68 A): an entry fits a machine only when
//! each image of the Compose file that its install takes there has a build for the processor of
//! the machine. A machine whose processor the hub has not read is not refused. Pure: the caller
//! reads the processor from the tool inventory of the daemon (CAP-026) and the form from
//! [`super::choose`].
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Enum, Object};
use catalogue::gpu::Backend;
use compose_rules::Node;
use daemon_core::inventory::Architecture;

use super::{Listed, Refusal, form::file_of};

/// The answer of the fit (K1 `CataloguePlatformFitCode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "CataloguePlatformFitCode")]
pub enum Code {
    /// Each image of the file has a build for the processor of the machine.
    Fits,
    /// An image of the file has no build for it.
    NotForThisProcessor,
    /// The hub has not read the processor of the machine, or the platforms of an image.
    Unknown,
}

impl Code {
    /// The fixed text of the code, for a person.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Fits => "Each image has a build for this processor.",
            Self::NotForThisProcessor => "Not for this processor: an image has no build for it.",
            Self::Unknown => "The processor of the machine is not read.",
        }
    }
}

/// Whether the images of one Compose file of an entry run on one machine (K1
/// `CataloguePlatformFit`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fit {
    pub code: Code,
    /// The platform of the machine as a registry names it; `None` when not read.
    pub platform: Option<&'static str>,
    /// The file whose images the hub compared.
    pub file: &'static str,
    /// The services whose image has no build for the platform, in the order of the file.
    pub services: Vec<String>,
}

impl Fit {
    /// The refusal of an install that does not fit; `None` when it fits or is not read.
    #[must_use]
    pub fn refusal(&self) -> Option<Refusal> {
        (self.code == Code::NotForThisProcessor).then_some(Refusal::NotForThisProcessor)
    }
}

#[Object(name = "CataloguePlatformFit")]
impl Fit {
    async fn code(&self) -> Code {
        self.code
    }

    /// `linux/amd64` or `linux/arm64`; null when the hub has not read the processor.
    async fn platform(&self) -> Option<&'static str> {
        self.platform
    }

    /// `compose.yaml`, `compose.cuda.yaml` or `compose.rocm.yaml`.
    async fn file(&self) -> &'static str {
        self.file
    }

    /// The services whose image has no build for the platform; empty unless it does not fit.
    async fn services(&self) -> &[String] {
        &self.services
    }

    /// The fixed text of the code, for a person.
    async fn reason(&self) -> &'static str {
        self.code.text()
    }
}

/// The platform of a machine with `architecture`, as a registry names it.
#[must_use]
pub const fn platform(architecture: Architecture) -> &'static str {
    match architecture {
        Architecture::Aarch64 => "linux/arm64",
        Architecture::X86_64 => "linux/amd64",
    }
}

/// True when `platforms` has `platform`. A registry names one processor `linux/arm64` and
/// `linux/arm64/v8` (task H314).
fn builds_for(platforms: &[String], platform: &str) -> bool {
    platforms.iter().any(|listed| {
        listed == platform || (platform == "linux/arm64" && listed == "linux/arm64/v8")
    })
}

/// The name and the image of each service of `compose`; `None` when a service has no image or
/// the file does not read.
fn services(compose: &str) -> Option<Vec<(String, String)>> {
    let document = compose_rules::read_document(compose).ok()?;
    let services = document.get("services").and_then(Node::entries)?;
    services
        .iter()
        .map(|(name, service)| {
            let image = service.get("image").and_then(Node::text)?;
            Some((name.clone(), image.to_owned()))
        })
        .collect()
}

/// The services of `used` whose image has no build for `platform`; `None` when an image is not
/// in `listed` or names no platform.
fn missing(listed: &Listed, used: Vec<(String, String)>, platform: &str) -> Option<Vec<String>> {
    let mut missing = Vec::new();
    for (service, image) in used {
        let pinned = (listed.entry.anima.images.iter())
            .find(|pinned| pinned.service == service && pinned.image == image)
            .filter(|pinned| !pinned.platforms.is_empty())?;
        if !builds_for(&pinned.platforms, platform) {
            missing.push(service);
        }
    }
    Some(missing)
}

/// The fit of the GPU form of `backend` of `listed` (`compose.yaml` for `None`) on a machine
/// with `architecture`, which is `None` when the hub has not read the processor of the machine.
#[must_use]
pub fn fit(listed: &Listed, backend: Option<Backend>, architecture: Option<Architecture>) -> Fit {
    let platform = architecture.map(platform);
    let found = platform
        .and_then(|platform| missing(listed, services(listed.compose_of(backend))?, platform));
    let code = match &found {
        None => Code::Unknown,
        Some(services) if services.is_empty() => Code::Fits,
        Some(_) => Code::NotForThisProcessor,
    };
    Fit {
        code,
        platform,
        file: file_of(backend),
        services: found.unwrap_or_default(),
    }
}
