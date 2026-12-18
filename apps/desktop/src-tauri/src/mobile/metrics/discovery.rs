//! A signed sharing grant permits one short, foreground-only DNS-SD browse per minute.
use super::{Webview, location};
use chrono::{DateTime, Utc};
use daemon_core::wire::{NetworkObservation, PushAccepted};

#[derive(Default)]
pub(super) struct Discovery {
    pub enabled: bool,
    witness: anima_location::Witness,
}

impl Discovery {
    pub fn report(&self, now: DateTime<Utc>) -> Option<NetworkObservation> {
        self.witness.report(now)
    }

    pub fn follow(&mut self, webview: &Webview, reply: &PushAccepted, now: DateTime<Utc>) {
        let scope = reply
            .location_scope
            .filter(|_| {
                reply.location_sharing == Some(true) && reply.location_enabled == Some(true)
            })
            .map(|s| s.0);
        self.enabled = reply.location_enabled == Some(true);
        self.witness
            .follow_with(scope, now, |key| browse(webview.clone(), key));
    }
}

async fn browse(webview: Webview, key: [u8; 32]) -> Option<NetworkObservation> {
    let result = location::native(&webview, "discover").await.ok()?;
    let names = result["names"].as_array()?;
    if names.len() > 32 {
        return None;
    }
    let names = names
        .iter()
        .map(|name| name.as_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()?;
    anima_location::proximity::decode(key, &names, Utc::now())
}
