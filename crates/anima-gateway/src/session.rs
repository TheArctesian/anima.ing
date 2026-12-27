//! A worker process runs one session and nothing else, so a fault ends that session only.
//! Nothing here logs. No end reason holds a value from the hub, the device or an account (LOG-007).

mod hub;
mod input;
mod opening;
mod passing;
mod picture;
mod rdp;
mod reach;
mod running;
mod vencrypt;

use std::time::Duration;

use guac_protocol::{Instruction, encode};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::time::timeout;
use zeroize::{Zeroize, Zeroizing};

use crate::frames::Pace;
use crate::handshake::Desktop;
use hub::Hub;
use opening::First;
pub use reach::{Door, Reach};

/// Guacamole statuses (guacamole-server `protocol-types.h`, K4 Section 5).
mod status {
    pub(super) const SERVER_ERROR: u16 = 0x0200;
    pub(super) const UPSTREAM_ERROR: u16 = 0x0203;
    pub(super) const UPSTREAM_NOT_FOUND: u16 = 0x0207;
    pub(super) const CLIENT_BAD_REQUEST: u16 = 0x0300;
    pub(super) const CLIENT_UNAUTHORIZED: u16 = 0x0301;
    /// Only for a VNC device that offers no sign-in using the user name the hub sent; the hub
    /// maps it to `VNC_USER_NAME_NOT_USED` (K8 Section 11, LVS-008).
    pub(super) const CLIENT_FORBIDDEN: u16 = 0x0303;
    pub(super) const CLIENT_TIMEOUT: u16 = 0x0308;
}

#[derive(Clone, Debug)]
pub struct Settings {
    /// From the hub's first byte to `connect`.
    pub handshake_wait: Duration,
    /// Each of: connecting to the device, its offer, its sign-in.
    pub device_wait: Duration,
    /// For the operator to answer a prompt for a credential.
    pub answer_wait: Duration,
    /// The longest one write may take, so a peer that stops reading cannot hold the session.
    pub write_wait: Duration,
    pub pace: Pace,
    /// Another gateway (guacd) that serves the protocols this one does not, as `host:port`.
    pub other_gateway: Option<String>,
    /// Protocols sent to the other gateway though this one serves them: `rdp` for guacd's sound.
    pub passed: Vec<String>,
    pub reach: Reach,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            handshake_wait: Duration::from_secs(10),
            device_wait: Duration::from_secs(8),
            answer_wait: Duration::from_secs(120),
            write_wait: Duration::from_secs(15),
            pace: Pace::default(),
            other_gateway: None,
            passed: Vec::new(),
            reach: Reach::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Ended {
    #[error("the hub closed the session")]
    ByHub,
    #[error("the device closed the session")]
    ByDevice,
    #[error("the handshake was refused or did not finish in time")]
    Refused,
    #[error("the device could not be reached")]
    DeviceUnreachable,
    #[error("the device did not answer as a VNC server")]
    NotVnc,
    #[error("the device did not answer as an RDP server")]
    NotRdp,
    #[error("the device does not offer the security the session must use")]
    SecurityNotOffered,
    #[error("the device's certificate is not the accepted one")]
    OtherCertificate,
    #[error("the device offers no sign-in method the gateway has")]
    NoSignInMethod,
    #[error("the device offers no sign-in method that uses a user name")]
    UserNameNotUsed,
    #[error("the operator did not answer the prompt in time")]
    NoAnswer,
    #[error("the device refused the sign-in")]
    SignInRefused,
    #[error("the sign-in did not finish")]
    SignInFailed,
    #[error("the device or its settings do not let a viewer decode its picture")]
    NotPassed,
    #[error("the viewer sent what it may not")]
    ViewerFault,
    #[error("the device sent what its protocol does not allow")]
    DeviceFault,
    #[error("the system gave no random numbers")]
    NoRandomNumbers,
    #[error("the gateway could not make a frame")]
    Fault,
    #[error("the session went to the other gateway")]
    ByOtherGateway,
}

/// `connection_id` is the session's ID for `ready`: new and random for each session (GW-014).
pub async fn serve<S>(stream: S, connection_id: &str, settings: &Settings) -> Ended
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    let mut hub = Hub::new(stream, settings.write_wait);
    let first = timeout(
        settings.handshake_wait,
        opening::handshake(&mut hub, connection_id, &settings.passed),
    )
    .await;
    let opening = match first {
        Ok(Ok(First::Vnc(opening))) => opening,
        Ok(Ok(First::Other(select))) => return other_gateway(&mut hub, &select, settings).await,
        Ok(Err(ended)) => return ended,
        Err(_) => return opening::refuse(&mut hub, status::CLIENT_TIMEOUT, Ended::Refused).await,
    };
    let pass_through = match &opening.desktop {
        Desktop::Rdp(rdp) => {
            let rdp = rdp.clone();
            return rdp::serve(&mut hub, opening, &rdp, settings).await;
        }
        Desktop::Vnc { pass_through } => *pass_through,
    };
    let signed_in = match opening::sign_in(&mut hub, opening, settings).await {
        Ok(signed_in) => signed_in,
        Err(ended) => return ended,
    };
    if pass_through {
        return passing::run(&mut hub, signed_in, settings).await;
    }
    match opening::init(&mut hub, signed_in, settings).await {
        Ok(opened) => running::run(&mut hub, opened, settings).await,
        Err(ended) => ended,
    }
}

async fn other_gateway<S>(hub: &mut Hub<S>, select: &Instruction, settings: &Settings) -> Ended
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    let not_served = crate::handshake::Refused::NotServed.status();
    let Some(address) = &settings.other_gateway else {
        return opening::refuse(hub, not_served, Ended::Refused).await;
    };
    let connecting = timeout(settings.device_wait, TcpStream::connect(address)).await;
    let Ok(Ok(mut other)) = connecting else {
        return opening::refuse(hub, status::UPSTREAM_NOT_FOUND, Ended::Refused).await;
    };
    if other.write_all(encode(select).as_bytes()).await.is_err() {
        return Ended::ByOtherGateway;
    }
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let passed = tokio::select! {
            instruction = hub.next() => {
                let Some(mut instruction) = instruction else { return Ended::ByHub };
                // `connect` of another protocol holds its credential, so both copies are zeroed.
                let wire = Zeroizing::new(encode(&instruction));
                instruction.args.iter_mut().for_each(Zeroize::zeroize);
                hub::write_unless_stalled(&mut other, wire.as_bytes(), settings.write_wait).await.is_ok()
            }
            read = other.read(&mut buffer) => match read {
                Ok(count @ 1..) => hub.send_wire(&buffer[..count]).await.is_ok(),
                _ => false,
            },
        };
        if !passed {
            return Ended::ByOtherGateway;
        }
    }
}
