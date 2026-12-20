//! The K1 objects of the parts of an entry (task H39).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Enum, Object};
use catalogue::entry::{
    Deprecated, Gpu, Needs, Optional, Origin, PaidHosting, Publisher, SignIn, VersionNote,
};

use super::{Listed, entry};

/// A published port and its protocols: a port on the network (`CatalogueNetworkPort`) or a
/// stream that a route of task H40 can carry (`CatalogueStream`).
pub struct Port {
    pub port: u16,
    pub protocols: Vec<String>,
}

/// One port on the network that an entry needs.
pub struct NetworkPort(pub Port);

#[Object(name = "CatalogueNetworkPort")]
impl NetworkPort {
    async fn port(&self) -> u16 {
        self.0.port
    }

    /// `tcp` or `udp`.
    async fn protocols(&self) -> &[String] {
        &self.0.protocols
    }
}

/// One published port of an entry other than the port of its test.
pub struct Stream(pub Port);

#[Object(name = "CatalogueStream")]
impl Stream {
    /// The port in the container.
    async fn port(&self) -> u16 {
        self.0.port
    }

    /// `tcp`, `udp` or both.
    async fn protocols(&self) -> &[String] {
        &self.0.protocols
    }
}

/// The kind of an optional part (K1 `CatalogueOptionalPartKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "CatalogueOptionalPartKind")]
pub enum PartKind {
    /// A device of the machine below `/dev/`.
    Device,
}

/// A part of the application that is off.
pub struct OptionalPart<'a>(pub &'a Optional);

#[Object(name = "CatalogueOptionalPart")]
impl OptionalPart<'_> {
    async fn kind(&self) -> PartKind {
        match self.0 {
            Optional::Device { .. } => PartKind::Device,
        }
    }

    /// The path of the device, for example `/dev/dri`.
    async fn path(&self) -> &str {
        match self.0 {
            Optional::Device { path } => path,
        }
    }

    /// Whether the install turns the part on. Never today.
    async fn on(&self) -> bool {
        false
    }

    /// The part needs a setting of the machine: no rule of a Compose file permits a device.
    async fn needs_machine_setting(&self) -> bool {
        true
    }
}

/// The publisher of a generated entry.
pub struct GeneratedFrom<'a>(pub &'a Origin);

#[Object(name = "CatalogueOrigin")]
impl GeneratedFrom<'_> {
    /// The name of the publisher, for a person: `LinuxServer.io`.
    async fn publisher(&self) -> &'static str {
        match self.0.from {
            Publisher::Linuxserver => "LinuxServer.io",
        }
    }

    /// The day (`YYYY-MM-DD`) of the data of the publisher that the entry was made from.
    async fn read(&self) -> &str {
        &self.0.read
    }
}

/// Whether an application uses a graphics processor (K1 `CatalogueGpu`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "CatalogueGpu")]
pub enum GpuUse {
    None,
    Optional,
    Required,
}

impl From<Gpu> for GpuUse {
    fn from(gpu: Gpu) -> Self {
        match gpu {
            Gpu::None => Self::None,
            Gpu::Optional => Self::Optional,
            Gpu::Required => Self::Required,
        }
    }
}

/// The least that a machine gives an application (HOST-058).
pub struct EntryNeeds<'a>(pub &'a Needs);

#[Object(name = "CatalogueNeeds")]
impl EntryNeeds<'_> {
    /// System memory, in MiB.
    async fn memory_mib(&self) -> u32 {
        self.0.memory_mib
    }

    /// Free disk, in GiB; null when the upstream project names none.
    async fn disk_gib(&self) -> Option<u32> {
        self.0.disk_gib
    }

    async fn gpu(&self) -> GpuUse {
        self.0.gpu.into()
    }

    /// Video memory, in MiB; null when the entry names none.
    async fn gpu_memory_mib(&self) -> Option<u32> {
        self.0.gpu_memory_mib
    }
}

/// The licence of the upstream project, as a person read it (HOST-059).
pub struct EntryPaidHosting<'a>(pub &'a PaidHosting);

#[Object(name = "CataloguePaidHosting")]
impl EntryPaidHosting<'_> {
    /// The SPDX identifier of the licence, or its own name.
    async fn license(&self) -> &str {
        &self.0.license
    }

    /// True when the licence lets Anima.ing run the application for a fee, on Anima Cloud.
    async fn allowed(&self) -> bool {
        self.0.allowed
    }

    /// A condition in words; null when there is none.
    async fn note(&self) -> Option<&str> {
        self.0.note.as_deref()
    }

    /// The day (`YYYY-MM-DD`) of the read of the licence file.
    async fn read(&self) -> &str {
        &self.0.read
    }
}

/// How a person first signs in (K1 `CatalogueSignInKind`, HOST-072).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "CatalogueSignInKind")]
pub enum SignInKind {
    ShownOnce,
    FixedPassword,
    ContainerLog,
    FirstVisit,
    None,
}

/// How a person first signs in, as the entry says it (task H324). It holds no value.
pub struct EntrySignIn<'a>(pub &'a SignIn);

#[Object(name = "CatalogueSignIn")]
impl EntrySignIn<'_> {
    async fn kind(&self) -> SignInKind {
        match self.0 {
            SignIn::ShownOnce { .. } => SignInKind::ShownOnce,
            SignIn::FixedPassword { .. } => SignInKind::FixedPassword,
            SignIn::ContainerLog { .. } => SignInKind::ContainerLog,
            SignIn::FirstVisit { .. } => SignInKind::FirstVisit,
            SignIn::None { .. } => SignInKind::None,
        }
    }

    /// For `SHOWN_ONCE`, the variable whose value Hosting shows one time; null for each other kind.
    async fn variable(&self) -> Option<&str> {
        match self.0 {
            SignIn::ShownOnce { variable, .. } => Some(variable),
            _ => None,
        }
    }

    /// For `CONTAINER_LOG`, the service whose log holds the value; null for each other kind.
    async fn service(&self) -> Option<&str> {
        match self.0 {
            SignIn::ContainerLog { service, .. } => Some(service),
            _ => None,
        }
    }

    /// What the person does, in the plain text of the entry (1 to 120 characters).
    async fn note(&self) -> &str {
        self.0.note()
    }
}

/// The deprecation of an entry (HOST-065): it is not installed again, and an installed copy
/// keeps running and shows the entry that replaces it.
pub struct EntryDeprecation<'a>(pub &'a Deprecated);

#[Object(name = "CatalogueDeprecation")]
impl EntryDeprecation<'_> {
    /// Why, in the plain text of the entry (1 to 120 characters).
    async fn note(&self) -> &str {
        &self.0.note
    }

    /// The entry that replaces it; null when none does.
    async fn replacement(&self) -> Option<&'static Listed> {
        self.0.replacement.as_deref().and_then(entry)
    }
}

/// The notes of one pinned version, in plain text (HOST-057).
pub struct EntryVersionNote<'a>(pub &'a VersionNote);

#[Object(name = "CatalogueVersionNote")]
impl EntryVersionNote<'_> {
    async fn version(&self) -> &str {
        &self.0.version
    }

    /// The note of the person who pinned the version (1 to 300 characters of plain text).
    async fn note(&self) -> &str {
        &self.0.note
    }
}
