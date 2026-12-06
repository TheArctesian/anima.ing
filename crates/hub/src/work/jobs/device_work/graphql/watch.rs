use std::time::Duration;

use async_graphql::{Context, ID, Result, Subscription as GraphQlSubscription};
use futures_util::{Stream, stream};
use sqlx::PgPool;
use tokio::time::{self, Interval, MissedTickBehavior};
use uuid::Uuid;

use super::{Authenticated, Call, DeviceLease, domain_error, edit_in, internal, schema_dependency};
use crate::fleet::device_leases::{Error, View};

const CHECK_EVERY: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Subscription;

#[GraphQlSubscription(name = "DeviceLeaseSubscription")]
impl Subscription {
    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "async-graphql requires async subscription resolvers"
    )]
    #[graphql(guard = "Authenticated")]
    async fn device_lease_changed(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<impl Stream<Item = Result<DeviceLease>>> {
        let call = Call::from_context(ctx)?;
        let pool = schema_dependency::<PgPool>(ctx)?.clone();
        let id = id
            .parse::<Uuid>()
            .map_err(|_| domain_error(Error::Validation))?;
        let mut interval = time::interval(CHECK_EVERY);
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
        Ok(stream::unfold(
            Some(Watch {
                pool,
                call,
                id,
                interval,
                previous: None,
            }),
            next,
        ))
    }
}

struct Watch {
    pool: PgPool,
    call: Call,
    id: Uuid,
    interval: Interval,
    previous: Option<View>,
}

impl Watch {
    async fn read(&self) -> Result<View> {
        let mut transaction = self.pool.begin().await.map_err(internal)?;
        self.call.authorize(&mut transaction).await?;
        let current = edit_in(&mut transaction, self.call.account(), |book| {
            book.inspect(&self.call.caller, self.id, self.call.clock.now())
        })
        .await
        .map_err(internal)?;
        transaction.commit().await.map_err(internal)?;
        current.map_err(domain_error)
    }
}

async fn next(state: Option<Watch>) -> Option<(Result<DeviceLease>, Option<Watch>)> {
    let mut state = state?;
    loop {
        state.interval.tick().await;
        match state.read().await {
            Ok(view) if state.previous != Some(view) => {
                state.previous = Some(view);
                return Some((Ok(DeviceLease::from(view)), Some(state)));
            }
            Err(error) => return Some((Err(error), None)),
            Ok(_) => {}
        }
    }
}
