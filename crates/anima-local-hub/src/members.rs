//! The members of the hub's group: program, arguments and environment. Pure.
//! Start order: database, migration, gateway, hub, link; stop is the reverse. Only the link restarts alone (F-6).

use std::ffi::OsString;
use std::net::SocketAddr;
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};

use anima_database::Role;

use crate::Folders;
use crate::child::Spec;

#[cfg(all(test, unix))]
mod link_tests;
mod own_daemon;
#[cfg(all(test, unix))]
mod tests;
mod this_computer;

pub use own_daemon::{DAEMON, OwnDaemon};
pub use this_computer::{tell_the_daemon, this_computer_daemon};

pub const DATABASE: &str = "anima-database";
pub const GATEWAY: &str = "anima-gateway";
pub const HUB: &str = "anima-hub";
/// The link to the devices (S1, S5). A Go program.
pub const LINK: &str = "anima-link";
pub const LOCAL_HUB: &str = "anima-local-hub";

pub const PROGRAMS: [&str; 5] = [LOCAL_HUB, HUB, DATABASE, GATEWAY, LINK];

/// macOS allows 104 bytes with the end byte; the link checks this only after it reached its relay.
pub const SOCKET_PATH_LIMIT: usize = 103;

const TREE: &str = "database-tree";

/// The programs and the PostgreSQL tree that this run uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried {
    programs: PathBuf,
    tree: PathBuf,
}

impl Carried {
    #[must_use]
    pub const fn new(programs: PathBuf, tree: PathBuf) -> Self {
        Self { programs, tree }
    }

    /// The copy that `install` made below `folder`: `bin/` and `database-tree/`.
    #[must_use]
    pub fn installed_in(folder: &Path) -> Self {
        Self::new(folder.join("bin"), folder.join(TREE))
    }

    /// The programs beside `program`, which is in `<folder>/bin/`, and the tree in `<folder>`.
    /// `None` when `program` has no such folders above it.
    #[must_use]
    pub fn around(program: &Path) -> Option<Self> {
        Some(Self::installed_in(program.parent()?.parent()?))
    }

    #[must_use]
    pub fn programs(&self) -> &Path {
        &self.programs
    }

    #[must_use]
    pub fn tree(&self) -> &Path {
        &self.tree
    }

    #[must_use]
    pub fn program(&self, name: &str) -> PathBuf {
        let path = self.programs.join(name);
        #[cfg(windows)]
        let path = path.with_extension("exe");
        path
    }
}

fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// `anima-database serve` with its folders named, so that it reads nothing of the environment.
#[must_use]
pub fn database(carried: &Carried, folders: &Folders) -> Spec {
    let mut args = words(&["serve", "--tree"]);
    args.push(carried.tree().into());
    args.push("--root".into());
    args.push(folders.database().root().into());
    args.push("--socket-folder".into());
    args.push(folders.database().socket_folder().into());
    Spec {
        name: DATABASE,
        program: carried.program(DATABASE),
        args,
        env: Vec::new(),
    }
}

/// `anima-hub migrate` as the owner login (R-016).
#[must_use]
pub fn migration(carried: &Carried, folders: &Folders) -> Spec {
    Spec {
        name: "anima-hub migrate",
        program: carried.program(HUB),
        args: words(&["migrate"]),
        env: vec![(
            "ANIMA_DATABASE_URL_FILE",
            folders.database().url_file(Role::Owner).into(),
        )],
    }
}

/// The gateway on a loopback port that the operating system picks; its ready line names it.
#[must_use]
pub fn gateway(carried: &Carried) -> Spec {
    Spec {
        name: GATEWAY,
        program: carried.program(GATEWAY),
        args: words(&["listen", "127.0.0.1:0"]),
        env: Vec::new(),
    }
}

/// The hub as the runtime login.
#[must_use]
pub fn hub(carried: &Carried, folders: &Folders, listen: SocketAddr, gateway: SocketAddr) -> Spec {
    Spec {
        name: HUB,
        program: carried.program(HUB),
        args: Vec::new(),
        env: hub_environment(folders, listen, gateway),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "anima-link cannot start: its socket {} is {length} bytes and the limit is \
     {SOCKET_PATH_LIMIT}; use a hub folder with a shorter path",
    path.display()
)]
pub struct LongSocketPath {
    pub path: PathBuf,
    pub length: usize,
}

/// `anima-link hub` with its state below the hub root and the hub's socket as its target.
/// `paths` is passed as it is.
///
/// # Errors
/// [`LongSocketPath`] when a socket that the link or the hub makes cannot have its path.
pub fn link(
    carried: &Carried,
    folders: &Folders,
    paths: &LinkPaths,
) -> Result<Spec, LongSocketPath> {
    for path in [folders.link_control(), folders.link_socket()] {
        let length = path.as_os_str().len();
        if length > SOCKET_PATH_LIMIT {
            return Err(LongSocketPath { path, length });
        }
    }
    let mut args = words(&["hub", "-state"]);
    args.push(folders.link().into());
    args.push("-target".into());
    args.push(folders.link_socket().into());
    if let Some(relay) = &paths.relay {
        args.push("-relay".into());
        args.push(relay.into());
    }
    if let Some(controller) = &paths.controller {
        args.push("-relay-keys".into());
        args.push((&controller.address).into());
        args.push("-relay-keys-token-file".into());
        args.push((&controller.token_file).into());
    }
    if let Some(port) = paths.udp_port {
        args.push("-udp-port".into());
        args.push(port.to_string().into());
    }
    #[cfg(windows)]
    args.push("-stop-with-stdin".into());
    Ok(Spec {
        name: LINK,
        program: carried.program(LINK),
        args,
        env: Vec::new(),
    })
}

