//! A batch is atomically consumed by one native command on admission. No access
//! by batch ID alone. Decrypt only after all ordinary K10 delivery checks.
use super::super::managed::PartCipher;
use super::{Error, admission::KEY, store};
use agent_threads::control::attach::remote::{Part, complete};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

fn refused() -> Error {
    Error::Refused("FILES_UNAVAILABLE")
}

fn context(account: Uuid, batch: Uuid, part: i32, total: i32) -> String {
    format!("anima/native-file/v1/{account}/{batch}/{part}/{total}")
}

pub(in crate::fleet) async fn stage(
    (db, vault): (&PgPool, &dyn PartCipher),
    (account, batch): (Uuid, Uuid),
    (part, total): (i32, i32),
    chunk: &Part,
) -> Result<(), Error> {
    if !(1..=32).contains(&total) || !(0..total).contains(&part) || batch.is_nil() || !chunk.valid()
    {
        return Err(Error::malformed());
    }
    let tag = context(account, batch, part, total);
    let sealed = vault
        .seal_native(&tag, serde_json::to_vec(chunk)?)
        .ok_or_else(refused)?;
    let mut tx = db.begin().await?;
    store::lock_id(&mut tx, account, "native-file-quota").await?;
    let digest = store::fingerprint(&mut tx, KEY, &tag, chunk).await?;
    let saved = sqlx::query(
        "INSERT INTO agent_threads.native_prompt_parts(account_id,batch,part,total,sealed,fingerprint)
         SELECT $1,$2,$3,$4,$5,$6
         WHERE ((SELECT count(*) FROM agent_threads.native_prompt_parts WHERE account_id=$1) < 128
            OR EXISTS(SELECT FROM agent_threads.native_prompt_parts WHERE account_id=$1 AND batch=$2 AND part=$3))
           AND NOT EXISTS(SELECT FROM agent_threads.native_prompt_parts WHERE account_id=$1 AND batch=$2
             AND (total <> $4 OR command_id IS NOT NULL OR expires <= clock_timestamp()))
         ON CONFLICT(account_id,batch,part) DO UPDATE SET fingerprint=excluded.fingerprint
           WHERE native_prompt_parts.fingerprint=excluded.fingerprint AND native_prompt_parts.command_id IS NULL"
    )
    .bind(account)
    .bind(batch)
    .bind(part).bind(total).bind(sealed).bind(digest).execute(&mut *tx).await?;
    if saved.rows_affected() != 1 {
        return Err(refused());
    }
    tx.commit().await?;
    Ok(())
}

pub(super) async fn bind(
    conn: &mut PgConnection,
    owner: super::Owner,
    batch: Uuid,
    command: &str,
) -> Result<(), Error> {
    let account = owner.account;
    let old: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM metrics.daemons WHERE device_id=$1
         AND code_poll_at > clock_timestamp()-interval '75 seconds' AND NOT code_files)",
    )
    .bind(owner.device)
    .fetch_one(&mut *conn)
    .await?;
    if old {
        return Err(Error::Refused("FILES_UNSUPPORTED"));
    }
    store::lock_id(conn, account, "native-file-quota").await?;
    let rows: Vec<i32> = sqlx::query_scalar(
        "UPDATE agent_threads.native_prompt_parts SET command_id=$3, expires=clock_timestamp()+interval '24 hours'
         WHERE account_id=$1 AND batch=$2 AND command_id IS NULL AND expires>clock_timestamp() RETURNING total"
    )
    .bind(account)
    .bind(batch)
    .bind(command).fetch_all(conn).await?;
    if rows.is_empty() || !rows.iter().all(|n| usize::try_from(*n) == Ok(rows.len())) {
        return Err(refused());
    }
    Ok(())
}

pub(super) async fn open(
    conn: &mut PgConnection,
    vault: &dyn PartCipher,
    (account, batch): (Uuid, Uuid),
    command: &str,
) -> Result<Vec<Part>, Error> {
    let rows: Vec<(i32,i32,Vec<u8>)> = sqlx::query_as(
        "SELECT part,total,sealed FROM agent_threads.native_prompt_parts
         WHERE account_id=$1 AND batch=$2 AND command_id=$3 AND expires>clock_timestamp() ORDER BY part"
    )
    .bind(account)
    .bind(batch)
    .bind(command).fetch_all(conn).await?;
    let count = rows.len();
    let mut parts = Vec::with_capacity(count);
    for (index, total, sealed) in rows {
        if usize::try_from(total) != Ok(count) || usize::try_from(index) != Ok(parts.len()) {
            return Err(refused());
        }
        parts.push(
            vault
                .read_native(&context(account, batch, index, total), &sealed)
                .ok_or_else(refused)?,
        );
    }
    if !complete(&parts) {
        return Err(refused());
    }
    Ok(parts)
}

pub(super) async fn for_delivery(
    conn: &mut PgConnection,
    vault: Option<&dyn PartCipher>,
    (owner, at): (super::Owner, chrono::DateTime<chrono::Utc>),
    (payload, id, state): (&super::Payload, &str, &str),
) -> Result<Option<Vec<Part>>, Error> {
    let super::Payload::Prompt {
        files: Some(batch), ..
    } = payload
    else {
        return Ok(Some(Vec::new()));
    };
    let result = match vault {
        Some(key) => open(conn, key, (owner.account, *batch), id).await,
        None => Err(refused()),
    };
    match result {
        Ok(parts) => Ok(Some(parts)),
        Err(Error::Refused(_)) => {
            if state == "waiting" {
                super::commands::delivery::refuse_waiting(
                    conn,
                    (owner, at),
                    (id, "files_unavailable"),
                )
                .await?;
            }
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
