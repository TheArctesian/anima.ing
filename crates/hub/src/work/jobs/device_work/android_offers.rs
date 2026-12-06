//! Bounded K10 Android emulator offers. The device account lock orders admission and replacement.

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{AndroidEmulatorOffers, Claim, WorkOs, WorkType};
use sqlx::{PgConnection, types::Json};

use super::{Error, Worker};
use crate::ids::OperatorId;

const LIFETIME: TimeDelta = TimeDelta::seconds(90);

pub(super) async fn refresh(
    conn: &mut PgConnection,
    worker: Worker,
    claim: &Claim,
    (blocked, now): (bool, DateTime<Utc>),
) -> Result<(), Error> {
    if claim.os != WorkOs::Linux || !super::exclusive(claim) {
        return Ok(());
    }
    let supplied = claim
        .android_emulator_offers
        .as_ref()
        .map(AndroidEmulatorOffers::as_slice);
    let offers = supplied.filter(|pairs| {
        !pairs.is_empty()
            && !blocked
            && !claim.unclean
            && claim.types.contains(&WorkType::DevicePrepare)
    });
    if let Some(pairs) = offers {
        sqlx::query(
            "INSERT INTO jobs.android_emulator_offers (account_id, device_id, pairs, expires_at)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (account_id, device_id) DO UPDATE
             SET pairs = EXCLUDED.pairs, expires_at = EXCLUDED.expires_at",
        )
        .bind(worker.account)
        .bind(worker.node)
        .bind(Json(pairs))
        .bind(now + LIFETIME)
        .execute(conn)
        .await?;
    } else {
        sqlx::query(
            "DELETE FROM jobs.android_emulator_offers WHERE account_id = $1 AND device_id = $2",
        )
        .bind(worker.account)
        .bind(worker.node)
        .execute(conn)
        .await?;
    }
    Ok(())
}

const FRESH_ANDROID_INVENTORY: &str = "
    inventory.os = 'linux'
    AND inventory.found_at > $2 - INTERVAL '25 hours'
    AND inventory.mobile_tools -> 'android' -> 'emulator' ->> 'state' = 'read'
    AND inventory.mobile_tools -> 'android' -> 'sdkPackages' ->> 'state' = 'read'
";

pub(super) async fn available(
    conn: &mut PgConnection,
    account: OperatorId,
    (image, device_type): (&str, &str),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let query = format!(
        "SELECT EXISTS (
        SELECT 1 FROM jobs.android_emulator_offers offers
        JOIN metrics.inventories inventory ON inventory.device_id = offers.device_id
        WHERE offers.account_id = $1 AND offers.expires_at > $2 AND {FRESH_ANDROID_INVENTORY}
          AND offers.pairs @> jsonb_build_array(jsonb_build_object(
              'image', $3::text, 'deviceType', $4::text
          ))
          AND (inventory.mobile_tools -> 'android' -> 'sdkPackages' -> 'entries')
              @> jsonb_build_array(jsonb_build_object('path', $3::text))
    )"
    );
    Ok(sqlx::query_scalar(&query)
        .bind(account)
        .bind(now)
        .bind(image)
        .bind(device_type)
        .fetch_one(conn)
        .await?)
}

pub(super) async fn offered_for(
    conn: &mut PgConnection,
    worker: Worker,
    (image, device_type): (&str, &str),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM jobs.android_emulator_offers
            WHERE account_id = $1 AND device_id = $2 AND expires_at > $3
              AND pairs @> jsonb_build_array(jsonb_build_object(
                  'image', $4::text, 'deviceType', $5::text
              ))
        )",
    )
    .bind(worker.account)
    .bind(worker.node)
    .bind(now)
    .bind(image)
    .bind(device_type)
    .fetch_one(conn)
    .await?)
}

#[derive(sqlx::FromRow)]
pub(super) struct Available {
    pub image: String,
    pub device_type: String,
    pub expires_at: DateTime<Utc>,
}

pub(super) async fn list(
    conn: &mut PgConnection,
    account: OperatorId,
    now: DateTime<Utc>,
) -> Result<Vec<Available>, Error> {
    let query = format!(
        "SELECT pair ->> 'image' AS image, pair ->> 'deviceType' AS device_type,
                max(offers.expires_at) AS expires_at
           FROM jobs.android_emulator_offers offers
           JOIN metrics.inventories inventory ON inventory.device_id = offers.device_id
           CROSS JOIN LATERAL jsonb_array_elements(offers.pairs) AS entries(pair)
          WHERE offers.account_id = $1 AND offers.expires_at > $2 AND {FRESH_ANDROID_INVENTORY}
            AND (inventory.mobile_tools -> 'android' -> 'sdkPackages' -> 'entries')
                @> jsonb_build_array(jsonb_build_object('path', pair -> 'image'))
          GROUP BY image, device_type ORDER BY image, device_type LIMIT 128",
    );
    Ok(sqlx::query_as(&query)
        .bind(account)
        .bind(now)
        .fetch_all(conn)
        .await?)
}
