//! A2s. Snapshot the original operator's exact source submission without a queue path.
use super::{
    SourceBuildInput, SourceBuildStrategy, SourceBuildTarget, checkout_source, public_identity,
    recovery, request,
};
use crate::clock::Clock;
use crate::{
    engine::extensions,
    fleet::{
        access::{
            Identity,
            retained::{self, Session},
        },
        events::ClientAddr,
    },
    ids::{DeviceId, JobId},
    work::jobs::{self, CheckoutSource, NewJob},
};
use axum::http::StatusCode;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    input: Input,
    pub job: JobId,
    pub attempt: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    request: Uuid,
    repository: Uuid,
    commit: String,
    target: String,
    strategy: Option<String>,
    memory_mib: Option<u32>,
}

impl Input {
    fn normalized(&self) -> Option<SourceBuildInput> {
        if self.request.is_nil() || self.repository.is_nil() || self.commit == "0".repeat(40) {
            return None;
        }
        Some(SourceBuildInput {
            request: Some(self.request.to_string().into()),
            repository: self.repository.to_string().into(),
            commit: self.commit.clone(),
            memory_mib: self.memory_mib,
            target: match self.target.as_str() {
                "LINUX_X86_64" => SourceBuildTarget::X86_64,
                "LINUX_AARCH64" => SourceBuildTarget::Aarch64,
                _ => return None,
            },
            strategy: match self.strategy.as_deref().unwrap_or("AUTO") {
                "AUTO" => SourceBuildStrategy::Auto,
                "DOCKERFILE" => SourceBuildStrategy::Dockerfile,
                "RAILPACK" => SourceBuildStrategy::Railpack,
                _ => return None,
            },
        })
    }
}

#[derive(PartialEq)]
pub(crate) struct Binding {
    session: Session,
    source: CheckoutSource,
    asked: NewJob,
    pub device: DeviceId,
    pub architecture: &'static str,
}

async fn snapshot(db: &PgPool) -> Result<sqlx::Transaction<'_, sqlx::Postgres>, StatusCode> {
    const BUSY: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
    let mut tx = db.begin().await.map_err(|_| BUSY)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(|_| BUSY)?;
    Ok(tx)
}

impl Query {
    pub(crate) async fn observe(
        &self,
        db: &PgPool,
        caller: (&Identity, ClientAddr),
        clock: &dyn Clock,
    ) -> Result<Binding, StatusCode> {
        const ABSENT: StatusCode = StatusCode::NOT_FOUND;
        const BUSY: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
        let mut tx = snapshot(db).await?;
        let session = retained::session(&mut tx, caller.0, caller.1, clock.now())
            .await
            .map_err(|_| BUSY)?
            .ok_or(StatusCode::FORBIDDEN)?;
        extensions::require_on(&mut *tx, extensions::PROJECTS)
            .await
            .map_err(|error| match error {
                extensions::Error::Database(_) => BUSY,
                _ => ABSENT,
            })?;
        let input = self
            .input
            .normalized()
            .filter(|_| self.attempt > 0)
            .ok_or(ABSENT)?;
        let repository = self.input.repository.into();
        let target = recovery::current(&mut tx, repository)
            .await
            .map_err(|_| BUSY)?
            .ok_or(ABSENT)?;
        let source = jobs::SourceSubmission {
            request: self.input.request,
            repository,
            checkout: checkout_source(&target).map_err(|_| ABSENT)?,
            public_identity: public_identity(&target).map_err(|_| ABSENT)?,
            replay: true,
        };
        let wanted = request(&target, &input).map_err(|_| ABSENT)?;
        let device = jobs::retained_holder(
            &mut tx,
            session.operator,
            (wanted.clone(), &source),
            (self.job, self.attempt),
        )
        .await
        .map_err(|_| BUSY)?
        .ok_or(ABSENT)?;
        tx.commit().await.map_err(|_| BUSY)?;
        if session
            .expires
            .is_some_and(|deadline| clock.now() >= deadline)
        {
            return Err(StatusCode::FORBIDDEN);
        }
        Ok(Binding {
            session,
            asked: wanted,
            device,
            source: source.checkout.or(source.public_identity).ok_or(ABSENT)?,
            architecture: match input.target {
                SourceBuildTarget::X86_64 => "amd64",
                SourceBuildTarget::Aarch64 => "arm64",
            },
        })
    }
}
