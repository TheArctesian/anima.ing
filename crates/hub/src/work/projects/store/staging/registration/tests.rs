use super::{
    Action, Browser, ClientAddr, Identity, PgPool, Request, ResultId, SameOrigin, Uuid, access,
};
use crate::{clock::FixedClock, fleet::events::Actor};
use axum::http::{HeaderMap, header::ORIGIN};
use chrono::{DateTime, TimeDelta, Utc};

fn now(seconds: i64) -> DateTime<Utc> {
    "2030-01-01T00:00:00Z".parse::<DateTime<Utc>>().unwrap() + TimeDelta::seconds(seconds)
}

fn request() -> Request {
    Request {
        project: Uuid::from_u128(6).into(),
        repository: Uuid::from_u128(0xac).into(),
        attempt: Uuid::now_v7(),
        name: "web-api".into(),
    }
}

fn session(id: u128, kind: access::TokenKind) -> Identity {
    Identity::for_staging(
        access::Operator {
            id: Uuid::from_u128(1).into(),
            name: "fixture".into(),
            actor: Actor::for_tests(),
        },
        kind,
        (Uuid::from_u128(id), access::Declaration::default()),
        now(3600),
    )
}

struct Site {
    db: PgPool,
    browser: Identity,
    origin: SameOrigin,
}

impl Site {
    async fn start(db: PgPool) -> Self {
        for sql in [
            include_str!("../../../../../../tests/fixtures/staging_source.sql"),
            include_str!("tables.sql"),
            include_str!("fixture.sql"),
        ] {
            sqlx::raw_sql(sql).execute(&db).await.unwrap();
        }
        let public = access::PublicOrigin::new("https://hub.example.invalid".into());
        let mut headers = HeaderMap::new();
        headers.insert(ORIGIN, public.as_str().parse().unwrap());
        Self {
            db,
            browser: session(2, access::TokenKind::Browser),
            origin: SameOrigin::of(&headers, &public).unwrap(),
        }
    }

    fn context<'a>(&'a self, clock: &'a FixedClock) -> Browser<'a> {
        Browser {
            caller: &self.browser,
            peer: ClientAddr("192.0.2.42".parse().unwrap()),
            hosted: false,
            origin: Some(&self.origin),
            clock,
        }
    }

    async fn action(&self, proposed: &Request, action: Action, tick: i64) -> Option<ResultId> {
        self.context(&FixedClock(now(tick)))
            .register(&self.db, proposed, action)
            .await
            .unwrap()
    }

    async fn preview(&self, proposed: &Request) -> Uuid {
        let Some(ResultId::Service(id)) = self.action(proposed, Action::Preview, 0).await else {
            panic!("eligible preview refused")
        };
        id
    }

