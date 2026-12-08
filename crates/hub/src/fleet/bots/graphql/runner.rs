//! The K1 root `hubRunner` (K12 Section 12, TH215): what the hub knows of its runner. Any token.
//! It holds no sign-in, no path and no token, so the MCP read tool `anima_code_runner` may show it.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use anima_runner_channel::message::{Egress, Program};
use async_graphql::{Context, Enum, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use crate::{
    api_errors::schema_dependency,
    fleet::{
        access::Authenticated,
        agent_threads::graphql::LaunchProgram,
        bots::runner::channel::{Link, RunnerProgram, RunnerState, RunnerView},
    },
};

/// K1 `HubRunnerState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "HubRunnerState", rename_items = "SCREAMING_SNAKE_CASE")]
enum HubRunnerState {
    NotInstalled,
    Down,
    VersionMismatch,
    EgressOpen,
    TooSmall,
    Ready,
}

/// K1 `HubRunnerEgress`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "HubRunnerEgress", rename_items = "SCREAMING_SNAKE_CASE")]
enum HubRunnerEgress {
    Restricted,
    Open,
    Unknown,
}

/// One program of the catalogue of the runner (K1 `HubRunnerProgram`).
#[derive(SimpleObject)]
#[graphql(name = "HubRunnerProgram")]
struct HubRunnerProgram {
    program: LaunchProgram,
    /// The version of the catalogue of the runner.
    version: String,
    installed: bool,
}

/// What the hub knows of its runner (K1 `HubRunner`).
#[derive(SimpleObject)]
#[graphql(name = "HubRunner")]
struct HubRunner {
    state: HubRunnerState,
    /// The version that the runner sent in its `hello`.
    version: Option<String>,
    slots: i32,
    active_runs: i32,
    programs: Vec<HubRunnerProgram>,
    /// The figures of `ready.limits`, in MiB and processors.
    memory_mib: Option<i32>,
    processors: Option<f64>,
    /// The time of the last frame of the runner.
    seen_at: Option<DateTime<Utc>>,
    /// What the runner found of its route out.
    egress: HubRunnerEgress,
}

const fn state(state: RunnerState) -> HubRunnerState {
    match state {
        RunnerState::NotInstalled => HubRunnerState::NotInstalled,
        RunnerState::Down => HubRunnerState::Down,
        RunnerState::VersionMismatch => HubRunnerState::VersionMismatch,
        RunnerState::EgressOpen => HubRunnerState::EgressOpen,
        RunnerState::TooSmall => HubRunnerState::TooSmall,
        RunnerState::Ready => HubRunnerState::Ready,
    }
}

const fn egress(egress: Egress) -> HubRunnerEgress {
    match egress {
        Egress::Restricted => HubRunnerEgress::Restricted,
        Egress::Open => HubRunnerEgress::Open,
        Egress::Unknown => HubRunnerEgress::Unknown,
    }
}

impl From<RunnerProgram> for HubRunnerProgram {
    fn from(entry: RunnerProgram) -> Self {
        Self {
            program: match entry.program {
                Program::ClaudeCode => LaunchProgram::ClaudeCode,
                Program::Codex => LaunchProgram::Codex,
            },
            version: entry.version,
            installed: entry.installed,
        }
    }
}

/// A count of the runner as a GraphQL `Int`; the channel caps slots and runs far below it.
fn int(count: u32) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

impl From<RunnerView> for HubRunner {
    fn from(view: RunnerView) -> Self {
        Self {
            state: state(view.state),
            version: view.version,
            slots: int(view.slots),
            active_runs: int(view.active_runs),
            programs: view.programs.into_iter().map(Into::into).collect(),
            memory_mib: view
                .memory_mib
                .map(|mib| i32::try_from(mib).unwrap_or(i32::MAX)),
            processors: view.processors,
            seen_at: view.seen_at,
            egress: egress(view.egress),
        }
    }
}

#[derive(Default)]
pub struct Query;

#[Object(name = "HubRunnerQuery")]
impl Query {
    /// The state of the runner of this hub (K12). Any token. It holds no sign-in, path or token.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::unused_async,
        reason = "async-graphql resolvers must be async; this one can fail"
    )]
    async fn hub_runner(&self, ctx: &Context<'_>) -> Result<HubRunner> {
        Ok(schema_dependency::<Link>(ctx)?.view().into())
    }
}
