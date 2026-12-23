//! The native screen of a Mac for the web view (RA-084). The commands hold the ticket token and what the person typed,
//! so nothing here logs an argument (LOG-007).

use serde_json::Value;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_remote_display::{Area, Message, NotDone, Opening, RemoteDisplay};

const NOT_DONE: &str = "iOS did not answer for the remote display.";

fn done(result: Result<(), NotDone>) -> Result<(), &'static str> {
    result.map_err(|NotDone| NOT_DONE)
}

/// Opens the tunnel of a session at `url` in the native screen `id`; `on_event` hears it.
///
/// # Errors
/// When the native side did not open it.
#[tauri::command]
pub async fn remote_display_open<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    url: String,
    on_event: Channel<Value>,
) -> Result<(), &'static str> {
    let opening = Opening { id, url, on_event };
    done(app.state::<RemoteDisplay<R>>().open(opening).await)
}

/// Sends instructions, keys and pasted text to the screen `id`, in their order.
///
/// # Errors
/// When the native side did not answer.
#[tauri::command]
pub async fn remote_display_send<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    messages: Vec<Message>,
) -> Result<(), &'static str> {
    done(app.state::<RemoteDisplay<R>>().send(id, messages).await)
}

/// Shows the screen `id` at `frame` of the page except in `holes`; no frame hides it.
///
/// # Errors
/// When the native side did not answer.
#[tauri::command]
pub async fn remote_display_place<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    frame: Option<Area>,
    holes: Vec<Area>,
) -> Result<(), &'static str> {
    done(
        app.state::<RemoteDisplay<R>>()
            .place(id, frame, holes)
            .await,
    )
}

/// Ends the session of the screen `id` and removes it.
///
/// # Errors
/// When the native side did not answer.
#[tauri::command]
pub async fn remote_display_close<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<(), &'static str> {
    done(app.state::<RemoteDisplay<R>>().close(id).await)
}
