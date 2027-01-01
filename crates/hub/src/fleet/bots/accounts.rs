//! The accounts of agent programs that the hub holds for its bots and sessions (THR-341 to THR-348,
//! task TH255; K1 `HubAgentAccount`).
//!
//! A program can have several. A bot or a session names one, or uses the default of its program, and
//! the hub never moves it to a different one (THR-342): not when an account is refused and not when
//! it is removed. An account has a label that the person wrote; it is data (MCP-008). What this module
//! gives out holds no value, no path and no name of the account at the vendor (LOG-007): the sealed
//! values are [`super::sign_ins`].

mod audit;
mod destination;
mod earlier;
mod health;
#[cfg(test)]
mod tests;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

pub use self::{
    audit::{Change, entry},
    destination::{Destination, Target, destination, key_destination},
    earlier::move_earlier,
    health::{Held, Shown},
};
pub(in crate::fleet::bots) use self::{
    destination::keep,
    health::{mark, tell},
};
use super::{
    Error,
    model::{Definition, Place, Program},
    store::{self as bots, accounts as store, sign_ins as values},
};
use crate::{
    ids::{AgentAccountId, BotId, DeviceId},
    text::hides_nothing,
};

/// The most characters of a label.
pub const LABEL_MAX: usize = 40;

/// How the hub holds an account (K1 `HubAgentAccountKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The hub signed in itself, with the program of the vendor (K12 Section 8.4).
    HubSignIn,
    /// A copy of the sign-in of one computer (K8 Section 14).
    ComputerCopy,
    /// A key that the person gave.
    ApiKey,
}

impl Kind {
    /// The stored word.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HubSignIn => "hub_sign_in",
            Self::ComputerCopy => "computer_copy",
            Self::ApiKey => "api_key",
        }
    }

    pub(super) fn parse(word: &str) -> Option<Self> {
        match word {
            "hub_sign_in" => Some(Self::HubSignIn),
            "computer_copy" => Some(Self::ComputerCopy),
            "api_key" => Some(Self::ApiKey),
            _ => None,
        }
    }

    /// The kind of a login file: from `device`, or of the hub itself.
    #[must_use]
    pub const fn of_sign_in(device: Option<DeviceId>) -> Self {
        match device {
            Some(_) => Self::ComputerCopy,
            None => Self::HubSignIn,
        }
    }
}

/// Why an account needs a new sign-in (K1 `HubAgentAccountFailure`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Refused,
    ComputerSignedOut,
    ValueMissing,
}

impl Failure {
    pub(super) fn parse(word: &str) -> Option<Self> {
        match word {
            "refused" => Some(Self::Refused),
            "computer_signed_out" => Some(Self::ComputerSignedOut),
            "value_missing" => Some(Self::ValueMissing),
            _ => None,
        }
    }
}

/// What the last use of an account showed (THR-345).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    NotUsed,
    Working,
    NeedsSignIn(Failure),
}

/// One account of one program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: AgentAccountId,
    pub program: Program,
    pub label: String,
    pub kind: Kind,
    /// The computer of a copy; `None` for each other kind.
    pub device: Option<DeviceId>,
    pub is_default: bool,
    pub state: State,
    pub last_worked_at: Option<DateTime<Utc>>,
    pub last_failed_at: Option<DateTime<Utc>>,
    pub added_at: DateTime<Utc>,
    /// The last new value from the person; a refresh by the program does not change it.
    pub signed_in_at: DateTime<Utc>,
}

/// An account and the names of the bots that use it, also through the default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Used {
    pub account: Account,
    pub bots: Vec<String>,
}

/// The label as the hub keeps it: with no space at an end, 1 to [`LABEL_MAX`] characters and no
/// character that hides.
///
/// # Errors
/// `Invalid` on the field `label`.
pub fn label(text: &str) -> Result<String, Error> {
    let text = text.trim();
    if !(1..=LABEL_MAX).contains(&text.chars().count()) {
        return Err(Error::invalid("label", "Use 1 to 40 characters."));
    }
    if text.chars().any(char::is_control) || !hides_nothing(text) {
        return Err(Error::invalid(
            "label",
            "The label has a character that does not show.",
        ));
    }
    Ok(text.to_owned())
}

/// Refuses a label that a different account of the program has.
fn free(label: &str, accounts: &[Account], own: Option<AgentAccountId>) -> Result<(), Error> {
    let taken = accounts
        .iter()
        .any(|account| account.label == label && Some(account.id) != own);
    if taken {
        return Err(Error::invalid(
            "label",
            "A different account of this program has this label.",
        ));
    }
    Ok(())
}

/// Each account with its bots, of `program` only when it is set: by program, the default first, then
/// by label.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn list(db: &PgPool, program: Option<Program>) -> Result<Vec<Used>, Error> {
    let accounts = store::list(db, program).await?;
    let users = store::users(db).await?;
    let named = |id| {
        let own = users.iter().filter(|(account, _)| *account == id);
        own.map(|(_, bot)| bot.clone()).collect()
    };
    Ok(accounts
        .into_iter()
        .map(|account| Used {
            bots: named(account.id),
            account,
        })
        .collect())
}

