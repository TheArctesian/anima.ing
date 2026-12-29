//! Whether the client end of a connection to the hub's loopback port is a socket of the hub's
//! own OS user (SF-457). Linux reads the owner from the kernel's tables of TCP sockets of the
//! hub's network namespace. macOS and Windows keep the loopback check alone: the hub may not
//! use unsafe code, and no dependency of the hub reads the owner of a TCP socket there.

use std::net::SocketAddr;
#[cfg(any(target_os = "linux", test))]
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The tables of TCP sockets that Linux shows. A client with an IPv6 socket that connected to
/// the IPv4 port is in the second, with mapped addresses.
#[cfg(target_os = "linux")]
const TABLES: [&str; 2] = ["/proc/net/tcp", "/proc/net/tcp6"];

/// `TIME_WAIT`: what is left of a closed socket, with no owner.
#[cfg(any(target_os = "linux", test))]
const TIME_WAIT: u8 = 0x06;

/// Whether the socket at `client`, connected to `port`, belongs to the hub's effective user. A
/// socket that is not in the tables, or tables that cannot be read, are not the hub's user.
#[cfg(target_os = "linux")]
pub(super) async fn of_hub_user(client: SocketAddr, port: SocketAddr) -> bool {
    let hub = rustix::process::geteuid().as_raw();
    for table in TABLES {
        let Ok(text) = tokio::fs::read_to_string(table).await else {
            continue;
        };
        if let Some(uid) = owner(&text, client, port) {
            return uid == hub;
        }
    }
    false
}

#[cfg(not(target_os = "linux"))]
#[expect(
    clippy::unused_async,
    reason = "the Linux check reads files; the caller is shared"
)]
pub(super) async fn of_hub_user(_client: SocketAddr, _port: SocketAddr) -> bool {
    true
}

/// One row of `/proc/net/tcp` or `/proc/net/tcp6`.
#[cfg(any(target_os = "linux", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    local: SocketAddr,
    remote: SocketAddr,
    state: u8,
    uid: u32,
}

/// The user ID of the socket in `table` whose local end is `client` and whose remote end is
/// `port`. Mapped IPv6 addresses match their IPv4 form.
#[cfg(any(target_os = "linux", test))]
fn owner(table: &str, client: SocketAddr, port: SocketAddr) -> Option<u32> {
    table
        .lines()
        .filter_map(row)
        .find(|row| {
            row.state != TIME_WAIT
                && canonical(row.local) == canonical(client)
                && canonical(row.remote) == canonical(port)
        })
        .map(|row| row.uid)
}

#[cfg(any(target_os = "linux", test))]
fn canonical(address: SocketAddr) -> SocketAddr {
    SocketAddr::new(address.ip().to_canonical(), address.port())
}

/// A row as the kernel writes it: `sl local remote st queues timer retransmits uid ...`. The
/// heading and a row in another layout are `None`.
#[cfg(any(target_os = "linux", test))]
fn row(line: &str) -> Option<Row> {
    let mut fields = line.split_whitespace().skip(1);
    let local = end(fields.next()?)?;
    let remote = end(fields.next()?)?;
    let state = u8::from_str_radix(fields.next()?, 16).ok()?;
    let uid = fields.nth(3)?.parse().ok()?;
    Some(Row {
        local,
        remote,
        state,
        uid,
    })
}

/// `ADDRESS:PORT` in hexadecimal. The port is in the usual order. The address is in groups of
/// 32 bits, each written as a number of the host's byte order: `0100007F` is 127.0.0.1 on a
/// little-endian host.
#[cfg(any(target_os = "linux", test))]
fn end(text: &str) -> Option<SocketAddr> {
    let (address, port) = text.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let ip = match address.len() {
        8 => IpAddr::V4(Ipv4Addr::from(word(address)?)),
        32 => {
            let mut bytes = [0; 16];
            for (group, chunk) in bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let start = group * 8;
                *chunk = word(address.get(start..start + 8)?)?;
            }
            IpAddr::V6(Ipv6Addr::from(bytes))
        }
        _ => return None,
    };
    Some(SocketAddr::new(ip, port))
}

/// Eight hexadecimal digits as the four bytes that the host stored.
#[cfg(any(target_os = "linux", test))]
fn word(text: &str) -> Option<[u8; 4]> {
    u32::from_str_radix(text, 16).ok().map(u32::to_ne_bytes)
}

