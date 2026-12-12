//! File one claim per device with every locally held host and source attempt.

use std::{sync::Arc, time::Duration};

use chrono::Utc;
use daemon_core::wire::{
    Claim, DaemonToken, Free, PublicPort, Switch, WorkArchitecture, WorkKind, WorkOs, WorkType,
};
use serde_json::Value;

use crate::{
    hub::{HubClient, answer::Answer},
    source_work::{Error, Selection, SourceOffer},
};

use super::{Coordinator, HubTarget, credential, hosting::Hosting};

/// Adds what the applications program offers, its public ports and, when it is due, the
/// adopted list to the claim (K10 Sections 4 and 7).
async fn add_hosting(
    hosting: Option<&mut Hosting>,
    claim: &mut Claim,
    supported: &[WorkType],
    public: Option<Vec<PublicPort>>,
) {
    claim.public_ports = public;
    if !supported.is_empty() {
        claim.applications = Switch::On;
        claim.types.extend(supported);
        claim.kinds.push(WorkKind::Host);
    }
    add_adopted(hosting, claim, supported).await;
}

pub(super) async fn poll(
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
    let (offer, supported, public) = tokio::join!(
        source_offer(source.as_deref()),
        host_available(hosting.as_deref()),
        host_public(hosting.as_deref())
    );
    let Some(mut claim) = offer.as_ref().map(|offer| offer.claim.clone()).or_else(|| {
        // While paired, the claim goes at each poll with `publicPorts`, so a withdrawal reaches
        // the hub at the next poll (K10 Section 4, R-827).
        (!supported.is_empty() || public.is_some())
            .then(|| empty_claim(target))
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
    add_hosting(hosting.as_deref_mut(), &mut claim, &supported, public).await;
    let hub = source
        .as_deref()
        .map_or_else(|| Ok(target.hub.clone()), |owner| owner.hub(&target.hub))?;
    let answer = submit_claim(&hub, &token, &claim, &supported).await;
    if let (Some(hosting), Some(list)) = (hosting.as_mut(), claim.adopted.take()) {
        hosting.adopted_answered(list, &answer);
    }
    let Answer::Accepted(Some(item)) = answer else {
        return Ok(());
    };
    if item["kind"] == "host" {
        let kind = item["type"].as_str().and_then(WorkType::parse);
        if let Some(hosting) =
            hosting.filter(|_| kind.is_some_and(|kind| supported.contains(&kind)))
        {
            hosting.submit(target, token, item);
        }
    } else if let (Some(owner), Some(offer)) = (source, offer) {
        select(owner, &hub, (&token, &item), &offer).await;
    }
    Ok(())
}

async fn submit_claim(
    hub: &HubClient,
    token: &DaemonToken,
    claim: &Claim,
    supported: &[WorkType],
) -> Answer<Option<Value>> {
    let configuration = supported
        .iter()
        .any(|kind| matches!(kind, WorkType::ApplicationApply | WorkType::ApplicationBack));
    hub.claim_work_with_configuration(token, claim, configuration)
        .await
}

/// Add the adopted list to the claim when it is due (K10 Sections 4 and 7).
async fn add_adopted(hosting: Option<&mut Hosting>, claim: &mut Claim, supported: &[WorkType]) {
    let Some(hosting) = hosting else { return };
    if supported.is_empty() {
        hosting.adopted_off();
    } else {
        claim.adopted = hosting.adopted_due().await;
    }
}

async fn source_offer(source: Option<&Coordinator>) -> Option<SourceOffer> {
    tokio::time::timeout(Duration::from_secs(3), source?.source_offer())
        .await
        .ok()?
        .ok()?
}

async fn host_available(hosting: Option<&Hosting>) -> Vec<WorkType> {
    match hosting {
        Some(hosting) => hosting.available().await,
        None => Vec::new(),
    }
}

/// `Some` only when this daemon has a current pair with the applications program: the claim
/// then carries the consent at the machine, an empty list included (K10 Section 4).
async fn host_public(hosting: Option<&Hosting>) -> Option<Vec<PublicPort>> {
    Some(hosting?.public_ports().await)
}

fn empty_claim(target: &HubTarget) -> Option<Claim> {
    let architecture = match std::env::consts::ARCH {
        "x86_64" => WorkArchitecture::X86_64,
        "aarch64" => WorkArchitecture::Aarch64,
        _ => return None,
    };
    Some(Claim {
        build_recipes: None,
        device: target.device,
        switch: Switch::Off,
        applications: Switch::Off,
        types: Vec::new(),
        kinds: Vec::new(),
        os: WorkOs::Linux,
        architecture,
        free: Free {
            slots: 0,
            memory_bytes: 0,
            disk_bytes: 0,
        },
        holds: Vec::new(),
        unclean: false,
        public_ports: None,
        adopted: None,
    })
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
