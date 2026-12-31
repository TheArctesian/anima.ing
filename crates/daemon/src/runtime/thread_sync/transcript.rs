use std::sync::atomic::Ordering;

mod sharing;
use sharing::permitted_now;
pub(crate) use sharing::{enabled, workspace};
mod recovery;
use crate::runtime::thread_content::content;
#[cfg(test)]
use agent_threads::control::Change;
use agent_threads::control::{Action, Outcome, Update};
use daemon_core::wire::{
    MAX_THREAD_ENTRIES, MAX_THREAD_ENTRY, ThreadEntry, ThreadSummary, ThreadUpload,
};
pub(super) use recovery::Recovery;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use super::{Target, runner};
use crate::{
    config::{agent_usage::UsageSettings, home::Home, private_file},
    hub::answer::Answer,
    token_store::Credential,
};

pub(super) const SETTINGS: &str = "thread-sync.json";
const MAX_PENDING: usize = 384;
const JOURNAL_ROOM: usize = (MAX_THREAD_ENTRY + 128) * MAX_PENDING + 128;
const PAGE: usize = 64;

#[derive(Default, Deserialize, Serialize)]
struct Journal {
    observed: u64,
    accepted: i64,
    pending: Vec<ThreadEntry>,
    // An old receipt does not prove what was uploaded. Never guess and replay it.
    #[serde(default)]
    only_state: bool,
}

pub(super) async fn publish(
    target: &Target,
    rows: &[ThreadSummary],
    permitted: &[Uuid],
    mut scan: recovery::Scan<'_>,
) {
    let (home, policy) = scan.sharing;
    let root = workspace(home);
    if !enabled(home) && root.is_none() {
        discard_unshared(home, target.device, &[]);
        return;
    }
    let tokens = target.tokens.clone();
    let Ok(Ok(Some(credential))) = tokio::task::spawn_blocking(move || tokens.load()).await else {
        return;
    };
    if credential.hub != target.origin {
        return;
    }
    for row in rows
        .iter()
        .filter(|row| permitted.binary_search(&row.runner_id).is_ok())
        .filter(|row| row.program != super::GROK || target.keeps_grok.load(Ordering::Relaxed))
    {
        if let Some(folder) = root.as_ref()
            && !scan.in_scope(row.runner_id, folder)
        {
            continue;
        }
        if !permitted_now(home, policy, root.as_ref()) {
            return;
        }
        send_thread(target, row, &credential, (&mut scan, root.as_ref())).await;
    }
}

