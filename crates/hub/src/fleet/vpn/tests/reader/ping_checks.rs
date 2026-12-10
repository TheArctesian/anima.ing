//! VPN-009: the reader counts only an active Tailscale ping check of a router's device.

use sqlx::PgPool;

use super::{answering, now, reading};
use crate::{
    fleet::{
        checks::{
            self,
            config::{CheckConfig, IpVersion},
        },
        vpn::reader::read_once,
    },
    ids::{CheckId, DeviceId},
};

/// The site `home` and the device of `router-home` (100.64.0.3) of `status-idle.json`; a trigger
/// adds its RDP and VNC settings.
async fn router_device(pool: &PgPool) -> DeviceId {
    let site: uuid::Uuid = "0190a000-0000-7000-8001-000000000001".parse().unwrap();
    let device: uuid::Uuid = "0190a000-0000-7000-8002-000000000001".parse().unwrap();
    sqlx::query("insert into devices.sites (id, name, subnet) values ($1, 'home', '10.10.0.0/24')")
        .bind(site)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "insert into devices.devices (id, site_id, name, host, ip, kind, os, created_at, updated_at) \
         values ($1, $2, 'router-home', '100.64.0.3', '100.64.0.3', 'Router', 'linux', now(), now())",
    )
    .bind(device)
    .bind(site)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "insert into devices.ssh_settings (device_id, enabled, port, username, auth) \
         values ($1, false, 22, 'operator', 'private_key')",
    )
    .bind(device)
    .execute(pool)
    .await
    .unwrap();
    device.into()
}

/// A check row as the checks store writes one with no secrets; the reader only reads checks.
async fn add_check(pool: &PgPool, device: DeviceId, config: CheckConfig) -> CheckId {
    let mut stored = serde_json::to_value(&config).unwrap();
    stored.as_object_mut().unwrap().remove("type");
    let id = uuid::Uuid::now_v7();
    sqlx::query(
        "insert into checks.checks (id, device_id, type, name, config) values ($1, $2, $3, $3, $4)",
    )
    .bind(id)
    .bind(device)
    .bind(config.kind().as_sql())
    .bind(stored)
    .execute(pool)
    .await
    .unwrap();
    id.into()
}

async fn pause(pool: &PgPool, check: CheckId, paused: bool) {
    let mut conn = pool.acquire().await.unwrap();
    checks::set_paused(&mut conn, check, paused).await.unwrap();
}

async fn has_ping_check(pool: &PgPool) -> bool {
    let proxy = answering("status-idle.json").await;
    let reading = reading(pool, now());
    let mut failed = false;

    read_once(&proxy.address(), &reading, &mut failed).await;

    assert!(!failed);
    reading.feed.latest().unwrap().sites[0].has_ping_check
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn vpn_009_a_paused_ping_check_does_not_count_and_an_active_one_does(pool: PgPool) {
    let router = router_device(&pool).await;
    let icmp = CheckConfig::Icmp {
        timeout_ms: 2000,
        ip_version: IpVersion::default(),
    };
    add_check(&pool, router, icmp).await;
    assert!(!has_ping_check(&pool).await, "a check of another type");

    let ping = CheckConfig::TailscalePing {
        target: None,
        timeout_ms: 5000,
    };
    let check = add_check(&pool, router, ping).await;
    pause(&pool, check, true).await;
    assert!(
        !has_ping_check(&pool).await,
        "a paused Tailscale ping check"
    );

    pause(&pool, check, false).await;
    assert!(
        has_ping_check(&pool).await,
        "an active Tailscale ping check"
    );
}
