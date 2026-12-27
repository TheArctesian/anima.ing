//! The commands of `anima-local-hub` and their options.

use std::net::SocketAddr;
use std::num::NonZeroU16;
use std::path::PathBuf;

use anima_database::{LayoutError, Platform, UserFolders};
use anima_local_hub::account::Name;
use anima_local_hub::{Carried, Folders, LinkPaths, Pool, RelayController};
use clap::{Args, Parser, Subcommand};

use crate::LISTEN;

#[derive(Parser)]
#[command(name = "anima-local-hub", about = "The Anima hub on this computer")]
pub(crate) struct Arguments {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Start the hub's programs in order and keep them up until SIGTERM
    Run {
        #[command(flatten)]
        place: Place,
        /// Where the hub listens; a loopback address
        #[arg(long, default_value = LISTEN)]
        listen: SocketAddr,
        #[command(flatten)]
        programs: RunFiles,
    },
    /// Copy the programs out of the application and start the hub at each login
    Install {
        #[command(flatten)]
        place: Place,
        /// The PostgreSQL tree that the application carries
        #[arg(long)]
        tree: PathBuf,
        /// Where the hub listens, when it is not the default
        #[arg(long)]
        listen: Option<SocketAddr>,
        /// Put the programs of this application over installed ones of a higher version
        #[arg(long)]
        step_back: bool,
    },
    /// Replace the programs of the installed hub when the application carries other ones
    Update {
        #[command(flatten)]
        place: Place,
        /// The PostgreSQL tree that the application carries
        #[arg(long)]
        tree: PathBuf,
    },
    /// Stop the hub and remove its unit and programs; the database and the key stay
    Remove(Place),
    /// Print as JSON whether the hub is installed and runs, and its last state
    Status(Place),
    /// Print as JSON the live sessions and the builds of the running hub, or `null` when it does not run
    Busy(Place),
    /// Start the installed hub
    Start(Place),
    /// Stop the hub until `start` or the next login; it stays installed
    Stop(Place),
    /// Make a copy of the whole folder of the stopped hub, with a dump of its database
    Copy {
        #[command(flatten)]
        place: Place,
        /// The PostgreSQL tree: a folder with bin/, lib/ and share/
        #[arg(long)]
        tree: PathBuf,
        /// The folder of the copy; it must not exist
        #[arg(long)]
        to: PathBuf,
    },
    /// Check a copy that `copy` made: each file and the dump; it changes nothing
    CheckCopy {
        /// The folder of the copy
        copy: PathBuf,
        /// The PostgreSQL tree: a folder with bin/, lib/ and share/
        #[arg(long)]
        tree: PathBuf,
    },
    /// The operator account, through the installed hub; secrets pass on standard input
    Account {
        #[command(flatten)]
        place: Place,
        #[arg(value_enum)]
        verb: AccountVerb,
        /// The operator's name: for `totp-new` and `create`
        #[arg(value_parser = Name::parse)]
        name: Option<Name>,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum AccountVerb {
    /// One JSON line: the operator's name and whether TOTP is set, or null
    Status,
    /// One JSON line with a new TOTP secret and its URI; nothing is saved
    TotpNew,
    /// Make or replace the operator: password, secret and code on three lines of input
    Create,
}

#[derive(Args)]
pub(crate) struct Place {
    /// The hub's folder; the default is the application's folder of this user
    #[arg(long, requires = "socket_folder")]
    pub(crate) root: Option<PathBuf>,
    /// The folder for the database's Unix socket
    #[arg(long, requires = "root")]
    pub(crate) socket_folder: Option<PathBuf>,
}

impl Place {
    pub(crate) fn folders(&self) -> Result<Folders, LayoutError> {
        match (&self.root, &self.socket_folder) {
            (Some(root), Some(socket_folder)) => Folders::new(root.clone(), socket_folder.clone()),
            _ => Folders::for_user(
                Platform::HOST,
                &UserFolders {
                    home: std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                        .map_or_else(PathBuf::new, PathBuf::from),
                    #[cfg(windows)]
                    local_app_data: std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
                    xdg_data_home: std::env::var_os("XDG_DATA_HOME").map(PathBuf::from),
                    xdg_runtime_dir: std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from),
                },
            ),
        }
    }
}

/// Where the programs are, when they are not around this program as `install` puts them.
#[derive(Args)]
pub(crate) struct RunFiles {
    /// The folder with anima-hub, anima-database and anima-gateway
    #[arg(long, requires = "tree")]
    programs: Option<PathBuf>,
    /// The PostgreSQL tree: a folder with bin/, lib/ and share/
    #[arg(long, requires = "programs")]
    tree: Option<PathBuf>,
    /// The file of the Anima.ing cloud's key, on a hub of the pool only: the hub runs in the
    /// hosted mode (R-129). The hub refuses a path that is not absolute
    #[arg(long)]
    pub(crate) hosted_cloud_key_file: Option<PathBuf>,
    /// The address at which a browser reaches this hub through the gateway, on a hub of the
    /// pool only: `https://` and the host of the gateway. The hub refuses an address that is
    /// not an origin
    #[arg(long)]
    pub(crate) public_origin: Option<String>,
    /// The folder of the web client that the hub serves, on a hub of the pool only
    #[arg(long)]
    pub(crate) web_root: Option<PathBuf>,
    /// The networks that the hub never reaches, on a hub of the pool only: comma-separated
    /// CIDRs, such as the bridge of the containers and the address of the host (R-030). The hub
    /// refuses a list that is not networks; this program refuses an empty one, which the hub
    /// would read as no list at all
    #[arg(long, value_parser = denied_networks)]
    pub(crate) probe_deny: Option<String>,
    /// The relay of the link, in place of the nearest shared relay: `HOST[:PORT]`, with commas
    /// between more than one (HMD-076). The link checks it; this program refuses an empty value,
    /// which the link would read as no relay at all
    #[arg(long, value_parser = given_relay)]
    link_relay: Option<String>,
    /// The UDP port of the direct paths of the link, in place of a random one (DRS-002). Open it to
    /// the internet: a device behind a strict NAT then needs no relay
    #[arg(long)]
    link_udp_port: Option<NonZeroU16>,
    /// The address of the relay controller, for a relay that admits only known keys (HMD-094):
    /// the link sends the public keys of the hub there. This program refuses an empty value, as
    /// for `--link-relay`
    #[arg(long, requires = "relay_keys_token_file", value_parser = given_address)]
    relay_keys: Option<String>,
    /// The file of this hub's token for the relay controller. The link reads it; it is a secret
    #[arg(long, requires = "relay_keys")]
    relay_keys_token_file: Option<PathBuf>,
}

/// `text` unless it is blank: an unset variable in the unit of a hub of the pool must stop the
/// hub, not start it with no networks denied (R-030).
fn denied_networks(text: &str) -> Result<String, &'static str> {
    if text.trim().is_empty() {
        Err("give at least one network, such as 10.130.6.0/24")
    } else {
        Ok(text.to_owned())
    }
}

