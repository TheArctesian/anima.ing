//! The K1 roots of the copies of sign-ins that the hub keeps (THR-264; Section 6.15.1 of
//! agent-threads.md, R-768): `hubAgentSignIns` and `removeHubAgentSignIn`. Both are for a
//! person only, in the app or a browser: a login or browser token, never an API key, a token of
//! the command line (R-771) or a request that declares an AI agent, so no MCP tool reaches
//! them (MCP-004). `HubAgentSignIn` holds the
//! program, the node and the time: no value, no path, no account. `copyAgentSignInToHub` is in
//! [`super::sign_in_copy`] (TH205): R-771 keeps the token of the command line for it.

use async_graphql::{Context, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::{
    error::to_graphql,
    types::{launch_program, program as bot_program},
};
use crate::{
    api_errors::{begin, commit, internal, pool},
    fleet::{
        access::Authenticated,
        agent_threads::graphql::LaunchProgram,
        bots::{
            runner::{channel::Link, on_channel},
            sign_ins::{self, CopiedSignIn, Removal},
        },
        events::Trail,
    },
};

/// The copy of the sign-in of one program on the hub (K1 `HubAgentSignIn`).
#[derive(SimpleObject)]
#[graphql(name = "HubAgentSignIn")]
pub(super) struct HubAgentSignIn {
    program: LaunchProgram,
    /// The node from which the hub copied it; null when the hub signed in itself (`hubAgentSignIn`).
    device_id: Option<ID>,
    copied_at: DateTime<Utc>,
}

impl From<CopiedSignIn> for HubAgentSignIn {
    fn from(copy: CopiedSignIn) -> Self {
        Self {
            program: launch_program(copy.program),
            device_id: copy.device.map(|device| ID(device.to_string())),
            copied_at: copy.copied_at,
        }
    }
}

/// Refuses each caller but the person in the app or a browser (Section 6.15.1, "Person only";
/// R-771).
pub(super) fn person_asks(ctx: &Context<'_>) -> Result<()> {
    super::person::in_app(
        ctx,
        &super::person::Refusal {
            command_line: "Only the person in the Anima app or a browser can read or change the \
                           sign-ins of the hub.",
            agent: "An AI agent cannot read or change the sign-ins of the hub. Ask the person.",
        },
    )
}

#[derive(Default)]
pub struct Query;

#[Object(name = "HubSignInQuery")]
impl Query {
    /// The sign-ins of which the hub holds a copy, one for each program, with no value (THR-264).
    /// Person only.
    #[graphql(guard = "Authenticated")]
    async fn hub_agent_sign_ins(&self, ctx: &Context<'_>) -> Result<Vec<HubAgentSignIn>> {
        person_asks(ctx)?;
        let copies = sign_ins::list(pool(ctx)?).await.map_err(to_graphql)?;
        Ok(copies.into_iter().map(Into::into).collect())
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "HubSignInMutation")]
impl Mutation {
    /// Deletes the copy of the sign-in of a program on the hub. Each bot on the hub with that
    /// program becomes Broken with `HUB_SIGN_IN_MISSING`, and each of its runs stops at once
    /// (`forgetSignIn`, OD-THR157 A). False when the hub held no copy. Person only.
    #[graphql(guard = "Authenticated")]
    async fn remove_hub_agent_sign_in(
        &self,
        ctx: &Context<'_>,
        program: LaunchProgram,
    ) -> Result<bool> {
        person_asks(ctx)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let removed = sign_ins::remove(&mut tx, bot_program(program), (Removal::Person, None))
            .await
            .map_err(to_graphql)?;
        let Some(copy) = removed else {
            return Ok(false);
        };
        let entry = sign_ins::removed_entry(&copy, Removal::Person);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        if let Some(runner) = ctx.data_opt::<Link>() {
            runner.forget_sign_in(on_channel(copy.program), copy.copy);
        }
        Ok(true)
    }
}