    async fn change(&self, sql: &str) {
        assert_eq!(
            sqlx::query(sql)
                .execute(&self.db)
                .await
                .unwrap()
                .rows_affected(),
            1
        );
    }
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2n_lost_confirmation_is_lookup_only_for_the_exact_browser_and_attempt(pool: PgPool) {
    let site = Site::start(pool).await;
    let proposed = request();
    let id = site.preview(&proposed).await;
    let sibling = request();
    let competing = site.preview(&sibling).await;
    assert_eq!(site.preview(&proposed).await, id);
    assert_eq!(site.action(&proposed, Action::Recover(id), 1).await, None);
    let receipt = site.action(&proposed, Action::Confirm(id), 2).await;
    assert!(matches!(receipt, Some(ResultId::Receipt(_))));
    assert_eq!(site.action(&proposed, Action::Confirm(id), 3).await, None);
    assert_eq!(
        site.action(&proposed, Action::Recover(id), 4).await,
        receipt
    );
    assert_eq!(site.action(&request(), Action::Recover(id), 5).await, None);
    let changed = Request {
        name: "another".into(),
        ..proposed.clone()
    };
    assert_eq!(site.action(&changed, Action::Recover(id), 6).await, None);
    site.change("DELETE FROM staging_lab.receipt").await;
    site.change("DELETE FROM staging_lab.registered").await;
    assert_eq!(
        site.action(&sibling, Action::Confirm(competing), 10).await,
        None
    );
    assert_eq!(site.action(&proposed, Action::Recover(id), 313).await, None);
    assert_eq!(site.action(&proposed, Action::Preview, 314).await, None);
    assert_eq!(site.action(&request(), Action::Preview, 315).await, None);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2n_current_browser_and_permitted_origin_are_required_on_each_read(pool: PgPool) {
    let site = Site::start(pool).await;
    let proposed = request();
    let id = site.preview(&proposed).await;
    let second = session(3, access::TokenKind::Browser);
    let linked = session(2, access::TokenKind::CommandLine);
    let clock = FixedClock(now(10));
    let contexts = [
        Browser {
            caller: &second,
            ..site.context(&clock)
        },
        Browser {
            caller: &linked,
            ..site.context(&clock)
        },
        Browser {
            hosted: true,
            ..site.context(&clock)
        },
        Browser {
            origin: None,
            ..site.context(&clock)
        },
        Browser {
            peer: ClientAddr("198.51.100.1".parse().unwrap()),
            ..site.context(&clock)
        },
    ];
    for caller in &contexts {
        assert_eq!(
            caller
                .register(&site.db, &proposed, Action::Confirm(id))
                .await
                .unwrap(),
            None
        );
    }
    assert!(
        site.action(&proposed, Action::Confirm(id), 10)
            .await
            .is_some()
    );
    for caller in contexts {
        assert_eq!(
            caller
                .register(&site.db, &proposed, Action::Recover(id))
                .await
                .unwrap(),
            None
        );
    }
    // The preview has expired, but recovery reads an existing confirmation.
    assert!(
        site.action(&proposed, Action::Recover(id), 310)
            .await
            .is_some()
    );
    site.change("DELETE FROM access.api_tokens WHERE id='00000000-0000-0000-0000-000000000002'")
        .await;
    assert_eq!(site.action(&proposed, Action::Recover(id), 311).await, None);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2n_eligibility_is_continuous_across_preview_and_recovery(pool: PgPool) {
    let site = Site::start(pool).await;
    for (lose, restore) in [
        (
            "UPDATE sources.accounts SET paused_at=now()",
            "UPDATE sources.accounts SET paused_at=NULL",
        ),
        (
            "UPDATE projects.repositories SET archived=true",
            "UPDATE projects.repositories SET archived=false",
        ),
        (
            "UPDATE staging_lab.authority SET held=true",
            "UPDATE staging_lab.authority SET held=false",
        ),
    ] {
        let pending = request();
        let applied = Request {
            name: format!("job-{}", Uuid::now_v7()),
            ..request()
        };
        let id = site.preview(&pending).await;
        let active = site.preview(&applied).await;
        assert!(
            site.action(&applied, Action::Confirm(active), 1)
                .await
                .is_some()
        );
        site.change(lose).await;
        assert_eq!(site.action(&pending, Action::Confirm(id), 2).await, None);
        assert_eq!(
            site.action(&applied, Action::Recover(active), 2).await,
            None
        );
        site.change(restore).await;
        assert_eq!(site.action(&pending, Action::Confirm(id), 3).await, None);
        assert_eq!(
            site.action(&applied, Action::Recover(active), 3).await,
            None
        );
    }
    let final_request = request();
    let id = site.preview(&final_request).await;
    site.change("UPDATE extensions.switches SET is_on=false WHERE key='projects'")
        .await;
    assert_eq!(
        site.action(&final_request, Action::Confirm(id), 4).await,
        None
    );
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2n_competing_names_and_lost_previews_do_not_extend_or_replace(pool: PgPool) {
    let site = Site::start(pool).await;
    let first = request();
    let second = request();
    let expired = request();
    let a = site.preview(&first).await;
    let b = site.preview(&second).await;
    let c = site.preview(&expired).await;
    assert_eq!(
        site.action(&expired, Action::Preview, 299).await,
        Some(ResultId::Service(c))
    );
    assert_eq!(site.action(&expired, Action::Confirm(c), 300).await, None);
    assert_eq!(site.action(&first, Action::Confirm(b), 299).await, None);
    let (one, two) = tokio::join!(
        site.action(&first, Action::Confirm(a), 299),
        site.action(&second, Action::Confirm(b), 299)
    );
    assert_ne!(one.is_some(), two.is_some());
    assert_eq!(one, site.action(&first, Action::Recover(a), 301).await);
    assert_eq!(two, site.action(&second, Action::Recover(b), 301).await);
}
