//! The copies of the sign-ins of agent programs that the hub keeps for the bots that run on the
//! hub (THR-264, the exception of BOT-020 by R-NEW-codev6d; task TH204).
//!
//! One copy for each program, copied from one node that the person names. The copy is sealed with
//! the credential key of the hub before it reaches the database (SEC-003), and only the runner of
//! the hub opens it ([`super::runner`]). What this module gives out is [`CopiedSignIn`]: the
//! program, the node and the time, never a byte of the sign-in, its path or its account. Its
//! audit entries name the program, the node and the cause only (Section 6.15.1, LOG-007).

use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::{PgConnection, PgPool};

use super::{Error, model::Program, runner::SignIn, store::sign_ins as store};
use crate::{
    fleet::{
        credentials::Vault,
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    },
    ids::DeviceId,
};

/// What the hub tells about one copy (K1 `HubAgentSignIn`): no value, no path, no account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopiedSignIn {
    pub program: Program,
    /// The node from which the hub copied it.
    pub device: DeviceId,
    pub copied_at: DateTime<Utc>,
}

/// Why the hub deleted a copy: the person removed it in Code, signed out on the node, or deleted
/// the node (TH198, finding 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    Person,
    SignedOut,
    DeviceDeleted,
}

impl Removal {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::SignedOut => "signed_out",
            Self::DeviceDeleted => "device_deleted",
        }
    }
}

/// Each copy that the hub holds, by program.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn list(db: &PgPool) -> Result<Vec<CopiedSignIn>, Error> {
    store::list(db).await
}

/// Seals the sign-in of `program` that `device` sent and keeps it; it replaces an earlier copy of
/// that program. This is the hub side of `copyAgentSignInToHub`; the path that brings the
/// sign-in from the node is a change of K8 and K10 that waits for its ruling (TH204).
///
/// # Errors
/// `Sealing` when the OS random source fails, or `Database`.
pub async fn keep(
    conn: &mut PgConnection,
    (vault, sign_in): (&Vault, &SignIn),
    (program, device): (Program, DeviceId),
    now: DateTime<Utc>,
) -> Result<CopiedSignIn, Error> {
    let sealed = sign_in
        .seal(vault, (program, device))
        .map_err(Error::Sealing)?;
    store::keep(conn, (program, device), &sealed, now).await?;
    Ok(CopiedSignIn {
        program,
        device,
        copied_at: now,
    })
}

/// Deletes the copy of `program`. With [`Removal::SignedOut`] from `device`, only a copy that came
/// from that node goes: a sign-out on a different node keeps it. Returns the deleted copy; `None`
/// when the hub held none. Each bot on the hub with that program is then Broken (THR-264).
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn remove(
    conn: &mut PgConnection,
    program: Program,
    cause: (Removal, Option<DeviceId>),
) -> Result<Option<CopiedSignIn>, Error> {
    let only_from = match cause {
        (Removal::Person, _) => None,
        (Removal::SignedOut | Removal::DeviceDeleted, device) => device,
    };
    store::remove(conn, program, only_from).await
}

/// Deletes each copy that came from `device`, in the transaction that deletes the device, so no
/// copy outlives its node (TH198, finding 5). Each bot on the hub with that program is then Broken.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn remove_from_device(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Vec<CopiedSignIn>, Error> {
    store::remove_from_device(conn, device).await
}

fn entry(
    copy: &CopiedSignIn,
    (action, name): (AuditAction, &str),
    message: String,
    cause: &str,
) -> TrailEntry {
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message,
        action,
        target: AuditTarget::Device(copy.device),
        change: json!({
            "action": name,
            "program": copy.program.as_str(),
            "deviceId": copy.device.to_string(),
            "cause": cause,
        }),
    }
}

/// `agent.sign_in.copy`: the program, the node and the cause; never the sign-in, its path or its
/// account (Section 6.15.1).
#[must_use]
pub fn copied_entry(copy: &CopiedSignIn) -> TrailEntry {
    let message = format!(
        "The hub copied the sign-in of {} from a node.",
        copy.program.as_str()
    );
    entry(
        copy,
        (AuditAction::Create, "agent.sign_in.copy"),
        message,
        "person",
    )
}

/// `agent.sign_in.remove`: the program, the node and the cause.
#[must_use]
pub fn removed_entry(copy: &CopiedSignIn, cause: Removal) -> TrailEntry {
    let message = format!(
        "The hub deleted its copy of the sign-in of {}.",
        copy.program.as_str()
    );
    entry(
        copy,
        (AuditAction::Delete, "agent.sign_in.remove"),
        message,
        cause.as_str(),
    )
}
