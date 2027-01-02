//! The only SQL of the DNS accounts (K2 1240).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor, PgPool, types::Json};

use super::{
    model::{Account, Action, Change, ChangeState, Content},
    provider::Provider,
};
use crate::ids::{DnsAccountId, DnsChangeId, SourceSecretId};

#[derive(sqlx::FromRow)]
struct AccountRow {
    id: DnsAccountId,
    provider: String,
    label: String,
    secret_id: SourceSecretId,
    fault: Option<String>,
    connected_at: DateTime<Utc>,
}

impl AccountRow {
    fn account(self) -> Result<Account, sqlx::Error> {
        let provider = Provider::from_key(&self.provider)
            .ok_or_else(|| sqlx::Error::Decode("the provider is not known".into()))?;
        Ok(Account {
            id: self.id,
            provider,
            label: self.label,
            secret: self.secret_id,
            fault: self.fault,
            connected_at: self.connected_at,
        })
    }
}

#[derive(sqlx::FromRow)]
struct ChangeRow {
    id: DnsChangeId,
    account_id: DnsAccountId,
    domain: String,
    domain_name: String,
    action: Action,
    record: Option<String>,
    before: Option<Json<Content>>,
    after: Option<Json<Content>>,
    seen: String,
    digest: String,
    expires_at: DateTime<Utc>,
    state: ChangeState,
    fault: Option<String>,
    approved_at: Option<DateTime<Utc>>,
    by_person: bool,
}

impl ChangeRow {
    fn change(self) -> Change {
        Change {
            id: self.id,
            account: self.account_id,
            domain: self.domain,
            domain_name: self.domain_name,
            action: self.action,
            record: self.record,
            before: self.before.map(|Json(content)| content),
            after: self.after.map(|Json(content)| content),
            seen: self.seen,
            digest: self.digest,
            state: self.state,
            fault: self.fault,
            expires_at: self.expires_at,
            approved_at: self.approved_at,
            by_person: self.by_person,
        }
    }
}

pub(super) async fn accounts(db: &PgPool) -> Result<Vec<Account>, sqlx::Error> {
    let rows: Vec<AccountRow> = sqlx::query_as(
        "select id, provider, label, secret_id, fault, connected_at
         from hosting_domains.dns_accounts order by lower(label), id",
    )
    .fetch_all(db)
    .await?;
    rows.into_iter().map(AccountRow::account).collect()
}

pub(super) async fn account(db: &PgPool, id: DnsAccountId) -> Result<Option<Account>, sqlx::Error> {
    let row: Option<AccountRow> = sqlx::query_as(
        "select id, provider, label, secret_id, fault, connected_at
         from hosting_domains.dns_accounts where id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?;
    row.map(AccountRow::account).transpose()
}

/// Writes a new account, or the new token of one that is there.
pub(super) async fn keep_account(
    db: &mut PgConnection,
    account: &Account,
    fingerprint: &[u8; 32],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into hosting_domains.dns_accounts
             (id, provider, label, secret_id, fingerprint, connected_at)
         values ($1, $2, $3, $4, $5, $6)
         on conflict (id) do update set label = excluded.label, secret_id = excluded.secret_id,
             fingerprint = excluded.fingerprint, fault = null",
    )
    .bind(account.id)
    .bind(account.provider.key())
    .bind(&account.label)
    .bind(account.secret)
    .bind(&fingerprint[..])
    .bind(account.connected_at)
    .execute(db)
    .await
    .map(drop)
}

pub(super) async fn set_fault(
    db: &PgPool,
    id: DnsAccountId,
    fault: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query("update hosting_domains.dns_accounts set fault = $2 where id = $1")
        .bind(id)
        .bind(fault)
        .execute(db)
        .await
        .map(drop)
}

/// Whether the account was there.
pub(super) async fn delete_account(
    db: &mut PgConnection,
    id: DnsAccountId,
) -> Result<bool, sqlx::Error> {
    let gone = sqlx::query("delete from hosting_domains.dns_accounts where id = $1")
        .bind(id)
        .execute(db)
        .await?;
    Ok(gone.rows_affected() == 1)
}

/// Lets one proposal of persons, or of programs, count and write at a time.
pub(super) async fn one_proposal(
    db: &mut PgConnection,
    by_person: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query("select pg_advisory_xact_lock(1240, $1::int)")
        .bind(i32::from(by_person))
        .execute(db)
        .await
        .map(drop)
}

