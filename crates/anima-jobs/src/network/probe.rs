//! The proof that the network rule of the jobs is in force before a job starts (PRO-064): a datagram
//! to an address of each range that a job must not reach must fail with "not permitted", which only
//! the rule of the unit gives. Else the daemon refuses each item with `no_isolation`.

use std::{
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket},
};

/// An address in each range that the unit denies: loopback, the private ranges, link-local, the
/// shared range of carrier networks and of the VPN (100.64.0.0/10), and the IPv6 forms that need
/// no interface.
pub const DENIED: [IpAddr; 8] = [
    IpAddr::V4(Ipv4Addr::LOCALHOST),
    IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)),
    IpAddr::V4(Ipv4Addr::new(172, 16, 0, 1)),
    IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1)),
    IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254)),
    IpAddr::V4(Ipv4Addr::new(100, 64, 0, 1)),
    IpAddr::V6(Ipv6Addr::LOCALHOST),
    IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 1)),
];

/// The discard port: nothing answers, and a datagram that the rule lets through is lost.
const DISCARD: u16 = 9;

/// True when the rule refuses the datagram. A machine with no IPv6 cannot reach an IPv6 address
/// at all, which holds as well.
fn denied(address: IpAddr) -> bool {
    let local: SocketAddr = match address {
        IpAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
        IpAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
    };
    let socket = match UdpSocket::bind(local) {
        Ok(socket) => socket,
        Err(error) => return address.is_ipv6() && no_ipv6(&error),
    };
    match socket.send_to(&[0], (address, DISCARD)) {
        Ok(_) => false,
        Err(error) => {
            error.kind() == io::ErrorKind::PermissionDenied
                || (address.is_ipv6() && no_ipv6(&error))
        }
    }
}

fn no_ipv6(error: &io::Error) -> bool {
    use rustix::io::Errno;
    Errno::from_io_error(error).is_some_and(|errno| {
        [Errno::AFNOSUPPORT, Errno::NETUNREACH, Errno::ADDRNOTAVAIL].contains(&errno)
    })
}

/// Whether each range and each address of the hub is denied.
#[must_use]
pub fn holds(hub: &[IpAddr]) -> bool {
    DENIED.iter().chain(hub).all(|address| denied(*address))
}
