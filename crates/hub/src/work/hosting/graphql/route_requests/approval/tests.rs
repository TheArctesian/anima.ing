use std::collections::BTreeSet;

use sqlx::PgPool;

use super::{
    super::{Intent, observation::PortObservation},
    add_pending,
};
use crate::{
    fleet::{devices, targets::AddressPolicy},
    work::routes::{self, Settings, Waits, kinds::StreamRules, names::NameRules, proof::ProofRule},
};

fn settings() -> Settings {
    let hub = "hub.example.com".to_owned();
    Settings {
        names: NameRules {
            hub: hub.clone(),
            cookie_domains: vec![],
        },
        proof: ProofRule::Token { hub },
        policy: AddressPolicy::default(),
        hub_listeners: vec![],
        streams: StreamRules {
            hosted: false,
            ports: None,
            hub_ports: vec![],
        },
    }
}

async fn intent(pool: &PgPool) -> Intent {
    let device = "0190a000-0000-7000-8002-000000000002".parse().unwrap();
    let machine = devices::get(pool, device).await.unwrap();
    Intent {
        name: "photos.apps.example.net".to_owned(),
        application: "0190a000-0000-7000-8009-000000000001".parse().unwrap(),
        device,
        device_name: machine.name,
        device_revision: machine.updated_at,
        port: 3000,
        same_site: false,
        observation: PortObservation {
            container_id: "a".repeat(64),
            bindings: BTreeSet::from(["0.0.0.0".parse().unwrap()]),
            target_ip: "10.10.0.21".parse().unwrap(),
        },
    }
}

async fn bind(pool: &PgPool, intent: &Intent) {
    sqlx::query(
        "insert into jobs.application_machines (application_id, device_id) values ($1, $2)",
    )
    .bind(intent.application)
    .bind(intent.device)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn h109_pending_private_route_still_requires_trusted_record_after_proof(pool: PgPool) {
    let intent = intent(&pool).await;
    bind(&pool, &intent).await;
    let now = intent.device_revision;
    let mut tx = pool.begin().await.unwrap();
    let route = add_pending(
        (&pool, &settings()),
        &mut tx,
        (&intent, &intent.observation),
        now,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(route.waits(now), Some(Waits::Proof));
    assert!(!route.application_recorded);
    assert!(!route.machine_consent);
    assert!(route.certificate.is_none());

    // Synthetic ownership evidence. The handoff never runs a proof lookup.
    sqlx::query("update routes.route set proof = 'proven' where id = $1")
        .bind(route.id)
        .execute(&pool)
        .await
        .unwrap();
    let proven = routes::get(&pool, route.id).await.unwrap();
    assert_eq!(proven.waits(now), Some(Waits::ApplicationRecord));
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn h109_changed_binding_and_pinned_address_fail_without_a_route(pool: PgPool) {
    let mut intent = intent(&pool).await;
    let now = intent.device_revision;
    let mut tx = pool.begin().await.unwrap();
    let missing = add_pending(
        (&pool, &settings()),
        &mut tx,
        (&intent, &intent.observation),
        now,
    )
    .await;
    assert!(missing.is_err());
    tx.rollback().await.unwrap();
    bind(&pool, &intent).await;

    intent.observation.target_ip = "10.10.0.22".parse().unwrap();
    let mut tx = pool.begin().await.unwrap();
    let drift = add_pending(
        (&pool, &settings()),
        &mut tx,
        (&intent, &intent.observation),
        now,
    )
    .await;
    assert!(drift.is_err());
    tx.rollback().await.unwrap();
    assert_eq!(
        routes::list(&pool, None).await.unwrap(),
        [] as [routes::Route; 0]
    );
}
