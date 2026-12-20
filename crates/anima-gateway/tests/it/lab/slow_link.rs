//! A slow link that a test runs between the gateway and a server: a TCP proxy on 127.0.0.1 that
//! holds each piece of bytes until its [`Shaper`] lets it go. It needs no right beyond a socket.

pub(crate) mod profiles;
pub(crate) mod shaper;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until};

pub(crate) use shaper::{Profile, Shaper};

/// The most bytes read at once: smaller pieces follow the rate more closely.
const PIECE: usize = 16 * 1024;
/// The most bytes that the link holds in each direction, as the queue of a router does.
const MOST_HELD: usize = 256 * 1024;

pub(crate) struct SlowLink {
    /// Where the gateway connects in place of the server.
    pub(crate) address: SocketAddr,
    /// When the link started: the times of its profile count from here.
    pub(crate) started: Instant,
    /// The bytes that the link gave to the gateway from the server.
    carried: Arc<AtomicU64>,
    accepting: JoinHandle<()>,
}

impl SlowLink {
    pub(crate) async fn start(server: SocketAddr, profile: Profile) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port for the link");
        let address = listener.local_addr().expect("its address");
        let started = Instant::now();
        let carried = Arc::new(AtomicU64::new(0));
        let counted = Arc::clone(&carried);
        let accepting = tokio::spawn(async move {
            let mut connections = 0;
            while let Ok((near, _)) = listener.accept().await {
                connections += 1;
                let Ok(far) = TcpStream::connect(server).await else {
                    continue;
                };
                let link = Link {
                    profile,
                    started,
                    connection: connections,
                };
                link.carry(near, far, Arc::clone(&counted));
            }
        });
        Self {
            address,
            started,
            carried,
            accepting,
        }
    }

    pub(crate) fn carried(&self) -> u64 {
        self.carried.load(Ordering::Relaxed)
    }
}

impl Drop for SlowLink {
    /// The connections that are open go on until one of their ends closes.
    fn drop(&mut self) {
        self.accepting.abort();
    }
}

struct Link {
    profile: Profile,
    started: Instant,
    connection: u64,
}

impl Link {
    fn carry(&self, near: TcpStream, far: TcpStream, counted: Arc<AtomicU64>) {
        let _ = (near.set_nodelay(true), far.set_nodelay(true));
        let (near_read, near_write) = near.into_split();
        let (far_read, far_write) = far.into_split();
        let direction = |stream, counted| Direction {
            shaper: Shaper::new(self.profile, 2 * self.connection + stream),
            started: self.started,
            counted,
        };
        tokio::spawn(one_way(near_read, far_write, direction(0, None)));
        tokio::spawn(one_way(far_read, near_write, direction(1, Some(counted))));
    }
}

/// The times of one direction, and the counter of its bytes if they are counted.
struct Direction {
    shaper: Shaper,
    started: Instant,
    counted: Option<Arc<AtomicU64>>,
}

/// Carries one direction: the reader takes each piece as it comes and stamps it with the time it
/// may leave; the writer sends it at that time. The reader waits while the link holds the most.
async fn one_way(mut from: OwnedReadHalf, mut to: OwnedWriteHalf, direction: Direction) {
    let Direction {
        mut shaper,
        started,
        counted,
    } = direction;
    let room = Arc::new(Semaphore::new(MOST_HELD));
    let (held, mut leaving) =
        mpsc::unbounded_channel::<(Duration, Vec<u8>, OwnedSemaphorePermit)>();
    let writer = tokio::spawn(async move {
        while let Some((release, bytes, place)) = leaving.recv().await {
            sleep_until(started + release).await;
            if to.write_all(&bytes).await.is_err() {
                return;
            }
            if let Some(counted) = &counted {
                counted.fetch_add(bytes.len() as u64, Ordering::Relaxed);
            }
            drop(place);
        }
        let _ = to.shutdown().await;
    });
    let mut buffer = vec![0; PIECE];
    while let Ok(count @ 1..) = from.read(&mut buffer).await {
        let size = u32::try_from(count).expect("a piece fits u32");
        let Ok(place) = Arc::clone(&room).acquire_many_owned(size).await else {
            break;
        };
        let release = shaper.release(started.elapsed(), count);
        if held
            .send((release, buffer[..count].to_vec(), place))
            .is_err()
        {
            break;
        }
    }
    drop(held);
    let _ = writer.await;
}