/// `text` unless it is blank: an unset variable in the unit of a paid hosted hub must stop the
/// hub, not leave it on a shared relay (HMD-075).
fn given_relay(text: &str) -> Result<String, &'static str> {
    if text.trim().is_empty() {
        Err("give a relay, such as relay.example.net:443")
    } else {
        Ok(text.to_owned())
    }
}

/// `text` unless it is blank, as for [`given_relay`]: a hub of a relay that admits only known
/// keys must not start with no controller.
fn given_address(text: &str) -> Result<String, &'static str> {
    if text.trim().is_empty() {
        Err("give the address of the relay controller, such as https://relay.example.net")
    } else {
        Ok(text.to_owned())
    }
}

impl RunFiles {
    /// What the link is told about its paths. The controller and its token file are given
    /// together or not at all (HMD-094).
    pub(crate) fn link_paths(&self) -> LinkPaths {
        let controller = self
            .relay_keys
            .clone()
            .zip(self.relay_keys_token_file.clone());
        LinkPaths {
            relay: self.link_relay.clone(),
            controller: controller.map(|(address, token_file)| RelayController {
                address,
                token_file,
            }),
            udp_port: self.link_udp_port,
        }
    }

    /// What only a hub of the pool is told.
    pub(crate) fn pool(&self) -> Pool {
        Pool {
            cloud_key_file: self.hosted_cloud_key_file.clone(),
            public_origin: self.public_origin.clone(),
            web_root: self.web_root.clone(),
            probe_deny: self.probe_deny.clone(),
        }
    }

    pub(crate) fn carried(self) -> Result<Carried, crate::Failure> {
        if let (Some(programs), Some(tree)) = (self.programs, self.tree) {
            return Ok(Carried::new(programs, tree));
        }
        Carried::around(&std::env::current_exe()?)
            .ok_or_else(|| "this program is not in a bin folder beside its PostgreSQL tree".into())
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser as _;

    use super::{Arguments, Command, denied_networks, given_relay};
    use anima_local_hub::{LinkPaths, RelayController};

    /// What `run` with `more` tells the link about its paths; `None` when `run` is refused.
    fn told(more: &[&str]) -> Option<LinkPaths> {
        match Arguments::try_parse_from(["anima-local-hub", "run"].iter().chain(more)) {
            Ok(Arguments {
                command: Command::Run { programs, .. },
            }) => Some(programs.link_paths()),
            _ => None,
        }
    }

    #[test]
    fn hmd_076_run_takes_the_relay_list_of_the_link_and_refuses_a_blank_one() {
        assert_eq!(told(&[]), Some(LinkPaths::default()));
        assert_eq!(
            told(&["--link-relay", "a.example:443,b.example:443"])
                .unwrap()
                .relay,
            Some("a.example:443,b.example:443".to_owned())
        );
        assert!(given_relay("").is_err());
        assert!(given_relay("  ").is_err());
    }

    #[test]
    fn hmd_094_run_takes_the_relay_controller_only_with_its_token_file() {
        let address = ["--relay-keys", "https://relay.example.net"];
        let token_file = ["--relay-keys-token-file", "/srv/hub/relay-token"];

        assert_eq!(
            told(&[address, token_file].concat()).unwrap().controller,
            Some(RelayController {
                address: "https://relay.example.net".to_owned(),
                token_file: "/srv/hub/relay-token".into(),
            })
        );
        assert_eq!(told(&address), None);
        assert_eq!(told(&token_file), None);
        assert_eq!(told(&[["--relay-keys", " "], token_file].concat()), None);
    }

    #[test]
    fn drs_002_run_takes_a_udp_port_for_the_link_and_refuses_what_is_no_port() {
        let port = told(&["--link-udp-port", "41641"]).unwrap().udp_port;

        assert_eq!(port.map(std::num::NonZeroU16::get), Some(41641));
        for bad in ["", "0", "65536", "any"] {
            assert_eq!(told(&["--link-udp-port", bad]), None, "{bad:?}");
        }
    }

    #[test]
    fn r_030_a_blank_list_of_denied_networks_is_refused() {
        assert!(denied_networks("").is_err());
        assert!(denied_networks("  ").is_err());
        assert_eq!(
            denied_networks("10.130.6.0/24,203.0.113.7/32"),
            Ok("10.130.6.0/24,203.0.113.7/32".to_owned())
        );
    }
}
