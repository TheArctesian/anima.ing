//! RA-031, D-4, CHK-012, LOG-005: one `wakeonlan` exec per wake; no MAC address or relay output in the process log (LOG-007).

use sqlx::PgPool;

use super::{
    Answer, Heard, MAC, READ, assert_quiet, assert_stored_quiet, events, execs, exiting,
    one_error_event, pve, refused, relay, woken,
};
use crate::fleet::{
    events::process_log,
    sessions::{
        WakeError, WakeRoute,
        tests::fixture::{
            Capture, DOCKER_HOST, LOOPBACK, docker_host, move_device, now, stored_text,
        },
    },
    ssh::{
        LinkError,
        tests::{SEED, serve},
    },
};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_031_a_relay_with_no_broadcast_address_runs_wakeonlan_once_with_the_devices_mac(
    pool: PgPool,
) {
    let bench = relay(&pool, exiting(0)).await;
    let sent = woken(&bench, pve()).await.unwrap();
    assert_eq!(sent.sent_at, now());
    assert_eq!(sent.relay, docker_host());
    assert_eq!(sent.relay_name, "docker-host");
    assert_eq!(sent.route, WakeRoute::SiteRelay);
    let line = format!("wakeonlan {MAC}");
    assert_eq!(
        bench.server.requests(),
        [
            Heard::Auth("password"),
            Heard::Session,
            Heard::Exec(READ.to_owned()),
            Heard::Session,
            Heard::Exec(line)
        ],
        "the read found no address in the relay's output, so one packet goes as before"
    );
    assert_eq!(bench.server.connections(), 1);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn log_005_a_sent_packet_writes_one_info_event_naming_the_relay(pool: PgPool) {
    let bench = relay(&pool, exiting(0)).await;
    woken(&bench, pve()).await.unwrap();
    let info = (
        "info".to_owned(),
        "session".to_owned(),
        Some("pve-01".to_owned()),
        "Sent a Wake-on-LAN packet through the wake relay docker-host.".to_owned(),
    );
    assert_eq!(events(&pool).await, [info]);
    assert_stored_quiet(&bench).await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn d_4_a_non_zero_exit_status_is_not_sent(pool: PgPool) {
    let bench = relay(&pool, exiting(1)).await;
    assert!(matches!(refused(&bench).await, WakeError::NotSent));
    assert_eq!(
        execs(&bench.server),
        [READ.to_owned(), format!("wakeonlan {MAC}")]
    );
    one_error_event(
        &pool,
        "No Wake-on-LAN packet was sent: wakeonlan failed on the wake relay. Check that it is \
         installed there.",
    )
    .await;
    assert_stored_quiet(&bench).await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn d_4_a_command_with_no_exit_status_is_not_sent(pool: PgPool) {
    let bench = relay(&pool, Answer::NoStatus).await;
    assert!(matches!(refused(&bench).await, WakeError::NotSent));
    assert_eq!(execs(&bench.server).len(), 2);
    one_error_event(
        &pool,
        "No Wake-on-LAN packet was sent: wakeonlan failed on the wake relay. Check that it is \
         installed there.",
    )
    .await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn d_4_a_relay_that_refuses_the_command_sends_nothing(pool: PgPool) {
    let bench = relay(&pool, Answer::Refuse).await;
    assert!(matches!(
        refused(&bench).await,
        WakeError::Link(LinkError::CommandRefused)
    ));
    one_error_event(
        &pool,
        "No Wake-on-LAN packet was sent: the wake relay refused to run wakeonlan.",
    )
    .await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn log_007_sec_009_no_mac_address_or_relay_output_reaches_the_process_log(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    // A second registered dispatcher stops another test thread from disabling these callsites.
    let _second = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    tracing::info!("log_007 capture marker");

    // No event holds a MAC address (LOG-005 names the relay only), so no log line may either.
    let bench = relay(&pool, exiting(1)).await;
    assert!(matches!(refused(&bench).await, WakeError::NotSent));
    let echoing = serve(SEED, Answer::Echo).await;
    move_device(&pool, LOOPBACK, echoing.port).await;
    woken(&bench, pve()).await.unwrap();
    assert_eq!(
        execs(&echoing),
        [READ.to_owned(), format!("wakeonlan {MAC}")]
    );

    let log = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(
        log.contains("log_007 capture marker"),
        "the capture works: {log}"
    );
    assert_quiet(&log, &bench.server);
    assert_quiet(&log, &echoing);
}

/// A Linux relay's `ip -4 -o addr show`: two local networks, a container network and a VPN.
const RELAY_ADDRESSES: &str = "\
1: lo    inet 127.0.0.1/8 scope host lo\\       valid_lft forever preferred_lft forever
2: eth0    inet 192.168.1.5/24 brd 192.168.1.255 scope global eth0\\       valid_lft forever
3: wlan0    inet 10.0.0.9/16 brd 10.0.255.255 scope global wlan0\\       valid_lft forever
4: docker0    inet 172.17.0.1/16 brd 172.17.255.255 scope global docker0\\       valid_lft forever
5: tailscale0    inet 100.101.1.2/32 scope global tailscale0\\       valid_lft forever
";

async fn relay_system(pool: &PgPool, os: &str) {
    sqlx::query("update devices.devices set os = $2 where id = $1::uuid")
        .bind(DOCKER_HOST)
        .bind(os)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_075_the_relay_sends_once_to_the_broadcast_address_of_each_local_network(pool: PgPool) {
    let listed = Answer::Exit {
        stdout: RELAY_ADDRESSES.as_bytes().to_vec(),
        stderr: Vec::new(),
        status: 0,
    };
    let bench = relay(&pool, listed).await;
    let sent = woken(&bench, pve()).await.unwrap();
    assert_eq!(sent.route, WakeRoute::SiteRelay);
    assert_eq!(
        execs(&bench.server),
        [
            READ.to_owned(),
            format!("wakeonlan -i 192.168.1.255 {MAC}"),
            format!("wakeonlan -i 10.0.255.255 {MAC}"),
        ],
        "no packet to the container network, the VPN or loopback"
    );
    let stored = stored_text(&pool).await;
    for address in ["192.168.1.255", "10.0.255.255", "192.168.1.5"] {
        assert!(!stored.contains(address), "LOG-007: {address} in {stored}");
    }
    assert_stored_quiet(&bench).await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn ra_075_a_relay_that_is_a_mac_reads_ifconfig_and_a_windows_relay_reads_nothing(
    pool: PgPool,
) {
    let bench = relay(&pool, exiting(0)).await;
    relay_system(&pool, "macos").await;
    woken(&bench, pve()).await.unwrap();
    assert_eq!(
        execs(&bench.server),
        ["ifconfig".to_owned(), format!("wakeonlan {MAC}")]
    );
    relay_system(&pool, "windows").await;
    woken(&bench, pve()).await.unwrap();
    assert_eq!(execs(&bench.server).len(), 3);
    assert_eq!(execs(&bench.server)[2], format!("wakeonlan {MAC}"));
}
