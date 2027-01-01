//! The only SQL of the schema `cloud_servers` (K2 1200).

mod ends;
mod imports;
mod limits;
pub(super) mod orders;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor, PgPool};

use super::{
    limits::Limits,
    model::{Account, AccountState, CloudServer, Stage},
    providers::Provider,
};
use crate::ids::{CloudAccountId, CloudServerId, DeviceId, SourceSecretId};
pub(super) use ends::{set_end, set_end_fault, with_end};
pub(super) use imports::{servers_in, servers_with_device, wait_again};
pub(super) use limits::{keep_billed, set_currency, set_limits, standing};

#[derive(sqlx::FromRow)]
struct AccountRow {
    id: CloudAccountId,
    provider: String,
    label: String,
    state: AccountState,
    secret_id: SourceSecretId,
    fault: Option<String>,
    connected_at: DateTime<Utc>,
    currency: String,
    monthly_limit: Option<f64>,
    most_servers: Option<i32>,
}

impl AccountRow {
    fn account(self) -> Result<Account, sqlx::Error> {
        let provider = Provider::from_key(&self.provider)
            .ok_or_else(|| sqlx::Error::Decode("the provider is not known".into()))?;
        Ok(Account {
            id: self.id,
            provider,
            label: self.label,
            state: self.state,
            secret: self.secret_id,
            fault: self.fault,
            connected_at: self.connected_at,
            currency: self.currency,
            limits: Limits {
                monthly: self.monthly_limit,
                servers: self.most_servers,
            },
        })
    }
}

pub(super) async fn accounts(db: &PgPool) -> Result<Vec<Account>, sqlx::Error> {
    let rows: Vec<AccountRow> =
        sqlx::query_as("select * from cloud_servers.accounts order by lower(label), id")
            .fetch_all(db)
            .await?;
    rows.into_iter().map(AccountRow::account).collect()
}

pub(super) async fn account(
    db: impl PgExecutor<'_>,
    id: CloudAccountId,
) -> Result<Option<Account>, sqlx::Error> {
    let row: Option<AccountRow> =
        sqlx::query_as("select * from cloud_servers.accounts where id = $1")
            .bind(id)
            .fetch_optional(db)
            .await?;
    row.map(AccountRow::account).transpose()
}

/// The account, which nothing else changes or orders in until the transaction ends.
pub(super) async fn locked_account(
    conn: &mut PgConnection,
    id: CloudAccountId,
) -> Result<Option<Account>, sqlx::Error> {
    let row: Option<AccountRow> =
        sqlx::query_as("select * from cloud_servers.accounts where id = $1 for update")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    row.map(AccountRow::account).transpose()
}

/// Writes the account, or its new credentials when it is there already.
pub(super) async fn keep_account(
    conn: &mut PgConnection,
    account: &Account,
    fingerprint: &[u8; 32],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into cloud_servers.accounts \
         (id, provider, label, state, secret_id, fingerprint, fault, connected_at) \
         values ($1, $2, $3, 'connected', $4, $5, null, $6) \
         on conflict (id) do update set label = excluded.label, state = 'connected', \
         secret_id = excluded.secret_id, fingerprint = excluded.fingerprint, fault = null",
    )
    .bind(account.id)
    .bind(account.provider.key())
    .bind(&account.label)
    .bind(account.secret)
    .bind(fingerprint.as_slice())
    .bind(account.connected_at)
    .execute(conn)
    .await
    .map(drop)
}

/// `None` for an account that works.
pub(super) async fn set_account_fault(
    db: &PgPool,
    id: CloudAccountId,
    fault: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update cloud_servers.accounts set fault = $2, \
         state = case when $2::text is null then 'connected' else 'failing' end \
         where id = $1 and fault is distinct from $2",
    )
    .bind(id)
    .bind(fault)
    .execute(db)
    .await
    .map(drop)
}

/// Its servers go with it here, and stay at the provider.
pub(super) async fn delete_account(
    conn: &mut PgConnection,
    id: CloudAccountId,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from cloud_servers.accounts where id = $1")
        .bind(id)
        .execute(conn)
        .await
        .map(drop)
}

