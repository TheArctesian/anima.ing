//! Request status belongs to the address. Its only identifying input is the
//! caller's optional UUID. It never stores a prompt, a response or the key.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use http_body_util::{BodyExt as _, StreamBody};
use hyper::body::Body as _;
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::watch;
use tokio::time::Instant;
use uuid::Uuid;

use super::super::{policy::Refusal, upstream::Body};

const KEEP: Duration = Duration::from_secs(60);
const WAITERS: usize = 32;
const CAPACITY: usize = 1024;

#[derive(Clone, Default)]
pub(in crate::model_address) struct Requests(Arc<Mutex<HashMap<Uuid, Entry>>>);

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Stage {
    Queued,
    Loading,
    Ready,
    Running,
    Done,
    Failed,
    Cancelled,
}

struct Entry {
    public: bool,
    started: Instant,
    limit: Duration,
    waited: Option<Duration>,
    ended: Option<Instant>,
    stage: Stage,
    code: Option<&'static str>,
    node: Option<String>,
    copy: Option<Uuid>,
    cancel: watch::Sender<bool>,
}

impl Entry {
    fn end(&mut self, stage: Stage, code: Option<&'static str>, now: Instant) {
        if self.ended.is_none() {
            self.stage = stage;
            self.code = code;
            self.ended = Some(now);
            self.waited.get_or_insert(now - self.started);
            if stage == Stage::Cancelled {
                self.cancel.send_replace(true);
            }
        }
    }

    fn status(&self, id: Uuid, now: Instant) -> Value {
        let waited = self.waited.unwrap_or(now - self.started);
        let mut status = json!({
            "id":id,"stage":self.stage,"node":self.node,"copy":self.copy,
            "waitedMs":waited.as_millis(),
            "deadlineMs":self.limit.saturating_sub(waited).as_millis()
        });
        if let Some(code) = self.code {
            status["code"] = json!(code);
        }
        status
    }
}

impl Requests {
    fn entries(&self) -> MutexGuard<'_, HashMap<Uuid, Entry>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(in crate::model_address) fn begin(
        &self,
        requested: Option<Uuid>,
        seconds: u16,
    ) -> Result<Ticket, Refusal> {
        let mut entries = self.entries();
        let now = Instant::now();
        entries.retain(|_, e| e.ended.is_none_or(|t| now - t < KEEP));
        let id = requested.unwrap_or_else(Uuid::new_v4);
        if entries.contains_key(&id) {
            return Err(Refusal::KNOWN);
        }
        if entries.values().filter(|e| e.waited.is_none()).count() >= WAITERS {
            return Err(Refusal::QUEUE_FULL);
        }
        if entries.len() >= CAPACITY {
            let oldest = entries
                .iter()
                .filter_map(|(id, e)| Some((e.ended?, *id)))
                .min()
                .ok_or(Refusal::QUEUE_FULL)?;
            entries.remove(&oldest.1);
        }
        let (cancel, signal) = watch::channel(false);
        entries.insert(
            id,
            Entry {
                public: requested.is_some(),
                started: now,
                limit: Duration::from_secs(seconds.into()),
                waited: None,
                ended: None,
                stage: Stage::Queued,
                code: None,
                node: None,
                copy: None,
                cancel,
            },
        );
        Ok(Ticket {
            requests: self.clone(),
            id,
            signal,
        })
    }

    pub(super) fn status(&self, id: Uuid, cancel: bool) -> Result<Value, Refusal> {
        let mut entries = self.entries();
        let now = Instant::now();
        let entry = entries
            .get_mut(&id)
            .filter(|e| e.public && e.ended.is_none_or(|t| now - t < KEEP))
            .ok_or(Refusal::UNKNOWN)?;
        if cancel {
            entry.end(Stage::Cancelled, None, now);
        }
        Ok(entry.status(id, now))
    }
}

pub(in crate::model_address) struct Ticket {
    requests: Requests,
    id: Uuid,
    signal: watch::Receiver<bool>,
}

pub(in crate::model_address) async fn cancelled(mut signal: watch::Receiver<bool>) {
    if !*signal.borrow() {
        // Sender closure also ends the connection.
        let _closed = signal.changed().await;
    }
}

impl Ticket {
    pub(in crate::model_address) fn signal(&self) -> watch::Receiver<bool> {
        self.signal.clone()
    }

    fn change(&self, update: impl FnOnce(&mut Entry)) {
        if let Some(entry) = self.requests.entries().get_mut(&self.id)
            && entry.ended.is_none()
            && self.signal.same_channel(&entry.cancel.subscribe())
        {
            update(entry);
        }
    }

    pub(in crate::model_address) fn loading(&self, node: Option<String>, copy: Option<Uuid>) {
        self.change(|entry| {
            entry.stage = Stage::Loading;
            entry.node = node;
            entry.copy = copy;
        });
    }

    pub(in crate::model_address) fn ready(&self, node: &str, copy: Uuid) {
        self.change(|entry| {
            entry.stage = Stage::Ready;
            entry.node = Some(node.to_owned());
            entry.copy = Some(copy);
            entry.waited = Some(entry.started.elapsed());
        });
    }

    /// The request goes to the hub for a cloud model, so no copy has to load.
    pub(in crate::model_address) fn sent(&self) {
        self.change(|entry| {
            entry.stage = Stage::Ready;
            entry.waited = Some(entry.started.elapsed());
        });
    }

    pub(in crate::model_address) fn fail(&self, reason: Refusal) {
        self.change(|e| e.end(Stage::Failed, Some(reason.code), Instant::now()));
    }

    pub(in crate::model_address) fn observe(self, body: Body) -> Body {
        let frames = futures_util::stream::try_unfold(
            (self, body),
            |(ticket, mut body)| async move {
                let frame = tokio::select! {
                    biased;
                    ()=cancelled(ticket.signal()) => return Err(std::io::Error::from(std::io::ErrorKind::Interrupted).into()),
                    frame=body.frame()=>frame,
                };
                let Some(frame) = frame else {
                    ticket.change(|e| e.end(Stage::Done, None, Instant::now()));
                    return Ok(None);
                };
                let frame = frame.inspect_err(|_| ticket.fail(Refusal::NODE))?;
                ticket.change(|e| {
                    e.stage = Stage::Running;
                    if body.is_end_stream()
                        || frame
                            .data_ref()
                            .is_some_and(|b| b.trim_ascii() == b"data: [DONE]")
                    {
                        e.end(Stage::Done, None, Instant::now());
                    }
                });
                Ok(Some((frame, (ticket, body))))
            },
        );
        StreamBody::new(frames).boxed_unsync()
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        let mut entries = self.requests.entries();
        if let Some(entry) = entries.get_mut(&self.id)
            && self.signal.same_channel(&entry.cancel.subscribe())
        {
            if entry.public {
                entry.end(Stage::Cancelled, None, Instant::now());
            } else {
                entry.cancel.send_replace(true);
                entries.remove(&self.id);
            }
        }
    }
}

#[cfg(test)]
mod tests;
