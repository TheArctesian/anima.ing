//! The nodes that can give a sign-in (K8 Section 14.2, TH205): the report of each node, written in
//! the push transaction, and the read of `agentSignInSources`. A report with `signed_out` for a
//! program deletes the copy of that program when it came from that node (THR-264); `unknown`, no
//! row and `off` keep it, because a status command that fails is not a sign-out.

use chrono::{DateTime, Utc};
use daemon_core::wire::{SignInCopySwitch, SignInState, SignIns, SignInsReceipt};
use sqlx::{PgConnection, PgExecutor};

use super::{
    super::{Error, model::Program, store::sign_in_sources as store, trail::HUB_CLIENT},
    CopiedSignIn, Removal, remove, removed_entry,
};
use crate::{
    fleet::events::{Bus, Operator, Trail},
    ids::DeviceId,
};

/// What one node reports about one program (K1 `AgentSignInSource`): no account, address, path
/// or token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInSource {
    pub device: DeviceId,
    pub program: Program,
    pub state: SignInState,
    pub copy: SignInCopySwitch,
    pub reported_at: DateTime<Utc>,
}

/// What the hub did with a report: the revision for `Accepted`, and the copies it deleted, whose
/// runs the caller stops after the commit (`forgetSignIn`, OD-THR157).
pub struct Reported {
    pub receipt: SignInsReceipt,
    pub removed: Vec<CopiedSignIn>,
}

/// The rows of a report that name a program the hub knows; a different program is dropped.
#[must_use]
pub fn known_rows(report: &SignIns) -> Vec<(Program, SignInState, SignInCopySwitch)> {
    report
        .programs
        .iter()
        .filter_map(|row| Some((Program::parse(&row.program)?, row.state, row.copy)))
        .collect()
}

/// Writes the report of `device` when its revision is strictly greater than the stored one; then
/// deletes each copy of a `signed_out` program that came from `device` and writes
/// `agent.sign_in.remove` with the cause `signed_out`. Run it in the push transaction.
///
/// # Errors
/// `Database`, `Unreadable` or `Audit`.
pub async fn record_reported(
    conn: &mut PgConnection,
    (bus, device): (&Bus, DeviceId),
    report: &SignIns,
    now: DateTime<Utc>,
) -> Result<Reported, Error> {
    let rows = known_rows(report);
    let (replaced, revision) = store::report(conn, (device, report.revision), &rows, now).await?;
    let mut removed = Vec::new();
    if replaced {
        for (program, ..) in rows.iter().filter(|row| row.1 == SignInState::SignedOut) {
            let cause = (Removal::SignedOut, Some(device));
            let Some(copy) = remove(&mut *conn, *program, cause).await? else {
                continue;
            };
            Trail::new(bus, (Operator::hub(), HUB_CLIENT), now)
                .write(&mut *conn, removed_entry(&copy, Removal::SignedOut))
                .await
                .map_err(Error::Audit)?;
            removed.push(copy);
        }
    }
    Ok(Reported {
        receipt: SignInsReceipt { revision },
        removed,
    })
}

/// Each program that a node reports, of `program` only when it is set.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn sources(
    conn: impl PgExecutor<'_>,
    program: Option<Program>,
) -> Result<Vec<SignInSource>, Error> {
    store::sources(conn, program).await
}
