//! The real viewer socket orders buffered media with lease and credential loss.

use std::{
    net::{IpAddr, Ipv4Addr},
    time::Duration,
};

use anima_hub::fleet::{
    device_leases::{Caller, LeaseScope, edit_in},
    events::ClientAddr,
    sessions::Live,
};
use chrono::{DateTime, Utc};
use daemon_core::{
    device_screen::wire::{HubControl, NODE_PATH},
    wire::DaemonToken,
};
use futures_util::StreamExt as _;
use sqlx::{PgPool, Postgres, Transaction};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::{Error as SocketError, Message, http::StatusCode};

use super::super::harness::{Daemons, pushing_now};
use super::{
    PVE_01, ScreenRequest, Socket, WAIT, assert_closed, holder, join, listen, open, prove_frames,
    ready, refuse_unpermitted_picture, send_picture,
};

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k4_screen_stream_is_bound_to_a_live_generation_and_holder(pool: PgPool) {
    fenced_pictures(pool, AuthorityLoss::Revoke).await;
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k4_returns_discard_already_permitted_pictures(pool: PgPool) {
    fenced_pictures(pool, AuthorityLoss::Return).await;
}

#[derive(Clone, Copy)]
enum AuthorityLoss {
    Revoke,
    Return,
}

impl AuthorityLoss {
    async fn begin(
        self,
        pool: &PgPool,
        caller: &Caller,
        (lease, now): (LeaseScope, DateTime<Utc>),
    ) -> Transaction<'static, Postgres> {
        let mut ending = pool.begin().await.unwrap();
        match self {
            Self::Revoke => {
                sqlx::query("DELETE FROM access.api_tokens WHERE id=$1")
                    .bind(caller.holder().token)
                    .execute(&mut *ending)
                    .await
                    .unwrap();
            }
            Self::Return => {
                edit_in(&mut ending, caller.holder().account, |book| {
                    book.release(caller, lease, now)
                })
                .await
                .unwrap()
                .unwrap();
            }
        }
        ending
    }
}

async fn fenced_pictures(pool: PgPool, loss: AuthorityLoss) {
    let now = pushing_now(&pool).await;
    let enrolled = Daemons::at(&pool, now).await.token_for(PVE_01).await;
    let daemon = DaemonToken::parse(&enrolled).expect("fixture enrolment");
    let caller = holder(&pool).await;
    let lease = ready(&pool, &caller, now).await;
    let client = ClientAddr(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let (origin, live, serve) = listen(pool.clone(), now, client).await;
    let (mut node, mut viewer) = connect_screens(
        &live,
        ScreenRequest {
            origin: &origin,
            caller: &caller,
            lease,
            now,
        },
        &daemon,
        loss,
    )
    .await;
    prove_frames(&mut node, &mut viewer).await;
    let ending = loss.begin(&pool, &caller, (lease, now)).await;
    assert_buffered_picture_waits(&mut node, &mut viewer).await;
    ending.commit().await.unwrap();
    assert_closed(&mut viewer).await;
    assert_publisher_stopped(&mut node).await;
    serve.abort();
}

async fn connect_screens(
    live: &Live,
    requested: ScreenRequest<'_>,
    token: &DaemonToken,
    loss: AuthorityLoss,
) -> (Socket, Socket) {
    let origin = requested.origin;
    let lease = requested.lease.lease;
    let address = format!("{origin}{NODE_PATH}?lease={lease}");
    if matches!(loss, AuthorityLoss::Revoke) {
        assert_screen_admission(&address, token).await;
    }
    let mut node = open(&format!("{address}&generation=1"), Some(token))
        .await
        .unwrap();
    let viewer = join((live, &mut node), requested).await;
    (node, viewer)
}

async fn assert_screen_admission(address: &str, token: &DaemonToken) {
    assert!(
        matches!(open(&format!("{address}&generation=2"), Some(token)).await, Err(SocketError::Http(reply))
        if reply.status() == StatusCode::FORBIDDEN)
    );
    refuse_unpermitted_picture(&format!("{address}&generation=1"), token).await;
}

async fn assert_publisher_stopped(node: &mut Socket) {
    let next = timeout(WAIT, node.next())
        .await
        .expect("the node receives audience exit or closes");
    match next {
        Some(Ok(Message::Text(text))) => {
            assert_eq!(
                serde_json::from_str::<HubControl>(&text).unwrap(),
                HubControl::Audience {
                    viewers: 0,
                    joins: 1
                },
                "an ended publisher may receive only the final audience update"
            );
            assert_closed(node).await;
        }
        None | Some(Ok(Message::Close(_)) | Err(_)) => {}
        other => panic!("unexpected publisher message after authority ended: {other:?}"),
    }
}

async fn assert_buffered_picture_waits(node: &mut Socket, viewer: &mut Socket) {
    send_picture(node, 2).await;
    assert!(
        timeout(Duration::from_millis(200), viewer.next())
            .await
            .is_err(),
        "a picture must wait for the transaction that owns its lease or credential"
    );
}
