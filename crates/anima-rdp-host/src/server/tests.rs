use super::{bind_socket, connection};
use ironrdp_server::RdpServer;
use std::time::Duration;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    sync::watch,
};

/// A short, fresh socket path: a Unix socket path holds at most 104 bytes on macOS.
fn socket_path() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let folder = PathBuf::from(format!(
        "/tmp/anima-rdp-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir(&folder).expect("make the socket folder");
    folder.join("rdp.sock")
}

fn server() -> RdpServer {
    RdpServer::builder()
        .with_addr(([127, 0, 0, 1], 0))
        .with_no_security()
        .with_no_input()
        .with_no_display()
        .build()
}

#[tokio::test]
async fn mrdp_a_silent_client_does_not_hold_the_host_from_the_next_client() {
    let mut server = server();
    let (showing, _) = watch::channel(false);
    let limit = Duration::from_millis(200);
    let bound = Duration::from_secs(5);

    let (_silent_client, silent) = tokio::io::duplex(4096);
    let first = connection(&mut server, silent, &showing, limit);
    assert!(
        tokio::time::timeout(bound, first).await.is_ok(),
        "a client that sends nothing still holds the host"
    );

    // The next client asks for a standard RDP connection and must get the X.224 confirm.
    let (mut next_client, next) = tokio::io::duplex(4096);
    let request = [3, 0, 0, 19, 14, 0xe0, 0, 0, 0, 0, 0, 1, 0, 8, 0, 0, 0, 0, 0];
    next_client
        .write_all(&request)
        .await
        .expect("the next client writes");
    let mut reply = [0; 4];
    let answered = tokio::time::timeout(bound, async {
        tokio::select! {
            () = connection(&mut server, next, &showing, Duration::from_secs(60)) => None,
            read = next_client.read_exact(&mut reply) => Some(read.is_ok()),
        }
    })
    .await;
    assert_eq!(
        answered,
        Ok(Some(true)),
        "the next client got no answer after the silent one"
    );
    assert_eq!(reply[0], 3, "the answer is not a TPKT");
}

#[tokio::test]
async fn mrdp_the_socket_is_private_to_the_user() {
    let path = socket_path();
    let _listener = bind_socket(&path).await.expect("bind");
    let mode = fs::metadata(&path).expect("socket").permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    let _ = fs::remove_dir_all(path.parent().expect("folder"));
}

#[tokio::test]
async fn mrdp_a_socket_that_a_live_host_holds_is_refused() {
    let path = socket_path();
    let _live = bind_socket(&path).await.expect("first bind");
    assert!(bind_socket(&path).await.is_err());
    assert!(path.exists(), "the live socket was removed");
    let _ = fs::remove_dir_all(path.parent().expect("folder"));
}

#[tokio::test]
async fn mrdp_a_stale_socket_is_replaced() {
    let path = socket_path();
    drop(std::os::unix::net::UnixListener::bind(&path).expect("stale socket"));
    assert!(
        path.exists(),
        "the stale socket file must remain for this test"
    );
    let listener = bind_socket(&path).await.expect("replace the stale socket");
    let client = tokio::net::UnixStream::connect(&path).await;
    assert!(client.is_ok(), "the new socket does not accept");
    drop(listener);
    let _ = fs::remove_dir_all(path.parent().expect("folder"));
}

#[tokio::test]
async fn mrdp_a_path_that_is_not_a_socket_is_left_alone() {
    let path = socket_path();
    fs::write(&path, b"keep").expect("plain file");
    assert!(bind_socket(&path).await.is_err());
    assert_eq!(fs::read(&path).expect("file"), b"keep");
    let _ = fs::remove_dir_all(path.parent().expect("folder"));
}
