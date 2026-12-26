//! Each session token goes straight into a [`Ticket`]; the answers that hold one derive neither
//! `Debug` nor `Serialize` (CMD-014).

use std::time::Duration;

use super::documents::{
    SessionEnd, SessionOpenFiles, SessionStart, session_end, session_open_files, session_start,
};
use super::terminal::ending::EndReason;
use crate::failure::Failure;
use crate::hub::tunnel::{Ticket, Tunnel};
use crate::hub::{Code, Hub, HubError};
use crate::output::text::enum_name;

/// K1's `DisplayInput.dpi` default; the terminal tunnel does not use it (K4 Section 8.4).
const DPI: i64 = 96;

#[derive(Debug)]
pub struct Started {
    pub session: String,
    pub ticket: Ticket,
    /// A Wake-on-LAN packet went first, so the opening may take up to 120 seconds (K4 Section 1).
    pub wake_sent: bool,
    /// For the operator: through which device the packet went, or why none did (TRL-004).
    pub wake_note: Option<String>,
}

impl Started {
    /// The hub's opening limit (8 seconds, or 120 after a wake) with room for the network.
    #[must_use]
    pub const fn opening_wait(&self) -> Duration {
        if self.wake_sent {
            Duration::from_secs(150)
        } else {
            Duration::from_secs(30)
        }
    }
}

/// # Errors
/// The hub's refusal; FORBIDDEN, for an API key, says to sign in.
pub async fn start_ssh(
    hub: &Hub,
    device_id: String,
    pixels: (i64, i64),
    command: Option<String>,
) -> Result<Started, Failure> {
    let runs_command = command.is_some();
    let input = session_start::StartSessionInput {
        device_id,
        protocol: session_start::Protocol::SSH,
        view_only: None,
        command,
        display: session_start::DisplayInput {
            width_px: pixels.0,
            height_px: pixels.1,
            dpi: Some(DPI),
            timezone: None,
        },
    };
    let answer = hub
        .run::<SessionStart>(session_start::Variables { input })
        .await
        .map_err(|error| {
            if runs_command {
                hub_too_old(error)
            } else {
                error
            }
        })
        .map_err(login_needed)?
        .start_session;
    let ticket =
        Ticket::new(answer.token, &answer.tunnel_path, Tunnel::Terminal).map_err(HubError::from)?;
    let note = wake_note(answer.wake.as_ref(), answer.wake_not_sent);
    Ok(Started {
        session: answer.session_id,
        ticket,
        wake_sent: answer.wake_sent,
        wake_note: note,
    })
}

/// The note of the wake that `startSession` sent, or of the reason that it sent none.
fn wake_note(
    wake: Option<&session_start::SessionStartStartSessionWake>,
    not_sent: Option<String>,
) -> Option<String> {
    let Some(wake) = wake else {
        return not_sent.map(|why| format!("The device is asleep. {why}"));
    };
    let way = match &wake.route {
        session_start::WakeRoute::LINK_DEVICE => "a device of the link on its network",
        session_start::WakeRoute::SITE_RELAY | session_start::WakeRoute::Other(_) => {
            "the wake relay of its site"
        }
    };
    Some(format!(
        "The device was asleep; {}, {way}, sent a wake packet. Opening can take up to two minutes.",
        wake.relay_name
    ))
}

/// A files ticket for the live SSH session `session`, whose terminal tunnel is open.
///
/// # Errors
/// As [`start_ssh`].
pub async fn open_files(hub: &Hub, session: &str) -> Result<Ticket, Failure> {
    let variables = session_open_files::Variables {
        session_id: session.to_owned(),
    };
    let answer = hub
        .run::<SessionOpenFiles>(variables)
        .await
        .map_err(login_needed)?
        .open_files;
    Ok(Ticket::new(answer.token, &answer.tunnel_path, Tunnel::Files).map_err(HubError::from)?)
}

/// The end reason the hub recorded is authoritative (K4 Section 8.4); `None` when it cannot say.
pub async fn end(hub: &Hub, session: &str) -> Option<EndReason> {
    let variables = session_end::Variables {
        id: session.to_owned(),
    };
    let ended = hub.run::<SessionEnd>(variables).await.ok()?.end_session;
    ended
        .end_reason
        .and_then(|reason| EndReason::parse(&enum_name(&reason)))
}

/// A hub from before RA-091 does not know `StartSessionInput.command` and refuses the whole `input`;
/// a hub that knows it names `command` when it refuses the text.
fn hub_too_old(error: HubError) -> HubError {
    let HubError::Refused {
        code: Code::Validation,
        fields,
        ..
    } = &error
    else {
        return error;
    };
    if !fields.iter().any(|refused| refused.field == "input") {
        return error;
    }
    HubError::Refused {
        code: Code::Validation,
        message: "This hub is too old to run one command on a device. Update the hub, or open a \
                  terminal with `anima ssh DEVICE`."
            .to_owned(),
        fields: Vec::new(),
    }
}

/// FORBIDDEN here means an API key: sessions and files need the login token (INT-003).
fn login_needed(error: HubError) -> Failure {
    if error.code() != Code::Forbidden {
        return error.into();
    }
    Failure::Hub(HubError::Refused {
        code: Code::Forbidden,
        message: "Sessions and files need a login token, and this is an API key: sign in with \
                  `anima auth login`."
            .to_owned(),
        fields: Vec::new(),
    })
}
