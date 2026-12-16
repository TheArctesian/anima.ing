//! One in-flight request per device. Keep a short-lived, bounded lookup for saving selected names.
use crate::ids::DeviceId;
use async_graphql::SimpleObject;
use daemon_core::wire::{
    directory::{Message, Page, Request},
    folder_id,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::oneshot;
use uuid::Uuid;

#[derive(SimpleObject)]
pub(crate) struct StorageDirectory {
    path: String,
    children: Vec<StorageChild>,
    more: bool,
}
#[derive(SimpleObject)]
struct StorageChild {
    id: String,
    path: String,
}

struct Waiting {
    request: Request,
    send: oneshot::Sender<Option<Page>>,
}
type Recent = HashMap<(DeviceId, String), (std::time::Instant, String)>;
#[derive(Clone, Default)]
pub(crate) struct Queue(Arc<Mutex<HashMap<DeviceId, Waiting>>>, Arc<Mutex<Recent>>);

impl std::fmt::Debug for Queue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Queue").finish_non_exhaustive()
    }
}

impl Queue {
    pub(crate) fn remember(&self, id: DeviceId, paths: &[String]) {
        if let Ok(mut recent) = self.1.lock() {
            recent.retain(|_, (when, _)| when.elapsed() < Duration::from_mins(30));
            for path in paths {
                if recent.len() >= 8192 {
                    break;
                }
                recent.insert(
                    (id, folder_id(path)),
                    (std::time::Instant::now(), path.clone()),
                );
            }
        }
    }
    pub(crate) fn label(&self, id: DeviceId, key: &str) -> Option<String> {
        let recent = self.1.lock().ok()?;
        let (when, path) = recent.get(&(id, key.to_owned()))?;
        (when.elapsed() < Duration::from_mins(30)).then(|| path.clone())
    }

    pub(crate) async fn list(
        &self,
        id: DeviceId,
        parent: Option<String>,
        offset: i32,
    ) -> Option<StorageDirectory> {
        let request = Request {
            ticket: Uuid::now_v7(),
            parent,
            offset: usize::try_from(offset).ok()?,
        };
        if !request.valid() {
            return None;
        }
        let (send, rx) = oneshot::channel();
        {
            let mut queue = self.0.lock().ok()?;
            queue.retain(|_, w| !w.send.is_closed());
            if queue.len() >= 128 || queue.contains_key(&id) {
                return None;
            }
            queue.insert(id, Waiting { request, send });
        }
        let page = tokio::time::timeout(Duration::from_secs(22), rx)
            .await
            .ok()?
            .ok()??;
        self.remember(id, &page.children);
        Some(StorageDirectory {
            path: page.parent,
            more: page.more,
            children: page
                .children
                .into_iter()
                .map(|path| StorageChild {
                    id: folder_id(&path),
                    path,
                })
                .collect(),
        })
    }

    pub(crate) fn exchange(&self, id: DeviceId, message: Message) -> Option<Request> {
        let mut queue = self.0.lock().ok()?;
        let current = queue.get(&id)?;
        if current.send.is_closed() {
            queue.remove(&id);
            return None;
        }
        if let Message::Reply { ticket, page } = message
            && ticket == current.request.ticket
        {
            let waiting = queue.remove(&id)?;
            let _ = waiting
                .send
                .send(page.filter(|p| p.matches(&waiting.request)));
            return None;
        }
        Some(current.request.clone())
    }
}
