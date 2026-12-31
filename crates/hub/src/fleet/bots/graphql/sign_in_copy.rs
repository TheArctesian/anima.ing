//! The K1 roots of the copy of a sign-in from a node (THR-264; K8 Section 14 and the K1 text of
//! R-770, task TH205): `copyAgentSignInToHub` and `agentSignInSources`. Both are for a person: a
//! login, browser or command-line token. R-771 keeps the token of the command line for the copy,
//! as its approved contract says, so `anima code bot copy-sign-in` works; an API key and a request
//! that declares an AI agent are refused, and no MCP tool reaches them (MCP-004, THR-281). Each
//! error is a fixed sentence that names the node and the program, never a byte, a path or an
//! account of the sign-in (LOG-007).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Context, Enum, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire::{SignInCopyState, SignInCopySwitch, SignInState};
use tokio::time::{Instant, timeout_at};
use uuid::Uuid;

use super::{
    error::{bad_id, to_graphql},
    sign_ins::HubAgentSignIn,
    types::{launch_program, program as bot_program},
};
use crate::{
    api_errors::{
        ErrorCode, FieldError, begin, coded, commit, internal, invalid, pool, schema_dependency,
    },
    fleet::{
        access::Authenticated,
        agent_threads::graphql::LaunchProgram,
        bots::{
            accounts::{self, Target},
            model::Program,
            runner::SignIn,
            sign_ins::{
                self,
                requests::{Answer, CopyRequests, LIFE},
                sources::SignInSource,
            },
        },
        credentials::Vault,
        devices::{self, Device, OperatingSystem},
        events::Trail,
    },
    ids::DeviceId,
};

/// From the status command of the program (BOT-022).
#[derive(Enum, Clone, Copy, PartialEq, Eq)]
#[graphql(name = "AgentSignInState")]
enum AgentSignInState {
    SignedIn,
    SignedOut,
    Unknown,
}

/// Whether the switch at the machine permits a copy (OD-THR145).
#[derive(Enum, Clone, Copy, PartialEq, Eq)]
#[graphql(name = "AgentSignInCopy")]
enum AgentSignInCopy {
    Permitted,
    Off,
    Unsupported,
}

/// What one node reports about one program. No account, address, path or token.
#[derive(SimpleObject)]
#[graphql(name = "AgentSignInSource")]
struct AgentSignInSource {
    device_id: ID,
    program: LaunchProgram,
    state: AgentSignInState,
    copy: AgentSignInCopy,
    reported_at: DateTime<Utc>,
}

impl From<SignInSource> for AgentSignInSource {
    fn from(source: SignInSource) -> Self {
        Self {
            device_id: ID(source.device.to_string()),
            program: launch_program(source.program),
            state: match source.state {
                SignInState::SignedIn => AgentSignInState::SignedIn,
                SignInState::SignedOut => AgentSignInState::SignedOut,
                SignInState::Unknown => AgentSignInState::Unknown,
            },
            copy: match source.copy {
                SignInCopySwitch::Permitted => AgentSignInCopy::Permitted,
                SignInCopySwitch::Off => AgentSignInCopy::Off,
                SignInCopySwitch::Unsupported => AgentSignInCopy::Unsupported,
            },
            reported_at: source.reported_at,
        }
    }
}

/// Refuses an API key, a builder token and a request that declares an AI agent; keeps a login,
/// browser or command-line token (R-771, decision 3).
fn person_asks(ctx: &Context<'_>) -> Result<()> {
    super::person::asks(
        ctx,
        "An AI agent cannot copy or read the sign-ins of nodes. Ask the person.",
    )
}

/// The name of a program in a sentence.
const fn shown(program: Program) -> &'static str {
    match program {
        Program::ClaudeCode => "Claude Code",
        Program::Codex => "Codex",
    }
}

fn unavailable(node: &Device, program: Program) -> async_graphql::Error {
    coded(
        format!(
            "{} is down, or it does not permit a copy. At that computer, run \
             `anima-daemon sign-ins allow {}`.",
            node.name,
            program.as_str()
        ),
        ErrorCode::Unavailable,
    )
}

/// The fixed sentence of a state that is not `sent` (K1 table of R-770), on the field `device`.
fn declined(node: &Device, program: Program, state: SignInCopyState) -> async_graphql::Error {
    let (name, word, word_shown) = (&node.name, program.as_str(), shown(program));
    let message = match state {
        SignInCopyState::Off => format!(
            "{name} does not permit a copy of {word_shown}. At that computer, run \
             `anima-daemon sign-ins allow {word}`."
        ),
        SignInCopyState::Unsupported
            if program == Program::ClaudeCode && node.os == OperatingSystem::Macos =>
        {
            "Claude Code on macOS keeps its sign-in in the Keychain. Anima cannot copy it. Name a \
             Linux node."
                .to_owned()
        }
        SignInCopyState::Unsupported => format!(
            "The daemon of {name} runs as a system service and cannot read the sign-in of a \
             person."
        ),
        SignInCopyState::Missing => format!(
            "{word_shown} is not signed in on {name}, or it keeps its sign-in in a place that \
             Anima does not read."
        ),
        SignInCopyState::Refused => format!(
            "The sign-in file of {word_shown} on {name} has an owner, a mode or a link that Anima \
             does not accept. It must be a plain file with mode 0600."
        ),
        SignInCopyState::TooLarge | SignInCopyState::Unreadable | SignInCopyState::Sent => {
            format!(
                "The sign-in file of {word_shown} on {name} is not a sign-in that Anima can copy."
            )
        }
    };
    invalid(&[FieldError::new("device", message)])
}

