//! The sign-in book supplies the provider directly to the enrolled personal
//! runner. The launch and its fingerprint contain only a device identity.
use super::super::Start;
use super::{Error, Owner, PgConnection, Uuid};

fn denied() -> Error {
    Error::Refused("target_unavailable")
}

pub(in crate::fleet::agent_threads) async fn bind(
    conn: &mut PgConnection,
    owner: Owner,
    start: &Start,
    source: Uuid,
) -> Result<(), Error> {
    let result = sqlx::query("INSERT INTO agent_threads.native_provider_leases
        (account_id,device_id,launch_id,source,source_enrollment,target_enrollment,program,expires_at)
        SELECT $1,$2,$3,$4,f.threshold_enrollment_generation,d.threshold_enrollment_generation,$5,statement_timestamp()+interval '8 hours'
        FROM metrics.daemons d JOIN agent_threads.start_offers o ON d.device_id=o.device_id
        JOIN bots.sign_in_sources s ON s.device_id=$4 AND s.program=$5
        JOIN metrics.daemons f ON f.device_id=s.device_id
        WHERE d.device_id=$2 AND o.account_id=$1 AND o.enabled AND o.native_profile >= CASE WHEN $5='codex' THEN 1 ELSE 2 END AND d.device_id<>f.device_id
          AND o.tools_enrollment=d.threshold_enrollment_generation
          AND s.state='signed_in' AND s.copy='permitted'
          AND least(o.expires_at,d.expires_at,f.expires_at)>statement_timestamp() FOR SHARE OF s")
        .bind(owner.account).bind(owner.device).bind(start.launch).bind(source)
        .bind(start.pair.program.word()).execute(conn).await?;
    if result.rows_affected() == 1 {
        Ok(())
    } else {
        Err(denied())
    }
}

pub(super) async fn source(
    conn: &mut PgConnection,
    owner: Owner,
    launch: Uuid,
) -> Result<Option<Uuid>, Error> {
    Ok(sqlx::query_scalar(
        "SELECT source FROM agent_threads.native_provider_leases
        WHERE account_id=$1 AND device_id=$2 AND launch_id=$3",
    )
    .bind(owner.account)
    .bind(owner.device)
    .bind(launch)
    .fetch_optional(conn)
    .await?)
}

pub(super) async fn check(
    conn: &mut PgConnection,
    owner: Owner,
    launch: Uuid,
) -> Result<(), Error> {
    if source(conn, owner, launch).await?.is_some() {
        permit(conn, owner, launch, true).await?;
    }
    Ok(())
}

pub(in crate::fleet) async fn permit(
    conn: &mut PgConnection,
    owner: Owner,
    launch: Uuid,
    issued: bool,
) -> Result<(Uuid, String), Error> {
    sqlx::query_as(
        "SELECT g.source,g.program FROM agent_threads.live_native_profiles g
        JOIN agent_threads.launches l USING(account_id,device_id,launch_id)
        JOIN agent_threads.start_offers o USING(account_id,device_id)
        WHERE g.account_id=$1 AND g.device_id=$2 AND g.launch_id=$3 AND g.issued=$4
          AND l.program=g.program AND l.access='ask' AND o.enabled AND o.native_profile >= CASE WHEN g.program='codex' THEN 1 ELSE 2 END
          AND o.expires_at>clock_timestamp() AND l.claimed_at IS NOT NULL
          AND (l.evidence IS NULL OR l.evidence='created')
          AND ($4 OR (l.lease_end>clock_timestamp() AND l.evidence IS NULL))
          AND NOT EXISTS (SELECT FROM agent_threads.summaries s WHERE s.device_id=l.device_id
             AND s.runner_id=l.runner_id AND s.state='stopped')",
    )
    .bind(owner.account)
    .bind(owner.device)
    .bind(launch)
    .bind(issued)
    .fetch_optional(conn)
    .await?
    .ok_or_else(denied)
}

pub(in crate::fleet) async fn consume(
    conn: &mut PgConnection,
    owner: Owner,
    launch: Uuid,
) -> Result<(), Error> {
    let result = sqlx::query(
        "UPDATE agent_threads.native_provider_leases SET issued=true
        WHERE account_id=$1 AND launch_id=$2 AND device_id=$3 AND NOT revoked AND NOT issued",
    )
    .bind(owner.account)
    .bind(launch)
    .bind(owner.device)
    .execute(conn)
    .await?;
    if result.rows_affected() == 1 {
        Ok(())
    } else {
        Err(denied())
    }
}
