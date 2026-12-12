use chrono::{DateTime, Utc};
use daemon_core::wire::ContainerFollow;
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    fleet::events::{ClientAddr, Operator},
    ids::{DeviceId, TokenId},
};

use super::super::{ABSOLUTE, End, Owner, Read, Receipt};
use super::{Enrollment, Error, FollowRegistry, Shared, store};

pub(in crate::work::jobs) struct Scope(
    pub(in crate::work::jobs) TokenId,
    pub(in crate::work::jobs) Operator,
);

pub(in crate::work::jobs) enum Started {
    Receipt(ReceiptState),
    Conflict,
    Unavailable,
}

pub(in crate::work::jobs) struct ReceiptState {
    pub(in crate::work::jobs) receipt: Receipt,
    pub(in crate::work::jobs) state: Read,
}

impl FollowRegistry {
    pub(in crate::work::jobs) async fn start(
        &self,
        scope: Scope,
        (device, target, request): (DeviceId, ContainerFollow, Uuid),
        client: ClientAddr,
    ) -> Result<Started, Error> {
        let state = &self.0;
        let mut tx = state.db.begin().await?;
        let Some((enrollment, until)) = state
            .enrollments
            .current(&mut tx, device, (state.clock.now(), None))
            .await?
        else {
            return Ok(Started::Unavailable);
        };
        let Some(principal) = state.owner(&mut tx, (scope.0, scope.1.id)).await? else {
            return Ok(Started::Unavailable);
        };
        let owner = principal.owner;
        let deadline = principal.through(until);
        let now = state.now();
        if deadline <= now.0 {
            return Ok(Started::Unavailable);
        }
        let receipt = Receipt {
            id: Uuid::new_v4(),
            device,
            container: target.container,
            expires: now.0 + ABSOLUTE,
        };
        let tail = i16::try_from(target.tail).expect("the requested tail is bounded");
        let Some(row) = store::insert(&mut tx, (&receipt, tail, request), owner, now.0).await?
        else {
            return state
                .duplicate(
                    tx,
                    (request, &receipt, tail),
                    (owner, enrollment, deadline, client),
                )
                .await;
        };
        if deadline <= state.clock.now()
            || !state.follows.reserve((owner, receipt), enrollment, now)
        {
            return Ok(Started::Unavailable);
        }
        if let Err(error) = store::audit(&mut tx, &row, ((scope.1, client), now.0)).await {
            state.follows.end(row.id);
            return Err(error.into());
        }
        if deadline <= state.clock.now() {
            state.follows.end(row.id);
            return Ok(Started::Unavailable);
        }
        if let Err(error) = tx.commit().await {
            state.follows.end(row.id);
            return Err(error.into());
        }
        if deadline <= state.clock.now() {
            state.follows.end(row.id);
            return Ok(Started::Unavailable);
        }
        Ok(Started::Receipt(state.status(&row)))
    }

    pub(in crate::work::jobs) async fn status(
        &self,
        scope: Scope,
        request: Uuid,
    ) -> Result<Option<ReceiptState>, Error> {
        let state = &self.0;
        let mut tx = state.db.begin().await?;
        let Some((row, deadline)) = state
            .authorized(&mut tx, &scope, store::Lookup::Request(request))
            .await?
        else {
            tx.commit().await?;
            return Ok(None);
        };
        Ok((deadline > state.clock.now()).then(|| state.status(&row)))
    }

    pub(in crate::work::jobs) async fn page(
        &self,
        scope: Scope,
        id: Uuid,
        after: Option<&str>,
    ) -> Result<Option<ReceiptState>, Error> {
        let state = &self.0;
        let mut tx = state.db.begin().await?;
        let Some((row, deadline)) = state
            .authorized(&mut tx, &scope, store::Lookup::Follow(id))
            .await?
        else {
            tx.commit().await?;
            return Ok(None);
        };
        if deadline <= state.clock.now() {
            return Ok(None);
        }
        if row.reason().is_some() {
            return Ok(Some(state.status(&row)));
        }
        let Some(read) = state
            .follows
            .read((id, row.owner()), after, (deadline, || state.now()))
        else {
            return Ok(Some(state.status(&row)));
        };
        if let Read::Ended(reason) = read {
            state
                .finish(&mut tx, (id, reason), (Operator::hub(), store::HUB_ADDRESS))
                .await?;
            tx.commit().await?;
            if deadline <= state.clock.now() {
                return Ok(None);
            }
        }
        Ok((!matches!(read, Read::Invalid)).then(|| ReceiptState {
            receipt: row.receipt(),
            state: read,
        }))
    }

