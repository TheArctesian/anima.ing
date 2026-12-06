//! A device that changes its screen size while a session runs.

use anima_gateway::rdp::{Button, KeyEvent, PointerEvent};
use anima_gateway::screen::Area;
use anima_gateway::session::Settings;
use guac_protocol::Instruction;

use super::hub_side::{session, values};
use crate::rdp::device::{Device, Offered, Seen, Setup};

fn device() -> Device {
    Device::start(Setup {
        size: (640, 480),
        offered: Offered::Tls,
    })
}

#[tokio::test]
async fn a_device_that_changes_its_screen_gives_the_client_the_new_size() {
    let mut device = device();
    let (mut hub, _served) = session(Settings::default());
    let account = [
        ("username", "operator"),
        ("security", "tls"),
        ("ignore-cert", "true"),
    ];
    hub.open("rdp", values(device.address, &account))
        .await
        .expect("ready");
    assert_eq!(hub.next_of("size").await.args, ["0", "640", "480"]);

    device.resize(500, 400).await;

    assert_eq!(hub.next_of("size").await.args, ["0", "500", "400"]);
    let area = Area {
        x: 0,
        y: 0,
        width: 500,
        height: 400,
    };
    device.paint(area, [10, 20, 30]).await;
    hub.next_of("sync").await;
}

#[tokio::test]
async fn a_clipboard_message_while_the_device_changes_its_screen_keeps_the_session() {
    let mut device = device();
    let (mut hub, _served) = session(Settings::default());
    let account = [
        ("username", "operator"),
        ("security", "tls"),
        ("ignore-cert", "true"),
    ];
    hub.open("rdp", values(device.address, &account))
        .await
        .expect("ready");
    hub.next_of("size").await;

    device.resize_as_xrdp(500, 400).await;

    assert_eq!(hub.next_of("size").await.args, ["0", "500", "400"]);
}

#[tokio::test]
async fn keys_and_buttons_that_are_down_are_released_when_the_device_changes_its_screen() {
    let mut device = device();
    let (mut hub, _served) = session(Settings::default());
    let account = [
        ("username", "operator"),
        ("security", "tls"),
        ("ignore-cert", "true"),
    ];
    hub.open("rdp", values(device.address, &account))
        .await
        .expect("ready");
    assert!(matches!(device.next().await, Seen::SignIn { .. }));
    assert_eq!(device.next().await, Seen::Locks(0x02));
    hub.send(&Instruction::new("key", ["65505", "1"])).await;
    hub.send(&Instruction::new("mouse", ["20", "30", "1"]))
        .await;
    for _ in 0..3 {
        device.next().await;
    }

    device.resize(500, 400).await;

    // The device can miss a release while it changes, so nothing stays down.
    let shift_up = KeyEvent::Scancode {
        code: 0x2a,
        extended: false,
        pressed: false,
    };
    assert_eq!(device.next().await, Seen::Key(shift_up));
    let left_up = PointerEvent::Button {
        button: Button::Left,
        pressed: false,
    };
    assert_eq!(
        device.next().await,
        Seen::Pointer {
            x: 20,
            y: 30,
            event: left_up
        }
    );
}
