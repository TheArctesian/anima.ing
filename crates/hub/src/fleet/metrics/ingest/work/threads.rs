use axum::{
    http::StatusCode,
    response::{IntoResponse as _, Response},
};
use daemon_core::wire::{Claim, RefusalCode, Switch};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    fleet::agent_threads::remote::{self, Error, Pair},
    ids::OperatorId,
    work::jobs::{self, Claimed},
};

use super::super::{refusals, routes::DaemonState};
use super::{
    ClientAddr,
    remote_threads::{self, Holder},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ThreadOffer {
    threads: Option<Switch>,
    #[serde(default)]
    thread_targets: Vec<Pair>,
    types: Vec<String>,
    kinds: Vec<String>,
}

impl ThreadOffer {
    fn enabled(&self) -> bool {
        self.threads == Some(Switch::On)
            && self.types.iter().any(|kind| kind == "agent_thread")
            && self.kinds.iter().any(|kind| kind == "person")
    }

    /// Whether the claim comes from the thread runner and offers only threads. Such a claim
    /// must not write the machine record: its switch is always off and it holds no job, so it
    /// would turn off the stored "takes work" switch (USE-004) and end the jobs that the work
    /// runner holds.
    fn runner_only(&self, base: &Claim) -> bool {
        self.threads.is_some()
            && self.types.iter().all(|kind| kind == "agent_thread")
            && self.kinds.iter().all(|kind| kind == "person")
            && base.switch == Switch::Off
            && base.applications.is_off()
            && base.build_recipes.is_none()
            && base.holds.is_empty()
    }
}

pub(super) async fn claim(
    state: &DaemonState,
    holder: Holder,
    (body, name): (Value, &str),
    request: (ClientAddr, bool, Option<jobs::ModelPolicy>),
) -> Response {
    issue(state, holder, (body, name), request)
        .await
        .unwrap_or_else(|error| remote_threads::response(&error))
}

async fn issue(
    state: &DaemonState,
    holder: Holder,
    (body, name): (Value, &str),
    (client, private_output, policy): (ClientAddr, bool, Option<jobs::ModelPolicy>),
) -> Result<Response, Error> {
    let mut base: Claim = parse(body.clone())?;
    let offer: ThreadOffer = parse(body)?;
    if base.device != Uuid::from(holder.device) {
        return Err(Error::Refused("WRONG_DEVICE"));
    }
    let (mut tx, at) = holder.locked(state).await?;
    let enabled = offer.enabled();
    if !allow_recipe(&mut base, private_output) {
        return Ok(super::busy());
    }
    let device_capable = jobs::device_work::advertised(&base);
    let candidate = if jobs::device_work::exclusive(&base) && offer.threads.is_none() {
        None
    } else {
        offer_thread(&mut tx, &holder, (&base, &offer), at).await?
    };
    let thread_at = candidate.map(|(_, _, timestamp)| timestamp);
    let device = if device_capable {
        let account = OperatorId::from(holder.owner(&mut tx).await?.account);
        Some((account, state.clock.as_ref()))
    } else {
        None
    };
    let regular = if offer.runner_only(&base) {
        Claimed::Nothing
    } else {
        jobs::claim_in(
            &mut tx,
            &state.bus,
            (holder.device, name, &base),
            (
                client,
                state.clock.now(),
                jobs::Dispatch {
                    device,
                    thread_at,
                    threads_on: offer.threads == Some(Switch::On),
                    model_policy: policy,
                },
            ),
        )
        .await
        .map_err(Error::Jobs)?
    };
    let answer = match (regular, candidate) {
        (Claimed::Job(job), _) => refusals::json(StatusCode::OK, &*job),
        (Claimed::Host(work), _) => refusals::json(StatusCode::OK, &*work),
        (Claimed::Model(work), _) => refusals::json(StatusCode::OK, &*work),
        (Claimed::Off, _) if !enabled => refusals::answer(RefusalCode::WorkOff),
        (Claimed::Nothing, Some((owner, launch, _))) => {
            let thread = remote::claim(&mut tx, owner, launch, at).await?;
            refusals::json(StatusCode::OK, &thread)
        }
        _ => StatusCode::NO_CONTENT.into_response(),
    };
    tx.commit().await?;
    Ok(answer)
}

fn allow_recipe(claim: &mut Claim, private_output: bool) -> bool {
    if private_output
        || claim
            .build_recipes
            .as_ref()
            .is_none_or(|each| !each.supports("source_image_v1"))
    {
        return true;
    }
    if claim.applications.is_off()
        && !jobs::device_work::advertised(claim)
        && !jobs::device_work::exclusive(claim)
    {
        return false;
    }
    claim.build_recipes = None;
    claim.free.slots = 0;
    true
}

fn parse<T: serde::de::DeserializeOwned>(body: Value) -> Result<T, Error> {
    serde_json::from_value(body).map_err(|_| Error::Refused("MALFORMED"))
}

async fn offer_thread(
    conn: &mut sqlx::PgConnection,
    holder: &Holder,
    (base, offer): (&Claim, &ThreadOffer),
    at: chrono::DateTime<chrono::Utc>,
) -> Result<Option<(remote::Owner, Uuid, chrono::DateTime<chrono::Utc>)>, Error> {
    let owner = match holder.owner(conn).await {
        Ok(owner) => owner,
        Err(Error::Refused("TOKEN_REFUSED")) if !offer.enabled() => return Ok(None),
        Err(error) => return Err(error),
    };
    let offered = if offer.enabled() {
        offer.thread_targets.as_slice()
    } else {
        &[]
    };
    remote::replace_targets(conn, owner, (offered, offer.enabled()), at).await?;
    if !offer.enabled()
        || base.unclean
        || base.free.slots == 0
        || jobs::blocks_dispatch(conn, holder.device, at)
            .await
            .map_err(Error::Jobs)?
    {
        return Ok(None);
    }
    let candidate = remote::candidate(conn, owner, &base.holds, at).await?;
    Ok(candidate.map(|(launch, received)| (owner, launch, received)))
}

pub(super) async fn report(
    state: &DaemonState,
    holder: &Holder,
    body: &Value,
    actor: remote::Actor,
) -> Result<Option<Response>, Error> {
    let (mut tx, at) = holder.locked(state).await?;
    let owner = match holder.owner(&mut tx).await {
        Ok(owner) => owner,
        Err(Error::Refused("TOKEN_REFUSED")) => return Ok(None),
        Err(error) => return Err(error),
    };
    let result = remote::report(&mut tx, (owner, at), body, actor).await?;
    tx.commit().await?;
    Ok(result.map(|result| refusals::json(StatusCode::OK, &result)))
}
