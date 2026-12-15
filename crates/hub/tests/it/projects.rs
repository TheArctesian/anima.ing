//! Projects end to end: the real Projects intake fed by the sources engine from the loopback
//! GitHub stub, read and changed through GraphQL (XP-02; PRO-001 to PRO-004, PRO-006,
//! PRJ-016, SRC-012, EXT-002).

mod accounts;
mod browse;
mod builds;
pub mod forge;
mod github;
#[cfg(all(unix, debug_assertions, feature = "disposable-a2s"))]
pub(crate) use github::{Repo, list};
mod groups;
mod guard;
mod import;
mod leave_out;
mod oversize;
mod preview;
mod resources;

use std::sync::Arc;

use anima_hub::{
    clock::{Clock, FixedClock},
    engine::sources::{self, Outcome, Reach, Registry, Scheduling, Transport, Trigger},
    fleet::{events::Bus, targets::AddressPolicy},
    ids::SourceAccountId,
    schema::Dependencies,
    work::projects,
};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{
    hub::{Hub, dependencies, set_operator, start, test_vault},
    sources::{CONNECT, TEST_KEY, input, set_projects, stub::Stub},
};

/// Every field of a project the client and the command line read.
pub const PROJECT: &str = "id slug name subjectKey syncedAt \
    repositories { id fullName url defaultBranch private archived fork description pushedAt leftOut gone } \
    resources { id kind state evidence { sign path } foundAt confirmedAt } group { id name }";

pub struct Kit {
    pub pool: PgPool,
    pub hub: Hub,
    pub token: String,
    pub stub: Stub,
    reach: Reach,
}

impl Kit {
    /// The parts of a live read of the loopback GitHub, with `clock`.
    pub fn scheduling(&self, clock: Arc<dyn Clock>) -> Scheduling {
        Scheduling::new(
            (self.pool.clone(), self.hub.bus.clone(), clock),
            test_vault(),
            self.reach.clone(),
        )
    }

    pub async fn run(&self, id: SourceAccountId) -> Option<Outcome> {
        let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
        let scheduling = Scheduling::new(
            (self.pool.clone(), Bus::new(16), clock),
            test_vault(),
            self.reach.clone(),
        );
        sources::run(&scheduling, id, Trigger::Manual)
            .await
            .unwrap()
    }

    /// Connects the test App with Projects off, so no run starts on its own, then sets Projects on.
    pub async fn connect(&self) -> SourceAccountId {
        self.connect_installation("77").await
    }

    /// As [`Kit::connect`]; a second installation is a second account with the same repositories.
    pub async fn connect_installation(&self, installation: &str) -> SourceAccountId {
        let mut variables = input(&TEST_KEY);
        variables["input"]["installationId"] = json!(installation);
        let response = self.hub.post(Some(&self.token), CONNECT, variables).await;
        let id = response["data"]["connectGithubApp"]["id"]
            .as_str()
            .unwrap_or_else(|| panic!("connect failed: {response}"))
            .parse()
            .unwrap();
        set_projects(&self.pool, true).await;
        id
    }

    pub async fn post(&self, query: &str, variables: Value) -> Value {
        self.hub.post(Some(&self.token), query, variables).await
    }

    pub async fn projects(&self, left_out: bool) -> Vec<Value> {
        let query = format!(
            "query($leftOut: Boolean) {{ projects(leftOut: $leftOut, first: 200) \
             {{ edges {{ node {{ {PROJECT} }} }} pageInfo {{ hasNextPage }} }} }}"
        );
        let response = self.post(&query, json!({ "leftOut": left_out })).await;
        let edges = response["data"]["projects"]["edges"]
            .as_array()
            .unwrap_or_else(|| panic!("no projects: {response}"));
        edges.iter().map(|edge| edge["node"].clone()).collect()
    }

    pub async fn project(&self, slug: &str) -> Value {
        let query = format!("query($slug: String!) {{ project(slug: $slug) {{ {PROJECT} }} }}");
        let response = self.post(&query, json!({ "slug": slug })).await;
        assert!(response["errors"].is_null(), "{response}");
        response["data"]["project"].clone()
    }

    pub async fn leave_out(&self, repository: &str, left_out: bool) -> Value {
        let field = if left_out {
            "leaveOutRepository"
        } else {
            "restoreRepository"
        };
        let query = format!("mutation($id: ID!) {{ {field}(id: $id) {{ {PROJECT} }} }}");
        self.post(&query, json!({ "id": repository })).await
    }
}

pub async fn kit(pool: &PgPool) -> Kit {
    kit_at(pool, Arc::new(FixedClock(start()))).await
}

/// As [`kit`], with the hub reading `clock`; a sync the test runs still reads `start()`.
pub async fn kit_at(pool: &PgPool, clock: Arc<dyn Clock>) -> Kit {
    kit_with(pool, clock, AddressPolicy::default().allowing_loopback()).await
}

/// As [`kit_at`], with the address policy of the hub `policy`. The stub of the API is an
/// address, so the policy decides only where an asset may go.
pub async fn kit_with(pool: &PgPool, clock: Arc<dyn Clock>, policy: AddressPolicy) -> Kit {
    let stub = Stub::start(pool).await;
    let transport = Transport::to_stub(stub.base.clone(), policy).unwrap();
    set_operator(pool).await;
    let registry = Registry::new(vec![provider_github::DECLARATION], vec![projects::intake()]);
    let reach = Reach::new(registry, transport);
    let parts = Dependencies {
        sources: reach.clone(),
        ..dependencies(pool, clock, Bus::new(16))
    };
    let hub = Hub::serving(pool, parts);
    let token = hub.token().await;
    Kit {
        pool: pool.clone(),
        hub,
        token,
        stub,
        reach,
    }
}

pub fn by_slug<'a>(projects: &'a [Value], slug: &str) -> &'a Value {
    projects
        .iter()
        .find(|project| project["slug"] == slug)
        .unwrap_or_else(|| panic!("no project {slug}: {projects:?}"))
}

pub fn slugs(projects: &[Value]) -> Vec<String> {
    projects
        .iter()
        .map(|project| project["slug"].as_str().unwrap().to_owned())
        .collect()
}
