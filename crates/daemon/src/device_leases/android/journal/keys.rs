use super::{Entry, Journal, LeaseKey, Stage};

impl Journal {
    pub(in crate::device_leases::android) fn interrupted(&self) -> Vec<LeaseKey> {
        self.keys_where(|entry| matches!(entry.stage, Stage::Reclaiming { .. }))
            .collect()
    }

    pub(in crate::device_leases::android) fn screen_ready(
        &self,
    ) -> impl Iterator<Item = LeaseKey> + '_ {
        self.keys_where(move |entry| {
            !self.blocked && entry.binding.is_some() && matches!(entry.stage, Stage::Ready { .. })
        })
    }

    fn keys_where(
        &self,
        includes: impl Fn(&Entry) -> bool + '_,
    ) -> impl Iterator<Item = LeaseKey> + '_ {
        self.entries.iter().filter_map(move |(lease, entry)| {
            includes(entry).then_some(LeaseKey {
                lease: *lease,
                generation: entry.generation,
            })
        })
    }
}
