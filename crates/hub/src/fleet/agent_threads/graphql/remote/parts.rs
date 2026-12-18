use super::{
    AgentThreadAnswerPayload, AgentThreadStopKind, AgentThreadStopTargetInput, Owner, TokenKind,
    Uuid, person_only, pool, refusal, refused, remote, schema_dependency,
};
use crate::fleet::agent_threads::managed::PartCipher;
use agent_threads::control::attach::remote::Part;
use async_graphql::{Context, ID, InputObject, Result};
use std::sync::Arc;

#[derive(InputObject)]
pub(super) struct AgentThreadPartInput {
    batch: ID,
    part: i32,
    total: i32,
    name: String,
    mime: String,
    size: i32,
    offset: i32,
    bytes: String,
}
pub(super) async fn upload(ctx: &Context<'_>, input: AgentThreadPartInput) -> Result<bool> {
    let owner = account(ctx)?;
    let vault = schema_dependency::<Arc<dyn PartCipher>>(ctx)?;
    let chunk = Part {
        name: input.name,
        mime: input.mime,
        bytes: input.bytes,
        size: input.size.try_into().map_err(|_| refused("MALFORMED"))?,
        offset: input.offset.try_into().map_err(|_| refused("MALFORMED"))?,
    };
    remote::files::stage(
        (pool(ctx)?, vault.as_ref()),
        (owner, uuid(&input.batch)?),
        (input.part, input.total),
        &chunk,
    )
    .await
    .map_err(|error| refusal(&error))?;
    Ok(true)
}

use super::AgentThreadLaunchProgram;
#[derive(InputObject)]
pub(super) struct AgentThreadStartInput {
    pub(super) launch: ID,
    pub(super) device: ID,
    pub(super) project: String,
    pub(super) folder: String,
    pub(super) program: AgentThreadLaunchProgram,
    pub(super) access: String,
    pub(super) shared_source: Option<ID>,
    pub(super) local_model: Option<String>,
    pub(super) prompt: String,
    pub(super) files: Option<ID>,
}

#[derive(InputObject)]
pub(super) struct AgentThreadPromptInput {
    pub(super) command: ID,
    pub(super) thread: ID,
    pub(super) prompt: String,
    pub(super) files: Option<ID>,
}

#[derive(async_graphql::SimpleObject, sqlx::FromRow)]
pub(super) struct AgentThreadConnection {
    last_poll_at: chrono::DateTime<chrono::Utc>,
    fresh: bool,
    files: bool,
}

pub(super) async fn connection(
    ctx: &Context<'_>,
    device: ID,
) -> Result<Option<AgentThreadConnection>> {
    account(ctx)?;
    sqlx::query_as("SELECT code_poll_at AS last_poll_at,
        code_poll_at > clock_timestamp() - interval '75 seconds' AND expires_at > clock_timestamp() AS fresh,
        code_files AS files FROM metrics.daemons JOIN devices.devices ON devices.id=daemons.device_id
        WHERE device_id=$1 AND code_poll_at IS NOT NULL AND metrics_source='daemon'")
        .bind(uuid(&device)?).fetch_optional(pool(ctx)?).await.map_err(crate::api_errors::internal)
}

pub(super) async fn targets(ctx: &Context<'_>) -> Result<Vec<super::AgentThreadStartTarget>> {
    use super::Program;
    let rows = remote::targets(pool(ctx)?, account(ctx)?)
        .await
        .map_err(|error| refusal(&error))?;
    Ok(rows
        .into_iter()
        .map(|row| AgentThreadStartTarget {
            native_profile: row.native_profile,
            device: row.device.to_string().into(),
            project: row.pair.project.to_string(),
            folder: row.pair.folder,
            program: match row.pair.program {
                Program::ClaudeCode => AgentThreadLaunchProgram::ClaudeCode,
                Program::Codex => AgentThreadLaunchProgram::Codex,
            },
            expires_at: row.expires_at,
        })
        .collect())
}

use async_graphql::SimpleObject;
use chrono::{DateTime, Utc};
pub(super) fn tool_owner(ctx: &Context<'_>, device: &ID) -> Result<Owner> {
    if !matches!(
        person_only(ctx)?.kind(),
        TokenKind::Login | TokenKind::Browser
    ) {
        return Err(refused("FORBIDDEN"));
    }
    Ok(Owner {
        account: account(ctx)?,
        device: uuid(device)?,
    })
}

pub(super) fn account(ctx: &Context<'_>) -> Result<Uuid> {
    let person = person_only(ctx)?
        .operator()
        .ok_or_else(|| refused("FORBIDDEN"))?;
    Ok(person.id.into())
}

pub(super) fn uuid(id: &ID) -> Result<Uuid> {
    id.parse::<Uuid>()
        .ok()
        .filter(|value| !value.is_nil())
        .ok_or_else(|| refused("MALFORMED"))
}

#[derive(SimpleObject)]
pub(super) struct AgentThreadStartTarget {
    pub(super) native_profile: bool,
    pub(super) device: ID,
    pub(super) project: String,
    pub(super) folder: String,
    pub(super) program: AgentThreadLaunchProgram,
    pub(super) expires_at: DateTime<Utc>,
}

#[derive(InputObject)]
pub(super) struct AgentThreadAnswerInput {
    pub(super) command: ID,
    pub(super) thread: ID,
    pub(super) process: ID,
    pub(super) revision: f64,
    pub(super) request: ID,
    pub(super) answer: AgentThreadAnswerPayload,
}

#[derive(InputObject)]
pub(super) struct AgentThreadStopInput {
    pub(super) command: ID,
    pub(super) thread: ID,
    /// The exact target of the control offer (a person who read `agentThreadControl`).
    pub(super) target: Option<AgentThreadStopTargetInput>,
    /// A stop by the thread alone: the hub takes the target from the live offer (R-773).
    pub(super) kind: Option<AgentThreadStopKind>,
}
