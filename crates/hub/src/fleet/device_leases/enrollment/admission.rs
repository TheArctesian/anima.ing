//! Lock the still-current operator grant across the selected enrollment.

use sqlx::PgConnection;

use super::{PhoneOffer, SelectionRequest};
use crate::{
    clock::Clock,
    fleet::{
        access::{TokenKind, lease_token_is_active},
        device_leases::{EnrolledPhone, Error, HolderKind, edit_in, lock_in},
    },
};

pub(crate) async fn accept_enrollment_in(
    conn: &mut PgConnection,
    (offer, eligible): (PhoneOffer, bool),
    pending: &SelectionRequest,
    clock: &dyn Clock,
) -> Result<Result<EnrolledPhone, Error>, Error> {
    lock_in(conn, offer.account)
        .await
        .map_err(|_| Error::NotFound)?;
    let grant = pending.caller.holder();
    let kind = match grant.kind {
        HolderKind::Login => TokenKind::Login,
        HolderKind::Browser => TokenKind::Browser,
        HolderKind::ApiKey => return Err(Error::Forbidden),
    };
    if !lease_token_is_active(conn, (grant.account, grant.token, kind), clock)
        .await
        .map_err(|_| Error::NotFound)?
    {
        return Err(Error::Forbidden);
    }
    edit_in(conn, offer.account, |book| {
        book.enroll_selection(
            &pending.caller,
            (pending.request, offer),
            (eligible, clock.now()),
        )
    })
    .await
    .map_err(|_| Error::NotFound)
}
