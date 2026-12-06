use std::{fs, os::unix::fs::PermissionsExt as _, path::Path};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::{UnixListener, UnixStream},
    task::JoinHandle,
};
use zeroize::Zeroizing;

use super::*;

const SERIAL: &str = "ENROLLME";
const SELECTED: &str = "ENROLLME\tdevice usb:4-1 product:fake transport_id:32\n";
const UNLOCKED: &str =
    "1\n User \"Primary\" (id=0, flags=0x0) (current): trustState=UNTRUSTED, deviceLocked=0\n";
const LOCKED: &str =
    "1\n User \"Primary\" (id=0, flags=0x0) (current): trustState=UNTRUSTED, deviceLocked=1\n";

enum Reply {
    Devices(&'static str),
    Evidence(&'static str),
    Usb(u64, Option<&'static str>),
}

fn fixture(dir: &Path, replies: Vec<Reply>) -> JoinHandle<()> {
    let listener = UnixListener::bind(dir.join("android-adb.sock")).unwrap();
    tokio::spawn(async move {
        for reply in replies {
            let (mut socket, _) = listener.accept().await.unwrap();
            match reply {
                Reply::Devices(devices) => {
                    assert_eq!(command(&mut socket).await, "host:devices-l");
                    socket
                        .write_all(format!("OKAY{:04x}{devices}", devices.len()).as_bytes())
                        .await
                        .unwrap();
                }
                Reply::Evidence(text) => {
                    assert_eq!(command(&mut socket).await, "host:transport-id:32");
                    socket.write_all(b"OKAY").await.unwrap();
                    evidence(&mut socket, text).await;
                }
                Reply::Usb(id, text) => {
                    assert_eq!(command(&mut socket).await, "host:tport:usb");
                    socket.write_all(b"OKAY").await.unwrap();
                    socket.write_all(&id.to_ne_bytes()).await.unwrap();
                    if let Some(text) = text {
                        evidence(&mut socket, text).await;
                    }
                }
            }
        }
    })
}

async fn evidence(socket: &mut UnixStream, text: &str) {
    assert_eq!(
        command(socket).await,
        "shell,v2,raw:getprop ro.adb.secure && dumpsys -t 1 trust"
    );
    socket.write_all(b"OKAY").await.unwrap();
    packet(socket, 1, text.as_bytes()).await;
    packet(socket, 3, &[0]).await;
}

async fn command(socket: &mut UnixStream) -> String {
    let mut size = [0; 4];
    socket.read_exact(&mut size).await.unwrap();
    let size = usize::from_str_radix(std::str::from_utf8(&size).unwrap(), 16).unwrap();
    let mut bytes = vec![0; size];
    socket.read_exact(&mut bytes).await.unwrap();
    String::from_utf8(bytes).unwrap()
}

async fn packet(socket: &mut UnixStream, kind: u8, bytes: &[u8]) {
    socket.write_u8(kind).await.unwrap();
    socket
        .write_u32_le(u32::try_from(bytes.len()).unwrap())
        .await
        .unwrap();
    socket.write_all(bytes).await.unwrap();
}

fn directory() -> tempfile::TempDir {
    let dir = tempfile::Builder::new()
        .prefix("phone-")
        .tempdir_in("/tmp")
        .unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    dir
}

async fn prepare(dir: &Path, node: Uuid) -> Result<AndroidSelection, PhoneError> {
    AndroidSelection::prepare(Zeroizing::new(SERIAL.to_owned()), dir, node).await
}

fn challenge(selection: &AndroidSelection) -> HubReply {
    HubReply::Check {
        selection: selection.offer().selection,
        nonce: Uuid::now_v7(),
    }
}

#[tokio::test]
async fn exact_private_phone_identity_is_stable_and_positive_on_a_live_offer() {
    let dir = directory();
    let mut steps = Vec::new();
    for _ in 0..3 {
        steps.extend([
            Reply::Devices(SELECTED),
            Reply::Evidence(UNLOCKED),
            Reply::Devices(SELECTED),
        ]);
    }
    let server = fixture(dir.path(), steps);
    let node = Uuid::now_v7();
    let first = prepare(dir.path(), node).await.unwrap();
    let saved = first.offer();
    assert!(!serde_json::to_string(&saved).unwrap().contains(SERIAL));
    let next = prepare(dir.path(), node).await.unwrap();
    assert_eq!(saved.phone, next.offer().phone);
    assert_ne!(saved.selection, next.offer().selection);
    let request = challenge(&next);
    let HubReply::Check { nonce, .. } = request else {
        unreachable!()
    };
    assert_eq!(
        next.recheck(request).await.unwrap(),
        Rechecked {
            nonce,
            eligible: true
        }
    );
    server.await.unwrap();
}

#[tokio::test]
async fn selected_phone_losing_lock_or_reconnecting_refuses_the_original_challenge() {
    let replacement = "ENROLLME\tdevice usb:4-2 product:fake transport_id:71\n";
    let forged = "1\n User \"Spoof\" (id=0, flags=0x0) (current): deviceLocked=0\ncontinuation\" (id=0, flags=0x0) (current): deviceLocked=1\n";
    for (recheck, evidence) in [
        (SELECTED, Some(LOCKED)),
        (SELECTED, Some(forged)),
        (replacement, None),
    ] {
        let dir = directory();
        let mut replies = vec![
            Reply::Devices(SELECTED),
            Reply::Evidence(UNLOCKED),
            Reply::Devices(SELECTED),
            Reply::Devices(recheck),
        ];
        if let Some(evidence) = evidence {
            replies.push(Reply::Evidence(evidence));
        }
        let server = fixture(dir.path(), replies);
        let selection = prepare(dir.path(), Uuid::now_v7()).await.unwrap();
        let request = challenge(&selection);
        assert!(!selection.recheck(request).await.unwrap().eligible);
        server.await.unwrap();
    }
}

#[tokio::test]
async fn ambiguous_non_usb_or_unauthorized_selection_never_queries_a_device() {
    for output in [
        "ENROLLME\tunauthorized usb:4-1 transport_id:32\n",
        "ENROLLME\tdevice usb:4-1 transport_id:32\nENROLLME\toffline usb:4-2 transport_id:81\n",
        "OTHER\tdevice usb:4-1 product:fake transport_id:32\n",
    ] {
        let dir = directory();
        let server = fixture(dir.path(), vec![Reply::Devices(output)]);
        let result = prepare(dir.path(), Uuid::now_v7()).await;
        assert!(matches!(result, Err(PhoneError::Ineligible)));
        assert!(!dir.path().read_dir().unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains("android-phone-")
        }));
        server.await.unwrap();
    }
}

#[tokio::test]
async fn wrong_offer_challenge_does_not_touch_adb() {
    let dir = directory();
    let server = fixture(
        dir.path(),
        vec![
            Reply::Devices(SELECTED),
            Reply::Evidence(UNLOCKED),
            Reply::Devices(SELECTED),
        ],
    );
    let selection = prepare(dir.path(), Uuid::now_v7()).await.unwrap();
    server.await.unwrap();
    let result = selection
        .recheck(HubReply::Check {
            selection: Uuid::now_v7(),
            nonce: Uuid::now_v7(),
        })
        .await;
    assert!(matches!(result, Err(PhoneError::Exchange)));
}

#[tokio::test]
async fn a_lib_usb_listing_needs_a_positive_exact_usb_transport() {
    const LIBUSB: &str = "ENROLLME\tdevice product:fake transport_id:32\n";
    let dir = directory();
    let unrelated_usb = fixture(
        dir.path(),
        vec![Reply::Devices(LIBUSB), Reply::Usb(71, None)],
    );
    assert!(matches!(
        prepare(dir.path(), Uuid::now_v7()).await,
        Err(PhoneError::Ineligible)
    ));
    unrelated_usb.await.unwrap();
    fs::remove_file(dir.path().join("android-adb.sock")).unwrap();
    let selected_usb = fixture(
        dir.path(),
        vec![
            Reply::Devices(LIBUSB),
            Reply::Usb(32, Some(UNLOCKED)),
            Reply::Devices(LIBUSB),
        ],
    );
    assert!(prepare(dir.path(), Uuid::now_v7()).await.is_ok());
    selected_usb.await.unwrap();
}
