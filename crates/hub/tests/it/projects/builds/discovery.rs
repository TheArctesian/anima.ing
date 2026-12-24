//! H174: a model comparison of account discovery against the real Projects placement read,
//! offline (docs/research/hosting/h174-placement-discovery.md). The Hub runs on a disposable
//! database with synthetic enrolled machines. The comparison is a test model, not production
//! code: delete these tests when the tests of a real comparison land (follow-up T3).
//!
//! Assumptions of the model: each observation is synthetic and has the proposed `hub` and offer
//! `device` members, which v1 discovery does not return; no live writer changes the placement
//! between two reads, other than the test; one Hub and one account sign-in; the clock is fixed;
//! the v1 CLI projection is not on the path, because it removes `hub` and `device`; the account
//! is a fixed local sign-in name, so a different account behind the same sign-in is not seen
//! (gap G10).
mod builders;
mod comparison;
mod observation;
mod page;
mod rules;

use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use self::{
    comparison::{Binding, Evidence, Reads, Refusal, compare, recheck},
    observation::{ACCOUNT, HUB, X86_64, context, now, offer, page},
};
use super::super::github::{Repo, list};
use crate::{
    daemon::harness::{DOCKER_HOST, Daemons, PVE_01},
    hub::start,
    projects::{Kit, kit_at},
};

const PLACEMENT: &str = "query($project:ID!){projectBuildPlacement(project:$project){
    pinned{id name target privateCheckout} candidates{id name target privateCheckout}}}";
const PIN: &str = "mutation($project:ID!,$device:ID){
    setProjectBuildPin(project:$project,device:$device){pinned{id}}}";
const MOVE: &str = "mutation($project:ID!,$device:ID){
    setProjectWorkMachine(projectId:$project,deviceId:$device)}";
const OLLAMA: &str = "0190a000-0000-7000-8002-000000000003";

struct Fixture {
    kit: Kit,
    public: Value,
    repository: Value,
    private: Value,
}

impl Fixture {
    /// Two enrolled source builders and one enrolled machine that never offered a build.
    async fn new(pool: &PgPool) -> Self {
        let daemons = Daemons::new(pool).await;
        builders::announce(pool, &daemons, &[PVE_01, DOCKER_HOST]).await;
        daemons.token_for(OLLAMA).await;
        let kit = kit_at(pool, daemons.clock.clone()).await;
        let account = kit.connect().await;
        let mut public = Repo::new(41, "me/site");
        public.private = false;
        list(&kit.stub, &[public, Repo::new(42, "me/vault")]);
        kit.run(account).await;
        let (public, private) = (kit.project("site").await, kit.project("vault").await);
        assert_eq!(public["repositories"][0]["private"], false);
        assert_eq!(private["repositories"][0]["private"], true);
        Self {
            kit,
            public: public["id"].clone(),
            repository: public["repositories"][0]["id"].clone(),
            private: private["id"].clone(),
        }
    }

    async fn placement(&self, project: &Value) -> Value {
        let read = self.kit.post(PLACEMENT, json!({"project":project})).await;
        assert!(read["errors"].is_null(), "{read}");
        read["data"]["projectBuildPlacement"].clone()
    }
}

fn reads<'a>(placement: &'a Value, page: &'a Value) -> Reads<'a> {
    Reads { placement, page }
}

