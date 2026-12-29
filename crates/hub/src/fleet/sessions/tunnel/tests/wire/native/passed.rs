//! A client that decodes the picture of a Mac itself (RA-084, K4 Sections 2 to 5).

use guac_protocol::{Instruction, encode};
use sqlx::PgPool;
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::{TcpListener, TcpStream},
};
use tokio_tungstenite::tungstenite::http::StatusCode;

use super::{
    super::{
        fake_guacd::{Script, VNC_ARGS, fake_guacd},
        socket::{Received, open_passed},
    },
    Bench, DOCKER_HOST, Protocol, Setup, bench, decoded, native_gateway, open, opened,
};

const GREETING: &[u8] = b"RFB 003.889\n\x01\x01\0\0\0\0";
const ANSWER: &[u8] = b"RFB 003.889\n\x01\x81";
const KEY: [u8; 8] = [4, 1, 0, 0, 0, 0, 0, 0x61];
const KEY_UP: [u8; 8] = [4, 0, 0, 0, 0, 0, 0, 0x61];

/// A session on a Mac that asks for the VNC password.
async fn mac_session(pool: &PgPool, setup: Setup) -> (Bench, TcpListener) {
    let mac = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bench = bench(pool, &native_gateway().await, setup).await;
    sqlx::query("update devices.vnc_settings set port = $2, username = null where device_id = $1::text::uuid")
        .bind(DOCKER_HOST)
        .bind(i32::from(mac.local_addr().unwrap().port()))
        .execute(pool)
        .await
        .unwrap();
    (bench, mac)
}

async fn signed_in(mac: TcpListener) -> TcpStream {
    let (mut mac, _) = mac.accept().await.unwrap();
    mac.write_all(b"RFB 003.889\n\x01\x02").await.unwrap();
    mac.read_exact(&mut [0; 13]).await.unwrap();
    mac.write_all(&[7; 16]).await.unwrap();
    mac.read_exact(&mut [0; 16]).await.unwrap();
    mac.write_all(&[0; 4]).await.unwrap();
    mac
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_084_the_client_gets_the_macs_bytes_and_is_never_asked_for_the_account(pool: PgPool) {
    let (bench, mac) = mac_session(&pool, Setup::protocol(Protocol::Vnc)).await;
    let mac = tokio::spawn(signed_in(mac));
    let mut client = open_passed(&bench.url).await.unwrap();
    opened(&mut client).await;
    let mut mac = mac.await.unwrap();
    assert_eq!(client.picture(GREETING.len()).await, GREETING);
    client.send_binary(&[ANSWER, &KEY].concat()).await;
    let mut heard = [0; 9];
    mac.read_exact(&mut heard).await.unwrap();
    assert_eq!(heard[..], [&[0x81][..], &KEY].concat());

    let picture: Vec<u8> = (0..50_000_u32).map(|at| at.to_le_bytes()[0]).collect();
    mac.write_all(&picture).await.unwrap();
    assert_eq!(client.picture(picture.len()).await, picture);

    // The internal ping is answered beside the stream, and a key that is down is released.
    let ping = encode(&Instruction::new("", ["ping", "1730710400000"]));
    client.send(&ping).await;
    assert_eq!(client.text().await, ping);
    assert_eq!(client.close().await, Some(1000));
    let mut released = [0; 8];
    mac.read_exact(&mut released).await.unwrap();
    assert_eq!(released, KEY_UP);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_084_ra_033_a_view_only_session_is_not_passed_through(pool: PgPool) {
    let setup = Setup {
        view_only: true,
        ..Setup::protocol(Protocol::Vnc)
    };
    let (bench, _mac) = mac_session(&pool, setup).await;
    let refused = open_passed(&bench.url).await.err();
    assert_eq!(refused, Some(StatusCode::SERVICE_UNAVAILABLE));
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_084_ra_033_a_device_with_copying_off_is_not_passed_through(pool: PgPool) {
    let (bench, _mac) = mac_session(&pool, Setup::protocol(Protocol::Vnc)).await;
    sqlx::query("update devices.devices set transfer_copy = false where id = $1::text::uuid")
        .bind(DOCKER_HOST)
        .execute(&pool)
        .await
        .unwrap();
    let refused = open_passed(&bench.url).await.err();
    assert_eq!(refused, Some(StatusCode::SERVICE_UNAVAILABLE));
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_084_guacd_cannot_pass_the_stream_so_the_password_never_reaches_it(pool: PgPool) {
    let mut guacd = fake_guacd(Script::Serve {
        args: VNC_ARGS,
        with_ready: "",
    })
    .await;
    let bench = bench(&pool, &guacd.address, Setup::protocol(Protocol::Vnc)).await;
    let refused = open_passed(&bench.url).await.err();
    assert_eq!(refused, Some(StatusCode::SERVICE_UNAVAILABLE));
    let sent = (&mut guacd.handshake).await.unwrap_or_default();
    assert!(sent.iter().all(|sent| sent.opcode != "connect"));
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_4_a_session_that_draws_takes_no_binary_message(pool: PgPool) {
    let (bench, mac) = mac_session(&pool, Setup::protocol(Protocol::Vnc)).await;
    let _mac = tokio::spawn(signed_in(mac));
    let mut client = open(&bench.url).await;
    opened(&mut client).await;
    client.send_binary(&KEY).await;
    loop {
        match client.next().await {
            Received::Closed(code) => return assert_eq!(code, Some(1002)),
            Received::Text(text) => assert_ne!(decoded(&text).opcode, "vnc"),
            Received::Binary(_) => panic!("no picture was asked for"),
        }
    }
}
