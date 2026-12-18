//! A2ad. Test adapter for the issuer's real disposable browser session.
//! No service identifier comes from the staging slot or caller.
use super::{
    Action, Browser, ClientAddr, Identity, PgPool, Request, ResultId, SameOrigin, Uuid, access,
};
use crate::clock::FixedClock;
use axum::http::{HeaderMap, header::ORIGIN};
use chrono::{DateTime, Utc};

async fn prepare_issuer(pool: &PgPool, caller: &Identity) {
    sqlx::raw_sql(include_str!("tables.sql"))
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO staging_lab.authority SELECT true,$1,epoch,false FROM staging_lab.identity",
    )
    .bind(caller.operator().unwrap().id)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("CREATE TABLE staging_lab.issuer AS SELECT $1::uuid AS browser")
        .bind(caller.hosting_requester())
        .execute(pool)
        .await
        .unwrap();
}

pub(crate) async fn register_service(
    pool: &PgPool,
    (caller, now): (&Identity, DateTime<Utc>),
) -> (Uuid, Uuid) {
    prepare_issuer(pool, caller).await;
    let public = access::PublicOrigin::new("https://hub.example.invalid".into());
    let mut headers = HeaderMap::new();
    headers.insert(ORIGIN, public.as_str().parse().unwrap());
    let proof = SameOrigin::of(&headers, &public).unwrap();
    let browser = Browser {
        caller,
        origin: Some(&proof),
        peer: ClientAddr("192.0.2.42".parse().unwrap()),
        hosted: false,
        clock: &FixedClock(now),
    };
    let request = Request {
        project: Uuid::from_u128(6).into(),
        repository: Uuid::from_u128(0xac).into(),
        attempt: Uuid::now_v7(),
        name: "web-api".into(),
    };
    let Some(ResultId::Service(service)) = browser
        .register(pool, &request, Action::Preview)
        .await
        .unwrap()
    else {
        panic!("registration preview refused")
    };
    let Some(ResultId::Receipt(receipt)) = browser
        .register(pool, &request, Action::Confirm(service))
        .await
        .unwrap()
    else {
        panic!("registration refused")
    };
    // Simulate loss of the confirmation response. Resolve the same receipt with
    // no second registration and attach it only to the reviewed source.
    assert_eq!(
        browser
            .register(pool, &request, Action::Recover(service))
            .await
            .unwrap(),
        Some(ResultId::Receipt(receipt))
    );
    let attached = sqlx::query(include_str!("attach.sql"))
        .bind(request.attempt)
        .bind(service)
        .bind(receipt)
        .bind(caller.hosting_requester())
        .execute(pool)
        .await
        .unwrap();
    assert_eq!(attached.rows_affected(), 1);
    (service, receipt)
}
