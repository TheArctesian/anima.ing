//! Each server's desktop through the built gateway: the sign-in and the frames, the keys, the
//! clipboard in both directions, and a change of size from either side (RA-076).

use std::time::Duration;

use tokio::time::Instant;

use super::gateway::Gateway;
use super::hub::Hub;
use super::inside;
use super::servers::Server;
use super::{is_up, number, record, text};

/// The background of each desktop of the lab, and the colour that a test paints for a while.
const BACKGROUND: (&str, [u8; 3]) = ("#2f6f9f", [0x2f, 0x6f, 0x9f]);
const REPAINTED: (&str, [u8; 3]) = ("#9f2f6f", [0x9f, 0x2f, 0x6f]);
/// Where the pointer gives the terminal of each desktop the keyboard.
const OVER_THE_TERMINAL: (usize, usize) = (120, 120);
const VIEW: (u32, u32) = (1280, 800);
const SOON: Duration = Duration::from_secs(10);

/// A JPEG of a flat colour is a few steps from it.
fn near(pixel: [u8; 3], colour: [u8; 3]) -> bool {
    pixel
        .iter()
        .zip(colour)
        .all(|(got, wanted)| got.abs_diff(wanted) <= 12)
}

/// A pixel in the lower right corner, away from the windows.
fn corner(hub: &Hub) -> [u8; 3] {
    let (width, height) = hub.size();
    hub.pixel(width.saturating_sub(4), height.saturating_sub(4))
}

/// A gateway and a session with `server` that has drawn its first frame.
pub(crate) async fn opened(server: &Server) -> (Gateway, Hub) {
    let gateway = Gateway::start().await;
    let address = inside::address(server).await;
    let started = Instant::now();
    let opened = gateway.open(server, address, VIEW).await;
    let mut hub = opened.expect("the gateway takes the handshake");
    let drew = hub
        .until(Duration::from_secs(20), |hub| !hub.frames.is_empty())
        .await;
    assert!(
        drew,
        "{}: a first frame; the session ended with {:?}",
        server.name, hub.end
    );
    let (width, height) = hub.size();
    let fields = [
        text("server", server.name),
        number("first_frame_ms", started.elapsed().as_millis()),
        text("size", &format!("{width}x{height}")),
    ];
    record("first-frame", &fields);
    (gateway, hub)
}

/// The first frame shows the desktop, and a new background inside reaches the client.
async fn signs_in_and_draws(server: &Server) {
    if !is_up() {
        return;
    }
    let (_gateway, mut hub) = opened(server).await;
    let shown = hub.until(SOON, |hub| near(corner(hub), BACKGROUND.1)).await;
    assert!(
        shown,
        "{}: the background, not {:?}",
        server.name,
        corner(&hub)
    );
    inside::paint(server, REPAINTED.0).await;
    let repainted = hub.until(SOON, |hub| near(corner(hub), REPAINTED.1)).await;
    inside::paint(server, BACKGROUND.0).await;
    assert!(
        repainted,
        "{}: the new background, not {:?}",
        server.name,
        corner(&hub)
    );
}

/// What the operator types arrives in the terminal: letters of both cases, digits and the
/// punctuation of a shell, so that the server finds a key for each keysym.
async fn carries_typed_keys(server: &Server) {
    if !is_up() {
        return;
    }
    let (_gateway, mut hub) = opened(server).await;
    let file = format!("/tmp/typed-{}", server.port);
    inside::run(server, &format!("rm -f {file}")).await;
    hub.point(OVER_THE_TERMINAL.0, OVER_THE_TERMINAL.1).await;
    hub.listen(Duration::from_millis(300)).await;
    let typed =
        "Typed_By-Anima 2026 {a|b} [c] <d> ~e #f @g %i ^j &k *l (m) +n =o ;p :q ,r .s ?t !u";
    hub.type_text(&format!("printf '%s' '{typed}' > {file}\n"))
        .await;
    let read = format!("cat {file} 2>/dev/null");
    let (arrived, seen) = inside::read_until(server, &read, SOON, |seen| seen == typed).await;
    assert!(arrived, "{}: typed as {seen:?}", server.name);
}

