//! The device's policy on the wire (K4 Sections 4 and 7, RA-021, RA-033).

use guac_protocol::{Instruction, encode};
use sqlx::PgPool;

use crate::fleet::sessions::Protocol;

use super::{
    bench::{Bench, Setup, bench, docker_host},
    decoded,
    fake_guacd::{Act, FakeGuacd, RDP_ARGS, Script, VNC_ARGS, connect_values, fake_guacd},
    heard, opened,
    records::ended,
    socket::{Socket, open},
};

/// The shared-drive switch, which is off by default.
const DRIVE_ON: &str = "update devices.rdp_settings set shared_drive = true where device_id = $1";
/// guacd's mimetype for a shared-drive folder listing.
const LISTING: &str = "application/vnd.glyptodon.guacamole.stream-index+json";

async fn session_after(pool: &PgPool, changes: &[&str]) -> (FakeGuacd, Bench, Socket) {
    let script = Script::Serve {
        args: RDP_ARGS,
        with_ready: "",
    };
    let guacd = fake_guacd(script).await;
    let bench = bench(pool, &guacd.address, Setup::default()).await;
    for change in changes {
        sqlx::query(change)
            .bind(docker_host())
            .execute(pool)
            .await
            .unwrap();
    }
    let mut client = open(&bench.url).await;
    opened(&mut client).await;
    (guacd, bench, client)
}

