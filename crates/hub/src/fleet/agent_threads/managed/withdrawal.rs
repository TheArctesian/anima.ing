//! End only sessions that actually started under a shared workspace grant.
//! The calling poll holds the device lock. A lost delivery reuses the queued
//! command and request ID through the ordinary managed receipt protocol.
use super::Result;
use crate::ids::DeviceId;
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;

pub(super) async fn queue_stops(
    tx: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<()> {
    sqlx::query(
        "WITH withdrawn AS (
           SELECT gen_random_uuid() AS stop_id,c.request,c.workspace,c.generation,c.principal
           FROM agent_threads.commands c
           JOIN agent_threads.active_code_sessions a USING(request,device_id,workspace,generation,principal)
           JOIN agent_threads.workspaces w USING(device_id,workspace,generation)
           WHERE c.device_id=$1 AND c.provider_access IS NOT NULL
             AND w.enabled AND w.ready AND c.state IN ('completed','unresolved')
             AND NOT agent_threads.access_current(c)
             AND NOT EXISTS (
               SELECT FROM agent_threads.provider_grants g
               JOIN agent_threads.live_provider_grants v USING(session)
               WHERE g.access_id=c.provider_access AND NOT g.confirmed AND g.pending_until>statement_timestamp())
             AND NOT EXISTS (
               SELECT FROM agent_threads.commands s
               WHERE s.device_id=c.device_id AND s.workspace=c.workspace AND s.generation=c.generation
                 AND s.principal=c.principal AND s.payload->'action'->>'call'='stop'
                 AND s.payload->'action'->>'thread'=c.request::text
                 AND s.state NOT IN ('expired','revoked'))
           ORDER BY c.created_at,c.request LIMIT 16
         )
         INSERT INTO agent_threads.commands
           (request,device_id,workspace,generation,principal,payload,state,created_at,expires_at)
         SELECT stop_id,$1,workspace,generation,principal,
           jsonb_build_object('request',stop_id,'workspace',workspace,'generation',generation,
             'principal',principal,'action',jsonb_build_object('call','stop','thread',request)),
           'queued',$2,$3 FROM withdrawn",
    )
    .bind(device)
    .bind(now)
    .bind(now + TimeDelta::minutes(5))
    .execute(tx)
    .await?;
    Ok(())
}

#[cfg(all(test, unix))]
mod tests;
