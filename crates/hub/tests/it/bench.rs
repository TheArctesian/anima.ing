//! What the benchmarks of the background jobs count beside the time: statements and processor time.

use std::{
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use tracing::{
    Event, Subscriber,
    subscriber::{DefaultGuard, set_default},
};
use tracing_subscriber::{Layer, layer::Context, layer::SubscriberExt as _, registry::Registry};

struct Counting(Arc<AtomicUsize>);

impl<S: Subscriber> Layer<S> for Counting {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        if event.metadata().target() == "sqlx::query" {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
}

/// Counts the statements of this thread, on which a test runs each of its tasks, until it is dropped.
pub struct Statements {
    count: Arc<AtomicUsize>,
    _guard: DefaultGuard,
}

impl Statements {
    pub fn counting() -> Self {
        let count = Arc::new(AtomicUsize::new(0));
        let guard = set_default(Registry::default().with(Counting(count.clone())));
        tracing::callsite::rebuild_interest_cache();
        Self {
            count,
            _guard: guard,
        }
    }

    pub fn taken(&self) -> usize {
        self.count.swap(0, Ordering::SeqCst)
    }
}

/// The processor time of this process in milliseconds, from `ps`, in steps of 10 ms on macOS.
pub fn processor_ms() -> f64 {
    let pid = std::process::id().to_string();
    let output = Command::new("ps")
        .args(["-o", "cputime=", "-p", &pid])
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    text.trim().split(':').fold(0.0, |total, part| {
        total * 60.0 + part.parse::<f64>().unwrap()
    }) * 1000.0
}
