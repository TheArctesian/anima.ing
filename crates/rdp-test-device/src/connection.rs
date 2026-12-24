use std::rc::Rc;
use std::sync::Arc;

use ironrdp_acceptor::{Acceptor, AcceptorResult, accept_credssp, accept_finalize};
use ironrdp_connector::sspi::generator::NetworkRequest;
use ironrdp_connector::{ConnectorResult, DesktopSize, ServerName, general_err};
use ironrdp_core::WriteBuf;
use ironrdp_pdu::Action;
use ironrdp_pdu::nego::SecurityProtocol;
use ironrdp_pdu::rdp::client_info::Credentials;
use ironrdp_tokio::{FramedWrite as _, NetworkClient, TokioFramed, single_sequence_step_read};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::server::TlsStream;

use super::clipboard::{self, Clipboard, Heard};
use super::screen::{ClipboardChannel, capabilities, clipboard_reply, deactivate_all};
use super::{Offered, Seen, Served, Tell};

type Framed = TokioFramed<TlsStream<TcpStream>>;

/// The device does not say why a connection ended: the client's side of the test sees its own error.
pub(super) struct Ended;

impl<E: std::error::Error> From<E> for Ended {
    fn from(_: E) -> Self {
        Self
    }
}

/// NTLM asks no other host.
struct NoNetwork;

impl NetworkClient for NoNetwork {
    fn send(&mut self, _: &NetworkRequest) -> impl Future<Output = ConnectorResult<Vec<u8>>> {
        std::future::ready(Err(general_err!("the test device asks no other host")))
    }
}

pub(super) async fn serve(client: TcpStream, served: Rc<Served>) {
    let _ended: Result<(), Ended> = Box::pin(session(client, &served)).await;
    // The test may have stopped listening; the device has nobody else to tell.
    let _told = served.seen.send(Seen::Ended).await;
}

async fn session(client: TcpStream, served: &Served) -> Result<(), Ended> {
    let (width, height) = served.setup.size;
    let (security, account) = match served.setup.offered {
        Offered::Tls => (SecurityProtocol::SSL, None),
        Offered::Nla { username, password } => (
            SecurityProtocol::HYBRID | SecurityProtocol::HYBRID_EX,
            Some(Credentials {
                username: username.to_owned(),
                password: password.to_owned(),
                domain: None,
            }),
        ),
    };
    let size = DesktopSize { width, height };
    let mut acceptor = Acceptor::new(security, size, capabilities(size), account);
    if served.clipboard {
        acceptor.attach_static_channel(clipboard::channel());
    } else {
        acceptor.attach_static_channel(ClipboardChannel);
    }
    let plain = negotiated(client, &mut acceptor).await?;
    let stream = TlsAcceptor::from(Arc::clone(&served.tls))
        .accept(plain)
        .await?;
    acceptor.mark_security_upgrade_as_done();
    let mut framed = Framed::new(stream);
    let name = ServerName::new("anima-test-device");
    let key = served.public_key.clone();
    accept_credssp(&mut framed, &mut acceptor, &mut NoNetwork, name, key, None).await?;
    let (framed, result) = accept_finalize(framed, &mut acceptor).await?;
    if let Some(account) = &result.credentials {
        let sign_in = Seen::SignIn {
            username: account.username.clone(),
            password: account.password.clone(),
            domain: account.domain.clone(),
        };
        served.seen.send(sign_in).await?;
    }
    active(framed, acceptor, result, served).await
}

/// A refusal is sent before the acceptor's error ends the connection, so the client learns why.
async fn negotiated(client: TcpStream, acceptor: &mut Acceptor) -> Result<TcpStream, Ended> {
    let mut framed = TokioFramed::new(client);
    let mut buf = WriteBuf::new();
    while acceptor.reached_security_upgrade().is_none() {
        buf.clear();
        let step = single_sequence_step_read(&mut framed, acceptor, &mut buf).await;
        if buf.filled_len() > 0 {
            framed.write_all(buf.filled()).await?;
        }
        step?;
    }
    Ok(framed.into_inner_no_leftover())
}

async fn active(
    mut framed: Framed,
    mut acceptor: Acceptor,
    mut result: AcceptorResult,
    served: &Served,
) -> Result<(), Ended> {
    let (tell, mut told) = mpsc::channel(8);
    served.active.send_replace(Some(tell.clone()));
    let mut clipboard = Clipboard::default();
    framed.write_all(&Clipboard::open(&mut result)?).await?;
    let ended = loop {
        for frame in std::mem::take(&mut result.input_events) {
            note(Heard::input(&frame), served).await?;
        }
        let tell = tokio::select! {
            pdu = framed.read_pdu() => match pdu {
                Ok((action, frame)) => {
                    let heard = match action {
                        Action::FastPath => Heard::input(&frame),
                        // Slow-path PDUs and the other channels are of no use to the device.
                        Action::X224 => clipboard.hear(&frame, &mut result)?,
                    };
                    framed.write_all(&note(heard, served).await?).await?;
                    continue;
                }
                Err(error) => break Err(error.into()),
            },
            tell = told.recv() => tell,
        };
        match tell {
            Some(Tell::Close) | None => break Ok(()),
            Some(tell) => {
                (framed, acceptor, result) = obey(tell, framed, acceptor, result).await?;
            }
        }
    };
    forget(&tell, served);
    ended
}

/// Does what the test asks, and gives the session back.
async fn obey(
    tell: Tell,
    mut framed: Framed,
    mut acceptor: Acceptor,
    mut result: AcceptorResult,
) -> Result<(Framed, Acceptor, AcceptorResult), Ended> {
    match tell {
        Tell::Show(updates) => framed.write_all(&updates).await?,
        Tell::OfferText => framed.write_all(&Clipboard::offer(&mut result)?).await?,
        Tell::Resize {
            width,
            height,
            clipboard_reply: with_reply,
        } => {
            framed.write_all(&deactivate_all(&result)).await?;
            if with_reply {
                framed.write_all(&clipboard_reply(&result)).await?;
            }
            let size = DesktopSize { width, height };
            // The channels keep their IDs across the new exchange.
            acceptor = Acceptor::new_deactivation_reactivation(
                acceptor,
                std::mem::take(&mut result.static_channels),
                size,
            )?;
            (framed, result) = accept_finalize(framed, &mut acceptor).await?;
        }
        Tell::Close => {}
    }
    Ok((framed, acceptor, result))
}

/// The session of `tell` is over; a newer one stays active.
fn forget(tell: &mpsc::Sender<Tell>, served: &Served) {
    served.active.send_if_modified(|now| {
        let ours = now.as_ref().is_some_and(|active| active.same_channel(tell));
        if ours {
            *now = None;
        }
        ours
    });
}

/// Tells the test what the client sent, and gives what the device sends back.
async fn note(Heard { answer, seen }: Heard, served: &Served) -> Result<Vec<u8>, Ended> {
    for seen in seen {
        served.seen.send(seen).await?;
    }
    Ok(answer)
}
