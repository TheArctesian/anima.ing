use daemon_core::{
    device_screen::{
        ScreenFrame,
        avcc::Packet,
        wire::{CAPTURE_WINDOW_MS, PROTOCOL},
    },
    wire::{
        DaemonToken, DeviceGeneration, DeviceKind, DeviceParameters, DevicePlatform, DevicePrepare,
        DeviceReclaim, DeviceSpec, DeviceStage,
    },
};
use futures_util::{SinkExt as _, StreamExt as _};
use tokio::{
    net::{UnixListener, UnixStream},
    sync::watch,
};
use tokio_tungstenite::{
    WebSocketStream, accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{ErrorResponse, Request, Response},
        http::{HeaderValue, header::SEC_WEBSOCKET_PROTOCOL},
    },
};
use uuid::Uuid;

use super::*;
use crate::{
    config::{home::Home, private_file::running_user},
    device_leases::ios::LeaseGeneration,
    hub::{
        HubClient, TIMEOUT,
        peer::{Expected, Program},
    },
};

#[tokio::test]
#[ignore = "requires a disposable local Xcode iOS simulator"]
async fn th142_owned_xcode_screen_flows_only_while_a_viewer_is_present() {
    let directory = tempfile::tempdir().unwrap();
    let home = Home::at(directory.path().join("records"));
    let mut store = Adapters::open(&home).await.expect("local simulator");
    let lease = Uuid::now_v7();
    let generation = DeviceGeneration::try_from(1).unwrap();
    let prepare = DevicePrepare {
        lease,
        generation,
        platform: DevicePlatform::Ios,
        kind: DeviceKind::Simulator,
        spec: DeviceSpec::IosSimulator {
            runtime: "com.apple.CoreSimulator.SimRuntime.iOS-26-5".into(),
            device_type: "com.apple.CoreSimulator.SimDeviceType.iPhone-17".into(),
        },
    };
    let (stages, _) = watch::channel(DeviceStage::Provisioning);
    let prepared = store
        .execute(DeviceParameters::Prepare(prepare), stages.clone())
        .await;
    let store = Mutex::new(store);
    let published = if prepared.is_ok() {
        time::timeout(
            Duration::from_secs(20),
            publish_one(directory.path(), &store, lease),
        )
        .await
        .ok()
    } else {
        None
    };
    let cleanup = store
        .lock()
        .await
        .execute(
            DeviceParameters::Reclaim(DeviceReclaim { lease, generation }),
            stages,
        )
        .await;
    assert_eq!(cleanup, Ok(()));
    assert_eq!(prepared, Ok(()));
    assert_eq!(published, Some(Ok(())));
    assert_eq!(store.lock().await.visible_simulators().count(), 0);
}

async fn publish_one(
    dir: &std::path::Path,
    store: &Mutex<Adapters>,
    id: Uuid,
) -> Result<(), &'static str> {
    let path = dir.join("records/link.sock");
    let listener = UnixListener::bind(&path).map_err(|_| "could not bind test relay")?;
    let expected = Expected {
        user: running_user().map_err(|_| "could not identify test relay owner")?,
        program: Program::OfTheUser,
    };
    let hub = HubClient::over_link_to(&path, TIMEOUT, expected)
        .map_err(|_| "could not set up trusted test relay")?;
    let token = DaemonToken::from_random([102; 32]);
    let mut server = tokio::spawn(async move {
        let (client, _) = listener
            .accept()
            .await
            .map_err(|_| "test relay saw no connection")?;
        let socket = accept_hdr_async(client, screen_protocol)
            .await
            .map_err(|_| "test relay refused upgrade")?;
        verify_picture(socket).await
    });
    let generation = NonZeroU32::MIN;
    let camera = async {
        let socket = hub
            .open_device_screen(&token, id, generation)
            .await
            .map_err(|_| "camera could not upgrade on the trusted link")?;
        let lease = LeaseGeneration::new(id, generation).map_err(|_| "fixture lease is invalid")?;
        Session::new(socket, generation)
            .watch(store, ScreenLease::Simulator(lease))
            .await;
        Ok::<(), &'static str>(())
    };
    let proof = time::timeout(Duration::from_secs(15), async {
        tokio::join!(camera, &mut server)
    })
    .await;
    server.abort();
    let (camera, relay) = proof.map_err(|_| "camera or test relay did not finish")?;
    camera?;
    relay.map_err(|_| "test relay task failed")?
}

#[expect(
    clippy::result_large_err,
    clippy::unnecessary_wraps,
    reason = "Tungstenite fixes the fixture handshake callback error type"
)]
fn screen_protocol(_request: &Request, mut response: Response) -> Result<Response, ErrorResponse> {
    response
        .headers_mut()
        .insert(SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(PROTOCOL));
    Ok(response)
}

async fn verify_picture(mut socket: WebSocketStream<UnixStream>) -> Result<(), &'static str> {
    send(
        &mut socket,
        HubControl::Audience {
            viewers: 0,
            joins: 0,
        },
    )
    .await
    .ok_or("failed to establish empty audience")?;
    if time::timeout(Duration::from_millis(750), socket.next())
        .await
        .is_ok()
    {
        return Err("camera sent data without an audience");
    }
    send(
        &mut socket,
        HubControl::Audience {
            viewers: 1,
            joins: 1,
        },
    )
    .await
    .ok_or("failed to register a viewer")?;
    let request = bytes(&mut socket)
        .await
        .ok_or("camera did not request a capture permit")?;
    let NodeControl::CapturePermit { challenge } = serde_json::from_slice(&request)
        .map_err(|_| "camera requested an invalid capture permit")?;
    send(
        &mut socket,
        HubControl::CapturePermit {
            challenge,
            permit_ms: CAPTURE_WINDOW_MS,
        },
    )
    .await
    .ok_or("failed to grant capture permit")?;
    check_avcc(&mut socket).await?;
    socket
        .close(None)
        .await
        .map_err(|_| "test relay could not close its screen")
}

async fn check_avcc(socket: &mut WebSocketStream<UnixStream>) -> Result<(), &'static str> {
    let config = bytes(socket)
        .await
        .ok_or("camera did not send video configuration")?;
    let header = bytes(socket)
        .await
        .ok_or("camera did not send frame metadata")?;
    let picture = bytes(socket)
        .await
        .ok_or("camera did not send encoded video")?;
    let header: ScreenFrame =
        serde_json::from_slice(&header).map_err(|_| "camera sent invalid frame metadata")?;
    if !matches!(Packet::decode(&config), Ok(Packet::Configuration(_)))
        || !matches!(Packet::decode(&picture), Ok(Packet::KeyFrame(_)))
        || header.reference.generation != NonZeroU32::MIN
    {
        return Err("camera sent invalid picture or codec configuration");
    }
    Ok(())
}

async fn bytes(socket: &mut WebSocketStream<UnixStream>) -> Option<bytes::Bytes> {
    let message = socket.next().await?.ok()?;
    matches!(message, Message::Text(_) | Message::Binary(_)).then(|| message.into_data())
}

async fn send(socket: &mut WebSocketStream<UnixStream>, control: HubControl) -> Option<()> {
    socket
        .send(Message::text(serde_json::to_string(&control).ok()?))
        .await
        .ok()
}
