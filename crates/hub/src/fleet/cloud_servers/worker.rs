//! Sends the orders that wait (CVM-034) and follows each new server until it is a device of the hub. All that it needs is in the database,
//! so a hub that restarts goes on where it was.

use std::{collections::HashMap, net::IpAddr, time::Duration};

use tokio::{task::JoinHandle, time::MissedTickBehavior};

use super::{
    CloudServers, Error, first_boot,
    model::{Account, CloudServer, Stage, longest_unseen},
    providers::Followed,
    releases, store,
};
use crate::{
    fleet::{
        devices,
        events::{ClientAddr, Operator},
        link::graphql::Desk,
    },
    ids::{CloudAccountId, DeviceId},
};

const EVERY: Duration = Duration::from_secs(5);

const TOO_LATE: &str = "The server did not join this hub in 30 minutes. It can still run, and the \
                        provider bills it. Get a new install command and run it on the server, or \
                        delete the server here.";
const NOT_INSTALLED: &str = "The server did not join this hub in 30 minutes. Get a new install \
                             command and run it on the server.";
const NEVER_MADE: &str = "The provider did not answer the order and does not list the server. \
                          Delete it here, then make it again.";

#[must_use]
pub fn spawn(cloud: CloudServers) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(EVERY);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            if cloud.follow_all().await.is_err() {
                tracing::warn!(
                    job = "cloud_servers",
                    fault = "cloud_servers",
                    "scheduled job failed"
                );
            }
        }
    })
}

fn hub() -> (Operator, ClientAddr) {
    (Operator::hub(), ClientAddr(IpAddr::from([127, 0, 0, 1])))
}

const fn too_late(server: &CloudServer) -> &'static str {
    if server.is_imported() {
        NOT_INSTALLED
    } else {
        TOO_LATE
    }
}

impl CloudServers {
    /// One round. A server that fails does not stop the others.
    ///
    /// # Errors
    /// The database or the link of the hub cannot be read.
    pub async fn follow_all(&self) -> Result<(), Error> {
        self.send_waiting(&hub()).await?;
        let servers = store::unfinished(&self.db).await?;
        if servers.is_empty() {
            return Ok(());
        }
        let desk = self.desk(hub())?;
        let accounts: HashMap<CloudAccountId, Account> = (store::accounts(&self.db).await?)
            .into_iter()
            .map(|account| (account.id, account))
            .collect();
        for server in servers {
            let Some(account) = accounts.get(&server.account_id) else {
                continue;
            };
            let done = self.step(account, &server, &desk).await;
            let late = server.is_late(self.clock.now());
            let failed = match done {
                Ok(true) => None,
                Err(error) if !error.passes() => Some(error.words()),
                Ok(false) | Err(_) => late.then(|| too_late(&server).to_owned()),
            };
            if let Some(words) = failed {
                let failed = (Stage::Failed, Some(words.as_str()));
                store::set_stage(&self.db, server.id, failed).await?;
            }
        }
        Ok(())
    }

    /// `true` when the server is a device now.
    async fn step(
        &self,
        account: &Account,
        server: &CloudServer,
        desk: &Desk,
    ) -> Result<bool, Error> {
        if self.joined(server).await? {
            return Ok(true);
        }
        if server.state != Stage::Creating {
            return Ok(false);
        }
        let opened = self.opened(account).await?;
        let Some(id) = &server.provider_id else {
            let servers = self.noted(account, opened.servers().await).await?;
            return match servers.iter().find(|one| one.name == server.name) {
                Some(found) => {
                    store::set_made(&self.db, server.id, (&found.id, "")).await?;
                    Ok(false)
                }
                None if self.clock.now() - server.created_at > longest_unseen(account.provider) => {
                    Err(Error::Conflict(NEVER_MADE))
                }
                None => Ok(false),
            };
        };
        let followed = opened.follow(id, &server.follow).await;
        match self.noted(account, followed).await? {
            Followed::Wait(next) if next == server.follow => return Ok(false),
            Followed::Wait(next) => {
                store::set_follow(&self.db, server.id, &next).await?;
                return Ok(false);
            }
            Followed::Running => {}
            Followed::WantsInstall => {
                let programs = releases::newest(&*self.caller, &self.releases).await?;
                let admission = self.admitted(desk, server).await?;
                let script = first_boot::script(&programs, &admission.install_code())?;
                self.noted(account, opened.install(id, &script).await)
                    .await?;
            }
        }
        store::set_stage(&self.db, server.id, (Stage::Joining, None)).await?;
        Ok(false)
    }

    async fn joined(&self, server: &CloudServer) -> Result<bool, Error> {
        let Some(device) = self.own_device(server).await? else {
            return Ok(false);
        };
        store::set_joined(&self.db, server.id, device).await?;
        Ok(true)
    }

    /// The device that used an install code of the server. A different computer can have its name.
    pub(super) async fn own_device(&self, server: &CloudServer) -> Result<Option<DeviceId>, Error> {
        Ok(devices::of_install_claims(&self.db, &server.install_claims).await?)
    }
}
