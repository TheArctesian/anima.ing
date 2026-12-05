//! The checks that an installed application gets (HOST-008, R-212).

use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    Error,
    config::{self, CheckConfig},
    rules, store,
};
use crate::ids::{CheckId, DeviceId};

/// A Docker check of one container that an installed application started (HOST-008, R-212);
/// `None` when the device already has a Docker check of that container.
///
/// # Errors
/// `Validation` (`name`) when the container name breaks the name rule; `Database`.
pub async fn add_container_check(
    conn: &mut PgConnection,
    device: DeviceId,
    container: &str,
) -> Result<Option<CheckId>, Error> {
    if store::has_container(&mut *conn, device, container).await? {
        return Ok(None);
    }
    let name = rules::name(container).map_err(|error| Error::Validation(vec![error]))?;
    let id = CheckId::from(Uuid::now_v7());
    let settings = store::read_defaults(&mut *conn).await?.settings();
    let config = CheckConfig::Docker {
        container: container.to_owned(),
        timeout_ms: config::LISTING_TIMEOUT_MS,
    };
    let row = store::Insert {
        device,
        parent: None,
        name: &name,
        config: &config,
        settings,
        push_token: None,
        sealed: None,
    };
    Ok(Some(store::insert(conn, id, row).await?.id))
}
