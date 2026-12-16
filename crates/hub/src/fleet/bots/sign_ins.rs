//! The copies of the sign-ins of agent programs that the hub keeps for the bots that run on the
//! hub (THR-264, the exception of BOT-020 by R-766; task TH204).
//!
//! One copy for each program, copied from one node that the person names. The copy is sealed with
//! the credential key of the hub before it reaches the database (SEC-003), and only the runner of
//! the hub opens it ([`super::runner`]). What this module gives out is [`CopiedSignIn`]: the
//! program, the node and the time, never a byte of the sign-in, its path or its account. Its
//! audit entries name the program, the node, the cause and the revision only (Section 6.15.1,
//! LOG-007).
//!
//! Each copy has a revision (K12 Section 8.1, task TH218): a new copy and a refresh that the hub
//! keeps take the next value of one sequence, so a revision never repeats, also after a removal
//! and a new copy. A run carries the revision that it holds, so of two runs that refresh one
//! revision the first wins ([`refresh`], OD-THR156).
//!
//! The copy comes from a node through the book of requests ([`requests`], K8 Sections 14.3 to
//! 14.5, TH205), and each node reports the sign-in state of its programs ([`sources`], K8
//! Section 14.2): a sign-out on the node deletes the copy that came from it.

pub mod requests;
pub mod sources;
pub(crate) mod workspace;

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
    /// The revision of the copy (K12 Section 8.1).
    pub copy: u64,
}

/// Why the hub deleted a copy: the person removed it in Code, signed out on the node, deleted the
/// node (TH198, finding 5) or revoked its daemon token (K8 Section 14.2, TH218).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    Person,
    SignedOut,
    DeviceDeleted,
    DeviceRevoked,
}

impl Removal {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::SignedOut => "signed_out",
            Self::DeviceDeleted => "device_removed",
            Self::DeviceRevoked => "device_revoked",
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
/// that program. This is the hub side of `copyAgentSignInToHub`: the node sends the sign-in
/// through [`requests`] (K8 Section 14.5, TH205).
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
    let copy = store::keep(conn, (program, device), &sealed, now).await?;
    Ok(CopiedSignIn {
        program,
        device,
        copied_at: now,
        copy,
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
        (Removal::SignedOut | Removal::DeviceDeleted | Removal::DeviceRevoked, device) => device,
    };
    store::remove(conn, program, only_from).await
}

/// Deletes each copy that came from `device`, in the transaction that deletes the device or
/// revokes its daemon token, so no copy outlives its node or the trust in it (TH198, finding 5;
/// K8 Section 14.2). Each bot on the hub with that program is then Broken.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn remove_from_device(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Vec<CopiedSignIn>, Error> {
    store::remove_from_device(conn, device).await
}

/// What became of a refresh (K12 Section 8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refreshed {
    /// The hub replaced its copy, which came from `device`, and set the revision to `copy`.
    Kept { device: DeviceId, copy: u64 },
    /// A different run refreshed this revision first; the hub keeps its copy.
    Stale,
    /// The copy is gone, or the revision is not one that the hub gave: the bytes are dropped.
    Refused,
}

/// Replaces the copy of `program` with the refreshed `sign_in` of a run that holds revision
/// `copy`, when that revision is still the current one; the first refresh of a revision
/// wins (OD-THR156). The row is locked, so two refreshes of one revision cannot both pass. The
/// sign-in is sealed with the context of the node that the copy came from. Run it in the
/// transaction that writes [`refreshed_entry`].
///
/// # Errors
/// `Sealing` when the OS random source fails, `Database` or `Unreadable`.
pub async fn refresh(
    conn: &mut PgConnection,
    (vault, sign_in): (&Vault, &SignIn),
    (program, copy): (Program, u64),
) -> Result<Refreshed, Error> {
    let Some((device, current)) = store::current(conn, program).await? else {
        return Ok(Refreshed::Refused);
    };
    if current > copy {
        return Ok(Refreshed::Stale);
    }
    if current < copy {
        return Ok(Refreshed::Refused);
    }
    let sealed = sign_in
        .seal(vault, (program, device))
        .map_err(Error::Sealing)?;
    Ok(
        match store::refresh(conn, (program, copy), &sealed).await? {
            Some(next) => Refreshed::Kept { device, copy: next },
            None => Refreshed::Stale,
        },
    )
}

/// `agent.sign_in.refresh`: the program, the node and the new revision; never a byte of the
/// sign-in (K12 Section 8.2).
#[must_use]
pub fn refreshed_entry(program: Program, (device, copy): (DeviceId, u64)) -> TrailEntry {
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message: format!(
            "The hub kept the refreshed sign-in of {} from a run.",
            program.as_str()
        ),
        action: AuditAction::Update,
        target: AuditTarget::Device(device),
        change: json!({
            "action": "agent.sign_in.refresh",
            "program": program.as_str(),
            "deviceId": device.to_string(),
            "revision": copy,
        }),
    }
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
