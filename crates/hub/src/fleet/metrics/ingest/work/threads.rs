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
    work::jobs::{self, Claimed},
};

use super::super::{refusals, routes::DaemonState};
use super::{
    ClientAddr,
    remote_threads::{self, Holder, LaunchTools},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ThreadOffer {
    threads: Option<Switch>,
    #[serde(default)]
    thread_targets: Vec<Pair>,
    #[serde(default)]
    thread_models: Vec<String>,
    #[serde(default)]
    missing_tools: Vec<String>,
    #[serde(default)]
    native_profile: i16,
    #[serde(default)]
    lead_tools: bool,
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

pub(super) struct ClaimDispatch {
    pub(super) client: ClientAddr,
    pub(super) private_output: bool,
    pub(super) policy: Option<jobs::ModelPolicy>,
    pub(super) negotiation: Negotiation,
    pub(super) graphics: Option<jobs::GraphicsClaims>,
    pub(super) tools: Option<remote_threads::Tools>,
}

pub(super) struct Negotiation {
    pub(super) signer: Option<daemon_core::device_key::KeyId>,
    pub(super) configuration: bool,
    pub(super) follow: Option<(jobs::FollowRegistry, bool)>,
}

pub(super) async fn claim(
    state: &DaemonState,
    holder: Holder,
    request: (Value, &str),
    dispatch: ClaimDispatch,
) -> Response {
    issue(state, holder, request, dispatch)
        .await
        .unwrap_or_else(|error| remote_threads::response(&error))
}

async fn issue(
    state: &DaemonState,
    holder: Holder,
    (body, name): (Value, &str),
    ClaimDispatch {
        client,
        private_output,
        policy,
        negotiation,
        graphics,
        tools,
    }: ClaimDispatch,
) -> Result<Response, Error> {
    let mut base: Claim = parse(body.clone())?;
    let offer: ThreadOffer = parse(body)?;
    if base.device != Uuid::from(holder.device) {
        return Err(Error::Refused("WRONG_DEVICE"));
    }
    if base.adopted.as_ref().is_some_and(|list| !list.sound()) {
        return Err(Error::Refused("MALFORMED"));
    }
    let (mut tx, at) = holder.locked(state).await?;
    let publish = graphics.map(|claims| claims.pending(holder.device, &base, state.clock.now()));
    let (configuration_v1, follow) = negotiation.confirm(&mut tx, holder.device).await?;
    let enabled = offer.enabled();
    if !restrict_source_image(&mut base, private_output) {
        return Ok(super::busy());
    }
    let candidate = offer_thread(&mut tx, &holder, (&base, &offer), at).await?;
    let thread_at = candidate.map(|(_, _, timestamp)| timestamp);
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
                    thread_at,
                    threads_on: offer.threads == Some(Switch::On),
                    model_policy: policy,
                    follow,
                    confirmed_device: true,
                    configuration_v1,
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
            take(&mut tx, tools.as_ref(), (owner, launch), at).await?
        }
        _ => StatusCode::NO_CONTENT.into_response(),
    };
    let answer = review(&mut tx, &holder, (&base, &offer), answer).await?;
    tx.commit().await?;
    // Only a committed claim sets the setting that the catalogue reads (K10 Section 4).
    if let Some(publish) = publish {
        publish();
    }
    Ok(answer)
}

/// The answer that gives the launch to the computer. The launch of a lead whose workstream is gone is
/// refused, and the computer never sees it (WKS-050).
async fn take(
    conn: &mut sqlx::PgConnection,
    tools: Option<&remote_threads::Tools>,
    (owner, launch): (remote::Owner, Uuid),
    at: chrono::DateTime<chrono::Utc>,
) -> Result<Response, Error> {
    let given = given(conn, tools, launch).await?;
    if given == LaunchTools::Gone {
        remote::refuse_unclaimed(conn, (owner, launch)).await?;
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let thread = remote::claim(conn, (owner, launch), given.word(), at).await?;
    Ok(refusals::json(StatusCode::OK, &thread))
}

/// The tools that the hub gives to the thread of `launch`. A failure stops the claim, and the
/// launch waits: a lead never starts with no tools.
async fn given(
    conn: &mut sqlx::PgConnection,
    tools: Option<&remote_threads::Tools>,
    launch: Uuid,
) -> Result<LaunchTools, Error> {
    let Some(tools) = tools else {
        return Ok(LaunchTools::None);
    };
    let given = tools.of_launch(conn, launch).await;
    given.map_err(|_logged| Error::Refused("UNAVAILABLE"))
}

impl Negotiation {
    async fn confirm(
        self,
        conn: &mut sqlx::PgConnection,
        device: crate::ids::DeviceId,
    ) -> Result<
        (
            bool,
            Option<(jobs::FollowRegistry, daemon_core::device_key::KeyId, bool)>,
        ),
        sqlx::Error,
    > {
        if !(self.configuration || self.follow.is_some()) {
            return Ok((false, None));
        }
        let Some(signer) = self.signer else {
            return Ok((false, None));
        };
        if !super::configuration::capable(conn, device, Some(&signer)).await? {
            return Ok((false, None));
        }
        let follow = self
            .follow
            .map(|(registry, enabled)| (registry, signer, enabled));
        Ok((self.configuration, follow))
    }
}

fn restrict_source_image(base: &mut Claim, private_output: bool) -> bool {
    if !private_output
        && base
            .build_recipes
            .as_ref()
            .is_some_and(|recipes| recipes.supports("source_image_v1"))
    {
        if base.applications.is_off() {
            return false;
        }
        base.build_recipes = None;
        base.free.slots = 0;
    }
    true
}

fn parse<T: serde::de::DeserializeOwned>(body: Value) -> Result<T, Error> {
    serde_json::from_value(body).map_err(|_| Error::Refused("MALFORMED"))
}

async fn review(
    conn: &mut sqlx::PgConnection,
    holder: &Holder,
    (base, offer): (&Claim, &ThreadOffer),
    answer: Response,
) -> Result<Response, Error> {
    if !offer.runner_only(base) || !offer.enabled() {
        return Ok(answer);
    }
    let owner = holder.owner(conn).await?;
    let idle = answer.status() == StatusCode::NO_CONTENT && !base.unclean;
    let tool = remote::tools::exchange(
        conn,
        owner,
        (&offer.missing_tools, offer.native_profile),
        idle,
    )
    .await?;
    Ok(match tool {
        Some(id) => refusals::json(
            StatusCode::OK,
            &serde_json::json!({"installReviewedTool":id}),
        ),
        None => answer,
    })
}

async fn offer_thread(
    conn: &mut sqlx::PgConnection,
    holder: &Holder,
    (base, offer): (&Claim, &ThreadOffer),
    at: chrono::DateTime<chrono::Utc>,
) -> Result<Option<(remote::Owner, Uuid, chrono::DateTime<chrono::Utc>)>, Error> {
    // Ordinary job heartbeats carry no thread switch. Only an explicit thread
    // advertisement can replace or withdraw the runner's independent lease.
    if offer.threads.is_none() {
        return Ok(None);
    }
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
    remote::replace_targets(
        conn,
        owner,
        (
            offered,
            offer.enabled(),
            &offer.thread_models,
            offer.lead_tools,
        ),
        at,
    )
    .await?;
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
