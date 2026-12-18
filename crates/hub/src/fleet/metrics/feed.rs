//! The live feed of collections, for the `metricsAdded` subscription (D-9, D-15).

pub(crate) mod browse;
mod pool;
use tokio::sync::broadcast;

use super::MetricsAdded;

const CAPACITY: usize = 256;

/// A slow subscriber skips the oldest; the collector never waits for a subscriber.
#[derive(Clone, Debug)]
pub struct Feed {
    pub(crate) browse: browse::Queue,
    pub(crate) pools: pool::Directory,
    reports: std::sync::Arc<
        std::sync::Mutex<
            std::collections::HashMap<crate::ids::DeviceId, daemon_core::wire::StorageReport>,
        >,
    >,
    sender: broadcast::Sender<MetricsAdded>,
}

impl Feed {
    pub(super) fn observe(
        &self,
        id: crate::ids::DeviceId,
        report: Option<daemon_core::wire::StorageReport>,
        now: chrono::DateTime<chrono::Utc>,
    ) {
        if let Some(report) = report
            && let Ok(mut reports) = self.reports.lock()
        {
            reports.retain(|_, r| r.valid(now));
            if reports
                .get(&id)
                .is_none_or(|r| report.sampled_at > r.sampled_at)
            {
                reports.insert(id, report);
            }
        }
    }
    pub(crate) fn folder_path(&self, id: crate::ids::DeviceId, key: &str) -> Option<String> {
        self.browse.label(id, key).or_else(|| {
            self.reports
                .lock()
                .ok()?
                .get(&id)?
                .folders
                .iter()
                .find(|folder| daemon_core::wire::folder_id(&folder.path) == key)
                .map(|folder| folder.path.clone())
        })
    }
    pub(crate) fn report(
        &self,
        id: crate::ids::DeviceId,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Option<super::storage::StorageReport> {
        self.reports
            .lock()
            .ok()?
            .get(&id)
            .filter(|r| r.valid(now))
            .cloned()
            .map(Into::into)
    }

    #[must_use]
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(CAPACITY);
        Self {
            browse: browse::Queue::default(),
            reports: std::sync::Arc::default(),
            sender,
            pools: pool::Directory::default(),
        }
    }

    pub fn publish(&self, added: MetricsAdded) {
        // `send` fails only when nobody is subscribed, and then there is nothing to report.
        let _ = self.sender.send(added);
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<MetricsAdded> {
        self.sender.subscribe()
    }
}

impl Default for Feed {
    fn default() -> Self {
        Self::new()
    }
}
