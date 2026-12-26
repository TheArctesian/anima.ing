//! One direct session at the shown device (K4 Section 15): this process relays it and draws it, with the
//! relay and the rules of the hub. It opens no port. The link of this computer gives it each connection, and
//! carries its control stream to the hub on standard input and output.
//!
//! Nothing here logs a value of the hub, the client or the device (LOG-007).

mod control;
mod request;

use std::time::Duration;

use axum::extract::ws::WebSocket;
use axum::http::StatusCode;
use axum::response::{IntoResponse as _, Response};
use guac_protocol::ConnectParams;
use session_relay::control::{FromDevice, FromHub, LineError, Lines, Open};
use session_relay::{
    AskedPicture, CLIENT_IDLE, CLOSE_WAIT, Cause, Connected, End, GATEWAY_SILENCE, Timing,
    handshake, leave_gateway, relay,
};
use tokio::io::{AsyncRead, AsyncWrite, DuplexStream};
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::session::{Door, Reach, Settings, serve};
use control::Control;
use request::Request;

/// From the start to the client's request (K4 Section 15.3).
const REQUEST_WAIT: Duration = Duration::from_secs(30);
/// The handshake with the gateway, and the WebSocket upgrade after it, as at the hub (K4 Section 3).
const HANDSHAKE_WAIT: Duration = Duration::from_secs(10);
/// Between the relay and the gateway of this process.
const PIPE_BYTES: usize = 64 * 1024;
/// What a client that asks for video decodes (K4 Section 3).
const VIDEO: [&str; 1] = ["video/h264"];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the link gave no port for the session")]
    NoDoor,
    #[error(transparent)]
    Line(#[from] LineError),
}

/// Runs the session to its end. It is over with no session when no client came or the hub refused it.
///
/// # Errors
/// The first line of `from_link` was not the door of the link.
pub async fn run<R, W>(from_link: R, to_link: W) -> Result<(), Error>
where
    R: AsyncRead + Unpin + Send,
    W: AsyncWrite + Unpin + Send + 'static,
{
    let mut lines = Lines::new(from_link);
    let door: Door = lines.next().await?.ok_or(Error::NoDoor)?;
    let (mut control, written) = Control::new(lines, to_link);
    let came = tokio::select! {
        came = timeout(REQUEST_WAIT, request::first(&door)) => came.ok().flatten(),
        _ = control.end() => None,
    };
    if let Some(request) = came {
        let sent = request.sent;
        if let Some(end) = session(&mut control, request.asked, door).await {
            control.tell(end.into()).await;
        }
        // The last line and a refusal must leave before this process does.
        let _ = timeout(CLOSE_WAIT, sent).await;
    }
    drop(control);
    let _ = timeout(CLOSE_WAIT, written).await;
    Ok(())
}

/// `None` when the hub refused the ticket: there is no session to end.
async fn session<R>(control: &mut Control<R>, request: Request, door: Door) -> Option<End>
where
    R: AsyncRead + Unpin + Send,
{
    let Request {
        ticket,
        picture,
        upgrade,
        mut answer,
    } = request;
    control.tell(FromDevice::Redeem { ticket, picture }).await;
    let open = match control.next().await {
        Ok(FromHub::Open(open)) => open,
        Ok(FromHub::Refuse { status }) => {
            let status = StatusCode::from_u16(status).unwrap_or(StatusCode::FORBIDDEN);
            let _ = answer.send(status.into_response());
            return None;
        }
        Ok(FromHub::End { cause }) | Err(cause) => return Some(not_opened(answer, cause)),
    };
    let policy = open.policy;
    let opened = tokio::select! {
        opened = gateway(*open, picture, door) => opened.ok_or(Cause::GatewayError),
        cause = control.end() => Err(cause),
        () = answer.closed() => Err(Cause::OperatorClosed),
    };
    let connected = match opened {
        Ok(connected) => connected,
        Err(cause) => return Some(not_opened(answer, cause)),
    };
    control.tell(FromDevice::Opened).await;
    let (upgraded, socket) = oneshot::channel();
    let response = upgrade.on_upgrade(move |socket| async move {
        // Unsent only when the session has already ended.
        let _ = upgraded.send(socket);
    });
    // Unanswered when the client has left: the upgrade then never comes.
    let _ = answer.send(response);
    let client = match client(control, socket).await {
        Ok(client) => client,
        Err(cause) => {
            // No input reached the gateway yet, so no key is down.
            leave_gateway(connected.into_stream(), &[]).await;
            return Some(cause.into());
        }
    };
    let timing = Timing {
        gateway_silence: GATEWAY_SILENCE,
        client_idle: CLIENT_IDLE,
    };
    Some(relay(client, (connected, policy), control, timing).await)
}

fn not_opened(answer: oneshot::Sender<Response>, cause: Cause) -> End {
    // Unanswered only when the client has left.
    let _ = answer.send(StatusCode::SERVICE_UNAVAILABLE.into_response());
    cause.into()
}

async fn client<R>(
    control: &mut Control<R>,
    socket: oneshot::Receiver<WebSocket>,
) -> Result<WebSocket, Cause>
where
    R: AsyncRead + Unpin + Send,
{
    tokio::select! {
        cause = control.end() => Err(cause),
        socket = timeout(HANDSHAKE_WAIT, socket) => match socket {
            Ok(Ok(socket)) => Ok(socket),
            Ok(Err(_)) => Err(Cause::OperatorClosed),
            Err(_) => Err(Cause::Timeout),
        },
    }
}

/// The gateway in this process, up to `ready`. `None` when it did not come to that.
async fn gateway(open: Open, picture: AskedPicture, door: Door) -> Option<Connected<DuplexStream>> {
    let (near, far) = tokio::io::duplex(PIPE_BYTES);
    let settings = Settings {
        reach: Reach::Link(door),
        ..Settings::default()
    };
    tokio::spawn(async move {
        let connection_id = format!("${}", uuid::Uuid::now_v7());
        let ended = serve(far, &connection_id, &settings).await;
        eprintln!("anima-gateway: session ended: {ended}");
    });
    let desktop = open.policy.desktop;
    let params = ConnectParams {
        display: open.display.into(),
        values: open.values_here(),
        timezone: open.timezone,
        name: open.name,
        // Sound does not go direct (K4 Section 15.1).
        audio: &[],
        video: if picture == AskedPicture::Video {
            &VIDEO
        } else {
            &[]
        },
    };
    timeout(HANDSHAKE_WAIT, handshake(near, desktop, params))
        .await
        .ok()?
        .ok()
}