/// One account with its bots, as the transaction sees it.
pub(super) async fn used(conn: &mut PgConnection, id: AgentAccountId) -> Result<Used, Error> {
    let account = store::get(&mut *conn, id).await?.ok_or(Error::NoAccount)?;
    let users = store::users(&mut *conn).await?;
    let own = users.into_iter().filter(|(account, _)| *account == id);
    Ok(Used {
        account,
        bots: own.map(|(_, bot)| bot).collect(),
    })
}

/// The account `id`, with the accounts of its program locked for the change of this transaction.
async fn locked(conn: &mut PgConnection, id: AgentAccountId) -> Result<Account, Error> {
    let seen = store::get(&mut *conn, id).await?.ok_or(Error::NoAccount)?;
    store::lock(&mut *conn, seen.program).await?;
    store::hold(&mut *conn, seen.program).await?;
    store::get(conn, id).await?.ok_or(Error::NoAccount)
}

/// Checks the account that a definition names (THR-342): it is an account of the program of the bot,
/// and the bot may run on the hub. A run on a computer uses the profile of that computer (R-784).
///
/// # Errors
/// `Invalid` on the field `account`, `Database` or `Unreadable`.
pub async fn verify(db: &PgPool, definition: &Definition) -> Result<(), Error> {
    let Some(id) = definition.account else {
        return Ok(());
    };
    if matches!(definition.place, Place::Node { .. }) {
        return Err(Error::invalid(
            "account",
            "A run on a computer uses the sign-in of that computer. Leave out the account.",
        ));
    }
    of_program(db, (definition.program, id)).await.map(drop)
}

/// The account that `bot` has now, for a change to `definition` that does not say one: a client that does
/// not know the account must not move the bot to a different one (THR-342). `None`, the default, when
/// the bot changes its program or goes to a computer. The change itself refuses a bot that changed since.
///
/// # Errors
/// `Database` or `Unreadable`.
pub(super) async fn kept(
    db: &PgPool,
    bot: BotId,
    definition: &Definition,
) -> Result<Option<AgentAccountId>, Error> {
    if matches!(definition.place, Place::Node { .. }) {
        return Ok(None);
    }
    let before = bots::get(&mut *db.acquire().await?, bot, false).await?;
    Ok(before
        .filter(|before| before.definition.program == definition.program)
        .and_then(|before| before.definition.account))
}

/// The account `id` when it is one of `program`.
///
/// # Errors
/// `Invalid` on the field `account`, `Database` or `Unreadable`.
pub(super) async fn of_program(
    conn: impl sqlx::PgExecutor<'_>,
    (program, id): (Program, AgentAccountId),
) -> Result<Account, Error> {
    store::get(conn, id)
        .await?
        .filter(|account| account.program == program)
        .ok_or_else(|| Error::invalid("account", "The hub has no such account of this program."))
}

/// Gives the account a different label. Returns it, and its label of before when that was different.
///
/// # Errors
/// `NoAccount`, `Invalid` for a label that is taken or does not fit, `Database` or `Unreadable`.
pub async fn rename(
    conn: &mut PgConnection,
    id: AgentAccountId,
    text: &str,
) -> Result<(Used, bool), Error> {
    let label = label(text)?;
    let before = locked(&mut *conn, id).await?;
    free(
        &label,
        &store::list(&mut *conn, Some(before.program)).await?,
        Some(id),
    )?;
    store::rename(&mut *conn, id, &label).await?;
    Ok((used(conn, id).await?, before.label != label))
}

/// Makes the account the default of its program: each bot that names no account uses it from its next
/// run. A run that lives keeps its account. Returns the account, and whether it was not the default.
///
/// # Errors
/// `NoAccount`, `Database` or `Unreadable`.
pub async fn set_default(
    conn: &mut PgConnection,
    id: AgentAccountId,
) -> Result<(Used, bool), Error> {
    let before = locked(&mut *conn, id).await?;
    if !before.is_default {
        store::set_default(&mut *conn, (before.program, id)).await?;
    }
    Ok((used(conn, id).await?, !before.is_default))
}

/// Deletes the account and its value. No other account becomes the default, and no bot moves to a
/// different one: each bot that used it is Broken (THR-342). Returns the account and the revision of
/// its value, whose runs the caller stops after the commit; `None` when it was gone.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn remove(
    conn: &mut PgConnection,
    id: AgentAccountId,
) -> Result<Option<(Account, Option<u64>)>, Error> {
    let account = match locked(&mut *conn, id).await {
        Ok(account) => account,
        Err(Error::NoAccount) => return Ok(None),
        Err(error) => return Err(error),
    };
    let copy = values::current(&mut *conn, id).await?;
    store::delete(conn, id).await?;
    Ok(Some((account, copy)))
}
