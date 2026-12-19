//! A replacement of a route that fails (R-816 point 3, task H114; findings F1 and F5 of the
//! record).
//!
//! The first test is production code. Today the only replacement is a removal and a new route
//! (SF-233), and a new route that a rule refuses leaves the name with nothing.
//!
//! The other tests are a MODEL of the proposed H114 check, not production code. The model
//! [`rehearse`] locks the reviewed route, compares its binding with the review, then runs the
//! real `routes::remove` and `routes::add` in one transaction and always rolls it back. Its
//! assumptions: (1) the review pins the route ID and the fields of its binding, and a read of
//! the proof is not a change of the binding; (2) the candidate meets the rules of `routes::add`
//! of today, as if the old binding had gone; (3) a candidate that passes is only a candidate: the
//! swap is a later step that the model does not make, and nothing serves the candidate before its
//! own proof, consent, record and certificate; (4) one transaction holds the lock and the check.
//! Delete the model and its tests when the tests of the real H114 replacement (T1 of the record)
//! land.

use std::net::SocketAddr;

use anima_hub::{
    ids::DeviceId,
    work::routes::{self, Error, NewRoute, Route, Waits, kinds::Access},
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    BLOG, DOCKER_HOST, OLLAMA, PHOTOS, add, now, route, serve_all, serving, settings, stream, web,
};
use crate::hub::test_vault;

const NAME: &str = "photos.example.com";

/// Why the model refuses a replacement.
#[derive(Debug)]
enum Refused {
    /// The route is gone or its binding is not the one that was reviewed.
    Stale,
    /// A rule of a new route refused the candidate.
    Rule(Error),
}

/// The fields of a route that a review pins: the name, the kind, the access and the target.
fn binding(route: &Route) -> impl PartialEq + use<> {
    (
        route.name.to_string(),
        (route.kind, route.access, route.application, route.device),
        (route.port, route.listen_port, route.address),
        (route.protocol.clone(), route.redirect_to.clone()),
    )
}

/// MODEL: checks `candidate` in place of the reviewed route `old`, and keeps nothing.
async fn rehearse(pool: &PgPool, old: &Route, candidate: &NewRoute) -> Result<Route, Refused> {
    let mut tx = pool.begin().await.unwrap();
    let locked: Option<Uuid> =
        sqlx::query_scalar("select id from routes.route where id = $1 for update")
            .bind(old.id)
            .fetch_optional(&mut *tx)
            .await
            .unwrap();
    let current = match locked {
        Some(_) => Some(routes::get(pool, old.id).await.unwrap()),
        None => None,
    };
    if current.is_none_or(|current| binding(&current) != binding(old)) {
        return Err(Refused::Stale);
    }
    routes::remove(&mut tx, old.id).await.unwrap();
    let checked = routes::add((pool, &settings()), &mut tx, candidate, now()).await;
    tx.rollback().await.unwrap();
    checked.map(|added| added.route).map_err(Refused::Rule)
}

fn photos(device: &str, access: Access, port: i64) -> NewRoute {
    route(NAME, (PHOTOS, device), web(access, port))
}

