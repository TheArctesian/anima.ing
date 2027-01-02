//! `startAgentSession` (K1, Section 6.16.1, R-770): the start of a session on a node through
//! the one start path of `startAgentThread` (R-458, K10 Section 6.5), with the same launch,
//! receipt, retry, capacity and audit rules. Write for a new session (OD-THR149 A); `continues`
//! is Person only. A start with no person present also needs "takes work" on the node
//! (OD-THR150 B). A start on the hub (OD-THR151 A) is a run of kind `session` on the runner of the
//! hub, with the gates of a run of a bot there (TH210, R-780; [`super::on_hub`]). On a one-click
//! hub the node of the same computer serves the hub: the start is a start on that node (R-782).
//! A start on any device goes to the machine that the hub picks ([`anywhere`], THR-291).

mod anywhere;
mod resume;
use resume::resume;

use async_graphql::{Context, ID, InputObject, Object, Result};
use uuid::Uuid;

use super::{
    AgentThreadLaunchProgram, AgentThreadLaunchReceipt, Caller, Owner, Pair, Program, Start,
    code_is_on, on_hub, refusal, refused, remote, shape, uuid, writer,
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    fleet::{
        access::Authenticated,
        agent_threads::{remote::hub::HubStart, sessions, terms},
        devices,
    },
    ids::DeviceId,
    work::projects,
};

/// The modes of THR-033, the first one the default.
const MODES: [&str; 4] = ["full_access", "accept_edits", "ask", "plan"];

#[derive(Default)]
pub struct SessionStartMutation;

#[Object(name = "AgentSessionStartMutation")]
impl SessionStartMutation {
    /// Starts a session of an agent program on a node with a first prompt (THR-281, THR-289).
    #[graphql(guard = "Authenticated")]
    async fn start_agent_session(
        &self,
        ctx: &Context<'_>,
        input: AgentSessionStartInput,
    ) -> Result<AgentThreadLaunchReceipt> {
        let (actor, account, caller) = writer(ctx)?;
        code_is_on(ctx).await?;
        input.check_saved(caller)?;
        input.check_local()?;
        let input = if input.any_device {
            anywhere::placed(ctx, account, input).await?
        } else {
            input
        };
        let start = (account, uuid(&input.launch)?);
        let program = program_of(input.program).into();
        let unattended = caller == Caller::Unattended;
        if unattended && input.continues.is_some() {
            return Err(coded(
                "Only the person can continue a session. Start a new session instead.",
                ErrorCode::Forbidden,
            ));
        }
        let device = if let Some(device) = &input.device {
            uuid(device)?
        } else {
            let Some(device) = on_hub::node_of_hub(ctx).await? else {
                terms::graphql::admit(ctx, start, (None, program)).await?;
                return start_on_hub(ctx, (actor, account, caller), input).await;
            };
            device
        };
        if input.account.is_some() {
            return Err(field(
                "account",
                "A session on a computer uses the sign-in of that computer. Leave out the account.",
            ));
        }
        if input.persist_workspace == Some(true) {
            return Err(field(
                "persistWorkspace",
                "This computer does not have a hosted runner.",
            ));
        }
        terms::graphql::admit(ctx, start, (Some(device.into()), program)).await?;
        let db = pool(ctx)?;
        let start = node_start(db, (account, device), input, unattended).await?;
        let pace = schema_dependency::<remote::MutationPace>(ctx)?;
        let row = remote::start(db, Owner { account, device }, start, (actor, pace))
            .await
            .map_err(|error| refusal(&error))?;
        shape::view(&row)
    }
}

async fn node_start(
    db: &sqlx::PgPool,
    (account, device): (Uuid, Uuid),
    input: AgentSessionStartInput,
    unattended: bool,
) -> Result<Start> {
    known_device(db, device).await?;
    let program = program_of(input.program);
    let pair = Pair {
        project: project(db, &input.project).await?,
        folder: String::new(),
        program,
    };
    let resume = resume(
        db,
        input.continues.as_ref(),
        (device, program),
        input.local_model.as_deref(),
    )
    .await?;
    let pair = Pair {
        folder: folder(db, (account, device), input.folder, &pair).await?,
        ..pair
    };
    Ok(Start {
        launch: uuid(&input.launch)?,
        pair,
        access: if input.local_model.is_some() {
            "local_ask".into()
        } else {
            access(input.access)?
        },
        shared_source: None,
        local_model: input.local_model,
        prompt: prompt(input.prompt)?,
        files: None,
        resume,
        unattended,
    })
}

/// The start of a session (Section 6.16.1).
#[derive(InputObject)]
struct AgentSessionStartInput {
    launch: ID,
    device: Option<ID>,
    /// The hub picks the least busy machine that can take the start (THR-291).
    #[graphql(default = false)]
    any_device: bool,
    program: AgentThreadLaunchProgram,
    project: String,
    folder: Option<String>,
    access: Option<String>,
    prompt: String,
    local_model: Option<String>,
    continues: Option<ID>,
    /// Read by the start on the hub (THR-290, TH210); a start on a node does not need it.
    #[graphql(default = false)]
    hub_load: bool,
    #[graphql(default_with = "Some(false)")]
    persist_workspace: Option<bool>,
    /// An account of the hub (THR-342); null for the default of the program. Not with a computer.
    account: Option<ID>,
}

