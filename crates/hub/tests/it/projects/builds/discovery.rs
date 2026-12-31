//! H174: the placement read of a project and its pin, on a disposable database with synthetic
//! enrolled machines (docs/research/hosting/h174-placement-discovery.md).
mod builders;

use serde_json::{Value, json};
use sqlx::PgPool;

use super::super::github::{Repo, list};
use crate::{
    daemon::harness::{DOCKER_HOST, Daemons, PVE_01},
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
        }
    }

    async fn placement(&self, project: &Value) -> Value {
        let read = self.kit.post(PLACEMENT, json!({"project":project})).await;
        assert!(read["errors"].is_null(), "{read}");
        read["data"]["projectBuildPlacement"].clone()
    }
}

fn node(id: &str, name: &str) -> Value {
    json!({"id":id,"name":name,"target":"LINUX_X86_64","privateCheckout":false})
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h174_the_placement_lists_each_source_builder_by_name_with_no_pin(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let placement = fixture.placement(&fixture.public).await;
    let reported = json!([node(DOCKER_HOST, "docker-host"), node(PVE_01, "pve-01")]);
    assert_eq!(placement, json!({"pinned":null,"candidates":reported}));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h174_the_placement_follows_each_move_of_the_pin(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let pin = json!({"project":fixture.public,"device":DOCKER_HOST});
    let pinned = fixture.kit.post(PIN, pin).await;
    assert_eq!(
        pinned["data"]["setProjectBuildPin"]["pinned"]["id"],
        DOCKER_HOST
    );
    for device in [PVE_01, OLLAMA] {
        let moved = json!({"project":fixture.public,"device":device});
        let moved = fixture.kit.post(MOVE, moved).await;
        assert_eq!(moved["data"]["setProjectWorkMachine"], true, "{moved}");
        let placement = fixture.placement(&fixture.public).await;
        assert_eq!(placement["pinned"]["id"], device, "{placement}");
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
    assert!(placement["pinned"].is_null(), "{placement}");
}
