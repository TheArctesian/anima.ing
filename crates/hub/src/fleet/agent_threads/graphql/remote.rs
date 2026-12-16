mod on_hub;
mod parts;
use parts::{AgentThreadPromptInput, AgentThreadStartInput};
mod session_start;
mod shape;

pub use self::session_start::SessionStartMutation;

pub(crate) use self::shape::AgentThreadLaunchProgram as LaunchProgram;

use async_graphql::{Context, ErrorExtensions as _, ID, InputObject, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use self::shape::{
    AgentThreadAnswerPayload, AgentThreadCommandReceipt, AgentThreadControlView,
    AgentThreadLaunchProgram, AgentThreadLaunchReceipt, AgentThreadStopKind,
    AgentThreadStopTargetInput,
};
use super::super::remote::{self, Caller, Error, Owner, Pair, Payload, Program, Start};
use crate::{
    api_errors::{internal, pool, schema_dependency},
    fleet::{
        access::{Identity, TokenKind, person_only},
        events::{ActorKind, ClientAddr},
    },
};

#[derive(Default)]
pub struct RemoteQuery;

#[Object(name = "AgentThreadRemoteQuery")]
impl RemoteQuery {
    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn agent_thread_connection(
        &self,
        ctx: &Context<'_>,
        device: ID,
    ) -> Result<Option<parts::AgentThreadConnection>> {
        parts::connection(ctx, device).await
    }

    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn agent_thread_start_targets(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<AgentThreadStartTarget>> {
        let rows = remote::targets(pool(ctx)?, account(ctx)?)
            .await
            .map_err(|error| refusal(&error))?;
        Ok(rows
            .into_iter()
            .map(|row| AgentThreadStartTarget {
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

    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn agent_thread_launch(
        &self,
        ctx: &Context<'_>,
        launch: ID,
    ) -> Result<AgentThreadLaunchReceipt> {
        let row = remote::launch_receipt(pool(ctx)?, account(ctx)?, uuid(&launch)?)
            .await
            .map_err(|error| refusal(&error))?;
        shape::view(&row)
    }

    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn agent_thread_control(
        &self,
        ctx: &Context<'_>,
        thread: ID,
    ) -> Result<AgentThreadControlView> {
        let offer = on_hub::offer(ctx, account(ctx)?, uuid(&thread)?).await?;
        Ok(AgentThreadControlView {
            thread,
            offer: offer.as_ref().map(shape::view).transpose()?,
        })
    }

    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn agent_thread_command(
        &self,
        ctx: &Context<'_>,
        command: ID,
    ) -> Result<AgentThreadCommandReceipt> {
        let row = remote::command_receipt(pool(ctx)?, account(ctx)?, command.as_str())
            .await
            .map_err(|error| refusal(&error))?;
        shape::view(&row)
    }
}

#[derive(Default)]
pub struct RemoteMutation;

#[Object(name = "AgentThreadRemoteMutation")]
impl RemoteMutation {
    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn upload_agent_thread_part(
        &self,
        ctx: &Context<'_>,
        input: parts::AgentThreadPartInput,
    ) -> Result<bool> {
        parts::upload(ctx, input).await
    }

    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn start_agent_thread(
        &self,
        ctx: &Context<'_>,
        input: AgentThreadStartInput,
    ) -> Result<AgentThreadLaunchReceipt> {
        let owner = Owner {
            account: account(ctx)?,
            device: uuid(&input.device)?,
        };
        let row = remote::start(
            pool(ctx)?,
            owner,
            Start {
                launch: uuid(&input.launch)?,
                pair: Pair {
                    project: uuid(&input.project.into())?,
                    folder: input.folder,
                    program: match input.program {
                        AgentThreadLaunchProgram::ClaudeCode => Program::ClaudeCode,
                        AgentThreadLaunchProgram::Codex => Program::Codex,
                    },
                },
                access: input.access,
                prompt: input.prompt,
                files: input.files.as_ref().map(uuid).transpose()?,
                resume: None,
                unattended: false,
            },
            (actor(ctx)?, schema_dependency::<remote::MutationPace>(ctx)?),
        )
        .await
        .map_err(|error| refusal(&error))?;
        shape::view(&row)
    }

    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn send_agent_thread_prompt(
        &self,
        ctx: &Context<'_>,
        input: AgentThreadPromptInput,
    ) -> Result<AgentThreadCommandReceipt> {
        if input.files.is_some() {
            account(ctx)?;
        }
        command(
            ctx,
            writer(ctx)?,
            (input.command, input.thread),
            Payload::Prompt {
                prompt: input.prompt,
                files: input.files.as_ref().map(uuid).transpose()?,
            },
        )
        .await
    }

    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn answer_agent_thread_request(
        &self,
        ctx: &Context<'_>,
        input: AgentThreadAnswerInput,
    ) -> Result<AgentThreadCommandReceipt> {
        let actor = actor(ctx)?;
        // Person only (R-780 item 3, MCP-005): a login that declares an AI agent is not.
        if actor.0.actor.kind() == ActorKind::Agent {
            return Err(refused("FORBIDDEN"));
        }
        let person = (actor, account(ctx)?, Caller::Person);
        let payload = Payload::Answer {
            process: input.process.to_string(),
            revision: shape::revision(input.revision)?,
            request: input.request.to_string(),
            answer: shape::input(&input.answer, "invalid_answer")?,
        };
        command(ctx, person, (input.command, input.thread), payload).await
    }

    #[graphql(guard = "crate::fleet::access::Authenticated")]
    async fn stop_agent_thread(
        &self,
        ctx: &Context<'_>,
        input: AgentThreadStopInput,
    ) -> Result<AgentThreadCommandReceipt> {
        let writer = writer(ctx)?;
        let payload = match (&input.target, input.kind) {
            (Some(target), None) => Payload::Stop {
                target: shape::input(target, "target_stale")?,
            },
            (None, Some(kind)) => Payload::StopLive {
                stop: shape::input(&kind, "target_stale")?,
            },
            _ => {
                return Err(crate::api_errors::invalid(&[
                    crate::api_errors::FieldError::new(
                        "target",
                        "Give exactly one of target and kind.",
                    ),
                ]));
            }
        };
        command(ctx, writer, (input.command, input.thread), payload).await
    }
}

async fn command(
    ctx: &Context<'_>,
    (actor, account, caller): (remote::Actor, Uuid, Caller),
    (id, thread): (ID, ID),
    payload: Payload,
) -> Result<AgentThreadCommandReceipt> {
    let writer = (actor.clone(), account, caller);
    let payload =
        match on_hub::command(ctx, writer, (id.to_string(), uuid(&thread)?), payload).await? {
            Ok(row) => return shape::view(&row),
            Err(payload) => payload,
        };
    let row = remote::admit(
        (
            pool(ctx)?,
            actor,
            (schema_dependency::<remote::MutationPace>(ctx)?, caller),
        ),
        account,
        (id.as_str(), uuid(&thread)?),
        payload,
    )
    .await
    .map_err(|error| refusal(&error))?;
    shape::view(&row)
}

/// The actor, the account and the rate of a token of the Write tier (Section 6.16.1): a person,
/// or an API key or a request that declares an AI agent, which spends buckets of its own.
fn writer(ctx: &Context<'_>) -> Result<(remote::Actor, Uuid, Caller)> {
    let identity = schema_dependency::<Identity>(ctx)?;
    let operator = identity.operator().ok_or_else(|| refused("FORBIDDEN"))?;
    let caller =
        if identity.kind() == TokenKind::ApiKey || operator.actor.kind() == ActorKind::Agent {
            Caller::Unattended
        } else {
            Caller::Person
        };
    let actor = (operator.clone(), *schema_dependency::<ClientAddr>(ctx)?);
    Ok((actor, operator.id.into(), caller))
}

fn actor(ctx: &Context<'_>) -> Result<remote::Actor> {
    let actor = person_only(ctx)?
        .operator()
        .ok_or_else(|| refused("FORBIDDEN"))?;
    Ok((actor.clone(), *schema_dependency::<ClientAddr>(ctx)?))
}

fn account(ctx: &Context<'_>) -> Result<Uuid> {
    let person = person_only(ctx)?
        .operator()
        .ok_or_else(|| refused("FORBIDDEN"))?;
    Ok(person.id.into())
}

fn uuid(id: &ID) -> Result<Uuid> {
    id.parse::<Uuid>()
        .ok()
        .filter(|value| !value.is_nil())
        .ok_or_else(|| refused("MALFORMED"))
}

fn refusal(error: &Error) -> async_graphql::Error {
    match error {
        Error::Refused(code) => refused(code),
        // Errors at this boundary can originate from parsing or storing private content.
        _ => internal(std::io::Error::other("remote thread request failed")),
    }
}

fn refused(code: &'static str) -> async_graphql::Error {
    let message = if code == "RATE_LIMITED" {
        "Too many new remote thread requests. Try again shortly with the same request ID."
    } else {
        "Remote thread request refused."
    };
    async_graphql::Error::new(message).extend_with(|_, extensions| extensions.set("code", code))
}

#[derive(SimpleObject)]
struct AgentThreadStartTarget {
    device: ID,
    project: String,
    folder: String,
    program: AgentThreadLaunchProgram,
    expires_at: DateTime<Utc>,
}

#[derive(InputObject)]
struct AgentThreadAnswerInput {
    command: ID,
    thread: ID,
    process: ID,
    revision: f64,
    request: ID,
    answer: AgentThreadAnswerPayload,
}

#[derive(InputObject)]
struct AgentThreadStopInput {
    command: ID,
    thread: ID,
    /// The exact target of the control offer (a person who read `agentThreadControl`).
    target: Option<AgentThreadStopTargetInput>,
    /// A stop by the thread alone: the hub takes the target from the live offer (R-773).
    kind: Option<AgentThreadStopKind>,
}
