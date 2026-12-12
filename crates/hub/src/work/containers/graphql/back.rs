//! The way back of a managed application to its kept images (task H19; HOST-032; K10 Section
//! 6.4.9). A write credential may ask: a login, a browser session, an API key or an MCP tool
//! (K10 Section 6.4.12). It does not bring back data.
use std::sync::Arc;

use async_graphql::{Context, ID, Result, SimpleObject};
use daemon_core::wire::ApplicationBack;
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Identity, Scope},
        events::{Bus, ClientAddr},
    },
    ids::JobId,
    work::jobs::{self, Job, Queue},
};

#[derive(SimpleObject)]
pub(super) struct ApplicationBackRequest {
    id: ID,
    application_id: ID,
    device_id: ID,
    state: String,
    reason: Option<String>,
    /// `healthy`, `unhealthy`, `no_check` or `not_waited` after the wait for health (HOST-033);
    /// null until the way back is done.
    health: Option<String>,
    /// True when the application has a volume: its data stays as the newer version left it.
    data_not_restored: Option<bool>,
}

impl TryFrom<Job> for ApplicationBackRequest {
    type Error = jobs::Error;

    fn try_from(job: Job) -> std::result::Result<Self, Self::Error> {
        let parameters: ApplicationBack =
            serde_json::from_value(job.asked.parameters).map_err(|_| jobs::Error::Unreadable)?;
        let device = job.asked.machine.ok_or(jobs::Error::Unreadable)?;
        let (health, data_not_restored) = job.result.map_or((None, None), |result| {
            (
                result.health.map(super::apply::health_name),
                result.data_not_restored,
            )
        });
        Ok(Self {
            id: ID(job.id.to_string()),
            application_id: ID(parameters.application.to_string()),
            device_id: ID(device.to_string()),
            state: job.state.as_str().to_owned(),
            reason: job.reason,
            health,
            data_not_restored,
        })
    }
}

pub(super) async fn queue(ctx: &Context<'_>, application_id: ID) -> Result<ApplicationBackRequest> {
    let identity = schema_dependency::<Identity>(ctx)?;
    let operator = identity
        .operator()
        .filter(|_| identity.scope() == Scope::Write)
        .ok_or_else(|| {
            coded(
                "A write credential is required to bring an application back.",
                ErrorCode::Forbidden,
            )
        })?;
    let application = application_id
        .parse::<Uuid>()
        .ok()
        .filter(|id| !id.is_nil())
        .ok_or_else(|| bad("applicationId", "Enter a valid application ID."))?;
    let queue = Queue {
        db: pool(ctx)?,
        bus: schema_dependency::<Bus>(ctx)?,
    };
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    jobs::enqueue_application_back(
        queue,
        ApplicationBack {
            application,
            data: false,
        },
        ((operator.clone(), client), now),
    )
    .await
    .map_err(|error| match error {
        jobs::Error::Invalid(message) => coded(message, ErrorCode::Conflict),
        error => internal(error),
    })?
    .try_into()
    .map_err(internal)
}

pub(super) async fn status(ctx: &Context<'_>, id: ID) -> Result<Option<ApplicationBackRequest>> {
    let id = id
        .parse::<JobId>()
        .map_err(|_| bad("id", "Enter a valid ID of a way back."))?;
    jobs::application_back(pool(ctx)?, id)
        .await
        .map_err(internal)?
        .map(TryInto::try_into)
        .transpose()
        .map_err(internal)
}

fn bad(field: &'static str, message: &str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, message)])
}
