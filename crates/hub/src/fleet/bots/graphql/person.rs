//! Who may use a root that is "Person only" in bots of Code: setBotAskers and the sign-ins of the
//! hub (THR-262, THR-264, THR-268). The person in the Anima app or a browser only: a login or a
//! browser token. Never an API key, never the token of the command line, and never a request that
//! declares an AI agent (R-771, TH198 finding 4). An agent at the machine of the person can
//! run `anima`, and the declaration of an agent is voluntary, so the kind of the token decides.
//! `copyAgentSignInToHub` (TH205) must not use [`in_app`]: R-771 keeps the token of the
//! command line for it, as its approved contract says.

use async_graphql::{Context, Result};

use crate::{
    api_errors::{ErrorCode, coded, schema_dependency},
    fleet::{
        access::{TokenKind, person_only},
        events::{ActorKind, Operator},
    },
};

/// What a refusal says: the action that only the person in the app may do.
pub(super) struct Refusal {
    /// To the command line: "Only the person in the Anima app or a browser can ...".
    pub command_line: &'static str,
    /// To a request that declares an AI agent.
    pub agent: &'static str,
}

/// Refuses an API key, a builder token and a request that declares an AI agent, with FORBIDDEN; keeps
/// a login, browser or command-line token. `agent` is what an agent reads.
pub(super) fn asks(ctx: &Context<'_>, agent: &'static str) -> Result<()> {
    person_only(ctx)?;
    if schema_dependency::<Operator>(ctx)?.actor.kind() == ActorKind::Agent {
        return Err(coded(agent, ErrorCode::Forbidden));
    }
    Ok(())
}

/// Refuses each caller that is not the person in the app or a browser, with FORBIDDEN.
pub(super) fn in_app(ctx: &Context<'_>, refusal: &Refusal) -> Result<()> {
    let identity = person_only(ctx)?;
    if identity.kind() == TokenKind::CommandLine {
        return Err(coded(refusal.command_line, ErrorCode::Forbidden));
    }
    if schema_dependency::<Operator>(ctx)?.actor.kind() == ActorKind::Agent {
        return Err(coded(refusal.agent, ErrorCode::Forbidden));
    }
    Ok(())
}
