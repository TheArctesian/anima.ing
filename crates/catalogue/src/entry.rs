//! The entry file of a recipe (`entry.json`): Arcane's template registry fields at the top level (HOST-025), Anima's below `anima` (HOST-047).

mod eligibility;
mod lifecycle;
mod needs;
mod sign_in;

pub use lifecycle::{Deprecated, VersionNote};
pub use needs::{Gpu, Needs, PaidHosting};
pub use sign_in::SignIn;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: String,
    pub tags: Vec<String>,
    pub compose_url: String,
    pub env_url: String,
    pub documentation_url: String,
    pub icon_url: Option<String>,
    pub anima: Anima,
}

/// The fields that Anima adds to an entry of Arcane.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anima {
    /// The revision of the recipe, from 1: it grows with each change of the recipe, so that a
    /// change of the recipe alone is an update (HOST-065). Absent reads as 0, which is refused.
    #[serde(default)]
    pub revision: u32,
    /// What the entry installs: an application, or a database server (R-216).
    #[serde(default)]
    pub kind: Kind,
    /// For an entry of kind `database`: the server that it installs.
    pub server: Option<Server>,
    /// For an application: the database that it needs on a server of the machine.
    pub database: Option<Need>,
    /// The image of each service, by digest (R-233).
    pub images: Vec<Pinned>,
    /// What the recipe needs beyond the default rules.
    #[serde(default)]
    pub marks: Vec<Mark>,
    /// The exceptions of a fixed list to the rights of a service, each with the services that it applies to.
    #[serde(default)]
    pub exceptions: Vec<Exception>,
    /// What a person may do with the entry: an application, or a shell (OD-HOST-54).
    #[serde(default)]
    pub class: Class,
    /// Where the entry comes from: written by a person when absent, or generated from a publisher's data (OD-HOST-50).
    pub origin: Option<Origin>,
    pub reviewed: Option<Reviewed>,
    /// The published ports other than the port of the test, with their protocols.
    #[serde(default)]
    pub streams: Vec<Stream>,
    /// The parts of the application that are off, because they need a setting of the machine
    /// that no rule of a file permits yet.
    #[serde(default)]
    pub optional: Vec<Optional>,
    /// Each top-level volume of the Compose file, and how a copy of it is made.
    pub volumes: Vec<Kept>,
    /// Reviewed inputs for a separate H75 installation, absent on default-only recipes.
    #[serde(default)]
    pub override_slots: Vec<crate::overrides::Slot>,
    /// The variables of the environment file that the install makes. The example file has
    /// no value for them.
    #[serde(default)]
    pub generated: Vec<String>,
    /// The random bytes of a generated variable whose value is not 32 bytes, from 16 to 64
    /// (task H283). The install writes twice as many hexadecimal digits.
    #[serde(default)]
    pub generated_bytes: BTreeMap<String, u8>,
    /// The generated variables that a person types, such as a sign-in password or an API key
    /// that another application needs, each with a short label of what it is for. Hosting shows
    /// their values one time after the install (OD-HOST-127, task H288); each is in `generated`.
    #[serde(default)]
    pub shown_once: BTreeMap<String, String>,
    /// The variables of the example environment file that hold the address at which people open
    /// the application, each with its form (HOST-063, task H312).
    #[serde(default)]
    pub addresses: BTreeMap<String, AddressForm>,
    /// How a person first signs in (HOST-072, task H324). Each entry that a person wrote has
    /// it; a generated entry has it when the form knows it or a person wrote it.
    pub sign_in: Option<SignIn>,
    /// The service whose image tag gives `version`; absent: the service of `test` (HOST-073).
    pub main: Option<String>,
    /// The notes of each pinned version, newest first (HOST-057, task H316).
    #[serde(default)]
    pub version_notes: Vec<VersionNote>,
    /// Set when the entry is not installed again (HOST-065, task H316).
    pub deprecated: Option<Deprecated>,
    /// What the application needs of a machine; absent when nobody read it (HOST-058).
    pub needs: Option<Needs>,
    /// Whether the licence of the upstream project allows paid hosting; absent when nobody
    /// read it, which counts as not allowed (HOST-059).
    pub paid_hosting: Option<PaidHosting>,
    /// The test that a machine runs after the install.
    pub test: HealthTest,
    /// The day of the last pin of the digests, `YYYY-MM-DD`.
    pub pinned: String,
    pub last_test: MachineTest,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Application,
    /// A database server that applications of the machine use.
    Database,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Postgresql,
}

/// The server that an entry of kind `database` installs.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Server {
    pub engine: Engine,
    /// The major version of the image.
    pub major: u16,
    /// The extensions that the image has and that an application may name, for example
    /// `pg_trgm` or `postgis`.
    #[serde(default)]
    pub extensions: Vec<String>,
}

/// The database that an application needs.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub engine: Engine,
    pub lowest_major: u16,
    #[serde(default)]
    pub extensions: Vec<String>,
    pub variables: Variables,
}

/// The name of the variable for each connection value that the application wants. At least
/// one is given. The install writes each one, so each is also in `generated`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variables {
    /// The whole connection address, `postgresql://user:password@host:port/database`.
    pub url: Option<String>,
    pub host: Option<String>,
    pub port: Option<String>,
    pub name: Option<String>,
    pub user: Option<String>,
    pub password: Option<String>,
}

impl Variables {
    #[must_use]
    pub fn named(&self) -> Vec<&str> {
        [
            &self.url,
            &self.host,
            &self.port,
            &self.name,
            &self.user,
            &self.password,
        ]
        .into_iter()
        .filter_map(Option::as_deref)
        .collect()
    }
}

