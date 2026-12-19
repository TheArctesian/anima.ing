//! What a test does and reads inside a container of the lab, through its engine (`docker exec`).

use std::net::SocketAddr;
use std::time::Duration;

use tokio::process::Command;
use tokio::time::{Instant, sleep};

use super::servers::{Desktop, Server};

/// `docker`, or the program that `ANIMA_LAB_ENGINE` names (`podman`).
fn engine() -> String {
    std::env::var("ANIMA_LAB_ENGINE").unwrap_or_else(|_| "docker".to_owned())
}

/// What `script` printed in the container of `server`, run in the environment of its desktop.
pub(crate) async fn run(server: &Server, script: &str) -> String {
    let setup = match server.desktop {
        Desktop::X11(display) => display.to_owned(),
        Desktop::Wayland(name) => format!(
            "export XDG_RUNTIME_DIR=/tmp/wayland-{name} WAYLAND_DISPLAY=wayland-1; \
             export SWAYSOCK=$(ls $XDG_RUNTIME_DIR/sway-ipc.*.sock | head -n 1)"
        ),
    };
    let output = Command::new(engine())
        .args(["exec", server.container, "bash", "-c"])
        .arg(format!("{setup}; {script}"))
        .output()
        .await
        .expect("the engine runs");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// The address on 127.0.0.1 at which the engine published the port of `server`.
pub(crate) async fn address(server: &Server) -> SocketAddr {
    let output = Command::new(engine())
        .args(["port", server.container, &format!("{}/tcp", server.port)])
        .output()
        .await
        .expect("the engine runs");
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find_map(|line| line.trim().parse().ok())
        .unwrap_or_else(|| panic!("{} is published: {text:?}", server.name))
}

/// What `script` printed, asked again every 200 ms until `check` holds or `limit` passed; whether
/// it held, and the last text.
pub(crate) async fn read_until(
    server: &Server,
    script: &str,
    limit: Duration,
    check: impl Fn(&str) -> bool,
) -> (bool, String) {
    let end = Instant::now() + limit;
    loop {
        let seen = run(server, script).await;
        if check(&seen) || Instant::now() >= end {
            return (check(&seen), seen);
        }
        sleep(Duration::from_millis(200)).await;
    }
}

/// The clipboard of the desktop, read until `check` holds or `limit` passed.
pub(crate) async fn clipboard_until(
    server: &Server,
    limit: Duration,
    check: impl Fn(&str) -> bool,
) -> (bool, String) {
    read_until(server, &clipboard_script(server), limit, check).await
}

/// The script that prints the text on the clipboard of the desktop, or the last text that x11vnc
/// says it was sent.
fn clipboard_script(server: &Server) -> String {
    match (server.paste_log, server.desktop) {
        (Some(log), _) => format!(
            "grep -o \"Set CLIPBOARD *'.*'\" {log} | tail -n 1 | sed \"s/^Set CLIPBOARD *'//; s/'$//\""
        ),
        (None, Desktop::X11(_)) => "timeout 2 xclip -o -selection clipboard 2>/dev/null".to_owned(),
        (None, Desktop::Wayland(_)) => "timeout 2 wl-paste --no-newline 2>/dev/null".to_owned(),
    }
}

/// Puts `text` on the clipboard of the desktop, as a program there copies it.
pub(crate) async fn copy(server: &Server, text: &str) {
    let script = match server.desktop {
        Desktop::X11(_) => format!(
            "printf '%s' '{text}' | xclip -i -selection clipboard -loops 0 >/dev/null 2>&1 &"
        ),
        Desktop::Wayland(_) => format!("printf '%s' '{text}' | wl-copy >/dev/null 2>&1 &"),
    };
    run(server, &script).await;
}

/// Gives the desktop a background of one colour, `#rrggbb`.
pub(crate) async fn paint(server: &Server, colour: &str) {
    let script = match server.desktop {
        Desktop::X11(_) => format!("xsetroot -solid '{colour}'"),
        Desktop::Wayland(_) => format!("swaymsg output HEADLESS-1 bg '{colour}' solid_color"),
    };
    run(server, &script).await;
}

/// Changes the size of the desktop from inside, as a person does in the settings of the display.
pub(crate) async fn resize(server: &Server, (width, height): (usize, usize)) {
    let script = match server.desktop {
        Desktop::X11(_) => {
            format!("xrandr -s {width}x{height} 2>/dev/null || xrandr --fb {width}x{height}")
        }
        Desktop::Wayland(_) => format!("swaymsg output HEADLESS-1 resolution {width}x{height}"),
    };
    run(server, &script).await;
}

/// The script that prints the size of an X desktop as its server says, `WIDTHxHEIGHT`.
pub(crate) const SCREEN: &str = "xdpyinfo | awk '/dimensions/ {print $2}'";

/// How many keys the desktop holds down: for X, from each keyboard device; for Wayland, the
/// presses of the left Shift key that `wev` wrote down less its releases.
pub(crate) async fn keys_down(server: &Server) -> i64 {
    let script = match server.desktop {
        Desktop::X11(_) => {
            "for id in $(xinput list --id-only); do xinput query-state \"$id\" 2>/dev/null; done \
             | grep -c 'key\\[[0-9]*\\]=down'"
                .to_owned()
        }
        Desktop::Wayland(name) => format!(
            "log=/lab/wev-{name}.log; echo $(( $(grep -c 'key: 50; state: 1' $log) - $(grep -c 'key: 50; state: 0' $log) ))"
        ),
    };
    run(server, &script)
        .await
        .parse()
        .unwrap_or_else(|_| panic!("{} reports its keys", server.name))
}

/// Fills a terminal of 120 by 36 cells with random letters in random colours, about 50 times
/// each second.
const BUSY_LOOP: &str = r#"while :; do head -c 13824 /dev/urandom | od -An -v -tu1 | awk '{for (i = 1; i + 2 <= NF; i += 3) printf "\033[38;5;%d;48;5;%dm%c", $i, $(i + 1), 33 + $(i + 2) % 94}'; sleep 0.02; done"#;

/// A terminal on an X desktop whose cells change without a pause, for a busy picture:
/// about 720 by 470 pixels change in each frame, and they compress badly.
pub(crate) async fn start_busy(server: &Server) {
    let script = format!(
        "cat > /tmp/anima-busy.sh <<'BUSY'\n{BUSY_LOOP}\nBUSY\n\
         setsid xterm -geometry 120x36+60+60 -T anima-busy -e sh /tmp/anima-busy.sh >/dev/null 2>&1 &"
    );
    run(server, &script).await;
}

pub(crate) async fn stop_busy(server: &Server) {
    run(server, "pkill -f anima-busy; true").await;
}
