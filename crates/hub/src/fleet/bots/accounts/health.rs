//! What a run shows of its account (THR-345, THR-346, task TH256): a turn that completed proves it,
//! and a refusal by the vendor ends it. No other end of a run changes an account.
//!
//! A result counts only for the sign-in that the run started with: a late failure of an old one does
//! not mark the new one. A refresh by the program is not a new sign-in of the person.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::{Account, Change, Kind, Used, entry, store, values};
use crate::{
    fleet::{
        bots::{Error, model::RunReason},
        events::TrailEntry,
        notifications::{self, AccountEnd, AccountNotice},
    },
    ids::AgentAccountId,
};

/// The account that a run holds, and the time of the sign-in that it started with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub account: AgentAccountId,
    pub signed_in_at: DateTime<Utc>,
}

/// What a run showed of its account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Worked,
    Refused,
}

impl Shown {
    /// What the end of a run shows; `None` for an end that says nothing of the account.
    #[must_use]
    pub const fn by(reason: RunReason) -> Option<Self> {
        match reason {
            RunReason::Completed => Some(Self::Worked),
            RunReason::SignInRefused => Some(Self::Refused),
            _ => None,
        }
    }
}

/// Writes what the run showed. An account that starts to need a sign-in queues its one notification,
/// and gives its audit entry, which the caller writes last: it holds the lock of the audit chain.
///
/// # Errors
/// `Database`, `Unreadable` or `Notice`.
pub(in crate::fleet::bots) async fn mark(
    conn: &mut PgConnection,
    (held, shown): (Held, Shown),
    now: DateTime<Utc>,
) -> Result<Option<TrailEntry>, Error> {
    if shown == Shown::Worked {
        store::worked(conn, held, now).await?;
        return Ok(None);
    }
    if !store::refused(&mut *conn, held, now).await? {
        return Ok(None);
    }
    let account = tell(&mut *conn, (held.account, AccountEnd::Refused), now).await?;
    let copy = values::current(conn, held.account).await?;
    Ok(Some(entry(
        Change::Refused,
        (account.id, account.program),
        (account.kind, account.device),
        copy,
    )))
}

/// Queues the one notification of an account that started to need a sign-in (THR-346), and gives the
/// account.
///
/// # Errors
/// `Database`, `Unreadable`, `NoAccount` or `Notice`.
pub(in crate::fleet::bots) async fn tell(
    conn: &mut PgConnection,
    (id, end): (AgentAccountId, AccountEnd),
    now: DateTime<Utc>,
) -> Result<Account, Error> {
    let Used { account, bots } = super::used(&mut *conn, id).await?;
    let notice = AccountNotice {
        program: account.program.name(),
        label: account.label.clone(),
        end,
        key: account.kind == Kind::ApiKey,
        bots,
    };
    notifications::queue_account_notice(conn, (&notice, now))
        .await
        .map_err(Error::Notice)?;
    Ok(account)
}
