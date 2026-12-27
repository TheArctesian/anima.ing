//! Relay rules on the wire, and non-BMP text guacamole-common-js 1.5.0 misreads (R-046).

use std::time::Duration;

use guac_protocol::{Instruction, encode};
use serde_json::json;
use sqlx::PgPool;
use tokio::time::{Instant, timeout};

use crate::fleet::sessions::Protocol;

use super::{
    bench::{PASSWORD, Setup, VNC_PASSWORD, bench},
    fake_guacd::{
        Act, CONNECTION_ID, FakeGuacd, RDP_ARGS, Script, VNC_ARGS, connect_values, fake_guacd,
    },
    heard, opened,
    records::{ended, stored_text},
    socket::{decoded_as_utf16, open, open_bounded},
};

const OPCODES: [&str; 7] = [
    "size", "audio", "video", "image", "timezone", "name", "connect",
];

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn gw_010_gw_011_gw_014_ra_008_one_full_rdp_session(pool: PgPool) {
    let script = Script::Serve {
        args: RDP_ARGS,
        with_ready: "4.sync,1.7;",
    };
    let mut guacd = fake_guacd(script).await;
    let bench = bench(&pool, &guacd.address, Setup::default()).await;
    let mut client = open(&bench.url).await;
    opened(&mut client).await;
    assert_eq!(client.text().await, "4.sync,1.7;", "sent with ready (H-5)");

    // The checked address is the hostname (R-032).
    let handshake = (&mut guacd.handshake).await.unwrap();
    let opcodes: Vec<&str> = handshake.iter().map(|i| i.opcode.as_str()).collect();
    assert_eq!(opcodes, OPCODES);
    assert_eq!(handshake[0].args, ["1280", "800", "96"]);
    assert_eq!(handshake[2].args, [""; 0], "this client asked for no video");
    assert_eq!(handshake[4].args, ["Europe/Berlin"]);
    assert_eq!(handshake[5].args, ["operator"]);
    let values = connect_values(RDP_ARGS, &handshake[6]);
    assert_eq!(values["hostname"], "127.0.0.1");
    assert_eq!(values["port"], bench.rdp.port.to_string());
    assert_eq!(values["username"], "ops");
    assert_eq!(values["password"], PASSWORD);
    assert_eq!(
        values["cert-fingerprints"],
        format!("sha256:{}", bench.accepted),
        "pinned to the certificate the operator accepted (SEC-007)"
    );

    client.send("3.key,5.65307,1.1;").await;
    assert_eq!(
        heard(&mut guacd).await,
        Instruction::new("key", ["65307", "1"])
    );
    let ping = "0.,4.ping,13.1730710400000;";
    client.send(ping).await;
    assert_eq!(client.text().await, ping);
    client.send("4.size,4.1024,3.768;").await;
    assert_eq!(
        heard(&mut guacd).await,
        Instruction::new("size", ["1024", "768"])
    );

    guacd
        .act
        .send(Act::Send("4.sync,4.1234;5.mouse,1.0,1.0;".to_owned()))
        .ok();
    assert_eq!(client.text().await, "4.sync,4.1234;");
    assert_eq!(client.text().await, "5.mouse,1.0,1.0;");

    assert_eq!(client.close().await, Some(1000));
    // Escape is still down, so its release goes before the hub's `disconnect` (RA-061).
    assert_eq!(
        heard(&mut guacd).await,
        Instruction::new("key", ["65307", "0"])
    );
    assert_eq!(heard(&mut guacd).await.opcode, "disconnect");
    let ended = ended(&pool, bench.session).await;
    assert_eq!(ended.reason, "operator");
    let audit = (
        "operator".to_owned(),
        "127.0.0.1".to_owned(),
        json!({ "reason": "operator" }),
    );
    assert_eq!(ended.audits, [audit]);
    assert_eq!(ended.events.len(), 1);
    let (severity, source, device, _) = &ended.events[0];
    assert_eq!((severity.as_str(), source.as_str()), ("info", "session"));
    assert_eq!(device.as_deref(), Some("docker-host"));

    let stored = stored_text(&pool).await;
    for secret in [CONNECTION_ID, PASSWORD, bench.token.as_str()] {
        assert!(!stored.contains(secret), "stored: {secret}");
        assert!(
            client.seen.iter().all(|text| !text.contains(secret)),
            "sent: {secret}"
        );
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn gw_010_vnc_args_get_one_value_each(pool: PgPool) {
    let script = Script::Serve {
        args: VNC_ARGS,
        with_ready: "",
    };
    let guacd = fake_guacd(script).await;
    let bench = bench(&pool, &guacd.address, Setup::protocol(Protocol::Vnc)).await;
    let mut client = open(&bench.url).await;
    opened(&mut client).await;
    let handshake = guacd.handshake.await.unwrap();
    let values = connect_values(VNC_ARGS, &handshake[6]);
    assert_eq!(values["hostname"], "127.0.0.1");
    assert_eq!(values["password"], VNC_PASSWORD);
    assert_eq!(values["recording-path"], "");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_4_the_client_gets_one_nop_per_gateway_silence(pool: PgPool) {
    let silence = Duration::from_millis(200);
    let setup = Setup::route(move |route| route.timing.gateway_silence = silence);
    let (_guacd, _bench, mut client) = super::session(&pool, setup).await;
    let started = Instant::now();
    for _ in 0..3 {
        assert_eq!(client.text().await, "3.nop;");
    }
    // Each nop restarts the wait, so three take three silences, not a burst.
    assert!(started.elapsed() >= silence * 2, "{:?}", started.elapsed());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_4_guacd_traffic_holds_the_nop_back(pool: PgPool) {
    let setup = Setup::route(|route| route.timing.gateway_silence = Duration::from_millis(600));
    let (guacd, _bench, mut client) = super::session(&pool, setup).await;
    // Six syncs 200 ms apart span twice the silence; none of the gaps reaches it.
    for _ in 0..6 {
        tokio::time::sleep(Duration::from_millis(200)).await;
        guacd.act.send(Act::Send("4.sync,1.1;".to_owned())).ok();
        assert_eq!(client.text().await, "4.sync,1.1;");
    }
    assert_eq!(client.text().await, "3.nop;", "until guacd goes quiet");
}

/// The client reads nothing, and the picture is far larger than the pipe to it.
#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn a_key_reaches_the_gateway_while_a_picture_waits_for_the_client(pool: PgPool) {
    let script = Script::Serve {
        args: VNC_ARGS,
        with_ready: "",
    };
    let mut guacd = fake_guacd(script).await;
    let bench = bench(&pool, &guacd.address, Setup::protocol(Protocol::Vnc)).await;
    let mut client = open_bounded(&bench).await;
    opened(&mut client).await;
    let blob = encode(&Instruction::new("blob", ["1", &"x".repeat(6000)]));
    guacd.act.send(Act::Send(blob.repeat(20))).ok();
    tokio::time::sleep(Duration::from_millis(200)).await;
    client.send("3.key,5.65307,1.1;").await;
    let key = timeout(Duration::from_secs(2), heard(&mut guacd)).await;
    assert_eq!(
        key.expect("the key does not wait for the picture"),
        Instruction::new("key", ["65307", "1"])
    );
    for _ in 0..20 {
        assert_eq!(client.text().await, blob, "the picture comes whole");
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn gw_011_r_018_an_out_of_bounds_size_is_dropped_not_forwarded(pool: PgPool) {
    let script = Script::Serve {
        args: RDP_ARGS,
        with_ready: "",
    };
    let mut guacd = fake_guacd(script).await;
    let bench = bench(&pool, &guacd.address, Setup::default()).await;
    let mut client = open(&bench.url).await;
    opened(&mut client).await;
    client.send("4.size,4.9000,3.768;").await;
    client.send("4.size,3.800,3.600,2.47;").await;
    client.send("4.size,3.800,3.600,2.48;").await;
    assert_eq!(
        heard(&mut guacd).await,
        Instruction::new("size", ["800", "600", "48"])
    );
    client.send("4.size,1.1,4.8192;").await;
    assert_eq!(
        heard(&mut guacd).await,
        Instruction::new("size", ["1", "8192"])
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn h_3_r_039_a_message_over_64_kib_is_1002_protocol_error_and_never_reaches_guacd(
    pool: PgPool,
) {
    let (mut guacd, bench, mut client) = super::session(&pool, Setup::default()).await;
    let key = "3.key,5.65307,1.1;";
    let oversize = key.repeat(64 * 1024 / key.len() + 1);
    client.send(&oversize).await;
    assert_eq!(client.close_code().await, Some(1002));
    assert_eq!(
        heard(&mut guacd).await.opcode,
        "disconnect",
        "no key got through"
    );
    let ended = ended(&pool, bench.session).await;
    super::ended_once(&ended, "protocol_error", "warning", "127.0.0.1");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn r_039_a_text_message_that_is_not_utf_8_is_1002_protocol_error(pool: PgPool) {
    let (mut guacd, bench, mut client) = super::session(&pool, Setup::default()).await;
    client.send_unchecked_text(b"3.key,5.6530\xff,1.1;").await;
    assert_eq!(client.close_code().await, Some(1002));
    assert_eq!(heard(&mut guacd).await.opcode, "disconnect");
    let ended = ended(&pool, bench.session).await;
    super::ended_once(&ended, "protocol_error", "warning", "127.0.0.1");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_5_the_clients_disconnect_reaches_guacd_once(pool: PgPool) {
    let (mut guacd, _bench, mut client) = super::session(&pool, Setup::default()).await;
    client.send("10.disconnect;").await;
    assert_eq!(heard(&mut guacd).await.opcode, "disconnect");
    let after = timeout(Duration::from_secs(5), guacd.from_hub.recv()).await;
    assert_eq!(after.unwrap(), None, "the hub closes without a second one");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn r_046_gw_014_r_035_a_non_bmp_title_cannot_forge_client_instructions(pool: PgPool) {
    // Emoji that 1.5.0 counts twice, then the instructions 1.5.0 would read after the `;`.
    let forged = "9.clipboard,1.0,10.text/plain;4.blob,1.0,8.SGVsbG8=;3.end,1.0;\
                  5.error,13.forged detail,3.769";
    let k = forged.chars().count() + 1;
    let title = format!("{}x;{forged}", "😀".repeat(k));
    let (guacd, _bench, mut client) = super::session(&pool, Setup::default()).await;
    let name = encode(&Instruction::new("name", [title]));
    guacd.act.send(Act::Send(name)).ok();
    let read = decoded_as_utf16(&client.text().await);
    let opcodes: Vec<&str> = read.iter().map(|i| i.opcode.as_str()).collect();
    assert_eq!(opcodes, ["name"], "nothing forged reaches the client");
    let shown = format!("{}x;{forged}", "\u{FFFD}".repeat(k));
    assert_eq!(read[0].args, [shown]);
}

/// The next `count` instructions that guacd hears from the hub, as they were on the wire.
async fn heard_wires(guacd: &mut FakeGuacd, count: usize) -> Vec<String> {
    let mut wires = Vec::new();
    for _ in 0..count {
        wires.push(encode(&heard(guacd).await));
    }
    wires
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_061_the_keys_and_buttons_that_are_down_are_released_before_the_clients_disconnect(
    pool: PgPool,
) {
    let (mut guacd, _bench, mut client) = super::session(&pool, Setup::default()).await;
    client
        .send("3.key,5.65507,1.1;5.mouse,2.10,2.20,1.1;10.disconnect;")
        .await;
    let released = [
        "3.key,5.65507,1.1;",
        "5.mouse,2.10,2.20,1.1;",
        "5.mouse,2.10,2.20,1.0;",
        "3.key,5.65507,1.0;",
        "10.disconnect;",
    ];
    assert_eq!(heard_wires(&mut guacd, 5).await, released);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_061_a_client_that_drops_leaves_no_key_down_at_the_gateway(pool: PgPool) {
    let (mut guacd, _bench, mut client) = super::session(&pool, Setup::default()).await;
    client.send("3.key,5.65505,1.1;").await;
    assert_eq!(encode(&heard(&mut guacd).await), "3.key,5.65505,1.1;");
    client.drop_connection();
    let released = ["3.key,5.65505,1.0;", "10.disconnect;"];
    assert_eq!(heard_wires(&mut guacd, 2).await, released);
}
