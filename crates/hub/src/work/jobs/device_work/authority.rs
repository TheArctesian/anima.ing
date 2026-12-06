use sqlx::PgConnection;

use super::{
    leases::{self, HolderKind, LeaseScope},
    lock,
};
use crate::{
    clock::Clock,
    fleet::access::{TokenKind, lease_token_is_active},
    ids::OperatorId,
    work::jobs::Error,
};

/// The account lock orders claims with release. The Access row lock orders them with token revoke.
pub(super) async fn prepare_is_allowed(
    conn: &mut PgConnection,
    (account, scope): (OperatorId, LeaseScope),
    clock: &dyn Clock,
) -> Result<bool, Error> {
    lock(conn, account).await?;
    let Ok(holder) = leases::edit_in(conn, account, |book| {
        book.prepare_holder(account, scope, clock.now())
    })
    .await?
    else {
        return Ok(false);
    };
    let token_kind = match holder.kind {
        HolderKind::Login => TokenKind::Login,
        HolderKind::Browser => TokenKind::Browser,
        HolderKind::ApiKey => TokenKind::ApiKey,
    };
    if lease_token_is_active(conn, (account, holder.token, token_kind), clock).await? {
        return Ok(true);
    }
    let _ = leases::edit_in(conn, account, |book| {
        book.revoke_holder(account, scope, clock.now())
    })
    .await?;
    Ok(false)
}
