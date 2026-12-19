//! The `networkInterfaces` of a batch (K8 Section 4; RA-075, TRL-004). `Debug` hides each MAC
//! address (LOG-007).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::readings::network::{
    InterfaceKind, Ipv4Network, MAX_ADDRESSES, MAX_INTERFACES, NetworkInterface, hardware_address,
    hardware_text,
};
use crate::wire::RefusalCode;

/// One interface as a batch spells it: `{ "kind": "wired", "mac": "3c:22:fb:aa:bb:cc",
/// "ipv4": ["192.168.1.20/24"], "defaultRoute": true }`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchInterface {
    pub kind: BatchInterfaceKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ipv4: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub default_route: bool,
}

/// A kind this hub does not know reads as `virtual`, which the hub never wakes through or takes
/// a MAC address from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BatchInterfaceKind {
    Wired,
    Wireless,
    #[serde(other)]
    Virtual,
}

impl fmt::Debug for BatchInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BatchInterface")
            .field("kind", &self.kind)
            .field("mac", &self.mac.as_ref().map(|_| ".."))
            .field("ipv4", &self.ipv4)
            .field("default_route", &self.default_route)
            .finish()
    }
}

impl From<&NetworkInterface> for BatchInterface {
    fn from(interface: &NetworkInterface) -> Self {
        Self {
            kind: match interface.kind {
                InterfaceKind::Wired => BatchInterfaceKind::Wired,
                InterfaceKind::Wireless => BatchInterfaceKind::Wireless,
                InterfaceKind::Virtual => BatchInterfaceKind::Virtual,
            },
            mac: interface.mac.map(hardware_text),
            ipv4: interface.ipv4.iter().map(ToString::to_string).collect(),
            default_route: interface.default_route,
        }
    }
}

impl BatchInterface {
    /// The interface, when it keeps K8 Section 4: a MAC address of six lower-case pairs that is
    /// one card's and not randomized, and at most [`MAX_ADDRESSES`] addresses written
    /// `a.b.c.d/prefix`.
    fn accepted(&self) -> Option<NetworkInterface> {
        let mac = match &self.mac {
            Some(text) if text.bytes().any(|byte| byte.is_ascii_uppercase()) => return None,
            Some(text) => Some(hardware_address(text)?),
            None => None,
        };
        if self.ipv4.len() > MAX_ADDRESSES {
            return None;
        }
        let ipv4 = self
            .ipv4
            .iter()
            .map(|text| written(text))
            .collect::<Option<Vec<_>>>()?;
        Some(NetworkInterface {
            kind: match self.kind {
                BatchInterfaceKind::Wired => InterfaceKind::Wired,
                BatchInterfaceKind::Wireless => InterfaceKind::Wireless,
                BatchInterfaceKind::Virtual => InterfaceKind::Virtual,
            },
            mac,
            ipv4,
            default_route: self.default_route,
        })
    }
}

/// An address as a report writes it, and no other spelling of it.
fn written(text: &str) -> Option<Ipv4Network> {
    let network: Ipv4Network = text.parse().ok()?;
    (network.to_string() == text).then_some(network)
}

/// The interfaces of the member; `None` when the batch has none, so the hub keeps the report it
/// has.
///
/// # Errors
/// `Malformed` when the member breaks a rule of K8 Section 4.
pub(in crate::wire) fn accepted_interfaces(
    sent: Option<&[BatchInterface]>,
) -> Result<Option<Vec<NetworkInterface>>, RefusalCode> {
    let Some(sent) = sent else {
        return Ok(None);
    };
    if sent.len() > MAX_INTERFACES {
        return Err(RefusalCode::Malformed);
    }
    sent.iter()
        .map(BatchInterface::accepted)
        .collect::<Option<Vec<_>>>()
        .map(Some)
        .ok_or(RefusalCode::Malformed)
}
