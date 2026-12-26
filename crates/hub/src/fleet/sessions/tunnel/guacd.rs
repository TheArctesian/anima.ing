//! The hub's connection to guacd up to `ready` (K4 Section 3, GW-010).

use guac_protocol::ConnectParams;
use session_relay::{Connected, Desktop, Fault, handshake};
use tokio::{net::TcpStream, time::timeout};

use super::{opening::NotOpened, route::Timing};

pub(super) async fn connect(
    address: &str,
    desktop: Desktop,
    params: ConnectParams,
    timing: Timing,
) -> Result<Connected<TcpStream>, NotOpened> {
    let stream = timeout(timing.connect, TcpStream::connect(address))
        .await
        .map_err(|_| NotOpened::Unreachable)?
        .map_err(|_| NotOpened::Unreachable)?;
    // Keystrokes and screen updates are small; Nagle would hold them back.
    stream
        .set_nodelay(true)
        .map_err(|_| NotOpened::Unreachable)?;
    timeout(timing.handshake, handshake(stream, desktop, params))
        .await
        .map_err(|_| NotOpened::HandshakeTimeout)?
        .map_err(|fault| match fault {
            Fault::Closed => NotOpened::GatewayClosed,
            Fault::Refused { status } => NotOpened::Refused { status },
            Fault::Broken => NotOpened::Broken,
            Fault::Garbled(source) => NotOpened::Garbled(source),
        })
}
