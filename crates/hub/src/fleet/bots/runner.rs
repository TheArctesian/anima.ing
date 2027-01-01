//! The hub's side of its runner (K12, contracts/hub-runner.md; THR-264, THR-290): the channel to
//! the runner ([`channel`]), the warning of a small hub ([`load`]), the copied sign-ins in their
//! sealed form ([`sign_in`]) and the task that writes a refreshed sign-in and the audit entry of an
//! install to the store ([`refreshes`]). The run
//! itself, its worktree and its workers are TH193.
//!
//! The install of an agent program and the home of a run are in the runner container
//! (`crates/anima-runner`, TH217): the hub starts no vendor program and writes no login file. It
//! opens the copy of a sign-in only to send it in the frame `start` of one run ([`start_sign_in`],
//! OD-THR153, TH218), and no other module can see the plain bytes.

pub mod channel;
mod installs;
pub mod load;
pub mod refreshes;
mod sign_in;
#[cfg(test)]
mod tests;

use anima_runner_channel::{
    message::{
        Program as ChannelProgram,
        from_hub::{SignInCopy, SignInForm},
    },
    secret,
};
use async_graphql::SchemaBuilder;
use sqlx::PgExecutor;
use zeroize::Zeroizing;

use super::{
    Error,
    accounts::{Held, Kind},
    model::Program,
    store::sign_ins as store,
};
use crate::{fleet::credentials::Vault, ids::AgentAccountId};

pub use sign_in::{LARGEST, Refused, SignIn};

/// The schema with the channel to the runner, and with the place where `startAgentSession` and
/// the commands of a session on the hub find that runner (TH210).
#[must_use]
pub fn with_link<Q, M, S>(
    builder: SchemaBuilder<Q, M, S>,
    link: channel::Link,
) -> SchemaBuilder<Q, M, S> {
    builder.data(link.hub_place()).data(link)
}

/// The program of a bot as the channel names it.
#[must_use]
pub const fn on_channel(program: Program) -> ChannelProgram {
    match program {
        Program::ClaudeCode => ChannelProgram::ClaudeCode,
        Program::Codex => ChannelProgram::Codex,
    }
}

/// The program of the channel as a bot names it.
#[must_use]
pub const fn from_channel(program: ChannelProgram) -> Program {
    match program {
        ChannelProgram::ClaudeCode => Program::ClaudeCode,
        ChannelProgram::Codex => Program::Codex,
    }
}

/// The sign-in of `account`, or of the default account of `program`, opened for the frame `start` of
/// one run, with the revision that the run starts with (K12 Sections 5.4 and 8, TH218). The hub opens it again for
/// each run; the plain bytes leave its memory when the frame is written. TH193 is the one caller.
///
/// # Errors
/// `NoHubSignIn` when the hub holds no sign-in of that account, or it needs a new one; `Sealing` when the copy does not open; `Database` or
/// `Unreadable`.
pub async fn start_sign_in(
    conn: impl PgExecutor<'_>,
    vault: &Vault,
    named: (Program, Option<AgentAccountId>),
) -> Result<SignInCopy, Error> {
    let (copy, _) = held_sign_in(conn, vault, named, store::Purpose::Run).await?;
    Ok(copy)
}

/// As [`start_sign_in`], with what the end of the run needs to say how the account did (THR-345).
///
/// # Errors
/// As [`start_sign_in`].
pub(super) async fn held_sign_in(
    conn: impl PgExecutor<'_>,
    vault: &Vault,
    (program, account): (Program, Option<AgentAccountId>),
    purpose: store::Purpose,
) -> Result<(SignInCopy, Held), Error> {
    let stored = store::sealed(conn, (program, account), purpose)
        .await?
        .ok_or(Error::NoHubSignIn)?;
    let id = stored.held.account;
    let opened =
        sign_in::open(vault, &stored.sealed, (id, program, stored.kind)).map_err(Error::Sealing)?;
    let bytes =
        secret::SignIn::new(Zeroizing::new(opened.expose().to_vec())).ok_or(Error::Unreadable)?;
    let copy = SignInCopy {
        account: id.into(),
        copy: stored.copy,
        form: match stored.kind {
            Kind::ApiKey => SignInForm::ApiKey,
            Kind::HubSignIn | Kind::ComputerCopy => SignInForm::LoginFile,
        },
        bytes,
    };
    Ok((copy, stored.held))
}
