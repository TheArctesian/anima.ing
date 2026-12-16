//! One in-flight request per device. No directory listing is retained by the hub.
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
#[derive(Clone, Default)]
pub(crate) struct Queue(Arc<Mutex<HashMap<DeviceId, Waiting>>>);

impl std::fmt::Debug for Queue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Queue").finish_non_exhaustive()
    }
}

impl Queue {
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
