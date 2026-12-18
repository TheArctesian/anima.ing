//! The update of this application that waits for the exit (UPD-003). The shell downloads it,
//! keeps its verified bytes in a file of the app's own folder (R-896), so the files of the running
//! app do not change under it and a crash does not lose it, and installs it at the exit, when the
//! window that asked for it is gone. "Restart to update" and the restart when idle end through the
//! same exit: `relaunch` is `AppHandle::request_restart`, which sends `RunEvent::Exit` before the
//! new process starts (tauri 2.12.5 `app.rs`).

use std::sync::{Mutex, PoisonError};

use serde::{Serialize, Serializer, ser::SerializeStruct};
use tauri::{Manager as _, ResourceId, Runtime, Webview};
use tauri_plugin_log::log;
use tauri_plugin_updater::Update;

use super::kept_update::Kept;
use crate::web_view::MAIN;

/// The one downloaded update; a later download takes its place (UPD-005 stops the checks).
#[derive(Default)]
pub struct Downloaded(Mutex<Option<Ready>>);

struct Ready {
    update: Update,
    bytes: Bytes,
}

/// Where the verified bytes wait: in the file, or in memory when the file could not be written.
enum Bytes {
    Kept(Kept),
    Held(Vec<u8>),
}

impl Downloaded {
    fn hold(&self, ready: Ready) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(ready);
    }

    /// Installs the held update once, and nothing when none is held. Blocks: call it at the exit,
    /// after the programs of the bundle that the app runs have stopped.
    pub fn install(&self) {
        let ready = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        let Some(Ready { update, bytes }) = ready else {
            return;
        };
        let (bytes, kept) = match bytes {
            Bytes::Held(bytes) => (Some(bytes), None),
            Bytes::Kept(kept) => (kept.read(&update.version), Some(kept)),
        };
        // `install` verifies the signature again before it writes (UPD-002, R-896). Its error
        // text is not kept: it can hold the address of the feed (LOG-007).
        match bytes {
            None => log::warn!("the kept update could not be read"),
            Some(bytes) if update.install(&bytes).is_err() => {
                log::warn!("the downloaded update could not be installed");
            }
            Some(_) => {}
        }
        if let Some(kept) = kept {
            kept.forget(&update.version);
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

pub(super) fn from_main(label: &str) -> Result<(), UpdateError> {
    if label == MAIN {
        Ok(())
    } else {
        Err(UpdateError::Caller)
    }
}

/// Gives the verified bytes of the update that the updater plugin's `check` gave this web view as
/// `rid`, and holds them for the exit. A download kept before a crash is used when its signature
/// still verifies (UPD-002, R-896); otherwise the shell downloads and verifies it again. The script
/// can name only an update of its own web view; the address, the key and the downgrade rule stay in
/// the shell.
#[tauri::command]
pub async fn update_download<R: Runtime>(
    webview: Webview<R>,
    rid: ResourceId,
) -> Result<(), UpdateError> {
    from_main(webview.label())?;
    // The table's lock ends with this statement, before the download waits.
    let update: Update = (*webview
        .resources_table()
        .get::<Update>(rid)
        .map_err(|_| UpdateError::Gone)?)
    .clone();
    let kept = webview
        .path()
        .app_local_data_dir()
        .ok()
        .map(|folder| Kept::in_folder(&folder));
    let bytes = match kept {
        Some(kept) => from_kept_or_feed(&update, kept).await?,
        None => Bytes::Held(from_feed(&update).await?),
    };
    webview.state::<Downloaded>().hold(Ready { update, bytes });
    Ok(())
}

async fn from_feed(update: &Update) -> Result<Vec<u8>, UpdateError> {
    update
        .download(|_, _| {}, || {})
        .await
        .map_err(|error| refusal(&error))
}

/// The file is read and written off the async threads; a file that does not verify is removed.
async fn from_kept_or_feed(update: &Update, kept: Kept) -> Result<Bytes, UpdateError> {
    let (checking, reading) = (update.clone(), kept.clone());
    // `Some(verified)` when a file is kept for this version.
    let found = blocking(move || {
        let bytes = reading.read(&checking.version)?;
        Some(checking.verify(&bytes).is_ok())
    })
    .await
    .flatten();
    match found {
        Some(true) => return Ok(Bytes::Kept(kept)),
        Some(false) => kept.forget(&update.version),
        None => {}
    }
    let bytes = from_feed(update).await?;
    let (version, writing) = (update.version.clone(), kept.clone());
    let written = blocking(move || writing.keep(&version, &bytes).map_err(|_| bytes)).await;
    Ok(match written {
        Some(Ok(())) => Bytes::Kept(kept),
        Some(Err(bytes)) => {
            log::warn!("the downloaded update could not be kept in a file; it waits in memory");
            Bytes::Held(bytes)
        }
        None => return Err(UpdateError::Failed),
    })
}

pub(super) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    tauri::async_runtime::spawn_blocking(work).await.ok()
}

#[cfg(test)]
mod tests {
    use super::{UpdateError, from_main, refusal};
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
    fn web_007_only_the_main_web_view_may_ask() {
        assert_eq!(from_main("main"), Ok(()));
        assert_eq!(from_main("web-1"), Err(UpdateError::Caller));
    }
}