pub(super) async fn propose(
    db: &mut PgConnection,
    change: &Change,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into hosting_domains.dns_changes (id, account_id, domain, domain_name, action,
             record, before, after, seen, digest, proposed_at, expires_at, by_person,
             state)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, 'waiting')",
    )
    .bind(change.id)
    .bind(change.account)
    .bind(&change.domain)
    .bind(&change.domain_name)
    .bind(change.action)
    .bind(&change.record)
    .bind(change.before.as_ref().map(Json))
    .bind(change.after.as_ref().map(Json))
    .bind(&change.seen)
    .bind(&change.digest)
    .bind(now)
    .bind(change.expires_at)
    .bind(change.by_person)
    .execute(db)
    .await
    .map(drop)
}

/// Removes the proposals that nobody approved in time, and says how many of persons, or of
/// programs, still wait.
pub(super) async fn waiting(
    db: &mut PgConnection,
    before: DateTime<Utc>,
    by_person: bool,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "delete from hosting_domains.dns_changes where state = 'waiting' and expires_at <= $1",
    )
    .bind(before)
    .execute(&mut *db)
    .await?;
    sqlx::query_scalar(
        "select count(*) from hosting_domains.dns_changes
         where state = 'waiting' and by_person = $1",
    )
    .bind(by_person)
    .fetch_one(db)
    .await
}

pub(super) async fn change(db: &PgPool, id: DnsChangeId) -> Result<Option<Change>, sqlx::Error> {
    let row: Option<ChangeRow> =
        sqlx::query_as("select * from hosting_domains.dns_changes where id = $1")
            .bind(id)
            .fetch_optional(db)
            .await?;
    Ok(row.map(ChangeRow::change))
}

/// The changes that a person can approve at `now`, the first proposal first.
pub(super) async fn to_approve(
    db: &PgPool,
    now: DateTime<Utc>,
) -> Result<Vec<Change>, sqlx::Error> {
    let rows: Vec<ChangeRow> = sqlx::query_as(
        "select * from hosting_domains.dns_changes
         where state = 'waiting' and expires_at > $1 order by proposed_at, id",
    )
    .bind(now)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(ChangeRow::change).collect())
}

/// The changes of the domain whose result is open.
pub(super) async fn open(
    db: &PgPool,
    (account, domain): (DnsAccountId, &str),
) -> Result<Vec<Change>, sqlx::Error> {
    let rows: Vec<ChangeRow> = sqlx::query_as(
        "select * from hosting_domains.dns_changes
         where account_id = $1 and domain = $2 and state in ('writing', 'unknown')
         order by approved_at, id",
    )
    .bind(account)
    .bind(domain)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(ChangeRow::change).collect())
}

/// Takes the change for its one write; none when it was taken before, ended or has a different
/// digest.
pub(super) async fn claim(
    db: &mut PgConnection,
    (id, digest): (DnsChangeId, &str),
    now: DateTime<Utc>,
) -> Result<Option<Change>, sqlx::Error> {
    let row: Option<ChangeRow> = sqlx::query_as(
        "update hosting_domains.dns_changes set state = 'writing', approved_at = $3
         where id = $1 and digest = $2 and state = 'waiting' and expires_at > $3 returning *",
    )
    .bind(id)
    .bind(digest)
    .bind(now)
    .fetch_optional(db)
    .await?;
    Ok(row.map(ChangeRow::change))
}

/// Writes the result of a change whose result is open; says whether it was.
pub(super) async fn finish(
    db: &mut PgConnection,
    id: DnsChangeId,
    (state, fault): (ChangeState, Option<&str>),
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "update hosting_domains.dns_changes set state = $2, fault = $3
         where id = $1 and state in ('writing', 'unknown')",
    )
    .bind(id)
    .bind(state)
    .bind(fault)
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// The identifiers of the records that Anima made in the domain.
pub(super) async fn made(
    db: impl PgExecutor<'_>,
    (provider, domain): (Provider, &str),
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "select record from hosting_domains.dns_made where provider = $1 and domain = $2",
    )
    .bind(provider.key())
    .bind(domain)
    .fetch_all(db)
    .await
}

pub(super) async fn keep_made(
    db: &mut PgConnection,
    (provider, domain, record): (Provider, &str, &str),
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into hosting_domains.dns_made (provider, domain, record, made_at)
         values ($1, $2, $3, $4) on conflict do nothing",
    )
    .bind(provider.key())
    .bind(domain)
    .bind(record)
    .bind(now)
    .execute(db)
    .await
    .map(drop)
}

pub(super) async fn forget_made(
    db: &mut PgConnection,
    (provider, domain, record): (Provider, &str, &str),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "delete from hosting_domains.dns_made where provider = $1 and domain = $2 and record = $3",
    )
    .bind(provider.key())
    .bind(domain)
    .bind(record)
    .execute(db)
    .await
    .map(drop)
}
