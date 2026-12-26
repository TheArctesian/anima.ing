//! A session whose viewer decodes the picture of a Mac itself (RA-084).

use std::time::Duration;

use anima_gateway::session::{Ended, Settings};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use guac_protocol::Instruction;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, DuplexStream};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use super::base64;
use super::hub_side::{HubSide, session, session_over, values};

const WAIT: Duration = Duration::from_secs(10);
pub(crate) const GREETING: &[u8] = b"RFB 003.889\n\x01\x01\0\0\0\0";
pub(crate) const ANSWER: &[u8] = b"RFB 003.889\n\x01\x81";
const PASS: (&str, &str) = ("pass-through", "true");
const PASSWORD: (&str, &str) = ("password", "secret12");
pub(crate) const KEY: [u8; 8] = [4, 1, 0, 0, 0, 0, 0, 0x61];
const KEY_UP: [u8; 8] = [4, 0, 0, 0, 0, 0, 0, 0x61];

struct Session {
    hub: HubSide<DuplexStream>,
    served: JoinHandle<Ended>,
    mac: TcpStream,
}

/// A device that announces `version` and takes the VNC password; it stops after the sign-in.
pub(crate) async fn signed_in(listener: &TcpListener, version: &[u8; 12]) -> TcpStream {
    let (mut mac, _) = listener.accept().await.expect("the gateway");
    mac.write_all(version).await.expect("the version");
    mac.write_all(&[1, 2]).await.expect("the method");
    mac.read_exact(&mut [0; 13]).await.expect("the choice");
    mac.write_all(&[7; 16]).await.expect("the challenge");
    mac.read_exact(&mut [0; 16]).await.expect("the answer");
    mac.write_all(&[0; 4]).await.expect("accepted");
    mac
}

async fn opened(version: &[u8; 12], extra: &[(&str, &str)], pipe: usize) -> Session {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("an address");
    let (mut hub, served) = if pipe == 0 {
        session(Settings::default())
    } else {
        session_over(pipe, Settings::default())
    };
    let asked = [&[PASSWORD, PASS], extra].concat();
    hub.open("vnc", values(address, &asked))
        .await
        .expect("ready");
    let mac = signed_in(&listener, version).await;
    Session { hub, served, mac }
}

impl Session {
    async fn mac() -> Self {
        let mut session = opened(b"RFB 003.889\n", &[], 0).await;
        assert_eq!(session.viewer_hears(GREETING.len()).await, GREETING);
        session
    }

    async fn viewer_hears(&mut self, count: usize) -> Vec<u8> {
        let mut heard = Vec::new();
        while heard.len() < count {
            let piece = self.hub.next_of("vnc").await;
            heard.extend(STANDARD.decode(&piece.args[0]).expect("base64"));
        }
        heard
    }

    async fn viewer_says(&mut self, bytes: &[u8]) {
        let said = Instruction::new("vnc", [base64(bytes)]);
        self.hub.send(&said).await;
    }

    async fn mac_hears(&mut self, count: usize) -> Vec<u8> {
        let mut heard = vec![0; count];
        timeout(WAIT, self.mac.read_exact(&mut heard))
            .await
            .expect("in time")
            .expect("bytes");
        heard
    }

    async fn ended(self) -> Ended {
        timeout(WAIT, self.served)
            .await
            .expect("in time")
            .expect("ended")
    }
}

#[tokio::test]
async fn the_viewer_gets_the_macs_own_bytes_and_never_a_question_for_the_account() {
    let mut session = Session::mac().await;
    session.viewer_says(ANSWER).await;
    assert_eq!(session.mac_hears(1).await, [0x81]);

    let picture: Vec<u8> = (0..200_000_u32).map(|at| at.to_le_bytes()[0]).collect();
    session.mac.write_all(&picture).await.expect("a picture");
    assert_eq!(session.viewer_hears(picture.len()).await, picture);

    session.viewer_says(&KEY).await;
    assert_eq!(session.mac_hears(8).await, KEY);
}

#[tokio::test]
async fn an_answer_in_pieces_opens_the_session_and_what_follows_it_passes() {
    let mut session = Session::mac().await;
    let (start, rest) = ANSWER.split_at(5);
    session.viewer_says(start).await;
    session.viewer_says(&[rest, &KEY].concat()).await;
    assert_eq!(session.mac_hears(9).await, [&[0x81][..], &KEY].concat());
}

#[tokio::test]
async fn a_key_that_is_down_is_released_when_the_hub_leaves() {
    let mut session = Session::mac().await;
    session.viewer_says(&[ANSWER, &KEY].concat()).await;
    session.mac_hears(9).await;
    let leave = Instruction::new("disconnect", Vec::<String>::new());
    session.hub.send(&leave).await;
    assert_eq!(session.mac_hears(8).await, KEY_UP);
    assert_eq!(session.ended().await, Ended::ByHub);
}

#[tokio::test]
async fn a_key_reaches_the_mac_while_a_picture_waits_for_the_viewer() {
    let mut session = opened(b"RFB 003.889\n", &[], 1024).await;
    session.viewer_hears(GREETING.len()).await;
    session.viewer_says(ANSWER).await;
    session.mac_hears(1).await;
    session
        .mac
        .write_all(&vec![9; 40_000])
        .await
        .expect("a picture");
    tokio::time::sleep(Duration::from_millis(200)).await;
    session.viewer_says(&KEY).await;
    assert_eq!(session.mac_hears(8).await, KEY);
    assert_eq!(session.viewer_hears(40_000).await, vec![9; 40_000]);
}

#[tokio::test]
async fn a_message_that_a_viewer_may_not_send_ends_the_session_and_does_not_reach_the_mac() {
    // A start of Apple's High Performance mode, and an answer that is not the greeting's.
    for bad in [
        &[ANSWER, &[18, 0, 0, 1]].concat()[..],
        b"RFB 003.008\n\x01\x01",
    ] {
        let mut session = Session::mac().await;
        session.viewer_says(bad).await;
        let error = session.hub.next_of("error").await;
        assert_eq!(error.args[1], (0x0300).to_string());
        let mut heard = Vec::new();
        timeout(WAIT, session.mac.read_to_end(&mut heard))
            .await
            .expect("in time")
            .expect("closed");
        assert!(heard.is_empty() || heard == [0x81], "{heard:?}");
        assert_eq!(session.ended().await, Ended::ViewerFault);
    }
}

#[tokio::test]
async fn a_device_that_is_no_mac_or_keeps_its_clipboard_back_is_not_passed_through() {
    let kept_back: &[(&str, &str)] = &[("disable-copy", "true")];
    for (version, extra) in [(b"RFB 003.008\n", &[][..]), (b"RFB 003.889\n", kept_back)] {
        let mut session = opened(version, extra, 0).await;
        let error = session.hub.next().await.expect("an answer");
        assert_eq!(
            (error.opcode.as_str(), error.args[1].as_str()),
            ("error", "515")
        );
        assert_eq!(session.ended().await, Ended::NotPassed);
    }
}

#[tokio::test]
async fn when_the_mac_leaves_the_viewer_is_told() {
    let mut session = Session::mac().await;
    session.viewer_says(ANSWER).await;
    session.mac_hears(1).await;
    let Session {
        mut hub,
        served,
        mac,
    } = session;
    drop(mac);
    hub.next_of("disconnect").await;
    assert_eq!(served.await.expect("ended"), Ended::ByDevice);
}
