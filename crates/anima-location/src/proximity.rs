//! D18-ATLAS-RESOLVE. Optional link-local discovery for consenting enrollments.
mod multicast;
mod seal;
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::NetworkObservation;
pub use seal::decode;
use tokio::sync::oneshot;

#[derive(Default)]
pub struct Advertiser {
    active: Option<Publication>,
}

struct Publication {
    scope: [u8; 32],
    sample: NetworkObservation,
    stop: oneshot::Sender<()>,
}

impl Advertiser {
    /// Call on each acknowledged batch in a Tokio runtime. Supply a scope only
    /// while sharing is enabled. Dropping the advertiser also withdraws it.
    pub fn follow(
        &mut self,
        scope: Option<[u8; 32]>,
        sample: Option<NetworkObservation>,
        now: DateTime<Utc>,
    ) {
        let Some((scope, sample)) = scope.zip(sample).filter(|(key, observation)| {
            *key != [0; 32] && observation.valid(now) && observation.token.is_some()
        }) else {
            self.active = None;
            return;
        };
        if self.active.as_ref().is_some_and(|current| {
            current.scope == scope && current.sample == sample && !current.stop.is_closed()
        }) {
            return;
        }
        self.active = None;
        let Some(names) = seal::names(scope, sample) else {
            return;
        };
        let remaining = TimeDelta::minutes(2) - (now - sample.at).max(TimeDelta::zero());
        let Ok(lifetime) = remaining.to_std() else {
            return;
        };
        let (stop, closed) = oneshot::channel();
        tokio::spawn(multicast::announce(
            names,
            tokio::time::Instant::now() + lifetime,
            closed,
            multicast::send,
        ));
        self.active = Some(Publication {
            scope,
            sample,
            stop,
        });
    }
}

#[cfg(test)]
mod tests;