async fn send_thread(
    target: &Target,
    row: &ThreadSummary,
    credential: &Credential,
    (scan, folder): (&mut recovery::Scan<'_>, Option<&sharing::Consent>),
) {
    let (home, policy) = scan.sharing;
    let name = journal_name(target.device, row.runner_id);
    let Some(mut journal) = read(home, &name) else {
        return;
    };
    if journal.pending.len() < MAX_PENDING {
        let updates = earlier(home, row.runner_id, journal.observed).await;
        if !permitted_now(home, policy, folder) {
            return;
        }
        if let Some(updates) = updates {
            journal.record(updates);
            if folder.is_none() && journal.can_recover() {
                scan.recover(row, &mut journal).await;
            }
        }
    }
    if journal.pending.is_empty()
        || !save(home, &name, &journal)
        || !permitted_now(home, policy, folder)
    {
        return;
    }
    let upload = ThreadUpload {
        device: target.device,
        summary: row.clone(),
        entries: journal
            .pending
            .iter()
            .take(MAX_THREAD_ENTRIES)
            .cloned()
            .collect(),
    };
    let Answer::Accepted(receipt) = target.hub.upload_thread(&credential.token, &upload).await
    else {
        return;
    };
    journal.accepted = journal.accepted.max(receipt.last_sequence);
    journal
        .pending
        .retain(|entry| entry.sequence > receipt.last_sequence);
    if !save(home, &name, &journal) {
        tracing::warn!("the thread upload receipt could not be stored");
    }
}

async fn earlier(home: &Home, thread: Uuid, observed: u64) -> Option<Vec<Update>> {
    let env = |name: &str| {
        (name == "ANIMA_DAEMON_HOME")
            .then(|| home.dir().to_str().map(str::to_owned))
            .flatten()
    };
    let mut before = u64::MAX;
    let mut pages = Vec::new();
    loop {
        let Outcome::Earlier { updates } = runner::call(
            env,
            Action::Earlier {
                thread,
                before,
                most: PAGE,
            },
        )
        .await?
        else {
            return None;
        };
        let Some(first) = updates.first() else { break };
        if first.seq >= before {
            return None;
        }
        before = first.seq;
        pages.push(updates);
        if before <= observed {
            break;
        }
    }
    Some(
        pages
            .into_iter()
            .rev()
            .flatten()
            .filter(|update| update.seq > observed)
            .collect(),
    )
}

impl Journal {
    fn can_recover(&self) -> bool {
        self.only_state || (self.accepted == 0 && self.pending.is_empty() && self.observed == 0)
    }

    fn record(&mut self, updates: Vec<Update>) {
        for update in updates {
            if self.pending.len() == MAX_PENDING {
                break;
            }
            let empty = self.can_recover();
            self.observed = self.observed.max(update.seq);
            let Some(content) = content(update.change) else {
                continue;
            };
            self.only_state = empty && content["change"] == "state";
            let sequence = self.accepted + i64::try_from(self.pending.len()).unwrap_or(0) + 1;
            self.pending.push(ThreadEntry { sequence, content });
        }
    }
}

fn journal_name(device: Uuid, thread: Uuid) -> String {
    format!("thread-sync-{device}-{thread}.json")
}

fn read(home: &Home, name: &str) -> Option<Journal> {
    let bytes = private_file::read_within(&home.dir().join(name), JOURNAL_ROOM).ok()?;
    bytes.as_ref().map_or_else(
        || Some(Journal::default()),
        |bytes| serde_json::from_slice(bytes).ok(),
    )
}

fn save(home: &Home, name: &str, journal: &Journal) -> bool {
    serde_json::to_vec(journal)
        .is_ok_and(|bytes| private_file::write(home.dir(), name, &bytes).is_ok())
}

fn authorized(home: &Home, policy: &UsageSettings) -> bool {
    enabled(home) && UsageSettings::read(home).ok().as_ref() == Some(policy)
}

pub(super) fn discard_unshared(home: &Home, device: Uuid, permitted: &[Uuid]) {
    let prefix = format!("thread-sync-{device}-");
    let Ok(paths) = std::fs::read_dir(home.dir()) else {
        return;
    };
    for path in paths.filter_map(Result::ok) {
        let name = path.file_name();
        let Some(name) = name.to_str() else { continue };
        let id = name
            .strip_prefix(&prefix)
            .and_then(|name| name.strip_suffix(".json"))
            .and_then(|id| id.parse::<Uuid>().ok());
        if id.is_some_and(|id| permitted.binary_search(&id).is_err()) {
            discard(home, name);
        }
    }
}

fn discard(home: &Home, name: &str) {
    let Some(mut journal) = read(home, name) else {
        return;
    };
    if journal.pending.is_empty() {
        return;
    }
    journal.only_state = false;
    for entry in &mut journal.pending {
        entry.content = json!({"change": "omitted", "reason": "sharing_disabled"});
    }
    if !save(home, name, &journal) {
        tracing::warn!("unshared thread entries could not be cleared");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_sharing_clears_journal_content_without_reusing_sequences() {
        let folder = tempfile::tempdir().unwrap();
        let home = Home::at(folder.path().to_owned());
        let device = Uuid::parse_str("62d8691d-647f-4ea1-a1bc-5b9fc74b7397").unwrap();
        let thread = Uuid::parse_str("51082d8c-9d0e-4283-ba9f-c47e2a7277ae").unwrap();
        let name = journal_name(device, thread);
        let mut journal = Journal::default();
        let update = |seq, words: &str| Update {
            thread,
            seq,
            change: Change::Prompt {
                text: words.into(),
                source: "local".into(),
                images: 0,
                files: Vec::new(),
            },
        };
        journal.record(vec![
            update(4, "private\0 words"),
            update(17, "keep private"),
        ]);
        assert!(save(&home, &name, &journal));
        let stored = read(&home, &name).unwrap();
        assert_eq!(stored.observed, 17);
        assert_eq!(stored.pending[1].sequence, 2);
        assert_eq!(stored.pending[0].content["text"], "private words");

        discard_unshared(&home, device, &[]);
        let mut resumed = read(&home, &name).unwrap();
        assert!(
            resumed
                .pending
                .iter()
                .all(|entry| entry.content.get("text").is_none())
        );
        resumed.record(vec![update(29, "new consent")]);
        assert_eq!(resumed.pending[2].sequence, 3);
        assert_eq!(resumed.pending[2].content["text"], "new consent");
    }
}
