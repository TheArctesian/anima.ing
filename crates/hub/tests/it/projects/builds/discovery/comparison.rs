//! A model of the H174 offline comparison, as the review record proposes it: one account
//! observation is bound to one node of the Projects placement read. It is not production code.
//! Nothing outside this test uses it, and it has no order, pin write, queue, scheduler or ledger.
//! Delete it when the tests of a real comparison land (follow-up T3 of the record).

use serde_json::Value;

use super::page::{Observation, observe, unchanged};

/// The reader and the workload. `account` names the local account sign-in, never an account ID,
/// so the model does not see a different account behind the same sign-in (gap G10 of the record).
#[derive(Clone)]
pub(super) struct Context {
    pub project: String,
    pub account: &'static str,
    pub hub: &'static str,
    pub target: &'static str,
    pub workload: &'static str,
    pub private_source: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    PrivateSource,
    WorkloadNotPermitted,
    BindingChanged,
    CanOrder,
    Incomplete,
    NotObserved(String),
    FutureObservation,
    Expired,
    LifetimeTooLong,
    HubUnbound,
    HubMismatch,
    ChoiceStale,
    RevisionReused,
    OfferAmbiguous,
    PurchaseRequired,
    StockUnavailable,
    StockUnknown,
    MachineUnbound,
    MachineAmbiguous,
    MachineNotCandidate,
    PinUnconfirmed,
    PinMismatch,
    PinMoved,
    TargetUnknown,
    TargetMismatch,
}

/// The two fresh reads that one comparison binds: the placement of the project and one account
/// discovery page.
#[derive(Clone, Copy)]
pub(super) struct Reads<'a> {
    pub placement: &'a Value,
    pub page: &'a Value,
}

/// Every value that a later recheck must find again unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Binding {
    pub project: String,
    pub account: &'static str,
    pub hub: String,
    pub device: String,
    pub pinned: bool,
    pub target: &'static str,
    pub offer: Value,
    /// Each offer of the observed page, in its order: a reused revision must return all of them.
    pub offers: Vec<Value>,
    pub revision: String,
    pub observed_at: u64,
    pub expires_at: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Evidence {
    /// The checks of the model passed. This is not a proof for a live account.
    Checked,
    Unknown,
    Deferred,
}

