//! The K1 roots of a sign-in that the hub makes itself (K12 Section 8.4, IT-3): the subscription
//! `hubAgentSignIn` shows its steps, and `replyHubAgentSignIn` gives the code of the person. Both
//! are for the person in the app or a browser only (R-771, MCP-004). The sign-in ends when the
//! client ends the subscription. The earlier sign-in of the account stays until the new one works:
//! the hub replaces it in the transaction that writes `agent.account.sign_in` or `agent.account.add`.
//!
//! The page and the codes are in no log, event or audit entry (LOG-007).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

mod replies;

use std::sync::Arc;

use anima_runner_channel::{
    message::login::{Challenge, LoginState},
    secret::{self, LoginCode},
};
use async_graphql::{
    Context, Enum, ID, Object, Result, SimpleObject, Subscription,
    futures_util::{Stream, stream},
};
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;
use tokio::time::{Instant, sleep_until};
use uuid::Uuid;
use zeroize::Zeroizing;

use self::replies::Lease;
pub use self::replies::Replies;
use super::{sign_in_copy::destination, sign_ins::person_asks, types::program as bot_program};
use crate::{
    api_errors::{ErrorCode, coded, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, Identity},
        agent_threads::graphql::LaunchProgram,
        bots::{
            Error,
            accounts::Destination,
            runner::{
                SignIn,
                channel::{
                    Link, RunnerState,
                    logins::{Closed, Feed, Report},
                },
                on_channel,
            },
            sign_ins,
        },
        credentials::Vault,
        events::{Bus, ClientAddr, Operator, Trail},
    },
    ids::TokenId,
};

/// The longest sign-in (K12 Section 8.4).
const LIFE: TimeDelta = TimeDelta::minutes(10);

/// K1 `HubAgentSignInState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "HubAgentSignInState", rename_items = "SCREAMING_SNAKE_CASE")]
enum HubAgentSignInState {
    Starting,
    Installing,
    Challenge,
    Checking,
    Succeeded,
    Failed,
    Expired,
    Cancelled,
}

impl From<LoginState> for HubAgentSignInState {
    fn from(state: LoginState) -> Self {
        match state {
            LoginState::Installing => Self::Installing,
            LoginState::Challenge => Self::Challenge,
            LoginState::Checking => Self::Checking,
            LoginState::Failed => Self::Failed,
            LoginState::Expired => Self::Expired,
            LoginState::Cancelled => Self::Cancelled,
        }
    }
}

/// One step of a sign-in of the hub (K1 `HubAgentSignInStep`).
#[derive(SimpleObject)]
#[graphql(name = "HubAgentSignInStep")]
struct HubAgentSignInStep {
    session: ID,
    state: HubAgentSignInState,
    /// With CHALLENGE only: the page of the vendor.
    url: Option<String>,
    /// With CHALLENGE only, for a program that shows a code to enter there.
    code: Option<String>,
    expires_at: DateTime<Utc>,
}

fn opener(ctx: &Context<'_>) -> Result<TokenId> {
    Ok(schema_dependency::<Identity>(ctx)?.hosting_requester())
}

/// Refuses while the hub has no runner that is ready, and says what to do.
fn runner_ready(link: &Link) -> Result<()> {
    let why = match link.view().state {
        RunnerState::Ready => return Ok(()),
        RunnerState::VersionMismatch => "Update the runner of this hub, then sign in again.",
        RunnerState::NotInstalled => {
            "This hub has no runner of its own. Sign in to the program on the computer itself."
        }
        RunnerState::Down | RunnerState::EgressOpen | RunnerState::TooSmall => {
            "The runner of this hub is not ready."
        }
    };
    Err(coded(why, ErrorCode::Unavailable))
}

/// What a sign-in that worked needs to be kept.
struct Keeping {
    db: PgPool,
    vault: Vault,
    bus: Bus,
    clock: Arc<dyn Clock>,
    who: (Operator, ClientAddr),
}

impl Keeping {
    fn from_context(ctx: &Context<'_>) -> Result<Self> {
        Ok(Self {
            db: pool(ctx)?.clone(),
            vault: schema_dependency::<Vault>(ctx)?.clone(),
            bus: schema_dependency::<Bus>(ctx)?.clone(),
            clock: Arc::clone(schema_dependency::<Arc<dyn Clock>>(ctx)?),
            who: (
                schema_dependency::<Operator>(ctx)?.clone(),
                *schema_dependency::<ClientAddr>(ctx)?,
            ),
        })
    }

    /// Seals the sign-in as one of the hub itself, for the account `to`.
    async fn keep(&self, to: &Destination, sign_in: &SignIn) -> Result<(), Error> {
        let now = self.clock.now();
        let mut tx = self.db.begin().await?;
        let (_, entry) = sign_ins::keep(&mut tx, (&self.vault, sign_in), (to, None), now).await?;
        Trail::new(&self.bus, self.who.clone(), now)
            .write(&mut tx, entry)
            .await
            .map_err(Error::Audit)?;
        tx.commit().await?;
        Ok(())
    }
}

/// One open sign-in: the subscription of the person holds it, and its end ends the sign-in.
struct Active {
    to: Destination,
    feed: Feed,
    keeping: Keeping,
    session: Uuid,
    expires_at: DateTime<Utc>,
    deadline: Instant,
    started: bool,
    _lease: Lease,
}

