//! The agent's scoped read has no job selector, actor information or output (H82).

mod cursor;

use std::sync::Arc;

use async_graphql::{Context, ID, Result, SimpleObject};
use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use super::{application_work::ApplicationWorkKind, bad, view::WorkJobState};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    clock::Clock,
    config::Config,
    fleet::{
        access::{Permission, Scope, operator_only},
        credentials::Vault,
    },
    ids::DeviceId,
    paging::PageEnd,
    work::jobs::{
        Error, State, results,
        store::history::summary::{self as history_summary, Subject, SummaryRow},
    },
};
use cursor::{Bound, Cursor};

#[derive(SimpleObject)]
#[graphql(name = "ApplicationHistorySummaryItem")]
pub(super) struct SummaryEntry {
    id: ID,
    kind: ApplicationWorkKind,
    state: WorkJobState,
    reason: Option<String>,
    queued_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
}

#[derive(SimpleObject)]
pub(super) struct ApplicationHistorySummaryConnection {
    nodes: Vec<SummaryEntry>,
    page_info: PageEnd,
}

pub(super) async fn read(
    ctx: &Context<'_>,
    (application, device): (ID, ID),
    (first, after): (Option<i32>, Option<String>),
    include_back: bool,
) -> Result<Option<ApplicationHistorySummaryConnection>> {
    let subject = authorized_subject(ctx, (application, device))?;
    let first = first.unwrap_or(20);
    let limit = usize::try_from(first)
        .ok()
        .filter(|count| (1..=50).contains(count))
        .ok_or_else(|| bad("first"))?;
    let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?;
    let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    let now = clock.now();
    let Some(grant) = history_summary::grant(&mut tx, subject, now)
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    let bound = Bound::new(
        schema_dependency::<Vault>(ctx)?,
        &schema_dependency::<Arc<Config>>(ctx)?.public_origin,
        subject,
        &grant,
    );
    let previous = after
        .as_deref()
        .map(|value| bound.decode(value, now, &grant).ok_or_else(|| bad("after")))
        .transpose()?;
    let high_water = previous.map_or(grant.history_ordinal, |cursor| cursor.high_water);
    let expires = previous.map_or_else(
        || (now + TimeDelta::minutes(15)).min(grant.expires()),
        |cursor| cursor.expires,
    );
    let rows = history_summary::rows(
        &mut tx,
        (subject, grant.generation),
        include_back,
        (
            i64::from(first) + 1,
            high_water,
            previous.map(|cursor| (cursor.at, cursor.job)),
        ),
    )
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    if clock.now() >= grant.expires().min(expires) {
        return Ok(None);
    }
    page(&bound, rows, limit, (high_water, expires)).map(Some)
}

fn authorized_subject(ctx: &Context<'_>, (application, device): (ID, ID)) -> Result<Subject> {
    let identity = operator_only(ctx, "applicationHistorySummary")?;
    let token = identity
        .api_key()
        .filter(|_| {
            identity.scope() == Scope::Write
                && identity
                    .permissions()
                    .contains(&Permission::ApplicationHistory)
        })
        .ok_or_else(forbidden)?;
    Ok(Subject {
        token,
        owner: identity.operator().ok_or_else(forbidden)?.id,
        application: canonical(&application).ok_or_else(|| bad("applicationId"))?,
        device: DeviceId::from(canonical(&device).ok_or_else(|| bad("deviceId"))?),
    })
}

fn forbidden() -> async_graphql::Error {
    coded(
        "This credential cannot read scoped application history.",
        ErrorCode::Forbidden,
    )
}

fn canonical(id: &ID) -> Option<Uuid> {
    let uuid = id.parse::<Uuid>().ok()?;
    (!uuid.is_nil() && uuid.to_string() == id.as_str()).then_some(uuid)
}

fn page(
    bound: &Bound<'_>,
    mut rows: Vec<SummaryRow>,
    limit: usize,
    (high_water, expires): (i64, DateTime<Utc>),
) -> Result<ApplicationHistorySummaryConnection> {
    let has_next_page = rows.len() > limit;
    rows.truncate(limit);
    let end_cursor = rows
        .last()
        .map(|last| {
            bound.encode(Cursor {
                high_water,
                at: last.created_at,
                job: last.job_id,
                expires,
            })
        })
        .transpose()
        .map_err(internal)?;
    let nodes = rows
        .into_iter()
        .map(|row| {
            let kind = match row.kind.as_str() {
                "install" => ApplicationWorkKind::Install,
                "update" => ApplicationWorkKind::Update,
                "remove" => ApplicationWorkKind::Remove,
                "back" => ApplicationWorkKind::Back,
                _ => return Err(internal(Error::Unreadable)),
            };
            let state =
                State::from_stored(&row.state).ok_or_else(|| internal(Error::Unreadable))?;
            Ok(SummaryEntry {
                id: ID(bound.id(row.job_id)),
                kind,
                state: state.into(),
                reason: row.reason.filter(|cause| results::public_host_cause(cause)),
                queued_at: row.created_at,
                ended_at: row.ended_at,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(ApplicationHistorySummaryConnection {
        nodes,
        page_info: PageEnd {
            has_next_page,
            end_cursor,
        },
    })
}
