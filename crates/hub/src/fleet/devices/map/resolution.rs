//! One snapshot of automatic positions for both display and pin removal.
use super::{DateTime, DeviceId, DeviceMapEntry, ID, PgConnection, TimeDelta, Utc, Uuid};

use anima_location::physical::{Donor, Position, consensus};
use daemon_core::wire::{
    LocationFix, LocationReport, LocationSource,
    resolution::{Evidence, Provenance, RETENTION, resolve},
};
use std::collections::HashMap;

#[derive(sqlx::FromRow)]
struct Row {
    automatic_location: bool,
    device_id: DeviceId,
    name: Option<String>,
    pin_name: Option<String>,
    pin_latitude: Option<f64>,
    pin_longitude: Option<f64>,
    category: Option<String>,
    source: Option<String>,
    observed_at: Option<DateTime<Utc>>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    accuracy: Option<f64>,
    capable: Option<bool>,
    seen_at: Option<DateTime<Utc>>,
    capable_since: Option<DateTime<Utc>>,
    withdrawn: bool,
    share_location: bool,
    enrolled: Option<DeviceId>,
    token: Option<Vec<u8>>,
    network_at: Option<DateTime<Utc>>,
    joined_at: Option<DateTime<Utc>>,
    signed_fix_at: Option<DateTime<Utc>>,
    site_lat: Option<f64>,
    site_lon: Option<f64>,
    site_radius: Option<f64>,
}

impl Row {
    fn status(&self, now: DateTime<Utc>) -> &'static str {
        if !self.automatic_location {
            "disabled"
        } else if self.withdrawn {
            "withdrawn"
        } else if let Some(at) = self.observed_at {
            if at > now - TimeDelta::minutes(5) {
                "current"
            } else {
                "last-known"
            }
        } else if self.enrolled.is_none() {
            "unavailable"
        } else if self.seen_at.is_none() {
            "waiting"
        } else if self.capable == Some(false) {
            "unsupported"
        } else if self.seen_at <= Some(now - TimeDelta::minutes(5))
            || self
                .capable_since
                .is_some_and(|since| since <= now - TimeDelta::minutes(5))
        {
            "unavailable"
        } else {
            "waiting"
        }
    }

    fn report(&self) -> Option<LocationReport> {
        let source = match self.source.as_deref()? {
            "gps" => LocationSource::Gps,
            "system" => LocationSource::System,
            "cloud" => LocationSource::Cloud,
            "network" => LocationSource::Network,
            _ => return None,
        };
        Some(LocationReport {
            at: self.observed_at?,
            fix: Some(LocationFix {
                source,
                latitude: self.latitude?,
                longitude: self.longitude?,
                accuracy: self.accuracy?,
            }),
        })
    }

    fn site(&self) -> Option<LocationFix> {
        if !self.automatic_location || self.withdrawn {
            return None;
        }
        Some(LocationFix {
            source: LocationSource::System,
            latitude: self.site_lat?,
            longitude: self.site_lon?,
            accuracy: self.site_radius?,
        })
    }

    fn entry(self, now: DateTime<Utc>, network: Option<&Network>) -> DeviceMapEntry {
        let direct = self.report();
        let evidence = Evidence {
            reports: direct.as_slice(),
            inherited: network.and_then(|group| group.inherit(&self)),
            verified_site: self.site(),
            ..Evidence::default()
        };
        let point = resolve(now, &evidence).automatic;
        let status = match point {
            Some(p) if p.stale => "last-known",
            Some(p) if p.provenance == Provenance::VerifiedSite => "assigned",
            Some(_) => "current",
            None => self.status(now),
        };
        let expires_at = point.and_then(|p| {
            let at = p.observed_at?;
            let expiry = at
                + if p.stale {
                    RETENTION
                } else {
                    TimeDelta::minutes(5)
                };
            Some(if p.provenance == Provenance::Inherited {
                expiry.min(self.network_at?.min(network?.earliest_expiry?) + TimeDelta::minutes(2))
            } else {
                expiry
            })
        });
        DeviceMapEntry {
            automatic_location: self.automatic_location,
            device_id: ID(self.device_id.to_string()),
            group_name: self.name,
            pin_name: self.pin_name,
            pin_latitude: self.pin_latitude,
            pin_longitude: self.pin_longitude,
            category: self.category,
            source: point.map(|p| p.provenance.label().to_owned()),
            observed_at: point.and_then(|p| p.observed_at),
            latitude: point.map(|p| p.fix.latitude),
            longitude: point.map(|p| p.fix.longitude),
            accuracy: point.map(|p| p.fix.accuracy),
            location_status: status.to_owned(),
            expires_at,
            share_location: self.share_location,
            inherited: point.is_some_and(|p| p.provenance == Provenance::Inherited),
            confidence: point.map_or("unknown", |p| p.confidence()).to_owned(),
        }
    }
}

