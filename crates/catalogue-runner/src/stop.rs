//! A signal that ends the test, so that the clean-up still runs.

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use tokio::signal::unix::{SignalKind, signal};

#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    /// Asked by SIGINT and SIGTERM, which no longer end the process.
    ///
    /// # Errors
    /// The signals cannot be received.
    pub fn at_signals() -> io::Result<Self> {
        let stop = Self::default();
        let asked = stop.clone();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()?;
        let (mut interrupt, mut terminate) = {
            let _entered = runtime.enter();
            (
                signal(SignalKind::interrupt())?,
                signal(SignalKind::terminate())?,
            )
        };
        thread::spawn(move || {
            runtime.block_on(async {
                tokio::select! {
                    _ = interrupt.recv() => (),
                    _ = terminate.recv() => (),
                }
            });
            asked.ask();
        });
        Ok(stop)
    }

    pub fn ask(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    #[must_use]
    pub fn asked(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// How long one part of the test may go on. The clean-up has no `stop`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Until<'a> {
    pub deadline: Instant,
    pub stop: Option<&'a Stop>,
}

impl<'a> Until<'a> {
    pub(crate) fn after(limit: Duration, stop: Option<&'a Stop>) -> Self {
        Self {
            deadline: Instant::now() + limit,
            stop,
        }
    }

    pub(crate) fn left(&self) -> Duration {
        self.deadline.saturating_duration_since(Instant::now())
    }

    pub(crate) fn stopped(&self) -> bool {
        self.stop.is_some_and(Stop::asked)
    }
}
