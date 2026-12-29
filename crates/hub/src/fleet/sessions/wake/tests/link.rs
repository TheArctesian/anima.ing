//! TRL-004: a device of the link on the network of the device sends the packet first; the hub
//! goes on to the wake relay when none does. Against a fake control socket and a fake dial socket
//! of the link, in one folder as `anima-link` keeps them.

use std::{
    collections::HashMap,
    fs,
    os::unix::fs::PermissionsExt as _,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use chrono::TimeDelta;
use sqlx::PgPool;
use tokio::{
    io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader},
    net::{UnixListener, UnixStream},
};

use super::{
    MAC, PVE, READ, assert_stored_quiet, events, execs, exiting, one_error_event, pve, relay,
    set_relay, woken_through,
};
use crate::fleet::{
    sessions::{
        WakeError, WakeRoute,
        tests::fixture::{DOCKER_HOST, now},
        wake::link::MAX_SENDERS,
    },
    ssh::tests::{Bench, reaching},
};

/// The link addresses of two devices of the fixture: `ollama` and `backup-02`.
const OLLAMA: (&str, &str) = ("0190a000-0000-7000-8002-000000000003", "fd41:4e49:4d41::7");
const BACKUP: (&str, &str) = ("0190a000-0000-7000-8002-000000000008", "fd41:4e49:4d41::8");

const SENT_BY_OLLAMA: &str =
    "Sent a Wake-on-LAN packet through ollama, a device of the link on the same network.";

/// The fake link: what its dial socket heard, and its answer for each link address.
struct Link {
    _folder: tempfile::TempDir,
    control: PathBuf,
    dial: PathBuf,
    heard: Arc<Mutex<Vec<String>>>,
}

/// `present` lists each link address with the seconds since its last sign; `words` is the
/// answer of the dial socket for each link address.
fn link(present: &[(&str, i64)], words: &[(&'static str, &'static str)]) -> Link {
    let folder = tempfile::tempdir().unwrap();
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let control = folder.path().join("control.sock");
    let dial = folder.path().join("dial.sock");
    let listed: Vec<String> = present
        .iter()
        .map(|(address, ago)| {
            let seen = (now() - TimeDelta::seconds(*ago)).to_rfc3339();
            format!(
                r#"{{"key":"nodekey:{ago}","fingerprint":"1a2b","name":"n","address":"{address}","expires":"2030-08-03T12:00:00Z","streams":0,"path":"direct","seen":"{seen}"}}"#
            )
        })
        .collect();
    let reply = format!(r#"{{"ok":true,"result":[{}]}}"#, listed.join(",")) + "\n";
    serve(bind(&control), move |_| reply.clone());
    let heard = Arc::new(Mutex::new(Vec::new()));
    let words: HashMap<&str, &str> = words.iter().copied().collect();
    let recorded = Arc::clone(&heard);
    serve(bind(&dial), move |line| {
        recorded.lock().unwrap().push(line.to_owned());
        let address = line.split(' ').nth(1).unwrap_or_default();
        format!(
            "{}\n",
            words.get(address).copied().unwrap_or("not_connected")
        )
    });
    Link {
        _folder: folder,
        control,
        dial,
        heard,
    }
}

fn bind(path: &std::path::Path) -> UnixListener {
    let listener = UnixListener::bind(path).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    listener
}

/// Answers each line of each connection; the dial socket then ends the connection.
fn serve(listener: UnixListener, answer: impl Fn(&str) -> String + Send + Sync + 'static) {
    let answer: Arc<dyn Fn(&str) -> String + Send + Sync> = Arc::new(answer);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(answered(stream, Arc::clone(&answer)));
        }
    });
}

async fn answered(stream: UnixStream, answer: Arc<dyn Fn(&str) -> String + Send + Sync>) {
    let (read, mut write) = stream.into_split();
    let mut lines = BufReader::new(read).lines();
    if let Ok(Some(line)) = lines.next_line().await {
        let _ = write.write_all(answer(&line).as_bytes()).await;
    }
}

