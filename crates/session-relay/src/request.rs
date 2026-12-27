//! What a client asks for at the tunnel (K4 Section 2): the same at the hub and at the shown device.
//! Neither the query nor the token reaches a log or an error (LOG-007).

use axum::extract::{WebSocketUpgrade, ws::rejection::WebSocketUpgradeRejection};

use crate::AskedPicture;

/// The subprotocol guacamole-common-js asks for. The message cap is eight of guacd's largest
/// instructions, so one message never decodes into an unbounded number of them (WP-08 H-3).
const GUACAMOLE: &str = "guacamole";
/// The subprotocol of the app that decodes a Mac's picture itself (RA-084): the same text messages,
/// and the device's VNC stream in binary messages.
const PASSED: &str = "anima-vnc";
/// In the query of a client that decodes H.264 (DRS-004). Any other value is a client of a later version: pictures.
const VIDEO: &str = "video=h264";
/// Largest WebSocket message and frame from the client, on each tunnel (WP-08 H-3, K4 Section 8.5).
const MAX_MESSAGE_BYTES: usize = 64 * 1024;

/// The value of the first `token=` pair. No decoding: a token is base64url, so a
/// percent-encoded one is not canonical and is refused like any unknown token.
#[must_use]
pub fn token_in(query: &str) -> Option<&str> {
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix("token="))
}

/// The upgrade, when it is one and offers one of `subprotocols`, with the size caps of K4 Section 8.5.
#[must_use]
pub fn offering(
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
    subprotocols: &[&'static str],
) -> Option<WebSocketUpgrade> {
    let upgrade = upgrade.ok()?.protocols(subprotocols.iter().copied());
    upgrade.selected_protocol()?;
    Some(
        upgrade
            .max_message_size(MAX_MESSAGE_BYTES)
            .max_frame_size(MAX_MESSAGE_BYTES),
    )
}

/// The picture that a request for a display session asks for, and its upgrade when it offers a
/// subprotocol of the tunnel.
#[must_use]
pub fn asked(
    query: &str,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> (AskedPicture, Option<WebSocketUpgrade>) {
    let video = query.split('&').any(|pair| pair == VIDEO);
    let upgrade = offering(upgrade, &[GUACAMOLE, PASSED]);
    let passed = upgrade
        .as_ref()
        .and_then(WebSocketUpgrade::selected_protocol)
        .is_some_and(|chosen| chosen == PASSED);
    let picture = match (passed, video) {
        (true, _) => AskedPicture::DeviceStream,
        (false, true) => AskedPicture::Video,
        (false, false) => AskedPicture::Images,
    };
    (picture, upgrade)
}
