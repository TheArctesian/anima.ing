//! Safe receipt admission and the checked boundary of the volatile rings.

mod reader;
mod store;
mod worker;

use std::{future::Future, pin::Pin, sync::Arc, time::Instant};

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{End, Follows, Now, Owner};
use crate::{
    clock::Clock,
    fleet::events::{self, Bus, ClientAddr, Operator},
    ids::{DeviceId, TokenId},
};

pub(in crate::work::jobs) use reader::{ReceiptState, Scope, Started};
pub(crate) use worker::FollowAnswer;

/// An authenticator of one current enrollment, meaningful only in this Hub process.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct Enrollment([u8; 32]);

impl Enrollment {
    pub(crate) const fn verified(authenticator: [u8; 32]) -> Self {
        Self(authenticator)
    }

    pub(super) const fn authenticator(&self) -> &[u8; 32] {
        &self.0
    }
}

pub(crate) type EnrollmentResult = Result<Option<(Enrollment, DateTime<Utc>)>, sqlx::Error>;

pub(crate) trait EnrollmentCheck: Send + Sync {
    fn current<'a>(
        &'a self,
        conn: &'a mut PgConnection,
        device: DeviceId,
        deadline: (DateTime<Utc>, Option<Enrollment>),
    ) -> Pin<Box<dyn Future<Output = EnrollmentResult> + Send + 'a>>;
}

#[derive(Clone)]
pub(crate) struct FollowService(Arc<Shared>);

struct Shared {
    db: PgPool,
    bus: Bus,
    clock: Arc<dyn Clock>,
    enrollments: Arc<dyn EnrollmentCheck>,
    follows: Follows,
}

struct Principal {
    owner: Owner,
    expires: Option<DateTime<Utc>>,
}

impl Principal {
    fn through(&self, other: DateTime<Utc>) -> DateTime<Utc> {
        self.expires.map_or(other, |expires| expires.min(other))
    }
}

#[derive(Debug, thiserror::Error)]
pub(in crate::work::jobs) enum Error {
    #[error("follow database error")]
    Database(#[from] sqlx::Error),
    #[error("follow audit error")]
    Audit(#[from] events::Error),
}

impl FollowService {
    pub(crate) fn new(
        (db, bus, clock): (PgPool, Bus, Arc<dyn Clock>),
        enrollments: Arc<dyn EnrollmentCheck>,
    ) -> Self {
        Self(Arc::new(Shared {
            db,
            bus,
            clock,
            enrollments,
            follows: Follows::default(),
        }))
    }

    pub(crate) fn spawn_expiration(&self) {
        let state = Arc::downgrade(&self.0);
        let writer = state.clone();
        let (ended, mut received) = tokio::sync::mpsc::channel(32);
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_millis(200));
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tick.tick().await;
                let Some(state) = state.upgrade() else { break };
                let expired = state.follows.expire(state.now());
                for row in expired {
                    let _ = ended.try_send(row);
                }
            }
        });
        tokio::spawn(async move {
            while let Some((id, reason)) = received.recv().await {
                let Some(state) = writer.upgrade() else { break };
                if let Err(error) = state.finish_expired(id, reason).await {
                    tracing::warn!(%error, "could not record container follow expiry");
                }
            }
        });
    }
}

impl Shared {
    fn now(&self) -> Now {
        Now(self.clock.now(), Instant::now())
    }

    async fn finish_expired(&self, id: Uuid, reason: End) -> Result<(), Error> {
        let mut tx = self.db.begin().await?;
        self.finish(&mut tx, id, reason, (Operator::hub(), store::HUB_ADDRESS))
            .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn finish(
        &self,
        conn: &mut PgConnection,
        id: Uuid,
        reason: End,
        actor: (Operator, ClientAddr),
    ) -> Result<(), Error> {
        self.follows.end(id);
        let now = self.clock.now();
        if let Some(row) = store::end(conn, id, reason, now).await? {
            store::audit(conn, &self.bus, &row, (actor, now)).await?;
        }
        Ok(())
    }

    async fn owner(
        &self,
        conn: &mut PgConnection,
        (token, operator): (TokenId, crate::ids::OperatorId),
    ) -> Result<Option<Principal>, sqlx::Error> {
        let current =
            crate::fleet::access::current_follow_session(conn, (token, operator), self.clock.now())
                .await?;
        Ok(current
            .filter(|session| {
                session
                    .deadline
                    .is_none_or(|deadline| deadline > self.clock.now())
            })
            .map(|session| Principal {
                owner: Owner {
                    operator,
                    token,
                    parent: session.parent,
                },
                expires: session.deadline,
            }))
    }
}