async fn on_link(pool: &PgPool, (device, address): (&str, &str)) {
    sqlx::query("update devices.devices set host = $2 where id = $1::uuid")
        .bind(device)
        .bind(address)
        .execute(pool)
        .await
        .unwrap();
}

/// One wired interface with the default route on `network`, as a daemon reports it.
async fn reported(pool: &PgPool, device: &str, network: &str) {
    sqlx::query(
        "insert into devices.network_interfaces \
             (device_id, position, kind, ipv4, default_route, reported_at) \
         values ($1::uuid, 0, 'wired', array[$2::inet], true, now())",
    )
    .bind(device)
    .bind(network)
    .execute(pool)
    .await
    .unwrap();
}

/// `pve-01` and `ollama` on 192.168.1.0/24, `ollama` on the link.
async fn neighbours(pool: &PgPool, answer: crate::fleet::ssh::tests::Answer) -> Bench {
    let bench = relay(pool, answer).await;
    reported(pool, PVE, "192.168.1.20/24").await;
    reported(pool, OLLAMA.0, "192.168.1.30/24").await;
    on_link(pool, OLLAMA).await;
    bench
}

async fn woken_by(
    bench: &Bench,
    link: &Link,
) -> Result<crate::fleet::sessions::WakeSent, WakeError> {
    let policy = reaching().reaching_link(Some(link.dial.clone()));
    woken_through(bench, (&policy, Some(&link.control)), pve()).await
}

