//! Navigation and viewport controls for the operator's local Code preview.

#[cfg(target_os = "macos")]
pub mod capture;
#[cfg(target_os = "macos")]
pub mod element;
#[cfg(target_os = "macos")]
mod evaluate;
#[cfg(any(target_os = "macos", test))]
mod evidence;
#[cfg(target_os = "macos")]
mod pick_stamp;

use serde::Deserialize;
use tauri::{Manager, Webview};

use super::{
    Tabs, WebViewError,
    address::{WebUrl, may_navigate},
    caller,
    tabs::TabId,
};

#[derive(Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum LocalControl {
    Navigate { url: String },
    Zoom { scale: f64 },
    Stop,
}

#[tauri::command]
pub async fn web_view_local_control(
    webview: Webview,
    tab_id: &str,
    control: LocalControl,
) -> Result<(), WebViewError> {
    caller(webview.label())?;
    let app = webview.app_handle();
    let id = TabId::parse(tab_id)?;
    let held = app.state::<Tabs>().get(&id)?;
    if !held.local_preview || held.popped_out {
        return Err(WebViewError::Arguments);
    }
    let view = app
        .get_webview(&id.view_label())
        .ok_or(WebViewError::UnknownTab)?;
    match control {
        LocalControl::Navigate { url } => {
            let target = WebUrl::parse(&url)?;
            if !may_navigate(target.as_url(), false, Some(&held.url.as_url().origin())) {
                return Err(WebViewError::Arguments);
            }
            view.navigate(target.as_url().clone())
        }
        LocalControl::Zoom { scale } => {
            if !(0.1..=1.0).contains(&scale) {
                return Err(WebViewError::Arguments);
            }
            view.set_zoom(scale)
        }
        LocalControl::Stop => view.eval("window.stop()"),
    }
    .map_err(|_| WebViewError::Native)
}
