pub(in crate::work::domains) mod preview;

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::{
    super::{credentials, store::Principal},
    guidance::Guidance,
};
use crate::{clock::Clock, config::Config, ids::TokenId};

const LIFETIME: TimeDelta = TimeDelta::minutes(30);
const FIELDS: &str =
    "id, connection_id, requester_id, expected_revision, target, digest, expires_at,
                       confirmed_revision, confirmed_at";
const SELECTED_ZONE: &str = "select zone from hosting_domains.requests
    where id = $1 and operator_id = $2 and (requester_id = $3 or $4) and zone is not null";

#[derive(Clone, Copy)]
pub(in crate::work::domains) struct Context<'a> {
    pub config: &'a Config,
    pub clock: &'a dyn Clock,
}

#[derive(Clone, Copy)]
pub(in crate::work::domains) struct Draft {
    pub connection: Uuid,
    pub expected: Option<i32>,
}

pub(in crate::work::domains) struct Decision<'a> {
    pub draft: Draft,
    pub request: Uuid,
    pub digest: &'a str,
}

struct Pending<'a> {
    draft: Draft,
    guidance: &'a Guidance,
}

#[derive(FromRow)]
pub(in crate::work::domains) struct Proposal {
    pub id: Uuid,
    pub connection_id: Uuid,
    pub requester_id: Option<TokenId>,
    pub expected_revision: Option<i32>,
    pub target: Option<String>,
    pub digest: String,
    pub expires_at: DateTime<Utc>,
    pub confirmed_revision: Option<i32>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

pub(in crate::work::domains) struct Inspection {
    pub zone: String,
    pub current: Option<Proposal>,
    pub proposal: Option<Proposal>,
}

#[derive(Debug, thiserror::Error)]
pub(in crate::work::domains) enum Error {
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error("No such selected zone or ingress proposal.")]
    Missing,
    #[error("The reviewing browser session is no longer signed in.")]
    ReviewerUnavailable,
    #[error("The requester is no longer authorized.")]
    RequesterUnavailable,
    #[error("The ingress proposal expired.")]
    Expired,
    #[error("The proposal revision or Hub configuration changed. Review a fresh proposal.")]
    Changed,
    #[error("This connection cannot add another revision.")]
    RevisionExhausted,
    #[error("Too many pending ingress proposals.")]
    Quota,
}

async fn selected_zone(
    db: &mut PgConnection,
    who: Principal,
    id: Uuid,
    locked: bool,
) -> Result<Option<String>, Error> {
    let statement = if locked {
        format!("{SELECTED_ZONE} for update")
    } else {
        SELECTED_ZONE.into()
    };
    Ok(sqlx::query_scalar(&statement)
        .bind(id)
        .bind(who.operator)
        .bind(who.requester)
        .bind(who.browser)
        .fetch_optional(db)
        .await?)
}

async fn current(db: &mut PgConnection, connection: Uuid) -> Result<Option<Proposal>, Error> {
    let statement = format!(
        "select {FIELDS} from hosting_domains.ingress_requests
         where connection_id = $1 and confirmed_revision is not null
         order by confirmed_revision desc limit 1"
    );
    Ok(sqlx::query_as(&statement)
        .bind(connection)
        .fetch_optional(db)
        .await?)
}

async fn proposal(
    db: &mut PgConnection,
    who: Principal,
    connection: Uuid,
    id: Uuid,
) -> Result<Option<Proposal>, Error> {
    let statement = format!(
        "select {FIELDS} from hosting_domains.ingress_requests
         where connection_id = $1 and id = $2 and (requester_id = $3 or $4)"
    );
    Ok(sqlx::query_as(&statement)
        .bind(connection)
        .bind(id)
        .bind(who.requester)
        .bind(who.browser)
        .fetch_optional(db)
        .await?)
}

pub(in crate::work::domains) async fn inspect(
    db: &PgPool,
    who: Principal,
    connection: Uuid,
    request: Option<Uuid>,
) -> Result<Option<Inspection>, Error> {
    let mut tx = db.begin().await?;
    sqlx::query("set transaction isolation level repeatable read read only")
        .execute(&mut *tx)
        .await?;
    let Some(zone) = selected_zone(&mut tx, who, connection, false).await? else {
        return Ok(None);
    };
    let current = current(&mut tx, connection).await?;
    let proposal = match request {
        Some(id) => proposal(&mut tx, who, connection, id).await?,
        None => None,
    };
    tx.commit().await?;
    Ok(Some(Inspection {
        zone,
        current,
        proposal,
    }))
}