/// The node of the copy; `NOT_FOUND` for a device that the hub does not have.
async fn node(ctx: &Context<'_>, device: &ID) -> Result<Device> {
    let id: DeviceId = device.parse().map_err(|_| bad_id("device"))?;
    match devices::get(pool(ctx)?, id).await {
        Ok(node) => Ok(node),
        Err(devices::Error::NotFound(_)) => {
            Err(coded("No device has this ID.", ErrorCode::NotFound))
        }
        Err(error) => Err(internal(error)),
    }
}

/// Asks `node` for the sign-in of `program` and waits for it at most [`LIFE`]; the request leaves
/// the book when this returns, also when the person stops waiting.
async fn ask(ctx: &Context<'_>, node: &Device, program: Program) -> Result<SignIn> {
    let book = schema_dependency::<CopyRequests>(ctx)?;
    let made = Instant::now();
    let mut waiting = book
        .ask((node.id, program), Uuid::new_v4(), made)
        .map_err(|_| unavailable(node, program))?;
    match timeout_at(made + LIFE, &mut waiting.answer).await {
        Ok(Ok(Answer::Sent(bytes))) => {
            SignIn::new(bytes.into_bytes()).map_err(|_| unavailable(node, program))
        }
        Ok(Ok(Answer::Declined(state))) => Err(declined(node, program, state)),
        Ok(Ok(Answer::Unavailable) | Err(_)) | Err(_) => Err(unavailable(node, program)),
    }
}

/// The account that a new sign-in of `program` goes to, by the arguments `account` and `label`.
pub(super) async fn destination(
    ctx: &Context<'_>,
    program: Program,
    (account, label): (Option<&ID>, Option<&str>),
) -> Result<accounts::Destination> {
    let account = account
        .map(|id| super::accounts::account_id(id, "account"))
        .transpose()?;
    let target = Target::from_input(account, label).map_err(to_graphql)?;
    let mut conn = pool(ctx)?.acquire().await.map_err(internal)?;
    accounts::destination(&mut conn, program, target)
        .await
        .map_err(to_graphql)
}

#[derive(Default)]
pub struct Query;

#[Object(name = "AgentSignInSourceQuery")]
impl Query {
    /// For each node, and each program that it reports: its sign-in state and whether the hub can
    /// copy its sign-in (K8 Section 14.2). Person only; no MCP tool (THR-281).
    #[graphql(guard = "Authenticated")]
    async fn agent_sign_in_sources(
        &self,
        ctx: &Context<'_>,
        program: Option<LaunchProgram>,
    ) -> Result<Vec<AgentSignInSource>> {
        person_asks(ctx)?;
        let sources = sign_ins::sources::sources(pool(ctx)?, program.map(bot_program))
            .await
            .map_err(to_graphql)?;
        Ok(sources.into_iter().map(Into::into).collect())
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "AgentSignInCopyMutation")]
impl Mutation {
    /// Copies the sign-in of `program` from the node `device` to the hub (THR-264, K8 Section 14):
    /// the node must be up and its switch must permit the program. It waits at most 20 seconds.
    /// It gives a new value to `account`, or makes an account with `label`; with neither it is for
    /// the default account of the program, or makes the first one (THR-348). Person only, also from the
    /// command line (R-771); no MCP tool.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn copy_agent_sign_in_to_hub(
        &self,
        ctx: &Context<'_>,
        program: LaunchProgram,
        device: ID,
        account: Option<ID>,
        label: Option<String>,
    ) -> Result<HubAgentSignIn> {
        person_asks(ctx)?;
        let program = bot_program(program);
        let node = node(ctx, &device).await?;
        let to = destination(ctx, program, (account.as_ref(), label.as_deref())).await?;
        let sign_in = ask(ctx, &node, program).await?;
        let trail = Trail::from_context(ctx)?;
        let vault = schema_dependency::<Vault>(ctx)?;
        let mut tx = begin(ctx).await?;
        let (copy, entry) =
            sign_ins::keep(&mut tx, (vault, &sign_in), (&to, Some(node.id)), trail.now)
                .await
                .map_err(to_graphql)?;
        drop(sign_in);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(copy.into())
    }
}
