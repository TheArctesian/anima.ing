//! The table `install_claims`: the install code that a computer joined with (HM-T33, CVM-033).

use sqlx::{PgConnection, PgPool};

use crate::{fleet::devices::Error, ids::DeviceId};

/// `claim` is the SHA-256 of the claim, which replaces an earlier one of the device.
pub(in crate::fleet::devices) async fn keep_install_claim(
    conn: &mut PgConnection,
    device: DeviceId,
    claim: &[u8],
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO devices.install_claims (device_id, claim_sha256) VALUES ($1, $2) \
         ON CONFLICT (device_id) DO UPDATE SET claim_sha256 = excluded.claim_sha256",
    )
    .bind(device)
    .bind(claim)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::fleet::devices) async fn device_of_claim(
    db: &PgPool,
    claim: &[u8],
) -> Result<Option<DeviceId>, Error> {
    let device =
        sqlx::query_scalar("SELECT device_id FROM devices.install_claims WHERE claim_sha256 = $1")
            .bind(claim)
            .fetch_optional(db)
            .await?;
    Ok(device)
}
