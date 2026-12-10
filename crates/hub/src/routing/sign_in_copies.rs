//! The copies of sign-ins for the daemon routes and the push (K8 Section 14, TH205): wiring,
//! because the transport of a node is in `metrics` and the book of requests, the table of the
//! reported states and the runner are in `bots`. This keeps `metrics` from importing `bots`
//! (K3), as `schema::device_removal` and `schema::token_revocation` do for their two domains.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use daemon_core::wire::{SignInCopy, SignInRequest, SignIns, SignInsReceipt};
use sqlx::PgConnection;
use tokio::time::Instant;

use crate::{
    fleet::{
        bots::{
            runner::{channel::Link, on_channel},
            sign_ins::{
                requests::{CopyRequests, Delivery},
                sources,
            },
        },
        events::Bus,
        metrics::{AfterCommit, CopiesError, SignInCopies},
    },
    ids::DeviceId,
};

/// The hub's book of copy requests and its runner, as the daemon routes reach them.
pub struct BotSignIns {
    pub book: CopyRequests,
    pub runner: Link,
}

#[async_trait]
impl SignInCopies for BotSignIns {
    async fn wait(&self, device: DeviceId, held: Duration) -> Option<Option<SignInRequest>> {
        self.book.wait(device, held).await
    }

    fn deliver(&self, device: DeviceId, copy: &SignInCopy) -> bool {
        self.book.deliver(device, copy, Instant::now()) == Delivery::Broken
    }

    async fn record(
        &self,
        conn: &mut PgConnection,
        (bus, device, now): (&Bus, DeviceId, DateTime<Utc>),
        report: &SignIns,
    ) -> Result<(SignInsReceipt, AfterCommit), CopiesError> {
        let reported = sources::record_reported(conn, (bus, device), report, now).await?;
        let runner = self.runner.clone();
        let removed = reported.removed;
        let after: AfterCommit = Box::new(move || {
            for copy in &removed {
                runner.forget_sign_in(on_channel(copy.program), copy.copy);
            }
        });
        Ok((reported.receipt, after))
    }
}
