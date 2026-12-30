//! The K1 fields of the terms confirmation, and the refusal of a start that has none.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use agent_threads::control::Action;
use async_graphql::{
    Context, Enum, ErrorExtensions as _, ID, InputObject, Object, Result, SimpleObject,
};
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::{
    Program, confirmed_at,
    row::{Row, Verdict},
    store,
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool},
    fleet::{
        access::{Authenticated, person_only},
        events::{ActorKind, AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    },
    ids::DeviceId,
};

const NEEDED: &str = "A person must confirm the terms of this agent on this device first. Update the Anima.ing application and start again, or run `anima code terms confirm`.";

/// The refusal of a start with no confirmation. `device` is null for the hub, so a client that let
/// the hub pick the machine can ask for the right one.
///
/// # Errors
/// `TERMS_NOT_CONFIRMED` while the start waits, `INTERNAL` when the store fails.
pub(in crate::fleet::agent_threads) async fn admit(
    ctx: &Context<'_>,
    start: (Uuid, Uuid),
    (device, program): (Option<DeviceId>, Program),
) -> Result<()> {
    if !super::waits(pool(ctx)?, start, (device, program))
        .await
        .map_err(|_| {
            internal(std::io::Error::other(
                "the terms confirmations were not read",
            ))
        })?
    {
        return Ok(());
    }
    Err(
        async_graphql::Error::new(NEEDED).extend_with(|_, extensions| {
            extensions.set("code", "TERMS_NOT_CONFIRMED");
            extensions.set("program", program.word());
            extensions.set("device", device.map(|id| id.to_string()));
        }),
    )
}

/// [`admit`] for a command of a managed workspace, of which only a start waits.
///
/// # Errors
/// As [`admit`].
pub(in crate::fleet::agent_threads) async fn admit_action(
    ctx: &Context<'_>,
    start: (Uuid, Uuid),
    device: DeviceId,
    action: &Action,
) -> Result<()> {
    match action {
        Action::Start { program, .. } => admit(ctx, start, (Some(device), (*program).into())).await,
        _ => Ok(()),
    }
}

/// The terms of one agent program and their confirmation on one device, or on the hub.
#[derive(SimpleObject)]
struct AgentTerms {
    program: Program,
    vendor: &'static str,
    verdict: Verdict,
    /// The day of the last check, `YYYY-MM-DD`.
    checked_on: &'static str,
    url: &'static str,
    revision: String,
    confirmed_at: Option<DateTime<Utc>>,
}

impl AgentTerms {
    fn of(row: &'static Row, held: &[store::Confirmation]) -> Self {
        Self {
            program: row.program,
            vendor: row.vendor,
            verdict: row.verdict,
            checked_on: row.checked,
            url: row.url,
            revision: row.revision(),
            confirmed_at: confirmed_at(held, row),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
#[graphql(rename_items = "snake_case")]
enum AgentTermsAnswer {
    Confirm,
    NotNow,
    Withdraw,
}

impl AgentTermsAnswer {
    const fn word(self) -> &'static str {
        match self {
            Self::Confirm => "confirm",
            Self::NotNow => "not_now",
            Self::Withdraw => "withdraw",
        }
    }
}

#[derive(InputObject)]
struct AgentTermsInput {
    device: Option<ID>,
    program: Program,
    /// The revision of the terms that the person read.
    revision: String,
    answer: AgentTermsAnswer,
}

#[derive(Default)]
pub struct Query;

#[Object(name = "AgentTermsQuery")]
impl Query {
    #[graphql(guard = "Authenticated")]
    async fn agent_terms(&self, ctx: &Context<'_>, device: Option<ID>) -> Result<Vec<AgentTerms>> {
        let held = store::confirmations(pool(ctx)?, device_id(device.as_ref())?)
            .await
            .map_err(internal)?;
        Ok(Program::ALL
            .map(|program| AgentTerms::of(program.row(), &held))
            .into())
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "AgentTermsMutation")]
impl Mutation {
    #[graphql(guard = "Authenticated")]
    async fn answer_agent_terms(
        &self,
        ctx: &Context<'_>,
        input: AgentTermsInput,
    ) -> Result<AgentTerms> {
        let operator = person_only(ctx)?.operator();
        // The person answers, never an agent for the person (MCP-005).
        if operator.is_none_or(|one| one.actor.kind() == ActorKind::Agent) {
            return Err(coded(
                "Only a person can answer for the terms of an agent.",
                ErrorCode::Forbidden,
            ));
        }
        let row = input.program.row();
        if input.revision != row.revision() {
            return Err(coded(
                "The terms of this agent changed. Read them again.",
                ErrorCode::Conflict,
            ));
        }
        let device = device_id(input.device.as_ref())?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let name = match device {
            Some(id) => Some((id, known(&mut tx, id).await?)),
            None => None,
        };
        match input.answer {
            AgentTermsAnswer::Confirm => store::confirm(&mut tx, device, row, trail.now).await,
            AgentTermsAnswer::Withdraw => store::withdraw(&mut tx, device, row).await,
            AgentTermsAnswer::NotNow => Ok(()),
        }
        .map_err(internal)?;
        trail
            .write(&mut tx, entry(name, row, input.answer))
            .await
            .map_err(internal)?;
        let held = store::confirmations(&mut *tx, device)
            .await
            .map_err(internal)?;
        tx.commit().await.map_err(internal)?;
        Ok(AgentTerms::of(row, &held))
    }
}

/// The entry of THR-235: the person and the time are the entry's own.
fn entry(device: Option<(DeviceId, String)>, row: &Row, answer: AgentTermsAnswer) -> TrailEntry {
    let place = device.as_ref().map_or("the hub", |(_, name)| name.as_str());
    let program = row.program.word();
    let message = match answer {
        AgentTermsAnswer::Confirm => format!("The terms of {program} were confirmed on {place}."),
        AgentTermsAnswer::NotNow => {
            format!("The terms of {program} were not confirmed on {place}.")
        }
        AgentTermsAnswer::Withdraw => {
            format!("The confirmation of the terms of {program} on {place} was withdrawn.")
        }
    };
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        message,
        action: if answer == AgentTermsAnswer::Confirm {
            AuditAction::Accept
        } else {
            AuditAction::Update
        },
        target: device
            .as_ref()
            .map_or(AuditTarget::Setting("agents.terms"), |(id, _)| {
                AuditTarget::Device(*id)
            }),
        change: json!({ "agentTerms": {
            "program": program, "checkedOn": row.checked, "verdict": row.verdict.word(),
            "answer": answer.word(),
        }}),
        device,
    }
}

async fn known(conn: &mut sqlx::PgConnection, device: DeviceId) -> Result<String> {
    store::device_name(conn, device)
        .await
        .map_err(internal)?
        .ok_or_else(|| coded("The hub has no such device.", ErrorCode::NotFound))
}

fn device_id(id: Option<&ID>) -> Result<Option<DeviceId>> {
    id.map(|id| id.parse())
        .transpose()
        .map_err(|_| invalid(&[FieldError::new("device", "Give the ID of a device.")]))
}