fn node(id: &str, name: &str) -> Value {
    json!({"id":id,"name":name,"target":X86_64,"privateCheckout":false})
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h174_owned_machines_rank_before_customer_capacity_with_every_field_bound(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let placement = fixture.placement(&fixture.public).await;
    let reported = json!([node(DOCKER_HOST, "docker-host"), node(PVE_01, "pve-01")]);
    assert_eq!(placement, json!({"pinned":null,"candidates":reported}));
    let mut cheap = offer("cheap", "byoc", Some(PVE_01));
    cheap["monthly_usd_cents"] = json!(100);
    let rack = offer("rack", "owned", Some(DOCKER_HOST));
    let offers = [
        cheap,
        offer("pool", "managed", None),
        rack.clone(),
        offer("loose", "owned", None),
        offer("elsewhere", "owned", Some(OLLAMA)),
    ];
    let (now, context) = (now(), context(&fixture.public));
    let observed = page(now, &offers);
    let compared = compare(now, &context, reads(&placement, &observed)).unwrap();
    let chosen: Vec<_> = compared
        .choices
        .iter()
        .map(|choice| {
            (
                choice.binding.offer["id"].clone(),
                choice.binding.device.as_str(),
            )
        })
        .collect();
    assert_eq!(
        chosen,
        [(json!("rack"), DOCKER_HOST), (json!("cheap"), PVE_01)]
    );
    let excluded = [
        ("loose".to_owned(), Refusal::MachineUnbound),
        ("elsewhere".to_owned(), Refusal::MachineNotCandidate),
        ("pool".to_owned(), Refusal::PurchaseRequired),
    ];
    assert_eq!(compared.excluded, excluded);
    assert!(!compared.can_order);
    let bound = Binding {
        project: context.project.clone(),
        account: ACCOUNT,
        hub: HUB.to_owned(),
        device: DOCKER_HOST.to_owned(),
        pinned: false,
        target: X86_64,
        offer: rack,
        offers: offers.to_vec(),
        revision: "r1".to_owned(),
        observed_at: now - 10,
        expires_at: now + 60,
    };
    assert_eq!(compared.choices[0].binding, bound);
    let evidence = [
        ("binding", Evidence::Checked),
        ("account", Evidence::Unknown),
        ("headroom", Evidence::Unknown),
        ("isolation", Evidence::Unknown),
        ("transfers", Evidence::Unknown),
        ("cost", Evidence::Deferred),
    ];
    assert_eq!(compared.choices[0].evidence, evidence);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h174_an_ambiguous_or_unbound_machine_or_hub_is_never_chosen(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let placement = fixture.placement(&fixture.public).await;
    let (now, context) = (now(), context(&fixture.public));
    let rack = offer("rack", "owned", Some(DOCKER_HOST));
    let twice = [rack.clone(), offer("rack-b", "owned", Some(DOCKER_HOST))];
    let compared = compare(now, &context, reads(&placement, &page(now, &twice))).unwrap();
    assert!(compared.choices.is_empty());
    let reasons: Vec<_> = compared.excluded.into_iter().map(|(_, why)| why).collect();
    assert_eq!(
        reasons,
        [Refusal::MachineAmbiguous, Refusal::MachineAmbiguous]
    );
    let duplicate = [rack.clone(), offer("rack", "owned", Some(PVE_01))];
    let compared = compare(now, &context, reads(&placement, &page(now, &duplicate))).unwrap();
    let reasons: Vec<_> = compared.excluded.into_iter().map(|(_, why)| why).collect();
    assert_eq!(reasons, [Refusal::OfferAmbiguous, Refusal::OfferAmbiguous]);
    let mut observed = page(now, &[rack]);
    observed.as_object_mut().unwrap().remove("hub");
    let unbound = compare(now, &context, reads(&placement, &observed)).err();
    assert_eq!(unbound, Some(Refusal::HubUnbound));
    observed["hub"] = json!("hub-b");
    let other = compare(now, &context, reads(&placement, &observed)).err();
    assert_eq!(other, Some(Refusal::HubMismatch));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h174_a_saved_choice_never_follows_a_moved_pin(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let pin = json!({"project":fixture.public,"device":DOCKER_HOST});
    let pinned = fixture.kit.post(PIN, pin).await;
    assert_eq!(
        pinned["data"]["setProjectBuildPin"]["pinned"]["id"],
        DOCKER_HOST
    );
    let (now, context) = (now(), context(&fixture.public));
    let offers = [
        offer("cheap", "byoc", Some(PVE_01)),
        offer("rack", "owned", Some(DOCKER_HOST)),
    ];
    let observed = page(now, &offers);
    let placement = fixture.placement(&fixture.public).await;
    let compared = compare(now, &context, reads(&placement, &observed)).unwrap();
    assert_eq!(
        compared.excluded,
        [("cheap".to_owned(), Refusal::PinMismatch)]
    );
    let saved = compared.choices[0].binding.clone();
    assert!(saved.pinned);
    let again = recheck(now, &saved, &context, reads(&placement, &observed));
    assert_eq!(again.map(|choice| choice.binding), Ok(saved.clone()));
    for (device, refusal) in [
        (PVE_01, Refusal::PinMoved),
        (OLLAMA, Refusal::PinUnconfirmed),
    ] {
        let moved = json!({"project":fixture.public,"device":device});
        let moved = fixture.kit.post(MOVE, moved).await;
        assert_eq!(moved["data"]["setProjectWorkMachine"], true, "{moved}");
        let placement = fixture.placement(&fixture.public).await;
        let checked = recheck(now, &saved, &context, reads(&placement, &observed));
        assert_eq!(checked.err(), Some(refusal));
    }
    let unpinned = fixture
        .kit
        .post(MOVE, json!({"project":fixture.public}))
        .await;
    assert_eq!(
        unpinned["data"]["setProjectWorkMachine"], true,
        "{unpinned}"
    );
    let placement = fixture.placement(&fixture.public).await;
    let checked = recheck(now, &saved, &context, reads(&placement, &observed));
    assert_eq!(checked.err(), Some(Refusal::PinMoved));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h174_private_source_and_agent_keys_stop_before_any_comparison(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let placement = fixture.placement(&fixture.private).await;
    let mut context = context(&fixture.private);
    context.private_source = true;
    let now = now();
    let valid = page(now, &[offer("rack", "owned", Some(DOCKER_HOST))]);
    for observed in [valid, json!({})] {
        let refused = compare(now, &context, reads(&placement, &observed)).err();
        assert_eq!(refused, Some(Refusal::PrivateSource));
    }
    let create = "mutation($input:ApiKeyInput!){createApiKey(input:$input){secret}}";
    let input = json!({"input":{"name":"h174 agent","scope":"WRITE","madeFor":"AGENT",
        "expiresAt":start() + TimeDelta::days(30)}});
    let made = fixture.kit.post(create, input).await;
    let key = made["data"]["createApiKey"]["secret"].as_str().unwrap();
    let queue = "mutation($input:SourceBuildInput!){queueSourceBuild(input:$input){id}}";
    let build = json!({"input":{"repository":fixture.repository,"commit":"ab".repeat(20),
        "target":X86_64}});
    for (query, variables) in [
        (PLACEMENT, json!({"project":fixture.public})),
        (PIN, json!({"project":fixture.public,"device":DOCKER_HOST})),
        (queue, build),
    ] {
        let refused = fixture.kit.hub.post(Some(key), query, variables).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["code"], "FORBIDDEN",
            "{refused}"
        );
    }
}
