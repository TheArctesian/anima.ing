//! Servers that the account has and Anima did not make (CVM-033): a person adds one to the list,
//! with the device that it is already, or with a line that installs Anima on it. Nothing at the
//! provider changes.

use std::{collections::HashMap, net::IpAddr};

use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    CloudServers, Error, install_line,
    making::{MADE_HERE, NAME_RULE, ON_LINK},
    model::{Account, CloudServer, Stage, is_name, suggested},
    providers::Server,
    releases, store,
};
use crate::{
    fleet::{
        devices,
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
        link::graphql::{Admission, Desk, Record},
    },
    ids::{CloudServerId, DeviceId},
};

const NOT_THERE: &str = "The cloud account has no server with that ID.";
const IS_HERE: &str = "This server is in Anima already.";
const NAME_TAKEN: &str = "A different computer of this hub has the name of this server now. Take the \
                          server out of the list, then import it with a different name.";
const NAME_TAKEN_ORDERED: &str = "A device that did not use an install code of this server has its name now. Remove that \
                                  device in Devices, then get a new install command.";
const INSTALLS: &str = "Anima installs this server now. Wait until it is a device, or until it fails after \
                        30 minutes.";
const NOT_IMPORTED: &str = "Anima made this server. Delete it, or disconnect its account.";

/// A server of the account that is not in Anima.
pub(super) struct Found {
    pub server: Server,
    /// The device that has its public address.
    pub device: Option<DeviceId>,
}

pub(super) struct Imported {
    pub server: CloudServer,
    /// `None` for a server that was a device already.
    pub install: Option<Install>,
}

/// What a person takes to the server. The code is a secret, so no `Debug`.
pub(super) struct Install {
    pub line: String,
    pub code: Zeroizing<String>,
    pub expires: DateTime<Utc>,
}

fn is_same(known: &CloudServer, server: &Server) -> bool {
    match &known.provider_id {
        Some(id) => *id == server.id,
        // The order had no answer yet, so only its name is known.
        None => known.name == server.name,
    }
}

impl CloudServers {
    pub(super) async fn found(&self, account: &Account) -> Result<Vec<Found>, Error> {
        let servers = self.opened(account).await?.servers().await;
        let mut servers = self.noted(account, servers).await?;
        let known = store::servers_in(&self.db, account.id).await?;
        servers.retain(|server| !known.iter().any(|known| is_same(known, server)));
        servers.sort_by_key(|server| server.name.to_lowercase());
        let devices = self.devices_of(account, &servers).await?;
        let found = servers.into_iter().map(|server| Found {
            device: devices.get(&server.id).copied(),
            server,
        });
        Ok(found.collect())
    }

    /// Adds the server, or gives a new line for one in the list that is not a device.
    pub(super) async fn import(
        &self,
        account: &Account,
        (provider_id, name): (&str, Option<String>),
        by: Record,
    ) -> Result<Imported, Error> {
        let server = self.opened(account).await?.server(provider_id).await;
        let server = (self.noted(account, server).await?).ok_or(Error::NotFound(NOT_THERE))?;
        let known = store::servers_in(&self.db, account.id).await?;
        if let Some(known) = known.into_iter().find(|known| is_same(known, &server)) {
            return self.install_again((account, known), &server, by).await;
        }
        let device = self.device_of(account, &server).await?;
        let name = name.unwrap_or_else(|| suggested(&server.name));
        let desk = self.desk(by.who.clone())?;
        self.check_import_name(&desk, (&name, device)).await?;
        let line = match device {
            None => Some(self.line().await?),
            Some(_) => None,
        };
        let server = imported(account, server, (name, device), &by);
        self.keep_import(account, &server, &by).await?;
        let Some(line) = line else {
            return Ok(Imported {
                server,
                install: None,
            });
        };
        match self.admitted(&desk, &server).await {
            Ok(admission) => Ok(Imported {
                server,
                install: Some(install(&admission, line)),
            }),
            Err(error) => Err(self.not_ordered(&server, error).await),
        }
    }

    /// Takes an imported server out of the list. It stays at the provider and in Devices.
    pub(super) async fn forget(&self, id: CloudServerId, by: Record) -> Result<(), Error> {
        let server = self.server(id).await?;
        if !server.is_imported() {
            return Err(Error::Conflict(NOT_IMPORTED));
        }
        let account = self.account(server.account_id).await?;
        if server.state == Stage::Joining {
            let desk = self.desk(by.who.clone())?;
            desk.cancel_invites(&server.name)
                .await
                .map_err(Error::Link)?;
        }
        let mut tx = self.db.begin().await?;
        store::delete_server(&mut tx, server.id).await?;
        let entry = entry(
            &account,
            &server,
            (AuditAction::Delete, "Took out of Anima"),
        );
        by.trail().write(&mut tx, entry).await?;
        Ok(tx.commit().await?)
    }

