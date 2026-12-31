//! The start of a session on the runner of the hub (TH210, R-780).
//!
//! An earlier start with the same launch ID gives its receipt, with no other check. A new one
//! spends its token (K10 Section 6.5 D), then checks the gates of a run of a bot on the hub, then
//! asks GitHub for the repository and a token that can push to it. In one transaction, with the
//! launch ID locked, it checks the retry again, writes the launch and its first command, opens the
//! copy of the sign-in and queues the frame `start`; a frame that the runner cannot take rolls it
//! all back. The prompt, the sign-in and the token live in the frame only.

use std::sync::Arc;

use anima_runner_channel::{
    message::{
        Code, RunKind, StopReason,
        from_hub::{Git, RunLimits, SavedWorkspace, SignInCopy, Start, Workspace},
    },
    secret::{GitToken, Prompt},
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::super::super::{Error, accounts, model::Program, runner, store};
use super::super::{
    choice::{self, Lack},
    compose,
    forge::PushToken,
    hub::{RUN_SECONDS, ask_install},
};
use super::{HubSessions, follow};
use crate::{
    fleet::agent_threads::{
        MutationPace,
        remote::{
            self, LaunchReceipt,
            hub::{self, HubRefusal, HubRequest},
        },
    },
    ids::{AgentAccountId, RepositoryId},
    work::projects,
};

/// What a new start holds before its transaction.
struct Ready {
    run: Uuid,
    repository: RepositoryId,
    workspace: Workspace,
    token: PushToken,
}

/// Starts the session of `request` on the runner of the hub (see the module).
pub(super) async fn start(
    sessions: &HubSessions,
    request: HubRequest,
    pace: &MutationPace,
) -> Result<LaunchReceipt, HubRefusal> {
    let running = &sessions.running;
    {
        let mut tx = running.pool.begin().await.map_err(remote::Error::from)?;
        if let Some(prior) = hub::prior_start(&mut tx, request.account, &request.start).await? {
            return Ok(prior);
        }
    }
    if request.start.saved_repository.is_some() && !running.link.view().persistent_workspaces {
        return Err(HubRefusal::RunnerNotReady);
    }
    hub::spend(pace, request.account, &request.start)?;
    let program = program_of(request.start.program);
    let account = (program, request.start.agent_account.map(Into::into));
    gates(sessions, account, request.hub_load).await?;
    let ready = prepare(sessions, &request).await?;
    match commit(sessions, &request, program, &ready).await {
        Ok(Committed::Started(receipt, reports, held)) => {
            let shared = Arc::clone(running);
            let live = Arc::clone(&sessions.live);
            let session = follow::Session {
                run: ready.run,
                held,
                repository: ready.repository,
                token: ready.token,
            };
            tokio::spawn(follow::follow(shared, live, session, reports));
            Ok(receipt)
        }
        Ok(Committed::Prior(receipt)) => {
            running.forge.revoke(ready.token).await;
            Ok(receipt)
        }
        Err(refusal) => {
            running.forge.revoke(ready.token).await;
            Err(refusal)
        }
    }
}

const fn program_of(program: remote::Program) -> Program {
    match program {
        remote::Program::ClaudeCode => Program::ClaudeCode,
        remote::Program::Codex => Program::Codex,
    }
}

/// The active runs of the runner when it passes the gates of a session of `program` but the warning
/// of THR-290, which the start checks: the load of the hub in the pick of "any device" (THR-291).
pub(super) async fn load(
    sessions: &HubSessions,
    (program, account): (remote::Program, Option<Uuid>),
) -> Option<u32> {
    let running = &sessions.running;
    let program = program_of(program);
    let view = running.link.view();
    if choice::runner_lacks(program, &view).is_some() {
        return None;
    }
    let account = account.map(Into::into);
    match store::sign_ins::usable(&running.pool, (program, account)).await {
        Ok(copy) => copy.map(|_| view.active_runs),
        Err(error) => {
            tracing::warn!(job = "bot_runs", %error, "the copy of a sign-in on the hub was not read");
            None
        }
    }
}

/// The gates of a run of a bot on the hub (R-780 item 2), in the order of K12: the
/// runner, the program, the account and its sign-in, the warning of THR-290.
async fn gates(
    sessions: &HubSessions,
    (program, account): (Program, Option<AgentAccountId>),
    hub_load: bool,
) -> Result<(), HubRefusal> {
    let running = &sessions.running;
    match choice::runner_lacks(program, &running.link.view()) {
        Some(Lack::Runner) => return Err(HubRefusal::RunnerNotReady),
        Some(Lack::Program) => {
            ask_install(
                &running.link,
                &sessions.installs,
                program,
                running.clock.now(),
            );
            return Err(HubRefusal::ProgramNotInstalled);
        }
        None => {}
    }
    if let Some(id) = account {
        match accounts::of_program(&running.pool, (program, id)).await {
            Ok(_) => {}
            Err(Error::Invalid(_)) => return Err(HubRefusal::Account),
            Err(error) => return Err(failed(&error)),
        }
    }
    let usable = store::sign_ins::usable(&running.pool, (program, account))
        .await
        .map_err(|error| failed(&error))?;
    if usable.is_none() {
        return Err(HubRefusal::SignInMissing);
    }
    if running.link.load_warning() && !hub_load {
        return Err(HubRefusal::HubLoad);
    }
    Ok(())
}

/// The repository of the project, its worktree and a token that can push to it.
async fn prepare(sessions: &HubSessions, request: &HubRequest) -> Result<Ready, HubRefusal> {
    let running = &sessions.running;
    let found = projects::repository_of_name(&running.pool, &request.repository)
        .await
        .map_err(remote::Error::from)?;
    let repository = match found {
        Some((project, repository)) if Uuid::from(project) == request.start.project => repository,
        _ => return Err(HubRefusal::Repository),
    };
    let read = running
        .forge
        .repository(repository)
        .await
        .map_err(|_| HubRefusal::Unreached)?;
    let address = compose::clone_address(&read.name);
    let base = read
        .default_branch
        .filter(|base| compose::plain_branch(base));
    let (Some(address), Some(base)) = (address, base) else {
        return Err(HubRefusal::Repository);
    };
    let token = running
        .forge
        .push_token(repository)
        .await
        .map_err(|_| HubRefusal::Unreached)?;
    let run = Uuid::now_v7();
    Ok(Ready {
        run,
        repository,
        workspace: Workspace {
            repository: address,
            base,
            branch: format!("session/{run}"),
            saved: request
                .start
                .saved_repository
                .as_ref()
                .map(|_| SavedWorkspace {
                    account: request.account,
                    repository: repository.into(),
                }),
        },
        token,
    })
}

enum Committed {
    Started(
        LaunchReceipt,
        tokio::sync::mpsc::Receiver<runner::channel::RunReport>,
        accounts::Held,
    ),
    /// A start with the same launch ID came first, while this one read GitHub.
    Prior(LaunchReceipt),
}

/// Writes the launch and queues the frame `start` in one transaction (see the module).
async fn commit(
    sessions: &HubSessions,
    request: &HubRequest,
    program: Program,
    ready: &Ready,
) -> Result<Committed, HubRefusal> {
    let running = &sessions.running;
    let mut tx = running.pool.begin().await.map_err(remote::Error::from)?;
    if let Some(prior) = hub::prior_start(&mut tx, request.account, &request.start).await? {
        return Ok(Committed::Prior(prior));
    }
    let launch = (request.account, &request.start, ready.run);
    let receipt = hub::admit_start(&mut tx, launch, request.actor.clone()).await?;
    let account = (program, request.start.agent_account.map(Into::into));
    let purpose = store::sign_ins::Purpose::Run;
    let (sign_in, held) = runner::held_sign_in(&mut *tx, &running.vault, account, purpose)
        .await
        .map_err(|error| match error {
            Error::NoHubSignIn => HubRefusal::SignInMissing,
            other => failed(&other),
        })?;
    let frame = frame(request, program, ready, sign_in).ok_or(HubRefusal::Failed)?;
    let Ok(reports) = running.link.start(frame) else {
        return Err(HubRefusal::RunnerNotReady);
    };
    if let Err(error) = tx.commit().await {
        let _ = running.link.stop(ready.run, StopReason::Expired);
        return Err(remote::Error::from(error).into());
    }
    Ok(Committed::Started(receipt, reports, held))
}

/// The frame `start` of a session (K12 Section 5.4): the kind `session`, the mode of THR-033, the
/// first prompt, the worktree of the project and its token.
fn frame(
    request: &HubRequest,
    program: Program,
    ready: &Ready,
    sign_in: SignInCopy,
) -> Option<Start> {
    let token = std::str::from_utf8(ready.token.value.expose()).ok()?;
    let access = match request.start.access.as_str() {
        "full_access" => "full",
        other => other,
    };
    Some(Start {
        run: ready.run,
        program: runner::on_channel(program),
        kind: RunKind::Session,
        parent: None,
        access: Code::new(access)?,
        prompt: Prompt::new(Zeroizing::new(request.start.prompt.clone()))?,
        workspace: Some(Workspace {
            repository: ready.workspace.repository.clone(),
            base: ready.workspace.base.clone(),
            branch: ready.workspace.branch.clone(),
            saved: ready.workspace.saved,
        }),
        git: Some(Git {
            token: GitToken::new(Zeroizing::new(token.to_owned()))?,
            expires_at: ready.token.expires_at,
        }),
        sign_in,
        limits: RunLimits {
            seconds: RUN_SECONDS,
        },
    })
}

/// A fault of the hub, logged by the fixed words of its source; never a value of the sign-in.
fn failed(error: &Error) -> HubRefusal {
    tracing::warn!(job = "hub_sessions", %error, "a session on the hub did not start");
    HubRefusal::Failed
}
