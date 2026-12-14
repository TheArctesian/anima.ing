//! Exact route removal requests use the Hub's scoped read and submission entry points.

use std::time::Duration;

use graphql_client::GraphQLQuery;
use tokio::time::Instant;

use crate::{
    failure::Failure,
    hosting::{DEFAULT_WATCH_CHECKS, WatchResult, watch_receipts},
    hub::{Hub, scalars::DateTime},
    output::{Table, text::enum_name},
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/routes/remove/request/prepare.graphql",
    response_derives = "Debug, Serialize"
)]
struct PrepareHostingRouteRemoval;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/routes/remove/request/status.graphql",
    response_derives = "Debug, Serialize"
)]
struct HostingRouteRemovalStatus;

pub(crate) type Proposal = prepare_hosting_route_removal::HostingRouteRemovalInput;
pub(crate) type Prepared =
    prepare_hosting_route_removal::PrepareHostingRouteRemovalPrepareHostingRouteRemoval;
pub(crate) type Status =
    hosting_route_removal_status::HostingRouteRemovalStatusHostingRouteRemovalRequest;

pub(crate) async fn prepare(hub: &Hub, input: Proposal) -> Result<Prepared, Failure> {
    let response = hub
        .run::<PrepareHostingRouteRemoval>(prepare_hosting_route_removal::Variables { input })
        .await?
        .prepare_hosting_route_removal;
    if response.id.is_empty()
        || response.receipt.is_some()
        || !matches!(
            response.state,
            prepare_hosting_route_removal::HostingRouteRemovalState::PENDING_REVIEW
        )
    {
        return Err(inconsistent());
    }
    Ok(response)
}

pub(crate) async fn status(hub: &Hub, id: &str) -> Result<Status, Failure> {
    let id = uuid::Uuid::parse_str(id).map_or_else(|_| id.to_owned(), |uuid| uuid.to_string());
    let response = hub
        .run::<HostingRouteRemovalStatus>(hosting_route_removal_status::Variables {
            id: id.clone(),
        })
        .await?
        .hosting_route_removal_request
        .ok_or_else(|| Failure::NotFound {
            message: "No route removal request has that ID for this credential.".to_owned(),
            hint: None,
        })?;
    if response.id != id
        || matches!(
            response.state,
            hosting_route_removal_status::HostingRouteRemovalState::REMOVED
        ) != response.receipt.is_some()
    {
        return Err(inconsistent());
    }
    Ok(response)
}

pub(crate) async fn watch(hub: &Hub, id: &str) -> Result<WatchResult<Status>, Failure> {
    let deadline = Instant::now() + Duration::from_secs(u64::from(DEFAULT_WATCH_CHECKS));
    watch_receipts(
        || status(hub, id),
        terminal,
        DEFAULT_WATCH_CHECKS,
        Some(deadline),
    )
    .await
}

fn terminal(receipt: &Status) -> bool {
    use hosting_route_removal_status::HostingRouteRemovalState;
    matches!(
        receipt.state,
        HostingRouteRemovalState::REMOVED | HostingRouteRemovalState::EXPIRED
    )
}

pub(super) fn status_table(row: &Status) -> Table {
    table(
        (
            &row.id,
            &enum_name(&row.state),
            &row.expires_at,
            &row.review_path,
        ),
        row.blocker.as_ref().map(enum_name).as_deref(),
        row.receipt
            .as_ref()
            .map(|receipt| (receipt.route_id.as_str(), receipt.removed_at.as_str())),
    )
}

pub(super) fn table(
    (id, state, expires_at, path): (&str, &str, &str, &str),
    blocker: Option<&str>,
    receipt: Option<(&str, &str)>,
) -> Table {
    let mut table = Table::record();
    table.pair("Request", id);
    table.pair("State", state);
    table.pair("Expires", expires_at);
    table.pair("Review", path);
    if let Some(blocker) = blocker {
        table.pair("Approval", blocker);
    }
    if let Some((route, removed_at)) = receipt {
        table.pair("Removed route", route);
        table.pair("Removed at", removed_at);
    }
    table
}

fn inconsistent() -> Failure {
    Failure::Conflict {
        message: "The Hub returned a different or incomplete route removal receipt.".to_owned(),
    }
}
