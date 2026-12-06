//! K1 and K10 share the real one-selection offer and current actor checks.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::{access::Edge, events::Bus},
};
use daemon_core::{
    phone_selection::{HubReply, Offered, PATH, PROTOCOL, Rechecked},
    wire::{DaemonToken, DevicePlatform},
};
use futures_util::{SinkExt as _, StreamExt as _};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::{
    net::{TcpListener, TcpStream},
    task::JoinHandle,
    time::timeout,
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Message, client::IntoClientRequest as _},
};
use uuid::Uuid;

use super::harness::{DOCKER_HOST, Daemons, PVE_01, pushing_now};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
const WAIT: Duration = Duration::from_secs(6);
const LIST: &str = "{ enrolledTestPhones { id platform nodeId } }";
const ENROLL: &str = "mutation ($input: EnrollTestPhoneInput!) {
    enrollTestPhone(input: $input) { id nodeId platform }
}";
const REMOVE: &str = "mutation ($id: ID!) { removeTestPhone(id: $id) }";

struct Site {
    address: SocketAddr,
    operator: String,
    bearer: DaemonToken,
    serve: JoinHandle<()>,
}

impl Site {
    async fn open(pool: PgPool) -> Self {
        let now = pushing_now(&pool).await;
        let daemons = Daemons::at(&pool, now).await;
        let bearer = DaemonToken::parse(&daemons.token_for(PVE_01).await).unwrap();
        let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
        let bus = Bus::new(16);
        let deps = crate::hub::dependencies(&pool, clock.clone(), bus.clone());
        let edge = Edge::new(pool, bus, clock);
        let app = anima_hub::all_routes(deps, edge);
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let serve = tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        });
        Self {
            address,
            operator: daemons.operator,
            bearer,
            serve,
        }
    }

    async fn offer(&self, offered: Offered) -> Socket {
        let mut request = format!("ws://{}{PATH}", self.address)
            .into_client_request()
            .unwrap();
        request
            .headers_mut()
            .insert("Sec-WebSocket-Protocol", PROTOCOL.parse().unwrap());
        request.headers_mut().insert(
            "Authorization",
            format!("Bearer {}", self.bearer.expose()).parse().unwrap(),
        );
        let (mut socket, _) = timeout(WAIT, connect_async(request))
            .await
            .unwrap()
            .unwrap();
        socket
            .send(Message::Text(
                serde_json::to_string(&offered).unwrap().into(),
            ))
            .await
            .unwrap();
        assert!(matches!(read(&mut socket).await, HubReply::Ready { .. }));
        socket
    }

    async fn graphql(&self, query: &str, variables: Value) -> Value {
        let reply = timeout(
            WAIT,
            reqwest::Client::new()
                .post(format!("http://{}/graphql", self.address))
                .bearer_auth(&self.operator)
                .header("Content-Type", "application/json")
                .body(json!({"query": query, "variables": variables}).to_string())
                .send(),
        )
        .await
        .unwrap()
        .unwrap()
        .text()
        .await
        .unwrap();
        serde_json::from_str(&reply).unwrap()
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        self.serve.abort();
    }
}

fn selected() -> Offered {
    Offered {
        selection: Uuid::new_v4(),
        phone: Uuid::new_v4(),
        platform: DevicePlatform::Android,
    }
}

fn arguments(node: &str, offered: Offered, request: Uuid) -> Value {
    json!({ "input": {"nodeId": node, "requestId": request, "selection": offered.selection} })
}

async fn read(socket: &mut Socket) -> HubReply {
    let message = timeout(WAIT, socket.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    serde_json::from_slice(&message.into_data()).unwrap()
}

async fn answer(socket: &mut Socket, exact: Uuid, current: bool) {
    let HubReply::Check { selection, nonce } = read(socket).await else {
        panic!("expected the exact selection challenge");
    };
    assert_eq!(selection, exact);
    let proof = Rechecked {
        nonce,
        eligible: current,
    };
    socket
        .send(Message::Text(serde_json::to_string(&proof).unwrap().into()))
        .await
        .unwrap();
    assert_eq!(read(socket).await, HubReply::Done { enrolled: current });
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn th148_challenges_one_exact_node_selection_and_replays_enrollment(pool: PgPool) {
    let site = Site::open(pool).await;
    let offer = selected();
    let mut socket = site.offer(offer).await;
    let request = Uuid::new_v4();
    let named = arguments(PVE_01, offer, request);
    assert_eq!(
        site.graphql(LIST, json!({})).await["data"]["enrolledTestPhones"],
        json!([])
    );
    assert!(
        site.graphql(ENROLL, arguments(DOCKER_HOST, offer, request))
            .await["errors"]
            .is_array()
    );
    let (first, repeat, ()) = tokio::join!(
        site.graphql(ENROLL, named.clone()),
        site.graphql(ENROLL, named.clone()),
        answer(&mut socket, offer.selection, true)
    );
    assert_eq!(
        first["data"]["enrollTestPhone"],
        json!({"id": offer.phone, "nodeId": PVE_01, "platform": "ANDROID"}),
    );
    assert_eq!(repeat, first);
    assert_replay_and_remove(&site, offer, request, first).await;
}

async fn assert_replay_and_remove(site: &Site, offer: Offered, request: Uuid, first: Value) {
    let named = arguments(PVE_01, offer, request);
    assert_eq!(site.graphql(ENROLL, named.clone()).await, first);
    assert!(
        site.graphql(ENROLL, arguments(DOCKER_HOST, offer, request))
            .await["errors"]
            .is_array()
    );
    assert_eq!(
        site.graphql(REMOVE, json!({"id": offer.phone})).await["data"]["removeTestPhone"],
        json!(offer.phone),
    );
    assert_eq!(
        site.graphql(LIST, json!({})).await["data"]["enrolledTestPhones"],
        json!([])
    );
    assert_eq!(site.graphql(ENROLL, named).await, first);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn th148_refuses_a_node_that_can_no_longer_admit_the_exact_phone(pool: PgPool) {
    let site = Site::open(pool).await;
    let offer = selected();
    let mut socket = site.offer(offer).await;
    let named = arguments(PVE_01, offer, Uuid::new_v4());
    let (refused, ()) = tokio::join!(
        site.graphql(ENROLL, named.clone()),
        answer(&mut socket, offer.selection, false)
    );
    assert!(refused["errors"].is_array());
    assert_eq!(site.graphql(ENROLL, named).await, refused);
    assert_eq!(
        site.graphql(LIST, json!({})).await["data"]["enrolledTestPhones"],
        json!([])
    );
}