/// Text that the operator copies arrives on the desktop, and text copied there arrives back.
async fn carries_the_clipboard(server: &Server) {
    if !is_up() {
        return;
    }
    let (_gateway, mut hub) = opened(server).await;
    let pasted = format!("Pasted by Anima into {}", server.port);
    hub.paste(&pasted).await;
    hub.listen(Duration::from_millis(300)).await;
    let (arrived, seen) = inside::clipboard_until(server, SOON, |seen| seen == pasted).await;
    assert!(arrived, "{}: pasted as {seen:?}", server.name);
    // Outside Latin-1, VNC carries "?" until RA-062 is built; the result says what arrived.
    let wide = "u-umlaut \u{fc}, euro \u{20ac}";
    hub.paste(wide).await;
    hub.listen(Duration::from_millis(300)).await;
    let (_, wide_seen) =
        inside::clipboard_until(server, SOON, |seen| seen.starts_with("u-umlaut")).await;
    // x11vnc starts to watch the clipboard of its desktop some seconds after a client came, so a
    // new text is copied each time until one arrives.
    let mut tries = 0;
    let came = loop {
        tries += 1;
        let copied = format!("Copied on the desktop of {}, {tries}", server.port);
        inside::copy(server, &copied).await;
        let came = hub.until(SOON, |hub| hub.copied.contains(&copied)).await;
        if came || tries == 3 {
            break came;
        }
    };
    let fields = [
        text("server", server.name),
        number("to_the_desktop", arrived),
        text("beyond_latin_1_arrived_as", &wide_seen),
        number("from_the_desktop", came),
        number("copies_until_it_came", tries),
    ];
    record("clipboard", &fields);
    assert!(
        came,
        "{}: the text copied on the desktop arrives",
        server.name
    );
}

/// A smaller view gets a picture that fits it; on RDP the device is asked for that size, and on
/// VNC a change of size inside the desktop reaches the client.
async fn follows_a_resize(server: &Server) {
    if !is_up() {
        return;
    }
    let (mut gateway, mut hub) = opened(server).await;
    let device = hub.size();
    hub.view(640, 400).await;
    let fits = |hub: &Hub| hub.size().0 <= 640 && hub.size().1 <= 400;
    let fitted = hub.until(SOON, fits).await;
    assert!(
        fitted,
        "{}: a picture that fits 640x400, not {:?}",
        server.name,
        hub.size()
    );
    let mut fields = vec![
        text("server", server.name),
        text("scaled", &format!("{:?}", hub.size())),
    ];
    if server.rdp {
        let (resized, screen) =
            inside::read_until(server, inside::SCREEN, SOON, |seen| seen == "640x400").await;
        fields.push(text("device_screen", &screen));
        record("resize", &fields);
        assert!(
            resized,
            "{}: the device's screen follows the view: {screen}",
            server.name
        );
        return;
    }
    hub.view(1280, 800).await;
    if server.resizes {
        let (followed, ended) = desktop_resized(server, &mut gateway, &mut hub, device).await;
        fields.push(number("follows_the_desktop", followed));
        record("resize", &fields);
        let size = hub.size();
        assert!(
            followed,
            "{}: the new size, not {size:?}; {ended}",
            server.name
        );
    } else {
        record("resize", &fields);
    }
}

/// Changes the size of the desktop from inside and back. Whether the client got the new size,
/// and how the session ended if it ended.
async fn desktop_resized(
    server: &Server,
    gateway: &mut Gateway,
    hub: &mut Hub,
    device: (usize, usize),
) -> (bool, String) {
    inside::resize(server, (1024, 768)).await;
    let followed = hub.until(SOON, |hub| hub.size() == (1024, 768)).await;
    inside::resize(server, device).await;
    let ended = match &hub.end {
        Some(end) => format!(
            "ended with {:?}: {}",
            end.args.get(1),
            gateway.ended().await
        ),
        None => "did not end".to_owned(),
    };
    (followed, ended)
}

/// One test of `check` for each server named.
macro_rules! on_servers {
    ($check:ident: $($test:ident = $server:ident),+ $(,)?) => {
        mod $check {
            $(
                #[tokio::test]
                async fn $test() {
                    super::$check(&super::super::servers::$server).await;
                }
            )+
        }
    };
}

on_servers!(signs_in_and_draws:
    xrdp = XRDP,
    tigervnc = TIGERVNC,
    tigervnc_tls_and_a_user_name = TIGERVNC_TLS_PLAIN,
    tigervnc_as_installed = TIGERVNC_AS_INSTALLED,
    x11vnc = X11VNC,
    wayvnc = WAYVNC,
);
on_servers!(carries_typed_keys: xrdp = XRDP, tigervnc = TIGERVNC, x11vnc = X11VNC, wayvnc = WAYVNC);
on_servers!(carries_the_clipboard: xrdp = XRDP, tigervnc = TIGERVNC, x11vnc = X11VNC, wayvnc = WAYVNC);
on_servers!(follows_a_resize: xrdp = XRDP, tigervnc = TIGERVNC, tigervnc_1_15 = TIGERVNC_PASSWORD, x11vnc = X11VNC, wayvnc = WAYVNC);
