//! One coordinator per worker. Keep a healthy match stable across renewals.
//! Only the signed work route receives endpoint or certificate information.
use crate::ids::{DeviceId, SiteId};
use chrono::{DateTime, Utc};
use daemon_core::model_work::memory::pool::{Lease, Offer, Placement, TTL};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use uuid::Uuid;

#[derive(Clone, Default)]
pub(crate) struct Directory(Arc<Mutex<HashMap<DeviceId, Entry>>>);

impl std::fmt::Debug for Directory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Directory")
    }
}

struct Entry {
    site: SiteId,
    updated: DateTime<Utc>,
    offer: Offer,
    paired: Option<DeviceId>,
}

impl Entry {
    fn accepts(&self, id: DeviceId) -> bool {
        self.offer.peer.is_nil() || self.offer.peer == Uuid::from(id)
    }
    fn fresh(&self, now: DateTime<Utc>) -> bool {
        (0..TTL.cast_signed()).contains(&(now - self.updated).num_seconds())
    }
}

impl Directory {
    pub(crate) fn remove(&self, id: DeviceId) {
        if let Ok(mut entries) = self.0.lock() {
            entries.remove(&id);
            for entry in entries.values_mut().filter(|e| e.paired == Some(id)) {
                entry.paired = None;
            }
        }
    }

    pub(crate) fn offer(
        &self,
        (id, site): (DeviceId, SiteId),
        offer: Offer,
        now: DateTime<Utc>,
    ) -> Option<DeviceId> {
        let mut entries = self.0.lock().ok()?;
        entries.retain(|_, e| e.fresh(now));
        let previous = entries
            .insert(
                id,
                Entry {
                    site,
                    offer,
                    updated: now,
                    paired: None,
                },
            )
            .and_then(|e| e.paired);
        let ours = entries.get(&id)?;
        let best = entries
            .iter()
            .filter(|(key, e)| {
                **key != id
                    && site == e.site
                    && ours.offer.worker != e.offer.worker
                    && e.accepts(id)
                    && ours.accepts(**key)
                    && (ours.offer.worker
                        || e.offer.endpoint.is_some()
                        || !ours.offer.peer.is_nil())
                    && (e.offer.worker || ours.offer.endpoint.is_some() || !e.offer.peer.is_nil())
                    && e.paired
                        .is_none_or(|p| p == id || !entries.contains_key(&p))
            })
            .max_by_key(|(key, e)| (previous == Some(**key), e.offer.capacity, Uuid::from(**key)))
            .map(|(key, _)| *key);
        for e in entries.values_mut().filter(|e| e.paired == Some(id)) {
            e.paired = None;
        }
        let peer = best?;
        entries.get_mut(&id)?.paired = Some(peer);
        entries.get_mut(&peer)?.paired = Some(id);
        Some(peer)
    }

    // Recheck the match after awaiting the other device's policy.
    pub(crate) fn lease(&self, ids: [DeviceId; 2], site: SiteId, share: u8) -> Option<Lease> {
        let entries = self.0.lock().ok()?;
        let [id, peer] = ids;
        let other = entries.get(&peer)?;
        let ours = entries.get(&id)?;
        (ours.site == site
            && other.site == site
            && ours.paired == Some(peer)
            && other.paired == Some(id))
        .then(|| Lease {
            peer: peer.into(),
            certificate: other.offer.certificate.clone(),
            endpoint: other.offer.endpoint,
            share,
        })
    }

    pub(crate) fn placement(
        &self,
        id: DeviceId,
        copy: Uuid,
        now: DateTime<Utc>,
    ) -> Option<Placement> {
        let entries = self.0.lock().ok()?;
        let ours = entries.get(&id)?;
        let peer = ours.paired?;
        let other = entries.get(&peer)?;
        let p = ours.offer.placement?;
        (!ours.offer.worker
            && ours.fresh(now)
            && other.fresh(now)
            && other.paired == Some(id)
            && p.copy == copy
            && p.peer == Uuid::from(peer)
            && p.peer_layers > 0
            && p.remote_bytes > 0)
            .then_some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn offer(worker: bool, capacity: u64) -> Offer {
        Offer {
            worker,
            capacity,
            certificate: vec![1; 128],
            release: "b13146".into(),
            peer: Uuid::nil(),
            endpoint: worker.then(|| "192.168.10.5:4343".parse().unwrap()),
            placement: None,
        }
    }
    #[test]
    fn largest_eligible_worker_stays_exclusive_until_expiry() {
        let book = Directory::default();
        let now = Utc::now();
        let [small, large, away, host, second] =
            [1, 2, 3, 4, 5].map(|v| DeviceId::from(Uuid::from_u128(v)));
        let site = SiteId::from(Uuid::from_u128(10));
        assert_eq!(book.offer((small, site), offer(true, 5), now), None);
        book.offer((large, site), offer(true, 8), now);
        book.offer((away, SiteId::from(Uuid::nil())), offer(true, 12), now);
        assert_eq!(book.offer((host, site), offer(false, 0), now), Some(large));
        assert_eq!(
            book.offer((second, site), offer(false, 0), now),
            Some(small)
        );
        assert_eq!(book.offer((large, site), offer(true, 1), now), Some(host));
        assert_eq!(book.lease([host, large], site, 45).unwrap().share, 45);
        let mut report = offer(false, 0);
        report.placement = Some(Placement {
            copy: Uuid::nil(),
            peer: large.into(),
            peer_layers: 6,
            local_layers: 9,
            remote_bytes: 100,
            measured_tps: None,
        });
        book.offer((host, site), report, now);
        assert!(book.placement(host, Uuid::nil(), now).is_some());
        let expired = now + chrono::Duration::seconds(30);
        assert!(book.placement(host, Uuid::nil(), expired).is_none());
        assert_eq!(book.offer((host, site), offer(false, 0), expired), None);
    }
    #[test]
    fn pins_and_withdrawal_are_respected() {
        let book = Directory::default();
        let now = Utc::now();
        let [a, b, c] = [1, 2, 3].map(|v| DeviceId::from(Uuid::from_u128(v)));
        let site = SiteId::from(Uuid::nil());
        let mut pinned = offer(true, 8);
        pinned.peer = b.into();
        book.offer((a, site), pinned, now);
        assert_eq!(book.offer((c, site), offer(false, 0), now), None);
        assert_eq!(book.offer((b, site), offer(false, 0), now), Some(a));
        book.remove(a);
        assert!(book.lease([b, a], site, 10).is_none());
    }
}
