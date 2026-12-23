use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{
    Batch, PushAccepted, ThreadSummaries, ThreadSummariesReceipt, ThreadSummary,
};
use uuid::Uuid;

use crate::{
    config::{agent_usage::UsageSettings, home::Home},
    remote_code::{Store, launch::publication::matching_summary},
};

use super::Pusher;
use crate::runtime::thread_sync::{GROK, adopt};

/// How long the threads of Grok wait before the hub is asked again whether it keeps them: an older
/// hub can be updated while no thread of this computer changes.
const ASKS_AGAIN: TimeDelta = TimeDelta::minutes(10);

type Summaries = (ThreadSummaries, UsageSettings, BTreeSet<Uuid>);

#[derive(Default)]
pub(super) struct Pending {
    count: Option<(u32, i64, UsageSettings)>,
    count_revision: i64,
    rows: BTreeMap<Uuid, ThreadSummary>,
    acknowledged: BTreeMap<Uuid, i64>,
    priority: BTreeSet<Uuid>,
    /// When the hub last answered a list of threads.
    answered: Option<DateTime<Utc>>,
}

impl Pending {
    pub(super) fn replace(&mut self, batch: Option<Summaries>) {
        let Some((batch, policy, priority)) = batch else {
            *self = Self::default();
            return;
        };
        self.acknowledged
            .retain(|id, _| batch.summaries.iter().any(|row| row.runner_id == *id));
        self.count = Some((batch.count, batch.count_revision, policy));
        self.priority = priority;
        self.rows = batch
            .summaries
            .into_iter()
            .filter(|row| {
                self.acknowledged
                    .get(&row.runner_id)
                    .is_none_or(|revision| *revision < row.revision)
            })
            .map(|row| (row.runner_id, row))
            .collect();
    }

    /// Sends the count again when only threads of Grok wait and the last answer is old, because
    /// only the answer to a list names the programs that the hub keeps (K8 Section 8.2).
    fn ask_again(&mut self, keeps_grok: bool, now: DateTime<Utc>) {
        let old = self
            .answered
            .is_some_and(|at| (now - at).abs() >= ASKS_AGAIN);
        if old && !keeps_grok && self.rows.values().any(|row| row.program == GROK) {
            self.count_revision = 0;
        }
    }

    /// The threads to send; those of Grok only when the hub `keeps_grok`, and until then they wait.
    pub(super) fn outgoing(
        &self,
        home: Option<&Home>,
        keeps_grok: bool,
    ) -> Option<ThreadSummaries> {
        let (count, count_revision, policy) = self.count.as_ref()?;
        if UsageSettings::read(home?).ok().as_ref() != Some(policy) {
            return None;
        }
        let (count, count_revision) = (*count, *count_revision);
        let taken = |row: &&ThreadSummary| keeps_grok || row.program != GROK;
        let waiting = self.rows.values().any(|row| taken(&row));
        (self.count_revision < count_revision || waiting).then(|| ThreadSummaries {
            count,
            count_revision,
            summaries: self
                .priority
                .iter()
                .filter_map(|id| self.rows.get(id))
                .chain(
                    self.rows
                        .values()
                        .filter(|row| !self.priority.contains(&row.runner_id)),
                )
                .filter(taken)
                .take(256)
                .cloned()
                .collect(),
        })
    }

    fn acknowledge(&mut self, sent: &ThreadSummaries, receipt: &ThreadSummariesReceipt) {
        if receipt.count_revision >= sent.count_revision {
            self.count_revision = self.count_revision.max(receipt.count_revision);
        }
        for row in sent
            .summaries
            .iter()
            .filter_map(|row| matching_summary(row, receipt))
        {
            self.acknowledged
                .entry(row.runner_id)
                .and_modify(|old| *old = (*old).max(row.revision))
                .or_insert(row.revision);
            if self
                .rows
                .get(&row.runner_id)
                .is_some_and(|pending| pending.revision <= row.revision)
            {
                self.rows.remove(&row.runner_id);
            }
        }
    }
}

impl Pusher {
    pub(super) fn ask_for_grok(&mut self, now: DateTime<Utc>) {
        let kept = self.keeps_grok.load(Ordering::Relaxed);
        self.thread_summaries.ask_again(kept, now);
    }

    pub(super) async fn accept_thread_summaries(
        &mut self,
        batch: &Batch,
        response: &PushAccepted,
        now: DateTime<Utc>,
    ) {
        if let (Some(asked), Some(home)) = (&response.thread_marks, &self.marks) {
            // The runner answers on its own socket; a slow answer must not hold back a push.
            tokio::spawn(adopt(home.clone(), asked.clone()));
        }
        let (Some(sent), Some(receipt)) = (&batch.agent_threads, &response.agent_threads) else {
            return;
        };
        let grok = response
            .thread_programs
            .as_ref()
            .is_some_and(|programs| programs.iter().any(|program| program == GROK));
        self.keeps_grok.store(grok, Ordering::Relaxed);
        self.thread_summaries.answered = Some(now);
        if let Some(home) = &self.marks
            && sent
                .summaries
                .iter()
                .any(|row| self.thread_summaries.priority.contains(&row.runner_id))
        {
            let home = home.clone();
            let device = self.device;
            let hub = self.credential.hub.clone();
            let stamp = self.credential.token.hash().to_bytes();
            let sent_copy = sent.clone();
            let receipt_copy = receipt.clone();
            let stored = tokio::task::spawn_blocking(move || {
                let current = crate::remote_code::delivery::Delivery::enrolled(&home).ok();
                if !current.is_some_and(|delivery| {
                    delivery.config().device == device
                        && delivery.config().hub == hub
                        && delivery.credential_stamp() == stamp
                }) {
                    return None;
                }
                let store = Store::at(&home);
                store
                    .acknowledge_publication((device, &hub, stamp), &sent_copy, &receipt_copy)
                    .and_then(|()| store.publication_requests(device, &hub))
                    .ok()
            })
            .await
            .ok()
            .flatten();
            let Some(waiting) = stored else {
                return;
            };
            // A priority row whose launch intent the store did not accept stays pending, so
            // the next push sends it again instead of losing the launch acknowledgement.
            let mut settled = sent.clone();
            settled
                .summaries
                .retain(|row| !waiting.contains_key(&row.runner_id));
            self.thread_summaries.acknowledge(&settled, receipt);
            return;
        }
        self.thread_summaries.acknowledge(sent, receipt);
    }
}

#[cfg(test)]
mod tests;
