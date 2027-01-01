//! The end of a server: first at the provider, then on the link, then here. A
//! step that fails leaves the rest as it is, and each step can run again.

use std::{net::IpAddr, time::Duration};

use chrono::{DateTime, Utc};
use serde_json::json;

use super::{
    CloudServers, Error, limits,
    model::{Account, CloudServer, Stage, longest_unseen},
    providers::{ProviderError, ServerAccount},
    store,
};
use crate::{
    fleet::{
        devices,
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
        link::graphql::Record,
    },
    ids::CloudServerId,
};

/// A running server of Proxmox stops before it is deleted.
const TRIES: usize = 20;
const BETWEEN: Duration = Duration::from_secs(2);

impl CloudServers {
    pub(crate) async fn server(&self, id: CloudServerId) -> Result<CloudServer, Error> {
        (store::server(&self.db, id).await?).ok_or(Error::no_server())
    }

    /// Deletes the server and its disk at the provider, takes it off the link and forgets it. Its
    /// device in the hub is the caller's to remove.
    pub(crate) async fn remove(&self, server: &CloudServer, by: Record) -> Result<(), Error> {
        let account = self.account(server.account_id).await?;
        let deleted = self.end_at_provider(&account, server, by.now).await?;
        if let Err(error) = self.leave_link(server, &by).await {
            if deleted {
                // The disk is gone, so the log says so now: the next try finds no server to delete.
                let mut tx = self.db.begin().await?;
                let entry = removed_entry(&account, server);
                by.trail().write(&mut tx, entry).await?;
                tx.commit().await?;
            }
            return Err(error);
        }
        let mut tx = self.db.begin().await?;
        let until = limits::billed_until(server, by.now);
        store::keep_billed(&mut tx, server, (by.now, until)).await?;
        store::delete_server(&mut tx, server.id).await?;
        let entry = removed_entry(&account, server);
        by.trail().write(&mut tx, entry).await?;
        Ok(tx.commit().await?)
    }

    /// Whether the provider had the server, and deleted it.
    async fn end_at_provider(
        &self,
        account: &Account,
        server: &CloudServer,
        now: DateTime<Utc>,
    ) -> Result<bool, Error> {
        // From here the hub never sends an order that waited.
        if store::orders::take(&self.db, server.id, now).await? {
            return Ok(false);
        }
        let deleted = {
            let opened = self.opened(account).await?;
            let late = now - server.created_at > longest_unseen(account.provider);
            match found(&*opened, server, late).await {
                Ok(Some(id)) => gone(&*opened, &id).await.map(|()| true),
                Ok(None) => Ok(false),
                Err(error) => Err(error),
            }
        };
        self.noted(account, deleted).await
    }

    async fn leave_link(&self, server: &CloudServer, by: &Record) -> Result<(), Error> {
        let desk = self.desk(by.who.clone())?;
        if !server.is_imported() || server.state == Stage::Joining {
            desk.cancel_invites(&server.name)
                .await
                .map_err(Error::Link)?;
        }
        let mut addresses = desk.addresses(&server.name).await.map_err(Error::Link)?;
        if let Some(device) = server.device_id {
            let mut conn = self.db.acquire().await?;
            let host = devices::host_in(&mut conn, device).await.ok();
            // A device that was renamed on the link has its address still.
            addresses = (host.and_then(|host| host.parse().ok()))
                .map_or(addresses, |address| vec![address]);
        }
        for address in addresses {
            if !self.is_its_address(server, address).await? {
                continue;
            }
            desk.revoke(address).await.map_err(Error::Link)?;
        }
        Ok(())
    }

    /// Whether the computer at the link address is the server. Its name does not say so: another
    /// computer or a phone can have it.
    async fn is_its_address(&self, server: &CloudServer, address: IpAddr) -> Result<bool, Error> {
        match devices::at_host(&self.db, &address.to_string()).await? {
            // The name was free when Anima ordered the server, which can be on the link and not yet
            // in Devices.
            None => Ok(!server.is_imported()),
            Some(device) if server.device_id.is_some() => Ok(server.device_id == Some(device)),
            Some(device) => Ok(self.own_device(server).await? == Some(device)),
        }
    }
}

/// The ID of the server at the provider, or `None` when it is gone.
async fn found(
    account: &dyn ServerAccount,
    server: &CloudServer,
    late: bool,
) -> Result<Option<String>, ProviderError> {
    let Some(id) = &server.provider_id else {
        // The order had no answer: the server is there under its name, or not at all.
        let listed = account.servers().await?;
        return match listed.into_iter().find(|one| one.name == server.name) {
            Some(found) => Ok(Some(found.id)),
            None if late => Ok(None),
            None => Err(ProviderError::Busy),
        };
    };
    match account.server(id).await? {
        None => Ok(None),
        // Proxmox gives the number of a deleted machine to the next one.
        Some(found) if found.name != server.name_at_provider() => {
            Err(ProviderError::Refused(format!(
                "The server with its ID is named {} there now, so Anima does not delete it. Delete it \
             at the provider if it is yours to delete.",
                found.name
            )))
        }
        Some(found) => Ok(Some(found.id)),
    }
}

async fn gone(account: &dyn ServerAccount, id: &str) -> Result<(), ProviderError> {
    let mut answer = account.delete(id).await;
    for _ in 1..TRIES {
        if answer != Err(ProviderError::Busy) {
            break;
        }
        tokio::time::sleep(BETWEEN).await;
        answer = account.delete(id).await;
    }
    answer
}

fn removed_entry(account: &Account, server: &CloudServer) -> TrailEntry {
    TrailEntry {
        source: Source::Access,
        severity: Severity::Warning,
        device: None,
        message: format!(
            "Deleted the server {} in the {} account {}.",
            server.name,
            account.provider.name(),
            account.label
        ),
        action: AuditAction::Delete,
        target: AuditTarget::CloudServer(server.id),
        change: json!({
            "account": account.label, "provider": account.provider.key(), "name": server.name,
        }),
    }
}
