//! How the program file of a release goes out on `POST /daemon/v1/update/file` (K8 Section 8.3):
//! at most two files at once, a third request that waits a short time for a turn, and a file that
//! goes out too slowly or too long loses its turns (U11 review, F1). The hub knows which devices
//! get a file now, so a rollout does not read such a machine as not connected while its file
//! request holds its turn (U11 review, F3).

use std::{
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::ids::DeviceId;

/// The files that go out at the same time (K8 Section 8.3).
const FILES_AT_ONCE: usize = 2;

/// The longest that a file request waits for one of the two turns; then it is `503 UNAVAILABLE`.
pub const FILE_TURN_WAIT: Duration = Duration::from_mins(1);

/// The slowest rate at which a file goes on: the largest file (256 MiB) in the deadline of the
/// file route (10 minutes), about 447 KB/s (K8 Section 8.3).
pub const SLOWEST_BYTES_PER_SECOND: u64 = 256 * 1024 * 1024 / 600;

/// The time before the rate counts, for the slow start of a connection.
pub const RATE_GRACE: Duration = Duration::from_secs(30);

/// How often the watch of a file looks at its rate.
const WATCH_EVERY: Duration = Duration::from_secs(1);

/// True when `sent` bytes in `elapsed` are below [`SLOWEST_BYTES_PER_SECOND`], after
/// [`RATE_GRACE`].
#[must_use]
pub fn too_slow(sent: u64, elapsed: Duration) -> bool {
    elapsed > RATE_GRACE
        && u128::from(sent) * 1000 < u128::from(SLOWEST_BYTES_PER_SECOND) * elapsed.as_millis()
}

/// The turns of the file route, and the devices that ask for a file or get one now.
#[derive(Clone, Debug)]
pub struct FileTurns {
    turns: Arc<Semaphore>,
    sending: Arc<Mutex<Vec<DeviceId>>>,
}

impl Default for FileTurns {
    fn default() -> Self {
        Self {
            turns: Arc::new(Semaphore::new(FILES_AT_ONCE)),
            sending: Arc::default(),
        }
    }
}

/// The device of one file request; dropped, the device no longer counts as getting a file.
#[derive(Debug)]
struct Asking {
    device: DeviceId,
    sending: Arc<Mutex<Vec<DeviceId>>>,
}

impl Drop for Asking {
    fn drop(&mut self) {
        let mut sending = self.sending.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = sending.iter().position(|device| *device == self.device) {
            sending.swap_remove(at);
        }
    }
}

/// One of the two turns of the file route, held until the file ends.
#[derive(Debug)]
pub struct FileTurn {
    _permit: OwnedSemaphorePermit,
    _asking: Asking,
}

impl FileTurns {
    /// A turn for the file of `device`, after at most `wait`; `None` when no turn came free. The
    /// device counts as getting a file from the moment it asks.
    pub async fn take(&self, device: DeviceId, wait: Duration) -> Option<FileTurn> {
        self.sending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(device);
        let asking = Asking {
            device,
            sending: Arc::clone(&self.sending),
        };
        let permit = tokio::time::timeout(wait, Arc::clone(&self.turns).acquire_owned())
            .await
            .ok()?
            .ok()?;
        Some(FileTurn {
            _permit: permit,
            _asking: asking,
        })
    }

    /// Each device that asks for a file or gets one now; a device can be there twice.
    #[must_use]
    pub fn sending(&self) -> Vec<DeviceId> {
        self.sending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// A file that goes out: the bytes sent so far, and the turns `H` that it holds until it ends.
#[derive(Debug)]
struct Sending<H> {
    sent: AtomicU64,
    held: Mutex<Option<H>>,
}

impl<H> Sending<H> {
    fn ended(&self) -> bool {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_none()
    }

    fn end(&self) {
        drop(
            self.held
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
    }
}

/// The side of the file stream: it counts the bytes, and dropped, the file ends and its turns go.
#[derive(Debug)]
pub struct Counted<H>(Arc<Sending<H>>);

impl<H> Counted<H> {
    /// Counts `bytes` that go out; `false` once the watch ended the file, so the stream stops.
    #[must_use]
    pub fn counts(&self, bytes: usize) -> bool {
        if self.0.ended() {
            return false;
        }
        let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
        self.0.sent.fetch_add(bytes, Ordering::Relaxed);
        true
    }
}

impl<H> Drop for Counted<H> {
    fn drop(&mut self) {
        self.0.end();
    }
}

/// Starts a file that holds `held`, and its watch: the watch ends the file, and drops `held`, at
/// `deadline` or when the file goes slower than [`too_slow`] allows. The watch does not wait for
/// the connection, so a client that stops reading holds no turn.
#[must_use]
pub fn start_sending<H: Send + 'static>(held: H, deadline: Duration) -> Counted<H> {
    let sending = Arc::new(Sending {
        sent: AtomicU64::new(0),
        held: Mutex::new(Some(held)),
    });
    tokio::spawn(watch(Arc::clone(&sending), deadline));
    Counted(sending)
}

async fn watch<H>(sending: Arc<Sending<H>>, deadline: Duration) {
    let started = tokio::time::Instant::now();
    loop {
        tokio::time::sleep(WATCH_EVERY).await;
        if sending.ended() {
            return;
        }
        let elapsed = started.elapsed();
        if elapsed >= deadline || too_slow(sending.sent.load(Ordering::Relaxed), elapsed) {
            sending.end();
            return;
        }
    }
}
