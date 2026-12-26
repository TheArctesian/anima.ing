//! The rules of a session hold at the shown device, where no hub sees the session (DRS-009, RA-033, RA-061).

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use session_relay::{Picture, Transfer};
use tokio::io::AsyncReadExt as _;

use super::*;
use crate::session::device::{ALL, Tell};
use crate::session::passing::{ANSWER, GREETING, KEY, signed_in};
use crate::vnc::rfb;

/// The subprotocol of a client that decodes the picture of a Mac itself.
const PASSED: Option<&str> = Some("anima-vnc");
const NEW_COLOUR: [u8; 3] = [9, 9, 9];

/// Longer than an instruction needs to reach the device, for a test that nothing does.
async fn a_moment() {
    tokio::time::sleep(Duration::from_millis(300)).await;
}

fn with(transfer: impl FnOnce(&mut Transfer)) -> Policy {
    let mut policy = POLICY;
    transfer(&mut policy.transfer);
    policy
}

/// All that a client can do to a device: keys, the pointer, touch, a new size and a paste.
async fn does_everything(client: &mut Client) {
    let pasted = STANDARD.encode(b"secret");
    for instruction in [
        key("1"),
        key("0"),
        Instruction::new("mouse", ["10", "10", "1"]),
        Instruction::new("mouse", ["10", "10", "0"]),
        Instruction::new("touch", ["0", "10", "10", "1", "1", "0", "1"]),
        Instruction::new("size", ["1024", "768"]),
        Instruction::new("clipboard", ["4", "text/plain"]),
        Instruction::new("blob", ["4", pasted.as_str()]),
        Instruction::new("end", ["4"]),
    ] {
        client.send(&instruction).await;
    }
}

#[tokio::test]
async fn drs_009_view_only_and_paste_off_hold_at_the_shown_device() {
    let input = [
        "key 65293 1",
        "key 65293 0",
        "pointer 10 10 1",
        "pointer 10 10 0",
    ];
    let viewing = Policy {
        view_only: true,
        ..POLICY
    };
    for (policy, expected) in [
        (POLICY, [&input[..], &["cut secret"]].concat()),
        (with(|transfer| transfer.paste = false), input.to_vec()),
        (viewing, Vec::new()),
    ] {
        let device = Device::start(SignIn::Password { accepted: true }).await;
        let (_shown, mut client) = opened(&device, policy).await;
        shows_the_device(&mut client).await;
        does_everything(&mut client).await;
        heard(&device, expected.len()).await;
        a_moment().await;
        assert_eq!(device.heard(), expected, "{policy:?}");
    }
}

#[tokio::test]
async fn drs_009_copy_off_and_view_only_keep_the_clipboard_of_the_shown_device_there() {
    let viewing = Policy {
        view_only: true,
        ..POLICY
    };
    for (policy, copies) in [
        (POLICY, true),
        (with(|transfer| transfer.copy = false), false),
        (viewing, false),
    ] {
        let device = Device::start(SignIn::Password { accepted: true }).await;
        let (_shown, mut client) = opened(&device, policy).await;
        let mut drawn = shows_the_device(&mut client).await;
        let screen = NEW_COLOUR.repeat(SIZE.0 * SIZE.1);
        for bytes in [
            rfb::cut_text(b"from the device"),
            rfb::update(&[rfb::raw(ALL, &screen)]),
        ] {
            let told = device.tell.send(Tell::Bytes(bytes)).await;
            told.expect("told");
        }
        let copied = draws(&mut client, &mut drawn, NEW_COLOUR).await;
        let expected = copies.then(|| STANDARD.encode(b"from the device"));
        assert_eq!(copied, expected, "{policy:?}");
    }
}

#[tokio::test]
async fn k4_4_a_binary_message_in_a_drawn_session_ends_it() {
    let device = Device::start(SignIn::Password { accepted: true }).await;
    let (mut shown, mut client) = opened(&device, POLICY).await;
    shows_the_device(&mut client).await;
    client.send_bytes(&KEY).await;
    assert_eq!(client.close_code().await, 1002);
    assert!(matches!(
        shown.decided().await,
        Some(FromDevice::Ended {
            cause: Cause::InvalidInstruction,
            ..
        })
    ));
    assert_eq!(device.heard(), Vec::<String>::new());
}

#[tokio::test]
async fn drs_009_paste_off_holds_when_the_client_decodes_the_picture_of_a_mac() {
    let paste = [&[6, 0, 0, 0, 0, 0, 0, 6][..], b"secret"].concat();
    for (allowed, expected) in [
        (true, [&[0x81][..], &paste, &KEY].concat()),
        (false, [&[0x81][..], &KEY].concat()),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let port = listener.local_addr().expect("its address").port();
        let mut shown = Shown::start(&[port]).await;
        let asking = shown.ask(&asked_with(TOKEN), PASSED);
        assert_eq!(redeemed(&mut shown).await, AskedPicture::DeviceStream);
        let policy = Policy {
            picture: Picture::Passed,
            ..with(|transfer| transfer.paste = allowed)
        };
        shown.say(&open(port, policy)).await;
        let mut mac = signed_in(&listener, b"RFB 003.889\n").await;
        let mut client = asking.await.expect("no panic").expect("the tunnel opens");
        assert_eq!(client.next_bytes().await, GREETING);

        client.send_bytes(&[ANSWER, &paste, &KEY].concat()).await;
        let mut heard = vec![0; expected.len()];
        timeout(Duration::from_secs(10), mac.read_exact(&mut heard))
            .await
            .expect("in time")
            .expect("bytes");
        assert_eq!(heard, expected, "paste is allowed: {allowed}");
    }
}
