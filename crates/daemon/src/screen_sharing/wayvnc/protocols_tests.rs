use super::*;

#[tokio::test]
async fn compositor_registry_requires_capture_input_and_clipboard() {
    let globals = [
        ("zwlr_screencopy_manager_v1", 3),
        ("wl_output", 4),
        ("wl_seat", 9),
        ("zwp_virtual_keyboard_manager_v1", 1),
        ("zwlr_virtual_pointer_manager_v1", 2),
        ("zwlr_data_control_manager_v1", 2),
    ];
    for (omitted, expected) in [
        (None, None),
        (Some(0), Some("capture")),
        (Some(3), Some("input")),
        (Some(5), Some("clipboard")),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("wayland-test");
        let listener = tokio::net::UnixListener::bind(&socket).unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = [0; 24];
            stream.read_exact(&mut request).await.unwrap();
            assert_eq!(u32::from_ne_bytes(request[8..12].try_into().unwrap()), 2);
            for (_, (name, version)) in globals
                .into_iter()
                .enumerate()
                .filter(|(index, _)| omitted != Some(*index))
            {
                stream
                    .write_all(&announcement(name, version))
                    .await
                    .unwrap();
            }
            let done: Vec<u8> = [3u32, 12 << 16, 1]
                .into_iter()
                .flat_map(u32::to_ne_bytes)
                .collect();
            stream.write_all(&done).await.unwrap();
        });
        let result = registry(socket).await;
        assert_eq!(result.as_ref().err().map(Error::code), expected);
        server.await.unwrap();
    }
}

fn announcement(name: &str, version: u32) -> Vec<u8> {
    let length = u32::try_from(name.len() + 1).unwrap();
    let mut payload: Vec<u8> = [1, length].into_iter().flat_map(u32::to_ne_bytes).collect();
    payload.extend_from_slice(name.as_bytes());
    payload.push(0);
    while !payload.len().is_multiple_of(4) {
        payload.push(0);
    }
    payload.extend(version.to_ne_bytes());
    let length = u32::try_from(payload.len() + 8).unwrap();
    let mut frame: Vec<u8> = [2, length << 16]
        .into_iter()
        .flat_map(u32::to_ne_bytes)
        .collect();
    frame.extend(payload);
    frame
}