#[cfg(all(test, target_endian = "little"))]
mod tests {
    use std::net::SocketAddr;

    use super::{Row, owner, row};

    fn at(text: &str) -> SocketAddr {
        text.parse().unwrap()
    }

    /// A table of a hub at 127.0.0.1:8080: the listener, the hub's end of a connection from
    /// port 41394, the client's end of it, and a closed socket of an earlier client.
    const TABLE: &str = "\
  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 41001 1 0000000000000000 100 0 0 10 0
   1: 0100007F:1F90 0100007F:A1B2 01 00000000:00000000 00:00000000 00000000  1000        0 41002 1 0000000000000000 20 4 30 10 -1
   2: 0100007F:A1B2 0100007F:1F90 01 00000000:00000000 00:00000000 00000000  1001        0 41003 1 0000000000000000 20 4 30 10 -1
   3: 0100007F:A1B3 0100007F:1F90 06 00000000:00000000 03:00001770 00000000     0        0 0 3 0000000000000000
";

    #[test]
    fn sf_457_an_ipv4_row_gives_its_two_ends_its_state_and_its_user() {
        let line = TABLE.lines().nth(3).unwrap();
        assert_eq!(
            row(line),
            Some(Row {
                local: at("127.0.0.1:41394"),
                remote: at("127.0.0.1:8080"),
                state: 0x01,
                uid: 1001,
            })
        );
    }

    #[test]
    fn sf_457_an_ipv6_row_has_each_group_of_32_bits_in_little_endian_order() {
        let line = "   4: 0000000000000000FFFF00000100007F:A1B2 0000000000000000FFFF00000100007F:1F90 01 \
                    00000000:00000000 00:00000000 00000000  1000        0 41004 1 0000000000000000 20 4 30 10 -1";
        let parsed = row(line).unwrap();
        assert_eq!(parsed.local, at("[::ffff:127.0.0.1]:41394"));
        assert_eq!(parsed.remote, at("[::ffff:127.0.0.1]:8080"));
        let other = "   5: 494E41FD0000414D0000000007000000:0016 00000000000000000000000001000000:E0A1 01 \
                     00000000:00000000 00:00000000 00000000   501        0 41005 1 0000000000000000 20 4 30 10 -1";
        let parsed = row(other).unwrap();
        assert_eq!(parsed.local, at("[fd41:4e49:4d41::7]:22"));
        assert_eq!(parsed.remote, at("[::1]:57505"));
        assert_eq!(parsed.uid, 501);
    }

    #[test]
    fn sf_457_the_heading_and_a_broken_row_are_no_row() {
        assert_eq!(row(TABLE.lines().next().unwrap()), None);
        for broken in [
            "",
            "   0: 0100007F 0100007F:1F90 01 00000000:00000000 00:00000000 00000000  1000",
            "   0: 0100007G:1F90 0100007F:1F90 01 00000000:00000000 00:00000000 00000000  1000",
            "   0: 0100007F:1F90 0100007F:1F90 01 00000000:00000000 00:00000000 00000000",
            "   0: 00007F:1F90 0100007F:1F90 01 00000000:00000000 00:00000000 00000000  1000",
        ] {
            assert_eq!(row(broken), None, "{broken}");
        }
    }

    #[test]
    fn sf_457_the_owner_is_the_user_of_the_client_end_not_of_the_hub_end() {
        let (client, port) = (at("127.0.0.1:41394"), at("127.0.0.1:8080"));
        assert_eq!(owner(TABLE, client, port), Some(1001));
        assert_eq!(owner(TABLE, port, client), Some(1000), "the hub's own end");
        assert_eq!(owner(TABLE, at("127.0.0.1:41395"), port), None, "closed");
        assert_eq!(owner(TABLE, at("127.0.0.1:41396"), port), None, "not there");
    }

    #[test]
    fn sf_457_a_client_with_an_ipv6_socket_is_found_by_its_ipv4_address() {
        let table = "   0: 0000000000000000FFFF00000100007F:A1B2 0000000000000000FFFF00000100007F:1F90 01 \
                     00000000:00000000 00:00000000 00000000  1002        0 41006 1 0000000000000000 20 4 30 10 -1";
        let owned = owner(table, at("127.0.0.1:41394"), at("127.0.0.1:8080"));
        assert_eq!(owned, Some(1002));
    }
}
