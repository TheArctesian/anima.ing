//! One bounded network observation per enrollment, sampled outside the metrics loop.
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::NetworkObservation;
use tokio::sync::watch;

#[derive(Default)]
pub struct Witness {
    grant: Option<[u8; 32]>,
    retry: Option<DateTime<Utc>>,
    pending: Option<watch::Receiver<Option<NetworkObservation>>>,
}

impl Witness {
    pub fn follow(&mut self, scope: Option<[u8; 32]>, now: DateTime<Utc>) {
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
        tokio::spawn(async move {
            let token = tokio::select! {
                () = tx.closed() => return,
                result = tokio::time::timeout(std::time::Duration::from_secs(4), crate::physical::token(key)) => result.ok().flatten(),
            };
            tx.send_replace(Some(NetworkObservation {
                at: Utc::now(),
                token,
            }));
        });
    }

    #[must_use]
    pub fn report(&self, now: DateTime<Utc>) -> Option<NetworkObservation> {
        (*self.pending.as_ref()?.borrow()).filter(|sample| sample.valid(now))
    }
}
