//! Exact DNS proof through one operator-approved recursive endpoint (H111).
//! Neither the records nor transport errors leave this module.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use hickory_resolver::proto::{
    op::{Message, MessageType, OpCode, Query, ResponseCode},
    rr::{DNSClass, Name, RData, Record, RecordType},
};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::{TcpStream, UdpSocket},
};

use super::{
    Settings,
    names::RouteName,
    proof::{LookupFailed, ProofRule, Read, record_name, record_value},
};
use crate::{config::Config, fleet::targets::public_unicast};

const MAX_ANSWERS: usize = 64;
const MAX_BYTES: usize = 16 * 1024;
const DNS_PORT: u16 = 53;

pub(in crate::work) struct Check {
    pub namespace: RouteName,
    pub resolver: IpAddr,
    pub rule: ProofRule,
    question: Name,
}

impl Check {
    /// Local policy validation, with no DNS lookup.
    pub(in crate::work) fn allowed(
        config: &Config,
        settings: &Settings,
        name: &RouteName,
    ) -> Option<Self> {
        let supplied = config.routes.check_dns.as_ref()?;
        if !cfg!(unix)
            || settings.names.hub.is_empty()
            || !public_unicast(supplied.resolver)
            || supplied.resolver != supplied.resolver.to_canonical()
        {
            return None;
        }
        let namespace = RouteName::parse(&supplied.namespace, &settings.names).ok()?;
        let current = RouteName::parse(name.as_str(), &settings.names).ok()?;
        if current != *name
            || !within(name.as_str(), namespace.as_str())
            || internal_name(namespace.as_str())
        {
            return None;
        }
        let owner = match &settings.proof {
            ProofRule::Address(ip) if *ip == ip.to_canonical() && public_unicast(*ip) => {
                name.as_str().to_owned()
            }
            ProofRule::Address(_) => return None,
            ProofRule::Token { .. } => record_name(name),
        };
        // Name::from_ascii validates DNS wire length and retains the absolute root label.
        let question = Name::from_ascii(format!("{owner}.")).ok()?;
        Some(Self {
            namespace,
            resolver: supplied.resolver,
            rule: settings.proof.clone(),
            question,
        })
    }

    /// The caller places one shared wall-clock deadline around the entire observation.
    pub(in crate::work) async fn read(
        &self,
        token: &str,
        active: &(impl Fn() -> bool + Sync),
    ) -> Read {
        match self.observe(token, active).await {
            Ok(true) => Read::Holds,
            Ok(false) => Read::DoesNotHold,
            Err(LookupFailed) => Read::Failed,
        }
    }

    async fn observe(
        &self,
        token: &str,
        active: &(impl Fn() -> bool + Sync),
    ) -> Result<bool, LookupFailed> {
        let endpoint = SocketAddr::new(self.resolver, DNS_PORT);
        let mut budget = Budget::default();
        match &self.rule {
            ProofRule::Token { hub } => {
                let answer = ask(
                    endpoint,
                    &self.question,
                    RecordType::TXT,
                    &mut budget,
                    active,
                )
                .await?;
                let expected = record_value(hub, token);
                Ok(answer.answers.iter().any(|record| {
                    let RData::TXT(value) = &record.data else {
                        return false;
                    };
                    value
                        .txt_data
                        .iter()
                        .flatten()
                        .copied()
                        .eq(expected.bytes())
                }))
            }
            ProofRule::Address(expected) => {
                let ipv4 =
                    ask(endpoint, &self.question, RecordType::A, &mut budget, active).await?;
                let ipv6 = ask(
                    endpoint,
                    &self.question,
                    RecordType::AAAA,
                    &mut budget,
                    active,
                )
                .await?;
                if [ipv4.metadata.response_code, ipv6.metadata.response_code]
                    .contains(&ResponseCode::NXDomain)
                {
                    return Ok(false);
                }
                let answers = ipv4.answers.iter().chain(&ipv6.answers);
                Ok(budget.answers > 0
                    && answers.map(|record| &record.data).all(|data| match data {
                        RData::A(ip) => IpAddr::V4(ip.0) == *expected,
                        RData::AAAA(ip) => IpAddr::V6(ip.0).to_canonical() == *expected,
                        _ => false,
                    }))
            }
        }
    }
}

