//! The numbers of RA-067 as one line of text (CMD-043), and `anima session list --watch`, which
//! asks for them again each two seconds.

use std::time::Duration;

use super::documents::{SessionList, session_list};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::stream::{self, Reader};
use crate::output::text::{clean, enum_name};

type Quality = session_list::SessionListSessionsEdgesNodeQuality;
type Session = session_list::SessionListSessionsEdgesNode;

/// The client reports each second; two seconds show each change and halve the questions.
const WATCH_INTERVAL: Duration = Duration::from_secs(2);

/// The numbers in a fixed order, each with its source; a number that its source did not give is
/// `unknown`. An ended session's numbers are the means over the session.
#[must_use]
pub fn text(quality: &Quality, ended: bool) -> String {
    let ms = |value: Option<f64>| value.map_or_else(unknown, |ms| format!("{ms:.0} ms"));
    let count = |value: Option<f64>, unit: &str| {
        value.map_or_else(unknown, |count| format!("{count:.0} {unit}"))
    };
    // In a direct session the tunnel ends at the shown device, so its round trip does too (K4 Section 15.4).
    let tunnel = if quality.direct == Some(true) {
        "tunnel"
    } else {
        "hub"
    };
    let parts = [
        format!("{tunnel} {}", ms(quality.hub_round_trip_ms)),
        format!("gateway {}", ms(quality.gateway_round_trip_ms)),
        format!("lag {}", ms(quality.processing_lag_ms)),
        format!("device {}", ms(quality.device_round_trip_ms)),
        count(quality.frames_per_second, "fps"),
        count(quality.dropped_frames_per_second, "dropped/s"),
        quality.bytes_per_second.map_or_else(unknown, rate),
    ];
    let numbers = parts.join(", ");
    if ended {
        return format!("mean: {numbers}");
    }
    format!("{numbers}, {}", path(quality))
}

fn unknown() -> String {
    "unknown".to_owned()
}

/// Bytes each second in decimal units, as a network speed is given.
fn rate(bytes: f64) -> String {
    match bytes {
        b if b >= 1_000_000.0 => format!("{:.1} MB/s", b / 1_000_000.0),
        b if b >= 1_000.0 => format!("{:.1} kB/s", b / 1_000.0),
        b => format!("{b:.0} B/s"),
    }
}

/// The relay's name comes from the link or the VPN: it is cleaned like other text of a peer.
fn path(quality: &Quality) -> String {
    if quality.direct == Some(true) {
        return "device to device".to_owned();
    }
    let Some(path) = &quality.path else {
        return "path unknown".to_owned();
    };
    let through = quality
        .relay
        .as_ref()
        .map_or_else(String::new, |relay| format!(" through {}", clean(relay)));
    let network = quality
        .network
        .as_ref()
        .map_or_else(String::new, |network| match enum_name(network).as_str() {
            "VPN" => " on the VPN".to_owned(),
            other => format!(" on the {}", other.to_lowercase()),
        });
    format!("{}{through}{network}", enum_name(path).to_lowercase())
}

/// Prints each live session (at most `limit`) with its numbers each two seconds until
/// interrupted: a line each, or with `--json` one K1 `Session` object each.
///
/// # Errors
/// [`Failure`] for a hub refusal, or when the output cannot be written.
pub async fn watch(
    hub: &Hub,
    device_id: Option<String>,
    limit: i64,
    invocation: &Invocation,
) -> Result<(), Failure> {
    let mut ticks = tokio::time::interval(WATCH_INTERVAL);
    loop {
        ticks.tick().await;
        let variables = session_list::Variables {
            device_id: device_id.clone(),
            live: Some(true),
            first: Some(limit),
            after: None,
        };
        let sessions = hub.run::<SessionList>(variables).await?.sessions;
        for edge in &sessions.edges {
            if stream::emit(invocation.output.json(), &edge.node, line)? == Reader::Gone {
                return Ok(());
            }
        }
    }
}

fn line(session: &Session) -> String {
    let numbers = session.quality.as_ref().map_or_else(
        || "no numbers yet".to_owned(),
        |quality| text(quality, false),
    );
    format!(
        "{}  {}  {}  {numbers}  {}",
        session.device_name,
        enum_name(&session.protocol),
        session.operator_name,
        session.id
    )
}

#[cfg(test)]
mod tests {
    use super::{Quality, text};
    use crate::sessions::documents::session_list::{SessionNetwork, SessionPath};

    fn heard() -> Quality {
        Quality {
            hub_round_trip_ms: Some(41.6),
            gateway_round_trip_ms: None,
            processing_lag_ms: None,
            device_round_trip_ms: None,
            frames_per_second: Some(29.0),
            dropped_frames_per_second: Some(1.0),
            bytes_per_second: Some(1_250_000.0),
            path: Some(SessionPath::RELAYED),
            network: Some(SessionNetwork::LINK),
            relay: Some("fra\u{1b}[31m".to_owned()),
            direct: Some(false),
            reports: 12,
        }
    }

    #[test]
    fn cmd_043_a_live_session_gives_each_number_with_its_source_and_the_path() {
        assert_eq!(
            text(&heard(), false),
            "hub 42 ms, gateway unknown, lag unknown, device unknown, 29 fps, 1 dropped/s, \
             1.2 MB/s, relayed through fra [31m on the link"
        );
    }

    #[test]
    fn drs_011_a_direct_session_says_that_it_does_not_use_the_hub() {
        let quality = Quality {
            path: Some(SessionPath::DIRECT),
            relay: None,
            direct: Some(true),
            ..heard()
        };
        assert_eq!(
            text(&quality, false),
            "tunnel 42 ms, gateway unknown, lag unknown, device unknown, 29 fps, 1 dropped/s, \
             1.2 MB/s, device to device"
        );
    }

    #[test]
    fn cmd_043_an_ended_session_gives_the_means_with_no_path() {
        let mut quality = heard();
        quality.bytes_per_second = Some(900.0);
        assert_eq!(
            text(&quality, true),
            "mean: hub 42 ms, gateway unknown, lag unknown, device unknown, 29 fps, \
             1 dropped/s, 900 B/s"
        );
    }

    #[test]
    fn cmd_043_a_path_that_the_hub_does_not_know_says_so() {
        let mut quality = heard();
        quality.path = None;
        assert!(text(&quality, false).ends_with("path unknown"));
    }
}
