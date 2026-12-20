//! File one claim per device with every locally held host and source attempt.

use std::{sync::Arc, time::Duration};

use chrono::Utc;
use daemon_core::wire::{
    Claim, DaemonToken, Free, PublicPort, Switch, WorkArchitecture, WorkKind, WorkOs, WorkType,
};
use serde_json::Value;

use crate::{
    hub::{HubClient, answer::Answer, work::ClaimMarks},
    source_work::{Error, Selection, SourceOffer},
};

use super::{Coordinator, HubTarget, credential, hosting::Hosting};

/// What the applications program answered for the members `publicPorts`,
/// `graphicsProcessors` and `applicationApplyCancelV1` of the claim (K10 Sections 4 and 6.4.6).
#[derive(Default)]
struct Answered {
    public: Option<Vec<PublicPort>>,
    graphics: Option<Switch>,
    /// The program can cancel an apply (K10 Section 6.4.6, version 0.13).
    cancel: bool,
}

/// Adds what the applications program offers, its answers and, when it is due, the adopted
/// list to the claim (K10 Sections 4 and 7).
async fn add_hosting(
    hosting: Option<&mut Hosting>,
    claim: &mut Claim,
    supported: &[WorkType],
    answered: Answered,
) {
    claim.public_ports = answered.public;
    if !supported.is_empty() {
        // Only beside `applications` `on`: the hub reads the member of any other claim as off.
        claim.graphics_processors = answered.graphics;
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
    let (offer, supported, answered) = tokio::join!(
        source_offer(source.as_deref()),
        host_available(hosting.as_deref()),
        host_answered(hosting.as_deref())
    );
    let Some(mut claim) = offer.as_ref().map(|offer| offer.claim.clone()).or_else(|| {
        // While paired, the claim goes at each poll with `publicPorts`, so a withdrawal reaches
        // the hub at the next poll (K10 Section 4, R-827).
        (!supported.is_empty() || answered.public.is_some())
            .then(|| empty_claim(target.device))
            .flatten()
    }) else {
        return Ok(());
    };
    add_source_holds(source.as_deref(), &mut claim)?;
    claim.holds.extend(host_holds);
    let cancel = answered.cancel;
    add_hosting(hosting.as_deref_mut(), &mut claim, &supported, answered).await;
    let hub = source
        .as_deref()
        .map_or_else(|| Ok(target.hub.clone()), |owner| owner.hub(&target.hub))?;
    let answer = submit_claim(&hub, &token, &claim, (&supported, cancel)).await;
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

/// The source attempts that this device holds; one that it holds turns the switch on.
fn add_source_holds(source: Option<&Coordinator>, claim: &mut Claim) -> Result<(), Error> {
    claim.holds = source
        .map(Coordinator::holds)
        .transpose()?
        .unwrap_or_default();
    if !claim.holds.is_empty() {
        claim.switch = Switch::On;
    }
    Ok(())
}

async fn submit_claim(
    hub: &HubClient,
    token: &DaemonToken,
    claim: &Claim,
    (supported, cancel): (&[WorkType], bool),
) -> Answer<Option<Value>> {
    let configuration_v1 = supported
        .iter()
        .any(|kind| matches!(kind, WorkType::ApplicationApply | WorkType::ApplicationBack));
    let marks = ClaimMarks {
        configuration_v1,
        cancel_v1: cancel && supported.contains(&WorkType::ApplicationApply),
    };
    hub.claim_work_with_configuration(token, claim, marks).await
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

/// The public ports are `Some` only when this daemon has a current pair with the applications
/// program: the claim then carries the consent at the machine, an empty list included. The
/// setting "Graphics processors" is what the program answered, or none (K10 Section 4).
async fn host_answered(hosting: Option<&Hosting>) -> Answered {
    let Some(hosting) = hosting else {
        return Answered::default();
    };
    let (public, graphics, cancel) = tokio::join!(
        hosting.public_ports(),
        hosting.graphics_processors(),
        hosting.cancels()
    );
    Answered {
        public: Some(public),
        graphics,
        cancel,
    }
}

fn empty_claim(device: uuid::Uuid) -> Option<Claim> {
    let architecture = match std::env::consts::ARCH {
        "x86_64" => WorkArchitecture::X86_64,
        "aarch64" => WorkArchitecture::Aarch64,
        _ => return None,
    };
    Some(Claim {
        build_recipes: None,
        device,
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
        graphics_processors: None,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn claim() -> Claim {
        empty_claim(uuid::Uuid::now_v7()).expect("a known architecture")
    }

    #[tokio::test]
    async fn k10_4_the_claim_carries_graphics_processors_only_as_the_program_answered() {
        for (graphics, member) in [
            (Some(Switch::On), Some("on")),
            (Some(Switch::Off), Some("off")),
            (None, None),
        ] {
            let mut sent = claim();
            let answered = Answered {
                public: Some(Vec::new()),
                graphics,
                cancel: true,
            };
            add_hosting(None, &mut sent, &[WorkType::ApplicationApply], answered).await;
            let body = serde_json::to_value(&sent).expect("a claim body");
            assert_eq!(
                body.get("graphicsProcessors").and_then(Value::as_str),
                member
            );
            assert_eq!(body["applications"], "on");
        }
    }

    #[tokio::test]
    async fn k10_4_a_claim_with_applications_off_carries_no_graphics_processors() {
        let mut sent = claim();
        let answered = Answered {
            public: Some(Vec::new()),
            graphics: Some(Switch::On),
            cancel: true,
        };
        add_hosting(None, &mut sent, &[], answered).await;
        let body = serde_json::to_value(&sent).expect("a claim body");
        assert_ne!(body.get("applications").and_then(Value::as_str), Some("on"));
        assert!(body.get("graphicsProcessors").is_none(), "{body}");
    }
}