pub(super) async fn entries(
    db: &mut PgConnection,
    now: DateTime<Utc>,
    ids: Option<&[Uuid]>,
) -> sqlx::Result<Vec<DeviceMapEntry>> {
    let rows = sqlx::query_as::<_, Row>(
        "SELECT d.id AS device_id, disabled.device_id IS NULL AS automatic_location,
         g.name, p.pin_name, p.pin_latitude, p.pin_longitude, p.category,
         f.source, f.observed_at, f.latitude, f.longitude, f.accuracy,
         r.capable, r.seen_at, r.capable_since, COALESCE(r.withdrawn,false) AS withdrawn,
         COALESCE(r.share_location,false) AND disabled.device_id IS NULL AS share_location,
         m.device_id AS enrolled,
         n.token,n.observed_at AS network_at,n.joined_at,r.signed_fix_at,
         place.latitude AS site_lat,place.longitude AS site_lon,place.radius_m::float8 AS site_radius
         FROM devices.devices d
         LEFT JOIN places.site_place sp ON sp.site_id=d.site_id
         LEFT JOIN places.place place ON place.id=sp.place_id AND place.merged_into IS NULL
         LEFT JOIN metrics.daemons m ON m.device_id=d.id
         LEFT JOIN devices.map_groups g ON g.device_id=d.id
         LEFT JOIN devices.map_placements p ON p.device_id=d.id
         LEFT JOIN devices.map_opt_out disabled ON disabled.device_id=d.id
         LEFT JOIN devices.map_reporting r ON r.device_id=d.id
         LEFT JOIN devices.map_network n ON n.device_id=d.id AND n.observed_at > $2
            AND r.capable AND NOT r.withdrawn AND disabled.device_id IS NULL
         LEFT JOIN devices.map_fixes f ON f.device_id=d.id AND f.latitude IS NOT NULL
             AND f.observed_at > $1 AND disabled.device_id IS NULL AND r.withdrawn IS NOT TRUE
         WHERE ($3::uuid[] IS NULL OR d.id=ANY($3) OR r.share_location)
           AND COALESCE(m.device_id,g.device_id,p.device_id,disabled.device_id) IS NOT NULL
         ORDER BY d.id",
    )
    .bind(now - TimeDelta::days(7))
    .bind(now - TimeDelta::minutes(2))
    .bind(ids)
    .fetch_all(db)
    .await?;
    let networks = networks(&rows, now);
    let requested = ids.map(|ids| {
        ids.iter()
            .copied()
            .collect::<std::collections::HashSet<_>>()
    });
    Ok(rows
        .into_iter()
        .filter(|row| {
            requested
                .as_ref()
                .is_none_or(|set| set.contains(&Uuid::from(row.device_id)))
        })
        .map(|row| {
            let inherited = row.token.as_ref().and_then(|key| networks.get(key));
            row.entry(now, inherited)
        })
        .collect())
}

#[derive(Default)]
struct Network {
    donors: Vec<Donor>,
    oldest: Option<DateTime<Utc>>,
    earliest_expiry: Option<DateTime<Utc>>,
}

impl Network {
    fn inherit(&self, row: &Row) -> Option<LocationReport> {
        // Every donor has a better, direct fix and never receives its own evidence.
        if self.donors.len() > 32
            || self
                .donors
                .iter()
                .any(|d| d.device == Uuid::from(row.device_id))
        {
            return None;
        }
        let site = row.site().map(|f| Position {
            latitude: f.latitude,
            longitude: f.longitude,
            accuracy: f.accuracy,
        });
        let position = consensus(&self.donors, site)?;
        Some(LocationReport {
            at: self.oldest?,
            fix: Some(LocationFix {
                source: LocationSource::System,
                latitude: position.latitude,
                longitude: position.longitude,
                accuracy: position.accuracy,
            }),
        })
    }
}

fn networks(rows: &[Row], now: DateTime<Utc>) -> HashMap<Vec<u8>, Network> {
    let mut groups = HashMap::new();
    for row in rows {
        let (Some(key), Some(at), Some(joined), Some(report)) =
            (&row.token, row.network_at, row.joined_at, row.report())
        else {
            continue;
        };
        if !row.share_location
            || row.signed_fix_at != Some(report.at)
            || !report.valid(now)
            || report.at < joined
        {
            continue;
        }
        let Some(fix) = report.fix else { continue };
        if !matches!(fix.source, LocationSource::Gps | LocationSource::System) {
            continue;
        }
        let group = groups.entry(key.clone()).or_insert_with(Network::default);
        group.donors.push(Donor {
            device: row.device_id.into(),
            fix,
        });
        group.oldest = Some(group.oldest.map_or(report.at, |t| t.min(report.at)));
        group.earliest_expiry = Some(group.earliest_expiry.map_or(at, |t| t.min(at)));
    }
    groups
}
