//! The observation rules of H174 that do not depend on the Hub. The placement has the form that
//! the disposable Hub tests read from `projectBuildPlacement`.

use serde_json::{Value, json};

use super::{
    DOCKER_HOST, PVE_01,
    comparison::{Binding, Choice, Context, Refusal, compare, recheck},
    node,
    observation::{context, now, offer, page},
    reads,
};

const PROJECT: &str = "0190a000-0000-7000-8009-000000000001";

/// One change of a synthetic discovery page.
type Change = fn(&mut Value);

fn placement() -> Value {
    json!({"pinned":null,"candidates":[node(DOCKER_HOST, "docker-host"), node(PVE_01, "pve-01")]})
}

fn rack() -> Value {
    offer("rack", "owned", Some(DOCKER_HOST))
}

fn reader() -> Context {
    context(&json!(PROJECT))
}

fn first(now: u64, context: &Context, observed: &Value) -> Result<Binding, Refusal> {
    let placement = placement();
    let mut compared = compare(now, context, reads(&placement, observed))?;
    match compared.excluded.pop() {
        Some((_, refusal)) => Err(refusal),
        None => Ok(compared.choices.remove(0).binding),
    }
}

fn again(
    now: u64,
    saved: &Binding,
    context: &Context,
    observed: &Value,
) -> Result<Choice, Refusal> {
    let placement = placement();
    recheck(now, saved, context, reads(&placement, observed))
}

fn offers(page: &mut Value) -> &mut Vec<Value> {
    page["offers"].as_array_mut().unwrap()
}

#[test]
fn h174_future_expired_and_long_lived_observations_are_refused() {
    let now = now();
    let timed = |observed_at: u64, expires_at: u64| {
        let mut observed = page(now, &[rack()]);
        observed["observed_at"] = json!(observed_at);
        observed["expires_at"] = json!(expires_at);
        first(now, &reader(), &observed).err()
    };
    assert_eq!(timed(now + 1, now + 60), Some(Refusal::FutureObservation));
    assert_eq!(timed(now - 60, now), Some(Refusal::Expired));
    assert_eq!(timed(now - 1, now + 300), Some(Refusal::LifetimeTooLong));
    assert_eq!(timed(now - 1, now + 299), None);
    assert_eq!(timed(now, now + 300), None);
}

#[test]
fn h174_a_reused_revision_with_any_changed_field_or_timestamp_is_refused() {
    let (now, context) = (now(), reader());
    let observed = page(now, &[rack(), offer("spare", "owned", Some(PVE_01))]);
    let saved = first(now, &context, &observed).unwrap();
    let same = again(now, &saved, &context, &observed);
    assert_eq!(same.map(|choice| choice.binding), Ok(saved.clone()));
    let changed = |change: &dyn Fn(&mut Value)| {
        let mut observed = observed.clone();
        change(&mut observed);
        again(now, &saved, &context, &observed).err()
    };
    for key in rack()
        .as_object()
        .unwrap()
        .keys()
        .filter(|key| *key != "id")
    {
        let change = |page: &mut Value| page["offers"][0][key] = json!("substituted");
        assert_eq!(changed(&change), Some(Refusal::RevisionReused), "{key}");
    }
    for time in ["observed_at", "expires_at"] {
        let change = |page: &mut Value| page[time] = json!(page[time].as_u64().unwrap() - 1);
        assert_eq!(changed(&change), Some(Refusal::RevisionReused), "{time}");
    }
    let pages: [(&str, Change); 7] = [
        ("extra", |page| page["offers"][0]["zone"] = json!("b")),
        ("swapped", |page| page["offers"][0]["id"] = json!("rack-b")),
        ("other", |page| page["offers"][1]["stock"] = json!("gone")),
        ("twin", |page| page["offers"][1]["id"] = json!("rack")),
        ("added", |page| offers(page).push(json!({}))),
        ("removed", |page| offers(page).truncate(1)),
        ("moved", |page| offers(page).reverse()),
    ];
    for (name, change) in pages {
        assert_eq!(changed(&change), Some(Refusal::RevisionReused), "{name}");
    }
}

