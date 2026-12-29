//! The hardware address of a device's network card, the target of Wake-on-LAN (RA-031), and
//! where it came from (RA-075).

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::{fmt, str::FromStr};

/// `Debug` hides the address, so a `?mac` in a log line shows none (LOG-007).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MacAddress([u8; 6]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MacAddressError {
    #[error("a hardware address is six pairs of hex digits, such as aa:bb:cc:dd:ee:ff")]
    Malformed,
    #[error("the all-zero address is not a network card")]
    AllZero,
    #[error("a group address (multicast or broadcast) is not one network card")]
    Group,
}

/// Where the MAC address of a device came from (RA-075).
#[derive(Clone, Copy, Debug, PartialEq, Eq, async_graphql::Enum)]
pub enum MacAddressSource {
    /// The operator typed it (RA-031).
    Typed,
    /// The hub took it from the network interfaces that the daemon of the device reported.
    Reported,
}

impl MacAddressSource {
    /// The source of `mac`, which the hub marked as `reported` when it filled it; `None` with no address.
    #[must_use]
    pub const fn of(mac: Option<MacAddress>, reported: bool) -> Option<Self> {
        match (mac, reported) {
            (None, _) => None,
            (Some(_), true) => Some(Self::Reported),
            (Some(_), false) => Some(Self::Typed),
        }
    }
}

impl MacAddress {
    #[must_use]
    pub const fn octets(self) -> [u8; 6] {
        self.0
    }
}

impl FromStr for MacAddress {
    type Err = MacAddressError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let separator = if text.contains(':') { ':' } else { '-' };
        let mut octets = [0_u8; 6];
        let mut pairs = text.split(separator);
        for octet in &mut octets {
            let pair = pairs.next().ok_or(MacAddressError::Malformed)?;
            if pair.len() != 2 || !pair.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(MacAddressError::Malformed);
            }
            *octet = u8::from_str_radix(pair, 16).map_err(|_| MacAddressError::Malformed)?;
        }
        if pairs.next().is_some() {
            return Err(MacAddressError::Malformed);
        }
        if octets == [0; 6] {
            return Err(MacAddressError::AllZero);
        }
        if octets[0] & 1 == 1 {
            return Err(MacAddressError::Group);
        }
        Ok(Self(octets))
    }
}

impl fmt::Debug for MacAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MacAddress(..)")
    }
}

impl fmt::Display for MacAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, octet) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str(":")?;
            }
            write!(f, "{octet:02x}")?;
        }
        Ok(())
    }
}
