use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        agent_threads::managed::provider_login::{
            Replies, Subscription,
            tests::{Query, Workspace, accept_login},
        },
        targets::AddressPolicy,
    },
    ids::DeviceId,
};
use async_graphql::{EmptyMutation, Schema};
use futures_util::StreamExt as _;
use sqlx::PgPool;
use std::{sync::Arc, time::Duration};
use tokio::{io::AsyncWriteExt as _, net::UnixListener};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn managed_sign_in_shares_only_the_selected_provider_and_permitted_source(pool: PgPool) {
    use crate::fleet::{
        bots::{model::Program, runner::SignIn, sign_ins},
        credentials::test_vault,
    };
    use tokio::io::AsyncReadExt;
    let workspace = Workspace::seed(&pool).await;
    let source: DeviceId = "0190a000-0000-7000-8002-000000000008".parse().unwrap();
    let vault = test_vault();
    sqlx::query("INSERT INTO bots.sign_in_reports VALUES ($1,1,now())")
        .bind(source)
        .execute(&pool)
        .await
        .unwrap();
    let providers = [("codex", Program::Codex), ("claude", Program::ClaudeCode)];
    for (name, program) in providers {
        sqlx::query("INSERT INTO bots.sign_in_sources VALUES ($1,$2,'signed_in','permitted')")
            .bind(source)
            .bind(program.as_str())
            .execute(&pool)
            .await
            .unwrap();
        let value = SignIn::new(format!(r#"{{"fixture":"{name}"}}"#).into_bytes()).unwrap();
        sign_ins::keep(
            &mut pool.acquire().await.unwrap(),
            (&vault, &value),
            (program, source),
            workspace.now,
        )
        .await
        .unwrap();
    }
    let folder = tempfile::tempdir().unwrap();
    let dial = folder.path().join("dial");
    let listener = UnixListener::bind(&dial).unwrap();
    let schema = Schema::build(Query::default(), EmptyMutation, Subscription)
        .data(pool.clone())
        .data(vault)
        .data(super::sender())
        .data(Arc::new(FixedClock(workspace.now)) as Arc<dyn Clock>)
        .data(AddressPolicy::default().reaching_link(Some(dial)))
        .data(Replies::default())
        .finish();
    for permitted in [true, false] {
        if !permitted {
            sqlx::query("UPDATE bots.sign_in_sources SET copy='off' WHERE device_id=$1")
                .bind(source)
                .execute(&pool)
                .await
                .unwrap();
        }
        for (name, _) in providers {
            let choice = format!("{name}-shared:{source}");
            let mut response = Box::pin(schema.execute_stream(workspace.sign_in(&choice)));
            let peer = async {
                let (login, mut pipe) = accept_login(&listener).await;
                assert!(login.shared && !login.reuse);
                assert_eq!(login.workspace, workspace.id);
                pipe.write_all(b"ok\n{\"state\":\"shared-ready\"}\n")
                    .await
                    .unwrap();
                if !permitted {
                    assert!(pipe.read_u8().await.is_err());
                    return;
                }
                let n = pipe.read_u32().await.unwrap();
                assert!(n < 128);
                let mut body = vec![0; n as usize];
                pipe.read_exact(&mut body).await.unwrap();
                assert_eq!(body, format!(r#"{{"fixture":"{name}"}}"#).as_bytes());
                pipe.write_all(b"{\"state\":\"shared-accepted\"}\n")
                    .await
                    .unwrap();
            };
            let (reply, ()) = tokio::time::timeout(Duration::from_secs(5), async {
                tokio::join!(response.next(), peer)
            })
            .await
            .unwrap();
            let reply = reply.unwrap();
            assert_eq!(reply.errors.is_empty(), permitted, "{:?}", reply.errors);
            let value = reply.data.into_json().unwrap();
            assert!(!value.to_string().contains("fixture"));
            if permitted {
                assert_eq!(value["managedCodeProviderLogin"]["state"], "succeeded");
            }
        }
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn direct_delivery_rechecks_both_ends_and_keeps_no_hub_copy(pool: PgPool) {
    use super::CopyRequests;
    use crate::fleet::bots::sign_ins;
    let workspace = Workspace::seed(&pool).await;
    let source: DeviceId = "0190a000-0000-7000-8002-000000000008".parse().unwrap();
    sqlx::query("INSERT INTO bots.sign_in_reports VALUES ($1,1,now())")
        .bind(source)
        .execute(&pool)
        .await
        .unwrap();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("dial");
    let listener = UnixListener::bind(&path).unwrap();
    let book = CopyRequests::default();
    let schema = Schema::build(Query::default(), EmptyMutation, Subscription)
        .data(pool.clone())
        .data(book.clone())
        .data(super::sender())
        .data(Arc::new(FixedClock(workspace.now)) as Arc<dyn Clock>)
        .data(AddressPolicy::default().reaching_link(Some(path)))
        .data(Replies::default())
        .finish();
    for (provider, program, revoke) in [
        ("codex", "codex", None),
        ("claude", "claude_code", None),
        (
            "codex",
            "codex",
            Some("UPDATE bots.sign_in_sources SET copy='off'"),
        ),
        (
            "claude",
            "claude_code",
            Some("UPDATE agent_threads.workspaces SET enabled=false"),
        ),
    ] {
        sqlx::query("INSERT INTO bots.sign_in_sources VALUES ($1,$2,'signed_in','permitted') ON CONFLICT DO NOTHING")
            .bind(source).bind(program).execute(&pool).await.unwrap();
        sqlx::query("UPDATE bots.sign_in_sources SET copy='permitted'")
            .execute(&pool)
            .await
            .unwrap();
        let choice = format!("{provider}-direct:{source}");
        let mut response = Box::pin(schema.execute_stream(workspace.sign_in(&choice)));
        let peer = direct_peer(&listener, revoke.is_none());
        let from = answer_source(&book, source, program, (&pool, revoke));
        let (reply, (), ()) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(response.next(), peer, from)
        })
        .await
        .unwrap();
        let reply = reply.unwrap();
        assert_eq!(reply.errors.is_empty(), revoke.is_none());
        assert!(
            !reply
                .data
                .into_json()
                .unwrap()
                .to_string()
                .contains("fixture")
        );
        assert_eq!(sign_ins::list(&pool).await.unwrap().len(), 0);
    }
}

async fn direct_peer(listener: &UnixListener, allowed: bool) {
    use tokio::io::AsyncReadExt;
    let (login, mut pipe) = accept_login(listener).await;
    assert!(login.shared);
    pipe.write_all(b"ok\n{\"state\":\"shared-ready\"}\n")
        .await
        .unwrap();
    if !allowed {
        assert!(pipe.read_u8().await.is_err());
        return;
    }
    let size = pipe.read_u32().await.unwrap();
    assert!(size < 128);
    let mut data = vec![0; size as usize];
    pipe.read_exact(&mut data).await.unwrap();
    assert_eq!(data, br#"{"fixture":"temporary"}"#);
    pipe.write_all(b"{\"state\":\"shared-accepted\"}\n")
        .await
        .unwrap();
}

async fn answer_source(
    book: &super::CopyRequests,
    source: DeviceId,
    program: &str,
    (pool, revoke): (&PgPool, Option<&str>),
) {
    use super::super::requests::Delivery;
    use daemon_core::wire::{SignInBytes, SignInCopy};
    let request = book
        .wait(source, Duration::from_secs(3))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(request.program, program);
    if let Some(sql) = revoke {
        sqlx::query(sql).execute(pool).await.unwrap();
    }
    let value = SignInBytes::new(zeroize::Zeroizing::new(
        br#"{"fixture":"temporary"}"#.to_vec(),
    ))
    .unwrap();
    let answer = SignInCopy::sent(source.into(), &request, &value);
    assert_eq!(
        book.deliver(source, &answer, tokio::time::Instant::now()),
        Delivery::Taken
    );
}
