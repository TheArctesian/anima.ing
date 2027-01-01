//! The K1 roots for a thread on the hub (TH210, OD-THR151 A, R-780): a start of a
//! session on the runner of the hub, and the commands and the live offer of its thread. The
//! runner is reached through [`HubPlace`]; before the runs serve it, a start on the hub is
//! `UNAVAILABLE`.

use std::sync::Arc;

use async_graphql::{Context, Result};
use uuid::Uuid;

use super::{refusal, remote};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    config::Config,
    fleet::agent_threads::{
        HubPlace,
        remote::{
            Actor, Caller, LaunchReceipt, Payload,
            hub::{
                self, CommandReceipt, HubCommand, HubRefusal, HubRequest, HubServed, HubStart,
                NO_NODE, Offer, OnHub,
            },
        },
    },
};

/// The node that serves a start on the hub of a one-click hub (R-782, TH220), or `None` when the
/// runner of the hub serves it.
///
/// # Errors
/// `UNAVAILABLE` with "`NOT_INSTALLED`: This hub has no runner on this computer." on a one-click hub
/// whose computer has no enrolled daemon; `INTERNAL` when the store fails.
pub(super) async fn node_of_hub(ctx: &Context<'_>) -> Result<Option<Uuid>> {
    let daemon = schema_dependency::<Arc<Config>>(ctx)?
        .this_computer_daemon
        .clone();
    match hub::hub_served(pool(ctx)?, daemon.as_deref())
        .await
        .map_err(internal)?
    {
        HubServed::Runner => Ok(None),
        HubServed::Node(device) => Ok(Some(device.into())),
        HubServed::NoNode => Err(coded(
            format!("NOT_INSTALLED: {NO_NODE}"),
            ErrorCode::Unavailable,
        )),
    }
}

/// The runner of the hub, or `UNAVAILABLE` while the runs do not serve it (or a hub with no
/// runner wired at all).
fn runner(ctx: &Context<'_>) -> Result<Arc<dyn OnHub>> {
    ctx.data_opt::<HubPlace>().and_then(HubPlace::get).ok_or_else(|| {
        coded(
            "The runner of the hub does not take sessions now. Choose a node, or try again later.",
            ErrorCode::Unavailable,
        )
    })
}

/// Starts `start` on the runner of the hub; `repository` is the project as the caller named it.
pub(super) async fn start(
    ctx: &Context<'_>,
    (account, actor): (Uuid, Actor),
    (start, repository): (HubStart, String),
    hub_load: bool,
) -> Result<LaunchReceipt> {
    let pace = schema_dependency::<remote::MutationPace>(ctx)?;
    let request = HubRequest {
        account,
        actor,
        start,
        repository,
        hub_load,
    };
    runner(ctx)?
        .start(request, pace)
        .await
        .map_err(|refused| answer(&refused))
}

/// The K1 error of a start on the hub that did not happen (Section 6.16.1).
fn answer(refused: &HubRefusal) -> async_graphql::Error {
    match refused {
        HubRefusal::Launch(error) => refusal(error),
        HubRefusal::HubLoad => invalid(&[FieldError::new(
            "hubLoad",
            "The hub is small for a run: confirm the warning about its load (hubLoad).",
        )]),
        HubRefusal::Repository => invalid(&[FieldError::new(
            "project",
            "The hub cannot clone the repository of this project: it needs its default branch.",
        )]),
        HubRefusal::Account => invalid(&[FieldError::new(
            "account",
            "The hub has no such account of this program.",
        )]),
        HubRefusal::SignInMissing => coded(
            "HUB_SIGN_IN_MISSING: sign the hub in to the program, or copy a sign-in to it, first.",
            ErrorCode::Unavailable,
        ),
        HubRefusal::ProgramNotInstalled => coded(
            "The program is not installed on the hub yet; the hub asked the runner to install it. Try again in a few minutes.",
            ErrorCode::Unavailable,
        ),
        HubRefusal::RunnerNotReady => coded(
            "RUNNER_NOT_READY: the runner of the hub cannot take a session now.",
            ErrorCode::Unavailable,
        ),
        HubRefusal::Unreached => coded(
            "GitHub could not give the hub the repository or a token now. Try again later.",
            ErrorCode::Unavailable,
        ),
        HubRefusal::Failed => internal(std::io::Error::other("hub session start failed")),
    }
}

/// The runner of the hub when `thread` is an open thread on the hub of `account`; `None` for
/// each other thread, which goes the way of a node.
async fn hub_thread(
    ctx: &Context<'_>,
    account: Uuid,
    thread: Uuid,
) -> Result<Option<Arc<dyn OnHub>>> {
    let mut conn = pool(ctx)?.acquire().await.map_err(internal)?;
    if !hub::hub_thread_open(&mut conn, account, thread)
        .await
        .map_err(internal)?
    {
        return Ok(None);
    }
    runner(ctx).map(Some)
}

/// The receipt of a command of a thread on the hub; `Err(payload)` gives the payload back when
/// the thread is not on the hub.
pub(super) async fn command(
    ctx: &Context<'_>,
    (actor, account, caller): (Actor, Uuid, Caller),
    (command, thread): (String, Uuid),
    payload: Payload,
) -> Result<Result<CommandReceipt, Payload>> {
    let Some(runner) = hub_thread(ctx, account, thread).await? else {
        return Ok(Err(payload));
    };
    let pace = schema_dependency::<remote::MutationPace>(ctx)?;
    let request = HubCommand {
        account,
        actor,
        caller,
        command,
        thread,
        payload,
    };
    runner
        .command(request, pace)
        .await
        .map(Ok)
        .map_err(|error| refusal(&error))
}

/// The live offer of a thread: from the runner when the thread is on the hub, else the last offer
/// that its node reported.
pub(super) async fn offer(ctx: &Context<'_>, account: Uuid, thread: Uuid) -> Result<Option<Offer>> {
    if let Some(runner) = hub_thread(ctx, account, thread).await? {
        return Ok(runner.offer(thread));
    }
    remote::control(pool(ctx)?, account, thread)
        .await
        .map_err(|error| refusal(&error))
}
