use std::sync::{Arc, LazyLock};
use std::time::Duration;

use notify_rust::{Notification, NotificationResponse, Timeout};
use tauri::{AppHandle, Emitter, EventTarget, Manager, Runtime};
use tokio::{sync::Semaphore, time};
use uuid::Uuid;

use crate::web_view::MAIN;

const OPEN: &str = "open-thread";
const OPEN_EVENT: &str = "agent-thread:notification-open";
const DISPLAY_MS: u32 = 60_000;
const WAIT_FOR_ACTION: Duration = Duration::from_secs(65);
static WATCHES: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(64)));

pub(super) async fn show<R: Runtime>(
    app: &AppHandle<R>,
    thread: Uuid,
    title: &str,
    words: &str,
) -> bool {
    let Ok(watch) = WATCHES.clone().try_acquire_owned() else {
        return false;
    };
    let Ok(shown) = Notification::new()
        .appname("Anima.ing")
        .summary(title)
        .body(words)
        .action("default", "Open thread")
        .action(OPEN, "Open thread")
        .timeout(Timeout::Milliseconds(DISPLAY_MS))
        .show_async()
        .await
    else {
        return false;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = time::timeout(
            WAIT_FOR_ACTION,
            shown.wait_for_action_async(|response| {
                if response.is_default_action()
                    || matches!(response, NotificationResponse::Action(action) if action == OPEN)
                {
                    open(&app, thread);
                }
            }),
        )
        .await;
        drop(watch);
    });
    true
}

fn open<R: Runtime>(app: &AppHandle<R>, thread: Uuid) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        let _ = app.emit_to(EventTarget::webview_window(MAIN), OPEN_EVENT, thread);
    }
}
