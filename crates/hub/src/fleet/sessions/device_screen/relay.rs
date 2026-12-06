//! Bounded, scoped fanout of one authenticated node's simulator screen (K4 §13).

use std::{
    collections::HashMap,
    num::NonZeroU32,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Instant,
};

use daemon_core::device_screen::{
    ScreenFrame, ScreenObservations,
    avcc::{Packet, Sequence},
};
use tokio::sync::{broadcast, watch};
use uuid::Uuid;

use super::{Binding, Refused};
use crate::ids::{DeviceId, OperatorId};

const SCREEN_LIMIT: usize = 128;
const VIEWERS_PER_SCREEN: u32 = 4;
const FRAME_BACKLOG: usize = 2;

/// The authenticated daemon and exact lease generation that are allowed to share a screen.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Scope {
    pub account: OperatorId,
    pub lease: Uuid,
    pub generation: NonZeroU32,
    pub node: DeviceId,
}

impl From<Binding> for Scope {
    fn from(binding: Binding) -> Self {
        Self {
            account: binding.account,
            lease: binding.lease,
            generation: binding.generation,
            node: binding.node,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Video {
    pub frame: Option<ScreenFrame>,
    pub bytes: Arc<[u8]>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Audience {
    pub viewers: u32,
    pub joins: u64,
}

struct Channel {
    pictures: broadcast::Sender<Video>,
    viewers: watch::Sender<Audience>,
    closed: watch::Sender<bool>,
    configuration: Mutex<Option<Video>>,
}

impl Channel {
    fn configuration(&self) -> MutexGuard<'_, Option<Video>> {
        self.configuration
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn new() -> Self {
        Self {
            pictures: broadcast::channel(FRAME_BACKLOG).0,
            viewers: watch::channel(Audience::default()).0,
            closed: watch::channel(false).0,
            configuration: Mutex::default(),
        }
    }
}

#[derive(Clone, Default)]
pub struct Screens(Arc<Mutex<HashMap<Scope, Arc<Channel>>>>);

impl Screens {
    fn held(&self) -> MutexGuard<'_, HashMap<Scope, Arc<Channel>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn contains(&self, scope: Scope) -> bool {
        self.held().contains_key(&scope)
    }

    /// Register the node after checking its credential and the lease's ready node.
    ///
    /// # Errors
    ///
    /// Refuses a new lease when the hub's screen capacity is full.
    pub fn attach(&self, scope: Scope) -> Result<NodeScreen, Refused> {
        let mut held = self.held();
        if held.len() == SCREEN_LIMIT && !held.contains_key(&scope) {
            return Err(Refused);
        }
        let channel = Arc::new(Channel::new());
        if let Some(previous) = held.insert(scope, channel.clone()) {
            previous.closed.send_replace(true);
        }
        Ok(NodeScreen {
            registry: self.clone(),
            scope,
            channel,
            observations: ScreenObservations::new(scope.generation),
            sequence: Sequence::default(),
        })
    }

    /// Join a screen after redeeming a bound ticket and rechecking lease authority.
    ///
    /// # Errors
    ///
    /// Refuses a screen with no current node or no free viewer slot.
    pub fn view(&self, binding: Binding) -> Result<Viewer, Refused> {
        let scope = Scope::from(binding);
        let held = self.held();
        let channel = held.get(&scope).ok_or(Refused)?;
        if channel.viewers.borrow().viewers >= VIEWERS_PER_SCREEN {
            return Err(Refused);
        }
        let frames = channel.pictures.subscribe();
        let closed = channel.closed.subscribe();
        let first = channel.configuration().clone();
        channel.viewers.send_modify(|state| {
            state.viewers += 1;
            state.joins = state.joins.saturating_add(1);
        });
        Ok(Viewer {
            registry: self.clone(),
            scope,
            channel: Arc::downgrade(channel),
            frames,
            closed,
            first,
            sequence: Sequence::default(),
        })
    }

    /// End every viewer and the exact active node stream for this scope.
    pub fn close(&self, scope: Scope) {
        if let Some(channel) = self.held().remove(&scope) {
            channel.closed.send_replace(true);
        }
    }
}

pub struct NodeScreen {
    registry: Screens,
    scope: Scope,
    channel: Arc<Channel>,
    observations: ScreenObservations,
    sequence: Sequence,
}

impl NodeScreen {
    #[must_use]
    pub fn viewers(&self) -> watch::Receiver<Audience> {
        self.channel.viewers.subscribe()
    }

    #[must_use]
    pub fn audience(&self) -> Option<Audience> {
        let held = self.registry.held();
        let live = held.get(&self.scope)?;
        Arc::ptr_eq(live, &self.channel).then(|| *live.viewers.borrow())
    }

    pub fn pause(&mut self) {
        self.sequence = Sequence::default();
        self.channel.configuration().take();
    }

    #[must_use]
    pub fn closed(&self) -> watch::Receiver<bool> {
        self.channel.closed.subscribe()
    }

    /// Publish one validated packet. Only frames may carry observation metadata.
    ///
    /// # Errors
    ///
    /// Refuses an inactive stream, a malformed packet or stale observation metadata.
    pub fn publish(
        &mut self,
        frame: Option<ScreenFrame>,
        bytes: Arc<[u8]>,
        (now, joins): (Instant, u64),
    ) -> Result<(), Refused> {
        let held = self.registry.held();
        if !held
            .get(&self.scope)
            .is_some_and(|live| Arc::ptr_eq(live, &self.channel))
        {
            return Err(Refused);
        }
        let audience = *self.channel.viewers.borrow();
        if audience.viewers == 0 {
            self.sequence = Sequence::default();
            return Ok(());
        }
        if audience.joins != joins {
            return Ok(());
        }
        let packet = Packet::decode(&bytes).map_err(|_| Refused)?;
        let picture = matches!(packet, Packet::KeyFrame(_) | Packet::DeltaFrame(_));
        let mut sequence = self.sequence;
        if picture != frame.is_some() || !sequence.admits(packet) {
            return Err(Refused);
        }
        if let Some(frame) = frame {
            self.observations.observe(frame, now).map_err(|_| Refused)?;
        }
        self.sequence = sequence;
        let replay = matches!(packet, Packet::Configuration(_));
        let video = Video { frame, bytes };
        if replay {
            self.channel.configuration().replace(video.clone());
        }
        self.channel.pictures.send(video).map_err(|_| Refused)?;
        Ok(())
    }
}

impl Drop for NodeScreen {
    fn drop(&mut self) {
        let mut held = self.registry.held();
        if held
            .get(&self.scope)
            .is_some_and(|channel| Arc::ptr_eq(channel, &self.channel))
        {
            held.remove(&self.scope);
        }
        self.channel.closed.send_replace(true);
    }
}

pub struct Viewer {
    registry: Screens,
    scope: Scope,
    channel: std::sync::Weak<Channel>,
    frames: broadcast::Receiver<Video>,
    closed: watch::Receiver<bool>,
    first: Option<Video>,
    sequence: Sequence,
}

impl Viewer {
    /// Read one event. A lagging viewer reconnects for a new configuration and keyframe.
    ///
    /// # Errors
    ///
    /// Refuses when the stream closes or the viewer fell behind its bounded backlog.
    pub async fn next(&mut self) -> Result<Video, Refused> {
        loop {
            if *self.closed.borrow() {
                return Err(Refused);
            }
            let video = if let Some(first) = self.first.take() {
                first
            } else {
                tokio::select! {
                    biased;
                    _ = self.closed.changed() => return Err(Refused),
                    video = self.frames.recv() => video.map_err(|_| Refused)?,
                }
            };
            let packet = Packet::decode(&video.bytes).map_err(|_| Refused)?;
            if self.sequence.admits(packet) {
                return Ok(video);
            }
        }
    }
}

impl Drop for Viewer {
    fn drop(&mut self) {
        let Some(channel) = self.channel.upgrade() else {
            return;
        };
        let held = self.registry.held();
        if held
            .get(&self.scope)
            .is_some_and(|live| Arc::ptr_eq(live, &channel))
        {
            channel
                .viewers
                .send_modify(|state| state.viewers = state.viewers.saturating_sub(1));
        }
    }
}

#[cfg(test)]
mod tests;