pub(in crate::work::domains) async fn prepare(
    db: &PgPool,
    who: Principal,
    draft: Draft,
    ctx: Context<'_>,
) -> Result<(String, Proposal), Error> {
    let mut tx = db.begin().await?;
    let tokens = credentials::lock(&mut tx, who, None).await?;
    let zone = selected_zone(&mut tx, who, draft.connection, true)
        .await?
        .ok_or(Error::Missing)?;
    let now = ctx.clock.now();
    if !tokens
        .iter()
        .any(|token| token.represents(Some(who.requester), now))
    {
        return Err(Error::RequesterUnavailable);
    }
    check_revision(&mut tx, draft).await?;
    let guidance = Guidance::derive(ctx.config, &zone, draft.expected);
    let pending = Pending {
        draft,
        guidance: &guidance,
    };
    let proposal = insert(&mut tx, who.requester, pending, now).await?;
    tx.commit().await?;
    Ok((zone, proposal))
}

async fn insert(
    db: &mut PgConnection,
    requester: TokenId,
    pending: Pending<'_>,
    now: DateTime<Utc>,
) -> Result<Proposal, Error> {
    let Pending { draft, guidance } = pending;
    sqlx::query(
        "delete from hosting_domains.ingress_requests
        where connection_id = $1 and confirmed_revision is null and expires_at <= $2",
    )
    .bind(draft.connection)
    .bind(now)
    .execute(&mut *db)
    .await?;
    let pending = sqlx::query_scalar::<_, i64>(
        "select count(*) from hosting_domains.ingress_requests
        where connection_id = $1 and confirmed_revision is null",
    )
    .bind(draft.connection)
    .fetch_one(&mut *db)
    .await?;
    if pending >= 50 {
        return Err(Error::Quota);
    }
    let statement = format!("insert into hosting_domains.ingress_requests
        (id, connection_id, requester_id, expected_revision, mode, target, digest, created_at, expires_at)
        values ($1, $2, $3, $4, 'manual_dns', $5, $6, $7, $8) returning {FIELDS}");
    Ok(sqlx::query_as(&statement)
        .bind(Uuid::new_v4())
        .bind(draft.connection)
        .bind(requester)
        .bind(draft.expected)
        .bind(guidance.target.map(|target| target.to_string()))
        .bind(&guidance.digest)
        .bind(now)
        .bind(now + LIFETIME)
        .fetch_one(db)
        .await?)
}

async fn check_revision(db: &mut PgConnection, draft: Draft) -> Result<i32, Error> {
    let revision = current(db, draft.connection)
        .await?
        .and_then(|row| row.confirmed_revision);
    if revision != draft.expected {
        return Err(Error::Changed);
    }
    revision
        .unwrap_or(0)
        .checked_add(1)
        .ok_or(Error::RevisionExhausted)
}

pub(in crate::work::domains) async fn select(
    db: &PgPool,
    who: Principal,
    decision: Decision<'_>,
    ctx: Context<'_>,
) -> Result<(String, Proposal), Error> {
    let draft = decision.draft;
    let mut tx = db.begin().await?;
    if selected_zone(&mut tx, who, draft.connection, false)
        .await?
        .is_none()
    {
        return Err(Error::Missing);
    }
    let before = proposal(&mut tx, who, draft.connection, decision.request)
        .await?
        .ok_or(Error::Missing)?;
    let requester = before
        .requester_id
        .filter(|_| before.confirmed_revision.is_none());
    let tokens = credentials::lock(&mut tx, who, requester).await?;
    let zone = selected_zone(&mut tx, who, draft.connection, true)
        .await?
        .ok_or(Error::Missing)?;
    let row = proposal(&mut tx, who, draft.connection, decision.request)
        .await?
        .ok_or(Error::Missing)?;
    let now = ctx.clock.now();
    if !tokens.iter().any(|token| token.reviews(who.requester, now)) {
        return Err(Error::ReviewerUnavailable);
    }
    if row.digest != decision.digest || row.expected_revision != draft.expected {
        return Err(Error::Changed);
    }
    if row.confirmed_revision.is_some() {
        tx.commit().await?;
        return Ok((zone, row));
    }
    if row.expires_at <= now {
        return Err(Error::Expired);
    }
    if !tokens
        .iter()
        .any(|token| token.represents(row.requester_id, now))
    {
        return Err(Error::RequesterUnavailable);
    }
    if Guidance::derive(ctx.config, &zone, draft.expected).digest != row.digest {
        return Err(Error::Changed);
    }
    let revision = check_revision(&mut tx, draft).await?;
    let row = confirm(&mut tx, row.id, revision, now).await?;
    tx.commit().await?;
    Ok((zone, row))
}

async fn confirm(
    db: &mut PgConnection,
    id: Uuid,
    revision: i32,
    now: DateTime<Utc>,
) -> Result<Proposal, Error> {
    let statement = format!(
        "update hosting_domains.ingress_requests
        set confirmed_revision = $1, confirmed_at = $2 where id = $3 returning {FIELDS}"
    );
    Ok(sqlx::query_as(&statement)
        .bind(revision)
        .bind(now)
        .bind(id)
        .fetch_one(db)
        .await?)
}
