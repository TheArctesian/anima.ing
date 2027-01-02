//! The process group of a program that the runner starts by itself.

use rustix::process::{Pid, Signal, kill_process_group};
use tokio::process::Child;

/// Ends each process of the group when it is dropped, also when its task is stopped in the middle.
#[derive(Debug)]
pub struct Group(Option<Pid>);

impl Group {
    /// The group that `child` leads: it was started with `process_group(0)`.
    pub fn of(child: &Child) -> Self {
        Self(
            child
                .id()
                .and_then(|id| i32::try_from(id).ok())
                .and_then(Pid::from_raw),
        )
    }

    pub fn signal(&self, signal: Signal) {
        if let Some(group) = self.0 {
            // A group that already ended is what this wants: the error is not a fault.
            let _ = kill_process_group(group, signal);
        }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.signal(Signal::KILL);
    }
}
