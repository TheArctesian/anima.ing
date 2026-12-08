use super::Error;
use std::{collections::BTreeMap, path::PathBuf, time::Duration};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::UnixStream,
};

pub(super) async fn check() -> Result<(), Error> {
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() {
        return Err(Error::Session);
    }
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or(Error::Session)?;
    let display = std::env::var_os("WAYLAND_DISPLAY")
        .map(PathBuf::from)
        .ok_or(Error::Session)?;
    let socket = if display.is_absolute() {
        display
    } else {
        runtime.join(display)
    };
    if !socket.starts_with(&runtime) {
        return Err(Error::Session);
    }
    tokio::time::timeout(Duration::from_secs(3), registry(socket))
        .await
        .map_err(|_| Error::Session)?
}

async fn registry(socket: PathBuf) -> Result<(), Error> {
    let mut stream = UnixStream::connect(socket)
        .await
        .map_err(|_| Error::Session)?;
    let words: [u32; 6] = [1, (12 << 16) | 1, 2, 1, 12 << 16, 3];
    let request: Vec<u8> = words.into_iter().flat_map(u32::to_ne_bytes).collect();
    stream
        .write_all(&request)
        .await
        .map_err(|_| Error::Session)?;
    let mut globals = BTreeMap::new();
    for _ in 0..1024 {
        let object = stream.read_u32_le().await.map_err(|_| Error::Session)?;
        let header = stream.read_u32_le().await.map_err(|_| Error::Session)?;
        let size = usize::try_from(header >> 16).map_err(|_| Error::Session)?;
        if !(8..=4096).contains(&size) {
            return Err(Error::Session);
        }
        let mut payload = vec![0; size - 8];
        stream
            .read_exact(&mut payload)
            .await
            .map_err(|_| Error::Session)?;
        if object == 3 {
            return supported(&globals);
        }
        if object == 2 && header.trailing_zeros() >= 16 {
            let (name, version) = global(&payload).ok_or(Error::Session)?;
            globals.insert(name, version);
        }
    }
    Err(Error::Session)
}

fn global(bytes: &[u8]) -> Option<(String, u32)> {
    let len = u32::from_ne_bytes(bytes.get(4..8)?.try_into().ok()?) as usize;
    if len == 0 || len > 256 {
        return None;
    }
    let name = std::str::from_utf8(bytes.get(8..8 + len - 1)?)
        .ok()?
        .to_owned();
    if bytes.get(8 + len - 1) != Some(&0) {
        return None;
    }
    let offset = 8 + len.next_multiple_of(4);
    let version = u32::from_ne_bytes(bytes.get(offset..offset + 4)?.try_into().ok()?);
    Some((name, version))
}

fn supported(globals: &BTreeMap<String, u32>) -> Result<(), Error> {
    let has = |name: &str, version| globals.get(name).is_some_and(|found| *found >= version);
    let capture = has("zwlr_screencopy_manager_v1", 3)
        || has("ext_image_copy_capture_manager_v1", 1)
            && has("ext_output_image_capture_source_manager_v1", 1);
    if !capture || !has("wl_output", 1) {
        return Err(Error::Capture);
    }
    if !has("wl_seat", 7)
        || !has("zwp_virtual_keyboard_manager_v1", 1)
        || !has("zwlr_virtual_pointer_manager_v1", 1)
    {
        return Err(Error::Input);
    }
    if !has("zwlr_data_control_manager_v1", 2) && !has("ext_data_control_manager_v1", 1) {
        return Err(Error::Clipboard);
    }
    Ok(())
}

#[cfg(test)]
#[path = "protocols_tests.rs"]
mod tests;
