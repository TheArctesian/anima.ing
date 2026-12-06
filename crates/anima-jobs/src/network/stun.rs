//! The public address of the router of the computer, from one STUN binding request (RFC 5389) to a
//! public server (R-NEW-jobspublic). The answer only adds an address to the rule.

use std::{
    net::{IpAddr, Ipv4Addr},
    time::Duration,
};

use tokio::net::UdpSocket;

/// The public STUN servers, asked in this order until one answers.
pub const SERVERS: [&str; 2] = ["stun.cloudflare.com:3478", "stun.l.google.com:19302"];

/// The longest wait for the answer of one server.
const ANSWER_WAIT: Duration = Duration::from_secs(3);

const MAGIC: u32 = 0x2112_A442;
const BINDING_REQUEST: u16 = 0x0001;
const BINDING_SUCCESS: u16 = 0x0101;
const XOR_MAPPED_ADDRESS: u16 = 0x0020;
const FAMILY_V4: u8 = 0x01;
const HEADER: usize = 20;

/// A binding request with no attribute.
#[must_use]
pub fn request(transaction: [u8; 12]) -> [u8; HEADER] {
    let mut bytes = [0; HEADER];
    bytes[0..2].copy_from_slice(&BINDING_REQUEST.to_be_bytes());
    bytes[4..8].copy_from_slice(&MAGIC.to_be_bytes());
    bytes[8..20].copy_from_slice(&transaction);
    bytes
}

/// The IPv4 address of the XOR-MAPPED-ADDRESS of a binding success to `transaction`; `None` for
/// each other answer.
#[must_use]
pub fn mapped(answer: &[u8], transaction: [u8; 12]) -> Option<IpAddr> {
    let header = answer.get(..HEADER)?;
    let length = usize::from(u16::from_be_bytes([header[2], header[3]]));
    let holds = u16::from_be_bytes([header[0], header[1]]) == BINDING_SUCCESS
        && header[4..8] == MAGIC.to_be_bytes()
        && header[8..20] == transaction;
    if !holds {
        return None;
    }
    let mut attributes = answer.get(HEADER..HEADER + length)?;
    while attributes.len() >= 4 {
        let kind = u16::from_be_bytes([attributes[0], attributes[1]]);
        let size = usize::from(u16::from_be_bytes([attributes[2], attributes[3]]));
        let value = attributes.get(4..4 + size)?;
        if kind == XOR_MAPPED_ADDRESS && size == 8 && value[1] == FAMILY_V4 {
            let bits = u32::from_be_bytes([value[4], value[5], value[6], value[7]]) ^ MAGIC;
            return Some(IpAddr::V4(Ipv4Addr::from_bits(bits)));
        }
        attributes = attributes
            .get(4 + size.next_multiple_of(4)..)
            .unwrap_or_default();
    }
    None
}

/// The public IPv4 address of the router as each server that answers sees it, once each; empty
/// when no server answers. A server that gives a wrong address cannot take an address out of the
/// rule, since the rule denies the answer of each server.
pub async fn router() -> Vec<IpAddr> {
    let (first, second) = tokio::join!(ask(SERVERS[0]), ask(SERVERS[1]));
    let mut found: Vec<IpAddr> = first.into_iter().chain(second).collect();
    found.dedup();
    found
}

async fn ask(server: &str) -> Option<IpAddr> {
    let transaction = transaction();
    let exchange = async {
        let target = tokio::net::lookup_host(server)
            .await
            .ok()?
            .find(std::net::SocketAddr::is_ipv4)?;
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await.ok()?;
        socket.send_to(&request(transaction), target).await.ok()?;
        let mut answer = [0; 512];
        loop {
            let (size, from) = socket.recv_from(&mut answer).await.ok()?;
            if from == target
                && let Some(address) = mapped(&answer[..size], transaction)
            {
                return Some(address);
            }
        }
    };
    tokio::time::timeout(ANSWER_WAIT, exchange).await.ok()?
}

/// The random part of a version 7 UUID: the request only needs an ID that no other has.
fn transaction() -> [u8; 12] {
    let bytes = uuid::Uuid::now_v7().into_bytes();
    let mut transaction = [0; 12];
    transaction.copy_from_slice(&bytes[4..16]);
    transaction
}
