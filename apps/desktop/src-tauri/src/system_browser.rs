//! Opens a device's web interface in the operator's own browser where a web view cannot pin (D-9).
//! Only `http` and `https` addresses; the URL is never logged (LOG-007).

#[cfg(unix)]
use std::time::Duration;

use serde::{Serialize, Serializer, ser::SerializeStruct};
use tauri_plugin_log::log;

#[cfg(unix)]
use crate::os_program::{self, OPENER_PATIENCE, OsProgramError};

use crate::web_view::{WebUrl, WebViewError};

/// An absolute path, so `PATH` cannot swap it.
#[cfg(unix)]
const OPENER: &str = if cfg!(target_os = "macos") {
    "/usr/bin/open"
} else {
    "/usr/bin/xdg-open"
};

/// Carries no URL or OS error text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SystemBrowserError {
    #[error("the address cannot be opened: {}", .0.code())]
    Address(WebViewError),
    #[error("there is no browser opener on this system")]
    Unavailable,
    #[error("the browser did not open")]
    Failed,
}

impl SystemBrowserError {
    /// Stable code the client switches on.
    fn code(self) -> &'static str {
        match self {
            Self::Address(error) => error.code(),
            Self::Unavailable => "unavailable",
            Self::Failed => "failed",
        }
    }
}

/// Serialises as `{ "code": ... }` and nothing else (WP-31 "Shell interface").
impl Serialize for SystemBrowserError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("SystemBrowserError", 1)?;
        out.serialize_field("code", self.code())?;
        out.end()
    }
}

/// A checked URL starts with its scheme, so the opener cannot read it as an option.
#[cfg(unix)]
fn open_with(opener: &str, url: &WebUrl, patience: Duration) -> Result<(), SystemBrowserError> {
    os_program::open_within(opener, url.as_str().as_ref(), patience).map_err(|error| match error {
        OsProgramError::NotFound => SystemBrowserError::Unavailable,
        _ => SystemBrowserError::Failed,
    })
}

#[tauri::command]
pub async fn system_browser_open(
    webview: tauri::Webview,
    url: String,
) -> Result<(), SystemBrowserError> {
    let opened = match crate::web_view::caller(webview.label()).and_then(|()| WebUrl::parse(&url)) {
        Ok(url) => tauri::async_runtime::spawn_blocking(move || open_url(&url))
            .await
            .map_err(|_| SystemBrowserError::Failed)
            .flatten(),
        Err(error) => Err(SystemBrowserError::Address(error)),
    };
    if let Err(error) = opened {
        log::warn!("the system browser did not open: {}", error.code());
    }
    opened
}

#[cfg(all(test, unix))]
mod tests {
    use super::{OPENER_PATIENCE, SystemBrowserError, open_with};
    use crate::web_view::{WebUrl, WebViewError};

    fn open(opener: &str) -> Result<(), SystemBrowserError> {
        open_with(opener, &url(), OPENER_PATIENCE)
    }

    fn url() -> WebUrl {
        WebUrl::parse("https://192.0.2.7:8443/admin").unwrap()
    }

    #[test]
    fn web_004_an_opener_that_succeeds_opens_the_address() {
        assert_eq!(open("true"), Ok(()));
    }

    #[test]
    fn web_004_an_opener_that_fails_is_reported_as_failed() {
        assert_eq!(open("false"), Err(SystemBrowserError::Failed));
    }

    #[test]
    fn web_004_a_missing_opener_is_reported_as_unavailable() {
        assert_eq!(
            open("/nonexistent/anima-opener"),
            Err(SystemBrowserError::Unavailable)
        );
    }

    #[test]
    fn log_007_the_error_crosses_to_the_client_as_a_code_only() {
        let json = serde_json::to_value(SystemBrowserError::Address(WebViewError::Scheme)).unwrap();
        assert_eq!(json, serde_json::json!({ "code": "scheme" }));
        let json = serde_json::to_value(SystemBrowserError::Failed).unwrap();
        assert_eq!(json, serde_json::json!({ "code": "failed" }));
    }
}

#[cfg(unix)]
fn open_url(url: &WebUrl) -> Result<(), SystemBrowserError> {
    open_with(OPENER, url, OPENER_PATIENCE)
}

#[cfg(windows)]
fn open_url(url: &WebUrl) -> Result<(), SystemBrowserError> {
    open::that_detached(url.as_str()).map_err(|_| SystemBrowserError::Unavailable)
}
