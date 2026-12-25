//! File one claim per device with every locally held host and source attempt.

use std::{sync::Arc, time::Duration};

use chrono::Utc;
use daemon_core::wire::Switch;
use serde_json::Value;

use crate::{
    hub::{HubClient, answer::Answer},
    runtime::hosting::{
        Hosting,
        claim::{self, Offered},
    },
    source_work::{Error, Selection, SourceOffer},
};

use super::{Coordinator, HubTarget, credential};

pub(in crate::runtime) async fn poll(
    source: Option<&mut Coordinator>,
    target: &HubTarget,
    mut hosting: Option<&mut Hosting>,
) -> Result<(), Error> {
    let Some(credentials) = credential(target).await else {
        return Ok(());
    };
    if let Some(owner) = hosting.as_deref()
        && !owner.current().await
    {
        hosting = None;
    }
    let token = Arc::new(credentials.token);
    let host_holds = hosting
        .as_ref()
        .map_or_else(Vec::new, |hosting| hosting.holds());
    if let Some(hosting) = hosting.as_mut() {
        hosting.tick(target, &token);
    }
    let (offer, mut offered) = tokio::join!(
        source_offer(source.as_deref()),
        Offered::by(hosting.as_deref())
    );
    let Some(mut claim) = offer.as_ref().map(|offer| offer.claim.clone()).or_else(|| {
        offered
            .needs_claim()
            .then(|| claim::empty(target.device))
            .flatten()
    }) else {
        return Ok(());
    };
    claim.holds = source
        .as_deref()
        .map(Coordinator::holds)
        .transpose()?
        .unwrap_or_default();
    if !claim.holds.is_empty() {
        claim.switch = Switch::On;
    }
    claim.holds.extend(host_holds);
    offered.add_to(&mut claim, hosting.as_deref_mut()).await;
    let hub = source
        .as_deref()
        .map_or_else(|| Ok(target.hub.clone()), |owner| owner.hub(&target.hub))?;
    let answer = offered
        .submit((&hub, &token), &mut claim, hosting.as_deref_mut())
        .await;
    let Answer::Accepted(Some(item)) = answer else {
        return Ok(());
    };
    if item["kind"] == "host" {
        if let Some(hosting) = hosting.filter(|_| offered.covers(&item)) {
            hosting.submit(target, token, item);
        }
    } else if let (Some(owner), Some(offer)) = (source, offer) {
        select(owner, &hub, (&token, &item), &offer).await;
    }
    Ok(())
}

async fn source_offer(source: Option<&Coordinator>) -> Option<SourceOffer> {
    tokio::time::timeout(Duration::from_secs(3), source?.source_offer())
        .await
        .ok()?
        .ok()?
}

async fn select(
    owner: &mut Coordinator,
    hub: &HubClient,
    (token, item): (&daemon_core::wire::DaemonToken, &Value),
    offer: &SourceOffer,
) {
    if !owner.current().await {
        return;
    }
    match offer.select(item, Utc::now()) {
        Selection::Job(job) => {
            if owner.accept_claim(&job).is_err() {
                tracing::warn!("Could not persist the claimed source attempt.");
            }
        }
        Selection::Refused(report) => {
            if let Ok(body) = serde_json::to_value(report) {
                let _ = hub.report_work(token, &body).await;
            }
        }
        Selection::Drop => (),
    }
}
