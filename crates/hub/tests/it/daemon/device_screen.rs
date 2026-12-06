use std::{
    net::{IpAddr, Ipv4Addr},
    num::NonZeroU32,
    sync::Arc,
    time::Duration,
};

use axum::Extension;
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::device_screen::wire::{HubControl, NODE_PATH, NodeControl, PROTOCOL};
use daemon_core::wire::DaemonToken;
use futures_util::{SinkExt as _, StreamExt as _};
use serde_json::json;
use sqlx::PgPool;
use tokio::{
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{
        Error as SocketError, Message, client::IntoClientRequest as _, http::StatusCode,
    },
};
use uuid::Uuid;

use super::harness::{Daemons, PVE_01, pushing_now};
use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::events::{Bus, ClientAddr},
    fleet::metrics::{Feed, daemon_router},
    fleet::{
        access::{Scope, TokenKind},
        device_leases::{
            Attempt, Caller, Claim, Holder, HolderKind, Kind, LeaseScope, Platform, PrepareOutcome,
            Request as LeaseRequest, Spec, Worker, edit_in,
        },
        sessions::{
            Live, Serving,
            device_screen::{self, Access, Binding},
        },
    },
    ids::{DeviceId, OperatorId, TokenId},
};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
const WAIT: Duration = Duration::from_secs(5);
const CONFIG: &[u8] = &[0, 0, 0, 8, 1, 1, 66, 0, 30, 0xff, 0, 0];
const KEY: &[u8] = &[0, 0, 0, 7, 2, 0, 0, 0, 2, 0x65, 0x80];

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn k4_screen_stream_is_bound_to_a_live_generation_and_holder(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let enrolled = Daemons::at(&pool, now).await.token_for(PVE_01).await;
    let daemon = DaemonToken::parse(&enrolled).expect("fixture enrolment");
    let caller = holder(&pool).await;
    let lease = ready(&pool, &caller, now).await;
    let client = ClientAddr(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let (origin, live, serve) = listen(pool.clone(), now, client).await;
    let wrong = format!("{origin}{NODE_PATH}?lease={}&generation=2", lease.lease);
    assert!(
        matches!(open(&wrong, Some(&daemon)).await, Err(SocketError::Http(reply))
        if reply.status() == StatusCode::FORBIDDEN)
    );
    let address = format!("{origin}{NODE_PATH}?lease={}&generation=1", lease.lease);
    refuse_unpermitted_picture(&address, &daemon).await;
    let mut node = open(&address, Some(&daemon)).await.unwrap();
    assert_eq!(
        control(&mut node).await,
        HubControl::Audience {
            viewers: 0,
            joins: 0
        }
    );
    let binding = Binding {
        account: caller.holder().account,
        token: caller.holder().token,
        token_kind: TokenKind::Login,
        lease: lease.lease,
        generation: NonZeroU32::MIN,
        node: pve(),
        access: Access::Holder,
        client,
    };
    let ticket = live
        .device_screens()
        .issue(binding, now, now + TimeDelta::minutes(15))
        .unwrap();
    let address = format!("{origin}{}?token={}", device_screen::PATH, ticket.token());
    let mut viewer = open(&address, None).await.unwrap();
    assert_eq!(
        control(&mut node).await,
        HubControl::Audience {
            viewers: 1,
            joins: 1
        }
    );
    prove_frames(&mut node, &mut viewer).await;
    sqlx::query("DELETE FROM access.api_tokens WHERE id=$1")
        .bind(caller.holder().token)
        .execute(&pool)
        .await
        .unwrap();
    assert_closed(&mut viewer).await;
    assert_closed(&mut node).await;
    serve.abort();
}

async fn refuse_unpermitted_picture(address: &str, daemon: &DaemonToken) {
    let mut node = open(address, Some(daemon)).await.unwrap();
    assert_eq!(
        control(&mut node).await,
        HubControl::Audience {
            viewers: 0,
            joins: 0
        }
    );
    let permit = request_capture(&mut node, 14).await;
    assert_eq!(
        permit,
        HubControl::CapturePermit {
            challenge: 14,
            permit_ms: 0
        }
    );
    node.send(Message::Binary(CONFIG.into())).await.unwrap();
    assert_closed(&mut node).await;
}

async fn request_capture(node: &mut Socket, challenge: u32) -> HubControl {
    let request = serde_json::to_string(&NodeControl::CapturePermit { challenge }).unwrap();
    node.send(Message::Text(request.into())).await.unwrap();
    control(node).await
}

async fn prove_frames(node: &mut Socket, viewer: &mut Socket) {
    let permit = request_capture(node, 47).await;
    assert!(matches!(
        permit,
        HubControl::CapturePermit {
            challenge: 47,
            permit_ms: 1..=4000
        }
    ));
    let header = json!({
        "reference":{"observation":Uuid::from_u128(37),"generation":1,"number":1},
        "display":{"width":600,"height":900,"orientation":"portrait"}
    });
    node.send(Message::Binary(CONFIG.into())).await.unwrap();
    node.send(Message::Text(header.to_string().into()))
        .await
        .unwrap();
    node.send(Message::Binary(KEY.into())).await.unwrap();
    assert_eq!(receive(viewer).await.into_data().as_ref(), CONFIG);
    let actual: serde_json::Value =
        serde_json::from_slice(&receive(viewer).await.into_data()).unwrap();
    assert_eq!(actual, header);
    assert_eq!(receive(viewer).await.into_data().as_ref(), KEY);
}

async fn listen(
    pool: PgPool,
    now: DateTime<Utc>,
    client: ClientAddr,
) -> (String, Live, tokio::task::JoinHandle<()>) {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
    let live = Live::default();
    let bus = Bus::new(16);
    let serving = Serving {
        db: pool.clone(),
        clock: clock.clone(),
        bus: bus.clone(),
        live: live.clone(),
        vault: crate::hub::test_vault(),
        guacd: String::new(),
        drive_root: String::new(),
    };
    let app = daemon_router((pool, bus, clock), Feed::new(), crate::hub::test_vault())
        .layer(Extension(live.device_screen_streams().clone()))
        .merge(device_screen::router(&serving))
        .layer(Extension(client));
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let origin = format!("ws://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (origin, live, task)
}

async fn open(url: &str, daemon: Option<&DaemonToken>) -> Result<Socket, SocketError> {
    let mut upgrade = url.into_client_request().unwrap();
    upgrade
        .headers_mut()
        .insert("Sec-WebSocket-Protocol", PROTOCOL.parse().unwrap());
    if let Some(token) = daemon {
        upgrade.headers_mut().insert(
            "Authorization",
            format!("Bearer {}", token.expose()).parse().unwrap(),
        );
    }
    let (stream, reply) = timeout(WAIT, connect_async(upgrade)).await.unwrap()?;
    assert_eq!(reply.headers()["Sec-WebSocket-Protocol"], PROTOCOL);
    Ok(stream)
}

async fn receive(socket: &mut Socket) -> Message {
    timeout(WAIT, socket.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap()
}

async fn control(socket: &mut Socket) -> HubControl {
    serde_json::from_slice(&receive(socket).await.into_data()).unwrap()
}

async fn assert_closed(socket: &mut Socket) {
    let closed = timeout(WAIT, socket.next())
        .await
        .expect("the revoked socket closes");
    assert!(!matches!(
        closed,
        Some(Ok(Message::Text(_) | Message::Binary(_)))
    ));
}

async fn holder(pool: &PgPool) -> Caller {
    let (account, token): (OperatorId, TokenId) =
        sqlx::query_as("SELECT operator_id,id FROM access.api_tokens WHERE kind='login'")
            .fetch_one(pool)
            .await
            .unwrap();
    Caller::authenticated(
        Holder {
            account,
            token,
            kind: HolderKind::Login,
            name: None,
        },
        Scope::Write,
        false,
    )
    .unwrap()
}

fn pve() -> DeviceId {
    PVE_01.parse().unwrap()
}

async fn ready(pool: &PgPool, caller: &Caller, now: DateTime<Utc>) -> LeaseScope {
    let account = caller.holder().account;
    let mut tx = pool.begin().await.unwrap();
    let scope = edit_in(&mut tx, account, |book| {
        let request = LeaseRequest {
            request_id: Uuid::now_v7(),
            platform: Platform::Ios,
            kind: Kind::Simulator,
            spec: Spec::IosSimulator {
                runtime: "synthetic-runtime".into(),
                device_type: "synthetic-type".into(),
            },
        };
        let scope = book.request(caller, request, Uuid::now_v7(), now)?.scope;
        let claim = Claim {
            worker: Worker {
                account,
                node: pve(),
            },
            attempt: Attempt {
                job: Uuid::now_v7().into(),
                attempt: 1,
            },
        };
        book.bind_prepare(scope, claim, now)?;
        book.prepare_finished(scope, claim, PrepareOutcome::Ready, now)?;
        Ok(scope)
    })
    .await
    .unwrap()
    .unwrap();
    tx.commit().await.unwrap();
    scope
}
