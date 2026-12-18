//! K8 §4, CAP-027. Old hubs reject the Android OS value before reading the points.
//! Drop the refused batch, then let new points through without repeating that inventory.
use daemon_core::wire::{Batch, BatchInventory, Refusal, RefusalCode};
use std::time::{Duration, Instant};
use uuid::Uuid;

pub(super) struct Announcement {
    device: Uuid,
    inventory: BatchInventory,
    at: Instant,
}

impl Announcement {
    pub(super) fn prepare(&self, batch: &mut Batch, now: Instant) {
        if self.device == batch.device
            && batch.inventory.as_ref() == Some(&self.inventory)
            && now.duration_since(self.at) < Duration::from_hours(24)
        {
            batch.inventory = None;
        }
    }

    pub(super) fn finished(batch: &Batch, status: u16, body: &[u8], at: Instant) -> Option<Self> {
        let inventory = batch.inventory.as_ref()?;
        let malformed = status == RefusalCode::Malformed.status()
            && matches!(
                serde_json::from_slice::<Refusal>(body),
                Ok(Refusal {
                    error: RefusalCode::Malformed
                })
            );
        ((200..300).contains(&status) || malformed).then(|| Self {
            device: batch.device,
            inventory: inventory.clone(),
            at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Batch {
        let mut batch: Batch = serde_json::from_value(json!({
            "device": Uuid::nil(),
            "series": [{"kind":"memory_percent"}],
            "points": [{"at":"2026-12-17T00:02:40Z","mean":[58.0]}]
        }))
        .unwrap();
        batch.report_android(
            "aarch64",
            json!({
                "platform":"android", "schemaVersion":1, "osVersion":"13", "charging":"unplugged",
                "thermal":"nominal", "physicalMemoryBytes":8_000_000_000_u64,
                "batteryPercent":85, "appCpuPercent":1.0
            }),
        );
        batch
    }

    const BAD: &[u8] = br#"{"error":"MALFORMED"}"#;

    #[test]
    fn old_hub_refusal_suppresses_only_inventory_on_fresh_batches() {
        let at = Instant::now();
        let first = sample();
        let last = Announcement::finished(&first, 400, BAD, at).unwrap();
        let mut next = sample();
        next.points[0].at += Duration::from_secs(20);
        let mut expected = next.clone();
        expected.inventory = None;
        last.prepare(&mut next, at + Duration::from_secs(20));
        assert_eq!(next, expected);
        assert!(Announcement::finished(&next, 204, &[], at).is_none());
        assert!(next.clone().check(next.device, next.points[0].at).is_ok());
    }

    #[test]
    fn accepted_or_malformed_inventory_returns_on_change_new_device_or_next_day() {
        let at = Instant::now();
        for status in [200, 204, 400] {
            let first = sample();
            let last = Announcement::finished(&first, status, BAD, at).unwrap();
            let mut batch = first.clone();
            last.prepare(&mut batch, at + Duration::from_hours(23));
            assert!(batch.inventory.is_none());
            let mut batch = first.clone();
            last.prepare(&mut batch, at + Duration::from_hours(24));
            assert_eq!(batch, first);
            batch.inventory.as_mut().unwrap().os_version = "14".into();
            last.prepare(&mut batch, at);
            assert!(batch.inventory.is_some());
            let mut other = first.clone();
            other.device = Uuid::from_u128(1);
            last.prepare(&mut other, at);
            assert!(other.inventory.is_some());
        }
    }

    #[test]
    fn other_failures_keep_inventory_pending() {
        let batch = sample();
        for status in [401, 403, 413, 422, 429, 500, 503] {
            assert!(Announcement::finished(&batch, status, BAD, Instant::now()).is_none());
        }
        for body in [b"".as_slice(), b"invalid", br#"{"error":"WRONG_DEVICE"}"#] {
            assert!(Announcement::finished(&batch, 400, body, Instant::now()).is_none());
        }
    }
}
