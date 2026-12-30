//! Enrolled daemon side of the local hosting control protocol.
mod adopted;
mod apply;
mod causes;
mod follow;
mod frames;
mod graphics;
mod owner;
mod pairing;
mod public;

pub(crate) use apply::{ApplyFiles, NotStaged, StagedApply, reason as apply_failure};
pub(crate) use follow::PreparedFollow;
pub(crate) use frames::read;
use frames::{frame, read_within, send};
pub(crate) use owner::Owner;
use std::time::Duration;

use anima_applications_wire::{
    Command, Decision, MAX_REPLY_BYTES, MAX_REQUEST_BYTES, Message, Reply,
};
use chrono::Utc;
use daemon_core::wire::{Held, Reported};
use serde_json::Value;
use tokio::{net::UnixStream, time};
use uuid::Uuid;

use crate::config::origin::Origin;
use causes::{container_refusal, failure};

const CONNECT: Duration = Duration::from_secs(3);
const PREPARATION: Duration = Duration::from_secs(24);
const OPERATION: Duration = Duration::from_secs(123);

/// The same enrolled identity sent with the probe and with each local item.
pub struct Client {
    device: String,
    hub: pairing::Hub,
    owner: Owner,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the applications socket is unavailable")]
    Connection,
    #[error("the applications socket is not of the user that the program runs as")]
    Owner,
    #[error("the applications socket sent an invalid result")]
    Protocol,
    #[error("the hub did not renew the lease for a start")]
    NotAuthorized,
}

/// A policy refusal is returned before the caller reports the item as preparing.
pub enum Offer {
    Ready(Prepared),
    Refused(String),
    Failed(String),
}

/// An offer accepted by the applications owner. Dropping it leaves Docker unchanged.
pub struct Prepared {
    item: Held,
    stream: UnixStream,
    hub: pairing::Hub,
}

/// Final local outcome after the daemon grants a start.
pub enum Outcome {
    Succeeded,
    /// The end of an `application_remove`, with what it took away.
    Removed(daemon_core::wire::Removed),
    Failed(String),
}

impl Client {
    /// Creates the K10 pair for an HTTPS or installed private-link enrollment.
    pub(crate) async fn enrolled(origin: &Origin, device: Uuid) -> Option<Self> {
        Self::of(Owner::of_this_computer()?, origin, device).await
    }

    pub(crate) async fn of(owner: Owner, origin: &Origin, device: Uuid) -> Option<Self> {
        if device.is_nil() {
            return None;
        }
        Some(Self {
            hub: pairing::Hub::enrolled(origin).await?,
            device: device.to_string(),
            owner,
        })
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn worker(origin: &str, device: Uuid) -> Option<Self> {
        daemon_core::source_jobs::link_fingerprint(origin)?;
        Some(Self {
            owner: Owner::of_this_computer()?,
            device: device.to_string(),
            hub: pairing::Hub::Worker(origin.to_owned()),
        })
    }

    pub(crate) fn journal_origin(&self) -> &str {
        self.hub.journal()
    }

    pub(crate) async fn current(&self) -> bool {
        self.hub.current().await
    }

    /// Check the current pairing before the daemon advertises an application capability.
    pub async fn paired(&self) -> bool {
        matches!(
            self.exchange(Command::Probe, CONNECT).await,
            Ok((_, Reply::Paired))
        )
    }

    /// Ask the applications owner to inspect and hold a plan without starting it.
    ///
    /// # Errors
    /// The socket is unavailable, owned by another user, or violates the framing protocol.
    pub async fn prepare(&self, item: &Value) -> Result<Offer, Error> {
        let identity = identity(item)?;
        let (stream, reply) = self.offer(item).await?;
        match reply {
            Reply::Ready => Ok(Offer::Ready(Prepared {
                item: identity,
                stream,
                hub: self.hub.clone(),
            })),
            Reply::Refused { cause } => Ok(Offer::Refused(container_refusal(&cause).to_owned())),
            Reply::Failed { cause } => Ok(Offer::Failed(failure(&cause).to_owned())),
            _ => Err(Error::Protocol),
        }
    }

    async fn offer(&self, item: &Value) -> Result<(UnixStream, Reply), Error> {
        self.offer_configuration(item, false)
            .await
            .map(|(stream, reply, _)| (stream, reply))
    }

    async fn offer_configuration(
        &self,
        item: &Value,
        permitted: bool,
    ) -> Result<(UnixStream, Reply, bool), Error> {
        if !self.current().await {
            return Err(Error::Connection);
        }
        let mut item = item.clone();
        let offered = item
            .as_object_mut()
            .and_then(|job| job.remove("applicationConfigurationV1"))
            .is_some_and(|flag| flag == true);
        let configured = permitted
            && offered
            && matches!(
                self.exchange(Command::ProbeConfigurationV1, CONNECT).await,
                Ok((_, Reply::ConfigurationV1Available))
            );
        let json = serde_json::to_string(&item).map_err(|_| Error::Protocol)?;
        if json.len() > anima_applications_wire::MAX_ITEM_BYTES {
            return Err(Error::Protocol);
        }
        let command = if configured {
            Command::ItemWithConfigurationV1 { json }
        } else {
            Command::Item { json }
        };
        let (stream, reply) = self.exchange(command, PREPARATION).await?;
        Ok((stream, reply, configured))
    }

    async fn exchange(
        &self,
        command: Command,
        deadline: Duration,
    ) -> Result<(UnixStream, Reply), Error> {
        let mut stream = time::timeout(CONNECT, self.owner.connect())
            .await
            .map_err(|_| Error::Connection)??;
        let message = Message {
            origin: self.hub.wire().to_owned(),
            device: self.device.clone(),
            command,
        };
        let reply = time::timeout(deadline, async {
            send(&mut stream, &message, MAX_REQUEST_BYTES).await?;
            read(&mut stream).await
        })
        .await
        .map_err(|_| Error::Connection)??;
        Ok((stream, reply))
    }
}

impl Prepared {
    /// The one attempt this socket can start.
    #[must_use]
    pub const fn item(&self) -> Held {
        self.item
    }

