//! The session task owns the ticket from redeem to end, and ends the session once (MV-003,
//! SEC-002); the end's write is retried once (LOG-005).

mod waking;

use std::time::Duration;

use chrono::TimeDelta;
use guac_protocol::Instruction;
use sqlx::PgPool;
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::TcpStream,
    time::timeout,
};

use super::{
    super::super::ending::{Cause, End},
    Bench,
    bench::{
        END_WAIT, LOOPBACK, PASSWORD, Setup, address, bench, ending_within_end_wait, now,
        on_tunnel, operator,
    },
    ended_once,
    fake_guacd::{Act, FakeGuacd, RDP_ARGS, Script, fake_guacd},
    opened,
    records::ended,
    socket::open,
};
use crate::fleet::sessions::{
    Actor,
    end::{Records, Unfinished, end_session, finish},
};

async fn stalled(pool: &PgPool, setup: Setup) -> (FakeGuacd, Bench) {
    let guacd = fake_guacd(Script::StallBeforeArgs { args: RDP_ARGS }).await;
    let bench = bench(pool, &guacd.address, setup).await;
    (guacd, bench)
}

/// A raw upgrade request, kept open until the hub has sent guacd `select`.
async fn request_reaching_guacd(bench: &Bench, guacd: &mut FakeGuacd) -> TcpStream {
    let mut raw = TcpStream::connect(bench.served).await.unwrap();
    let request = format!(
        "GET /tunnel?token={} HTTP/1.1\r\nHost: {}\r\nConnection: Upgrade\r\n\
         Upgrade: websocket\r\nSec-WebSocket-Version: 13\r\n\
         Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Protocol: guacamole\r\n\r\n",
        bench.token, bench.served
    );
    raw.write_all(request.as_bytes()).await.unwrap();
    timeout(Duration::from_secs(5), &mut guacd.selected)
        .await
        .expect("the opening reaches guacd")
        .unwrap();
    raw
}

