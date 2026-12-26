//! A direct session at the shown device (K4 Section 15): the request of the client, the hub's decision
//! over the control stream, the rules, and each end.

mod around;
mod rules;

use std::process::Stdio;
use std::time::Duration;

use guac_protocol::Instruction;
use session_relay::control::{FromDevice, FromHub};
use session_relay::{AskedPicture, Cause, Policy, TicketHash};
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::TcpListener;
use tokio::process::Command;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Error;

use crate::drawn::Drawn;
use crate::session::device::{Device, SIZE, SignIn};
use around::{Asking, Client, POLICY, Shown, open};

const TOKEN: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
const GUACAMOLE: Option<&str> = Some("guacamole");

fn asked_with(token: &str) -> String {
    format!("token={token}")
}

async fn redeemed(shown: &mut Shown) -> AskedPicture {
    let Some(FromDevice::Redeem { ticket, picture }) = shown.told().await else {
        panic!("the device gives the ticket first");
    };
    assert!(
        Some(ticket) == TicketHash::of(TOKEN),
        "the hash of the token"
    );
    picture
}

/// A session that is open, with `policy`.
async fn opened(device: &Device, policy: Policy) -> (Shown, Client) {
    let port = device.address.port();
    let mut shown = Shown::start(&[port]).await;
    let asking = shown.ask(&asked_with(TOKEN), GUACAMOLE);
    assert_eq!(redeemed(&mut shown).await, AskedPicture::Images);
    shown.say(&open(port, policy)).await;
    assert!(matches!(shown.told().await, Some(FromDevice::Opened)));
    let client = asking.await.expect("no panic").expect("the tunnel opens");
    (shown, client)
}

async fn status(asking: Asking) -> u16 {
    match asking.await.expect("no panic") {
        Err(Error::Http(response)) => response.status().as_u16(),
        Err(other) => panic!("no HTTP answer: {other}"),
        Ok(_) => panic!("the tunnel opened"),
    }
}

/// Draws until the client shows the picture of the device: a frame can come before it.
async fn shows_the_device(client: &mut Client) -> Drawn {
    let mut drawn = Drawn::default();
    draws(client, &mut drawn, [200, 0, 0]).await;
    drawn
}

/// Draws until the whole screen has `colour`. Gives the text that the device copied until then.
async fn draws(client: &mut Client, drawn: &mut Drawn, colour: [u8; 3]) -> Option<String> {
    let picture = colour.repeat(SIZE.0 * SIZE.1);
    let mut stream = None;
    let mut copied = None;
    while drawn.rgb != picture {
        let instruction = client.next().await.expect("the picture of the device");
        let first = instruction.args.first().cloned();
        match instruction.opcode.as_str() {
            // The tunnel's own instruction.
            "" => {}
            "clipboard" => stream = first,
            "blob" if stream.is_some() && first == stream => {
                copied = Some(instruction.args[1].clone());
            }
            "end" if stream.is_some() && first == stream => stream = None,
            opcode => {
                drawn.receive(std::slice::from_ref(&instruction));
                if opcode == "sync" {
                    client.send(&instruction).await;
                }
            }
        }
    }
    copied
}

