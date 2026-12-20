//! The settings at the machine (contract K10 Section 6.4.2): the applications program reads them and never writes them.
//!
//! The file is JSON with these members, each always there:
//!
//! ```json
//! {
//!   "version": 1,
//!   "manageApplications": null,
//!   "allContainers": false,
//!   "openToNetwork": false,
//!   "hubMayDeleteVolumes": false,
//!   "adoptedProjects": [],
//!   "protected": [],
//!   "registriesWithLogin": [],
//!   "limits": { "memoryBytes": null, "processes": 512, "processorBillionths": null, "stopSeconds": 30, "freeDiskBytes": 10737418240 },
//!   "labelPrefixes": [],
//!   "publicPorts": []
//! }
//! ```
//!
//! `manageApplications` is `null` while the setting is off. While it is on, it is
//! `{ "engine": "system", "socket": "/run/docker.sock", "docker": "/usr/bin/docker",
//! "compose": "/usr/libexec/docker/cli-plugins/docker-compose", "acceptedUser": 1000,
//! "setOnAt": 1795000000 }`: `engine` is `system` or `user`; `acceptedUser` is the identifier
//! of the user of the daemon; `setOnAt` is the time, in seconds, when the administrator set
//! it on. An adopted project is `{ "name": "tracks", "folder": "/srv/tracks", "files":
//! ["/srv/tracks/compose.yaml"] }`. In `limits`, `null` is the value of the machine: a
//! quarter of its memory, each of its processors.

mod graphics;
mod guard;
mod public;
mod reading;
#[cfg(target_os = "linux")]
mod setup;
#[cfg(unix)]
mod user_engine;

pub use graphics::{Found, found};
pub use guard::{Guarded, NotGuarded, guard};
pub use public::{NEVER_PUBLIC, NotPublic, PublicPort, may_be_public};
pub use reading::{LARGEST_SETTINGS, SettingsFault, read};
#[cfg(target_os = "linux")]
pub use setup::{
    SetupError, SetupObservation, install_system_docker, observe_setup, set_graphics_processors,
    set_public,
};
#[cfg(unix)]
pub use user_engine::{UserEngine, UserSetupError, install_user_engine};

/// The kind of the engine of a machine (K10 Section 6.4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    /// The real socket of the engine belongs to the identifier 0.
    System,
    /// The real socket of the engine belongs to a different identifier.
    User,
}

/// What goes with "Manage applications" while it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Managed {
    pub engine: EngineKind,
    /// The path of the Unix socket of the engine, as the administrator recorded it.
    pub socket: String,
    pub docker: String,
    pub compose: String,
    /// The identifier of the one user whose daemon is accepted on the socket of the program.
    pub accepted_user: u32,
    /// When the administrator set the setting on, in seconds. A record of a pair of a hub
    /// that was made for a different time is not valid (Section 6.4.2).
    pub set_on_at: u64,
}

impl Managed {
    /// The text of a settings file with this "Manage applications", "Graphics processors" as
    /// given, and each other setting as after the install.
    #[must_use]
    pub fn settings_text(&self, graphics_processors: bool) -> String {
        let defaults = Settings::after_install();
        let engine = match self.engine {
            EngineKind::System => "system",
            EngineKind::User => "user",
        };
        let value = serde_json::json!({
            "version": 1,
            "manageApplications": {
                "engine": engine,
                "socket": self.socket,
                "docker": self.docker,
                "compose": self.compose,
                "acceptedUser": self.accepted_user,
                "setOnAt": self.set_on_at,
            },
            "allContainers": defaults.all_containers,
            "openToNetwork": defaults.open_to_network,
            "graphicsProcessors": graphics_processors,
            "hubMayDeleteVolumes": defaults.hub_may_delete_volumes,
            "adoptedProjects": [],
            "protected": defaults.protected,
            "registriesWithLogin": defaults.registries,
            "limits": {
                "memoryBytes": defaults.limits.memory_bytes,
                "processes": defaults.limits.processes,
                "processorBillionths": defaults.limits.processor_billionths,
                "stopSeconds": defaults.limits.stop_seconds,
                "freeDiskBytes": defaults.limits.free_disk_bytes,
            },
            "labelPrefixes": defaults.label_prefixes,
            "publicPorts": [],
        });
        format!("{value}\n")
    }
}

