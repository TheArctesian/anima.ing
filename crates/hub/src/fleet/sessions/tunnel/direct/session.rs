//! The task that holds a direct session at the hub, from the offer to the end of its row (K4 Section 15.2).

use std::{
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

use axum::http::StatusCode;
use session_relay::{
    AskedPicture, CLOSE_WAIT, Cause, Detail, Session as _, TicketHash,
    control::{FromDevice, FromHub, Open},
};
use tokio::time::{interval, timeout};

use super::{
    Direct,
    control::{Control, Lost},
    way::{self, Ends},
};
use crate::{
    clock::Clock,
    fleet::sessions::{
        EndCause, PendingTicket, Protocol, Redeemed, Tunnel, admission,
        end::{CLIENT_LEFT, End, Unfinished},
        live::Offer,
        tunnel::opening::{Check, NotOpened, Place, check, connecting, not_opened},
    },
};

/// How often the hub looks whether the client took the way through the hub after all.
const LOOK: Duration = Duration::from_secs(1);
const DEVICE_LOST: &str =
    "The connection to the shown device failed, so the hub closed the session.";

pub(super) async fn run(direct: Direct, mut control: Control, offer: Offer, ends: Ends) {
    let clock = &direct.records.clock;
    let Some((hash, picture)) = client_came(&mut control, &offer, clock.as_ref()).await else {
        return;
    };
    let mut redeemed = match redeem(&direct, &offer, hash).await {
        Ok(redeemed) => redeemed,
        Err(status) => {
            // A device that is gone needs no answer; the ticket's row ends with the sweep.
            let _ = control.tell(&refusal(status)).await;
            return;
        }
    };
    drop(offer);
    redeemed.ticket.picture = picture;
    let mut unfinished = Unfinished::new(direct.records.clone(), redeemed);
    let end = session(&direct, &mut control, unfinished.redeemed(), ends).await;
    unfinished.finish(&end).await;
}

/// `None` when the client does not come this way: the device closed, or the ticket no longer waits.
async fn client_came(
    control: &mut Control,
    offer: &Offer,
    clock: &dyn Clock,
) -> Option<(TicketHash, AskedPicture)> {
    let mut look = interval(LOOK);
    loop {
        tokio::select! {
            line = control.next() => {
                let Ok(FromDevice::Redeem { ticket, picture }) = line else { return None };
                return Some((ticket, picture));
            }
            _ = look.tick() => if !offer.waits(clock.now()) { return None },
        }
    }
}

async fn redeem(direct: &Direct, offer: &Offer, hash: TicketHash) -> Result<Redeemed, StatusCode> {
    let now = direct.records.clock.now();
    admission::swept(&direct.records.db, &direct.live, now).await?;
    offer.redeem(hash, now).map_err(|_| StatusCode::FORBIDDEN)
}

fn refusal(status: StatusCode) -> FromHub {
    FromHub::Refuse {
        status: status.as_u16(),
    }
}

async fn session(
    direct: &Direct,
    control: &mut Control,
    redeemed: &mut Redeemed,
    ends: Ends,
) -> End {
    let Redeemed { ticket, tunnel } = redeemed;
    let opening = tokio::select! {
        opening = opening(direct, ticket, ends) => opening,
        signal = tunnel.ended() => Err(End::from(signal)),
        line = control.next() => return before_open(line, ticket),
    };
    let open = match opening {
        Ok(open) => open,
        Err(end) => {
            let _ = control
                .tell(&refusal(StatusCode::SERVICE_UNAVAILABLE))
                .await;
            return end;
        }
    };
    if let Err(lost) = control.tell(&FromHub::Open(Box::new(open))).await {
        return device_lost(&lost, ticket);
    }
    shown(control, ticket, tunnel, ends).await
}

/// Safe to drop at any await: the credential stays in the hub until the caller sends it (SEC-002).
async fn opening(direct: &Direct, ticket: &PendingTicket, ends: Ends) -> Result<Open, End> {
    let failed = |error| not_opened(ticket, &error);
    let checks = direct.checks();
    let checked = match check(checks, ticket).await.map_err(failed)? {
        Check::Passed(checked) => checked,
        Check::CertificateChanged => return Err(Cause::ServerCertificateMismatch.into()),
    };
    // The record was read again: another host must not get the credential through this stream (SEC-011), and
    // a rule that was added since the offer is the hub's to apply (OD-DRS3).
    if way::ends(ticket, &checked.device) != Ok(ends) {
        return Err(failed(NotOpened::SettingsChanged));
    }
    let port = checked.address.port();
    let place = Place {
        target: SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        // Only for a shared drive, which does not go direct.
        drive_root: "",
    };
    let (policy, params) = connecting(checks, ticket, &checked, place)
        .await
        .map_err(failed)?;
    Ok(Open::new(port, policy, params))
}

/// The device has the credential: from here on it says how the session goes.
async fn shown(
    control: &mut Control,
    ticket: &PendingTicket,
    tunnel: &mut Tunnel,
    ends: Ends,
) -> End {
    let mut opened = false;
    loop {
        let line = tokio::select! {
            signal = tunnel.ended() => return told_to_end(control, signal).await,
            line = control.next() => line,
        };
        match line {
            Ok(FromDevice::Opened) if !opened => {
                opened = true;
                tunnel.went_direct(ends.shown.into());
            }
            Ok(FromDevice::Client(report)) if opened => tunnel.hear_client(report),
            Ok(FromDevice::Lag(lag)) if opened => tunnel.hear_gateway(lag),
            Ok(FromDevice::Ended { cause, detail }) if opened => {
                let ended = session_relay::End::detailed(cause, detail);
                return End::relayed(ended, tunnel.signalled());
            }
            line => return before_open(line, ticket),
        }
    }
}

/// The device ended the session before its gateway was ready, or it is gone, or its line is out of order.
fn before_open(line: Result<FromDevice, Lost>, ticket: &PendingTicket) -> End {
    match line {
        Ok(FromDevice::Ended { cause, detail }) => not_ready(cause, detail, ticket.protocol),
        Ok(_) => {
            tracing::warn!(session = %ticket.session, "a line of the shown device is out of its order");
            Cause::GatewayError.into()
        }
        Err(lost) => device_lost(&lost, ticket),
    }
}

fn not_ready(cause: Cause, detail: Detail, protocol: Protocol) -> End {
    match cause {
        Cause::OperatorClosed => End::worded(cause, CLIENT_LEFT),
        Cause::GatewayError => End::explained(cause, NotOpened::GatewayClosed.message(protocol)),
        _ => End::relayed(session_relay::End::detailed(cause, detail), None),
    }
}

fn device_lost(lost: &Lost, ticket: &PendingTicket) -> End {
    tracing::warn!(session = %ticket.session, error = %lost, "a direct session lost its shown device");
    End::explained(Cause::GatewayError, DEVICE_LOST)
}

/// The device closes the client with the cause; the hub's stream stays open for it that long.
async fn told_to_end(control: &mut Control, signal: EndCause) -> End {
    let cause = signal.reason.into();
    if control.tell(&FromHub::End { cause }).await.is_ok() {
        let ended = async {
            while !matches!(control.next().await, Ok(FromDevice::Ended { .. }) | Err(_)) {}
        };
        let _ = timeout(CLOSE_WAIT, ended).await;
    }
    signal.into()
}
