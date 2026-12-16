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
    if !headers.get("x-anima-storage").is_some_and(|v| v == "1") {
        return (None, None);
    }
    (
        state.feed.browse.exchange(device, Message::Poll),
        crate::fleet::devices::folders::read(&state.db, device)
            .await
            .ok(),
    )
}