/// One candidate that a rule refuses: the case, the candidate and the refusal it expects.
type RefusedCase = (&'static str, NewRoute, fn(&Error) -> bool);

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
async fn h183_a_refused_replacement_keeps_the_old_binding_and_what_serves(pool: PgPool) {
    let vault = test_vault();
    let old = add(&pool, &photos(DOCKER_HOST, Access::Public, 3000))
        .await
        .unwrap();
    let files = route(
        "files.example.com",
        (PHOTOS, DOCKER_HOST),
        stream(20_100, 6000),
    );
    add(&pool, &files).await.unwrap();
    let blog = route(
        "blog.example.com",
        (BLOG, OLLAMA),
        web(Access::Public, 8080),
    );
    add(&pool, &blog).await.unwrap();
    serve_all(&pool, &vault, true).await;
    let reviewed = routes::get(&pool, old.id).await.unwrap();
    assert_eq!(reviewed.waits(now()), None);
    let before = serving(&pool, &vault).await;
    assert_eq!((before.names.len(), before.streams.len()), (2, 1));

    let other_device = Uuid::now_v7().to_string();
    let refused: [RefusedCase; 6] = [
        (
            "a public service port",
            photos(DOCKER_HOST, Access::Public, 5432),
            |error| matches!(error, Error::Target(_)),
        ),
        (
            "a session port",
            photos(DOCKER_HOST, Access::Private, 22),
            |error| matches!(error, Error::Target(_)),
        ),
        (
            "no such device",
            photos(&other_device, Access::Public, 3000),
            |error| matches!(error, Error::NoDevice),
        ),
        (
            "a second machine",
            photos(OLLAMA, Access::Public, 3000),
            |error| matches!(error, Error::OtherTarget),
        ),
        (
            "a name of another application",
            route(
                "blog.example.com",
                (PHOTOS, DOCKER_HOST),
                web(Access::Public, 3000),
            ),
            |error| matches!(error, Error::NameTaken),
        ),
        (
            "the name of the hub",
            route(
                "hub.anima.ing",
                (PHOTOS, DOCKER_HOST),
                web(Access::Public, 3000),
            ),
            |error| matches!(error, Error::Name(_)),
        ),
    ];
    for (case, candidate, expected) in refused {
        let result = rehearse(&pool, &reviewed, &candidate).await;
        assert!(
            matches!(&result, Err(Refused::Rule(error)) if expected(error)),
            "{case}: {result:?}"
        );
        assert_eq!(serving(&pool, &vault).await, before, "{case}");
    }

    let candidate = rehearse(&pool, &reviewed, &photos(DOCKER_HOST, Access::Public, 3001))
        .await
        .unwrap();
    assert_eq!(candidate.address, Some("10.10.0.21:3001".parse().unwrap()));
    assert_eq!(candidate.waits(now()), Some(Waits::Proof));
    assert_eq!(
        serving(&pool, &vault).await,
        before,
        "a candidate that is not swapped in changes nothing"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h183_a_replacement_after_the_route_changed_is_stale_and_a_proof_read_is_no_change(
    pool: PgPool,
) {
    let vault = test_vault();
    let old = add(&pool, &photos(DOCKER_HOST, Access::Public, 3000))
        .await
        .unwrap();
    serve_all(&pool, &vault, true).await;
    let reviewed = routes::get(&pool, old.id).await.unwrap();

    let mut conn = pool.acquire().await.unwrap();
    routes::remove(&mut conn, old.id).await.unwrap();
    let same_name = add(&pool, &photos(DOCKER_HOST, Access::Public, 3000))
        .await
        .unwrap();
    serve_all(&pool, &vault, true).await;
    let before = serving(&pool, &vault).await;
    let candidate = photos(DOCKER_HOST, Access::Public, 3001);
    let stale = rehearse(&pool, &reviewed, &candidate).await;
    assert!(matches!(stale, Err(Refused::Stale)), "{stale:?}");
    assert_eq!(serving(&pool, &vault).await, before);

    let reviewed = routes::get(&pool, same_name.id).await.unwrap();
    let generation = |pool: PgPool| async move {
        sqlx::query_scalar::<_, i64>("select proof_generation from routes.route")
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let at_review = generation(pool.clone()).await;
    serve_all(&pool, &vault, true).await;
    assert!(
        generation(pool.clone()).await > at_review,
        "each proof read advances it"
    );
    assert!(rehearse(&pool, &reviewed, &candidate).await.is_ok());

    // A different replacement changes the binding in place after this review. The SQL stands in
    // for its swap, which no code makes today.
    sqlx::query("update routes.route set port = 3002 where id = $1")
        .bind(same_name.id)
        .execute(&pool)
        .await
        .unwrap();
    let moved = rehearse(&pool, &reviewed, &candidate).await;
    assert!(matches!(moved, Err(Refused::Stale)), "{moved:?}");
}
