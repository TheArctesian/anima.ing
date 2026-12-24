mod authority;
mod issued;
mod replacement;

use super::{Clock, Identity, PgPool, Query, TokenKind, Uuid, access};
use crate::{clock::FixedClock, fleet::events::Actor};
use async_graphql::{EmptyMutation, EmptySubscription, Request, Schema, Variables};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use std::sync::Arc;

const READ: &str = "query($input:ProjectStagingSelector!){projectStagingBinding(input:$input){
 bindingId revision reviewId projectId serviceId environment applicationId deviceId
}}";
const KEY: &str = "projectStagingBinding";

fn operator() -> access::Operator {
    access::Operator {
        id: Uuid::from_u128(1).into(),
        name: "synthetic".into(),
        actor: Actor::for_tests(),
    }
}

fn now() -> DateTime<Utc> {
    "2030-01-01T00:00:00Z".parse().unwrap()
}

fn session(id: u128, kind: TokenKind) -> Identity {
    Identity::for_staging(
        operator(),
        kind,
        (Uuid::from_u128(id), access::Declaration::default()),
        now() + chrono::TimeDelta::hours(1),
    )
}

fn input() -> Value {
    json!({"bindingId":Uuid::from_u128(12),"revision":1,"reviewId":Uuid::from_u128(11)})
}

async fn ask(pool: &PgPool, identity: Identity, selected: Value) -> Value {
    issue(pool, identity, selected, None).await
}

struct Change(&'static str);

pub(super) async fn interleave(ctx: &async_graphql::Context<'_>) {
    if let Some(Change(sql)) = ctx.data_opt::<Change>() {
        change(ctx.data_unchecked::<PgPool>(), sql).await;
    }
}

async fn change(pool: &PgPool, sql: &str) {
    assert_eq!(
        sqlx::query(sql)
            .execute(pool)
            .await
            .unwrap()
            .rows_affected(),
        1
    );
}

async fn issue(
    pool: &PgPool,
    identity: Identity,
    selected: Value,
    action: Option<Change>,
) -> Value {
    read(
        pool,
        identity,
        selected,
        (action, Arc::new(FixedClock(now()))),
    )
    .await
}

async fn read(
    pool: &PgPool,
    identity: Identity,
    selected: Value,
    (action, clock): (Option<Change>, Arc<dyn Clock>),
) -> Value {
    let schema = Schema::build(Query, EmptyMutation, EmptySubscription)
        .data(pool.clone())
        .data(clock)
        .finish();
    let request = Request::new(READ).variables(Variables::from_json(json!({"input":selected})));
    let request = if let Some(action) = action {
        request.data(action)
    } else {
        request
    };
    serde_json::to_value(schema.execute(identity.attach(request)).await).unwrap()
}

async fn lookup(pool: &PgPool) -> Value {
    ask(pool, session(2, TokenKind::Browser), input()).await
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_one_reviewed_service_only(pool: PgPool) {
    let expected = json!({"data":{(KEY):{
        "bindingId":Uuid::from_u128(12),"revision":1,"reviewId":Uuid::from_u128(11),
        "projectId":Uuid::from_u128(6),"serviceId":Uuid::from_u128(7),
        "applicationId":Uuid::from_u128(8),"environment":"staging",
        "deviceId":"0190a000-0000-7000-8002-000000000002"
    }}});
    for (id, kind) in [
        (2, TokenKind::Browser),
        (3, TokenKind::Login),
        (4, TokenKind::CommandLine),
    ] {
        assert_eq!(ask(&pool, session(id, kind), input()).await, expected);
    }
    for (key, bad) in [
        ("bindingId", json!(Uuid::from_u128(11))),
        ("revision", json!(2)),
        ("reviewId", json!(Uuid::from_u128(15))),
        ("reviewId", json!("00000000-0000-0000-0000-00000000000B")),
        ("reviewId", json!(Uuid::nil())),
        ("revision", json!(0)),
    ] {
        let mut crossed = input();
        crossed[key] = bad;
        assert_eq!(
            ask(&pool, session(2, TokenKind::Browser), crossed).await,
            json!({"data":{(KEY):null}})
        );
    }
    let mut extra = input();
    extra["projectId"] = json!(Uuid::from_u128(6));
    assert!(ask(&pool, session(2, TokenKind::Browser), extra).await["errors"].is_array());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_refuse_keys_unlinked_cli_and_lost_parent(pool: PgPool) {
    let until = now() + chrono::TimeDelta::hours(1);
    let declared = access::Declaration::of_payload(&json!({"actor":"agent"}));
    let mut other = operator();
    other.id = Uuid::from_u128(99).into();
    for who in [
        Identity::for_staging(
            other,
            TokenKind::Browser,
            (Uuid::from_u128(2), access::Declaration::default()),
            until,
        ),
        Identity::agent_key_for_tests(operator(), until),
        Identity::api_key_for_tests(operator(), until),
        session(5, TokenKind::CommandLine),
        session(2, TokenKind::Login),
        Identity::for_staging(
            operator(),
            TokenKind::Browser,
            (Uuid::from_u128(2), declared),
            until,
        ),
    ] {
        let result = ask(&pool, who, input()).await;
        assert_eq!(
            result["errors"][0]["extensions"]["code"], "FORBIDDEN",
            "{result}"
        );
    }
    let command = session(4, TokenKind::CommandLine);
    sqlx::query("UPDATE access.api_tokens SET expires_at=$1 WHERE kind='login'")
        .bind(now())
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        ask(&pool, command, input()).await["errors"][0]["extensions"]["code"],
        "FORBIDDEN"
    );
    sqlx::query("UPDATE extensions.switches SET is_on=false WHERE key='projects'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        lookup(&pool).await["errors"][0]["extensions"]["code"],
        "CONFLICT"
    );
}