/// The hub of `spec` as the pool runs it; with no [`Pool`] option it stays a local hub (R-239).
/// With the cloud's key file it is hosted and refuses every password sign-in (HMD-038, HMD-039).
#[must_use]
pub fn hosted(mut spec: Spec, pool: &Pool, this_computer: Option<&Path>) -> Spec {
    if let Some(file) = &pool.cloud_key_file {
        spec.env.push(("ANIMA_HOSTED_CLOUD_KEY_FILE", file.into()));
    } else if let Some(daemon) = this_computer {
        // The one-click hub has no runner: the daemon of this computer runs its agent work (R-782).
        spec.env
            .push((this_computer::THIS_COMPUTER_DAEMON, daemon.into()));
    }
    if let Some(origin) = &pool.public_origin {
        spec.env.push(("ANIMA_PUBLIC_ORIGIN", origin.into()));
    }
    if let Some(root) = &pool.web_root {
        spec.env.push(("ANIMA_WEB_ROOT", root.into()));
    }
    if let Some(networks) = &pool.probe_deny {
        spec.env.push(("ANIMA_PROBE_DENY", networks.into()));
    }
    spec
}

/// What only a hub of the pool is told; all absent on the desktop.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pool {
    /// The file of the Anima.ing cloud's key (R-129): the hub runs in the hosted mode.
    pub cloud_key_file: Option<PathBuf>,
    /// The address at which a browser reaches the hub through the gateway (HMD-069).
    pub public_origin: Option<String>,
    /// The folder of the web client that the hub serves (HMD-059).
    pub web_root: Option<PathBuf>,
    /// The networks that the hub never reaches (R-030): the other hubs of the pool's bridge and
    /// its host. The hub reads and checks them; the program passes them as they are.
    pub probe_deny: Option<String>,
}

/// What the link is told about its paths to the devices; empty on the desktop.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkPaths {
    /// The relay, `HOST[:PORT]` with commas between more than one (HMD-076). With `None` the link
    /// keeps its saved relay, or at its first start takes the nearest shared one.
    pub relay: Option<String>,
    /// The controller that takes the hub's keys (HMD-094); only with a relay that needs one.
    pub controller: Option<RelayController>,
    /// The UDP port of the direct paths, which the router or the host opens (DRS-002). With `None`
    /// the link takes a random one.
    pub udp_port: Option<NonZeroU16>,
}

/// The relay controller of a relay that admits only known keys (HMD-094), as the link takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelayController {
    /// Its `https://` address. The link checks it.
    pub address: String,
    /// The file of this hub's token for it. Only the link reads the file.
    pub token_file: PathBuf,
}

/// A setting that is not here has the hub's default (K7).
fn hub_environment(
    folders: &Folders,
    listen: SocketAddr,
    gateway: SocketAddr,
) -> Vec<(&'static str, OsString)> {
    vec![
        (
            "ANIMA_DATABASE_URL_FILE",
            folders.database().url_file(Role::Hub).into(),
        ),
        ("ANIMA_KEY_FILE", folders.vault_key().into()),
        // The data keys and the file pieces, beside the key (K-E5 Section 1, K-E4 Section 9).
        ("ANIMA_DATA_KEY_DIR", folders.data_keys().into()),
        ("ANIMA_FILES_DIR", folders.files().into()),
        // The daemon releases that the hub keeps for its machines, below the root (ROL-008, ROL-053).
        ("ANIMA_RELEASE_STORE", folders.daemon_releases().into()),
        ("ANIMA_GUACD", gateway.to_string().into()),
        ("ANIMA_LOG", "info".into()),
        // Link mode (S5): loopback plain HTTP (NET-003) and the link's socket; ANIMA_PERMITTED_NETWORKS stays unset (NET-001).
        ("ANIMA_LISTEN", listen.to_string().into()),
        ("ANIMA_LINK_SOCKET", folders.link_socket().into()),
        // The link's control socket: invites and the device list (S6 Section 2.5).
        ("ANIMA_LINK_CONTROL", folders.link_control().into()),
    ]
}

/// Whether `line` is the link's ready line: slog text with `msg="the hub link is ready"`.
#[must_use]
pub fn link_is_ready(line: &str) -> Option<()> {
    let message = line.split_once(" msg=")?.1;
    message
        .starts_with("\"the hub link is ready\"")
        .then_some(())
}

#[must_use]
pub fn gateway_address(line: &str) -> Option<SocketAddr> {
    line.strip_prefix("anima-gateway: listening on ")?
        .parse()
        .ok()
}

#[must_use]
pub fn hub_address(line: &str) -> Option<SocketAddr> {
    let line: serde_json::Value = serde_json::from_str(line).ok()?;
    let fields = line.get("fields")?;
    (fields.get("message")?.as_str()? == "hub started")
        .then(|| fields.get("listen")?.as_str()?.parse().ok())?
}
