//! Expiry for launches waiting for the holder or provider.

use super::Runner;
use crate::threads::wire;

impl Runner {
    /// Ends each thread that is still starting after [`crate::threads::runner::silence::FIRST_ANSWER`]; its end
    /// says which program at which path said nothing (TH97).
    pub(in crate::threads::runner) async fn end_the_silent(&mut self) {
        self.expire_side_chats().await;
        self.expire_delegated_briefs();
        let threads: Vec<_> = self
            .threads
            .values()
            .map(|thread| (thread.row.id, thread.row.state, thread.row.started))
            .collect();
        for id in self.silence.overdue(&threads, chrono::Utc::now()) {
            let stop = wire::Action::Stop {
                thread: id.to_string(),
            };
            if self.command(stop).await.is_some() {
                self.note(super::super::log::Kind::Stop, Some(id), "no first answer");
            }
        }
    }
}
