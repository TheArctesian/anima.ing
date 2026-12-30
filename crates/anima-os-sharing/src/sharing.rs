//! The record and what runs, changed together.
//!
//! A change is saved first, and then the gate and Samba follow the record. A start of the server
//! does the same, so a stop at any moment ends in the old or the new record. What cannot follow is
//! closed.
mod changes;
mod listing;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod world;

use std::path::PathBuf;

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

pub struct Paths {
    pub record: PathBuf,
    /// The record of the folders, and the directory that holds them.
    pub folders: (PathBuf, PathBuf),
    /// The files of Samba. They are gone after a stop.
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
}

pub struct Sharing<H> {
    paths: Paths,
    host: H,
    record: Record,
    state: State,
    running: Running,
    /// The rules that are loaded.
    gate: Option<String>,
    /// The last network at the chosen card, and its router. A change of the link asks again.
    judged: Option<(Link, String)>,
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
            judged: None,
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
                eprintln!("anima-os-sharing: nothing is shared: {error}");
                if let Err(Error::StillOpen) = self.close() {
                    return Err(Error::StillOpen);
                }
            }
        }
        Ok(self.state)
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

    /// The place to share at, only when the server is at home now.
    fn place_at(&mut self, home: &Home) -> Result<Option<Place>> {
        let links = self.host.links()?;
        let mut links = links.into_iter();
        let Some(link) = links.find(|link| link.place.interface == home.interface) else {
            self.judged = None;
            return Ok(None);
        };
        if self.judged.as_ref().is_none_or(|(seen, _)| *seen != link) {
            // Nothing passes until the router said who it is. Connections wait for that moment.
            self.load_gate(gate::rules(None))?;
            self.judged = None;
            let Some(router) = self.ask_router(&link)? else {
                return Ok(None);
            };
            self.judged = Some((link, router));
        }
        let at_home = self
            .judged
            .as_ref()
            .filter(|(_, router)| *router == home.router);
        Ok(at_home.map(|(link, _)| link.place.clone()))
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
        // Without our table only the firewall of NixOS is in front of Samba.
        let stands = self.host.has_gate() && self.host.runs();
        let old = match &self.running {
            Running::Plan(old) if stands => Some(old),
            _ => None,
        };
        if old.is_some_and(|old| plan.only_adds_to(old)) {
            if old != Some(&plan) {
                self.write(&plan)?;
                self.host.reload()?;
                self.running = Running::Plan(plan);
            }
            return self.load_gate(rules);
        }
        // What was taken away can be open in a connection, so each connection ends.
        self.close()?;
        self.write(&plan)?;
        self.running = Running::Unknown;
        self.load_gate(rules)?;
        self.host.start()?;
        self.running = Running::Plan(plan);
        Ok(())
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
        self.running = Running::Nothing;
        shut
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
        let (keys, people) = (at("keys"), at("people"));
        let configuration =
            samba::configuration(plan, &keys.to_string_lossy(), &people.to_string_lossy());
        // The configuration comes last: a share never names an account that has no password yet.
        for (path, text) in [
            (&keys, samba::keys(&plan.accounts).as_str()),
            (&people, &samba::people(&plan.accounts)),
            (&at("wsdd.env"), &samba::windows_discovery(plan)),
            (&at("avahi.conf"), &samba::apple_discovery(plan)),
            (&at("smb.conf"), &configuration),
        ] {
            durable::replace(path, text.as_bytes(), 0o600)?;
        }
        Ok(())
    }
}
