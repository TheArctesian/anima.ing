mod pending;
use super::{Error, Result};
use crate::ids::DeviceId;
use agent_threads::managed::Command;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

pub(in crate::fleet::agent_threads) async fn enqueue(
    tx: &mut PgConnection,
    device: DeviceId,
    command: &Command,
    (now, vault): (DateTime<Utc>, Option<&dyn super::PartCipher>),
) -> Result<bool> {
    if !command.fits() {
        return Err(Error::Refused("Invalid managed Code command."));
    }
    let payload = super::files::payload(device, command, vault)?;
    if replay(tx, device, command.request, &payload).await? {
        return Ok(false);
    }
    ready(tx, device, command, now).await?;
    check_access(tx, device, command).await?;
    if let agent_threads::control::Action::Send { thread, .. } = &command.action {
        pending::check(tx, device, command, *thread).await?;
    }
    if matches!(command.action, agent_threads::control::Action::Start { .. }) {
        check_phone_start(tx, device, command).await?;
    }
    #[cfg(unix)]
    if matches!(command.action, agent_threads::control::Action::Start { .. })
        && super::super::handoffs::continuation::pending_agent(tx, device, command).await?
    {
        return Err(Error::Refused(
            "Wait for the previous session's continuation to settle.",
        ));
    }
    let inserted = sqlx::query(
        "INSERT INTO agent_threads.commands
        (request,device_id,workspace,generation,principal,payload,state,created_at,expires_at,provider_access)
        VALUES ($1,$2,$3,$4,$5,$6,'queued',$7,$8,
            (SELECT g.access_id FROM agent_threads.provider_grants g
             WHERE g.device_id=$2 AND g.workspace=$3 AND g.generation=$4 AND g.principal=$5
               AND $6::jsonb->'action'->>'call'='start' AND g.program=$6::jsonb->'action'->>'program'
               AND coalesce($6::jsonb->'action'->>'model','') !~ '^@(ollama|lmstudio|local)/')) ON CONFLICT (request) DO NOTHING",
    )
    .bind(command.request)
    .bind(device)
    .bind(command.workspace)
    .bind(i64::try_from(command.generation)?)
    .bind(command.principal)
    .bind(&payload)
    .bind(now)
    .bind(now + TimeDelta::minutes(5))
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if inserted == 0 && !replay(tx, device, command.request, &payload).await? {
        return Err(Error::Refused("Could not confirm the existing command."));
    }
    Ok(inserted == 1)
}

async fn check_access(tx: &mut PgConnection, device: DeviceId, command: &Command) -> Result<()> {
    if command.is_upload() {
        return Ok(());
    }
    let allowed: bool = sqlx::query_scalar("SELECT agent_threads.provider_allowed($1,$2,$3,$4,$5)")
        .bind(device)
        .bind(command.workspace)
        .bind(i64::try_from(command.generation)?)
        .bind(command.principal)
        .bind(serde_json::to_value(&command.action)?)
        .fetch_one(tx)
        .await?;
    if !allowed {
        return Err(Error::Refused(
            "Shared sign-in expired or unavailable. Reconnect the source and verify sharing before continuing.",
        ));
    }
    Ok(())
}

async fn replay(
    tx: &mut PgConnection,
    device: DeviceId,
    request: Uuid,
    payload: &Value,
) -> Result<bool> {
    let held = sqlx::query_as::<_, (DeviceId, Value)>(
        "SELECT device_id, payload FROM agent_threads.commands WHERE request=$1",
    )
    .bind(request)
    .fetch_optional(tx)
    .await?;
    match held {
        None => Ok(false),
        Some((id, body)) if id == device && super::files::same(&body, payload) => Ok(true),
        Some(_) => Err(Error::Refused(
            "The request identity belongs to another command.",
        )),
    }
}

pub(super) async fn enabled(
    tx: &mut PgConnection,
    device: DeviceId,
    workspace: Uuid,
    enabled: bool,
) -> Result<()> {
    if enabled {
        // Serialize against the handoff owner's locks on both node rows.
        sqlx::query(
            "SELECT device_id FROM agent_threads.workspace_nodes WHERE device_id=$1 FOR UPDATE",
        )
        .bind(device)
        .execute(&mut *tx)
        .await?;
        if super::super::handoffs::reserved(&mut *tx, workspace).await? {
            return Err(Error::Refused("This workspace has an active handoff."));
        }
    }
    let updated = sqlx::query(
        "UPDATE agent_threads.workspaces SET enabled=$3 WHERE device_id=$1 AND workspace=$2",
    )
    .bind(device)
    .bind(workspace)
    .bind(enabled)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if updated == 0 {
        return Err(Error::Refused("The device has not offered this workspace."));
    }
    if !enabled {
        revoke(tx, device, workspace).await?;
    }
    Ok(())
}

#[cfg(unix)]
pub(in crate::fleet::agent_threads) async fn close_for_handoff(
    tx: &mut PgConnection,
    device: DeviceId,
    workspace: Uuid,
) -> std::result::Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE agent_threads.workspaces SET enabled=false WHERE device_id=$1 AND workspace=$2",
    )
    .bind(device)
    .bind(workspace)
    .execute(&mut *tx)
    .await?;
    revoke(tx, device, workspace).await
}

