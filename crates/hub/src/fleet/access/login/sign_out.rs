//! Signing out: a `logout`, and the browser token a new sign-in replaces (SEC-002, D-3, LOG-005).
//! The sign-out of the app's login token ends its command-line token too (R-383).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    audit_entry,
    command_line::{Change, end_linked},
};
use crate::fleet::{
    access::{ClientAddr, Error, Identity, Operator, TokenKind, store},
    events::{self, AuditAction},
};

/// Deletes the identity's token and its linked command-line token, and audits each sign-out
/// in one transaction.
pub(in crate::fleet::access) async fn logout(
    db: &PgPool,
    identity: &Identity,
    client: ClientAddr,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let mut tx = db.begin().await?;
    let operator = identity.operator().cloned().ok_or(Error::Unauthenticated)?;
    let change = Change {
        operator: &operator,
        client,
        at: now,
    };
    end_linked(&mut tx, identity.token(), &change).await?;
    if !store::delete_token(&mut tx, identity.token()).await? {
        return Err(Error::Unauthenticated);
    }
    let entry = audit_entry(operator, AuditAction::Logout, client);
    events::audit(&mut tx, now, entry).await?;
    tx.commit().await?;
    Ok(())
}

/// A browser token that a successful sign-in deletes, and its operator.
pub(super) struct Replaced {
    pub token: Uuid,
    pub operator: Operator,
}

impl Replaced {
    /// The browser token of `cookie`, the identity that the request's `__Host-anima` cookie gave.
    ///
    /// Only a `browser` identity is replaced, whichever operator it names: a request carries
    /// one only when its cookie came from the public origin with no `Authorization` header
    /// (A-3, A-4), so the browser that sent it held the token and could have deleted it with
    /// `logout` instead. A bearer identity is never replaced.
    pub(super) fn of(cookie: Option<&Identity>) -> Option<Self> {
        let identity = cookie.filter(|identity| identity.kind() == TokenKind::Browser)?;
        Some(Self {
            token: identity.token(),
            operator: identity.operator()?.clone(),
        })
    }
}

/// Deletes the replaced browser token and audits it as a sign-out of its operator, as
/// `logout` does. A token already gone (a `logout` that committed first) is left alone.
pub(super) async fn retire(
    conn: &mut PgConnection,
    replaced: Replaced,
    client: ClientAddr,
    at: DateTime<Utc>,
) -> Result<(), Error> {
    if store::delete_token(conn, replaced.token).await? {
        let entry = audit_entry(replaced.operator, AuditAction::Logout, client);
        events::audit(conn, at, entry).await?;
    }
    Ok(())
}
