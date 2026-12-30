//! The address of an old server: only in the own network, and one address for the whole use.
use std::{
    io,
    net::{IpAddr, SocketAddr, ToSocketAddrs as _},
};

use crate::{Error, Result};

/// The port of SMB.
pub const PORT: u16 = 445;
const NAME_BYTES: usize = 253;

/// Whether only machines of the own network have this address. This server itself and the
/// addresses of a private link are not among them.
#[must_use]
pub fn is_private(address: IpAddr) -> bool {
    match address.to_canonical() {
        IpAddr::V4(address) => address.is_private() || address.is_link_local(),
        IpAddr::V6(address) => address.is_unique_local() || address.is_unicast_link_local(),
    }
}

/// Ask the system once for the addresses of `typed`, and choose the one to use from now on. A
/// second question could give another answer.
///
/// # Errors
/// The name has no address, or only public ones.
pub fn pin(
    typed: &str,
    resolve: impl FnOnce(&str) -> io::Result<Vec<SocketAddr>>,
) -> Result<SocketAddr> {
    let name = typed.trim();
    let name = name
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(name);
    let allowed = |letter: char| letter.is_alphanumeric() || ".-_:%".contains(letter);
    if name.is_empty() || name.len() > NAME_BYTES || !name.chars().all(allowed) {
        return Err(Error::BadRequest("This is not the address of a server."));
    }
    let found = resolve(name).map_err(|_| Error::NoAnswer)?;
    if found.is_empty() {
        return Err(Error::NoAnswer);
    }
    // A server at home often has a public address too. That one is never used.
    let mut private: Vec<_> = found
        .into_iter()
        .filter(|address| is_private(address.ip()))
        .collect();
    private.sort_by_key(SocketAddr::is_ipv6);
    let first = private.first().copied().ok_or(Error::NotPrivate)?;
    Ok(match first {
        SocketAddr::V6(six) if six.ip().to_ipv4_mapped().is_some() => {
            SocketAddr::new(first.ip().to_canonical(), first.port())
        }
        other => other,
    })
}

/// # Errors
/// The system cannot find the name.
pub fn resolve(name: &str) -> io::Result<Vec<SocketAddr>> {
    Ok((name, PORT).to_socket_addrs()?.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinned(found: &[&str]) -> Result<String> {
        let found = found.iter().map(|text| text.parse().unwrap()).collect();
        pin("nas.local", |_| Ok(found)).map(|address| address.to_string())
    }

    #[test]
    fn only_the_own_network_is_private() {
        for private in [
            "10.1.2.3",
            "172.16.0.1",
            "172.31.255.1",
            "192.168.1.2",
            "169.254.7.7",
            "fd00::1",
            "fe80::1",
            "::ffff:192.168.1.2",
        ] {
            assert!(is_private(private.parse().unwrap()), "{private}");
        }
        for public in [
            "8.8.8.8",
            "172.32.0.1",
            "100.64.0.1",
            "127.0.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "224.0.0.1",
            "::1",
            "::",
            "2001:db8::1",
            "::ffff:8.8.8.8",
            "64:ff9b::a00:1",
        ] {
            assert!(!is_private(public.parse().unwrap()), "{public}");
        }
    }

    #[test]
    fn a_public_address_is_never_used() {
        assert_eq!(pinned(&["8.8.8.8:445"]), Err(Error::NotPrivate));
        let both = pinned(&["[2001:db8::1]:445", "[fe80::1%3]:445", "192.168.1.2:445"]);
        assert_eq!(both.unwrap(), "192.168.1.2:445");
        assert_eq!(pinned(&["[fe80::1%3]:445"]).unwrap(), "[fe80::1%3]:445");
        assert_eq!(pinned(&["[::ffff:10.0.0.1]:445"]).unwrap(), "10.0.0.1:445");
    }

    #[test]
    fn a_wrong_address_is_refused_before_a_question() {
        for bad in ["", "smb://nas", "nas/share", "a b", "nas\\x"] {
            let answer = pin(bad, |_| panic!("asked for {bad:?}"));
            assert_eq!(answer.unwrap_err().code(), "bad_request");
        }
        assert_eq!(
            pin("[fe80::1%eth0]", |name| {
                assert_eq!(name, "fe80::1%eth0");
                Ok(vec![])
            }),
            Err(Error::NoAnswer)
        );
    }
}
