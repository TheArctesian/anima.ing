//! The requests, each one change of the record.
use std::collections::HashSet;

use serde_json::{Value, json};
use uuid::Uuid;

use super::{Running, Sharing};
use crate::{
    Error, Result,
    host::Host,
    network::Home,
    people::{Action, Change, Grant, Record, password},
    plan::{self, Fitness},
    request::Request,
};

/// Which change a request asks for, and the identifier for a safe second try.
pub(super) struct Asked {
    request_id: Option<Uuid>,
    action: Action,
    person: Option<Uuid>,
}

impl Asked {
    pub fn new(action: Action, person: Option<Uuid>, request_id: Option<Uuid>) -> Self {
        Self {
            request_id,
            action,
            person,
        }
    }
}

impl<H: Host> Sharing<H> {
    pub fn act(&mut self, request: Request) -> Result<Value> {
        match request {
            Request::List {} => self.list(),
            Request::SuggestPassword {} => Ok(json!({ "password": password::suggest()?.as_str() })),
            Request::Follow {} => Ok(json!({ "state": self.follow()? })),
            Request::AddPerson {
                name,
                password,
                folders,
                request_id,
            } => {
                let asked = Asked::new(Action::AddPerson, None, request_id);
                self.change(&asked, |now, next| {
                    now.end_earlier_access()?;
                    let folders = now.grants(folders, &[])?;
                    let key = password.key(&name)?;
                    next.add(name, key, folders).map(Some)
                })
            }
            Request::SetPassword {
                id,
                password,
                request_id,
            } => {
                let asked = Asked::new(Action::SetPassword, Some(id), request_id);
                self.change(&asked, |_, next| {
                    let person = next.person_mut(id)?;
                    person.key = password.key(&person.name)?;
                    Ok(Some(id))
                })
            }
            Request::SetFolders {
                id,
                folders,
                request_id,
            } => self.set_folders(id, folders, request_id),
            Request::RemovePerson {
                id,
                confirm,
                request_id,
            } => self.remove_person(id, &confirm, request_id),
            Request::SetNetwork {
                network,
                request_id,
            } => self.set_network(network, request_id),
            Request::PreviewPeople { record, folders } => self.preview_people(&record, &folders),
            Request::RestorePeople {
                record,
                folders,
                request_id,
            } => self.restore_people(&record, &folders, request_id),
        }
    }

    fn set_folders(
        &mut self,
        id: Uuid,
        folders: Vec<Grant>,
        request_id: Option<Uuid>,
    ) -> Result<Value> {
        let asked = Asked::new(Action::SetFolders, Some(id), request_id);
        self.change(&asked, |now, next| {
            let person = next.person_mut(id)?;
            person.folders = now.grants(folders, &person.folders)?;
            Ok(Some(id))
        })
    }

    fn remove_person(
        &mut self,
        id: Uuid,
        confirm: &str,
        request_id: Option<Uuid>,
    ) -> Result<Value> {
        let asked = Asked::new(Action::RemovePerson, Some(id), request_id);
        self.change(&asked, |_, next| {
            if next.person(id)?.name != confirm {
                return Err(Error::NotConfirmed);
            }
            next.people.retain(|person| person.id != id);
            Ok(Some(id))
        })
    }

    fn set_network(&mut self, network: Option<Home>, request_id: Option<Uuid>) -> Result<Value> {
        let asked = Asked::new(Action::SetNetwork, None, request_id);
        self.change(&asked, |now, next| {
            if let Some(home) = &network {
                now.require_here(home)?;
            }
            next.home = network;
            // What the router said before counts no more.
            now.at_home = None;
            Ok(None)
        })
    }

    /// A new person can get the account of a person who was removed. That one must have no access
    /// left, also when an earlier change could not end it.
    pub(super) fn end_earlier_access(&mut self) -> Result<()> {
        if matches!(self.running, Running::Unknown) {
            self.follow()?;
        }
        Ok(())
    }

    /// Save one change, and answer when what runs agrees with it. The same request again changes
    /// nothing more, and answers only when that is so.
    pub(super) fn change(
        &mut self,
        asked: &Asked,
        edit: impl FnOnce(&mut Self, &mut Record) -> Result<Option<Uuid>>,
    ) -> Result<Value> {
        let change = asked.request_id.map(|request_id| Change {
            request_id,
            action: asked.action,
            person: asked.person,
        });
        let done = change.map(|change| self.record.done(change)).transpose()?;
        let person = if let Some(done) = done.flatten() {
            done.person
        } else {
            let mut next = self.record.clone();
            let person = edit(self, &mut next)?;
            if let Some(change) = change {
                next.note(Change { person, ..change });
            }
            self.save(next)?;
            person
        };
        let state = self.follow()?;
        Ok(json!({ "id": person, "state": state }))
    }

    fn save(&mut self, next: Record) -> Result<()> {
        if let Err(error) = next.save(&self.paths.record) {
            // The last step can fail after the new record has its name. The drive decides.
            self.record = Record::load(&self.paths.record)?;
            // `StillOpen` would say that the change is saved. The state of the list has it.
            drop(self.follow());
            return Err(error);
        }
        self.record = next;
        Ok(())
    }

    /// Folders that a person may get. One that the person has can stay, whatever its state is.
    pub(super) fn grants(&self, wanted: Vec<Grant>, had: &[Grant]) -> Result<Vec<Grant>> {
        let folders = self.folders()?;
        let mut seen = HashSet::new();
        for grant in &wanted {
            if !seen.insert(grant.id) {
                return Err(Error::BadRequest("A folder is in the list two times."));
            }
            let mut known = folders.iter();
            let folder = known.find(|folder| folder.id == grant.id);
            let folder = folder.ok_or(Error::NotFound)?;
            if had.iter().any(|had| had.id == grant.id) {
                continue;
            }
            match plan::fitness(folder, &folders) {
                Fitness::Ready => (),
                Fitness::Removed => return Err(Error::InUse),
                Fitness::BadName => return Err(Error::BadFolderName),
            }
        }
        Ok(wanted)
    }

    /// The network is the one that the person saw.
    fn require_here(&self, home: &Home) -> Result<()> {
        let links = self.host.links()?;
        let mut links = links.iter();
        let link = links.find(|link| link.place.interface == home.interface);
        let router = link.map(|link| self.ask_router(link)).transpose()?;
        if router.flatten().as_ref() == Some(&home.router) {
            Ok(())
        } else {
            Err(Error::Changed)
        }
    }
}
