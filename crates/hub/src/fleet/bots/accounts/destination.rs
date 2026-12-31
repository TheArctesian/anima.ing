//! Which account gets a new value from the person (THR-348): an account that exists, or a new one.
//! The answer comes before the sign-in, because the runner names the account in its frames (K12
//! Section 8.4), and [`place`] writes it in the transaction that keeps the value.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    super::{
        Error,
        model::Program,
        runner::SignIn,
        store::{accounts as store, sign_ins as values},
    },
    Account, Change, Kind, State, entry, free, label, of_program,
};
use crate::{
    fleet::{credentials::Vault, events::TrailEntry},
    ids::{AgentAccountId, DeviceId},
};

/// What the person asked for.
#[derive(Clone, Copy, Debug, Default)]
pub enum Target<'a> {
    /// The default account of the program, or a new default when it has none.
    #[default]
    Default,
    /// A new value for this account.
    Account(AgentAccountId),
    /// A new account with this label.
    New(&'a str),
}

impl<'a> Target<'a> {
    /// The target of a root that takes `account` and `label`.
    ///
    /// # Errors
    /// `Invalid` with both.
    pub fn from_input(
        account: Option<AgentAccountId>,
        label: Option<&'a str>,
    ) -> Result<Self, Error> {
        match (account, label) {
            (Some(_), Some(_)) => Err(Error::invalid(
                "label",
                "Name an account or give the label of a new one, not both.",
            )),
            (Some(account), None) => Ok(Self::Account(account)),
            (None, Some(label)) => Ok(Self::New(label)),
            (None, None) => Ok(Self::Default),
        }
    }
}

/// The account that a new value goes to.
#[derive(Clone, Debug)]
pub struct Destination {
    pub id: AgentAccountId,
    pub program: Program,
    /// `None` for an account that exists.
    new: Option<New>,
}

/// How a new account starts.
#[derive(Clone, Debug)]
enum New {
    /// The default of its program, with the next free label.
    Default,
    /// With this label; the default when it is the first account of its program.
    Labelled(String),
}

/// Finds the account of `target`.
///
/// # Errors
/// `Invalid` for an account that is not one of `program` or that holds an API key, and for a label
/// that is taken or does not fit; `Database` or `Unreadable`.
pub async fn destination(
    conn: &mut PgConnection,
    program: Program,
    target: Target<'_>,
) -> Result<Destination, Error> {
    let found = match target {
        Target::Account(id) => Some(of_program(&mut *conn, (program, id)).await?),
        Target::Default => store::list(&mut *conn, Some(program))
            .await?
            .into_iter()
            .find(|account| account.is_default),
        Target::New(text) => {
            let label = label(text)?;
            free(&label, &store::list(conn, Some(program)).await?, None)?;
            return Ok(Destination::made(program, New::Labelled(label)));
        }
    };
    match found {
        None => Ok(Destination::first(program)),
        Some(account) if account.kind == Kind::ApiKey => Err(Error::invalid(
            "account",
            "This account holds an API key. Add a new account for a sign-in.",
        )),
        Some(account) => Ok(Destination {
            id: account.id,
            program,
            new: None,
        }),
    }
}

/// Finds the account of `target` for an API key: one that holds a key, or a new one, because a key never
/// replaces a sign-in (THR-344).
///
/// # Errors
/// `Invalid` for an account that is not one of `program` or that holds a sign-in, and for a label that
/// is taken or does not fit; `Database` or `Unreadable`.
pub async fn key_destination(
    conn: &mut PgConnection,
    program: Program,
    target: Target<'_>,
) -> Result<Destination, Error> {
    match target {
        Target::Default => Ok(Destination::first(program)),
        Target::New(_) => destination(conn, program, target).await,
        Target::Account(id) => {
            let account = of_program(conn, (program, id)).await?;
            if account.kind != Kind::ApiKey {
                return Err(Error::invalid(
                    "account",
                    "This account holds a sign-in. Add a new account for an API key.",
                ));
            }
            Ok(Destination {
                id,
                program,
                new: None,
            })
        }
    }
}

/// Seals `value` as the value of `kind` of the account `to`, in place of an earlier one. Returns its
/// revision and the audit entry; write that in the same transaction.
///
/// # Errors
/// As [`place`], and `Sealing` when the OS random source fails.
pub(in crate::fleet::bots) async fn keep(
    conn: &mut PgConnection,
    (vault, value): (&Vault, &SignIn),
    (to, (kind, device)): (&Destination, (Kind, Option<DeviceId>)),
    now: DateTime<Utc>,
) -> Result<(u64, TrailEntry), Error> {
    let new = place(&mut *conn, to, (kind, device), now).await?;
    let sealed = value
        .seal(vault, (to.id, to.program, kind))
        .map_err(Error::Sealing)?;
    let copy = values::keep(conn, to.id, &sealed).await?;
    let change = if new { Change::Added } else { Change::SignedIn };
    let entry = entry(change, (to.id, to.program), (kind, device), Some(copy));
    Ok((copy, entry))
}

impl Destination {
    fn made(program: Program, new: New) -> Self {
        Self {
            id: Uuid::now_v7().into(),
            program,
            new: Some(new),
        }
    }

    /// A new account with the next free label, the default when its program has none.
    pub(super) fn first(program: Program) -> Self {
        Self::made(program, New::Default)
    }
}

/// The first of "Account 1", "Account 2" and so on that is free.
fn next_label(accounts: &[Account]) -> String {
    let taken = |label: &String| accounts.iter().any(|account| account.label == *label);
    (1..=accounts.len() + 1)
        .map(|number| format!("Account {number}"))
        .find(|label| !taken(label))
        .unwrap_or_default()
}

/// Writes the account of `to` for a new value of `kind`: makes it, or marks it as not used. Returns
/// whether it is new. The accounts of the program stay locked until the transaction ends.
///
/// # Errors
/// `NoAccount` when the account was removed since; `Invalid` when its label was taken since;
/// `Database` or `Unreadable`.
async fn place(
    conn: &mut PgConnection,
    to: &Destination,
    (kind, device): (Kind, Option<DeviceId>),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    store::lock(&mut *conn, to.program).await?;
    let Some(new) = &to.new else {
        return if store::renew(conn, to.id, (kind, device), now).await? {
            Ok(false)
        } else {
            Err(Error::NoAccount)
        };
    };
    let others = store::list(&mut *conn, Some(to.program)).await?;
    let (label, is_default) = match new {
        New::Default => (
            next_label(&others),
            // A key costs money for each run: beside other accounts it takes over no default that is gone.
            others.is_empty()
                || (kind != Kind::ApiKey && !others.iter().any(|account| account.is_default)),
        ),
        New::Labelled(label) => {
            free(label, &others, None)?;
            (label.clone(), others.is_empty())
        }
    };
    let account = Account {
        id: to.id,
        program: to.program,
        label,
        kind,
        device,
        is_default,
        state: State::NotUsed,
        last_worked_at: None,
        last_failed_at: None,
        added_at: now,
        signed_in_at: now,
    };
    store::add(conn, &account).await?;
    Ok(true)
}