impl AgentSessionStartInput {
    fn check_local(&self) -> Result<()> {
        if self.local_model.is_some()
            && (self.continues.is_none()
                || self.device.is_none()
                || self.any_device
                || self.access.as_deref() != Some("local_ask"))
        {
            return Err(field(
                "localModel",
                "Continue the local session on its original computer in Ask mode.",
            ));
        }
        Ok(())
    }

    fn check_saved(&self, caller: Caller) -> Result<()> {
        if self.persist_workspace != Some(true) {
            return Ok(());
        }
        if caller != Caller::Person {
            return Err(coded(
                "Only a person can keep a hub checkout.",
                ErrorCode::Forbidden,
            ));
        }
        if self.any_device || self.device.is_some() || self.access.as_deref() != Some("ask") {
            return Err(field(
                "persistWorkspace",
                "Choose the hub and Ask mode to keep this checkout.",
            ));
        }
        Ok(())
    }
}

/// A start on the hub: `folder` and `continues` are `VALIDATION` there; the runner of the hub
/// checks the rest (TH210, OD-THR151 A).
async fn start_on_hub(
    ctx: &Context<'_>,
    (actor, account, caller): (remote::Actor, Uuid, Caller),
    input: AgentSessionStartInput,
) -> Result<AgentThreadLaunchReceipt> {
    if input.folder.is_some() {
        return Err(field(
            "folder",
            "The hub chooses the checkout. Leave out the folder.",
        ));
    }
    if input.continues.is_some() {
        return Err(field(
            "continues",
            "A session on the hub starts new; continue a session on its node.",
        ));
    }
    let start = HubStart {
        launch: uuid(&input.launch)?,
        project: project(pool(ctx)?, &input.project).await?,
        program: program_of(input.program),
        access: access(input.access)?,
        prompt: prompt(input.prompt)?,
        unattended: caller == Caller::Unattended,
        agent_account: input.account.as_ref().map(uuid).transpose()?,
        saved_repository: (input.persist_workspace == Some(true))
            .then(|| input.project.to_ascii_lowercase()),
    };
    let receipt = on_hub::start(
        ctx,
        (account, actor),
        (start, input.project),
        input.hub_load,
    )
    .await?;
    shape::view(&receipt)
}

fn field(name: &'static str, message: &str) -> async_graphql::Error {
    invalid(&[FieldError::new(name, message)])
}

const fn program_of(program: AgentThreadLaunchProgram) -> Program {
    match program {
        AgentThreadLaunchProgram::ClaudeCode => Program::ClaudeCode,
        AgentThreadLaunchProgram::Codex => Program::Codex,
    }
}

/// `DEVICE_NOT_FOUND` for a device that the hub does not have, before any other check of it.
async fn known_device(db: &sqlx::PgPool, device: Uuid) -> Result<()> {
    match devices::get(db, DeviceId::from(device)).await {
        Ok(_) => Ok(()),
        Err(devices::Error::NotFound(_)) => Err(refused("DEVICE_NOT_FOUND")),
        Err(error) => Err(internal(error)),
    }
}

/// The project of the repository `host/owner/name`.
async fn project(db: &sqlx::PgPool, name: &str) -> Result<Uuid> {
    projects::project_of_repository_name(db, name)
        .await
        .map_err(internal)?
        .map(Uuid::from)
        .ok_or_else(|| {
            field(
                "project",
                "Name a repository of a project of the hub, host/owner/name.",
            )
        })
}

/// The folder given, or the one fresh offer of the node for this program and project.
async fn folder(
    db: &sqlx::PgPool,
    (account, device): (Uuid, Uuid),
    given: Option<String>,
    pair: &Pair,
) -> Result<String> {
    if let Some(folder) = given {
        return Ok(folder);
    }
    let offers = remote::targets(db, account)
        .await
        .map_err(|error| refusal(&error))?;
    let mut matching = offers.into_iter().filter(|target| {
        target.device == device
            && target.pair.program == pair.program
            && target.pair.project == pair.project
    });
    match (matching.next(), matching.next()) {
        (Some(only), None) => Ok(only.pair.folder),
        _ => Err(field(
            "folder",
            "Name the folder: the node offers no single folder for this program and project.",
        )),
    }
}

fn access(given: Option<String>) -> Result<String> {
    let access = given.unwrap_or_else(|| MODES[0].to_owned());
    if MODES.contains(&access.as_str()) {
        Ok(access)
    } else {
        Err(field(
            "access",
            "Choose full_access, accept_edits, ask or plan.",
        ))
    }
}

fn prompt(prompt: String) -> Result<String> {
    if remote::valid_prompt(&prompt) {
        Ok(prompt)
    } else {
        Err(field("prompt", "Write a first prompt of at most 64 KiB."))
    }
}

#[cfg(test)]
mod tests;
