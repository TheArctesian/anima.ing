//! The cancel of a managed Compose apply (K10 Section 6.4.6, HOST-070).
use std::sync::Arc;

use async_graphql::{Context, ID, Result, SimpleObject};

use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::person_only,
        events::{Bus, ClientAddr},
    },
    ids::JobId,
    work::jobs::{self, Queue},
};

use super::{ApplicationApplyRequest, bad};

/// The answer to `cancelApplicationApply`: the apply as it is now, and the refusal of the hub.
#[derive(SimpleObject)]
pub(in crate::work::containers::graphql) struct ApplicationApplyCancel {
    apply: ApplicationApplyRequest,
    refusal: Option<jobs::CancelRefusal>,
}

/// A person login or browser session only, as for `stopJob` (D-23).
pub(in crate::work::containers::graphql) async fn cancel(
    ctx: &Context<'_>,
    id: ID,
) -> Result<Option<ApplicationApplyCancel>> {
    let person = person_only(ctx)?
        .operator()
        .ok_or_else(|| coded("Person login required.", ErrorCode::Forbidden))?;
    let asker = (person.clone(), *schema_dependency::<ClientAddr>(ctx)?);
    let id = id
        .parse::<JobId>()
        .map_err(|_| bad("id", "Enter a valid apply ID."))?;
    let queue = Queue {
        db: pool(ctx)?,
        bus: schema_dependency::<Bus>(ctx)?,
    };
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let Some(cancel) = jobs::cancel_application_apply(queue, id, asker, now)
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    let apply = ApplicationApplyRequest::with_facts(cancel.job, cancel.facts).map_err(internal)?;
    Ok(Some(ApplicationApplyCancel {
        apply,
        refusal: cancel.refusal,
    }))
}
