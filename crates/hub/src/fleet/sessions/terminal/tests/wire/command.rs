//! A session that runs one command (K4 Section 8.8, RA-091).

use serde_json::Value;
use sqlx::PgPool;

use super::{
    bench::{Bench, Setup, bench},
    fake_ssh::{Heard, Script},
    socket::{self, Received, Socket},
};
use crate::fleet::sessions::{
    Error, Protocol, StartRequest, start,
    start::MAX_COMMAND_BYTES,
    tests::fixture::{LOOPBACK, address, ended, operator, request, stored_text},
};

async fn running(pool: &PgPool, command: &str) -> (Bench, Socket) {
    let mut bench = bench(pool, Setup::command(command)).await;
    let client = socket::open(&bench.url).await;
    let heard = bench.ssh.next_after_sign_in().await;
    assert_eq!(heard, Heard::Exec(command.to_owned()), "no PTY, no shell");
    (bench, client)
}

async fn start_audit(pool: &PgPool) -> Value {
    sqlx::query_scalar("select change from events.audit_log where action = 'start'")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_091_a_command_gives_both_outputs_apart_its_status_and_an_audit_entry(pool: PgPool) {
    let (mut bench, mut client) = running(&pool, "grep -c x -").await;
    client.send_binary(b"typed input").await;
    assert_eq!(
        bench.ssh.next().await,
        Heard::Input(b"typed input".to_vec())
    );
    client.send(r#"{"type":"eof"}"#).await;
    assert_eq!(bench.ssh.next().await, Heard::Eof);

    bench.ssh.say(b"the output").await;
    assert_eq!(
        client.next().await,
        Received::Binary(b"\x01the output".to_vec())
    );
    bench.ssh.complain(b"the complaint").await;
    assert_eq!(
        client.next().await,
        Received::Binary(b"\x02the complaint".to_vec())
    );
    bench.ssh.exit_with(3).await;
    assert_eq!(
        client.next().await,
        Received::Text(r#"{"type":"exit","status":3}"#.to_owned())
    );
    assert_eq!(
        client.ended().await,
        ("REMOTE_CLOSED".to_owned(), Some(1000))
    );
    assert_eq!(ended(&pool, bench.session).await.reason, "remote_closed");

    assert_eq!(start_audit(&pool).await["command"], "grep -c x -");
    let stored = stored_text(&pool).await;
    for content in ["typed input", "the output", "the complaint"] {
        assert!(!stored.contains(content), "RA-008: {content} is not kept");
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_091_the_audit_entry_hides_a_known_secret_and_the_device_gets_it(pool: PgPool) {
    let command = "API_TOKEN=hunter2hunter2 deploy --now";
    let (_bench, _client) = running(&pool, command).await;
    let kept = start_audit(&pool).await["command"].to_string();
    assert!(!kept.contains("hunter2"), "{kept}");
    assert!(kept.contains("deploy --now"), "{kept}");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_091_a_terminal_size_is_refused_in_a_command_session(pool: PgPool) {
    let (_bench, mut client) = running(&pool, "uptime").await;
    client.resize(80, 24).await;
    assert_eq!(
        client.ended().await,
        ("PROTOCOL_ERROR".to_owned(), Some(1002))
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_091_the_end_of_input_is_refused_in_a_shell(pool: PgPool) {
    let (_bench, mut client) = super::session(&pool, Setup::default()).await;
    client.send(r#"{"type":"eof"}"#).await;
    assert_eq!(
        client.ended().await,
        ("PROTOCOL_ERROR".to_owned(), Some(1002))
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_091_a_device_that_refuses_the_command_ends_the_session(pool: PgPool) {
    let setup = Setup {
        script: Script::default(),
        ..Setup::command("uptime")
    };
    let bench = bench(&pool, setup).await;
    let mut client = socket::open(&bench.url).await;
    assert_eq!(
        client.ended().await,
        ("GATEWAY_ERROR".to_owned(), Some(1011))
    );
    assert_eq!(
        ended(&pool, bench.session).await.events[0].3,
        "The device refused to run the command, so the hub closed the SSH session."
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_091_a_command_the_hub_cannot_run_starts_no_session(pool: PgPool) {
    let bench = bench(&pool, Setup::default()).await;
    let long = "x".repeat(MAX_COMMAND_BYTES + 1);
    let refusals = [
        (Protocol::Ssh, "  "),
        (Protocol::Ssh, "a\0b"),
        (Protocol::Ssh, long.as_str()),
    ];
    for (protocol, command) in refusals {
        let asked = StartRequest {
            protocol,
            command: Some(command.to_owned()),
            ..request()
        };
        let terminal = &bench.terminal;
        let refused = start(
            &terminal.db,
            &terminal.clock,
            &bench.live,
            &operator(),
            address(LOOPBACK),
            asked,
        )
        .await;
        let Err(Error::Validation(fields)) = refused else {
            panic!("{command:.10?} was accepted");
        };
        assert_eq!(fields[0].field, "command");
    }
}
