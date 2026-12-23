//! Deletes each server of a person's own cloud whose end came (CVM-032). The rules are in
//! `cloud_servers`; this file reads what the server did from the domains that know it, and removes
//! its device.

use std::{net::IpAddr, time::Duration};

use chrono::{DateTime, Utc};
use tokio::{task::JoinHandle, time::MissedTickBehavior};

use super::{Dependencies, device_removal::Removing};
use crate::{
    fleet::{
        agent_threads,
        cloud_servers::{Activity, CloudServer, CloudServers, Due, Error, due},
        events::{ClientAddr, Operator},
        link::graphql::Record,
        metrics,
        sessions::{self, Actor, Live},
    },
    ids::{CloudServerId, DeviceId},
    work::jobs,
};

const EVERY: Duration = Duration::from_mins(1);

/// The loop that ends the cloud servers. Each clone acts on the same servers.
#[derive(Clone)]
pub struct CloudServerEnds {
    cloud: CloudServers,
    live: Live,
    runner: crate::fleet::bots::runner::channel::Link,
}

/// What a server did cannot be read, so it stays.
#[derive(Debug, thiserror::Error)]
enum Unread {
    #[error(transparent)]
    Metrics(#[from] metrics::Error),
    #[error(transparent)]
    Sessions(#[from] sessions::Error),
    #[error(transparent)]
    Jobs(#[from] jobs::Error),
    #[error(transparent)]
    Threads(#[from] sqlx::Error),
}

impl CloudServerEnds {
    #[must_use]
    pub fn new(dependencies: &Dependencies) -> Self {
        Self {
            cloud: dependencies.cloud_servers(),
            live: dependencies.live.clone(),
            runner: dependencies.runner.clone(),
        }
    }

    #[must_use]
    pub fn spawn(self) -> JoinHandle<()> {
        tokio::spawn(async move {
            let mut ticks = tokio::time::interval(EVERY);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                ticks.tick().await;
                if self.round().await.is_err() {
                    tracing::warn!(
                        job = "cloud_server_ends",
                        fault = "cloud_servers",
                        "scheduled job failed"
                    );
                }
            }
        })
    }

    /// One round. A server that cannot be deleted does not stop the others.
    ///
    /// # Errors
    /// The servers cannot be read, or a refusal cannot be written down.
    pub async fn round(&self) -> Result<(), Error> {
        for server in self.cloud.with_end().await? {
            self.end(server.id).await?;
        }
        Ok(())
    }

    async fn end(&self, id: CloudServerId) -> Result<(), Error> {
        // Read again: the delete of a server before it can take a minute, and a person can have
        // changed the end since.
        let server = match self.cloud.server(id).await {
            Ok(server) => server,
            Err(Error::NotFound(_)) => return Ok(()),
            Err(error) => return Err(error),
        };
        let now = self.cloud.clock.now();
        if !self.is_over(&server, now).await {
            return Ok(());
        }
        if let Err(error) = self.cloud.remove(&server, self.record(now)).await {
            return (self.cloud)
                .end_failed(&server, &error, self.record(now))
                .await;
        }
        if let Some(device) = server.device_id
            && self.removing(now).remove(device).await.is_err()
        {
            tracing::error!(%device, "the device of a deleted cloud server stays in Devices");
        }
        Ok(())
    }

    /// A server whose work cannot be read is not over.
    async fn is_over(&self, server: &CloudServer, now: DateTime<Utc>) -> bool {
        let since = match due(server, now) {
            None => return false,
            Some(Due::Time) => return true,
            Some(Due::IdleSince(since)) => since,
        };
        let Some(device) = server.device_id else {
            return false;
        };
        match self.activity(device, (since, now)).await {
            Ok(activity) => activity.is_idle(),
            Err(error) => {
                tracing::warn!(%error, server = %server.id, "the work of a cloud server cannot be read");
                false
            }
        }
    }

    async fn activity(
        &self,
        device: DeviceId,
        span: (DateTime<Utc>, DateTime<Utc>),
    ) -> Result<Activity, Unread> {
        let db = &self.cloud.db;
        Ok(Activity {
            busiest_minute: metrics::busiest_minute(db, device, span).await?,
            at_work: sessions::is_open(db, device).await?
                || jobs::at_work(db, device).await?
                || agent_threads::at_work(db, device).await?,
        })
    }

    fn record(&self, now: DateTime<Utc>) -> Record {
        Record {
            pool: self.cloud.db.clone(),
            bus: self.cloud.bus.clone(),
            who: (Operator::hub(), here()),
            now,
        }
    }

    fn removing(&self, now: DateTime<Utc>) -> Removing {
        Removing {
            db: self.cloud.db.clone(),
            bus: self.cloud.bus.clone(),
            live: self.live.clone(),
            runner: Some(self.runner.clone()),
            by: Actor {
                operator: Operator::hub(),
                client: here(),
                at: now,
            },
        }
    }
}

const fn here() -> ClientAddr {
    ClientAddr(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))
}
