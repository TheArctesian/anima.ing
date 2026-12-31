//! A replacement of a route that fails (R-816 point 3, task H114; findings F1, F6 and F7 of the
//! record).
//!
//! Today the only replacement is a removal and a new route (SF-233), and a new route that a rule
//! refuses leaves the name with nothing.

use std::net::SocketAddr;

use anima_hub::{
    ids::DeviceId,
    work::routes::{self, Error, NewRoute, Waits, kinds::Access},
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{DOCKER_HOST, PHOTOS, add, now, route, serve_all, serving, web};
use crate::hub::test_vault;

const NAME: &str = "photos.example.com";

fn photos(device: &str, access: Access, port: i64) -> NewRoute {
    route(NAME, (PHOTOS, device), web(access, port))
}

fn photos_target() -> (DeviceId, SocketAddr, routes::kinds::Kind) {
    let device = DOCKER_HOST.parse().unwrap();
    (
        device,
        "10.10.0.21:3000".parse().unwrap(),
        routes::kinds::Kind::Web,
    )
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h183_a_removal_then_a_refused_route_leaves_the_name_with_nothing(pool: PgPool) {
    let vault = test_vault();
    let old = add(&pool, &photos(DOCKER_HOST, Access::Public, 3000))
        .await
        .unwrap();
    serve_all(&pool, &vault, true).await;
    let before = serving(&pool, &vault).await;
    assert_eq!(before.names.len(), 1);
    assert_eq!(before.targets, [Some(photos_target())]);

    let mut conn = pool.acquire().await.unwrap();
    routes::remove(&mut conn, old.id).await.unwrap();
    let refused = add(&pool, &photos(DOCKER_HOST, Access::Public, 5432)).await;
    assert!(matches!(refused, Err(Error::Target(_))), "{refused:?}");
    let unknown = add(
        &pool,
        &photos(&Uuid::nil().to_string(), Access::Public, 3000),
    )
    .await;
    assert!(matches!(unknown, Err(Error::NoDevice)), "{unknown:?}");
    let after = serving(&pool, &vault).await;
    assert!(after.routes.is_empty() && after.names.is_empty() && after.targets.is_empty());

    let again = add(&pool, &photos(DOCKER_HOST, Access::Public, 3000))
        .await
        .unwrap();
    assert_ne!(again.id, old.id);
    assert_ne!(
        again.token, old.token,
        "a new token: the proof record changes"
    );
    assert_eq!(again.waits(now()), Some(Waits::Proof));
    assert!(again.certificate.is_none() && !again.machine_consent);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h183_each_proof_read_advances_the_proof_generation(pool: PgPool) {
    let vault = test_vault();
    add(&pool, &photos(DOCKER_HOST, Access::Public, 3000))
        .await
        .unwrap();
    serve_all(&pool, &vault, true).await;
    let generation = |pool: PgPool| async move {
        sqlx::query_scalar::<_, i64>("select proof_generation from routes.route")
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let first = generation(pool.clone()).await;
    serve_all(&pool, &vault, true).await;
    assert!(generation(pool).await > first);
}
