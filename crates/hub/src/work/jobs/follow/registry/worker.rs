use daemon_core::{
    device_key::KeyId,
    wire::{
        Claim, ContainerFollow, HostWork, Lease, Limits, Switch, WorkKind, WorkOs, WorkReport,
        WorkState, WorkType,
        container_follow::{Accepted, Chunk},
    },
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    fleet::events::{ClientAddr, Operator},
    ids::DeviceId,
};

use super::super::{End, Holder};
use super::{Enrollment, Error, FollowRegistry, Shared, store};

pub(crate) enum FollowAnswer {
    Accepted(Accepted),
    Ended,
    Refused,
    Malformed,
}

impl FollowRegistry {
    pub(crate) async fn has_receipt(
        &self,
        id: Uuid,
        device: DeviceId,
    ) -> Result<bool, sqlx::Error> {
        let mut conn = self.0.db.acquire().await?;
        Ok(store::by_holder(&mut conn, id, device).await?.is_some())
    }

    pub(crate) async fn offer(
        &self,
        conn: &mut PgConnection,
        (device, signer, client): (DeviceId, &KeyId, ClientAddr),
        (claim, capable): (&Claim, bool),
    ) -> Result<Option<HostWork>, sqlx::Error> {
        self.offer_checked(conn, (device, signer, client), (claim, capable))
            .await
            .map_err(database)
    }

    async fn offer_checked(
        &self,
        conn: &mut PgConnection,
        (device, signer, client): (DeviceId, &KeyId, ClientAddr),
        (claim, capable): (&Claim, bool),
    ) -> Result<Option<HostWork>, Error> {
        let state = &self.0;
        let now = state.now();
        let current = state
            .enrollments
            .current(conn, device, (now.0, None))
            .await?;
        let enabled = capable
            && claim.os == WorkOs::Linux
            && claim.applications == Switch::On
            && !claim.unclean
            && claim.types.contains(&WorkType::ContainerFollow)
            && claim.kinds.contains(&WorkKind::Host);
        let current = current.filter(|(_, until)| *until > state.clock.now());
        let active = store::held(conn, device).await?;
        for row in active {
            let matches = current.is_some_and(|(enrollment, _)| {
                state
                    .follows
                    .owns_holder(row.id, &holder((device, signer), enrollment))
            });
            if !enabled
                || !matches
                || !claim
                    .holds
                    .iter()
                    .any(|hold| hold.id == row.id && hold.attempt == 1)
            {
                state
                    .finish(conn, (row.id, End::HolderLost), (Operator::hub(), client))
                    .await?;
            }
        }
        let Some((enrollment, expires)) = current.filter(|_| enabled) else {
            return Ok(None);
        };
        let Some(row) = store::next(conn, device, state.clock.now()).await? else {
            return Ok(None);
        };
        let answer = state
            .offer_row(conn, &row, (holder((device, signer), enrollment), expires))
            .await?;
        if answer.is_none() {
            state
                .finish(conn, (row.id, End::Unavailable), (Operator::hub(), client))
                .await?;
        }
        Ok(answer)
    }

    pub(crate) async fn chunk(
        &self,
        conn: &mut PgConnection,
        (device, signer, client): (DeviceId, &KeyId, ClientAddr),
        (id, chunk, fingerprint): (Uuid, Chunk, [u8; 32]),
    ) -> Result<FollowAnswer, sqlx::Error> {
        let state = &self.0;
        let Some(row) = store::by_holder(conn, id, device).await? else {
            return Ok(FollowAnswer::Refused);
        };
        let Some((holder, expires)) = state
            .authorize_holder(conn, &row, (signer, client))
            .await
            .map_err(database)?
        else {
            return Ok(FollowAnswer::Refused);
        };
        let result = state.follows.ingest(
            (id, &holder),
            (chunk, fingerprint),
            (expires, || state.now()),
        );
        match result {
            Ok((next_source_sequence, remaining_seconds)) => Ok(FollowAnswer::Accepted(Accepted {
                next_source_sequence,
                remaining_seconds,
            })),
            Err(End::HolderLost) => Ok(FollowAnswer::Refused),
            Err(reason) => {
                state
                    .finish(conn, (id, reason), (Operator::hub(), client))
                    .await
                    .map_err(database)?;
                Ok(FollowAnswer::Ended)
            }
        }
    }

