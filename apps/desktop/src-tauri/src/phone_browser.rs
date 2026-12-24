//! Opens the sign-in page in the browser of the phone (M3-4, HMD-032), under the desktop command name `system_browser_open`.
//! Only `https` addresses, and the `TestFlight` link of UPD-017; the URL is never logged (LOG-007).

use serde::{Serialize, Serializer, ser::SerializeStruct};

/// Why the address did not open. Carries no URL and no text of the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PhoneBrowserError {
    #[error("the address cannot be opened")]
    Address,
    #[cfg_attr(
        not(mobile),
        expect(dead_code, reason = "only the command of a phone makes it")
    )]
    #[error("only the main window can do this")]
    Caller,
    #[error("the browser did not open")]
    Failed,
}

impl PhoneBrowserError {
    /// Stable code the client switches on.
    fn code(self) -> &'static str {
        match self {
            Self::Address => "url",
            Self::Caller => "caller",
            Self::Failed => "failed",
        }
    }
}

/// Serialises as `{ "code": ... }` and nothing else (WP-31 "Shell interface").
impl Serialize for PhoneBrowserError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("PhoneBrowserError", 1)?;
        out.serialize_field("code", self.code())?;
        out.end()
    }
}

/// Only `https`: the operating system chooses the app, and another scheme could open another app. The one exception is the
/// link that opens the `TestFlight` application, `itms-beta://testflight.apple.com/join/<code>`, with a code of 1 to 32
/// ASCII letters and digits and nothing after it (UPD-017, R-899).
pub(crate) fn checked(url: &str) -> Result<&str, PhoneBrowserError> {
    if let Some(code) = url.strip_prefix("itms-beta://testflight.apple.com/join/") {
        let valid =
            (1..=32).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric());
        return if valid {
            Ok(url)
        } else {
            Err(PhoneBrowserError::Address)
        };
    }
    let rest = url
        .strip_prefix("https://")
        .ok_or(PhoneBrowserError::Address)?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let plain = !url
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\\');
    if host.is_empty() || host.contains('@') || !plain {
        return Err(PhoneBrowserError::Address);
    }
    Ok(url)
}

#[cfg(mobile)]
#[tauri::command]
pub async fn system_browser_open(
    webview: tauri::Webview,
    url: String,
) -> Result<(), PhoneBrowserError> {
    use tauri_plugin_opener::OpenerExt;
    if webview.label() != "main" {
        return Err(PhoneBrowserError::Caller);
    }
    let url = checked(&url)?;
    webview
        .opener()
        .open_url(url, None::<&str>)
        .map_err(|_| PhoneBrowserError::Failed)
}

#[cfg(test)]
mod tests {
    use super::{PhoneBrowserError, checked};

    #[test]
    fn m3_4_an_https_address_with_a_host_opens() {
        let page = "https://auth.example.com/device?user_code=ABCD-EFGH";
        assert_eq!(checked(page), Ok(page));
    }

    #[test]
    fn m3_4_any_other_address_is_refused() {
        for url in [
            "http://auth.example.com/device",
            "tel:+15550100",
            "anima://open",
            "https://",
            "https:///device",
            "https://user:secret@auth.example.com/",
            "https://auth.example.com/a b",
            "https://auth.example.com/\n",
            "https://auth.example.com\\@other.example",
            " https://auth.example.com/",
            "",
        ] {
            assert_eq!(checked(url), Err(PhoneBrowserError::Address), "{url:?}");
        }
    }

    #[test]
    fn upd_017_the_testflight_link_with_a_code_opens() {
        for url in [
            "itms-beta://testflight.apple.com/join/SwDsVg4Z",
            "itms-beta://testflight.apple.com/join/a",
            "itms-beta://testflight.apple.com/join/abcdefghijklmnopqrstuvwxyz012345",
        ] {
            assert_eq!(checked(url), Ok(url), "{url:?}");
        }
    }

    #[test]
    fn upd_017_every_other_testflight_form_is_refused() {
        for url in [
            "itms-beta://evil.example.com/join/SwDsVg4Z",
            "itms-beta://testflight.apple.com.evil.example/join/SwDsVg4Z",
            "itms-beta://testflight.apple.com/join/SwDsVg4Z/extra",
            "itms-beta://testflight.apple.com/join/SwDsVg4Z?x=1",
            "itms-beta://testflight.apple.com/join/SwDsVg4Z#x",
            "itms-beta://testflight.apple.com/join/",
            "itms-beta://testflight.apple.com/join/Sw-Ds",
            "itms-beta://testflight.apple.com/join/Sw Ds",
            "itms-beta://testflight.apple.com/join/abcdefghijklmnopqrstuvwxyz0123456",
            "itms-beta://testflight.apple.com/other/SwDsVg4Z",
            "itms-beta://testflight.apple.com/join/SwDsVg4Z\n",
            "itms-apps://testflight.apple.com/join/SwDsVg4Z",
            "http://testflight.apple.com/join/SwDsVg4Z",
        ] {
            assert_eq!(checked(url), Err(PhoneBrowserError::Address), "{url:?}");
        }
    }

    #[test]
    fn log_007_the_error_crosses_to_the_client_as_a_code_only() {
        let json = serde_json::to_value(PhoneBrowserError::Failed).ok();
        assert_eq!(json, Some(serde_json::json!({ "code": "failed" })));
    }
}
