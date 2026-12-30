//! The one-time terms confirmation of an agent program on a device (BOT-038, THR-233 to THR-235,
//! R-737): no thread that a person or a write token asks for starts before a person confirmed the
//! terms row of its program there. A bot has a confirmation of its own (THR-273).

pub mod graphql;
mod row;
mod store;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::remote;
use crate::ids::DeviceId;
pub(in crate::fleet) use row::Program;
use row::Row;

/// Whether a start of `program` on `device` (`None` for the hub) waits for a confirmation. A retry
/// of `launch`, which the hub admitted before, does not wait.
///
/// # Errors
/// The error of the store.
pub(in crate::fleet) async fn waits(
    db: &PgPool,
    (account, launch): (Uuid, Uuid),
    (device, program): (Option<DeviceId>, Program),
) -> Result<bool, remote::Error> {
    if confirmed(db, device, program).await? {
        return Ok(false);
    }
    Ok(remote::launch_place(db, account, launch).await?.is_none())
}

/// Whether a person confirmed the terms row of now for `program` on `device`.
///
/// # Errors
/// The error of the store.
pub(in crate::fleet) async fn confirmed(
    db: &PgPool,
    device: Option<DeviceId>,
    program: Program,
) -> Result<bool, sqlx::Error> {
    let held = store::confirmations(db, device).await?;
    Ok(confirmed_at(&held, program.row()).is_some())
}

/// The time of the confirmation of `row` itself: one of an older row does not count.
fn confirmed_at(held: &[store::Confirmation], row: &Row) -> Option<DateTime<Utc>> {
    held.iter()
        .find(|one| one.program == row.program.word() && one.revision == row.revision())
        .map(|one| one.confirmed_at)
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::{Program, confirmed_at, store::Confirmation};

    #[test]
    fn thr_233_a_changed_terms_row_asks_again() {
        let row = Program::Codex.row();
        let held = |revision: String| {
            [Confirmation {
                program: "codex".into(),
                revision,
                confirmed_at: Utc::now(),
            }]
        };
        assert!(confirmed_at(&held(row.revision()), row).is_some());
        assert!(confirmed_at(&held("2026-01-01/restricted/documented".into()), row).is_none());
        assert!(confirmed_at(&held(row.revision()), Program::Grok.row()).is_none());
    }
}
