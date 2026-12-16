//! Four independent lanes prevent one slow node exchange from stalling every transcript.
use super::{HubTarget, Registry, publish};
use std::{collections::BTreeMap, time::Duration};
use tokio::{sync::Notify, time::Instant};
use uuid::Uuid;

static REGISTERED: Notify = Notify::const_new();

/// Tells every idle lane that a thread joined the registry.
pub(super) fn registered() {
    REGISTERED.notify_waiters();
}

/// Returns when a lane has work: a thread was registered, or the earliest due time came.
async fn idle(
    due: &BTreeMap<Uuid, Instant>,
    registered: std::pin::Pin<&mut tokio::sync::futures::Notified<'_>>,
) {
    match due.values().min() {
        Some(at) => tokio::select! {
            () = registered => (),
            () = tokio::time::sleep_until(*at) => (),
        },
        None => registered.await,
    }
}

pub(super) async fn worker(registry: &Registry, target: &HubTarget, lane: u8) {
    let mut due = BTreeMap::<Uuid, Instant>::new();
    loop {
        // Enabled before the registry is read, so a thread registered meanwhile is not missed.
        let registered = REGISTERED.notified();
        tokio::pin!(registered);
        registered.as_mut().enable();
        let now = Instant::now();
        let Some(ids) = registry.ids() else {
            tokio::time::sleep(Duration::from_secs(5)).await;
            continue;
        };
        due.retain(|id, _| ids.contains(id));
        for id in ids.into_iter().filter(|id| id.as_bytes()[15] % 4 == lane) {
            due.entry(id).or_insert(now);
        }
        let next = due
            .iter()
            .filter(|(_, at)| **at <= now)
            .min_by_key(|(_, at)| **at)
            .map(|(id, _)| *id);
        let Some(id) = next else {
            idle(&due, registered).await;
            continue;
        };
        let delay = if let Some(journal) = registry.read(id) {
            publish(registry, target, journal).await
        } else {
            Duration::from_secs(5)
        };
        due.insert(id, Instant::now() + delay);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::time::timeout;

    #[tokio::test(start_paused = true)]
    async fn an_empty_lane_sleeps_until_a_thread_is_registered() {
        let due = BTreeMap::new();
        let registered = REGISTERED.notified();
        tokio::pin!(registered);
        registered.as_mut().enable();
        assert!(
            timeout(Duration::from_secs(3600), idle(&due, registered.as_mut()))
                .await
                .is_err()
        );
        let registered = REGISTERED.notified();
        tokio::pin!(registered);
        registered.as_mut().enable();
        super::registered();
        timeout(Duration::from_secs(1), idle(&due, registered))
            .await
            .expect("wakes");
    }

    #[tokio::test(start_paused = true)]
    async fn a_waiting_lane_wakes_at_its_due_time_and_not_before() {
        let start = Instant::now();
        let due = BTreeMap::from([(Uuid::nil(), start + Duration::from_secs(30))]);
        let registered = REGISTERED.notified();
        tokio::pin!(registered);
        registered.as_mut().enable();
        idle(&due, registered).await;
        assert_eq!(start.elapsed(), Duration::from_secs(30));
    }

    #[tokio::test(start_paused = true)]
    async fn registering_a_started_thread_wakes_an_idle_lane() {
        let home = tempfile::tempdir().expect("home");
        let report = agent_threads::managed::Report {
            request: Uuid::nil(),
            workspace: Uuid::nil(),
            generation: 1,
            principal: Uuid::nil(),
            result: Some(agent_threads::control::Outcome::Started {
                thread: Uuid::from_u128(1),
                folder: std::path::PathBuf::new(),
            }),
        };
        let registered = REGISTERED.notified();
        tokio::pin!(registered);
        registered.as_mut().enable();
        assert!(super::super::register(
            &home.path().join("outbox"),
            "origin",
            Uuid::nil(),
            &report
        ));
        timeout(Duration::from_secs(1), idle(&BTreeMap::new(), registered))
            .await
            .expect("register wakes the lane");
    }
}
