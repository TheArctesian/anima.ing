//! A2n. The parent module is compiled only in Hub tests. Registration creates
//! no staging permission. The browser must opt in separately before any use.
mod joined;
mod tests;
pub(crate) use joined::register_service;

use crate::{
    clock::Clock,
    engine::extensions,
    fleet::access::{self, ClientAddr, Identity, SameOrigin},
    ids::{ProjectId, RepositoryId},
};
use sqlx::PgPool;
use uuid::Uuid;

/// Context from the trusted Hub edge. None of these values is a form field.
struct Browser<'a> {
    caller: &'a Identity,
    origin: Option<&'a SameOrigin>,
    peer: ClientAddr,
    hosted: bool,
    clock: &'a dyn Clock,
}

#[derive(Clone)]
struct Request {
    project: ProjectId,
    repository: RepositoryId,
    name: String,
    attempt: Uuid,
}

enum Action {
    Preview,
    Confirm(Uuid),
    Recover(Uuid),
}

#[derive(Debug, PartialEq, Eq)]
enum ResultId {
    Service(Uuid),
    Receipt(Uuid),
}

impl Request {
    // Exact project-local ASCII names avoid case folding or ambiguous whitespace.
    fn valid(&self) -> bool {
        let name = self.name.as_bytes();
        !self.attempt.is_nil()
            && !Uuid::from(self.project).is_nil()
            && !Uuid::from(self.repository).is_nil()
            && (1..=64).contains(&name.len())
            && name[0].is_ascii_alphanumeric()
            && name
                .iter()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
    }
}

impl Browser<'_> {
    async fn register(
        &self,
        pool: &PgPool,
        request: &Request,
        action: Action,
    ) -> Result<Option<ResultId>, access::Error> {
        if self.hosted
            || self.origin.is_none()
            || !request.valid()
            || !self.caller.is_person_in_browser()
        {
            return Ok(None);
        }
        let Some(operator) = self.caller.operator() else {
            return Ok(None);
        };
        let mut tx = pool.begin().await?;
        if !access::lock_factor_account(&mut tx, operator.id).await? {
            return Ok(None);
        }
        let Some(end) = access::lock_hosting_browser(&mut tx, self.caller).await? else {
            return Ok(None);
        };
        let evidence: Option<Vec<u8>> = sqlx::query_scalar(include_str!("registration/select.sql"))
            .bind(request.project)
            .bind(request.repository)
            .bind(operator.id)
            .bind(self.peer.0.to_canonical().to_string())
            .fetch_optional(&mut *tx)
            .await?;
        let Some(evidence) = evidence else {
            return Ok(None);
        };
        if let Err(error) = extensions::require_on(&mut *tx, extensions::PROJECTS).await {
            if let extensions::Error::Database(db) = error {
                return Err(db.into());
            }
            return Ok(None);
        }
        // Sample the clock after waiting for the locked eligibility records.
        let now = self.clock.now();
        if end <= now
            || self
                .caller
                .expires_at()
                .is_none_or(|deadline| deadline <= now)
        {
            return Ok(None);
        }
        let result = self
            .perform(&mut tx, request, (action, evidence, now))
            .await?;
        tx.commit().await?;
        Ok(result)
    }

    async fn perform(
        &self,
        db: &mut sqlx::PgConnection,
        request: &Request,
        (action, evidence, now): (Action, Vec<u8>, chrono::DateTime<chrono::Utc>),
    ) -> Result<Option<ResultId>, sqlx::Error> {
        let Some(operator) = self.caller.operator() else {
            return Ok(None);
        };
        let (statement, service) = match action {
            Action::Preview => (include_str!("registration/preview.sql"), None),
            Action::Confirm(id) => (include_str!("registration/write.sql"), Some(id)),
            Action::Recover(id) => (include_str!("registration/recover.sql"), Some(id)),
        };
        let mut query = sqlx::query_scalar(statement).bind(request.attempt);
        if let Some(id) = service {
            query = query.bind(id);
        }
        let id = query
            .bind(request.project)
            .bind(request.repository)
            .bind(&request.name)
            .bind(operator.id)
            .bind(self.caller.hosting_requester())
            .bind(evidence)
            .bind(now)
            .fetch_optional(db)
            .await?;
        Ok(id.map(|id| {
            if service.is_some() {
                ResultId::Receipt(id)
            } else {
                ResultId::Service(id)
            }
        }))
    }
}
