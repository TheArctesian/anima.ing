//! One bounded network observation per enrollment, sampled outside the metrics loop.
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::NetworkObservation;
use tokio::sync::watch;

#[derive(Default)]
pub struct Witness {
    advertiser: crate::proximity::Advertiser,
    grant: Option<[u8; 32]>,
    retry: Option<DateTime<Utc>>,
    pending: Option<watch::Receiver<Option<NetworkObservation>>>,
}

impl Witness {
    /// Only publish an observation made under this same grant and already sent to the hub.
    pub fn advertise(
        &mut self,
        sharing: bool,
        sent: Option<NetworkObservation>,
        now: DateTime<Utc>,
    ) {
        let scope = self.grant.filter(|_| sharing && self.report(now) == sent);
        self.advertiser.follow(scope, sent, now);
    }

    pub fn follow(&mut self, scope: Option<[u8; 32]>, now: DateTime<Utc>) {
        self.follow_with(scope, now, |key| async move {
            let token = crate::physical::token(key).await?;
            Some(NetworkObservation {
                at: Utc::now(),
                token: Some(token),
            })
        });
    }

    /// Mobile discovery and local gateway checks share one lease and cancellation policy.
    pub fn follow_with<F>(
        &mut self,
        scope: Option<[u8; 32]>,
        now: DateTime<Utc>,
        lookup: impl FnOnce([u8; 32]) -> F,
    ) where
        F: Future<Output = Option<NetworkObservation>> + Send + 'static,
    {
        if scope != self.grant || scope.is_none() {
            *self = Self::default();
        }
        let Some(key) = scope else { return };
        self.grant = scope;
        if self
            .retry
            .is_some_and(|next| next > now && next - now <= TimeDelta::minutes(1))
        {
            return;
        }
        self.retry = Some(now + TimeDelta::minutes(1));
        let (tx, rx) = watch::channel(None);
        self.pending = Some(rx);
        let observation = lookup(key);
        tokio::spawn(async move {
            let sample = tokio::select! {
                () = tx.closed() => return,
                result = tokio::time::timeout(std::time::Duration::from_secs(10), observation) => result.ok().flatten(),
            };
            tx.send_replace(Some(sample.unwrap_or_else(|| NetworkObservation {
                at: Utc::now(),
                token: None,
            })));
        });
    }

    #[must_use]
    pub fn report(&self, now: DateTime<Utc>) -> Option<NetworkObservation> {
        (*self.pending.as_ref()?.borrow()).filter(|sample| sample.valid(now))
    }
}