    pub(in crate::work::jobs) async fn stop(
        &self,
        scope: Scope,
        id: Uuid,
        client: ClientAddr,
    ) -> Result<Option<ReceiptState>, Error> {
        let state = &self.0;
        let mut tx = state.db.begin().await?;
        let Some((row, deadline)) = state
            .authorized(&mut tx, &scope, store::Lookup::Follow(id))
            .await?
        else {
            tx.commit().await?;
            return Ok(None);
        };
        if deadline <= state.clock.now() {
            return Ok(None);
        }
        if row.reason().is_some() {
            return Ok(Some(state.status(&row)));
        }
        let status = state.status(&row);
        if !state.follows.stop((id, row.owner())) {
            return Ok(Some(status));
        }
        state
            .finish(&mut tx, (id, End::Stopped), (scope.1, client))
            .await?;
        tx.commit().await?;
        Ok(Some(ReceiptState {
            receipt: row.receipt(),
            state: Read::Ended(End::Stopped),
        }))
    }
}

impl Shared {
    async fn duplicate(
        &self,
        mut tx: Transaction<'_, Postgres>,
        (request, receipt, tail): (Uuid, &Receipt, i16),
        (owner, enrollment, deadline, client): (Owner, Enrollment, DateTime<Utc>, ClientAddr),
    ) -> Result<Started, Error> {
        let duplicate =
            store::by_owner(&mut tx, (owner.token, store::Lookup::Request(request))).await?;
        let Some(old) = duplicate.filter(|row| row.owner() == owner) else {
            return Ok(Started::Unavailable);
        };
        if old.device_id != receipt.device || old.container != receipt.container || old.tail != tail
        {
            return Ok(Started::Conflict);
        }
        let saved = if self
            .follows
            .enrollment(old.id)
            .is_some_and(|initial| initial != enrollment)
        {
            self.finish(
                &mut tx,
                (old.id, End::HolderLost),
                (Operator::hub(), client),
            )
            .await?;
            ReceiptState {
                receipt: old.receipt(),
                state: Read::Ended(End::HolderLost),
            }
        } else {
            self.status(&old)
        };
        if deadline <= self.clock.now() {
            return Ok(Started::Unavailable);
        }
        tx.commit().await?;
        Ok(Started::Receipt(saved))
    }

    async fn authorized(
        &self,
        conn: &mut PgConnection,
        scope: &Scope,
        lookup: store::Lookup,
    ) -> Result<Option<(store::Row, DateTime<Utc>)>, Error> {
        let Some(row) = store::by_owner(conn, (scope.0, lookup)).await? else {
            return Ok(None);
        };
        // Device and enrollment lock before Access parent/child. The reader and holder recheck
        // the immutable owner and parent before touching the same ring.
        let expected = self.follows.enrollment(row.id);
        let enrollment = self
            .enrollments
            .current(conn, row.device_id, (self.clock.now(), expected))
            .await?;
        let Some((_, until)) = enrollment.filter(|(_, until)| *until > self.clock.now()) else {
            self.finish(
                conn,
                (row.id, End::HolderLost),
                (Operator::hub(), store::HUB_ADDRESS),
            )
            .await?;
            return Ok(None);
        };
        let Some(principal) = self
            .owner(conn, (scope.0, scope.1.id))
            .await?
            .filter(|principal| principal.owner == row.owner())
        else {
            return Ok(None);
        };
        // The initial receipt lookup may have waited behind a concurrent stop or revoke.
        let deadline = principal.through(until);
        Ok(store::by_owner_locked(conn, (scope.0, row.id))
            .await?
            .filter(|_| deadline > self.clock.now())
            .map(|row| (row, deadline)))
    }

    fn status(&self, row: &store::Row) -> ReceiptState {
        let state = if let Some(reason) = row.reason().or_else(|| self.follows.ended(row.id)) {
            Read::Ended(reason)
        } else if self.clock.now() >= row.expires_at {
            Read::Ended(End::Expired)
        } else {
            self.follows.live(row.id, || self.now()).unwrap_or_else(|| {
                Read::Ended(if row.claimed_at.is_some() {
                    End::SourceReset
                } else {
                    End::Unavailable
                })
            })
        };
        ReceiptState {
            receipt: row.receipt(),
            state,
        }
    }
}
