//! The only operator surface that copies private follow lines.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the GraphQL enum derive generates async trait impls"
)]

use async_graphql::{Context, Enum, ID, Result, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire::ContainerFollow;
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, coded, internal, schema_dependency},
    fleet::{
        access::{SameOrigin, Scope as TokenScope, TokenKind, person_only},
        events::{ActorKind, ClientAddr},
    },
    ids::DeviceId,
    routing::{HttpPost, RawPage},
    work::jobs::{
        FollowRegistry,
        follow::{End, Read, Receipt, ReceiptState, Scope, Started, ring::Gap},
    },
};

use super::bad;

#[derive(Clone, Copy, Eq, Enum, PartialEq)]
enum ContainerFollowState {
    Pending,
    Following,
    Ended,
    Unavailable,
}

#[derive(Clone, Copy, Eq, Enum, PartialEq)]
enum ContainerFollowEnd {
    Stopped,
    Expired,
    HolderLost,
    TargetLost,
    SourceReset,
    Unavailable,
}

#[derive(Clone, Copy, Eq, Enum, PartialEq)]
enum ContainerFollowGapReason {
    Retention,
    SourceDropped,
    SourceReset,
}

#[derive(SimpleObject)]
pub(super) struct ContainerFollowReceipt {
    follow_id: ID,
    device_id: ID,
    container_id: ID,
    state: ContainerFollowState,
    expires_at: DateTime<Utc>,
    reason: Option<ContainerFollowEnd>,
}

#[derive(SimpleObject)]
pub(super) struct ContainerFollowPage {
    receipt: ContainerFollowReceipt,
    entries: Vec<ContainerFollowEntry>,
    gap: Option<ContainerFollowGap>,
    next_cursor: Option<String>,
}

#[derive(SimpleObject)]
struct ContainerFollowEntry {
    sequence: String,
    text: String,
    cut: bool,
}

#[derive(SimpleObject)]
struct ContainerFollowGap {
    reason: ContainerFollowGapReason,
    earliest_sequence: Option<String>,
}

pub(super) async fn start(
    ctx: &Context<'_>,
    (device, container, request): (ID, ID, ID),
    tail: i32,
) -> Result<ContainerFollowReceipt> {
    let (service, scope) = authorized(ctx)?;
    let tail = u16::try_from(tail)
        .ok()
        .filter(|tail| *tail <= 1_000)
        .ok_or_else(|| bad("tail"))?;
    let target = ContainerFollow {
        container: container.to_string(),
        tail,
    };
    if !target.valid() {
        return Err(bad("containerId"));
    }
    let request = exact(&request, "requestId")?;
    if request.get_version_num() != 4 {
        return Err(bad("requestId"));
    }
    let device = DeviceId::from(exact(&device, "deviceId")?);
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    match service
        .start(scope, (device, target, request), client)
        .await
        .map_err(internal)?
    {
        Started::Receipt(state) => Ok(metadata(state)),
        Started::Conflict => Err(coded(
            "This request was already used for different inputs.",
            ErrorCode::Conflict,
        )),
        Started::Unavailable => Err(unavailable()),
    }
}

pub(super) async fn status(
    ctx: &Context<'_>,
    request: ID,
) -> Result<Option<ContainerFollowReceipt>> {
    let (service, scope) = authorized(ctx)?;
    Ok(service
        .status(scope, exact(&request, "requestId")?)
        .await
        .map_err(internal)?
        .map(metadata))
}

pub(super) async fn page(
    ctx: &Context<'_>,
    id: ID,
    after: Option<&str>,
) -> Result<Option<ContainerFollowPage>> {
    let (service, scope) = authorized(ctx)?;
    if ctx.data_opt::<RawPage>().is_none() {
        return Err(forbidden());
    }
    Ok(service
        .page(scope, exact(&id, "followId")?, after)
        .await
        .map_err(internal)?
        .map(output))
}

pub(super) async fn stop(ctx: &Context<'_>, id: ID) -> Result<Option<ContainerFollowReceipt>> {
    let (service, scope) = authorized(ctx)?;
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    Ok(service
        .stop(scope, exact(&id, "followId")?, client)
        .await
        .map_err(internal)?
        .map(metadata))
}

