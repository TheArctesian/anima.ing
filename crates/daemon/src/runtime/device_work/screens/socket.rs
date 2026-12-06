use std::{num::NonZeroU32, sync::Arc, time::Duration};

use daemon_core::device_screen::wire::{HubControl, NodeControl, capture_deadline};
use tokio::{
    sync::Mutex,
    time::{self, Instant},
};

use super::super::{HubTarget, credential, platforms::Adapters};
use super::encode::{Observation, Pictures, Pixels};
use crate::{device_leases::ios::LeaseGeneration, hub::work::screen::DeviceScreenSocket};

#[cfg(test)]
mod tests;

const BETWEEN_PICTURES: Duration = Duration::from_millis(500);
const PERMIT_WAIT: Duration = Duration::from_secs(2);

enum Permit {
    NoViewers,
    Until(Instant),
}

pub(super) async fn watch(target: HubTarget, store: Arc<Mutex<Adapters>>, lease: LeaseGeneration) {
    let (id, generation) = lease.ids();
    let Some(credential) = credential(&target).await else {
        return;
    };
    let Ok(socket) = target
        .hub
        .open_device_screen(&credential.token, id, generation)
        .await
    else {
        return;
    };
    drop(credential);
    Session::new(socket, generation).watch(&store, lease).await;
}

struct Session {
    socket: DeviceScreenSocket,
    generation: NonZeroU32,
    observation: Observation,
    pictures: Option<Pictures>,
    viewers: u32,
    joins: u64,
    challenge: u32,
    key_needed: bool,
}

impl Session {
    fn new(socket: DeviceScreenSocket, generation: NonZeroU32) -> Self {
        Self {
            socket,
            generation,
            observation: Observation::default(),
            pictures: None,
            viewers: 0,
            joins: 0,
            challenge: 0,
            key_needed: true,
        }
    }

    async fn watch(&mut self, store: &Mutex<Adapters>, lease: LeaseGeneration) {
        loop {
            let result = if self.viewers == 0 {
                control(&mut self.socket)
                    .await
                    .and_then(|message| self.audience(message))
            } else {
                self.visible_step(store, lease).await
            };
            if result.is_none() {
                break;
            }
        }
    }

    async fn visible_step(
        &mut self,
        store: &Mutex<Adapters>,
        lease: LeaseGeneration,
    ) -> Option<()> {
        tokio::select! {
            biased;
            received = control(&mut self.socket) => self.audience(received?),
            () = time::sleep(BETWEEN_PICTURES) => self.capture(store, lease).await,
        }
    }

    fn audience(&mut self, message: HubControl) -> Option<()> {
        let HubControl::Audience { viewers, joins } = message else {
            return None;
        };
        if joins < self.joins {
            return None;
        }
        if joins > self.joins {
            self.key_needed = true;
        }
        if viewers == 0 {
            self.pictures = None;
        }
        self.viewers = viewers;
        self.joins = joins;
        Some(())
    }

    async fn capture(&mut self, store: &Mutex<Adapters>, lease: LeaseGeneration) -> Option<()> {
        let Permit::Until(permit) = time::timeout(PERMIT_WAIT, self.permit()).await.ok()?? else {
            return Some(());
        };
        let snapshot = async { store.lock().await.capture_simulator(lease, permit).await };
        let image = tokio::select! {
            biased;
            received = control(&mut self.socket) => return self.audience(received?),
            image = time::timeout_at(permit, snapshot) => match image {
                Ok(Ok(image)) => image,
                _ => return Some(()),
            }
        };
        let pictures = self.pictures.get_or_insert_with(Pictures::open);
        let pixels = tokio::select! {
            biased;
            received = control(&mut self.socket) => {
                self.pictures = None;
                self.key_needed = true;
                return self.audience(received?);
            }
            encoded = time::timeout_at(permit, pictures.encode(image, self.key_needed)) => encoded.ok()??,
        };
        time::timeout_at(permit, self.publish(pixels)).await.ok()?
    }

    async fn permit(&mut self) -> Option<Permit> {
        self.challenge = self.challenge.checked_add(1)?;
        let message = NodeControl::CapturePermit {
            challenge: self.challenge,
        };
        let request = serde_json::to_string(&message).ok()?;
        let sent = Instant::now();
        self.socket.send_text(&request).await.ok()?;
        loop {
            match control(&mut self.socket).await? {
                HubControl::CapturePermit {
                    challenge,
                    permit_ms,
                } if challenge == self.challenge => {
                    if self.viewers == 0 || permit_ms == 0 {
                        return Some(Permit::NoViewers);
                    }
                    let deadline =
                        capture_deadline(sent.into_std(), Instant::now().into_std(), permit_ms)?;
                    return Some(Permit::Until(Instant::from_std(deadline)));
                }
                message => self.audience(message)?,
            }
        }
    }

    async fn publish(&mut self, pixels: Pixels) -> Option<()> {
        if self.key_needed && !pixels.key {
            return None;
        }
        if let Some(config) = pixels.config {
            self.socket.publish(None, config).await.ok()?;
        }
        let frame = self.observation.frame(self.generation, pixels.display)?;
        let header = serde_json::to_string(&frame).ok()?;
        self.socket
            .publish(Some(&header), pixels.picture)
            .await
            .ok()?;
        self.key_needed = false;
        Some(())
    }
}

async fn control(socket: &mut DeviceScreenSocket) -> Option<HubControl> {
    let data = socket.recv_text().await.ok()??;
    serde_json::from_slice(&data).ok()
}
