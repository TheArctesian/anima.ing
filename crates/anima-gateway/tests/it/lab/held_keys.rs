//! Whether a server keeps a key down after the connection that pressed it closes (RA-061). The
//! gateway does not yet release the keys of a session that ends, so the result is the server's
//! own behaviour; it is recorded, not asserted. The test asserts only that its probe saw the
//! press, and it releases the key again in a second session.

use std::time::Duration;

use tokio::time::sleep;

use super::desktop::opened;
use super::inside;
use super::servers::{Desktop, Server};
use super::{is_up, number, record, text};

const LEFT_SHIFT: u32 = 0xffe1;
const SOON: Duration = Duration::from_secs(5);

/// Where the pointer gives the window that reads the keys the keyboard: on X, the key state
/// of the server is read, so any place does; on Wayland, `wev` reads them (`start.sh`).
fn over_the_probe(server: &Server) -> (usize, usize) {
    match server.desktop {
        Desktop::X11(_) => (120, 120),
        Desktop::Wayland(_) => (1110, 660),
    }
}

/// The number of keys down, read until `check` holds or `SOON` passed.
async fn keys_down_until(server: &Server, check: impl Fn(i64) -> bool) -> i64 {
    let end = tokio::time::Instant::now() + SOON;
    loop {
        let down = inside::keys_down(server).await;
        if check(down) || tokio::time::Instant::now() >= end {
            return down;
        }
        sleep(Duration::from_millis(200)).await;
    }
}

async fn kept_after_close(server: &Server) {
    if !is_up() {
        return;
    }
    let (x, y) = over_the_probe(server);
    let (mut gateway, mut hub) = opened(server).await;
    hub.point(x, y).await;
    hub.listen(Duration::from_millis(500)).await;
    let before = inside::keys_down(server).await;
    hub.press(LEFT_SHIFT, true).await;
    hub.listen(Duration::from_millis(300)).await;
    let pressed = keys_down_until(server, |down| down > before).await;
    drop(hub);
    let reason = gateway.ended().await;
    sleep(Duration::from_secs(2)).await;
    let after = inside::keys_down(server).await;
    let cleared = release_again(server, before).await;
    let fields = [
        text("server", server.name),
        number("probe_saw_the_press", pressed > before),
        text("first_session_ended", &reason),
        number("kept_down_after_close", after > before),
        number("released_by_a_second_session", cleared),
    ];
    record("held-key", &fields);
    assert!(
        pressed > before,
        "{}: the probe sees the key down",
        server.name
    );
}

/// A second session presses and releases the key, as an operator who saw it held would; whether
/// the keys down are again as `before`.
async fn release_again(server: &Server, before: i64) -> bool {
    let (x, y) = over_the_probe(server);
    let (_gateway, mut hub) = opened(server).await;
    hub.point(x, y).await;
    hub.listen(Duration::from_millis(300)).await;
    hub.press(LEFT_SHIFT, true).await;
    hub.press(LEFT_SHIFT, false).await;
    hub.listen(Duration::from_millis(300)).await;
    keys_down_until(server, |down| down <= before).await <= before
}

macro_rules! held_keys {
    ($($test:ident = $server:ident),+ $(,)?) => {
        $(
            #[tokio::test]
            async fn $test() {
                kept_after_close(&super::servers::$server).await;
            }
        )+
    };
}

held_keys!(
    xrdp = XRDP,
    tigervnc = TIGERVNC,
    x11vnc = X11VNC,
    wayvnc = WAYVNC
);
