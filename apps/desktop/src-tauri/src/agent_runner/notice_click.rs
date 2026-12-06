use serde_json::Value;
use uuid::Uuid;

#[cfg(any(target_os = "macos", target_os = "windows"))]
use tauri::{AppHandle, Runtime};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use tauri_plugin_notification::NotificationExt as _;

#[cfg(any(target_os = "macos", target_os = "windows"))]
use super::RunnerError;

#[cfg(any(target_os = "macos", target_os = "windows"))]
const THREAD_MARKER: &str = "anima-code-thread";

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) fn register<R: Runtime>(app: &AppHandle<R>) {
    let target = app.clone();
    if app
        .notification()
        .on_action(move |action| {
            let marker = action
                .notification()
                .and_then(|note| note.extra().get(THREAD_MARKER));
            if let Some(thread) = action_thread(action.action_id(), marker) {
                let app = target.clone();
                let _ = target.run_on_main_thread(move || super::open_notification(&app, thread));
            }
        })
        .is_err()
    {
        tauri_plugin_log::log::warn!("system notification activation could not be registered");
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(super) fn show<R: Runtime>(
    app: &AppHandle<R>,
    thread: Uuid,
    title: String,
    words: String,
) -> Result<(), RunnerError> {
    app.notification()
        .builder()
        .title(title)
        .body(words)
        .extra(THREAD_MARKER, thread)
        .show()
        .map_err(|_| RunnerError::Notification)
}

fn action_thread(action: &str, marker: Option<&Value>) -> Option<Uuid> {
    if action != "tap" {
        return None;
    }
    Uuid::parse_str(marker?.as_str()?)
        .ok()
        .filter(|thread| !thread.is_nil())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_tap_on_a_marked_thread_notification_selects_that_thread() {
        let thread = Uuid::from_u128(1);
        let marker = json!(thread.to_string());
        assert_eq!(action_thread("tap", Some(&marker)), Some(thread));
        assert!(action_thread("dismiss", Some(&marker)).is_none());
        assert!(action_thread("tap", None).is_none());
        assert!(action_thread("tap", Some(&json!(1))).is_none());
        assert!(action_thread("tap", Some(&json!("invalid"))).is_none());
        assert!(action_thread("tap", Some(&json!(Uuid::nil().to_string()))).is_none());
    }
}
