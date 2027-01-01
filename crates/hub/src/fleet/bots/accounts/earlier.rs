//! The move of the sign-ins that a hub of before the accounts kept (THR-343). Only the hub can do it:
//! the sealed value names its row, so it is opened and sealed again for the account.

use sqlx::PgPool;

use super::{
    super::{Error, runner::SignIn, sign_ins, store::sign_ins as store},
    Destination,
};
use crate::fleet::credentials::Vault;

/// Makes an account of each sign-in of `bots.hub_sign_ins`, the default when its program has none, so
/// each bot keeps the account that it has. Run it at each start, before the first run: a hub of before
/// this release can have written a row after a way back. A sign-in that does not open stays where it
/// is, and the log names its program only (LOG-007). Returns the count of the moved ones.
///
/// # Errors
/// `Sealing` when the OS random source fails, `Audit`, `Database` or `Unreadable`.
pub async fn move_earlier(db: &PgPool, vault: &Vault) -> Result<usize, Error> {
    let mut tx = db.begin().await?;
    let mut moved = 0;
    for earlier in store::earlier(&mut tx).await? {
        let (program, device) = (earlier.program, earlier.device);
        let Ok(sign_in) = SignIn::open_earlier(vault, &earlier.sealed, (program, device)) else {
            tracing::warn!(
                job = "agent_accounts",
                program = program.as_str(),
                "a sign-in of before the accounts does not open; sign the hub in again"
            );
            continue;
        };
        let to = Destination::first(program);
        sign_ins::keep(&mut tx, (vault, &sign_in), (&to, device), earlier.copied_at).await?;
        store::drop_earlier(&mut tx, program).await?;
        moved += 1;
    }
    tx.commit().await?;
    Ok(moved)
}
