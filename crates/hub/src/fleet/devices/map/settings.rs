use super::{
    DateTime, DevicePlacementInput, FieldError, PgConnection, Result, Utc, Uuid, internal, invalid,
    resolution,
};

pub(super) async fn pin(
    db: &mut PgConnection,
    id: Uuid,
    p: &DevicePlacementInput,
    now: DateTime<Utc>,
) -> Result<()> {
    if let Some(enabled) = p.automatic_location {
        automatic(db, id, enabled, now).await.map_err(internal)?;
    } else if let Some(share) = p.share_location {
        sharing(db, id, share, now).await?;
    } else if p.pin_name.is_none() && p.category.is_none() {
        sqlx::query("DELETE FROM devices.map_placements WHERE device_id=$1")
            .bind(id)
            .execute(db)
            .await
            .map_err(internal)?;
    } else {
        sqlx::query("INSERT INTO devices.map_placements (device_id,pin_name,pin_latitude,pin_longitude,category)
            VALUES ($1,$2,$3,$4,$5) ON CONFLICT (device_id) DO UPDATE SET
            pin_name=EXCLUDED.pin_name, pin_latitude=EXCLUDED.pin_latitude,
            pin_longitude=EXCLUDED.pin_longitude,category=EXCLUDED.category")
            .bind(id).bind(&p.pin_name).bind(p.pin_latitude).bind(p.pin_longitude).bind(&p.category)
            .execute(db).await.map_err(internal)?;
    }
    Ok(())
}

async fn automatic(
    db: &mut PgConnection,
    id: Uuid,
    enabled: bool,
    now: DateTime<Utc>,
) -> sqlx::Result<()> {
    let statement = if enabled {
        "DELETE FROM devices.map_opt_out WHERE device_id=$1"
    } else {
        "INSERT INTO devices.map_opt_out (device_id) VALUES ($1) ON CONFLICT DO NOTHING"
    };
    let changed = sqlx::query(statement).bind(id).execute(&mut *db).await?;
    if enabled && changed.rows_affected() == 0 {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO devices.map_reporting (device_id,reject_through,network_reject_through)
         SELECT m.device_id,GREATEST($2,f.observed_at),GREATEST($2,n.observed_at) FROM metrics.daemons m
         LEFT JOIN devices.map_network n USING(device_id)
         LEFT JOIN devices.map_fixes f USING(device_id) WHERE m.device_id=$1
         ON CONFLICT (device_id) DO UPDATE SET share_location=false,share_since=NULL,signed_fix_at=NULL,capable_since=NULL,
         network_reject_through=GREATEST(map_reporting.network_reject_through,EXCLUDED.network_reject_through),
         reject_through=GREATEST(map_reporting.reject_through,EXCLUDED.reject_through)",
    )
    .bind(id)
    .bind(now)
    .execute(&mut *db)
    .await?;
    sqlx::query("DELETE FROM devices.map_network WHERE device_id=$1")
        .bind(id)
        .execute(&mut *db)
        .await?;
    sqlx::query("DELETE FROM devices.map_fixes WHERE device_id=$1")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

async fn sharing(db: &mut PgConnection, id: Uuid, share: bool, now: DateTime<Utc>) -> Result<()> {
    let saved = sqlx::query(
        "INSERT INTO devices.map_reporting (device_id,share_location,share_since)
         SELECT device_id,$2,$3 FROM metrics.daemons WHERE device_id=$1 AND
            (NOT $2 OR NOT EXISTS (SELECT FROM devices.map_opt_out WHERE device_id=$1))
         ON CONFLICT (device_id) DO UPDATE SET share_location=$2,share_since=$3,signed_fix_at=NULL
         WHERE NOT $2 OR NOT map_reporting.withdrawn",
    )
    .bind(id)
    .bind(share)
    .bind(share.then_some(now))
    .execute(db)
    .await
    .map_err(internal)?;
    if share && saved.rows_affected() == 0 {
        return Err(invalid(&[FieldError::new(
            "shareLocation",
            "Sharing requires an enrolled device with location enabled and permission active.",
        )]));
    }
    Ok(())
}

pub(super) async fn clear(db: &mut PgConnection, ids: &[Uuid], now: DateTime<Utc>) -> Result<()> {
    let entries = resolution::entries(db, now, Some(ids))
        .await
        .map_err(internal)?;
    if entries.len() != ids.len()
        || entries.iter().any(|entry| {
            entry.location_status != "current"
                || entry.latitude.is_none()
                || entry.longitude.is_none()
        })
    {
        return Err(invalid(&[FieldError::new(
            "deviceIds",
            "Each device needs a current automatic location before removing pins.",
        )]));
    }
    sqlx::query("DELETE FROM devices.map_placements WHERE device_id=ANY($1) AND category IS NULL")
        .bind(ids)
        .execute(&mut *db)
        .await
        .map_err(internal)?;
    sqlx::query(
        "UPDATE devices.map_placements SET pin_name=NULL,pin_latitude=NULL,pin_longitude=NULL
        WHERE device_id=ANY($1) AND category IS NOT NULL",
    )
    .bind(ids)
    .execute(db)
    .await
    .map_err(internal)?;
    Ok(())
}
