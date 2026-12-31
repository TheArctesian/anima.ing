//! The record and what runs, changed together.
//!
//! A change is saved first, and then the gate and Samba follow the record. A start of the server
//! does the same, so a stop at any moment ends in the old or the new record. What cannot follow is
//! closed.
mod changes;
mod keys;
mod listing;
mod restoring;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod world;

use std::{
    fs::{self, Permissions},
    os::unix::fs::PermissionsExt as _,
    path::PathBuf,
    time::Duration,
};

use anima_os_folders::known::{self, Known};
use anima_os_maintenance::durable;
use serde::Serialize;

use crate::{
    Error, Result,
    host::Host,
    network::{Home, Link, Place},
    people::Record,
    plan::{self, Plan, gate, samba},
};

/// Samba sets the mode of this file each time that it opens it, so its unit can write in this
/// directory, and in none of the others.
const KEYS: &str = "keys/smbpasswd";
const KEYS_DIRECTORY: &str = "keys";
/// How long a silent router is borne. A look comes each 15 seconds, so the server is no more at home
/// after 45 to 60 seconds, however many requests come between.
const SILENCE: Duration = Duration::from_secs(45);

pub struct Paths {
    pub record: PathBuf,
    /// The record of the folders, and the directory that holds them.
    pub folders: (PathBuf, PathBuf),
    /// The files of Samba, with the directories `samba` and `keys`. They are gone after a stop.
    pub run: PathBuf,
}

/// What a person sees of the whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// No folder is shared with anybody.
    Off,
    /// Nobody chose the home network yet.
    NoNetwork,
    /// The server is not on the home network now.
    Away,
    On,
    /// Something of the server failed. Nothing is shared until it works again.
    Failed,
    /// Something of the server failed, and what was open before can still be open.
    StillOpen,
}

pub struct Sharing<H> {
    paths: Paths,
    host: H,
    record: Record,
    state: State,
    running: Running,
    /// The rules that are loaded.
    gate: Option<String>,
    /// Only while the router of the home network answers.
    at_home: Option<AtHome>,
    /// What Samba left in the directory of the passwords is still there.
    unclean: bool,
}

/// The server is at the network that a person chose.
struct AtHome {
    link: Link,
    /// When the router answered last.
    heard: Duration,
}

enum Running {
    /// At the start, and after a failure: Samba can still run with an earlier plan.
    Unknown,
    Nothing,
    Plan(Plan),
}

impl<H: Host> Sharing<H> {
    /// Nothing is shared before the first `follow`.
    pub fn open(paths: Paths, host: H) -> Result<Self> {
        Ok(Self {
            record: Record::load(&paths.record)?,
            paths,
            host,
            state: State::Off,
            running: Running::Unknown,
            gate: None,
            at_home: None,
            unclean: false,
        })
    }

    /// Make what runs agree with the record, the folders and the network.
    ///
    /// # Errors
    /// Samba runs with an earlier plan and the gate is open for it.
    pub fn follow(&mut self) -> Result<State> {
        self.state = State::Failed;
        match self.enforce() {
            Ok(state) => self.state = state,
            Err(error) => {
                eprintln!("anima-os-sharing: sharing ends: {error}");
                if let Err(Error::StillOpen) = self.close() {
                    self.state = State::StillOpen;
                    return Err(Error::StillOpen);
                }
            }
        }
        Ok(self.state)
    }

    /// # Errors
    /// Only a new start of the unit helps: systemd makes the directories again, and it can remove
    /// what this program has no right to remove.
    pub const fn require_clean(&self) -> Result<()> {
        if self.unclean {
            Err(Error::Unclean)
        } else {
            Ok(())
        }
    }

    fn enforce(&mut self) -> Result<State> {
        let nobody = self
            .record
            .people
            .iter()
            .all(|person| person.folders.is_empty());
        let folders = if nobody { Vec::new() } else { self.folders()? };
        let shares = plan::shares(&self.record.people, &folders);
        if shares.is_empty() {
            self.close()?;
            return Ok(State::Off);
        }
        let Some(home) = self.record.home.clone() else {
            self.close()?;
            return Ok(State::NoNetwork);
        };
        let Some(place) = self.place_at(&home)? else {
            self.close()?;
            return Ok(State::Away);
        };
        self.run(Plan::new(place, shares, &self.record.people))?;
        Ok(State::On)
    }

    fn folders(&self) -> Result<Vec<Known>> {
        let (record, root) = &self.paths.folders;
        Ok(known::read(record, root)?)
    }