impl Need {
    #[must_use]
    pub fn met_by(&self, server: &Server) -> bool {
        self.engine == server.engine
            && server.major >= self.lowest_major
            && self
                .extensions
                .iter()
                .all(|extension| server.extensions.contains(extension))
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pinned {
    pub service: String,
    /// `repository@sha256:<64 hex digits>`.
    pub image: String,
    /// The tag that was read from the registry to get the digest. Only for people.
    pub tag: String,
    /// The day the tag was read, `YYYY-MM-DD`.
    pub resolved: String,
    /// The processor types of the digest, as the registry gives them for it: `os/architecture`
    /// or `os/architecture/variant`, for example `linux/arm/v7` (HOST-064, task H314).
    #[serde(default)]
    pub platforms: Vec<String>,
}

/// The form of the value of a variable that holds the address of the application (HOST-063).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AddressForm {
    /// `scheme://host:port`, with no path.
    Origin,
    /// `scheme://host:port/`: the origin and a final slash.
    OriginSlash,
}

/// A need of a recipe that the default rules of a Compose file do not permit.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "mark", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Mark {
    /// A port on each address of the machine: the machine needs "Open to the network" (R-229).
    NetworkPort { port: u16, protocols: Vec<Protocol> },
    /// The socket of the engine (R-247). Refused until the exception exists.
    EngineSocket,
    /// The network of the machine itself, not a network of the project.
    HostNetwork,
    /// A device of the machine, for example a USB stick or a graphics processor.
    Device,
}

/// An exception to the rights of a service (SF-224, SF-251), for the
/// services that it names and no other.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "exception", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Exception {
    /// An init that starts as root, gives the files to a different user and changes to it:
    /// the s6 init of the images of `LinuxServer`, `gosu` or `su-exec`. It keeps exactly `CHOWN`,
    /// `DAC_OVERRIDE`, `FOWNER`, `SETGID` and `SETUID`.
    InitCapabilities { services: Vec<String> },
    /// A person read the `entrypoint`, the `command` and the health check of the services, which
    /// run a shell. A generated entry never has it.
    ReviewedCommand { services: Vec<String> },
}

impl Exception {
    #[must_use]
    pub fn services(&self) -> &[String] {
        match self {
            Self::InitCapabilities { services } | Self::ReviewedCommand { services } => services,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    #[default]
    Application,
    /// Who reaches it is root in a container: a desktop in a browser, a code editor, a page
    /// with no sign-in. It needs a credential that the install makes, gets no port on the
    /// network, and only a person installs it (OD-HOST-54).
    Shell,
}

/// The publisher of the data that an entry was generated from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Publisher {
    Linuxserver,
}

/// A generated entry: the publisher, and the day of its data, `YYYY-MM-DD`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    pub from: Publisher,
    pub read: String,
}

/// Whether a person read a generated entry. Only a person reviews: an agent or a session is
/// never named in `by` (SF-255).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Reviewed {
    NotReviewed,
    /// A person, named in `by`, read the entry on `on`, `YYYY-MM-DD`.
    Reviewed {
        by: String,
        on: String,
    },
}

/// A published port that is a stream: the port in the container and its protocols.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stream {
    pub port: u16,
    pub protocols: Vec<Protocol>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "part", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Optional {
    /// A device of the machine below `/dev/`, for example `/dev/dri` for hardware decoding.
    /// The rules of a file permit no device, so the part needs a setting of the machine.
    Device { path: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Tcp,
    Udp,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    pub volume: String,
    pub copy: Copy,
}

/// How a copy of a volume is made (HOST-042).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Copy {
    /// Plain files: a copy of the files is good at any time.
    Files,
    /// An SQLite database: a copy needs the backup function of SQLite or a stopped service.
    Sqlite,
    /// A PostgreSQL server: a copy needs `pg_dump` or a copy of the stopped server.
    Postgresql,
    /// A database of its own kind (a search, vector, document or column store, or a message log):
    /// a copy is good only while its service is stopped.
    Stopped,
    /// A cache that the application makes again: no copy is needed.
    Cache,
}

/// What the test of a machine reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    /// An HTTP request to a path.
    Http,
    /// A TCP connection only.
    Tcp,
}

/// The test that a machine runs: one port of one service, and the answer that counts as
/// healthy, inside a time limit.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HealthTest {
    pub service: String,
    /// The port in the container, which a `ports` entry of the service publishes.
    pub port: u16,
    pub reach: Reach,
    /// For HTTP: the path, which starts with `/`.
    pub path: Option<String>,
    /// For HTTP: each status that counts as healthy.
    #[serde(default)]
    pub statuses: Vec<u16>,
    /// For HTTP: a text that the body of a healthy answer contains.
    pub body: Option<String>,
    /// The most seconds from the start of the install to a healthy answer.
    pub limit_seconds: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "result", rename_all = "kebab-case", deny_unknown_fields)]
pub enum MachineTest {
    NotTested,
    /// The test passed on `date` with the images of `digests`, each `sha256:` and 64
    /// hexadecimal digits. A pass for other digests does not count for the images of the entry
    /// (SF-252).
    Passed {
        date: String,
        #[serde(default)]
        digests: Vec<String>,
    },
    Failed {
        date: String,
    },
}

/// The name of a mark as the entry file writes it.
#[must_use]
pub const fn mark_name(mark: &Mark) -> &'static str {
    match mark {
        Mark::NetworkPort { .. } => "network-port",
        Mark::EngineSocket => "engine-socket",
        Mark::HostNetwork => "host-network",
        Mark::Device => "device",
    }
}
