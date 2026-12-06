//! The main desktop composer owns one short on-device recording at a time.

use serde::Deserialize;
use tauri::{Runtime, Webview};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceAction {
    Probe,
    Start,
    Read,
    Finish,
    Cancel,
}

#[tauri::command]
pub async fn code_dictation<R: Runtime>(
    webview: Webview<R>,
    action: VoiceAction,
    session: Option<Uuid>,
) -> Result<serde_json::Value, String> {
    crate::web_view::caller(webview.label())
        .map_err(|_| "This view cannot use voice input.".to_owned())?;
    #[cfg(target_os = "macos")]
    {
        if matches!(action, VoiceAction::Start) && !webview.window().is_focused().unwrap_or(false) {
            return Err("Focus the Code window to start voice input.".into());
        }
        let verb = match action {
            VoiceAction::Probe => c"probe",
            VoiceAction::Start => c"start",
            VoiceAction::Read => c"read",
            VoiceAction::Finish => c"finish",
            VoiceAction::Cancel => c"cancel",
        };
        let id = if matches!(action, VoiceAction::Probe) {
            std::ffi::CString::default()
        } else {
            let id = session
                .filter(|id| !id.is_nil())
                .ok_or_else(|| "The voice session is missing.".to_owned())?;
            std::ffi::CString::new(id.to_string())
                .map_err(|_| "The voice session is invalid.".to_owned())?
        };
        let (send, receive) = tokio::sync::oneshot::channel();
        webview
            .run_on_main_thread(move || {
                let _ = send.send(mac::action(verb, &id));
            })
            .map_err(|_| "The desktop voice service could not start.".to_owned())?;
        receive
            .await
            .map_err(|_| "The desktop voice service stopped.".to_owned())?
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (action, session);
        Ok(serde_json::json!({"state": "unavailable"}))
    }
}

#[cfg(target_os = "macos")]
pub(super) fn close() {
    let _ = mac::action(c"cancel_all", c"");
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char};

    #[expect(
        unsafe_code,
        reason = "the macOS Speech bridge has a two-function C ABI"
    )]
    unsafe extern "C" {
        fn anima_dictation_action(verb: *const c_char, token: *const c_char) -> *mut c_char;
        fn anima_dictation_free(reply: *mut c_char);
    }

    #[expect(unsafe_code, reason = "copy and release the owned Speech bridge reply")]
    pub(super) fn action(verb: &CStr, token: &CStr) -> Result<serde_json::Value, String> {
        // SAFETY: the main-queue helper borrows both NUL-terminated inputs until it returns.
        let reply = unsafe { anima_dictation_action(verb.as_ptr(), token.as_ptr()) };
        if reply.is_null() {
            return Err("The desktop voice service returned no status.".into());
        }
        // SAFETY: a nonnull reply is a NUL-terminated allocation from the helper.
        let status = unsafe { serde_json::from_slice(CStr::from_ptr(reply).to_bytes()) };
        // SAFETY: the allocation has been copied and is returned to its owner once.
        unsafe { anima_dictation_free(reply) };
        status.map_err(|_| "The desktop voice service returned an invalid status.".into())
    }
}
