//! The last bytes that one Docker command wrote, kept for the log of a failed apply
//! (R-NEW-applyprogress). The bytes stay in this program until the apply owner redacts them.
use std::{
    io::Read,
    sync::{Arc, Mutex, PoisonError},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

/// The bytes that a tail keeps: the end of the output, where Compose writes its error.
pub(crate) const TAIL_BYTES: usize = 8 * 1024;

/// The time that the readers get to empty the pipes after the command ended. A process that the
/// command left behind can hold a pipe open; the tail then keeps what it read so far.
const SETTLE: Duration = Duration::from_millis(500);

#[derive(Clone, Default)]
pub(crate) struct Tail(Arc<Mutex<Vec<u8>>>);

impl Tail {
    pub(crate) fn take(&self) -> Vec<u8> {
        std::mem::take(&mut *self.lock())
    }

    pub(super) fn clear(&self) {
        self.lock().clear();
    }

    pub(super) fn follow(&self, mut source: impl Read + Send + 'static) -> JoinHandle<()> {
        let tail = self.clone();
        thread::spawn(move || {
            let mut buffer = [0; 1024];
            while let Ok(count) = source.read(&mut buffer) {
                if count == 0 {
                    break;
                }
                tail.push(&buffer[..count]);
            }
        })
    }

    pub(super) fn settle(readers: impl IntoIterator<Item = JoinHandle<()>>) {
        let until = Instant::now() + SETTLE;
        for reader in readers {
            while !reader.is_finished() && Instant::now() < until {
                thread::sleep(Duration::from_millis(10));
            }
        }
    }

    fn push(&self, bytes: &[u8]) {
        let mut kept = self.lock();
        kept.extend_from_slice(bytes);
        let over = kept.len().saturating_sub(TAIL_BYTES);
        kept.drain(..over);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<u8>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
