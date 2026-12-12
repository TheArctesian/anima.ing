//! One bounded recovery read shared by the CLI and MCP.

use graphql_client::GraphQLQuery;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    devices::get::resolve,
    failure::Failure,
    hub::{Hub, scalars::DateTime},
    invocation::Invocation,
    output::{Table, text::enum_name},
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/containers/apply/recovery.graphql",
    response_derives = "Serialize"
)]
struct HostingApplyRecovery;

use hosting_apply_recovery::{HostingApplyRecoveryInput, HostingApplyRecoverySource, WorkJobState};

#[derive(Clone, Debug, clap::ValueEnum, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Handoff,
    Direct,
}

impl From<Source> for HostingApplyRecoverySource {
    fn from(value: Source) -> Self {
        match value {
            Source::Handoff => Self::HANDOFF,
            Source::Direct => Self::DIRECT,
        }
    }
}

#[derive(Clone, Debug, clap::ValueEnum, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Queued,
    Claimed,
    Preparing,
    Running,
    Finishing,
    Done,
    Failed,
    Stopped,
}

impl From<State> for WorkJobState {
    fn from(value: State) -> Self {
        match value {
            State::Queued => Self::QUEUED,
            State::Claimed => Self::CLAIMED,
            State::Preparing => Self::PREPARING,
            State::Running => Self::RUNNING,
            State::Finishing => Self::FINISHING,
            State::Done => Self::DONE,
            State::Failed => Self::FAILED,
            State::Stopped => Self::STOPPED,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    rows: Vec<hosting_apply_recovery::HostingApplyRecoveryHostingApplyRecoveryRows>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_cursor: Option<String>,
}

pub(super) async fn read(hub: &Hub, args: super::progress::Applies) -> Result<Page, Failure> {
    let device_id = match args.device {
        Some(device) => Some(resolve(hub, &device).await?),
        None => None,
    };
    let input = HostingApplyRecoveryInput {
        device_id,
        application_id: args.application,
        state: args.state.map(Into::into),
        source: args.source.map(Into::into),
        first: args.first.map(i64::from),
        after: args.after,
    };
    let page = hub
        .run::<HostingApplyRecovery>(hosting_apply_recovery::Variables { input })
        .await?
        .hosting_apply_recovery;
    Ok(Page {
        rows: page.rows,
        next_cursor: page.next_cursor,
    })
}

pub(super) fn table(page: &Page) -> Table {
    let mut table = Table::new(vec![
        "OPERATION",
        "REQUEST",
        "APPLICATION",
        "MACHINE",
        "STATE",
        "FAILURE",
        "HEALTH",
    ]);
    for row in &page.rows {
        table.row(vec![
            row.operation_id.as_str().into(),
            row.request_id.as_deref().unwrap_or("—").into(),
            row.application_id.as_str().into(),
            row.device_id.as_str().into(),
            enum_name(&row.state).into(),
            row.failure
                .as_ref()
                .map_or_else(String::new, enum_name)
                .into(),
            row.observed_health
                .as_ref()
                .map_or_else(|| "Unavailable".to_owned(), enum_name)
                .into(),
        ]);
    }
    table
}

pub(super) fn note_next(page: &Page, invocation: &Invocation) {
    if let Some(cursor) = &page.next_cursor {
        invocation.output.note(&format!(
            "More results. Use --after {cursor} with the same filters."
        ));
    }
}