    /// Send the start only after the hub accepted the running report for this attempt.
    ///
    /// # Errors
    /// The hub stopped the item, its lease expired, or the socket returned an invalid result.
    /// A transport error after the start is ambiguous and the caller must never resend the item.
    pub(crate) async fn start(mut self, acknowledgement: Reported) -> Result<Outcome, Error> {
        if acknowledgement.stop.is_some()
            || !self.hub.current().await
            || acknowledgement.lease.until <= Utc::now()
        {
            return Err(Error::NotAuthorized);
        }
        time::timeout(OPERATION, async {
            send(&mut self.stream, &Decision::Start, MAX_REPLY_BYTES).await?;
            match read(&mut self.stream).await? {
                Reply::Succeeded => Ok(Outcome::Succeeded),
                Reply::Removed { removed } => Ok(Outcome::Removed(removed_of(&removed))),
                Reply::Failed { cause } => Ok(Outcome::Failed(failure(&cause).to_owned())),
                _ => Err(Error::Protocol),
            }
        })
        .await
        .map_err(|_| Error::Connection)?
    }
}

fn removed_of(removed: &anima_applications_wire::Removed) -> daemon_core::wire::Removed {
    let freed = |count: anima_applications_wire::Count| daemon_core::wire::Freed {
        count: count.count,
        bytes: count.bytes,
    };
    daemon_core::wire::Removed {
        containers: freed(removed.containers),
        networks: freed(removed.networks),
        volumes: removed.volumes.map(freed),
        images: removed.images.map(freed),
    }
}

pub(crate) fn identity(item: &Value) -> Result<Held, Error> {
    if !matches!(
        item["type"].as_str(),
        Some(
            "container_action"
                | "container_follow"
                | "application_apply"
                | "application_back"
                | "application_remove"
                | "docker_prune"
                | "adopted_apply",
        )
    ) || item["kind"] != "host"
        || item["attempt"] != 1
    {
        return Err(Error::Protocol);
    }
    let id = item["id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .filter(|id| !id.is_nil())
        .ok_or(Error::Protocol)?;
    Ok(Held { id, attempt: 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;
    use daemon_core::wire::{Lease, StopOrder, StopReason};
    use tokio::io::AsyncReadExt as _;

    #[tokio::test]
    async fn only_a_current_running_acknowledgement_can_start_a_prepared_action() {
        let now = Utc::now();
        let current = Reported {
            lease: Lease {
                until: now + TimeDelta::seconds(90),
            },
            stop: None,
            log_end: None,
        };
        let stopped = Reported {
            stop: Some(StopOrder {
                reason: StopReason::Operator,
            }),
            ..current
        };
        let expired = Reported {
            lease: Lease { until: now },
            ..current
        };
        let item = Held {
            id: Uuid::now_v7(),
            attempt: 1,
        };
        let hub = pairing::Hub::enrolled(&Origin::default_hub())
            .await
            .unwrap();
        for withheld in [stopped, expired] {
            let (stream, mut owner) = UnixStream::pair().unwrap();
            assert!(matches!(
                Prepared {
                    item,
                    stream,
                    hub: hub.clone()
                }
                .start(withheld)
                .await,
                Err(Error::NotAuthorized)
            ));
            let mut sent = Vec::new();
            owner.read_to_end(&mut sent).await.unwrap();
            assert_eq!(sent, Vec::<u8>::new());
        }

        let (stream, mut owner) = UnixStream::pair().unwrap();
        let fake_owner = async {
            let length = owner.read_u32().await.unwrap() as usize;
            let mut decision = vec![0; length];
            owner.read_exact(&mut decision).await.unwrap();
            assert!(matches!(
                serde_json::from_slice::<Decision>(&decision).unwrap(),
                Decision::Start
            ));
            send(&mut owner, &Reply::Succeeded, MAX_REPLY_BYTES)
                .await
                .unwrap();
        };
        let (result, ()) = tokio::join!(Prepared { item, stream, hub }.start(current), fake_owner);
        assert!(matches!(result, Ok(Outcome::Succeeded)));
    }
}
