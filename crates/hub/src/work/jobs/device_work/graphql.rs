//! The lease operations of K1 (TH140). Work queues in the same transaction as the lease.

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{android_offers, enqueue_in};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, Identity, Permission, TokenKind, lease_token_is_active},
        device_leases::{
            Caller, Error, Holder, LeaseBook, LeaseScope, Request, Stage, View, edit_in, lock_in,
        },
        events::{ClientAddr, Operator},
    },
};

mod enrollment;
mod model;
mod phone;
mod watch;
use enrollment::{EnrollTestPhoneInput, EnrolledTestPhone};
use model::{DeviceLease, RequestDeviceLeaseInput};
use phone::DevicePhoneCleanupReceipt;
pub use watch::Subscription;

#[derive(SimpleObject)]
struct AndroidEmulatorOffer {
    runtime_id: String,
    device_type_id: String,
    expires_at: DateTime<Utc>,
}

#[derive(Default)]
pub struct Query;

#[Object(name = "DeviceLeasesQuery")]
impl Query {
    /// List enrolled test phones. Login or browser token only (D-23).
    #[graphql(guard = "Authenticated")]
    async fn enrolled_test_phones(&self, ctx: &Context<'_>) -> Result<Vec<EnrolledTestPhone>> {
        enrollment::listed(ctx).await
    }

    /// Read the itemized cleanup receipt for an ended test-phone lease. Login or browser token only (D-23).
    #[graphql(guard = "Authenticated")]
    async fn device_lease_phone_cleanup_receipt(
        &self,
        ctx: &Context<'_>,
        id: ID,
        generation: i32,
    ) -> Result<Option<DevicePhoneCleanupReceipt>> {
        let scope = scope(&id, generation)?;
        let call = Call::from_context(ctx)?;
        let mut transaction = begin(ctx).await?;
        call.authorize(&mut transaction).await?;
        let result = edit_in(&mut transaction, call.account(), |book| {
            book.phone_cleanup_receipt(&call.caller, scope)
                .map(|receipt| receipt.map(DevicePhoneCleanupReceipt::from))
        })
        .await
        .map_err(internal)?;
        commit(transaction).await?;
        result.map_err(domain_error)
    }

    /// Fresh Android emulator image and hardware profile pairs offered to this account.
    #[graphql(guard = "Authenticated")]
    async fn android_emulator_offers(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<AndroidEmulatorOffer>> {
        let call = Call::from_context(ctx)?;
        let mut transaction = begin(ctx).await?;
        call.authorize(&mut transaction).await?;
        let listed = android_offers::list(&mut transaction, call.account(), call.clock.now())
            .await
            .map_err(internal)?;
        commit(transaction).await?;
        Ok(listed
            .into_iter()
            .map(|offer| AndroidEmulatorOffer {
                runtime_id: offer.image,
                device_type_id: offer.device_type,
                expires_at: offer.expires_at,
            })
            .collect())
    }

    #[graphql(guard = "Authenticated")]
    async fn device_leases(&self, ctx: &Context<'_>) -> Result<Vec<DeviceLease>> {
        let call = Call::from_context(ctx)?;
        let mut transaction = begin(ctx).await?;
        call.authorize(&mut transaction).await?;
        let listed = edit_in(&mut transaction, call.account(), |book| {
            Ok(book.list(&call.caller, call.clock.now()))
        })
        .await
        .map_err(internal)?;
        commit(transaction).await?;
        listed
            .map(|items| items.into_iter().map(DeviceLease::from).collect())
            .map_err(domain_error)
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "DeviceLeasesMutation")]
impl Mutation {
    /// Enroll the exact node selection. Login or browser token only (D-23).
    #[graphql(guard = "Authenticated")]
    async fn enroll_test_phone(
        &self,
        ctx: &Context<'_>,
        input: EnrollTestPhoneInput,
    ) -> Result<EnrolledTestPhone> {
        enrollment::enroll(ctx, input).await
    }

    /// Remove one enrolled test phone and end its leases. Login or browser token only (D-23).
    #[graphql(guard = "Authenticated")]
    async fn remove_test_phone(&self, ctx: &Context<'_>, id: ID) -> Result<ID> {
        enrollment::remove(ctx, id).await
    }

    #[graphql(guard = "Authenticated")]
    async fn request_device_lease(
        &self,
        ctx: &Context<'_>,
        input: RequestDeviceLeaseInput,
    ) -> Result<DeviceLease> {
        let call = Call::from_context(ctx)?;
        let input = Request::try_from(input).map_err(domain_error)?;
        let id = Uuid::now_v7();
        let mut transaction = begin(ctx).await?;
        call.authorize(&mut transaction).await?;
        let (now, result) = edit_in(&mut transaction, call.account(), |book| {
            let now = call.clock.now();
            Ok((now, book.request(&call.caller, input, id, now)))
        })
        .await
        .map_err(internal)?
        .map_err(domain_error)?;
        if let Ok(view) = result
            && view.scope.lease == id
        {
            call.enqueue(&mut transaction, (view.scope, now)).await?;
        }
        commit(transaction).await?;
        result.map(DeviceLease::from).map_err(domain_error)
    }