impl Active {
    fn step(&self, state: HubAgentSignInState, shown: Option<Challenge>) -> HubAgentSignInStep {
        let (url, code) = shown.map_or((None, None), |shown| {
            let code = shown.code.map(|code| code.0.expose().to_owned());
            (Some(shown.url), code)
        });
        HubAgentSignInStep {
            session: ID(self.session.to_string()),
            state,
            url,
            code,
            expires_at: self.expires_at,
        }
    }

    /// Keeps the login file when it is one JSON object of 1 byte to 64 KiB; the hub does not trust
    /// the check of the runner. A fault leaves the earlier sign-in as it was.
    async fn kept(&self, bytes: &secret::SignIn) -> HubAgentSignInState {
        let sign_in = Some(bytes.expose())
            .filter(|bytes| secret::one_object(bytes))
            .and_then(|bytes| SignIn::new(bytes.to_vec()).ok());
        let Some(sign_in) = sign_in else {
            return HubAgentSignInState::Failed;
        };
        match self.keeping.keep(&self.to, &sign_in).await {
            Ok(()) => HubAgentSignInState::Succeeded,
            Err(error) => {
                tracing::warn!(job = "runner", fault = %error, "a sign-in of the hub was not kept");
                HubAgentSignInState::Failed
            }
        }
    }

    async fn next(&mut self) -> HubAgentSignInStep {
        if !self.started {
            self.started = true;
            return self.step(HubAgentSignInState::Starting, None);
        }
        let report = tokio::select! {
            report = self.feed.next() => report,
            () = sleep_until(self.deadline) => Some(Report::Step(LoginState::Expired)),
        };
        match report {
            Some(Report::Challenge(shown)) => {
                self.step(HubAgentSignInState::Challenge, Some(shown))
            }
            Some(Report::Step(state)) => self.step(state.into(), None),
            Some(Report::Done(bytes)) => {
                let state = self.kept(&bytes).await;
                self.step(state, None)
            }
            None => self.step(HubAgentSignInState::Failed, None),
        }
    }
}

const fn last(state: HubAgentSignInState) -> bool {
    matches!(
        state,
        HubAgentSignInState::Succeeded
            | HubAgentSignInState::Failed
            | HubAgentSignInState::Expired
            | HubAgentSignInState::Cancelled
    )
}

#[derive(Default)]
pub struct Subscription;

#[Subscription(name = "HubSignInSubscription")]
impl Subscription {
    /// Sign the hub in to a program. Ends the sign-in when the client ends the subscription. Person
    /// only, in the app or a browser. With `account` it gives a new value to that account, with `label`
    /// it makes a new one, and with neither it is for the default account of the program, or makes
    /// the first one (THR-348). CONFLICT while a different sign-in of that program is open.
    /// UNAVAILABLE when the hub has no runner that is ready. No MCP tool (MCP-004).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn hub_agent_sign_in(
        &self,
        ctx: &Context<'_>,
        program: LaunchProgram,
        account: Option<ID>,
        label: Option<String>,
    ) -> Result<impl Stream<Item = HubAgentSignInStep>> {
        person_asks(ctx)?;
        let link = schema_dependency::<Link>(ctx)?;
        runner_ready(link)?;
        let keeping = Keeping::from_context(ctx)?;
        let (program, session) = (bot_program(program), Uuid::now_v7());
        let named = (account.as_ref(), label.as_deref());
        let to = destination(ctx, program, named).await?;
        let feed =
            link.login(session, (on_channel(program), to.id))
                .map_err(|closed| match closed {
                    Closed::Open => coded(
                        "A sign-in of this program is open. End it first.",
                        ErrorCode::Conflict,
                    ),
                    Closed::Unavailable(_) => coded(
                        "The runner of this hub is not ready.",
                        ErrorCode::Unavailable,
                    ),
                })?;
        let active = Active {
            to,
            feed,
            session,
            expires_at: keeping.clock.now() + LIFE,
            deadline: Instant::now() + LIFE.to_std().unwrap_or_default(),
            keeping,
            started: false,
            _lease: schema_dependency::<Replies>(ctx)?.open(session, opener(ctx)?),
        };
        Ok(stream::unfold(Some(active), async |active| {
            let mut active = active?;
            let step = active.next().await;
            let open = !last(step.state);
            Some((step, open.then_some(active)))
        }))
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "HubSignInReplyMutation")]
impl Mutation {
    /// Give the code that the page of the vendor showed. Only the session that opened the sign-in.
    /// False when the sign-in ended. Person only, in the app or a browser.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::unused_async,
        reason = "async-graphql accepts only an async function here"
    )]
    async fn reply_hub_agent_sign_in(
        &self,
        ctx: &Context<'_>,
        session: ID,
        code: String,
    ) -> Result<bool> {
        let code = Zeroizing::new(code);
        person_asks(ctx)?;
        let opener = opener(ctx)?;
        let Some(session) = session.parse::<Uuid>().ok() else {
            return Err(super::error::bad_id("session"));
        };
        let code = LoginCode::new(code)
            .ok_or_else(|| coded("This is not a code of the vendor.", ErrorCode::Validation))?;
        match schema_dependency::<Replies>(ctx)?.opened_by(session) {
            None => Ok(false),
            Some(by) if by == opener => {
                let link = schema_dependency::<Link>(ctx)?;
                Ok(link.login_reply(session, code).is_ok())
            }
            Some(_) => Err(coded(
                "Only the session that opened the sign-in can give its code.",
                ErrorCode::Forbidden,
            )),
        }
    }
}
