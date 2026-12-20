//! HOST-056: the skip of one update, and the rule that ends it.

use chrono::{TimeDelta, Utc};
use sqlx::PgPool;

use super::{
    device, exiting, policy, reach,
    registry::{NEW, OLD, known},
};
use crate::work::containers::{
    ImageUpdate, UpdateState, image_updates_through,
    skips::{self, Refusal, Skip, SkipKind, Target, image_subject},
    store,
};

const OTHER: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000001";
const NONE: [Skip; 0] = [];
const REVISION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn listed() -> String {
    [
        r#"{"kind":"container","id":"AA","names":"behind","image":"freikin/dawarich"}"#,
        r#"{"kind":"container","id":"BB","names":"current","image":"alpine:3"}"#,
        r#"{"kind":"image","repository":"freikin/dawarich","tag":"latest","digest":"OLD"}"#,
        r#"{"kind":"image","repository":"alpine","tag":"3","digest":"OLD"}"#,
    ]
    .map(|line| {
        let line = line
            .replace("AA", &"a".repeat(64))
            .replace("BB", &"b".repeat(64));
        line.replace("OLD", OLD) + "\n"
    })
    .concat()
}

fn target(device: crate::ids::DeviceId, kind: SkipKind, subject: &str) -> Target {
    Target {
        device,
        kind,
        subject: subject.to_owned(),
    }
}

#[test]
fn host_056_an_image_is_one_subject_however_a_container_names_it() {
    assert_eq!(
        image_subject("nginx").as_deref(),
        Some("docker.io/library/nginx:latest")
    );
    assert_eq!(
        image_subject("docker.io/library/nginx:latest").as_deref(),
        image_subject("nginx").as_deref()
    );
    assert_eq!(
        image_subject("ghcr.io/team/app:1").as_deref(),
        Some("ghcr.io/team/app:1")
    );
    assert_eq!(image_subject(&format!("alpine@{OLD}")), None);
    assert_eq!(image_subject("registry.example.com/team/app:1"), None);
}

#[test]
fn host_056_a_skip_is_refused_for_what_is_not_an_update() {
    let device = crate::ids::DeviceId::from(uuid::Uuid::nil());
    let now = Utc::now();
    let image = || target(device, SkipKind::ImageDigest, "nginx");
    let entry = || target(device, SkipKind::EntryVersion, "jellyfin");
    assert_eq!(
        image().skip("latest".to_owned(), None, now),
        Err(Refusal::Digest)
    );
    let other = target(device, SkipKind::ImageDigest, "registry.example.com/app:1");
    assert_eq!(other.skip(NEW.to_owned(), None, now), Err(Refusal::Image));
    let pinned = Some(("10.10.4", REVISION));
    assert_eq!(
        entry().skip("10.10.3".to_owned(), pinned, now),
        Err(Refusal::Version)
    );
    assert_eq!(
        entry().skip("10.10.4".to_owned(), None, now),
        Err(Refusal::Entry)
    );
    let skip = entry().skip("10.10.4".to_owned(), pinned, now).unwrap();
    assert_eq!(skip.revision.as_deref(), Some(REVISION));
    let skip = image().skip(NEW.to_owned(), None, now).unwrap();
    assert_eq!(
        (skip.subject.as_str(), skip.revision),
        ("docker.io/library/nginx:latest", None)
    );
}

#[test]
fn host_056_a_tag_that_the_registry_did_not_answer_for_keeps_its_skip() {
    let device = crate::ids::DeviceId::from(uuid::Uuid::nil());
    let skip = target(device, SkipKind::ImageDigest, "nginx")
        .skip(NEW.to_owned(), None, Utc::now())
        .unwrap();
    let mut updates = [ImageUpdate {
        container_id: "c".repeat(64),
        container: "web".to_owned(),
        image: "nginx:latest".to_owned(),
        state: UpdateState::NotKnown,
        reason: Some(crate::work::containers::NotKnown::RegistryNotRead),
        local_digest: Some(OLD.to_owned()),
        registry_digest: None,
    }];
    assert_eq!(skips::applied(&mut updates, &[skip]), NONE);
    assert_eq!(updates[0].state, UpdateState::NotKnown);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn host_056_a_skipped_digest_is_left_out_until_the_registry_gives_another(pool: PgPool) {
    let registry = known().await;
    let bench = device(&pool, exiting(&listed(), 0)).await;
    let (policy, now) = (policy(), crate::fleet::ssh::tests::fixture::now());
    let id = bench.device.id;
    let skip = |skipped: &str| Skip {
        device: id,
        kind: SkipKind::ImageDigest,
        subject: image_subject("freikin/dawarich").unwrap(),
        skipped: skipped.to_owned(),
        revision: None,
        skipped_at: now - TimeDelta::hours(1),
    };
    let egress = registry.egress();
    let read = || image_updates_through(reach(&bench, &policy), id, &egress, now);
    let mut conn = bench.db.acquire().await.unwrap();
    store::put(&mut conn, &skip(NEW)).await.unwrap();
    let states: Vec<UpdateState> = read().await.unwrap().iter().map(|u| u.state).collect();
    assert_eq!(states, [UpdateState::Skipped, UpdateState::UpToDate]);
    assert_eq!(store::skips(&bench.db, id).await.unwrap(), [skip(NEW)]);
    store::put(&mut conn, &skip(OTHER)).await.unwrap();
    let states: Vec<UpdateState> = read().await.unwrap().iter().map(|u| u.state).collect();
    assert_eq!(states, [UpdateState::NewerImage, UpdateState::UpToDate]);
    assert_eq!(store::skips(&bench.db, id).await.unwrap(), NONE);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn host_056_a_skip_of_an_entry_ends_when_the_catalogue_pins_another_recipe(pool: PgPool) {
    let bench = device(&pool, exiting("", 0)).await;
    let id = bench.device.id;
    let skip = target(id, SkipKind::EntryVersion, "jellyfin")
        .skip(
            "10.10.4".to_owned(),
            Some(("10.10.4", REVISION)),
            crate::fleet::ssh::tests::fixture::now(),
        )
        .unwrap();
    let mut conn = bench.db.acquire().await.unwrap();
    store::put(&mut conn, &skip).await.unwrap();
    let same = |_: &str| Some(REVISION.to_owned());
    assert_eq!(skips::of_device(&bench.db, id, same).await.unwrap(), [skip]);
    let other = |_: &str| Some("b".repeat(64));
    let ended = skips::of_device(&bench.db, id, other).await.unwrap();
    assert_eq!(ended, NONE);
    assert_eq!(store::skips(&bench.db, id).await.unwrap(), NONE);
}
