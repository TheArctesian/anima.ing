use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::{Error, Owner};
use uuid::Uuid;

use crate::{
    fleet::events::{self, AuditAction, AuditTarget, ClientAddr, NewAudit, Operator},
    ids::{DeviceId, ProjectId},
};

pub(in crate::fleet) type Actor = (Operator, ClientAddr);

pub(super) async fn write(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    (operator, client): Actor,
    (action, change): (AuditAction, Value),
) -> Result<(), Error> {
    events::audit(
        conn,
        at,
        NewAudit {
            operator,
            client,
            action,
            target: AuditTarget::Device(DeviceId::from(owner.device)),
            change: json!({ "owner": owner.account, "remoteThread": change }),
        },
    )
    .await
    .map_err(Error::Audit)
}

/// The audit entry of a launch or a command on the hub (R-NEW-hubsessions): its target is the
/// project of the session, and the change names the place `hub` (Section 6.16.1).
pub(super) async fn write_on_hub(
    conn: &mut PgConnection,
    (account, project, at): (Uuid, ProjectId, DateTime<Utc>),
    (operator, client): Actor,
    (action, mut change): (AuditAction, Value),
) -> Result<(), Error> {
    change["place"] = json!("hub");
    events::audit(
        conn,
        at,
        NewAudit {
            operator,
            client,
            action,
            target: AuditTarget::Project(project),
            change: json!({ "owner": account, "remoteThread": change }),
        },
    )
    .await
    .map_err(Error::Audit)
}
