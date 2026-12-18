//! The update of this application that waits for the exit (UPD-003). The shell downloads it and
//! holds its verified bytes, so the files of the running app do not change under it, and installs
//! it at the exit, when the window that asked for it is gone. "Restart to update" and the restart
//! when idle end through the same exit: `relaunch` is `AppHandle::request_restart`, which sends
//! `RunEvent::Exit` before the new process starts (tauri 2.12.5 `app.rs`).

use std::sync::{Arc, Mutex, PoisonError};

use serde::{Serialize, Serializer, ser::SerializeStruct};
use tauri::{Manager as _, ResourceId, Runtime, State, Webview};
use tauri_plugin_log::log;
use tauri_plugin_updater::Update;

use crate::{builder, link, web_view::MAIN};

/// The one downloaded update; a later download takes its place (UPD-005 stops the checks).
#[derive(Default)]
pub struct Downloaded(Mutex<Option<Ready>>);

struct Ready {
    update: Update,
    bytes: Vec<u8>,
}

impl Downloaded {
    fn hold(&self, ready: Ready) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(ready);
    }

    /// Installs the held update once, and nothing when none is held. Blocks: call it at the exit,
    /// after the programs of the bundle that the app runs have stopped.
    pub fn install(&self) {
        let ready = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        // The plugin verifies the signature again before it writes (UPD-002). Its error text is not
        // kept: it can hold the address of the feed (LOG-007).
        if let Some(Ready { update, bytes }) = ready
            && update.install(&bytes).is_err()
        {
            log::warn!("the downloaded update could not be installed");
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum UpdateError {
    #[error("only the main window may download the update")]
    Caller,
    #[error("the update is no longer offered")]
    Gone,
    #[error("the update signature did not verify")]
    Signature,
    #[error("the update could not be downloaded")]
    Failed,
}

impl UpdateError {
    /// Stable code the client switches on.
    pub fn code(self) -> &'static str {
        match self {
            Self::Caller => "caller",
            Self::Gone => "gone",
            Self::Signature => "signature",
            Self::Failed => "failed",
        }
    }
}

/// Only the kind of a refusal is kept, never the plugin's text (LOG-007).
fn refusal(error: &tauri_plugin_updater::Error) -> UpdateError {
    use tauri_plugin_updater::Error;
    match error {
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => UpdateError::Signature,
        _ => UpdateError::Failed,
    }
}

/// Serialises as `{ "code": ..., "message": ... }` with the fixed `Display` text.
impl Serialize for UpdateError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("UpdateError", 2)?;
        out.serialize_field("code", self.code())?;
        out.serialize_field("message", &self.to_string())?;
        out.end()
    }
}

fn from_main(label: &str) -> Result<(), UpdateError> {
    if label == MAIN {
        Ok(())
    } else {
        Err(UpdateError::Caller)
    }
}

/// Downloads the update that the updater plugin's `check` gave this web view as `rid`, verifies
/// its signature (UPD-002) and holds it for the exit. The script can name only an update of its
/// own web view; the address, the key and the downgrade rule stay in the shell.
#[tauri::command]
pub async fn update_download<R: Runtime>(
    webview: Webview<R>,
    downloaded: State<'_, Downloaded>,
    rid: ResourceId,
) -> Result<(), UpdateError> {
    from_main(webview.label())?;
    // The table's lock ends with this statement, before the download waits.
    let update: Update = (*webview
        .resources_table()
        .get::<Update>(rid)
        .map_err(|_| UpdateError::Gone)?)
    .clone();
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|error| refusal(&error))?;
    downloaded.hold(Ready { update, bytes });
    Ok(())
}

/// What the exit stops on this computer, from the states that `on_run_event` stops (UPD-013).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExitStop {
    /// A build step that runs; the exit cancels it (BLD-026).
    BuildStep,
    /// The device link that the app runs and no unit keeps with the app closed.
    DeviceLink,
    /// A remote desktop that this computer hosts.
    RemoteDesktop,
}

/// Whether the window is out of sight, and what the restart for an update stops (UPD-003, UPD-013).
#[derive(Debug, Serialize)]
pub struct RestartFacts {
    hidden: bool,
    stops: Vec<ExitStop>,
}

/// Reads [`RestartFacts`]. A window state that the system does not give counts as shown.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands a command its web view and state by value"
)]
#[tauri::command]
pub fn update_restart_facts<R: Runtime>(
    webview: Webview<R>,
    running: State<'_, builder::Running>,
    device_link: State<'_, Arc<link::DeviceLink>>,
) -> Result<RestartFacts, UpdateError> {
    from_main(webview.label())?;
    let window = webview.window();
    let hidden = !window.is_visible().unwrap_or(true) || window.is_minimized().unwrap_or(false);
    let stops = [
        (running.busy(), ExitStop::BuildStep),
        (device_link.ends_with_app(), ExitStop::DeviceLink),
        (hosts_remote_desktop(), ExitStop::RemoteDesktop),
    ]
    .into_iter()
    .filter_map(|(stops, stop)| stops.then_some(stop))
    .collect();
    Ok(RestartFacts { hidden, stops })
}

/// The remote desktop that this computer hosts, which the exit closes.
#[cfg_attr(
    windows,
    expect(
        clippy::let_and_return,
        reason = "Windows hosts no remote desktop; the other systems add theirs to the value"
    )
)]
fn hosts_remote_desktop() -> bool {
    let hosts = false;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    let hosts = hosts || link::rdp::running();
    #[cfg(target_os = "linux")]
    let hosts = hosts || link::wayvnc::running();
    hosts
}

#[cfg(test)]
mod tests {
    use super::{ExitStop, UpdateError, from_main, refusal};
    use tauri_plugin_updater::Error;

    #[test]
    fn upd_002_a_refused_signature_is_told_apart_and_keeps_no_text() {
        let mismatch = Error::SignedVersionMismatch {
            signed: "1.0.0".into(),
            announced: "https://user:pw@feed.example/2.0.0".into(),
        };
        assert_eq!(refusal(&mismatch), UpdateError::Signature);
        assert_eq!(
            refusal(&Error::MissingSignedVersion),
            UpdateError::Signature
        );
        assert_eq!(
            refusal(&Error::SignatureUtf8("x".into())),
            UpdateError::Signature
        );
        let shown = serde_json::to_string(&refusal(&mismatch)).unwrap();
        assert_eq!(
            shown,
            r#"{"code":"signature","message":"the update signature did not verify"}"#
        );
    }

    #[test]
    fn upd_003_any_other_failure_is_a_failed_download() {
        assert_eq!(
            refusal(&Error::Network("https://user:pw@feed.example".into())),
            UpdateError::Failed
        );
        assert_eq!(refusal(&Error::ReleaseNotFound), UpdateError::Failed);
    }

    #[test]
    fn upd_013_the_client_reads_each_stop_by_its_fixed_name() {
        let names = serde_json::to_string(&[
            ExitStop::BuildStep,
            ExitStop::DeviceLink,
            ExitStop::RemoteDesktop,
        ])
        .unwrap();
        assert_eq!(names, r#"["build-step","device-link","remote-desktop"]"#);
    }

    #[test]
    fn web_007_only_the_main_web_view_may_ask() {
        assert_eq!(from_main("main"), Ok(()));
        assert_eq!(from_main("web-1"), Err(UpdateError::Caller));
    }
}
