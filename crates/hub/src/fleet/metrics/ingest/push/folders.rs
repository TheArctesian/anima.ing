//! The interactive and ordinary replies carry the same device-scoped request.
use super::{DaemonState, DeviceId, HeaderMap, Message, PushAccepted};
use daemon_core::wire::{FolderPolicy, directory::Request};

pub(super) fn reply(state: &DaemonState, device: DeviceId, message: Message) -> PushAccepted {
    PushAccepted {
        browse_folders: state.feed.browse.exchange(device, message),
        ..PushAccepted::default()
    }
}

pub(super) async fn settings(
    state: &DaemonState,
    device: DeviceId,
    headers: &HeaderMap,
) -> (Option<Request>, Option<FolderPolicy>) {
    if headers.get("x-anima-storage").is_none_or(|v| v != "1") {
        return (None, None);
    }
    let policy =
        if let Ok(mut prefs) = crate::fleet::devices::folders::read(&state.db, device).await {
            let _ = prefs
                .restore(&state.db, |key| state.feed.folder_path(device, key), device)
                .await;
            Some(prefs.policy())
        } else {
            None
        };
    (state.feed.browse.exchange(device, Message::Poll), policy)
}