pub(super) struct Choice {
    pub binding: Binding,
    pub evidence: [(&'static str, Evidence); 6],
}

pub(super) struct Comparison {
    pub choices: Vec<Choice>,
    pub excluded: Vec<(String, Refusal)>,
    pub can_order: bool,
}

/// Owned machines first, then enrolled customer capacity. Each other offer keeps its reason.
pub(super) fn compare(now: u64, context: &Context, reads: Reads) -> Result<Comparison, Refusal> {
    admit(context)?;
    let Reads { placement, page } = reads;
    let observation = observe(now, context, page)?;
    confirm_pin(placement)?;
    let mut ranked: Vec<_> = observation
        .offers
        .iter()
        .map(|offer| {
            let id = offer["id"].as_str().unwrap_or_default().to_owned();
            (
                rank(offer),
                id,
                bind(context, &observation, placement, offer),
            )
        })
        .collect();
    ranked.sort_by_key(|(rank, ..)| *rank);
    let mut comparison = Comparison {
        choices: Vec::new(),
        excluded: Vec::new(),
        can_order: false,
    };
    for (_, id, outcome) in ranked {
        match outcome {
            Ok(binding) => comparison.choices.push(choice(binding)),
            Err(refusal) => comparison.excluded.push((id, refusal)),
        }
    }
    Ok(comparison)
}

/// The saved choice against a fresh read. A stale choice is refreshed by a new choice, never here.
pub(super) fn recheck(
    now: u64,
    saved: &Binding,
    context: &Context,
    reads: Reads,
) -> Result<Choice, Refusal> {
    admit(context)?;
    let reader = (saved.project.as_str(), saved.account, saved.hub.as_str());
    if reader != (context.project.as_str(), context.account, context.hub)
        || saved.target != context.target
    {
        return Err(Refusal::BindingChanged);
    }
    if saved.expires_at <= now {
        return Err(Refusal::ChoiceStale);
    }
    let Reads { placement, page } = reads;
    let observation = observe(now, context, page)?;
    let offer = unchanged(saved, &observation)?;
    confirm_pin(placement)?;
    let pin = placement["pinned"]["id"].as_str();
    if pin.map_or(saved.pinned, |pin| pin != saved.device) {
        return Err(Refusal::PinMoved);
    }
    bind(context, &observation, placement, offer).map(choice)
}

fn admit(context: &Context) -> Result<(), Refusal> {
    if context.private_source {
        Err(Refusal::PrivateSource)
    } else if context.workload != "build" {
        Err(Refusal::WorkloadNotPermitted)
    } else {
        Ok(())
    }
}

fn bind(
    context: &Context,
    observation: &Observation,
    placement: &Value,
    offer: &Value,
) -> Result<Binding, Refusal> {
    let count = |key: &str| {
        observation
            .offers
            .iter()
            .filter(|o| o[key] == offer[key])
            .count()
    };
    if offer["id"].as_str().is_none() || count("id") > 1 {
        return Err(Refusal::OfferAmbiguous);
    }
    usable(offer)?;
    let device = offer["device"].as_str().ok_or(Refusal::MachineUnbound)?;
    if count("device") > 1 {
        return Err(Refusal::MachineAmbiguous);
    }
    let node = node(placement, device)?;
    let pin = placement["pinned"]["id"].as_str();
    if pin.is_some_and(|pin| pin != device) {
        return Err(Refusal::PinMismatch);
    }
    fit(context, node, offer)?;
    Ok(Binding {
        project: context.project.clone(),
        account: context.account,
        hub: observation.hub.to_owned(),
        device: device.to_owned(),
        pinned: pin.is_some(),
        target: context.target,
        offer: offer.clone(),
        offers: observation.offers.to_vec(),
        revision: observation.revision.to_owned(),
        observed_at: observation.observed_at,
        expires_at: observation.expires_at,
    })
}

fn usable(offer: &Value) -> Result<(), Refusal> {
    match offer["model"].as_str() {
        Some("owned" | "byoc") => {}
        Some("managed") => return Err(Refusal::PurchaseRequired),
        _ => return Err(Refusal::Incomplete),
    }
    match offer["stock"].as_str() {
        Some("available") => {}
        Some("unavailable") => return Err(Refusal::StockUnavailable),
        _ => return Err(Refusal::StockUnknown),
    }
    let workloads = offer["workloads"].as_array();
    if workloads.is_some_and(|names| names.iter().any(|name| name == "build")) {
        Ok(())
    } else {
        Err(Refusal::WorkloadNotPermitted)
    }
}

fn node<'a>(placement: &'a Value, device: &str) -> Result<&'a Value, Refusal> {
    let nodes = placement["candidates"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    match nodes
        .iter()
        .filter(|node| node["id"] == device)
        .collect::<Vec<_>>()[..]
    {
        [node] => Ok(node),
        [] => Err(Refusal::MachineNotCandidate),
        _ => Err(Refusal::MachineAmbiguous),
    }
}

/// As A2p: a pin counts only when the same node, with its target, is among the candidates.
fn confirm_pin(placement: &Value) -> Result<(), Refusal> {
    let pinned = &placement["pinned"];
    let nodes = placement["candidates"].as_array();
    if pinned.is_null()
        || (!pinned["target"].is_null() && nodes.is_some_and(|nodes| nodes.contains(pinned)))
    {
        Ok(())
    } else {
        Err(Refusal::PinUnconfirmed)
    }
}

fn fit(context: &Context, node: &Value, offer: &Value) -> Result<(), Refusal> {
    let Some(target) = node["target"].as_str() else {
        return Err(Refusal::TargetUnknown);
    };
    let arch = match offer["arch"].as_str() {
        Some("x86_64" | "amd64") => "LINUX_X86_64",
        Some("aarch64" | "arm64") => "LINUX_AARCH64",
        _ => return Err(Refusal::TargetUnknown),
    };
    if target == context.target && arch == context.target {
        Ok(())
    } else {
        Err(Refusal::TargetMismatch)
    }
}

fn rank(offer: &Value) -> u8 {
    match offer["model"].as_str() {
        Some("owned") => 0,
        Some("byoc") => 1,
        _ => 2,
    }
}

fn choice(binding: Binding) -> Choice {
    Choice {
        binding,
        evidence: [
            ("binding", Evidence::Checked),
            ("account", Evidence::Unknown),
            ("headroom", Evidence::Unknown),
            ("isolation", Evidence::Unknown),
            ("transfers", Evidence::Unknown),
            ("cost", Evidence::Deferred),
        ],
    }
}
