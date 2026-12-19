//! A VNC device that sends each change without a request (rfbproto, `ContinuousUpdates`).

use anima_gateway::session::Settings;
use guac_protocol::Instruction;
use tokio::io::DuplexStream;

use super::device::{ALL, ASKED_FOR_ALL, ASKED_FOR_CHANGES, Device, SIZE, SignIn, Tell};
use super::heard;
use super::hub_side::{HubSide, session, values};
use crate::vnc::rfb;

const ON: &str = "continuous 1 64x48";

async fn tell(device: &Device, bytes: Vec<u8>) {
    device.tell.send(Tell::Bytes(bytes)).await.expect("told");
}

/// A pointer move goes to the device after each message before it, so once the device has heard
/// it, it has heard each of them.
async fn heard_all(hub: &mut HubSide<DuplexStream>, device: &Device) -> Vec<String> {
    let count = device.heard().len() + 1;
    hub.send(&Instruction::new("mouse", ["1", "1", "0"])).await;
    heard(device, count).await
}

async fn open_and_turn_on(device: &Device) -> HubSide<DuplexStream> {
    let (mut hub, _served) = session(Settings::default());
    hub.open("vnc", values(device.address, &[]))
        .await
        .expect("ready");
    let first = hub.next_of("sync").await;
    hub.send(&first).await;
    tell(device, rfb::end_of_continuous_updates()).await;
    assert_eq!(heard(device, 1).await, [ON]);
    hub
}

#[tokio::test]
async fn a_device_that_can_send_without_requests_is_asked_to_once_and_then_for_nothing() {
    let device = Device::start(SignIn::None).await;
    let mut hub = open_and_turn_on(&device).await;

    for colour in [[0, 200, 0], [0, 0, 200]] {
        let pixels = colour.repeat(SIZE.0 * SIZE.1);
        tell(&device, rfb::update(&[rfb::raw(ALL, &pixels)])).await;
        let sync = hub.next_of("sync").await;
        hub.send(&sync).await;
    }

    assert_eq!(heard_all(&mut hub, &device).await, [ON, "pointer 1 1 0"]);
    // The first request, and the one after the first update, before the device said it can.
    assert_eq!(device.asked(), [ASKED_FOR_ALL, ASKED_FOR_CHANGES]);
}

#[tokio::test]
async fn a_fence_that_asks_is_answered_with_the_flags_of_order_and_its_payload() {
    let device = Device::start(SignIn::None).await;
    let _hub = open_and_turn_on(&device).await;

    tell(
        &device,
        rfb::fence((1 << 31) | (1 << 5) | 0b111, &[1, 2, 3]),
    )
    .await;
    // An answer is not answered; the gateway reads the next fence only after it.
    tell(&device, rfb::fence(0b1, &[9])).await;
    tell(&device, rfb::fence(1 << 31, &[4])).await;

    assert_eq!(
        heard(&device, 3).await,
        [ON, "fence 0x7 [1, 2, 3]", "fence 0x0 [4]"]
    );
}

#[tokio::test]
async fn a_device_that_stops_them_is_asked_after_each_update_again() {
    let device = Device::start(SignIn::None).await;
    let mut hub = open_and_turn_on(&device).await;

    tell(&device, rfb::end_of_continuous_updates()).await;
    tell(&device, rfb::end_of_continuous_updates()).await;
    let pixels = [0, 200, 0].repeat(SIZE.0 * SIZE.1);
    tell(&device, rfb::update(&[rfb::raw(ALL, &pixels)])).await;
    hub.next_of("sync").await;

    assert_eq!(heard_all(&mut hub, &device).await, [ON, "pointer 1 1 0"]);
    assert_eq!(
        device.asked(),
        [
            ASKED_FOR_ALL,
            ASKED_FOR_CHANGES,
            ASKED_FOR_CHANGES,
            ASKED_FOR_CHANGES
        ]
    );
}

#[tokio::test]
async fn a_new_size_asks_for_the_whole_new_screen_and_moves_the_area() {
    let device = Device::start(SignIn::None).await;
    let mut hub = open_and_turn_on(&device).await;

    tell(&device, rfb::update(&[rfb::desktop_size(100, 80)])).await;
    assert_eq!(hub.next_of("size").await.args, ["0", "100", "80"]);

    let heard = heard_all(&mut hub, &device).await;
    assert_eq!(heard[..2], [ON, "continuous 1 100x80"]);
    assert_eq!(
        device.asked(),
        [ASKED_FOR_ALL, ASKED_FOR_CHANGES, ASKED_FOR_ALL]
    );
}