async fn heard(device: &Device, count: usize) -> Vec<String> {
    for _ in 0..500 {
        if device.heard().len() >= count {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    device.heard()
}

fn key(pressed: &'static str) -> Instruction {
    Instruction::new("key", ["65293", pressed])
}

#[tokio::test]
async fn k4_15_a_direct_session_shows_the_picture_and_passes_the_input() {
    let device = Device::start(SignIn::Password { accepted: true }).await;
    let (mut shown, mut client) = opened(&device, POLICY).await;
    shows_the_device(&mut client).await;
    client.send(&key("1")).await;
    assert_eq!(heard(&device, 1).await, ["key 65293 1"]);

    // `endSession` while the key is down: it is released, and each side hears of the end.
    let cause = Cause::OperatorClosed;
    shown.say(&FromHub::End { cause }).await;
    assert_eq!(client.close_code().await, 1000);
    assert_eq!(heard(&device, 2).await, ["key 65293 1", "key 65293 0"]);
    assert!(matches!(
        shown.decided().await,
        Some(FromDevice::Ended {
            cause: Cause::OperatorClosed,
            ..
        })
    ));
    assert!(shown.told().await.is_none(), "`ended` is the last line");
    shown.over().await;
}

#[tokio::test]
async fn k4_15_2_a_control_stream_that_closes_ends_the_session_and_releases_the_keys() {
    let device = Device::start(SignIn::Password { accepted: true }).await;
    let (mut shown, mut client) = opened(&device, POLICY).await;
    shows_the_device(&mut client).await;
    client.send(&key("1")).await;
    heard(&device, 1).await;
    shown.hang_up().await;
    let running = tokio::spawn(shown.over());
    assert_eq!(client.close_code().await, 1001);
    assert_eq!(heard(&device, 2).await, ["key 65293 1", "key 65293 0"]);
    running.await.expect("the process ends");
}

#[tokio::test]
async fn k4_15_2_a_client_that_leaves_ends_the_session_at_the_hub() {
    let device = Device::start(SignIn::Password { accepted: true }).await;
    let (mut shown, mut client) = opened(&device, POLICY).await;
    shows_the_device(&mut client).await;
    client.leave().await;
    assert!(matches!(
        shown.decided().await,
        Some(FromDevice::Ended {
            cause: Cause::OperatorClosed,
            ..
        })
    ));
    shown.over().await;
}

#[tokio::test]
async fn k4_15_2_a_refused_ticket_gets_the_status_of_the_hub_and_no_session() {
    let mut shown = Shown::start(&[]).await;
    let asking = shown.ask(&asked_with(TOKEN), GUACAMOLE);
    redeemed(&mut shown).await;
    shown.say(&FromHub::Refuse { status: 403 }).await;
    assert_eq!(status(asking).await, 403);
    assert!(shown.told().await.is_none(), "no session, so no end");
    shown.over().await;
}

#[tokio::test]
async fn k4_15_1_a_request_that_is_no_tunnel_does_not_reach_the_hub() {
    let token = asked_with(TOKEN);
    let short = asked_with("AAAA");
    for (query, subprotocol, expected) in [
        (token.as_str(), None, 400),
        (token.as_str(), Some("other"), 400),
        ("", GUACAMOLE, 403),
        (short.as_str(), GUACAMOLE, 403),
    ] {
        let mut shown = Shown::start(&[]).await;
        let asking = shown.ask(query, subprotocol);
        assert_eq!(status(asking).await, expected, "{query} {subprotocol:?}");
        assert!(shown.told().await.is_none(), "{query} {subprotocol:?}");
        shown.over().await;
    }
}

#[tokio::test]
async fn k4_15_3_a_port_that_is_not_open_on_the_computer_does_not_connect() {
    let device = Device::start(SignIn::Password { accepted: true }).await;
    let mut shown = Shown::start(&[1]).await;
    let asking = shown.ask(&asked_with(TOKEN), GUACAMOLE);
    redeemed(&mut shown).await;
    shown.say(&open(device.address.port(), POLICY)).await;
    // The gateway is ready before it reaches the device, as at the hub.
    let mut client = asking.await.expect("no panic").expect("the tunnel opens");
    assert_eq!(client.close_code().await, 1011);
    assert!(matches!(shown.decided().await, Some(FromDevice::Opened)));
    assert!(matches!(
        shown.decided().await,
        Some(FromDevice::Ended {
            cause: Cause::GatewayError,
            ..
        })
    ));
    assert_eq!(device.asked(), Vec::<String>::new());
    shown.over().await;
}

#[tokio::test]
async fn k4_15_2_a_line_out_of_its_order_ends_the_session() {
    let device = Device::start(SignIn::Password { accepted: true }).await;
    let (mut shown, mut client) = opened(&device, POLICY).await;
    shows_the_device(&mut client).await;
    shown.say(&open(device.address.port(), POLICY)).await;
    assert_eq!(client.close_code().await, 1011);
    assert!(matches!(
        shown.decided().await,
        Some(FromDevice::Ended {
            cause: Cause::GatewayError,
            ..
        })
    ));
}

#[tokio::test]
async fn k4_15_3_the_program_ends_when_its_link_is_gone() {
    let door = TcpListener::bind("127.0.0.1:0").await.expect("a door");
    let listen = door.local_addr().expect("its address");
    let mut program = Command::new(crate::program())
        .arg("direct")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("the gateway starts");
    let mut to_program = program.stdin.take().expect("standard input");
    let first = format!("{{\"listen\":\"{listen}\",\"secret\":\"door\"}}\n");
    to_program
        .write_all(first.as_bytes())
        .await
        .expect("the door is told");
    let (viewer, _) = door
        .accept()
        .await
        .expect("the program asks for the client");
    let mut line = String::new();
    BufReader::new(viewer)
        .read_line(&mut line)
        .await
        .expect("a line");
    assert_eq!(line, "viewer door\n");
    drop(to_program);
    let output = timeout(Duration::from_secs(10), program.wait_with_output())
        .await
        .expect("the program ends")
        .expect("its output");
    assert!(output.status.success());
    assert_eq!(output.stdout, Vec::<u8>::new());
}
