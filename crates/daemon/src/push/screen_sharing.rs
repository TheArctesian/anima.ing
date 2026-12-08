//! The screen-sharing side of the pusher (K8 Section 11): each `Accepted` goes to
//! [`ScreenSharing`].

use chrono::{DateTime, Utc};
use daemon_core::wire::PushAccepted;

use super::Pusher;
use crate::keys::keeper::Asking;
use crate::screen_sharing::ScreenSharing;

impl Pusher {
    /// The same pusher with the screen-sharing setup of `sharing`: each answer that names a
    /// request runs it once (K8 Section 11).
    #[must_use]
    pub fn with_screen_sharing(self, sharing: ScreenSharing) -> Self {
        Self {
            screen_sharing: Some(sharing),
            ..self
        }
    }

    /// Runs the screen-sharing request of the hub's `Accepted`, or checks krfb for drift.
    pub(super) async fn follow_screen_sharing(
        &mut self,
        accepted: &PushAccepted,
        now: DateTime<Utc>,
    ) {
        let Some(sharing) = &mut self.screen_sharing else {
            return;
        };
        let asking = Asking {
            hub: &self.hub,
            token: &self.credential.token,
            device: self.device,
        };
        sharing.follow(&asking, accepted.screen_sharing, now).await;
    }
}