pub(super) async fn servers(db: &PgPool) -> Result<Vec<CloudServer>, sqlx::Error> {
    sqlx::query_as("select * from cloud_servers.servers order by created_at desc, id")
        .fetch_all(db)
        .await
}

/// The servers that are not a device yet and can still become one. One whose order waits is not here.
pub(super) async fn unfinished(db: &PgPool) -> Result<Vec<CloudServer>, sqlx::Error> {
    sqlx::query_as(
        "select * from cloud_servers.servers s where state in ('creating', 'joining') \
         and not exists (select from cloud_servers.order_lines where server_id = s.id \
           and sent_at is null) \
         order by created_at",
    )
    .fetch_all(db)
    .await
}

pub(super) async fn server(
    db: &PgPool,
    id: CloudServerId,
) -> Result<Option<CloudServer>, sqlx::Error> {
    sqlx::query_as("select * from cloud_servers.servers where id = $1")
        .bind(id)
        .fetch_optional(db)
        .await
}

pub(super) async fn ordered_since(db: &PgPool, since: DateTime<Utc>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select count(*) from cloud_servers.servers \
         where created_at > $1 and imported_as is null",
    )
    .bind(since)
    .fetch_one(db)
    .await
}

pub(super) async fn add_server(
    conn: &mut PgConnection,
    server: &CloudServer,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into cloud_servers.servers \
         (id, account_id, name, location, server_type, image, state, created_at, monthly, \
          delete_at, idle_minutes, end_set_at, provider_id, device_id, imported_as) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
    )
    .bind(server.id)
    .bind(server.account_id)
    .bind(&server.name)
    .bind(&server.location)
    .bind(&server.server_type)
    .bind(&server.image)
    .bind(server.state)
    .bind(server.created_at)
    .bind(server.monthly)
    .bind(server.delete_at)
    .bind(server.idle_minutes)
    .bind(server.end_set_at)
    .bind(&server.provider_id)
    .bind(server.device_id)
    .bind(&server.imported_as)
    .execute(conn)
    .await
    .map(drop)
}

/// The provider has the server as `provider_id`.
pub(super) async fn set_made(
    db: &PgPool,
    id: CloudServerId,
    (provider_id, follow): (&str, &str),
) -> Result<(), sqlx::Error> {
    sqlx::query("update cloud_servers.servers set provider_id = $2, follow = $3 where id = $1")
        .bind(id)
        .bind(provider_id)
        .bind(follow)
        .execute(db)
        .await
        .map(drop)
}

pub(super) async fn set_follow(
    db: &PgPool,
    id: CloudServerId,
    follow: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("update cloud_servers.servers set follow = $2 where id = $1")
        .bind(id)
        .bind(follow)
        .execute(db)
        .await
        .map(drop)
}

pub(super) async fn set_stage(
    db: &PgPool,
    id: CloudServerId,
    (state, fault): (Stage, Option<&str>),
) -> Result<(), sqlx::Error> {
    sqlx::query("update cloud_servers.servers set state = $2, fault = $3 where id = $1")
        .bind(id)
        .bind(state)
        .bind(fault)
        .execute(db)
        .await
        .map(drop)
}

/// `claim` is the SHA-256 of the claim in a new install code. The earlier ones stay: the server can
/// be using one.
pub(super) async fn add_claim(
    db: &PgPool,
    id: CloudServerId,
    claim: &[u8],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update cloud_servers.servers set install_claims = array_append(install_claims, $2) \
         where id = $1",
    )
    .bind(id)
    .bind(claim)
    .execute(db)
    .await
    .map(drop)
}

pub(super) async fn set_joined(
    db: &PgPool,
    id: CloudServerId,
    device: DeviceId,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update cloud_servers.servers set state = 'joined', fault = null, device_id = $2 \
         where id = $1",
    )
    .bind(id)
    .bind(device)
    .execute(db)
    .await
    .map(drop)
}

pub(super) async fn delete_server(
    conn: &mut PgConnection,
    id: CloudServerId,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from cloud_servers.servers where id = $1")
        .bind(id)
        .execute(conn)
        .await
        .map(drop)
}