    async fn install_again(
        &self,
        (account, known): (&Account, CloudServer),
        server: &Server,
        by: Record,
    ) -> Result<Imported, Error> {
        if known.device_id.is_some() {
            return Err(Error::Conflict(IS_HERE));
        }
        if !known.takes_install() {
            return Err(Error::Conflict(INSTALLS));
        }
        let desk = self.desk(by.who.clone())?;
        if let Some(device) = self.device_of(account, server).await? {
            // An open code would install Anima on the device a second time.
            desk.cancel_invites(&known.name)
                .await
                .map_err(Error::Link)?;
            store::set_joined(&self.db, known.id, device).await?;
            return Ok(Imported {
                server: self.server(known.id).await?,
                install: None,
            });
        }
        // A different computer can have joined with the name since the first code.
        for address in desk.addresses(&known.name).await.map_err(Error::Link)? {
            if (devices::at_host(&self.db, &address.to_string()).await?).is_some() {
                return Err(Error::Conflict(if known.is_imported() {
                    NAME_TAKEN
                } else {
                    NAME_TAKEN_ORDERED
                }));
            }
        }
        let line = self.line().await?;
        let admission = self.admitted(&desk, &known).await?;
        let server = store::wait_again(&self.db, known.id, by.now).await?;
        Ok(Imported {
            server,
            install: Some(install(&admission, line)),
        })
    }

    async fn device_of(
        &self,
        account: &Account,
        server: &Server,
    ) -> Result<Option<DeviceId>, Error> {
        let devices = self
            .devices_of(account, std::slice::from_ref(server))
            .await?;
        Ok(devices.into_values().next())
    }

    /// The device of each server, by the ID of the server: the one that has its public address. The
    /// device of a different server in the list does not count: a provider gives the address of a
    /// deleted server to a new one, and the old device still has it here.
    async fn devices_of(
        &self,
        account: &Account,
        servers: &[Server],
    ) -> Result<HashMap<String, DeviceId>, Error> {
        let addresses: Vec<String> = (servers.iter())
            .filter_map(|server| server.address.clone())
            .collect();
        let devices = devices::at_addresses(&self.db, &addresses).await?;
        let known = store::servers_with_device(&self.db, account.provider).await?;
        let of = |server: &Server| {
            let device = *devices.get(server.address.as_ref()?)?;
            // A second account can list the same server.
            let free =
                (known.iter()).all(|(id, tied)| *tied != device || id.as_ref() == Some(&server.id));
            free.then(|| (server.id.clone(), device))
        };
        Ok(servers.iter().filter_map(of).collect())
    }

    /// The link takes a computer off by its name, so a different computer must not have it.
    async fn check_import_name(
        &self,
        desk: &Desk,
        (name, device): (&str, Option<DeviceId>),
    ) -> Result<(), Error> {
        if !is_name(name) {
            return Err(Error::Input {
                field: "name",
                message: NAME_RULE,
            });
        }
        let mut on_link = desk.addresses(name).await.map_err(Error::Link)?;
        if let Some(device) = device {
            let mut conn = self.db.acquire().await?;
            let host = devices::host_in(&mut conn, device).await?;
            let own: Option<IpAddr> = host.parse().ok();
            on_link.retain(|address| Some(*address) != own);
        }
        if on_link.is_empty() {
            Ok(())
        } else {
            Err(Error::Conflict(ON_LINK))
        }
    }

    async fn line(&self) -> Result<String, Error> {
        let programs = releases::newest(&*self.caller, &self.releases).await?;
        releases::check_script(&*self.caller, (&self.releases, &programs)).await?;
        Ok(install_line::line(&programs, &self.releases))
    }

    async fn keep_import(
        &self,
        account: &Account,
        server: &CloudServer,
        by: &Record,
    ) -> Result<(), Error> {
        let mut tx = self.db.begin().await?;
        store::add_server(&mut tx, server).await.map_err(|error| {
            match error.as_database_error() {
                Some(cause) if cause.constraint() == Some("servers_imported") => {
                    Error::Conflict(IS_HERE)
                }
                Some(cause) if cause.is_unique_violation() => Error::Conflict(MADE_HERE),
                _ => Error::Database(error),
            }
        })?;
        let entry = entry(account, server, (AuditAction::Create, "Imported"));
        by.trail().write(&mut tx, entry).await?;
        Ok(tx.commit().await?)
    }
}

fn install(admission: &Admission, line: String) -> Install {
    Install {
        line,
        code: admission.install_code(),
        expires: admission.expires,
    }
}

/// With no price: the limits are on what Anima orders (CVM-031).
fn imported(
    account: &Account,
    server: Server,
    (name, device): (String, Option<DeviceId>),
    by: &Record,
) -> CloudServer {
    CloudServer {
        id: Uuid::now_v7().into(),
        account_id: account.id,
        provider_id: Some(server.id),
        name,
        location: server.location,
        server_type: server.server_type,
        image: String::new(),
        state: device.map_or(Stage::Joining, |_| Stage::Joined),
        follow: String::new(),
        fault: None,
        device_id: device,
        created_at: by.now,
        monthly: None,
        delete_at: None,
        idle_minutes: None,
        end_set_at: None,
        end_fault: None,
        end_tried_at: None,
        imported_as: Some(server.name),
        install_claims: Vec::new(),
        waits_since: None,
    }
}

fn entry(
    account: &Account,
    server: &CloudServer,
    (action, verb): (AuditAction, &str),
) -> TrailEntry {
    TrailEntry {
        source: Source::Access,
        severity: Severity::Info,
        device: None,
        message: format!(
            "{verb}: the server {} of the {} account {}.",
            server.name,
            account.provider.name(),
            account.label
        ),
        action,
        target: AuditTarget::CloudServer(server.id),
        change: json!({
            "account": account.label, "provider": account.provider.key(), "name": server.name,
            "importedAs": server.imported_as, "device": server.device_id,
        }),
    }
}
