//! A new code of the second factor for one decision, such as the approval of a DNS change
//! (HOST-076). The wrong codes count for the person and not for the sign-in, because a program
//! with the sign-in of the app can make new sign-ins.

use std::sync::Arc;

use async_graphql::Context;
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;

use super::{
    Error, Identity, Recheck, WRONG_CODES, fresh_hosting_totp, lock_factor_account, store,
};
use crate::{
    api_errors::{internal, schema_dependency},
    clock::Clock,
    fleet::{
        credentials::Vault,
        events::{self, Bus, NewEvent, Severity, Source},
    },
};

/// How long no code is taken after the fifth wrong one.
const CLOSED: TimeDelta = TimeDelta::hours(1);

/// What a new code makes of a decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewCode {
    Passed,
    /// None was given, or it is wrong, malformed or used.
    Required,
    /// The operator has no TOTP, so nothing can be asked.
    NotEnrolled,
    /// The sign-in ended, with the fifth wrong code or before.
    SignedOut,
    /// Five wrong codes of any sign-ins of the person: no code is taken for an hour.
    Closed,
}

/// Asks for a new code for one decision. No code of the sign-in or of an earlier decision stands
/// in for it, and it opens nothing else, so a program that shares the sign-in cannot wait for the
/// person and then decide too.
///
/// # Errors
///
/// `INTERNAL` when the operator's TOTP secret does not open, or when the check cannot be read
/// or recorded.
pub async fn ask_new_code(ctx: &Context<'_>, code: Option<&str>) -> async_graphql::Result<NewCode> {
    let hub = (
        schema_dependency::<PgPool>(ctx)?,
        schema_dependency::<Bus>(ctx)?,
        schema_dependency::<Vault>(ctx)?,
    );
    let identity = schema_dependency::<Identity>(ctx)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    check(hub, identity, code, now).await.map_err(internal)
}

async fn check(
    (db, bus, vault): (&PgPool, &Bus, &Vault),
    identity: &Identity,
    code: Option<&str>,
    now: DateTime<Utc>,
) -> Result<NewCode, Error> {
    let Some(operator) = identity.operator() else {
        return Ok(NewCode::Required);
    };
    let mut tx = db.begin().await?;
    if !lock_factor_account(&mut tx, operator.id).await? {
        return Ok(NewCode::SignedOut);
    }
    let account = store::account_by_id(&mut *tx, operator.id).await?;
    if account.is_none_or(|account| account.totp_secret_enc.is_none()) {
        return Ok(NewCode::NotEnrolled);
    }
    if store::new_codes_closed(&mut tx, operator.id, now).await? {
        return Ok(NewCode::Closed);
    }
    let Some(code) = code else {
        return Ok(NewCode::Required);
    };
    if !store::hold_token(&mut tx, identity.token()).await? {
        return Ok(NewCode::SignedOut);
    }
    let outcome = match fresh_hosting_totp(&mut tx, (vault, bus), identity, (code, now)).await? {
        Recheck::Passed => {
            store::pass_new_code(&mut tx, operator.id).await?;
            NewCode::Passed
        }
        Recheck::NotEnrolled => NewCode::NotEnrolled,
        wrong => {
            let limit = (WRONG_CODES, now + CLOSED);
            if store::fail_new_code(&mut tx, operator.id, limit).await? {
                let event = NewEvent {
                    severity: Severity::Warning,
                    source: Source::Access,
                    device: None,
                    message: format!(
                        "Operator {} cannot approve with a code for an hour, after {WRONG_CODES} wrong TOTP codes. If it was not you, sign out of the app and of the anima command.",
                        operator.name
                    ),
                    actor: operator.actor.kind(),
                };
                events::record(&mut tx, bus, now, event).await?;
            }
            if wrong == Recheck::SignedOut {
                NewCode::SignedOut
            } else {
                NewCode::Required
            }
        }
    };
    tx.commit().await?;
    Ok(outcome)
}