    pub(crate) async fn worker_ended(
        &self,
        conn: &mut PgConnection,
        (device, signer, client): (DeviceId, &KeyId, ClientAddr),
        report: &WorkReport,
    ) -> Result<Option<FollowAnswer>, sqlx::Error> {
        let state = &self.0;
        let Some(row) = store::by_holder(conn, report.id, device).await? else {
            return Ok(None);
        };
        if report.attempt != 1
            || !report.state.is_final()
            || report.log.is_some()
            || report.progress.is_some()
        {
            return Ok(Some(FollowAnswer::Malformed));
        }
        let Some(_) = state
            .authorize_holder(conn, &row, (signer, client))
            .await
            .map_err(database)?
        else {
            return Ok(Some(FollowAnswer::Refused));
        };
        let reason = match report
            .result
            .as_ref()
            .and_then(|result| result.cause.as_deref())
        {
            Some("follow_target_lost") => End::TargetLost,
            Some("follow_source_reset") => End::SourceReset,
            Some("follow_holder_lost") => End::HolderLost,
            None if report.state == WorkState::Stopped => End::Stopped,
            _ => End::Unavailable,
        };
        state
            .finish(conn, (row.id, reason), (Operator::hub(), client))
            .await
            .map_err(database)?;
        Ok(Some(FollowAnswer::Ended))
    }
}

impl Shared {
    async fn offer_row(
        &self,
        conn: &mut PgConnection,
        row: &store::Row,
        (holder, expires): (Holder, chrono::DateTime<chrono::Utc>),
    ) -> Result<Option<HostWork>, Error> {
        let owner = row.owner();
        let Some(principal) = self
            .owner(conn, (owner.token, owner.operator))
            .await?
            .filter(|principal| principal.owner == owner)
        else {
            return Ok(None);
        };
        let deadline = principal.through(expires);
        let now = self.now();
        let Some(until) = self
            .follows
            .lease(row.id)
            .map(|until| until.min(deadline))
            .filter(|until| *until > now.0)
        else {
            return Ok(None);
        };
        if !self.follows.claim(row.id, holder, now) || !store::claimed(conn, row.id, now.0).await? {
            return Ok(None);
        }
        if until <= self.clock.now() {
            return Ok(None);
        }
        Ok(Some(HostWork {
            id: row.id,
            work_type: WorkType::ContainerFollow,
            kind: WorkKind::Host,
            attempt: 1,
            lease: Lease { until },
            limits: Limits {
                seconds: (row.expires_at - now.0)
                    .num_seconds()
                    .clamp(1, 900)
                    .cast_unsigned(),
                idle_seconds: 0,
                memory_bytes: 0,
                disk_bytes: 0,
                orphan_seconds: 0,
            },
            application_configuration_v1: false,
            application_apply_cancel_v1: false,
            project: None,
            secrets: Vec::new(),
            parameters: serde_json::to_value(ContainerFollow {
                container: row.container.clone(),
                tail: u16::try_from(row.tail).expect("receipt tail is in range"),
            })
            .expect("exact follow target serializes"),
        }))
    }

    async fn authorize_holder(
        &self,
        conn: &mut PgConnection,
        row: &store::Row,
        (signer, client): (&KeyId, ClientAddr),
    ) -> Result<Option<(Holder, chrono::DateTime<chrono::Utc>)>, Error> {
        if row.claimed_at.is_none() || row.reason().is_some() {
            return Ok(None);
        }
        let Some(expected) = self.follows.enrollment(row.id) else {
            return Ok(None);
        };
        let owner = row.owner();
        let current = self
            .enrollments
            .current(conn, row.device_id, (self.clock.now(), Some(expected)))
            .await?;
        let Some((enrollment, expires)) = current else {
            self.finish(conn, (row.id, End::HolderLost), (Operator::hub(), client))
                .await?;
            return Ok(None);
        };
        let holder = holder((row.device_id, signer), enrollment);
        if !self.follows.owns_holder(row.id, &holder) {
            return Ok(None);
        }
        let current = self
            .owner(conn, (owner.token, owner.operator))
            .await?
            .filter(|principal| principal.owner == owner)
            .map(|principal| principal.through(expires))
            .filter(|deadline| *deadline > self.clock.now());
        let Some(expires) = current else {
            self.finish(conn, (row.id, End::Expired), (Operator::hub(), client))
                .await?;
            return Ok(None);
        };
        Ok(Some((holder, expires)))
    }
}

fn holder((device, signer): (DeviceId, &KeyId), enrollment: Enrollment) -> Holder {
    Holder {
        device,
        enrollment,
        signer: signer.clone(),
        attempt: 1,
    }
}

fn database(error: Error) -> sqlx::Error {
    match error {
        Error::Database(error) => error,
        Error::Audit(_) => {
            sqlx::Error::Protocol("could not record container follow metadata".to_owned())
        }
    }
}
