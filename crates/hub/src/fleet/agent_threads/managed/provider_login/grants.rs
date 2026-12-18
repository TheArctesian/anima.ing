//! Keep a failed or unconfirmed login closed, including after a lost acknowledgement.
use super::{
    Active, DeviceId, Event, Json, Login, Provider, Result, Value, confirm_success, json, refused,
};
use sqlx::PgPool;

fn program(login: &Login) -> &'static str {
    match login.provider {
        Provider::Claude => "claude_code",
        Provider::Codex => "codex",
    }
}

pub(super) async fn reserve(active: &Active, source: DeviceId) -> std::result::Result<(), ()> {
    let login = &active.login;
    let rows = sqlx::query(
        "INSERT INTO agent_threads.provider_grants AS old
         (device_id,workspace,generation,principal,program,source,source_enrollment,target_enrollment,session,expires_at)
         SELECT d.device_id,$2,$3,$4,$5,f.device_id,f.threshold_enrollment_generation,
                d.threshold_enrollment_generation,$7,statement_timestamp()+interval '8 hours'
         FROM metrics.daemons d JOIN metrics.daemons f ON f.device_id=$6
         JOIN bots.sign_in_sources s ON s.device_id=f.device_id AND s.program=$5
         WHERE d.device_id=$1 AND s.state='signed_in' AND s.copy='permitted'
           AND least(d.expires_at,f.expires_at)>statement_timestamp()
         ON CONFLICT (device_id,workspace,program) DO UPDATE SET
         access_id=CASE WHEN old.generation=$3 AND old.confirmed AND NOT old.revoked
           AND old.expires_at>statement_timestamp() AND old.source_enrollment=excluded.source_enrollment
           AND old.target_enrollment=excluded.target_enrollment THEN old.access_id ELSE excluded.access_id END,
         generation=$3,principal=$4,source=$6,source_enrollment=excluded.source_enrollment,
         target_enrollment=excluded.target_enrollment,session=$7,confirmed=false,revoked=false,
         expires_at=excluded.expires_at,pending_until=excluded.pending_until
         WHERE old.generation<$3 OR (old.generation=$3 AND old.principal=$4 AND old.source=$6
           AND (old.confirmed OR old.pending_until<=statement_timestamp()))",
    )
    .bind(active.device)
    .bind(login.workspace)
    .bind(i64::try_from(login.generation).map_err(|_| ())?)
    .bind(login.principal)
    .bind(program(login))
    .bind(source)
    .bind(login.session)
    .execute(&active.pool)
    .await
    .map_err(|_| ())?;
    (rows.rows_affected() == 1).then_some(()).ok_or(())
}

async fn confirm(active: &Active) -> Result<()> {
    let result = sqlx::query(
        "UPDATE agent_threads.provider_grants SET confirmed=true WHERE session=$1
         AND EXISTS (SELECT FROM agent_threads.live_provider_grants WHERE session=$1)",
    )
    .bind(active.login.session)
    .execute(&active.pool)
    .await
    .map_err(crate::api_errors::internal)?;
    (result.rows_affected() == 1)
        .then_some(())
        .ok_or_else(refused)
}

pub(super) async fn local(pool: &PgPool, device: DeviceId, login: &Login) -> Result<()> {
    let shared: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM agent_threads.provider_grants
         WHERE device_id=$1 AND workspace=$2 AND generation=$3 AND program=$4)",
    )
    .bind(device)
    .bind(login.workspace)
    .bind(i64::try_from(login.generation).map_err(|_| refused())?)
    .bind(program(login))
    .fetch_one(pool)
    .await
    .map_err(crate::api_errors::internal)?;
    if shared {
        return Err(refused());
    }
    Ok(())
}

pub(super) async fn shared_result(
    active: &Active,
    event: serde_json::Result<Event>,
) -> Result<Json<Value>> {
    match event {
        Ok(Event::SharedAccepted) => {
            confirm(active).await?;
            confirm_success(active).await
        }
        Ok(Event::Failed) => Ok(Json(json!({"state":"failed"}))),
        _ => Err(refused()),
    }
}
