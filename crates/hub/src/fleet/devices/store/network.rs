//! The table `network_interfaces`, and the MAC address that the hub fills from it (RA-075,
//! TRL-004).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use daemon_core::readings::network::hardware_text;
use sqlx::{PgConnection, PgExecutor};

use crate::{
    fleet::devices::{
        Error, MacAddress,
        network::{InterfaceKind, NetworkInterface},
    },
    ids::DeviceId,
};

/// Replaces the stored interfaces of `id` with `found`, `[]` included.
pub(in crate::fleet::devices) async fn replace_interfaces(
    conn: &mut PgConnection,
    id: DeviceId,
    found: &[NetworkInterface],
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM devices.network_interfaces WHERE device_id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    for (position, interface) in (0_i16..).zip(found) {
        sqlx::query(
            "INSERT INTO devices.network_interfaces \
                 (device_id, position, kind, mac_address, ipv4, default_route, reported_at) \
             VALUES ($1, $2, $3, $4::text::macaddr, $5::text[]::inet[], $6, $7)",
        )
        .bind(id)
        .bind(position)
        .bind(kind_text(interface.kind))
        .bind(interface.mac.map(hardware_text))
        .bind(
            interface
                .ipv4
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
        )
        .bind(interface.default_route)
        .bind(now)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Writes `mac` as the device's reported MAC address when it has none; returns whether it did.
pub(in crate::fleet::devices) async fn fill_reported_mac(
    db: impl PgExecutor<'_>,
    id: DeviceId,
    mac: MacAddress,
) -> Result<bool, Error> {
    let done = sqlx::query(
        "UPDATE devices.devices SET mac_address = $2::text::macaddr, mac_address_reported = true \
         WHERE id = $1 AND mac_address IS NULL",
    )
    .bind(id)
    .bind(mac.to_string())
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}

#[derive(sqlx::FromRow)]
struct InterfaceRow {
    device_id: DeviceId,
    kind: String,
    mac_address: Option<String>,
    ipv4: Vec<String>,
    default_route: bool,
}

/// The device of each address that exactly one device has, as its host or on an interface.
pub(in crate::fleet::devices) async fn at_addresses(
    db: impl PgExecutor<'_>,
    addresses: &[String],
) -> Result<HashMap<String, DeviceId>, Error> {
    let rows: Vec<(String, DeviceId)> = sqlx::query_as(
        "SELECT a.address, min(d.id::text)::uuid FROM unnest($1::text[]) AS a (address) \
         JOIN devices.devices d ON d.host = a.address OR EXISTS ( \
           SELECT 1 FROM devices.network_interfaces n, unnest(n.ipv4) AS one (ip) \
           WHERE n.device_id = d.id AND host(one.ip) = a.address) \
         GROUP BY a.address HAVING count(DISTINCT d.id) = 1",
    )
    .bind(addresses)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

/// The stored interfaces of each of `ids` that has a report, in the order of the report.
pub(in crate::fleet::devices) async fn interfaces_of(
    db: impl PgExecutor<'_>,
    ids: &[DeviceId],
) -> Result<HashMap<DeviceId, Vec<NetworkInterface>>, Error> {
    let rows: Vec<InterfaceRow> = sqlx::query_as(
        "SELECT device_id, kind, mac_address::text AS mac_address, ipv4::text[] AS ipv4, \
                default_route \
         FROM devices.network_interfaces WHERE device_id = ANY($1) \
         ORDER BY device_id, position",
    )
    .bind(ids)
    .fetch_all(db)
    .await?;
    let mut found: HashMap<DeviceId, Vec<NetworkInterface>> = HashMap::new();
    for row in rows {
        let interface = NetworkInterface {
            kind: match row.kind.as_str() {
                "wired" => InterfaceKind::Wired,
                "wireless" => InterfaceKind::Wireless,
                _ => InterfaceKind::Virtual,
            },
            mac: row
                .mac_address
                .and_then(|text| text.parse::<MacAddress>().ok())
                .map(MacAddress::octets),
            ipv4: row
                .ipv4
                .iter()
                .filter_map(|text| text.parse().ok())
                .collect(),
            default_route: row.default_route,
        };
        found.entry(row.device_id).or_default().push(interface);
    }
    Ok(found)
}

const fn kind_text(kind: InterfaceKind) -> &'static str {
    match kind {
        InterfaceKind::Wired => "wired",
        InterfaceKind::Wireless => "wireless",
        InterfaceKind::Virtual => "virtual",
    }
}
