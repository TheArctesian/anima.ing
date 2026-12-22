//! The tier 2 recipe form of LinuxServer.io images (H39, HOST-049); the caller reads the network.

mod assess;
mod description;
mod entry;
mod plan;
mod update;
mod write;

pub use assess::{Assessment, assess};
pub use description::description;
pub use update::{Change, reviewed, revision, signed_in, tested, update};

use serde::Deserialize;

use crate::{
    Finding, Recipe, check,
    entry::{MachineTest, Reviewed, SignIn},
};

#[derive(Debug, thiserror::Error)]
#[error("the fleet list cannot be read")]
pub struct FleetError(#[source] serde_json::Error);

#[derive(Deserialize)]
struct Fleet {
    last_updated: String,
    #[serde(rename = "data")]
    body: Body,
}

#[derive(Deserialize)]
struct Body {
    repositories: Repositories,
}

#[derive(Deserialize)]
struct Repositories {
    linuxserver: Vec<Image>,
}

/// The fleet list of the publisher: the day of its data, `YYYY-MM-DD`, and each image.
#[derive(Clone, Debug)]
pub struct List {
    pub read: String,
    pub images: Vec<Image>,
}

/// The fleet list in the form of `https://api.linuxserver.io/api/v1/images?include_config=true`.
///
/// # Errors
/// [`FleetError`] when the text is not that form.
pub fn list(text: &str) -> Result<List, FleetError> {
    let fleet: Fleet = serde_json::from_str(text).map_err(FleetError)?;
    Ok(List {
        read: fleet.last_updated.chars().take(10).collect(),
        images: fleet.body.repositories.linuxserver,
    })
}

/// The facts of one image in the list. The form reads no description and no icon of the
/// publisher: that text is GPL-3.0 (OD-HOST-128).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Image {
    pub name: String,
    /// The tag of the last build, for example `7.0.3.10918-ls328`.
    pub version: String,
    /// The categories, separated by `,`.
    pub category: String,
    pub github_url: String,
    pub deprecated: bool,
    pub config: Config,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub env_vars: Vec<Variable>,
    pub volumes: Vec<Volume>,
    pub ports: Vec<Port>,
    pub devices: Vec<Device>,
    pub caps: Vec<Capability>,
    pub security_opt: Vec<SecurityOption>,
    pub custom: Vec<Custom>,
    /// `host` for the network of the machine.
    pub networking: Option<String>,
    pub privileged: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Variable {
    pub name: String,
    /// The example value of the publisher.
    pub value: String,
    pub optional: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Volume {
    /// The path in the container.
    pub path: String,
    /// The path on the machine: a placeholder `/path/to/...`, or a real path of the machine.
    pub host_path: String,
    pub optional: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Port {
    /// The port on the machine.
    pub external: String,
    /// The port in the container, with `/udp` or `/tcp` after it or nothing.
    pub internal: String,
    pub optional: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Device {
    pub path: String,
    pub optional: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Capability {
    pub cap_add: String,
    pub optional: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SecurityOption {
    pub compose_var: String,
    pub optional: bool,
}

/// A key of Compose that the list gives by its name: `shm_size`, `sysctls`, `stop_grace_period`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Custom {
    pub name_compose: String,
    pub optional: bool,
}

/// The digest of the image as the registry gave it, and the days of the reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    /// The tag that was read, for example `7.0.3.10918-ls328`.
    pub tag: String,
    /// `sha256:` and 64 hexadecimal digits: the digest of the index of all platforms.
    pub digest: String,
    /// The day the registry was read, `YYYY-MM-DD`.
    pub resolved: String,
    /// The day of the data of the fleet list, `YYYY-MM-DD`.
    pub read: String,
    /// The platforms of the digest, as the registry gave them (HOST-064, task H314).
    pub platforms: Vec<String>,
}

/// What the catalogue holds already for the recipe that the form makes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Existing<'a> {
    /// The review state of the recipe that exists (SF-255), which the form keeps.
    pub reviewed: Option<&'a Reviewed>,
    /// The last machine test of the recipe that exists; the form keeps a pass only for the same digest.
    pub tested: Option<&'a MachineTest>,
    /// The ports of the machine that the other recipes of the catalogue publish.
    pub taken: &'a [u16],
    /// The sign-in that a person wrote in the recipe that exists (HOST-072), which the form keeps.
    pub sign_in: Option<&'a SignIn>,
    /// The revision of the recipe that exists (HOST-065), which the form keeps; 1 for a new one.
    pub revision: Option<u32>,
}

/// Why an image cannot be a recipe from the hub. Such an image is tier 3: it is installed at
/// the machine and adopted (R-228).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unfit {
    #[error("the publisher gives no configuration")]
    NoConfig,
    #[error("the image needs `privileged`")]
    Privileged,
    #[error("the image needs the network of the machine")]
    HostNetwork,
    #[error("the image needs the capability {0}")]
    Capability(String),
    #[error("the image needs a `security_opt` that the rules refuse")]
    SecurityOption,
    #[error("the image needs a device of the machine")]
    Device,
    #[error("the image needs `shm_size`, which is not a key of the rules yet (OD-HOST-51)")]
    SharedMemory,
    #[error("the image needs `sysctls`")]
    KernelSetting,
    #[error("the image needs `DOCKER_MODS` or a package install at the start")]
    ImageMods,
    #[error("the image needs a `VERSION` other than `docker`")]
    VersionNotFixed,
    #[error("the image needs the socket of the engine (R-247)")]
    EngineSocket,
    #[error("the image needs a path of the machine")]
    HostPath,
    #[error("the image publishes no TCP port that a test can reach")]
    NoPort,
    #[error("a port of the image has a form that the rules refuse")]
    PortNotPermitted,
    #[error("a variable needs a value that only a person or a different service knows")]
    ValueNeeded,
    #[error("a variable has a name or a value that an environment file cannot hold")]
    VariableNotPermitted,
    #[error("a volume has a path that the rules refuse")]
    VolumeNotPermitted,
    #[error("the name of the image is not a name of the rules")]
    NameNotPermitted,
    #[error("the image is a shell with no credential that the install can make (OD-HOST-54)")]
    ShellWithoutCredential,
    #[error("the static test refuses the recipe")]
    Refused(Vec<Finding>),
}

impl Unfit {
    /// The reason as the report writes it.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NoConfig => "no_config",
            Self::Privileged => "privileged",
            Self::HostNetwork => "host_network",
            Self::Capability(_) => "capability",
            Self::SecurityOption => "security_option",
            Self::Device => "device",
            Self::SharedMemory => "shared_memory",
            Self::KernelSetting => "kernel_setting",
            Self::ImageMods => "image_mods",
            Self::VersionNotFixed => "version_not_fixed",
            Self::EngineSocket => "engine_socket",
            Self::HostPath => "host_path",
            Self::NoPort => "no_port",
            Self::PortNotPermitted => "port_not_permitted",
            Self::ValueNeeded => "value_needed",
            Self::VariableNotPermitted => "variable_not_permitted",
            Self::VolumeNotPermitted => "volume_not_permitted",
            Self::NameNotPermitted => "name_not_permitted",
            Self::ShellWithoutCredential => "shell_without_credential",
            Self::Refused(_) => "refused",
        }
    }
}

/// The recipe of `image`, pinned by `pin`, which passes the static test; or why it cannot fit.
///
/// # Errors
/// The [`Unfit`] reason of the first need that the rules refuse.
pub fn recipe(image: &Image, pin: &Pin, existing: Existing<'_>) -> Result<Recipe, Unfit> {
    let plan = plan::plan(image, existing.taken)?;
    let made = write::recipe(image, &plan, pin, existing);
    let findings = check(&made);
    if findings.is_empty() {
        Ok(made)
    } else {
        Err(Unfit::Refused(findings))
    }
}