    /// The place to share at, only when the server is at home now. Each look asks the router, since
    /// behind a switch another network can come with no change of the link.
    fn place_at(&mut self, home: &Home) -> Result<Option<Place>> {
        let before = self.at_home.take();
        let links = self.host.links()?;
        let mut links = links.into_iter();
        let Some(link) = links.find(|link| link.place.interface == home.interface) else {
            return Ok(None);
        };
        let before = before.filter(|at| at.link == link);
        let heard = if let Some(at) = before {
            let mut answer = self.host.router(&link)?;
            if answer.as_ref().is_some_and(|router| *router != home.router) {
                // One wrong answer must not end each connection. Silence after it is no excuse.
                answer = self.host.router(&link)?.or(answer);
            }
            match answer {
                Some(router) if router == home.router => self.host.now(),
                None if self.host.now().saturating_sub(at.heard) < SILENCE => at.heard,
                _ => return Ok(None),
            }
        } else {
            // Nothing passes until the router said who it is. Connections wait for that moment.
            let closed = gate::rules(None);
            let is_open = matches!(self.running, Running::Plan(_));
            if is_open && self.renew_gate(closed.clone()).is_err() {
                // Samba ran without a table, so each connection ends.
                self.running = Running::Unknown;
            }
            self.load_gate(closed)?;
            if self.ask_router(&link)?.as_ref() != Some(&home.router) {
                return Ok(None);
            }
            self.host.now()
        };
        let place = link.place.clone();
        self.at_home = Some(AtHome { link, heard });
        Ok(Some(place))
    }

    /// One lost packet on a Wi-Fi must not end each connection.
    fn ask_router(&self, link: &Link) -> Result<Option<String>> {
        for _ in 0..3 {
            if let Some(router) = self.host.router(link)? {
                return Ok(Some(router));
            }
        }
        Ok(None)
    }

    fn run(&mut self, plan: Plan) -> Result<()> {
        let rules = gate::rules(Some(&plan.place));
        let stands = self.host.runs() && self.has_own_keys();
        let old = match &self.running {
            Running::Plan(old) if stands => Some(old),
            _ => None,
        };
        let (adds, is_same) = (
            old.is_some_and(|old| plan.only_adds_to(old)),
            old == Some(&plan),
        );
        // Also when the gate is open already, because it closes by itself. Without our table only the
        // firewall of NixOS was in front of Samba, and who came then has to go.
        if adds && self.renew_gate(rules.clone()).is_ok() {
            if !is_same {
                self.write(&plan)?;
                self.host.reload()?;
                self.running = Running::Plan(plan);
            }
            return Ok(());
        }
        // What was taken away can be open in a connection, so each connection ends.
        self.close()?;
        // A write that fails can leave a part, which the next close takes away.
        self.running = Running::Unknown;
        self.write(&plan)?;
        self.load_gate(rules)?;
        self.host.start()?;
        self.running = Running::Plan(plan);
        Ok(())
    }

    /// Whether the passwords of Samba are still the ones of the record.
    fn has_own_keys(&self) -> bool {
        let Running::Plan(plan) = &self.running else {
            return false;
        };
        let file = keys::read(&self.paths.run.join(KEYS));
        file.is_some_and(|file| samba::has_keys(&file, &plan.accounts))
    }

    /// Close the gate and end Samba. One of the two is enough to end each connection.
    fn close(&mut self) -> Result<()> {
        if matches!(self.running, Running::Nothing) {
            return Ok(());
        }
        self.running = Running::Unknown;
        self.gate = None;
        let shut = self.load_gate(gate::rules(None));
        let stopped = self.host.stop();
        if shut.is_err() && stopped.is_err() {
            return Err(Error::StillOpen);
        }
        stopped?;
        self.unclean = keys::empty(&self.paths.run.join(KEYS_DIRECTORY)).is_err();
        self.require_clean()?;
        self.running = Running::Nothing;
        shut
    }

    /// # Errors
    /// The table is gone, or nothing can be loaded.
    fn renew_gate(&mut self, rules: String) -> Result<()> {
        self.gate = None;
        self.host.load_gate(&gate::renewal(&rules))?;
        self.gate = Some(rules);
        Ok(())
    }

    fn load_gate(&mut self, rules: String) -> Result<()> {
        if self.gate.as_ref() == Some(&rules) {
            return Ok(());
        }
        self.gate = None;
        self.host.load_gate(&rules)?;
        self.gate = Some(rules);
        Ok(())
    }

    fn write(&self, plan: &Plan) -> Result<()> {
        let at = |name: &str| self.paths.run.join(name);
        let (keys, people) = (at(KEYS), at("samba/people"));
        let configuration =
            samba::configuration(plan, &keys.to_string_lossy(), &people.to_string_lossy());
        // The configuration comes last: a share never names an account that has no password yet.
        // Avahi reads its file as an account of its own. The others are for root: Samba and systemd.
        for (path, text, mode) in [
            (&keys, samba::keys(&plan.accounts).as_str(), 0o600),
            (&people, &samba::people(&plan.accounts), 0o600),
            (&at("wsdd.env"), &samba::windows_discovery(plan), 0o600),
            (&at("avahi.conf"), &samba::apple_discovery(plan), 0o644),
            (&at("samba/smb.conf"), &configuration, 0o600),
        ] {
            durable::replace(path, text.as_bytes(), mode)?;
        }
        // The umask of the unit took the rights of others. Not for the passwords: Samba can put a
        // link in their place at any moment.
        fs::set_permissions(at("avahi.conf"), Permissions::from_mode(0o644))?;
        Ok(())
    }
}