fn authorized<'a>(ctx: &Context<'a>) -> Result<(&'a FollowRegistry, Scope)> {
    let identity = person_only(ctx)?;
    let operator = identity
        .operator()
        .filter(|actor| actor.actor.kind() == ActorKind::User)
        .ok_or_else(forbidden)?;
    if ctx.data_opt::<HttpPost>().is_none()
        || identity.scope() != TokenScope::Write
        || (identity.kind() == TokenKind::CommandLine && !identity.linked_command_line())
        || (identity.kind() == TokenKind::Browser && ctx.data_opt::<SameOrigin>().is_none())
    {
        return Err(forbidden());
    }
    ctx.insert_http_header("cache-control", "private, no-store");
    let service = ctx.data_opt::<FollowRegistry>().ok_or_else(unavailable)?;
    Ok((
        service,
        Scope(identity.hosting_requester(), operator.clone()),
    ))
}

fn metadata(state: ReceiptState) -> ContainerFollowReceipt {
    receipt(state.receipt, &state.state)
}

fn receipt(row: Receipt, state: &Read) -> ContainerFollowReceipt {
    let (state, reason) = match state {
        Read::Pending => (ContainerFollowState::Pending, None),
        Read::Following | Read::Page(_, _) => (ContainerFollowState::Following, None),
        Read::Invalid | Read::Ended(End::Unavailable) => (
            ContainerFollowState::Unavailable,
            Some(ContainerFollowEnd::Unavailable),
        ),
        Read::Ended(end) => (
            ContainerFollowState::Ended,
            Some(match end {
                End::Stopped => ContainerFollowEnd::Stopped,
                End::Expired => ContainerFollowEnd::Expired,
                End::HolderLost => ContainerFollowEnd::HolderLost,
                End::TargetLost => ContainerFollowEnd::TargetLost,
                End::SourceReset => ContainerFollowEnd::SourceReset,
                End::Unavailable => ContainerFollowEnd::Unavailable,
            }),
        ),
    };
    ContainerFollowReceipt {
        follow_id: row.id.to_string().into(),
        device_id: row.device.into(),
        container_id: row.container.into(),
        state,
        expires_at: row.expires,
        reason,
    }
}

fn output(state: ReceiptState) -> ContainerFollowPage {
    let receipt = receipt(state.receipt, &state.state);
    let (entries, gap, next_cursor) = match state.state {
        Read::Page(page, cursor) => {
            let entries = page
                .entries
                .into_iter()
                .map(|mut entry| ContainerFollowEntry {
                    sequence: entry.sequence.to_string(),
                    text: std::mem::take(&mut *entry.text),
                    cut: entry.cut,
                })
                .collect();
            let gap = page.gap.map(|gap| match gap {
                Gap::Retention(entry) => ContainerFollowGap {
                    reason: ContainerFollowGapReason::Retention,
                    earliest_sequence: Some(entry.to_string()),
                },
                Gap::SourceDropped(entry) => ContainerFollowGap {
                    reason: ContainerFollowGapReason::SourceDropped,
                    earliest_sequence: Some(entry.to_string()),
                },
            });
            (entries, gap, Some(cursor))
        }
        Read::Ended(End::SourceReset) => (
            Vec::new(),
            Some(ContainerFollowGap {
                reason: ContainerFollowGapReason::SourceReset,
                earliest_sequence: None,
            }),
            None,
        ),
        _ => (Vec::new(), None, None),
    };
    ContainerFollowPage {
        receipt,
        entries,
        gap,
        next_cursor,
    }
}

fn exact(value: &ID, label: &'static str) -> Result<Uuid> {
    value
        .parse::<Uuid>()
        .ok()
        .filter(|id| !id.is_nil() && id.to_string() == value.as_str())
        .ok_or_else(|| bad(label))
}

fn forbidden() -> async_graphql::Error {
    coded(
        "This credential cannot follow container logs.",
        ErrorCode::Forbidden,
    )
}

fn unavailable() -> async_graphql::Error {
    coded(
        "Container log follow is unavailable.",
        ErrorCode::Unavailable,
    )
}
