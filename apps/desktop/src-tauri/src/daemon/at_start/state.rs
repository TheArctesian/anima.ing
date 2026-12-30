//! What the update at the start of the app left: whether it still runs, and the daemon that stays older (HMD-055).

use std::sync::{Mutex, PoisonError};

use tauri::{Runtime, State, Webview};
use tokio::sync::watch;

use super::{
    super::{DaemonError, from_main},
    Notice,
};

#[derive(Default)]
pub struct Notices {
    lasting: Mutex<Option<Notice>>,
    running: watch::Sender<bool>,
}

/// The update runs until this is dropped.
pub struct Running<'a>(&'a watch::Sender<bool>);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0.send_replace(false);
    }
}

impl Notices {
    pub fn begin(&self) {
        self.running.send_replace(true);
    }

    pub const fn ends(&self) -> Running<'_> {
        Running(&self.running)
    }

    pub fn set(&self, lasting: Option<Notice>) {
        *self.lasting.lock().unwrap_or_else(PoisonError::into_inner) = lasting;
    }

    pub fn lasting(&self) -> Option<Notice> {
        self.lasting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The daemon that is older than the app and stays, once the update of this start ended.
    async fn after_update(&self) -> Option<Notice> {
        // The sender lives as long as `self`, so the wait has no error to give.
        let _ = self.running.subscribe().wait_for(|running| !running).await;
        self.lasting()
    }
}

/// Answers when the update of this start ended. A read only: unlike `daemon_update_notice`, it
/// leaves each notice to be shown.
#[tauri::command]
pub async fn daemon_update_state<R: Runtime>(
    webview: Webview<R>,
    notices: State<'_, Notices>,
) -> Result<Option<Notice>, DaemonError> {
    from_main(webview.label())?;
    Ok(notices.after_update().await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hmd_055_the_state_waits_for_the_update_and_then_names_the_older_daemon() {
        let notices = Notices::default();
        assert_eq!(notices.after_update().await, None, "no update ran");
        notices.begin();
        let older = Notice::Older {
            installed: Some("0.0.39".to_owned()),
            app: "0.0.44".to_owned(),
            why: "sign-in".to_owned(),
        };
        let update = async {
            let _ended = notices.ends();
            tokio::task::yield_now().await;
            notices.set(Some(older.clone()));
        };
        let (state, ()) = tokio::join!(notices.after_update(), update);
        assert_eq!(state, Some(older));
    }
}
