//! The consent at the machine of a public route (K10 version 0.7, Sections 4 and 6.4.2;
//! OD-HOST-43, R-390, SF-391). Only the claim of the device sets it, from its member
//! `publicPorts`, which the applications program answers from the setting "Public ports" that only
//! the administrator writes. No API key, builder token, tool of `anima mcp` or GraphQL field sets
//! it. Each change writes one audit entry with the route, the device and the new value.
//!
//! A claim with no member leaves the consent as it is: the hub gets claims of other kinds of work
//! from the same device, which do not carry it. A consent that no claim renews is lost after
//! [`CONSENT_LASTS`] ([`lapse`]), and [`Route::waits`] reads its age, so a route never serves on a
//! consent older than that even before the lapse is written.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use daemon_core::wire::PublicPort;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Error, model::CONSENT_LASTS};
use crate::{
    fleet::events::{
        AuditAction, AuditTarget, Bus, ClientAddr, Operator, Severity, Source, Trail, TrailEntry,
    },
    ids::{DeviceId, RouteId},
};

#[derive(sqlx::FromRow)]
struct Public {
    id: RouteId,
    name: String,
    application_id: Uuid,
    device_id: DeviceId,
    device_name: String,
    port: Option<i32>,
    machine_consent: bool,
}

/// Sets the consent of each public route of `device` from `ports`, the member `publicPorts` of
/// its claim, then writes the lapse of each other consent that no claim renewed (K10 Section 4).
/// Runs in the transaction of the claim.
///
/// # Errors
/// `Database` when a row or an audit entry cannot be written; the claim is then rolled back.
pub async fn at_claim(
    conn: &mut PgConnection,
    bus: &Bus,
    (device, ports): (DeviceId, &[PublicPort]),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<(), Error> {
    let listed: HashSet<(Uuid, u16)> = ports
        .iter()
        .map(|entry| (entry.application, entry.port))
        .collect();
    let routes: Vec<Public> =
        sqlx::query_as(&format!("{SELECT} AND r.device_id = $1 FOR UPDATE OF r"))
            .bind(device)
            .fetch_all(&mut *conn)
            .await?;
    for route in routes {
        let given = route
            .port
            .and_then(|port| u16::try_from(port).ok())
            .is_some_and(|port| listed.contains(&(route.application_id, port)));
        sqlx::query(
            "UPDATE routes.route SET machine_consent = $2, \
             machine_consent_at = CASE WHEN $2 THEN $3 ELSE machine_consent_at END WHERE id = $1",
        )
        .bind(route.id)
        .bind(given)
        .bind(now)
        .execute(&mut *conn)
        .await?;
        if given != route.machine_consent {
            let state = if given {
                Consent::Given
            } else {
                Consent::Withdrawn
            };
            write(conn, bus, (&route, state), (client, now)).await?;
        }
    }
    lapse(conn, bus, now).await
}

/// Takes the consent from each public route whose last renewal is [`CONSENT_LASTS`] old or more,
/// with an audit entry for each.
///
/// # Errors
/// `Database`.
pub async fn lapse(conn: &mut PgConnection, bus: &Bus, now: DateTime<Utc>) -> Result<(), Error> {
    let routes: Vec<Public> = sqlx::query_as(&format!(
        "{SELECT} AND r.machine_consent \
         AND (r.machine_consent_at IS NULL OR r.machine_consent_at <= $1) FOR UPDATE OF r"
    ))
    .bind(now - CONSENT_LASTS)
    .fetch_all(&mut *conn)
    .await?;
    for route in routes {
        sqlx::query("UPDATE routes.route SET machine_consent = false WHERE id = $1")
            .bind(route.id)
            .execute(&mut *conn)
            .await?;
        write(conn, bus, (&route, Consent::Lost), (HUB, now)).await?;
    }
    Ok(())
}

/// The hub writes a lapse itself; no claim of a device does.
const HUB: ClientAddr = ClientAddr(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));

#[derive(Clone, Copy)]
enum Consent {
    Given,
    Withdrawn,
    Lost,
}

const SELECT: &str = "SELECT r.id, r.name, r.application_id, r.device_id, d.name AS device_name, \
                             r.port, r.machine_consent \
                      FROM routes.route r JOIN devices.devices d ON d.id = r.device_id \
                      WHERE r.access = 'public'";

async fn write(
    conn: &mut PgConnection,
    bus: &Bus,
    (route, consent): (&Public, Consent),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<(), Error> {
    let given = matches!(consent, Consent::Given);
    let state = match consent {
        Consent::Given => "given",
        Consent::Withdrawn => "withdrawn",
        Consent::Lost => "lost: no claim renewed it",
    };
    let entry = TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((route.device_id, route.device_name.clone())),
        message: format!("The consent at the machine for {} is {state}.", route.name),
        action: AuditAction::Update,
        target: AuditTarget::Device(route.device_id),
        change: json!({
            "routeId": route.id.to_string(),
            "name": route.name,
            "applicationId": route.application_id.to_string(),
            "port": route.port,
            "machineConsent": given,
        }),
    };
    Trail::new(bus, (Operator::hub(), client), now)
        .write(conn, entry)
        .await
        .map_err(Error::Trail)
}
