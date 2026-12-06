//! The operator confirms or removes one test phone at a time.

use std::time::Duration;

use async_graphql::{Context, ID, InputObject, Result, SimpleObject};
use tokio::time::timeout;

use super::{Call, domain_error, model::DeviceLeasePlatform};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, schema_dependency},
    fleet::device_leases::{EnrolledPhone, Enrollment, Error, PhoneOffers, edit_in},
};

const RECHECK_WAIT: Duration = Duration::from_secs(7);

#[derive(InputObject)]
pub(super) struct EnrollTestPhoneInput {
    node_id: ID,
    selection: ID,
    request_id: ID,
}

#[derive(SimpleObject)]
pub(super) struct EnrolledTestPhone {
    id: ID,
    platform: DeviceLeasePlatform,
    node_id: ID,
}

impl From<EnrolledPhone> for EnrolledTestPhone {
    fn from(phone: EnrolledPhone) -> Self {
        Self {
            id: ID(phone.reference.to_string()),
            platform: phone.platform.into(),
            node_id: ID(phone.node.to_string()),
        }
    }
}

fn operator(ctx: &Context<'_>) -> Result<Call> {
    let call = Call::from_context(ctx)?;
    if call.caller.is_operator() {
        Ok(call)
    } else {
        Err(domain_error(Error::Forbidden))
    }
}

fn unavailable() -> async_graphql::Error {
    coded(
        "The test-phone selection is no longer available.",
        ErrorCode::Unavailable,
    )
}

fn unconfirmed() -> async_graphql::Error {
    coded(
        "Enrollment could not be confirmed. Check the same request.",
        ErrorCode::Unavailable,
    )
}

pub(super) async fn listed(ctx: &Context<'_>) -> Result<Vec<EnrolledTestPhone>> {
    let call = operator(ctx)?;
    let mut transaction = begin(ctx).await?;
    call.authorize(&mut transaction).await?;
    let found = edit_in(&mut transaction, call.account(), |book| {
        book.enrolled_phones(&call.caller)
    })
    .await
    .map_err(internal)?
    .map_err(domain_error)?;
    commit(transaction).await?;
    Ok(found.into_iter().map(EnrolledTestPhone::from).collect())
}

pub(super) async fn enroll(
    ctx: &Context<'_>,
    input: EnrollTestPhoneInput,
) -> Result<EnrolledTestPhone> {
    let call = operator(ctx)?;
    let request = Enrollment {
        node: input
            .node_id
            .parse()
            .map_err(|_| domain_error(Error::Validation))?,
        selection: input
            .selection
            .parse()
            .map_err(|_| domain_error(Error::Validation))?,
        id: input
            .request_id
            .parse()
            .map_err(|_| domain_error(Error::Validation))?,
    };
    let mut transaction = begin(ctx).await?;
    call.authorize(&mut transaction).await?;
    let offers = schema_dependency::<PhoneOffers>(ctx)?;
    let receipt = edit_in(&mut transaction, call.account(), |book| {
        let receipt = book.enrollment_receipt(&call.caller, request)?;
        if receipt.is_none() {
            offers.admits(&call.caller, request, call.clock.now())?;
            book.reserve_enrollment(&call.caller, request)?;
        }
        Ok(receipt)
    })
    .await
    .map_err(internal)?
    .map_err(enrollment_error)?;
    commit(transaction).await?;
    if let Some(phone) = receipt {
        return Ok(phone.into());
    }
    let mut result = offers
        .request(call.caller, request, call.clock.now())
        .map_err(enrollment_error)?;
    let reply = timeout(RECHECK_WAIT, result.wait_for(Option::is_some))
        .await
        .map_err(|_| unconfirmed())?
        .map_err(|_| unconfirmed())?;
    (*reply)
        .ok_or_else(unavailable)?
        .map(EnrolledTestPhone::from)
        .map_err(enrollment_error)
}

fn enrollment_error(error: Error) -> async_graphql::Error {
    if error == Error::NotFound {
        unavailable()
    } else {
        domain_error(error)
    }
}

pub(super) async fn remove(ctx: &Context<'_>, id: ID) -> Result<ID> {
    let call = operator(ctx)?;
    let reference = id.parse().map_err(|_| domain_error(Error::Validation))?;
    let mut transaction = begin(ctx).await?;
    call.authorize(&mut transaction).await?;
    let now = call.clock.now();
    let reclaim = edit_in(&mut transaction, call.account(), |book| {
        book.remove_enrolled_phone(&call.caller, reference, now)
    })
    .await
    .map_err(internal)?
    .map_err(domain_error)?;
    for scope in reclaim {
        call.enqueue(&mut transaction, (scope, now)).await?;
    }
    commit(transaction).await?;
    Ok(id)
}
