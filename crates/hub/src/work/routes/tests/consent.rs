//! The consent at the machine from the claim member `publicPorts` (K10 version 0.7; OD-HOST-43,
//! SF-391), against PostgreSQL.

use chrono::{TimeDelta, Utc};
use daemon_core::wire::PublicPort;

use super::support::{APPLICATION, DOCKER_HOST, device, new_route, settings, shaped, stream};
use crate::{
    fleet::events::{Bus, ClientAddr},
    work::routes::{
        self, Route, Waits, consent,
        kinds::{Access, Kind},
    },
};

const CLIENT: ClientAddr = ClientAddr(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));

async fn add(pool: &sqlx::PgPool, new: &routes::NewRoute) -> Route {
    let mut conn = pool.acquire().await.unwrap();
    routes::add((pool, &settings()), &mut conn, new, Utc::now())
        .await
        .unwrap()
        .route
}

fn port(number: u16) -> PublicPort {
    PublicPort {
        application: APPLICATION.parse().unwrap(),
        port: number,
    }
}

async fn claim(pool: &sqlx::PgPool, ports: &[PublicPort], at: chrono::DateTime<Utc>) {
    let mut tx = pool.begin().await.unwrap();
    consent::at_claim(
        &mut tx,
        &Bus::new(16),
        (device(DOCKER_HOST), ports),
        (CLIENT, at),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

async fn audited(pool: &sqlx::PgPool) -> Vec<bool> {
    sqlx::query_scalar(
        "SELECT (change->>'machineConsent')::boolean FROM events.audit_log \
         WHERE change ? 'machineConsent' ORDER BY at, id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

db_test! {
    async fn a_listed_port_gives_the_consent_and_an_empty_list_takes_it(pool: PgPool) {
        let route = add(&pool, &new_route("photos.example.com", 3000)).await;
        let now = Utc::now();
        claim(&pool, &[port(3000)], now).await;
        let given = routes::get(&pool, route.id).await.unwrap();
        assert!(given.consented(now));
        claim(&pool, &[port(3000)], now).await;
        claim(&pool, &[], now).await;
        let taken = routes::get(&pool, route.id).await.unwrap();
        assert!(!taken.consented(now));
        assert_eq!(audited(&pool).await, [true, false], "one entry for each change");
    }
}

db_test! {
    async fn a_different_port_or_application_gives_nothing(pool: PgPool) {
        let route = add(&pool, &new_route("photos.example.com", 3000)).await;
        let other = PublicPort {
            application: uuid::Uuid::nil(),
            port: 3000,
        };
        claim(&pool, &[port(3001), other], Utc::now()).await;
        assert!(!routes::get(&pool, route.id).await.unwrap().machine_consent);
        assert!(audited(&pool).await.is_empty());
    }
}

db_test! {
    async fn a_consent_that_no_claim_renews_is_lost_after_ten_minutes(pool: PgPool) {
        let route = add(&pool, &new_route("photos.example.com", 3000)).await;
        let given_at = Utc::now() - TimeDelta::minutes(11);
        claim(&pool, &[port(3000)], given_at).await;
        let now = Utc::now();
        let stored = routes::get(&pool, route.id).await.unwrap();
        assert!(!stored.consented(now), "the age is read before the lapse is written");
        let mut tx = pool.begin().await.unwrap();
        consent::lapse(&mut tx, &Bus::new(16), (CLIENT, now)).await.unwrap();
        tx.commit().await.unwrap();
        assert!(!routes::get(&pool, route.id).await.unwrap().machine_consent);
        assert_eq!(audited(&pool).await, [true, false]);
    }
}

db_test! {
    async fn a_private_route_is_not_touched_and_waits_for_no_consent(pool: PgPool) {
        let private = add(
            &pool,
            &shaped("db.example.com", stream(Kind::TcpStream, Access::Private, 20432, 5432)),
        )
        .await;
        claim(&pool, &[], Utc::now()).await;
        let stored = routes::get(&pool, private.id).await.unwrap();
        assert_ne!(stored.waits(Utc::now()), Some(Waits::MachineConsent));
        assert!(audited(&pool).await.is_empty());
    }
}
