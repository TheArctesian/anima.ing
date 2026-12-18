//! Send unsolicited mDNS answers only. No query listener, hostname, address
//! records or application endpoint. A missed goodbye ages out in 15 seconds.
use socket2::{Domain, Socket, Type};
use std::{
    io,
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    time::Duration,
};
use tokio::{
    sync::oneshot,
    time::{Instant, sleep_until},
};

const GROUP: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(224, 0, 0, 251), 5353);
const SERVICE: &[u8] = b"\x0a_anima-map\x04_udp\x05local\0";

pub(super) fn packet(names: &[String; 2], ttl: u32) -> Option<Vec<u8>> {
    // Authoritative response, two shared PTRs, no cache-flush bit.
    let mut wire = vec![0, 0, 0x84, 0, 0, 0, 0, 2, 0, 0, 0, 0];
    for name in names {
        let length = u8::try_from(name.len())
            .ok()
            .filter(|n| (1..=63).contains(n))?;
        wire.extend(SERVICE);
        wire.extend([0, 12, 0, 1]);
        wire.extend(ttl.to_be_bytes());
        // Instance label followed by a pointer to the first owner name.
        wire.extend([0, length + 3, length]);
        wire.extend(name.as_bytes());
        wire.extend([0xc0, 12]);
    }
    Some(wire)
}

pub(super) fn send(bytes: &[u8]) -> io::Result<()> {
    // Bind only for this datagram. Refuse to fall back to an ephemeral
    // source port when the system's mDNS responder disallows sharing.
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, None)?;
    socket.set_reuse_address(true)?;
    #[cfg(target_os = "macos")]
    socket.set_reuse_port(true)?;
    socket.set_multicast_ttl_v4(255)?;
    socket.set_nonblocking(true)?;
    socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 5353).into())?;
    let socket = UdpSocket::from(socket);
    socket.send_to(bytes, GROUP)?;
    Ok(())
}

pub(super) async fn announce(
    names: [String; 2],
    expires: Instant,
    mut closed: oneshot::Receiver<()>,
    mut transmit: impl FnMut(&[u8]) -> io::Result<()>,
) {
    let Some(goodbye) = packet(&names, 0) else {
        return;
    };
    let mut sent = false;
    loop {
        let now = Instant::now();
        if now >= expires || !matches!(closed.try_recv(), Err(oneshot::error::TryRecvError::Empty))
        {
            break;
        }
        let ttl = (expires - now).as_secs().clamp(1, 15);
        let Some(answer) = packet(&names, u32::try_from(ttl).unwrap_or(15)) else {
            break;
        };
        if transmit(&answer).is_err() {
            break;
        }
        sent = true;
        tokio::select! {
            _ = &mut closed => break,
            () = sleep_until(expires.min(now + Duration::from_secs(5))) => {}
        }
    }
    if sent {
        // Best effort on shutdown or loss of the interface. TTL bounds caching.
        let _ = transmit(&goodbye);
    }
}
