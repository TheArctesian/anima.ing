//! The sign-ins of agent programs that the hub keeps for the bots that run on the hub (THR-264, the exception of BOT-020 by R-766; task TH204).
//!
//! One for each account ([`super::accounts`], THR-341): a copy from one node that the person names, or a sign-in that the
//! hub made itself with the person (`hubAgentSignIn`, IT-3), which has no node and stays when a node goes. The value is
//! sealed with the credential key of the hub before it reaches the database (SEC-003), and only the runner of
//! the hub opens it ([`super::runner`]). What this module gives out is [`CopiedSignIn`]: the
//! account, the program, the node and the time, never a byte of the sign-in, its path or its name at the
//! vendor. Its audit entries name the program, the node, the cause and the revision only (Section 6.15.1,
//! LOG-007).
//!
//! Each copy has a revision (K12 Section 8.1, task TH218): a new copy and a refresh that the hub
//! keeps take the next value of one sequence, so a revision never repeats, also after a removal
//! and a new copy. A run carries the revision that it holds, so of two runs that refresh one
//! revision the first wins ([`refresh`], OD-THR156).
//!
//! The copy comes from a node through the book of requests ([`requests`], K8 Sections 14.3 to
//! 14.5, TH205), and each node reports the sign-in state of its programs ([`sources`], K8
//! Section 14.2): a sign-out on the node deletes each copy that came from it. The account stays, with its
//! label and its bots, and needs a new sign-in (THR-348).

mod audit;
pub mod requests;
pub mod sources;
pub(crate) mod workspace;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

pub use audit::{refreshed_entry, removed_entry};

use super::{
    Error,
    accounts::{self, Change, Destination, Kind},
    model::Program,
    runner::SignIn,
    store::{accounts as holders, sign_ins as store},
};
use crate::{
    fleet::{credentials::Vault, events::TrailEntry, notifications::AccountEnd},
    ids::{AgentAccountId, DeviceId},
};

/// What the hub tells about one sign-in that it holds: no value, no path, no name at the vendor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopiedSignIn {
    pub account: AgentAccountId,
    pub program: Program,
    /// The node from which the hub copied it; `None` when the hub signed in itself (IT-3).
    pub device: Option<DeviceId>,
    pub copied_at: DateTime<Utc>,
    /// The revision of the copy (K12 Section 8.1).
    pub copy: u64,
}

/// Why the hub deleted a copy that came from a node: the person signed out there, deleted the node
/// (TH198, finding 5) or revoked its daemon token (K8 Section 14.2, TH218).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    SignedOut,
    DeviceDeleted,
    DeviceRevoked,
}

impl Removal {
    const fn as_str(self) -> &'static str {
        match self {
            Self::SignedOut => "signed_out",
            Self::DeviceDeleted => "device_removed",
            Self::DeviceRevoked => "device_revoked",
        }
    }
}

/// The sign-in of the default account of each program, by program (K1 `hubAgentSignIns`, which knows
/// one account for each program). An account that holds none is not in it.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn list(db: &PgPool) -> Result<Vec<CopiedSignIn>, Error> {
    store::defaults(db).await
}

/// Seals `sign_in` and keeps it as the value of the account `to`, in place of an earlier one. It came
/// from `device` (`copyAgentSignInToHub`, K8 Section 14.5), or the hub made it itself. Returns it with
/// its audit entry; write that in the same transaction.
///
/// # Errors
/// `NoAccount` when the account was removed since `to` was found, `Invalid` when its label was taken,
/// `Sealing` when the OS random source fails, `Database` or `Unreadable`.
pub async fn keep(
    conn: &mut PgConnection,
    (vault, sign_in): (&Vault, &SignIn),
    (to, device): (&Destination, Option<DeviceId>),
    now: DateTime<Utc>,
) -> Result<(CopiedSignIn, TrailEntry), Error> {
    let kind = Kind::of_sign_in(device);
    let new = accounts::place(&mut *conn, to, (kind, device), now).await?;
    let sealed = sign_in
        .seal(vault, (to.id, to.program, kind))
        .map_err(Error::Sealing)?;
    let copy = store::keep(conn, to.id, &sealed).await?;
    let change = if new { Change::Added } else { Change::SignedIn };
    let entry = accounts::entry(change, (to.id, to.program), (kind, device), Some(copy));
    let kept = CopiedSignIn {
        account: to.id,
        program: to.program,
        device,
        copied_at: now,
        copy,
    };
    Ok((kept, entry))
}

/// Deletes each copy that came from `device`, of `program` only when it is set: a sign-out on the
/// node (THR-264), or, in the transaction that deletes the device or revokes its daemon token, the
/// end of the trust in it (TH198, finding 5; K8 Section 14.2). Each account stays and needs a new
/// sign-in, so each bot on the hub that uses it is Broken until then; an account that worked before
/// queues its one notification (THR-346).
///
/// # Errors
/// `Database`, `Unreadable` or `Notice`.
pub async fn remove_from_device(
    conn: &mut PgConnection,
    (device, program): (DeviceId, Option<Program>),
    now: DateTime<Utc>,
) -> Result<Vec<CopiedSignIn>, Error> {
    let mut copies = Vec::new();
    for (copy, started) in store::forget_device(&mut *conn, (device, program)).await? {
        if started {
            accounts::tell(&mut *conn, (copy.account, AccountEnd::ComputerGone), now).await?;
        }
        copies.push(copy);
    }
    Ok(copies)
}

/// What became of a refresh (K12 Section 8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refreshed {
    /// The hub replaced its copy, which came from `device` or its own sign-in, and set the revision to `copy`.
    Kept { device: Option<DeviceId>, copy: u64 },
    /// A different run refreshed this revision first; the hub keeps its copy.
    Stale,
    /// The copy is gone, or the revision is not one that the hub gave: the bytes are dropped.
    Refused,
}

/// Replaces the value of `account` with the refreshed `sign_in` of a run of `program` that holds
/// revision `copy`, when that revision is still the current one; the first refresh of a revision
/// wins (OD-THR156). The value is locked, so two refreshes of one revision cannot both pass. An API key
/// has no refresh. Run it in the transaction that writes [`refreshed_entry`].
///
/// # Errors
/// `Sealing` when the OS random source fails, `Database` or `Unreadable`.
pub async fn refresh(
    conn: &mut PgConnection,
    (vault, sign_in): (&Vault, &SignIn),
    (account, program, copy): (AgentAccountId, Program, u64),
) -> Result<Refreshed, Error> {
    let Some(current) = store::current(&mut *conn, account).await? else {
        return Ok(Refreshed::Refused);
    };
    let holder = holders::get(&mut *conn, account).await?;
    let Some(holder) = holder.filter(|of| of.program == program && of.kind != Kind::ApiKey) else {
        return Ok(Refreshed::Refused);
    };
    if current > copy {
        return Ok(Refreshed::Stale);
    }
    if current < copy {
        return Ok(Refreshed::Refused);
    }
    let sealed = sign_in
        .seal(vault, (account, program, holder.kind))
        .map_err(Error::Sealing)?;
    let device = holder.device;
    Ok(
        match store::refresh(conn, (account, copy), &sealed).await? {
            Some(next) => Refreshed::Kept { device, copy: next },
            None => Refreshed::Stale,
        },
    )
}
