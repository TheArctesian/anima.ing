//! Sends the servers of an order to the provider, each one time. The database says which ones
//! wait, so a hub that stops in the middle goes on with the others.

use crate::{
    fleet::{
        cloud_servers::{
            CloudServers, Error,
            model::{Account, CloudServer},
            releases,
            store::{self, orders::OrderRow},
        },
        events::{ClientAddr, Operator},
    },
    ids::CloudServerId,
};

/// One order with no answer can mean that the provider is down, so the hub asks for no more.
const STOPPED: &str =
    "Anima did not order it, because the provider did not answer the order before it.";

impl CloudServers {
    /// Sends each server that waits. An order that fails does not stop the others.
    pub(in crate::fleet::cloud_servers) async fn send_waiting(
        &self,
        hub: &(Operator, ClientAddr),
    ) -> Result<(), Error> {
        for order in store::orders::waiting(&self.db).await? {
            let waiting = self.servers_that_wait(&order).await?;
            if let Err(error) = self.send(&order, &waiting, hub).await {
                for server in &waiting {
                    self.refuse_waiting(server, &error.words()).await?;
                }
            }
        }
        Ok(())
    }

    async fn servers_that_wait(&self, order: &OrderRow) -> Result<Vec<CloudServer>, Error> {
        let mut servers = Vec::new();
        for line in store::orders::lines(&self.db, order.id).await? {
            if let (Some(id), None) = (line.server_id, line.sent_at) {
                servers.extend(store::server(&self.db, id).await?);
            }
        }
        Ok(servers)
    }

    /// An error comes before the first server is sent.
    async fn send(
        &self,
        order: &OrderRow,
        waiting: &[CloudServer],
        hub: &(Operator, ClientAddr),
    ) -> Result<(), Error> {
        let account: Account = self.account(order.account_id).await?;
        let desk = self.desk(hub.clone())?;
        let programs = releases::newest(&*self.caller, &self.releases).await?;
        let mut answers = true;
        for server in waiting {
            if !answers {
                self.refuse_waiting(server, STOPPED).await?;
                continue;
            }
            if !store::orders::take(&self.db, server.id, self.clock.now()).await? {
                continue;
            }
            let one = order.asked.order(&server.name);
            match self.sent(&account, &desk, (server, &one, &programs)).await {
                Ok(id) => answers = id.is_some(),
                Err(error) => self.refuse(server.id, &error.words()).await?,
            }
        }
        Ok(())
    }

    /// Refuses a server only when nothing sent it.
    async fn refuse_waiting(&self, server: &CloudServer, fault: &str) -> Result<(), Error> {
        if store::orders::take(&self.db, server.id, self.clock.now()).await? {
            self.refuse(server.id, fault).await?;
        }
        Ok(())
    }

    async fn refuse(&self, server: CloudServerId, fault: &str) -> Result<(), Error> {
        let mut tx = self.db.begin().await?;
        store::orders::refuse(&mut tx, server, fault).await?;
        store::delete_server(&mut tx, server).await?;
        Ok(tx.commit().await?)
    }
}
