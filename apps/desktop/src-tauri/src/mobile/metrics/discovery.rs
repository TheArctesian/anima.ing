//! A signed sharing grant permits one short, foreground-only DNS-SD browse per minute.
use super::{Duration, Webview, location};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{NetworkObservation, PushAccepted};
use tokio::sync::watch;

#[derive(Default)]
pub(super) struct Discovery {
    pub enabled: bool,
    scope: Option<[u8; 32]>,
    next: Option<DateTime<Utc>>,
    sample: Option<watch::Receiver<Option<NetworkObservation>>>,
}

impl Discovery {
    pub fn report(&self, now: DateTime<Utc>) -> Option<NetworkObservation> {
        (*self.sample.as_ref()?.borrow()).filter(|s| s.valid(now))
    }

    pub fn follow(&mut self, webview: &Webview, reply: &PushAccepted, now: DateTime<Utc>) {
        let scope = reply
            .location_scope
            .filter(|_| {
                reply.location_sharing == Some(true) && reply.location_enabled == Some(true)
            })
            .map(|s| s.0);
        if self.scope != scope || scope.is_none() {
            *self = Self::default();
        }
        self.enabled = reply.location_enabled == Some(true);
        let Some(key) = scope else { return };
        if self
            .next
            .is_some_and(|next| next > now && next - now <= TimeDelta::minutes(1))
        {
            return;
        }
        self.scope = scope;
        self.next = Some(now + TimeDelta::minutes(1));
        let (tx, rx) = watch::channel(None);
        self.sample = Some(rx);
        let view = webview.clone();
        tauri::async_runtime::spawn(async move {
            let token = tokio::select! {
                () = tx.closed() => return,
                result = tokio::time::timeout(Duration::from_secs(10), browse(&view,key)) => result.ok().flatten(),
            };
            tx.send_replace(Some(NetworkObservation {
                at: Utc::now(),
                token,
            }));
        });
    }
}

async fn browse(webview: &Webview, key: [u8; 32]) -> Option<[u8; 32]> {
    let result = location::native(webview, "discover").await.ok()?;
    let names = result["names"].as_array()?;
    if names.len() > 64 {
        return None;
    }
    let names = names
        .iter()
        .map(|name| name.as_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()?;
    anima_location::proximity::decode(key, &names, Utc::now())
}
