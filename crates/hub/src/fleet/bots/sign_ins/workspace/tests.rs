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