fn heard(link: &Link) -> Vec<String> {
    link.heard.lock().unwrap().clone()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn trl_004_a_device_of_the_link_on_the_same_network_sends_the_packet(pool: PgPool) {
    let bench = neighbours(&pool, exiting(0)).await;
    let link = link(&[(OLLAMA.1, 10)], &[(OLLAMA.1, "ok")]);
    let sent = woken_by(&bench, &link).await.unwrap();
    assert_eq!(sent.route, WakeRoute::LinkDevice);
    assert_eq!(sent.relay.to_string(), OLLAMA.0);
    assert_eq!(sent.relay_name, "ollama");
    assert_eq!(heard(&link), [format!("wake {} {MAC}", OLLAMA.1)]);
    assert_eq!(bench.server.connections(), 0, "the relay was not asked");
    let info = (
        "info".to_owned(),
        "session".to_owned(),
        Some("pve-01".to_owned()),
        SENT_BY_OLLAMA.to_owned(),
    );
    assert_eq!(events(&pool).await, [info]);
    assert_stored_quiet(&bench).await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn trl_004_an_older_device_link_that_times_out_leaves_the_packet_to_the_relay(pool: PgPool) {
    let bench = neighbours(&pool, exiting(0)).await;
    let link = link(&[(OLLAMA.1, 10)], &[(OLLAMA.1, "timeout")]);
    let sent = woken_by(&bench, &link).await.unwrap();
    assert_eq!(sent.route, WakeRoute::SiteRelay);
    assert_eq!(sent.relay.to_string(), DOCKER_HOST);
    assert_eq!(heard(&link).len(), 1);
    assert_eq!(
        execs(&bench.server),
        [READ.to_owned(), format!("wakeonlan {MAC}")]
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn trl_004_the_next_device_is_asked_after_a_refusal(pool: PgPool) {
    let bench = neighbours(&pool, exiting(0)).await;
    reported(&pool, BACKUP.0, "192.168.1.31/24").await;
    on_link(&pool, BACKUP).await;
    let link = link(
        &[(OLLAMA.1, 10), (BACKUP.1, 10)],
        &[(BACKUP.1, "refused"), (OLLAMA.1, "ok")],
    );
    let sent = woken_by(&bench, &link).await.unwrap();
    assert_eq!(sent.relay_name, "ollama");
    assert_eq!(
        heard(&link),
        [
            format!("wake {} {MAC}", BACKUP.1),
            format!("wake {} {MAC}", OLLAMA.1)
        ],
        "by name: backup-02 before ollama"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn trl_004_with_no_device_and_no_relay_the_sentence_says_both(pool: PgPool) {
    let bench = neighbours(&pool, exiting(0)).await;
    set_relay(&pool, None).await;
    let link = link(&[(OLLAMA.1, 10)], &[(OLLAMA.1, "not_connected")]);
    let error = woken_by(&bench, &link).await.unwrap_err();
    assert!(
        matches!(&error, WakeError::AfterLink(relayed) if matches!(**relayed, WakeError::NoRelay))
    );
    one_error_event(
        &pool,
        "No Wake-on-LAN packet was sent: the device's site has no wake relay. Choose one in the \
         site's settings. The devices of the link on its network did not send it either.",
    )
    .await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn trl_004_a_device_on_another_network_or_gone_from_the_link_is_not_asked(pool: PgPool) {
    let bench = relay(&pool, exiting(0)).await;
    reported(&pool, PVE, "192.168.1.20/24").await;
    reported(&pool, OLLAMA.0, "192.168.2.30/24").await;
    on_link(&pool, OLLAMA).await;
    reported(&pool, BACKUP.0, "192.168.1.31/24").await;
    on_link(&pool, BACKUP).await;
    let link = link(&[(OLLAMA.1, 10), (BACKUP.1, 120)], &[]);
    let sent = woken_by(&bench, &link).await.unwrap();
    assert_eq!(sent.route, WakeRoute::SiteRelay);
    assert_eq!(heard(&link), Vec::<String>::new());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn trl_004_a_device_with_no_report_asks_no_device_of_the_link(pool: PgPool) {
    let bench = relay(&pool, exiting(0)).await;
    reported(&pool, OLLAMA.0, "192.168.1.30/24").await;
    on_link(&pool, OLLAMA).await;
    let link = link(&[(OLLAMA.1, 10)], &[(OLLAMA.1, "ok")]);
    let sent = woken_by(&bench, &link).await.unwrap();
    assert_eq!(sent.route, WakeRoute::SiteRelay);
    assert_eq!(heard(&link), Vec::<String>::new());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn trl_004_at_most_three_devices_are_asked_by_name_and_never_the_device_itself(pool: PgPool) {
    let bench = relay(&pool, exiting(0)).await;
    reported(&pool, PVE, "192.168.1.20/24").await;
    on_link(&pool, (PVE, "fd41:4e49:4d41::1")).await;
    // ollama, pihole, jellyfin, truenas and backup-02 of the fixture.
    let others = [
        (3, "ollama"),
        (5, "pihole"),
        (6, "jellyfin"),
        (7, "truenas"),
        (8, "backup-02"),
    ];
    let mut present = vec![("fd41:4e49:4d41::1".to_owned(), 5)];
    for (number, _) in others {
        let id = format!("0190a000-0000-7000-8002-{number:012x}");
        let address = format!("fd41:4e49:4d41::{number}");
        reported(&pool, &id, &format!("192.168.1.{number}/24")).await;
        on_link(&pool, (&id, &address)).await;
        present.push((address, 5));
    }
    let present: Vec<(&str, i64)> = present.iter().map(|(a, ago)| (a.as_str(), *ago)).collect();
    let link = link(&present, &[]);
    let sent = woken_by(&bench, &link).await.unwrap();
    assert_eq!(
        sent.route,
        WakeRoute::SiteRelay,
        "each asked device said not_connected"
    );
    let asked: Vec<String> = ["8", "6", "3"]
        .iter()
        .map(|number| format!("wake fd41:4e49:4d41::{number} {MAC}"))
        .collect();
    assert_eq!(heard(&link), asked, "backup-02, jellyfin and ollama");
    assert_eq!(asked.len(), MAX_SENDERS);
}
