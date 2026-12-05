//! A connection ends when its route stops serving (K10 Section 4, version 0.7): the hub takes a
//! route out of the table when the consent at the machine is withdrawn or lost, and each open
//! connection of that route is then closed at the next read of the table.

use tokio::sync::watch;

/// Tells each open connection that the table of the hub was read again.
pub struct Table(watch::Sender<u64>);

impl Default for Table {
    fn default() -> Self {
        Self(watch::Sender::new(0))
    }
}

impl Table {
    /// The table was read again.
    pub fn read_again(&self) {
        self.0.send_modify(|reads| *reads = reads.wrapping_add(1));
    }

    /// Returns at the first read of the table after which `serves` is false; never while it
    /// stays true. It checks once more when it starts, after the first read, so a read between the
    /// check of the caller and this call is not missed.
    pub async fn until_withdrawn(&self, serves: impl Fn() -> bool) {
        let mut reads = self.0.subscribe();
        if *reads.borrow_and_update() > 0 && !serves() {
            return;
        }
        loop {
            if reads.changed().await.is_err() {
                std::future::pending::<()>().await;
            }
            if !serves() {
                return;
            }
        }
    }
}
