//! One snapshot of automatic positions for both display and pin removal.
use super::{DateTime, DeviceId, DeviceMapEntry, ID, PgConnection, TimeDelta, Utc, Uuid};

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
    withdrawn: bool,
    share_location: bool,
    enrolled: bool,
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
        } else if !self.enrolled {
            "unavailable"
        } else if self.seen_at.is_none() {
            "waiting"
        } else if self.capable == Some(false) {
            "unsupported"
        } else if self.seen_at <= Some(now - TimeDelta::minutes(5)) {
            "unavailable"
        } else {
            "waiting"
        }
    }

    fn entry(self, now: DateTime<Utc>) -> DeviceMapEntry {
        let status = self.status(now);
        let lifetime = if status == "current" {
            TimeDelta::minutes(5)
        } else {
            TimeDelta::days(7)
        };
        let confidence = match self.source.as_deref() {
            None => "unknown",
            Some("system" | "gps") if status == "current" => "high",
            Some("cloud") if status == "current" => "medium",
            _ => "low",
        };
        DeviceMapEntry {
            automatic_location: self.automatic_location,
            device_id: ID(self.device_id.to_string()),
            group_name: self.name,
            pin_name: self.pin_name,
            pin_latitude: self.pin_latitude,
            pin_longitude: self.pin_longitude,
            category: self.category,
            source: self.source,
            observed_at: self.observed_at,
            latitude: self.latitude,
            longitude: self.longitude,
            accuracy: self.accuracy,
            location_status: status.to_owned(),
            expires_at: self.observed_at.map(|at| at + lifetime),
            share_location: self.share_location,
            inherited: false,
            confidence: confidence.to_owned(),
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
         r.capable, r.seen_at, COALESCE(r.withdrawn,false) AS withdrawn,
         COALESCE(r.share_location,false) AND disabled.device_id IS NULL AS share_location,
         m.device_id IS NOT NULL AS enrolled
         FROM devices.devices d
         LEFT JOIN metrics.daemons m ON m.device_id=d.id
         LEFT JOIN devices.map_groups g ON g.device_id=d.id
         LEFT JOIN devices.map_placements p ON p.device_id=d.id
         LEFT JOIN devices.map_opt_out disabled ON disabled.device_id=d.id
         LEFT JOIN devices.map_reporting r ON r.device_id=d.id
         LEFT JOIN devices.map_fixes f ON f.device_id=d.id AND f.latitude IS NOT NULL
             AND f.observed_at > $1 AND disabled.device_id IS NULL AND r.withdrawn IS NOT TRUE
         WHERE ($2::uuid[] IS NULL OR d.id=ANY($2))
           AND COALESCE(m.device_id,g.device_id,p.device_id,disabled.device_id) IS NOT NULL
         ORDER BY d.id",
    )
    .bind(now - TimeDelta::days(7))
    .bind(ids)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|row| row.entry(now)).collect())
}
