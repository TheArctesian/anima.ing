//! The K1 roots of the accounts of agent programs on the hub (THR-341 to THR-349, task TH255). Any
//! token reads them, and only a person sees the computer of a copy (THR-281). A person renames one or
//! sets the default, also from the command line; the removal is for the app and a browser (R-771). No
//! field holds a value, a path or the name of an account at the vendor (MCP-004, LOG-007).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

mod key;

use std::{collections::HashSet, sync::Arc};

use async_graphql::{Context, Enum, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use zeroize::Zeroizing;

use super::{
    error::{bad_id, refused, to_graphql},
    person,
};
use crate::{
    api_errors::{begin, commit, internal, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, person_only},
        bots::{
            accounts::{self, Account, Change, Failure, Kind, State, Used},
            definition::Refusal,
            model::Program,
            runner::channel::Link,
            runs::check::{self, Check},
        },
        credentials::Vault,
        events::{ActorKind, Bus, Operator, Trail},
    },
    ids::AgentAccountId,
};

const AGENT: &str = "An AI agent cannot change the accounts of the hub. Ask the person.";

/// How the hub holds an account.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
enum HubAgentAccountKind {
    HubSignIn,
    ComputerCopy,
    ApiKey,
}

/// What the last use of an account showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
enum HubAgentAccountState {
    NotUsed,
    Working,
    NeedsSignIn,
}

/// Why an account needs a new sign-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
enum HubAgentAccountFailure {
    Refused,
    ComputerSignedOut,
    ValueMissing,
}

/// The accounts whose test runs.
type Running = HashSet<AgentAccountId>;

fn running(ctx: &Context<'_>) -> Running {
    ctx.data_opt::<Link>()
        .map_or_else(Running::new, Link::checking)
}

/// One account of one program that the hub holds for the bots and sessions that run on the hub.
#[derive(SimpleObject)]
struct HubAgentAccount {
    id: ID,
    program: String,
    label: String,
    kind: HubAgentAccountKind,
    device_id: Option<ID>,
    is_default: bool,
    state: HubAgentAccountState,
    failure: Option<HubAgentAccountFailure>,
    last_worked_at: Option<DateTime<Utc>>,
    last_failed_at: Option<DateTime<Utc>>,
    testing: bool,
    added_at: DateTime<Utc>,
    signed_in_at: DateTime<Utc>,
    bots: Vec<String>,
}

impl HubAgentAccount {
    /// The account as K1 shows it, with the tests that ran before it was read; `person` also sees the
    /// computer of a copy.
    fn shown(running: &Running, Used { account, bots }: Used, person: bool) -> Self {
        let testing = running.contains(&account.id);
        let (state, failure) = match account.state {
            State::NotUsed => (HubAgentAccountState::NotUsed, None),
            State::Working => (HubAgentAccountState::Working, None),
            State::NeedsSignIn(failure) => (
                HubAgentAccountState::NeedsSignIn,
                Some(match failure {
                    Failure::Refused => HubAgentAccountFailure::Refused,
                    Failure::ComputerSignedOut => HubAgentAccountFailure::ComputerSignedOut,
                    Failure::ValueMissing => HubAgentAccountFailure::ValueMissing,
                }),
            ),
        };
        let device = account.device.filter(|_| person);
        Self {
            id: ID(account.id.to_string()),
            program: account.program.as_str().to_owned(),
            label: account.label,
            kind: match account.kind {
                Kind::HubSignIn => HubAgentAccountKind::HubSignIn,
                Kind::ComputerCopy => HubAgentAccountKind::ComputerCopy,
                Kind::ApiKey => HubAgentAccountKind::ApiKey,
            },
            device_id: device.map(|device| ID(device.to_string())),
            is_default: account.is_default,
            state,
            failure,
            last_worked_at: account.last_worked_at,
            last_failed_at: account.last_failed_at,
            testing,
            added_at: account.added_at,
            signed_in_at: account.signed_in_at,
            bots,
        }
    }
}

/// The account that an argument names.
pub(super) fn account_id(id: &ID, field: &'static str) -> Result<AgentAccountId> {
    id.parse().map_err(|_| bad_id(field))
}

/// The program that an argument names by its identifier in the catalogue.
fn program_named(word: &str) -> Result<Program> {
    Program::parse(word).ok_or_else(|| {
        refused(&[Refusal {
            field: "program",
            message: "The hub does not know this agent program.",
        }])
    })
}

/// Whether the caller is a person: no API key, and no request that declares an AI agent.
fn is_person(ctx: &Context<'_>) -> Result<bool> {
    let agent = schema_dependency::<Operator>(ctx)?.actor.kind() == ActorKind::Agent;
    Ok(!agent && person_only(ctx).is_ok())
}

fn trail_entry(
    change: Change,
    account: &Account,
    copy: Option<u64>,
) -> crate::fleet::events::TrailEntry {
    accounts::entry(
        change,
        (account.id, account.program),
        (account.kind, account.device),
        copy,
    )
}

#[derive(Default)]
pub struct Query;