async fn status_line(raw: &mut TcpStream) -> String {
    let mut response = [0; 64];
    let read = timeout(Duration::from_secs(5), raw.read(&mut response))
        .await
        .unwrap()
        .unwrap();
    let text = String::from_utf8_lossy(&response[..read]).into_owned();
    text.lines().next().unwrap_or_default().to_owned()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn mv_003_a_client_that_leaves_during_the_opening_ends_the_session_operator(pool: PgPool) {
    // The opening would wait out the whole handshake if nothing noticed the client leave.
    let setup = Setup::route(|route| route.timing.handshake = Duration::from_secs(60));
    let (mut guacd, bench) = stalled(&pool, setup).await;
    let raw = request_reaching_guacd(&bench, &mut guacd).await;
    drop(raw);
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "operator", "info", LOOPBACK);
    assert_eq!(
        ended.events[0].3,
        "The client left before the RDP session opened."
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn sec_002_d_10_end_session_during_the_opening_sends_guacd_no_credential(pool: PgPool) {
    // `endSession` waits up to `END_WAIT` (D-10); the far longer handshake keeps a hub that
    // ignored the signal in it when guacd answers below.
    let handshake = Duration::from_secs(60);
    assert!(END_WAIT < handshake);
    let setup = Setup {
        route: Box::new(move |route| route.timing.handshake = handshake),
        ..ending_within_end_wait()
    };
    let (mut guacd, bench) = stalled(&pool, setup).await;
    let mut raw = request_reaching_guacd(&bench, &mut guacd).await;
    let by = Actor {
        operator: operator(),
        client: address("10.10.0.80"),
        at: now() + TimeDelta::seconds(5),
    };
    let row = end_session(&pool, &bench.live, bench.session, &by)
        .await
        .unwrap();
    // Only now does guacd offer `args`: a hub still in the handshake would send the credential.
    guacd.act.send(Act::Close).ok();
    let after_args = timeout(Duration::from_secs(5), guacd.handshake)
        .await
        .unwrap()
        .unwrap();
    assert!(
        after_args.iter().all(|i| i.opcode != "connect"),
        "{after_args:?}"
    );
    let mut sent = after_args.iter().flat_map(|i| &i.args);
    assert!(sent.all(|arg| !arg.contains(PASSWORD)), "no credential");
    assert!(row.end.is_some(), "the tunnel ended its row in time");
    assert_eq!(
        status_line(&mut raw).await,
        "HTTP/1.1 503 Service Unavailable"
    );
    ended_once(
        &ended(&pool, bench.session).await,
        "operator",
        "info",
        "10.10.0.80",
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn mv_003_a_session_task_that_panics_still_ends_the_session(pool: PgPool) {
    let bench = bench(&pool, "127.0.0.1:9", Setup::default()).await;
    let redeemed = bench.live.redeem(on_tunnel(&bench.token), now()).unwrap();
    let records = Records::new(&bench.route.db, &bench.route.bus, &bench.route.clock);
    let task = tokio::spawn(async move {
        let _unfinished = Unfinished::new(records, redeemed);
        panic!("the session task fails");
    });
    assert!(task.await.unwrap_err().is_panic());
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "gateway_error", "warning", LOOPBACK);
    assert_eq!(
        ended.events[0].3,
        "The hub's tunnel stopped unexpectedly and closed the RDP session."
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn d_9_a_session_task_that_panics_after_end_session_ends_with_the_enders_cause(pool: PgPool) {
    let bench = bench(&pool, "127.0.0.1:9", Setup::default()).await;
    let redeemed = bench.live.redeem(on_tunnel(&bench.token), now()).unwrap();
    let by = Actor {
        operator: operator(),
        client: address("10.10.0.80"),
        at: now() + TimeDelta::seconds(5),
    };
    bench.live.end_by(bench.session, &by);
    let records = Records::new(&bench.route.db, &bench.route.bus, &bench.route.clock);
    let task = tokio::spawn(async move {
        let _unfinished = Unfinished::new(records, redeemed);
        panic!("the session task fails after the end signal");
    });
    assert!(task.await.unwrap_err().is_panic());
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "operator", "info", "10.10.0.80");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn sec_002_known_gap_a_client_that_leaves_after_a_stray_byte_is_seen_only_at_the_wait(
    pool: PgPool,
) {
    // hyper does not notice an EOF while it holds an unread byte (issue #1).
    let setup = Setup::route(|route| route.timing.handshake = Duration::from_millis(500));
    let (mut guacd, bench) = stalled(&pool, setup).await;
    let mut raw = request_reaching_guacd(&bench, &mut guacd).await;
    raw.write_all(b"x").await.unwrap();
    drop(raw);
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "gateway_error", "warning", LOOPBACK);
    assert_eq!(
        ended.events[0].3,
        "The gateway did not open the RDP session."
    );
}

async fn fail_first_commit_on_update(pool: &PgPool) {
    for statement in [
        "create sequence public.refusals",
        "create function public.refuse_first_commit() returns trigger language plpgsql \
         as $$ begin if nextval('public.refusals') = 1 then \
         raise exception 'refused at commit'; end if; return null; end $$",
        "create constraint trigger refuse_first_commit after update on sessions.sessions \
         deferrable initially deferred for each row \
         execute function public.refuse_first_commit()",
    ] {
        sqlx::query(statement).execute(pool).await.unwrap();
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn log_005_an_end_whose_first_commit_fails_is_written_by_the_retry(pool: PgPool) {
    let bench = bench(&pool, "127.0.0.1:9", Setup::default()).await;
    let redeemed = bench.live.redeem(on_tunnel(&bench.token), now()).unwrap();
    fail_first_commit_on_update(&pool).await;
    finish(
        &Records::new(&bench.route.db, &bench.route.bus, &bench.route.clock),
        redeemed,
        &End::from(Cause::OperatorClosed),
    )
    .await;
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "operator", "info", LOOPBACK);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn drs_004_a_client_that_decodes_h264_is_named_to_the_gateway(pool: PgPool) {
    let script = Script::Serve {
        args: RDP_ARGS,
        with_ready: "",
    };
    let guacd = fake_guacd(script).await;
    let bench = bench(&pool, &guacd.address, Setup::default()).await;
    let mut client = open(&format!("{}&video=h264", bench.url)).await;
    opened(&mut client).await;
    let handshake = guacd.handshake.await.unwrap();
    assert_eq!(
        handshake[2],
        Instruction::new("video", ["video/h264"]),
        "K4 Section 3"
    );
}
