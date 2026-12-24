//! Called with the workspace row locked, after replay of an identical request.
use super::{Command, DeviceId, Error, PgConnection, Result, Uuid};

pub(super) async fn check(
    tx: &mut PgConnection,
    device: DeviceId,
    cmd: &Command,
    thread: Uuid,
) -> Result<()> {
    let pending: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM agent_threads.pending_phone_deliveries
         WHERE device_id=$1 AND workspace=$2 AND generation=$3 AND principal=$4 AND thread=$5)",
    )
    .bind(device)
    .bind(cmd.workspace)
    .bind(i64::try_from(cmd.generation)?)
    .bind(cmd.principal)
    .bind(thread.to_string())
    .fetch_one(tx)
    .await?;
    if pending {
        return Err(Error::Refused(
            "Wait for the previous prompt to finish delivery.",
        ));
    }
    Ok(())
}