fn within(name: &str, scope: &str) -> bool {
    name == scope
        || name
            .strip_suffix(scope)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

fn internal_name(name: &str) -> bool {
    [
        "alt",
        "example",
        "home.arpa",
        "internal",
        "invalid",
        "lan",
        "local",
        "localhost",
        "onion",
        "test",
    ]
    .into_iter()
    .any(|root| within(name, root))
}

#[derive(Default)]
struct Budget {
    wire_bytes: usize,
    decoded_bytes: usize,
    answers: usize,
}

impl Budget {
    fn retain(&mut self, wire_len: usize, answer: &Message) -> Result<(), LookupFailed> {
        self.wire_bytes += wire_len;
        self.answers += answer.answers.len();
        self.decoded_bytes += answer.answers.iter().map(decoded_len).sum::<usize>();
        if self.wire_bytes > MAX_BYTES
            || self.answers > MAX_ANSWERS
            || self.decoded_bytes > MAX_BYTES
        {
            return Err(LookupFailed);
        }
        Ok(())
    }
}

async fn ask(
    endpoint: SocketAddr,
    name: &Name,
    kind: RecordType,
    budget: &mut Budget,
    active: &(impl Fn() -> bool + Sync),
) -> Result<Message, LookupFailed> {
    let mut bytes = [0; 2];
    getrandom::fill(&mut bytes).map_err(|_| LookupFailed)?;
    let query = Query::query(name.clone(), kind);
    let mut packet = Message::new(u16::from_ne_bytes(bytes), MessageType::Query, OpCode::Query);
    packet.metadata.recursion_desired = true;
    packet.add_query(query.clone());
    let request = packet.to_vec().map_err(|_| LookupFailed)?;
    let mut reply = udp(endpoint, &request, active).await?;
    let mut answer = parse(&reply, &packet, &query)?;
    if answer.metadata.truncation {
        reply = tcp(endpoint, &request, active).await?;
        answer = parse(&reply, &packet, &query)?;
    }
    validate_answer(&answer, name, kind)?;
    budget.retain(reply.len(), &answer)?;
    Ok(answer)
}

fn validate_answer(answer: &Message, owner: &Name, kind: RecordType) -> Result<(), LookupFailed> {
    if answer.metadata.truncation
        || !matches!(
            answer.metadata.response_code,
            ResponseCode::NoError | ResponseCode::NXDomain
        )
        || (answer.metadata.response_code == ResponseCode::NXDomain && !answer.answers.is_empty())
        || answer.answers.iter().any(|record| {
            &record.name != owner
                || record.dns_class != DNSClass::IN
                || record.record_type() != kind
        })
    {
        return Err(LookupFailed);
    }
    // An empty recursive reply establishes a negative answer only when an applicable
    // authority supplies the SOA. A referral or missing authority leaves this family unknown.
    if answer.answers.is_empty()
        && !answer.authorities.iter().any(|record| {
            record.dns_class == DNSClass::IN
                && record.record_type() == RecordType::SOA
                && record.name.zone_of(owner)
        })
    {
        return Err(LookupFailed);
    }
    Ok(())
}

fn decoded_len(record: &Record) -> usize {
    let rdata = match &record.data {
        RData::A(_) => 4,
        RData::AAAA(_) => 16,
        RData::TXT(text) => text.txt_data.iter().map(|part| 1 + part.len()).sum(),
        _ => 0,
    };
    // Owner labels (uncompressed), root terminator, type, class, TTL and RDATA length.
    record.name.len() + 1 + 10 + rdata
}

fn parse(reply: &[u8], packet: &Message, query: &Query) -> Result<Message, LookupFailed> {
    let answer = Message::from_vec(reply).map_err(|_| LookupFailed)?;
    if answer.metadata.id != packet.metadata.id
        || answer.metadata.message_type != MessageType::Response
        || answer.metadata.op_code != OpCode::Query
        || !answer.metadata.recursion_available
        || answer.queries.as_slice() != std::slice::from_ref(query)
    {
        return Err(LookupFailed);
    }
    Ok(answer)
}

async fn udp(
    endpoint: SocketAddr,
    request: &[u8],
    active: &(impl Fn() -> bool + Sync),
) -> Result<Vec<u8>, LookupFailed> {
    let any = if endpoint.is_ipv4() {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V6(Ipv6Addr::UNSPECIFIED)
    };
    let socket = UdpSocket::bind((any, 0)).await.map_err(|_| LookupFailed)?;
    socket.connect(endpoint).await.map_err(|_| LookupFailed)?;
    if !active() {
        return Err(LookupFailed);
    }
    let sent = socket.send(request).await.map_err(|_| LookupFailed)?;
    if sent != request.len() {
        return Err(LookupFailed);
    }
    let mut buffer = vec![0; MAX_BYTES + 1];
    let read = socket.recv(&mut buffer).await.map_err(|_| LookupFailed)?;
    if read > MAX_BYTES {
        return Err(LookupFailed);
    }
    buffer.truncate(read);
    Ok(buffer)
}

async fn tcp(
    endpoint: SocketAddr,
    request: &[u8],
    active: &(impl Fn() -> bool + Sync),
) -> Result<Vec<u8>, LookupFailed> {
    if !active() {
        return Err(LookupFailed);
    }
    let mut stream = TcpStream::connect(endpoint)
        .await
        .map_err(|_| LookupFailed)?;
    if !active() {
        return Err(LookupFailed);
    }
    let length = u16::try_from(request.len()).map_err(|_| LookupFailed)?;
    let mut frame = Vec::with_capacity(request.len() + 2);
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(request);
    stream.write_all(&frame).await.map_err(|_| LookupFailed)?;
    let length = usize::from(stream.read_u16().await.map_err(|_| LookupFailed)?);
    if length > MAX_BYTES {
        return Err(LookupFailed);
    }
    let mut reply = vec![0; length];
    stream
        .read_exact(&mut reply)
        .await
        .map_err(|_| LookupFailed)?;
    Ok(reply)
}

#[cfg(test)]
mod tests;
