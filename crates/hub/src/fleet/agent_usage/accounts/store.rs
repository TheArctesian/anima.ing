use chrono::{DateTime, Utc};
use daemon_core::agent_usage::Source;
use daemon_core::agent_usage::account::{Account, Address, Limit, ProfileHandle};
use sqlx::{PgConnection, PgPool};

use super::Reported;
use crate::fleet::agent_usage::Error;
use crate::ids::DeviceId;

pub(super) async fn write(
    conn: &mut PgConnection,
    device: DeviceId,
    account: &Account,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let source = account.source.as_str();
    sqlx::query(
        "INSERT INTO agent_usage.accounts \
         (device_id, source, key, address, profile, plan, reported_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (device_id, source, key) DO UPDATE SET \
         address = excluded.address, profile = excluded.profile, plan = excluded.plan, \
         reported_at = excluded.reported_at",
    )
    .bind(device)
    .bind(source)
    .bind(&account.key)
    .bind(account.address.as_ref().map(Address::reveal))
    .bind(account.profile.as_ref().map(ProfileHandle::reveal))
    .bind(account.plan.as_deref())
    .bind(now)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "DELETE FROM agent_usage.account_limits WHERE device_id = $1 AND source = $2 AND key = $3",
    )
    .bind(device)
    .bind(source)
    .bind(&account.key)
    .execute(&mut *conn)
    .await?;
    let windows: Vec<&str> = account
        .limits
        .iter()
        .map(|one| one.window.as_str())
        .collect();
    let used: Vec<Option<i16>> = account
        .limits
        .iter()
        .map(|one| one.used_percent.map(i16::from))
        .collect();
    let resets: Vec<Option<DateTime<Utc>>> =
        account.limits.iter().map(|one| one.resets_at).collect();
    let reached: Vec<bool> = account.limits.iter().map(|one| one.reached).collect();
    sqlx::query(
        "INSERT INTO agent_usage.account_limits \
         (device_id, source, key, window_name, used_percent, resets_at, reached) \
         SELECT $1, $2, $3, * \
         FROM unnest($4::text[], $5::smallint[], $6::timestamptz[], $7::boolean[])",
    )
    .bind(device)
    .bind(source)
    .bind(&account.key)
    .bind(&windows)
    .bind(&used)
    .bind(&resets)
    .bind(&reached)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Deletes each account of `device` whose source and key the report does not name.
pub(super) async fn forget_others(
    conn: &mut PgConnection,
    device: DeviceId,
    accounts: &[Account],
) -> Result<(), Error> {
    let sources: Vec<&str> = accounts.iter().map(|one| one.source.as_str()).collect();
    let keys: Vec<&str> = accounts.iter().map(|one| one.key.as_str()).collect();
    sqlx::query(
        "DELETE FROM agent_usage.accounts AS account WHERE device_id = $1 AND NOT EXISTS \
         (SELECT 1 FROM unnest($2::text[], $3::text[]) AS named (source, key) \
         WHERE named.source = account.source AND named.key = account.key)",
    )
    .bind(device)
    .bind(&sources)
    .bind(&keys)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The salt of the hub: `made` when none is stored yet, else the stored one.
pub(super) async fn salt(db: &PgPool, made: &[u8; 32]) -> Result<[u8; 32], Error> {
    sqlx::query("INSERT INTO agent_usage.salt (salt) VALUES ($1) ON CONFLICT (one) DO NOTHING")
        .bind(made.as_slice())
        .execute(db)
        .await?;
    let stored: Vec<u8> = sqlx::query_scalar("SELECT salt FROM agent_usage.salt")
        .fetch_one(db)
        .await?;
    stored.try_into().map_err(|_| Error::Unreadable)
}

type AccountRow = (
    DeviceId,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    DateTime<Utc>,
);
type LimitRow = (
    DeviceId,
    String,
    String,
    String,
    Option<i16>,
    Option<DateTime<Utc>>,
    bool,
);

pub(super) async fn read(db: &PgPool) -> Result<Vec<Reported>, Error> {
    let accounts: Vec<AccountRow> = sqlx::query_as(
        "SELECT device_id, source, key, address, profile, plan, reported_at \
         FROM agent_usage.accounts",
    )
    .fetch_all(db)
    .await?;
    let limits: Vec<LimitRow> = sqlx::query_as(
        "SELECT device_id, source, key, window_name, used_percent, resets_at, reached \
         FROM agent_usage.account_limits ORDER BY window_name COLLATE \"C\"",
    )
    .fetch_all(db)
    .await?;
    accounts
        .into_iter()
        .map(
            |(device, source, key, address, profile, plan, reported_at)| {
                let limits = limits
                    .iter()
                    .filter(|row| row.0 == device && row.1 == source && row.2 == key)
                    .map(|(_, _, _, window, used, resets_at, reached)| Limit {
                        window: window.clone(),
                        used_percent: used.and_then(|used| u8::try_from(used).ok()),
                        resets_at: *resets_at,
                        reached: *reached,
                    })
                    .collect();
                Ok(Reported {
                    device,
                    account: Account {
                        source: Source::parse(&source).ok_or(Error::Unreadable)?,
                        key,
                        address: address.as_deref().and_then(Address::parse),
                        profile: profile.as_deref().and_then(ProfileHandle::parse),
                        plan,
                        limits,
                    },
                    reported_at,
                })
            },
        )
        .collect()
}