/// A Compose project that Anima did not install and may manage, with its recorded paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adopted {
    pub name: String,
    /// The real path of the folder of the project, as recorded at the adoption.
    pub folder: String,
    /// The real path of each Compose file of the project, as recorded at the adoption.
    pub files: Vec<String>,
}

/// "Limits of a service": what Section 6.4.4 calls "its own limit". `None` is the value of
/// the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub memory_bytes: Option<u64>,
    pub processes: u64,
    pub processor_billionths: Option<u64>,
    pub stop_seconds: u64,
    /// The free disk that a pull needs.
    pub free_disk_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    pub memory_bytes: u64,
    pub processors: u64,
    /// The free disk where the engine keeps its images.
    pub free_disk_bytes: u64,
    /// Each graphics device of [`compose_rules::GRAPHICS_DEVICES`] with the group of one of its
    /// files, other than the group root (K10 Section 6.4.4, version 0.11).
    pub device_groups: Vec<(&'static str, u32)>,
    /// What a new subnet of a project must not overlap (K10 Section 6.4.4, HOST-069): the
    /// addresses and the routes of the machine, the networks of the engine and the subnets that
    /// the program recorded for the other applications. Empty until the plan of a start reads it.
    pub networks_in_use: crate::final_form::subnets::InUse,
}

/// The limits of one service, each with a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnLimits {
    pub memory_bytes: u64,
    pub processes: u64,
    pub processor_billionths: u64,
    pub stop_seconds: u64,
}

impl Limits {
    #[must_use]
    pub const fn after_install() -> Self {
        Self {
            memory_bytes: None,
            processes: 512,
            processor_billionths: None,
            stop_seconds: 30,
            free_disk_bytes: 10 << 30,
        }
    }

    /// The limits of a service on `machine`; none is zero, which the engine reads as "no limit".
    #[must_use]
    pub fn own(&self, machine: &Machine) -> OwnLimits {
        let quarter = (machine.memory_bytes / 4).max(1);
        let each = machine.processors.max(1).saturating_mul(1_000_000_000);
        OwnLimits {
            memory_bytes: self.memory_bytes.unwrap_or(quarter).max(1),
            processes: self.processes.max(1),
            processor_billionths: self.processor_billionths.unwrap_or(each).max(1),
            stop_seconds: self.stop_seconds.max(1),
        }
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one setting of the table of K10 Section 6.4.2, which the administrator sets on or off by itself"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// "Manage applications": `None` is off.
    pub managed: Option<Managed>,
    pub all_containers: bool,
    pub open_to_network: bool,
    /// "Graphics processors" (version 0.11): a file may give a service the graphics
    /// processors of the machine.
    pub graphics_processors: bool,
    pub hub_may_delete_volumes: bool,
    pub adopted: Vec<Adopted>,
    /// "Protected": names of containers and of Compose projects that no item can change.
    pub protected: Vec<String>,
    pub registries: Vec<String>,
    pub limits: Limits,
    pub label_prefixes: Vec<String>,
    /// "Public ports" (version 0.8): what the administrator made public, before the checks of
    /// what is reported.
    pub public_ports: Vec<PublicPort>,
}

impl Settings {
    #[must_use]
    pub const fn after_install() -> Self {
        Self {
            managed: None,
            all_containers: false,
            open_to_network: false,
            graphics_processors: false,
            hub_may_delete_volumes: false,
            adopted: Vec::new(),
            protected: Vec::new(),
            registries: Vec::new(),
            limits: Limits::after_install(),
            label_prefixes: Vec::new(),
            public_ports: Vec::new(),
        }
    }

    /// What the check of a Compose file needs of these settings.
    #[must_use]
    pub fn of_a_file(&self) -> compose_rules::Settings {
        compose_rules::Settings {
            open_to_network: self.open_to_network,
            label_prefixes: self.label_prefixes.clone(),
            graphics_processors: self.graphics_processors,
        }
    }

    #[must_use]
    pub fn protects(&self, name: &str) -> bool {
        self.protected.iter().any(|protected| protected == name)
    }

    #[must_use]
    pub fn adopted_project(&self, name: &str) -> Option<&Adopted> {
        self.adopted.iter().find(|adopted| adopted.name == name)
    }
}
