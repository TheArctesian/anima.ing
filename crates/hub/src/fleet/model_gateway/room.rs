//! How much the gateway carries at one time: requests for all computers and for each one, and the
//! bytes of the bodies that arrive or wait.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use axum::body::Body;
use http_body_util::BodyExt as _;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::refusal::{self, Refusal};
use crate::ids::DeviceId;

const MOST_REQUESTS: usize = 64;
/// So that one computer cannot take each place.
const MOST_OF_ONE: usize = 16;
const MOST_BODY: usize = 32 << 20;
/// For a short time the hub holds up to three forms of a body: as it came, in members, as it goes.
const MOST_BODIES: usize = 128 << 20;
const MOST_BODIES_OF_ONE: usize = 64 << 20;

/// What one computer uses.
struct Share {
    places: usize,
    bytes: Arc<Semaphore>,
}

type Shares = Arc<Mutex<HashMap<DeviceId, Share>>>;
/// The bytes of a body, of all computers and of the one that sent it.
pub(super) type Held = [OwnedSemaphorePermit; 2];

#[derive(Clone)]
pub(super) struct Room {
    requests: Arc<Semaphore>,
    bytes: Arc<Semaphore>,
    shares: Shares,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            requests: Arc::new(Semaphore::new(MOST_REQUESTS)),
            bytes: Arc::new(Semaphore::new(MOST_BODIES)),
            shares: Shares::default(),
        }
    }
}

/// The place of one request, until it is dropped.
pub(super) struct Place {
    _permit: OwnedSemaphorePermit,
    computer: DeviceId,
    /// The room for the bodies of this computer.
    pub bytes: Arc<Semaphore>,
    shares: Shares,
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut shares = self.shares.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(share) = shares.get_mut(&self.computer) {
            share.places -= 1;
            if share.places == 0 {
                shares.remove(&self.computer);
            }
        }
    }
}

impl Room {
    pub fn enter(&self, computer: DeviceId) -> Result<Place, Refusal> {
        let permit = self.requests.clone().try_acquire_owned();
        let permit = permit.map_err(|_| refusal::QUEUE_FULL)?;
        let mut shares = self.shares.lock().unwrap_or_else(PoisonError::into_inner);
        let share = shares.entry(computer).or_insert_with(|| Share {
            places: 0,
            bytes: Arc::new(Semaphore::new(MOST_BODIES_OF_ONE)),
        });
        if share.places == MOST_OF_ONE {
            return Err(refusal::QUEUE_FULL);
        }
        share.places += 1;
        let bytes = share.bytes.clone();
        Ok(Place {
            _permit: permit,
            computer,
            bytes,
            shares: self.shares.clone(),
        })
    }

    /// The whole body. Each part takes room when it arrives, so a slow upload reserves nothing.
    pub async fn read(
        &self,
        of_one: &Arc<Semaphore>,
        mut body: Body,
    ) -> Result<(Vec<u8>, Held), Refusal> {
        let take = |count| {
            let all = self.bytes.clone().try_acquire_many_owned(count);
            let one = of_one.clone().try_acquire_many_owned(count);
            all.and_then(|all| one.map(|one| [all, one]))
                .map_err(|_| refusal::QUEUE_FULL)
        };
        let mut held = take(0)?;
        let mut whole = Vec::new();
        while let Some(frame) = body.frame().await {
            let Ok(part) = frame.map_err(|_| refusal::BROKEN_OFF)?.into_data() else {
                continue;
            };
            if part.len() > MOST_BODY - whole.len() {
                return Err(refusal::TOO_LARGE);
            }
            let count = u32::try_from(part.len()).map_err(|_| refusal::TOO_LARGE)?;
            for (held, more) in held.iter_mut().zip(take(count)?) {
                held.merge(more);
            }
            whole.extend_from_slice(&part);
        }
        Ok((whole, held))
    }
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use uuid::Uuid;

    use super::{MOST_BODY, MOST_OF_ONE, Room};
    use crate::ids::DeviceId;

    #[test]
    fn one_computer_cannot_take_each_place() {
        let room = Room::default();
        let [one, other] = [1, 2].map(|id| DeviceId::from(Uuid::from_u128(id)));
        let mut places: Vec<_> = (0..MOST_OF_ONE).map(|_| room.enter(one)).collect();
        assert!(places.iter().all(Result::is_ok));
        assert!(room.enter(one).is_err());
        assert!(room.enter(other).is_ok());
        places.pop();
        assert!(room.enter(one).is_ok());
    }

    #[tokio::test]
    async fn the_bodies_of_one_computer_leave_room_for_another() {
        let room = Room::default();
        let places = [1, 1, 1, 2].map(|id| room.enter(DeviceId::from(Uuid::from_u128(id))));
        let [first, second, third, other] = places.map(Result::unwrap);
        let body = || Body::from(vec![b'x'; MOST_BODY]);
        let held = (
            room.read(&first.bytes, body()).await.unwrap(),
            room.read(&second.bytes, body()).await.unwrap(),
        );
        assert!(room.read(&third.bytes, body()).await.is_err());
        assert!(room.read(&other.bytes, body()).await.is_ok());
        drop(held);
        assert!(room.read(&third.bytes, body()).await.is_ok());
    }
}