#[test]
fn h174_a_stale_choice_is_refreshed_and_chosen_again_before_comparison() {
    let (now, context) = (now(), reader());
    let saved = first(now, &context, &page(now, &[rack()])).unwrap();
    let later = now + 61;
    let mut refreshed = page(later, &[offer("rack", "owned", Some(PVE_01))]);
    refreshed["revision"] = json!("r2");
    let stale = again(later, &saved, &context, &refreshed);
    assert_eq!(stale.err(), Some(Refusal::ChoiceStale));
    let mut revised = page(now, &[rack()]);
    revised["revision"] = json!("r2");
    let unexpired = again(now, &saved, &context, &revised);
    assert_eq!(unexpired.err(), Some(Refusal::ChoiceStale));
    let chosen = first(later, &context, &refreshed).unwrap();
    let new = (
        chosen.device.as_str(),
        chosen.revision.as_str(),
        chosen.observed_at,
    );
    assert_eq!(new, (PVE_01, "r2", later - 10));
    // Only a new local sign-in name is seen: a different account behind the same sign-in is
    // not (gap G10 of the record).
    let mut other = reader();
    other.account = "account-sign-in-b";
    let moved = again(now, &saved, &other, &page(now, &[rack()]));
    assert_eq!(moved.err(), Some(Refusal::BindingChanged));
}

#[test]
fn h174_stock_workload_target_and_order_authority_grant_nothing() {
    let now = now();
    let offered = |change: &dyn Fn(&mut Value)| {
        let mut offer = rack();
        change(&mut offer);
        first(now, &reader(), &page(now, &[offer])).err()
    };
    let unavailable = |offer: &mut Value| offer["stock"] = json!("unavailable");
    assert_eq!(offered(&unavailable), Some(Refusal::StockUnavailable));
    let unknown = |offer: &mut Value| offer["stock"] = json!("unknown");
    assert_eq!(offered(&unknown), Some(Refusal::StockUnknown));
    let vpn = |offer: &mut Value| offer["workloads"] = json!(["vpn"]);
    assert_eq!(offered(&vpn), Some(Refusal::WorkloadNotPermitted));
    let arm = |offer: &mut Value| offer["arch"] = json!("arm64");
    assert_eq!(offered(&arm), Some(Refusal::TargetMismatch));
    let mut review = reader();
    review.workload = "vpn";
    let observed = page(now, &[rack()]);
    assert_eq!(
        first(now, &review, &observed).err(),
        Some(Refusal::WorkloadNotPermitted)
    );
    let mut reviewed = observed.clone();
    reviewed["vpn_review"] = json!({"selection":{"offer":"rack","revision":"r1","workload":"vpn"}});
    assert_eq!(
        first(now, &reader(), &reviewed),
        first(now, &reader(), &observed)
    );
    let paged = |key: &str, value: Value| {
        let mut observed = observed.clone();
        observed[key] = value;
        first(now, &reader(), &observed).err()
    };
    assert_eq!(paged("can_order", json!(true)), Some(Refusal::CanOrder));
    let missing = Some(Refusal::NotObserved("no_match".to_owned()));
    assert_eq!(paged("reason", json!("no_match")), missing);
    assert_eq!(paged("revision", Value::Null), Some(Refusal::Incomplete));
    assert_eq!(paged("version", json!(2)), Some(Refusal::Incomplete));
    let unknown_target = json!({"pinned":null,"candidates":[{"id":DOCKER_HOST,"name":"docker-host",
        "target":null,"privateCheckout":false}]});
    let compared = compare(now, &reader(), reads(&unknown_target, &observed)).unwrap();
    assert_eq!(
        compared.excluded,
        [("rack".to_owned(), Refusal::TargetUnknown)]
    );
}
