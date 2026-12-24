use super::{
    Grant, Vault, credentials, feeds,
    hardcover::{self, State},
    reconcile,
};
use crate::{
    engine::extensions::{self, LIBRARY},
    ids::SourceSecretId,
};
use sqlx::PgPool;
use std::time::Duration;
use uuid::Uuid;
#[derive(sqlx::FromRow)]
struct Job {
    id: Uuid,
    secret_id: SourceSecretId,
    provider: String,
    lease: Uuid,
}

async fn enabled(db: &PgPool) -> bool {
    extensions::on_keys(db)
        .await
        .is_ok_and(|keys| keys.contains(&LIBRARY))
}
/// Claim only due accounts. A missed lease recovers after a restart. Disconnect
/// invalidates an in-flight job, including any pending refresh-token rotation.
#[must_use]
pub fn spawn(db: PgPool, vault: Vault) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            if !enabled(&db).await {
                continue;
            }
            let Ok(Some(job))=sqlx::query_as::<_,Job>("update library.connection set lease=$1,next_run=now()+interval '15 minutes',state='syncing'
                where id=(select id from library.connection where secret_id is not null and next_run<=now() and state<>'expired' order by next_run for update skip locked limit 1)
                returning id,secret_id,provider,lease").bind(Uuid::now_v7()).fetch_optional(&db).await else{continue;};
            let (state, delay) =
                tokio::time::timeout(Duration::from_mins(14), run(&db, &vault, &job))
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or(("retry", 300));
            let _=sqlx::query("update library.connection set state=$3,lease=null,next_run=now()+$4::bigint*interval '1 second',
                checked=case when $3='ready' then now() else checked end where id=$1 and lease=$2")
                .bind(job.id).bind(job.lease).bind(state).bind(delay).execute(&db).await;
        }
    })
}
async fn run(db: &PgPool, vault: &Vault, job: &Job) -> Option<(&'static str, i64)> {
    let (grant, state) = authorize(db, vault, job).await?;
    match state {
        State::Expired => return Some(("expired", 0)),
        State::Wait(delay) => return Some(("waiting", delay)),
        _ => {}
    }
    refresh(db, job, grant).await?;
    Some(("ready", 21600))
}
async fn authorize(db: &PgPool, vault: &Vault, job: &Job) -> Option<(Grant, State)> {
    let secret = credentials::load_source_secret(db, vault, (job.secret_id, job.id.into()))
        .await
        .ok()?;
    let mut grant: Grant = serde_json::from_slice(secret.expose()).ok()?;
    let state = hardcover::authorize(&mut grant).await?;
    if matches!(state, State::Changed | State::Wait(_)) {
        let mut tx = db.begin().await.ok()?;
        lock(&mut tx, job).await?;
        credentials::store_source_secret(&mut tx, vault, job.id.into(), grant.seal().ok()?)
            .await
            .ok()?;
        tx.commit().await.ok()?;
    }
    Some((grant, state))
}
async fn refresh(db: &PgPool, job: &Job, grant: Grant) -> Option<()> {
    let rows = match grant {
        Grant::Session { access, .. } => hardcover::read(&access).await?,
        Grant::Feed(url) => feeds::read(&job.provider, &url).await?,
        Grant::Device { .. } => return None,
    };
    if !enabled(db).await {
        return None;
    }
    let mut tx = db.begin().await.ok()?;
    lock(&mut tx, job).await?;
    reconcile::store(&mut tx, job.id, &job.provider, &rows)
        .await
        .ok()?;
    tx.commit().await.ok()?;
    Some(())
}
async fn lock(conn: &mut sqlx::PgConnection, job: &Job) -> Option<()> {
    sqlx::query("select id from library.connection where id=$1 and lease=$2 for update")
        .bind(job.id)
        .bind(job.lease)
        .fetch_optional(conn)
        .await
        .ok()
        .flatten()
        .map(|_| ())
}