async fn closes_unheard(guacd: &mut FakeGuacd, client: &mut Socket, wire: &str) {
    decoded(wire); // well formed, so only the policy can refuse it
    client.send(wire).await;
    assert_eq!(client.close_code().await, Some(1002), "{wire}");
    assert_eq!(heard(guacd).await.opcode, "disconnect", "{wire}");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_033_paste_off_guacd_sees_no_clipboard_and_the_session_stays_up(pool: PgPool) {
    let off = "update devices.devices set transfer_paste = false where id = $1";
    let (mut guacd, bench, mut client) = session_after(&pool, &[off]).await;
    let handshake = (&mut guacd.handshake).await.unwrap();
    let values = connect_values(RDP_ARGS, handshake.last().unwrap());
    assert_eq!(values["disable-paste"], "true", "guacd is the second guard");

    client
        .send("9.clipboard,1.0,10.text/plain;4.blob,1.0,12.cGFzdGVkIQ==;3.end,1.0;")
        .await;
    client.send("3.key,5.65307,1.1;").await;
    assert_eq!(
        heard(&mut guacd).await,
        Instruction::new("key", ["65307", "1"]),
        "the clipboard, its blob and its end never reach guacd"
    );
    guacd.act.send(Act::Send("4.sync,1.7;".to_owned())).ok();
    assert_eq!(client.text().await, "4.sync,1.7;");
    assert_eq!(client.close().await, Some(1000));
    assert_eq!(ended(&pool, bench.session).await.reason, "operator");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_033_copy_off_the_client_sees_no_clipboard_from_guacd(pool: PgPool) {
    let off = "update devices.devices set transfer_copy = false where id = $1";
    let (mut guacd, _bench, mut client) = session_after(&pool, &[off]).await;
    let copied = "9.clipboard,1.3,10.text/plain;4.blob,1.3,8.Y29waWVk;3.end,1.3;";
    guacd
        .act
        .send(Act::Send(format!("{copied}4.sync,1.8;")))
        .ok();
    assert_eq!(
        client.text().await,
        "4.sync,1.8;",
        "the clipboard stream is dropped"
    );
    client.send("3.key,5.65307,1.1;").await;
    assert_eq!(
        heard(&mut guacd).await.opcode,
        "key",
        "no ack is owed for it"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_021_microphone_off_no_audio_reaches_guacd(pool: PgPool) {
    let off = "update devices.rdp_settings set microphone = false where device_id = $1";
    let (mut guacd, _bench, mut client) = session_after(&pool, &[off]).await;
    closes_unheard(&mut guacd, &mut client, "5.audio,1.1,9.audio/L16;").await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_021_drive_off_put_never_reaches_guacd(pool: PgPool) {
    let off = "update devices.rdp_settings set shared_drive = false where device_id = $1";
    let (mut guacd, _bench, mut client) = session_after(&pool, &[off]).await;
    closes_unheard(
        &mut guacd,
        &mut client,
        "3.put,1.0,1.1,10.text/plain,5./a.sh;",
    )
    .await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_021_upload_off_with_the_drive_on_file_never_reaches_guacd(pool: PgPool) {
    let changes = [
        DRIVE_ON,
        "update devices.devices set transfer_upload = false where id = $1",
    ];
    let (mut guacd, _bench, mut client) = session_after(&pool, &changes).await;
    closes_unheard(&mut guacd, &mut client, "4.file,1.0,10.text/plain,4.a.sh;").await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_021_download_off_get_browses_and_guacd_hears_the_refused_file(pool: PgPool) {
    let changes = [
        DRIVE_ON,
        "update devices.devices set transfer_download = false, transfer_upload = false \
         where id = $1",
    ];
    let (mut guacd, _bench, mut client) = session_after(&pool, &changes).await;
    client.send("3.get,1.0,5./a.sh;").await;
    assert_eq!(
        heard(&mut guacd).await,
        Instruction::new("get", ["0", "/a.sh"])
    );

    let body = encode(&Instruction::new("body", ["0", "4", "text/plain", "/a.sh"]));
    let listing = encode(&Instruction::new("body", ["0", "5", LISTING, "/"]));
    let content = "4.blob,1.4,8.c2VjcmV0;3.end,1.4;";
    guacd
        .act
        .send(Act::Send(format!("{body}{content}{listing}")))
        .ok();
    assert_eq!(
        client.text().await,
        listing,
        "only the folder listing arrives"
    );
    let ack = Instruction::new(
        "ack",
        ["4", "Download is turned off for this device.", "771"],
    );
    assert_eq!(
        heard(&mut guacd).await,
        ack,
        "guacd frees the stream, not waits"
    );
    client.send("3.key,5.65307,1.1;").await;
    assert_eq!(heard(&mut guacd).await.opcode, "key");
}

async fn viewer(pool: &PgPool, protocol: Protocol, args: &'static [u8]) {
    let mut guacd = fake_guacd(Script::Serve {
        args,
        with_ready: "",
    })
    .await;
    let setup = Setup {
        protocol,
        view_only: true,
        ..Setup::default()
    };
    let bench = bench(pool, &guacd.address, setup).await;
    let mut client = open(&bench.url).await;
    opened(&mut client).await;
    let handshake = (&mut guacd.handshake).await.unwrap();
    let values = connect_values(args, handshake.last().unwrap());
    for restricted in ["read-only", "disable-copy", "disable-paste"] {
        assert_eq!(values[restricted], "true");
    }
    verify_viewer_frames(&mut guacd, &mut client).await;
}

async fn verify_viewer_frames(guacd: &mut FakeGuacd, client: &mut Socket) {
    client
        .send(concat!(
            "3.key,2.97,1.1;",
            "5.mouse,2.20,2.20,1.1;",
            "5.touch,1.0,2.20,2.20,1.1,1.1,1.0,1.1;",
            "4.size,4.1024,3.768;",
            "9.clipboard,1.0,10.text/plain;4.blob,1.0,4.YQ==;3.end,1.0;",
            "4.sync,1.1;"
        ))
        .await;
    assert_eq!(heard(guacd).await, Instruction::new("sync", ["1"]));

    guacd
        .act
        .send(Act::Send("4.size,1.0,2.64,2.48;4.sync,1.2;".to_owned()))
        .unwrap();
    assert_eq!(client.text().await, "4.size,1.0,2.64,2.48;");
    assert_eq!(client.text().await, "4.sync,1.2;");
    client.send("10.disconnect;").await;
    assert_eq!(client.close_code().await, Some(1000));
    assert_eq!(heard(guacd).await.opcode, "disconnect");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn rdp_viewer_receives_the_display_without_controlling_it(pool: PgPool) {
    viewer(&pool, Protocol::Rdp, RDP_ARGS).await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn vnc_viewer_receives_the_display_without_controlling_it(pool: PgPool) {
    viewer(&pool, Protocol::Vnc, VNC_ARGS).await;
}