#[Object(name = "HubAgentAccountQuery")]
impl Query {
    /// The accounts of the hub, by program and then by label, the default first. Any token; deviceId
    /// is for a person only.
    #[graphql(guard = "Authenticated")]
    async fn hub_agent_accounts(
        &self,
        ctx: &Context<'_>,
        program: Option<String>,
    ) -> Result<Vec<HubAgentAccount>> {
        let program = program.as_deref().map(program_named).transpose()?;
        let running = running(ctx);
        let person = is_person(ctx)?;
        let accounts = accounts::list(pool(ctx)?, program)
            .await
            .map_err(to_graphql)?;
        Ok(accounts
            .into_iter()
            .map(|used| HubAgentAccount::shown(&running, used, person))
            .collect())
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "HubAgentAccountMutation")]
impl Mutation {
    /// Keeps an API key as an account of `program`, or in place of the key of `account` (THR-344). The
    /// hub does not test it. Tier confirm. Person only; no MCP tool.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn add_hub_agent_account_key(
        &self,
        ctx: &Context<'_>,
        program: String,
        #[graphql(secret)] key: String,
        label: Option<String>,
        account: Option<ID>,
    ) -> Result<HubAgentAccount> {
        let running = running(ctx);
        let used = key::add(ctx, (&program, Zeroizing::new(key)), (account, label)).await?;
        Ok(HubAgentAccount::shown(&running, used, true))
    }

    /// Gives an account a different label. Person only.
    #[graphql(guard = "Authenticated")]
    async fn rename_hub_agent_account(
        &self,
        ctx: &Context<'_>,
        id: ID,
        label: String,
    ) -> Result<HubAgentAccount> {
        person::asks(ctx, AGENT)?;
        let id = account_id(&id, "id")?;
        let trail = Trail::from_context(ctx)?;
        let running = running(ctx);
        let mut tx = begin(ctx).await?;
        let (used, changed) = accounts::rename(&mut tx, id, &label)
            .await
            .map_err(to_graphql)?;
        if changed {
            let entry = trail_entry(Change::Renamed, &used.account, None);
            trail.write(&mut tx, entry).await.map_err(internal)?;
        }
        commit(tx).await?;
        Ok(HubAgentAccount::shown(&running, used, true))
    }

    /// Makes an account the default of its program: each bot that names no account uses it from its
    /// next run, so the answer lists them in bots. Tier confirm. Person only.
    #[graphql(guard = "Authenticated")]
    async fn set_default_hub_agent_account(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<HubAgentAccount> {
        person::asks(ctx, AGENT)?;
        let id = account_id(&id, "id")?;
        let trail = Trail::from_context(ctx)?;
        let running = running(ctx);
        let mut tx = begin(ctx).await?;
        let (used, changed) = accounts::set_default(&mut tx, id)
            .await
            .map_err(to_graphql)?;
        if changed {
            let entry = trail_entry(Change::MadeDefault, &used.account, None);
            trail.write(&mut tx, entry).await.map_err(internal)?;
        }
        commit(tx).await?;
        Ok(HubAgentAccount::shown(&running, used, true))
    }

    /// Starts one short run with a fixed prompt and no project, to see if the vendor takes the account.
    /// It answers at once with testing true; hubAgentAccounts has the result. Write.
    #[graphql(guard = "Authenticated")]
    async fn test_hub_agent_account(&self, ctx: &Context<'_>, id: ID) -> Result<HubAgentAccount> {
        let id = account_id(&id, "id")?;
        let trail = Trail::from_context(ctx)?;
        let check = Check {
            pool: pool(ctx)?.clone(),
            bus: schema_dependency::<Bus>(ctx)?.clone(),
            vault: schema_dependency::<Vault>(ctx)?.clone(),
            link: ctx.data_opt::<Link>().cloned().unwrap_or_else(Link::absent),
            clock: Arc::clone(schema_dependency::<Arc<dyn Clock>>(ctx)?),
        };
        let used = check::start(check, id, trail).await.map_err(to_graphql)?;
        Ok(HubAgentAccount::shown(
            &Running::from([id]),
            used,
            is_person(ctx)?,
        ))
    }

    /// Deletes an account and its value, and stops each run that uses it (`forgetSignIn`, OD-THR157
    /// A). A bot that used it is Broken; the hub never moves it to a different account (THR-342).
    /// False when it was gone. Tier confirm. Person only, in the app or a browser.
    #[graphql(guard = "Authenticated")]
    async fn remove_hub_agent_account(&self, ctx: &Context<'_>, id: ID) -> Result<bool> {
        super::sign_ins::person_asks(ctx)?;
        remove(ctx, account_id(&id, "id")?).await
    }
}

/// Deletes the account `id` with its audit entry, then stops its runs. False when it was gone.
pub(super) async fn remove(ctx: &Context<'_>, id: AgentAccountId) -> Result<bool> {
    let trail = Trail::from_context(ctx)?;
    let mut tx = begin(ctx).await?;
    let Some((account, copy)) = accounts::remove(&mut tx, id).await.map_err(to_graphql)? else {
        return Ok(false);
    };
    let entry = trail_entry(Change::Removed, &account, copy);
    trail.write(&mut tx, entry).await.map_err(internal)?;
    commit(tx).await?;
    if let (Some(runner), Some(copy)) = (ctx.data_opt::<Link>(), copy) {
        runner.forget_sign_in(id, copy);
    }
    Ok(true)
}