    #[graphql(guard = "Authenticated")]
    async fn renew_device_lease(
        &self,
        ctx: &Context<'_>,
        id: ID,
        generation: i32,
    ) -> Result<DeviceLease> {
        mutation(ctx, scope(&id, generation)?, Action::Renew).await
    }

    #[graphql(guard = "Authenticated")]
    async fn release_device_lease(
        &self,
        ctx: &Context<'_>,
        id: ID,
        generation: i32,
    ) -> Result<DeviceLease> {
        mutation(ctx, scope(&id, generation)?, Action::Release).await
    }

    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 preserves the existing lease and generation arguments beside the receipt"
    )]
    async fn confirm_device_lease_phone_cleanup(
        &self,
        ctx: &Context<'_>,
        id: ID,
        generation: i32,
        receipt_id: Option<ID>,
    ) -> Result<DeviceLease> {
        let receipt = receipt_id
            .and_then(|id| id.parse::<Uuid>().ok())
            .unwrap_or_default();
        mutation(ctx, scope(&id, generation)?, Action::ConfirmPhone(receipt)).await
    }
}

enum Action {
    Renew,
    Release,
    ConfirmPhone(Uuid),
}

impl Action {
    fn apply(
        &self,
        caller: &Caller,
        book: &mut LeaseBook,
        (scope, now): (LeaseScope, DateTime<Utc>),
    ) -> Result<View, Error> {
        match self {
            Self::Renew => book.renew(caller, scope, now),
            Self::Release => book.release(caller, scope, now),
            Self::ConfirmPhone(receipt) => {
                book.confirm_phone_cleanup(caller, (scope, *receipt), now)
            }
        }
    }
}

async fn mutation(ctx: &Context<'_>, scope: LeaseScope, action: Action) -> Result<DeviceLease> {
    let call = Call::from_context(ctx)?;
    let mut transaction = begin(ctx).await?;
    call.authorize(&mut transaction).await?;
    let (result, reclaim, now) = edit_in(&mut transaction, call.account(), |book| {
        let now = call.clock.now();
        let result = action.apply(&call.caller, book, (scope, now));
        let reclaim = matches!(action, Action::Release)
            && result.is_ok_and(|view| view.stage == Stage::Releasing)
            && book.work_to_queue(call.account(), scope, now).is_ok();
        Ok((result, reclaim, now))
    })
    .await
    .map_err(internal)?
    .map_err(domain_error)?;
    if reclaim {
        call.enqueue(&mut transaction, (scope, now)).await?;
    }
    commit(transaction).await?;
    result.map(DeviceLease::from).map_err(domain_error)
}

struct Call {
    caller: Caller,
    token_kind: TokenKind,
    operator: Operator,
    client: ClientAddr,
    clock: Arc<dyn Clock>,
}

impl Call {
    fn from_context(ctx: &Context<'_>) -> Result<Self> {
        let identity = schema_dependency::<Identity>(ctx)?;
        let operator = identity
            .operator()
            .ok_or_else(|| domain_error(Error::Forbidden))?;
        let caller = Caller::authenticated(
            Holder {
                account: operator.id,
                token: identity.token_id(),
                kind: Caller::kind(identity.kind()).map_err(domain_error)?,
                name: identity.token_name().map(str::to_owned),
            },
            identity.scope(),
            identity.permissions().contains(&Permission::DeviceLease),
        )
        .map_err(domain_error)?;
        Ok(Self {
            caller,
            token_kind: identity.kind(),
            operator: operator.clone(),
            client: *schema_dependency::<ClientAddr>(ctx)?,
            clock: schema_dependency::<Arc<dyn Clock>>(ctx)?.clone(),
        })
    }

    const fn account(&self) -> crate::ids::OperatorId {
        self.caller.holder().account
    }

    async fn authorize(&self, connection: &mut sqlx::PgConnection) -> Result<()> {
        let holder = self.caller.holder();
        lock_in(connection, holder.account)
            .await
            .map_err(internal)?;
        let grant = (holder.account, holder.token, self.token_kind);
        if !lease_token_is_active(connection, grant, self.clock.as_ref())
            .await
            .map_err(internal)?
        {
            return Err(domain_error(Error::Forbidden));
        }
        Ok(())
    }

    async fn enqueue(
        &self,
        connection: &mut sqlx::PgConnection,
        (scope, now): (LeaseScope, DateTime<Utc>),
    ) -> Result<()> {
        enqueue_in(
            connection,
            (self.account(), scope),
            ((self.operator.clone(), self.client), now),
        )
        .await
        .map(drop)
        .map_err(|error| match error {
            crate::work::jobs::Error::Invalid(_) => domain_error(Error::Validation),
            other => internal(other),
        })
    }
}

fn scope(id: &ID, generation: i32) -> Result<LeaseScope> {
    if generation <= 0 {
        return Err(domain_error(Error::Validation));
    }
    Ok(LeaseScope {
        lease: id.parse().map_err(|_| domain_error(Error::Validation))?,
        generation,
    })
}

fn domain_error(error: Error) -> async_graphql::Error {
    let code = match error {
        Error::Forbidden => ErrorCode::Forbidden,
        Error::NotFound => ErrorCode::NotFound,
        Error::Validation => ErrorCode::Validation,
        Error::Conflict => ErrorCode::Conflict,
    };
    coded(error.to_string(), code)
}
