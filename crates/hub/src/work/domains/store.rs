use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    clock::Clock,
    ids::{OperatorId, TokenId},
};

use super::credentials::{self, Token};

const LIFETIME: TimeDelta = TimeDelta::minutes(30);

#[derive(Clone, Copy)]
pub(super) struct Principal {
    pub operator: OperatorId,
    pub requester: TokenId,
    pub browser: bool,
}

pub(super) struct Selection<'a> {
    pub id: Uuid,
    pub zone: &'a str,
}

#[derive(FromRow)]
pub(super) struct Request {
    pub id: Uuid,
    pub requester_id: Option<TokenId>,
    pub proposed_zone: Option<String>,
    pub zone: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub selected_at: Option<DateTime<Utc>>,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error("No such domain connection request.")]
    Missing,
    #[error("The domain connection request expired.")]
    Expired,
    #[error("The requester is no longer authorized.")]
    RequesterUnavailable,
    #[error("The reviewing browser session is no longer signed in.")]
    ReviewerUnavailable,
    #[error("The selected zone differs from the request. Prepare a new request to use it.")]
    DifferentZone,
    #[error("Too many pending domain connection requests.")]
    Quota,
}

pub(super) async fn prepare(
    db: &PgPool,
    who: Principal,
    zone: Option<&str>,
    now: DateTime<Utc>,
) -> Result<Request, Error> {
    let mut tx = db.begin().await?;
    sqlx::query_scalar::<_, Uuid>("select id from access.operators where id = $1 for update")
        .bind(who.operator)
        .fetch_one(&mut *tx)
        .await?;
    sqlx::query(
        "delete from hosting_domains.requests where operator_id = $1 and zone is null and expires_at <= $2",
    )
    .bind(who.operator)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    let pending = sqlx::query_scalar::<_, i64>(
        "select count(*) from hosting_domains.requests where operator_id = $1 and zone is null",
    )
    .bind(who.operator)
    .fetch_one(&mut *tx)
    .await?;
    if pending >= 50 {
        return Err(Error::Quota);
    }
    let row = sqlx::query_as(
        "insert into hosting_domains.requests (id, operator_id, requester_id, proposed_zone, created_at, expires_at)
         values ($1, $2, $3, $4, $5, $6)
         returning id, requester_id, proposed_zone, zone, expires_at, selected_at",
    )
    .bind(Uuid::new_v4())
    .bind(who.operator)
    .bind(who.requester)
    .bind(zone)
    .bind(now)
    .bind(now + LIFETIME)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

pub(super) async fn request(
    db: &PgPool,
    who: Principal,
    id: Uuid,
) -> Result<Option<Request>, Error> {
    Ok(sqlx::query_as(
        "select id, requester_id, proposed_zone, zone, expires_at, selected_at
         from hosting_domains.requests
         where operator_id = $1 and (requester_id = $2 or $3) and id = $4",
    )
    .bind(who.operator)
    .bind(who.requester)
    .bind(who.browser)
    .bind(id)
    .fetch_optional(db)
    .await?)
}

pub(super) async fn zones(db: &PgPool, who: Principal) -> Result<Vec<Request>, Error> {
    Ok(sqlx::query_as(
        "select distinct on (zone) id, requester_id, proposed_zone, zone, expires_at, selected_at
         from hosting_domains.requests
         where operator_id = $1 and (requester_id = $2 or $3) and zone is not null
         order by zone, selected_at desc, id limit 100",
    )
    .bind(who.operator)
    .bind(who.requester)
    .bind(who.browser)
    .fetch_all(db)
    .await?)
}

async fn lock_tokens(db: &mut PgConnection, who: Principal, id: Uuid) -> Result<Vec<Token>, Error> {
    let requester = sqlx::query_scalar::<_, Option<TokenId>>(
        "select case when zone is null then requester_id end from hosting_domains.requests
         where operator_id = $1 and id = $2",
    )
    .bind(who.operator)
    .bind(id)
    .fetch_optional(&mut *db)
    .await?
    .ok_or(Error::Missing)?;
    Ok(credentials::lock(db, who, requester).await?)
}

pub(super) async fn select(
    db: &PgPool,
    who: Principal,
    selection: Selection<'_>,
    clock: &dyn Clock,
) -> Result<Request, Error> {
    let Selection { id, zone } = selection;
    let mut tx = db.begin().await?;
    let tokens = lock_tokens(&mut tx, who, id).await?;
    let row = sqlx::query_as::<_, Request>(
        "select id, requester_id, proposed_zone, zone, expires_at, selected_at from hosting_domains.requests
         where operator_id = $1 and id = $2 for update",
    )
    .bind(who.operator)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(Error::Missing)?;
    let now = clock.now();
    if !tokens.iter().any(|token| token.reviews(who.requester, now)) {
        return Err(Error::ReviewerUnavailable);
    }
    if let Some(previous) = row.zone.as_deref() {
        if previous != zone {
            return Err(Error::DifferentZone);
        }
        tx.commit().await?;
        return Ok(row);
    }
    if row.expires_at <= now {
        return Err(Error::Expired);
    }
    if row
        .proposed_zone
        .as_deref()
        .is_some_and(|name| name != zone)
    {
        return Err(Error::DifferentZone);
    }
    if !tokens
        .iter()
        .any(|token| token.represents(row.requester_id, now))
    {
        return Err(Error::RequesterUnavailable);
    }
    let row = sqlx::query_as(
        "update hosting_domains.requests set zone = $1, selected_at = $2 where id = $3
         returning id, requester_id, proposed_zone, zone, expires_at, selected_at",
    )
    .bind(zone)
    .bind(now)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}