async fn revoke(
    tx: &mut PgConnection,
    device: DeviceId,
    workspace: Uuid,
) -> std::result::Result<(), sqlx::Error> {
    sqlx::query("UPDATE agent_threads.previews SET revoked=true WHERE device_id=$1 AND workspace=$2 AND NOT revoked")
        .bind(device).bind(workspace).execute(&mut *tx).await?;
    sqlx::query("UPDATE agent_threads.commands SET payload=CASE WHEN state='queued' THEN payload - 'part' ELSE payload END, state=CASE WHEN state='queued' THEN 'revoked' ELSE 'unresolved' END
        WHERE device_id=$1 AND workspace=$2 AND state IN ('queued','offered')")
        .bind(device).bind(workspace).execute(tx).await?;
    Ok(())
}

pub(super) async fn status(pool: &PgPool, request: Uuid, principal: Uuid) -> Result<Option<Value>> {
    Ok(sqlx::query_scalar(
        "SELECT jsonb_build_object('request',request,'device',device_id,
        'workspace',workspace,'generation',generation,'state',state,'result',result,
        'hubThread',(SELECT s.id FROM agent_threads.summaries s
          WHERE s.device_id=c.device_id AND s.runner_id=c.request))
        FROM agent_threads.commands c WHERE request=$1 AND principal=$2",
    )
    .bind(request)
    .bind(principal)
    .fetch_optional(pool)
    .await?)
}

pub(super) async fn workspaces(
    pool: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
    principal: Option<Uuid>,
) -> Result<Vec<Value>> {
    let rows = sqlx::query_scalar(
        "SELECT jsonb_build_object('workspace',workspace,'generation',generation,
        'enabled',enabled,'ready',(ready AND seen_at >= $2),'seenAt',seen_at,
        'sharing', (SELECT jsonb_object_agg(g.program,jsonb_build_object(
            'source',g.source,'expiresAt',g.expires_at,'available',v.session IS NOT NULL))
          FROM agent_threads.provider_grants g LEFT JOIN agent_threads.live_provider_grants v
          ON v.session=g.session AND v.confirmed WHERE w.enabled AND g.principal=$3
            AND g.workspace=w.workspace AND g.device_id=w.device_id AND g.generation=w.generation),
        'session', (SELECT jsonb_build_object('request',c.request,'program',c.program,'pending',c.pending OR EXISTS (
            SELECT FROM agent_threads.pending_phone_deliveries p
            WHERE p.device_id=c.device_id AND p.workspace=c.workspace AND p.generation=c.generation
              AND p.principal=c.principal AND p.thread=c.request::text))
          FROM agent_threads.active_code_sessions c
          WHERE w.enabled AND c.device_id=w.device_id AND c.workspace=w.workspace
            AND c.generation=w.generation AND c.principal=$3
          ORDER BY c.created_at DESC,c.request DESC LIMIT 1),
        'listeningPorts',CASE WHEN $3::uuid IS NOT NULL AND enabled AND ready AND seen_at >= $2
            THEN listening_ports ELSE '{}'::integer[] END)
        FROM agent_threads.workspaces w WHERE device_id=$1 ORDER BY workspace LIMIT 128",
    )
    .bind(device)
    .bind(now - TimeDelta::seconds(30))
    .bind(principal)
    .fetch_all(pool)
    .await?;
    #[cfg(unix)]
    if let Some(principal) = principal {
        return Ok(
            super::super::handoffs::continuation::with_views(pool, device, principal, rows).await?,
        );
    }
    Ok(rows)
}

async fn ready(
    tx: &mut PgConnection,
    device: DeviceId,
    command: &Command,
    now: DateTime<Utc>,
) -> Result<()> {
    let ready = sqlx::query_scalar::<_, bool>(
        "SELECT enabled AND ready AND generation=$3 AND seen_at >= $4
         FROM agent_threads.workspaces WHERE device_id=$1 AND workspace=$2 FOR UPDATE",
    )
    .bind(device)
    .bind(command.workspace)
    .bind(i64::try_from(command.generation)?)
    .bind(now - TimeDelta::seconds(30))
    .fetch_optional(&mut *tx)
    .await?;
    if ready != Some(true) {
        return Err(Error::Refused(
            "Enable a connected, ready workspace before sending a command.",
        ));
    }
    if (command.uses_files() || matches!(command.action, agent_threads::control::Action::Models)) && !sqlx::query_scalar::<_,bool>(
        "SELECT EXISTS (SELECT 1 FROM agent_threads.workspace_owners WHERE device_id=$1 AND workspace=$2 AND principal=$3 AND NOT deleted)"
    ).bind(device).bind(command.workspace).bind(command.principal).fetch_one(&mut *tx).await? {
        return Err(Error::Refused("Only the workspace owner can transfer files or check models."));
    }
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM agent_threads.commands WHERE device_id=$1 AND workspace=$2",
    )
    .bind(device)
    .bind(command.workspace)
    .fetch_one(&mut *tx)
    .await?;
    if count >= 4096 {
        return Err(Error::Refused("This workspace's command archive is full."));
    }
    Ok(())
}

/// The workspace lock acquired by ready serializes competing first prompts.
/// Preserve explicit multi-session support on manually managed workspaces.
async fn check_phone_start(tx: &mut PgConnection, device: DeviceId, cmd: &Command) -> Result<()> {
    let other: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM agent_threads.active_code_sessions c
         JOIN agent_threads.workspace_owners o USING(device_id,workspace,principal)
         WHERE c.device_id=$1 AND c.workspace=$2 AND c.generation=$3 AND c.principal=$4
           AND c.request<>$5 AND o.phone_project IS NOT NULL AND NOT o.deleted)",
    )
    .bind(device)
    .bind(cmd.workspace)
    .bind(i64::try_from(cmd.generation)?)
    .bind(cmd.principal)
    .bind(cmd.request)
    .fetch_one(tx)
    .await?;
    if other {
        return Err(Error::Refused(
            "This project already has a session. Open it to continue.",
        ));
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests;
