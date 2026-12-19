//! What names a route from outside it (findings F3, F4 and F5 of the record): production code. A
//! redirect names its destination only by an address, so the hub keeps it when the route of that
//! name leaves or when a different application takes the name. The consent at the machine
//! follows the port of the claim, not the name.

use std::net::{IpAddr, Ipv4Addr};

use anima_hub::{
    fleet::events::{Bus, ClientAddr},
    work::routes::{self, Route, consent, kinds::Access},
};
use daemon_core::wire::PublicPort;
use sqlx::PgPool;

use super::{
    BLOG, DOCKER_HOST, Named, OLLAMA, PHOTOS, add, redirect, route, serve_all, serving, web,
};
use crate::hub::test_vault;

const DESTINATION: &str = "https://photos.example.com/";

fn www_to(application: &str) -> Named {
    let application = application.parse().unwrap();
    let to = Some(DESTINATION.to_owned());
    (
        "www.example.com".to_owned(),
        Access::Private,
        to,
        application,
    )
}

fn photos_of(application: &str) -> Named {
    let id = application.parse().unwrap();
    ("photos.example.com".to_owned(), Access::Private, None, id)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h183_a_redirect_keeps_its_destination_when_the_named_route_leaves_or_changes_hands(
    pool: PgPool,
) {
    let vault = test_vault();
    let photos = route(
        "photos.example.com",
        (PHOTOS, DOCKER_HOST),
        web(Access::Private, 3000),
    );
    let photos = add(&pool, &photos).await.unwrap();
    let www = route(
        "www.example.com",
        (PHOTOS, DOCKER_HOST),
        redirect(Access::Private, DESTINATION),
    );
    add(&pool, &www).await.unwrap();
    serve_all(&pool, &vault, false).await;
    let names = serving(&pool, &vault).await.names;
    assert_eq!(names, [photos_of(PHOTOS), www_to(PHOTOS)]);

    let mut conn = pool.acquire().await.unwrap();
    routes::remove(&mut conn, photos.id).await.unwrap();
    let names = serving(&pool, &vault).await.names;
    assert_eq!(
        names,
        [www_to(PHOTOS)],
        "the redirect still sends to the removed name"
    );

    let taken = route(
        "photos.example.com",
        (BLOG, OLLAMA),
        web(Access::Private, 8080),
    );
    add(&pool, &taken).await.unwrap();
    serve_all(&pool, &vault, false).await;
    let names = serving(&pool, &vault).await.names;
    assert_eq!(
        names,
        [photos_of(BLOG), www_to(PHOTOS)],
        "the redirect of one application now sends to the name of a different one"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h183_a_redirect_to_its_own_name_is_accepted(pool: PgPool) {
    let looped = redirect(Access::Private, "https://loop.example.com/");
    let added = add(
        &pool,
        &route("loop.example.com", (PHOTOS, DOCKER_HOST), looped),
    )
    .await;
    let added = added.unwrap();
    assert_eq!(
        added.redirect_to.as_deref(),
        Some("https://loop.example.com/")
    );
}

async fn consent_of(pool: &PgPool, route: &Route) -> bool {
    routes::get(pool, route.id).await.unwrap().machine_consent
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h183_the_claim_gives_consent_by_port_so_a_new_name_has_it_and_a_redirect_never(
    pool: PgPool,
) {
    let photos = route(
        "photos.example.com",
        (PHOTOS, DOCKER_HOST),
        web(Access::Public, 3000),
    );
    let photos = add(&pool, &photos).await.unwrap();
    let renamed = route(
        "pictures.example.com",
        (PHOTOS, DOCKER_HOST),
        web(Access::Public, 3000),
    );
    let renamed = add(&pool, &renamed).await.unwrap();
    let www = route(
        "www.example.com",
        (PHOTOS, DOCKER_HOST),
        redirect(Access::Public, DESTINATION),
    );
    let www = add(&pool, &www).await.unwrap();

    let listed = [PublicPort {
        application: PHOTOS.parse().unwrap(),
        port: 3000,
    }];
    let client = ClientAddr(IpAddr::V4(Ipv4Addr::new(10, 10, 0, 21)));
    let mut conn = pool.acquire().await.unwrap();
    let device = (DOCKER_HOST.parse().unwrap(), listed.as_slice());
    consent::at_claim(&mut conn, &Bus::new(16), device, (client, super::now()))
        .await
        .unwrap();
    assert!(consent_of(&pool, &photos).await);
    assert!(
        consent_of(&pool, &renamed).await,
        "a second public name of a listed port has the consent with no new step at the machine"
    );
    assert!(
        !consent_of(&pool, &www).await,
        "a public redirect has no port, so no claim gives it the consent"
    );
}
