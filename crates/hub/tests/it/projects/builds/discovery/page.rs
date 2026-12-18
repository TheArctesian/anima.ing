//! The checks of one account discovery page in the H174 model: its form, its time, its Hub and
//! a reused revision. It is part of the test model of `comparison.rs`, not production code.

use serde_json::Value;

use super::comparison::{Binding, Context, Refusal};

/// The longest observation lifetime that the comparison accepts, in seconds.
const LIFETIME: u64 = 300;

/// The members of a page that passed the checks.
pub(super) struct Observation<'a> {
    pub hub: &'a str,
    pub revision: &'a str,
    pub observed_at: u64,
    pub expires_at: u64,
    pub offers: &'a [Value],
}

/// The form, the time and the Hub of one discovery page.
pub(super) fn observe<'a>(
    now: u64,
    context: &Context,
    page: &'a Value,
) -> Result<Observation<'a>, Refusal> {
    if page["can_order"] == true {
        return Err(Refusal::CanOrder);
    }
    if page["version"] != 1 || page["can_order"] != false {
        return Err(Refusal::Incomplete);
    }
    let reason = page["reason"].as_str().ok_or(Refusal::Incomplete)?;
    if reason != "observed" {
        return Err(Refusal::NotObserved(reason.to_owned()));
    }
    let (Some(revision), Some(observed_at), Some(expires_at), Some(offers)) = (
        page["revision"].as_str(),
        page["observed_at"].as_u64(),
        page["expires_at"].as_u64(),
        page["offers"].as_array(),
    ) else {
        return Err(Refusal::Incomplete);
    };
    fresh(now, observed_at, expires_at)?;
    let hub = page["hub"].as_str().ok_or(Refusal::HubUnbound)?;
    if hub != context.hub {
        return Err(Refusal::HubMismatch);
    }
    Ok(Observation {
        hub,
        revision,
        observed_at,
        expires_at,
        offers,
    })
}

fn fresh(now: u64, observed_at: u64, expires_at: u64) -> Result<(), Refusal> {
    if observed_at > now {
        Err(Refusal::FutureObservation)
    } else if expires_at <= now {
        Err(Refusal::Expired)
    } else if expires_at - observed_at > LIFETIME {
        Err(Refusal::LifetimeTooLong)
    } else {
        Ok(())
    }
}

/// A reused revision must return the same timestamps and the same offer, field for field.
pub(super) fn unchanged<'a>(
    saved: &Binding,
    observation: &Observation<'a>,
) -> Result<&'a Value, Refusal> {
    if observation.revision != saved.revision {
        return Err(Refusal::ChoiceStale);
    }
    let times = (observation.observed_at, observation.expires_at);
    if times != (saved.observed_at, saved.expires_at) {
        return Err(Refusal::RevisionReused);
    }
    let id = &saved.offer["id"];
    let same: Vec<_> = observation
        .offers
        .iter()
        .filter(|o| o["id"] == *id)
        .collect();
    match same[..] {
        [offer] if *offer == saved.offer => Ok(offer),
        [_, _, ..] => Err(Refusal::OfferAmbiguous),
        _ => Err(Refusal::RevisionReused),
    }
}
