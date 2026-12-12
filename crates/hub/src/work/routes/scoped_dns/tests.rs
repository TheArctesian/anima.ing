use std::{
    net::Ipv4Addr,
    sync::atomic::{AtomicBool, Ordering},
};

use hickory_resolver::proto::rr::{
    Record,
    rdata::{A, SOA, TXT},
};
use tokio::net::TcpListener;

use super::{
    Budget, Message, MessageType, Name, OpCode, Query, RData, RecordType, ask, internal_name,
    parse, validate_answer, within,
};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

#[test]
fn h111_dns_scope_matches_whole_labels_and_excludes_reserved_names() {
    assert!(within("photos.apps.example.net", "apps.example.net"));
    assert!(within("apps.example.net", "apps.example.net"));
    assert!(!within("privateapps.example.net", "apps.example.net"));
    assert!(!within("apps.example.net.evil.net", "apps.example.net"));
    assert!(internal_name("work.home.arpa"));
    assert!(internal_name("example.local"));
    assert!(!internal_name("photos.apps.example.net"));
}

fn reply(request: &Message) -> Message {
    let mut response = Message::response(request.metadata.id, OpCode::Query);
    response.metadata.recursion_available = true;
    response.add_queries(request.queries.iter().cloned());
    response
}

#[test]
fn h111_ignores_answers_to_a_different_question_or_endpoint_policy() {
    let name = Name::from_ascii("photos.apps.example.net.").unwrap();
    let query = Query::query(name, RecordType::AAAA);
    let mut packet = Message::new(16, MessageType::Query, OpCode::Query);
    packet.add_query(query.clone());
    let mut valid = reply(&packet);
    assert!(parse(&valid.to_vec().unwrap(), &packet, &query).is_ok());
    valid.metadata.recursion_available = false;
    assert!(parse(&valid.to_vec().unwrap(), &packet, &query).is_err());
    valid.metadata.recursion_available = true;
    valid.queries[0] = Query::query(query.name().clone(), RecordType::A);
    assert!(parse(&valid.to_vec().unwrap(), &packet, &query).is_err());
}

#[tokio::test]
async fn h111_asks_one_absolute_question_and_falls_back_only_to_the_same_endpoint() {
    let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let endpoint = tcp.local_addr().unwrap();
    let udp = tokio::net::UdpSocket::bind(endpoint).await.unwrap();
    let name = Name::from_ascii("photos.apps.example.net.").unwrap();
    let exchange = async {
        let mut bytes = [0; 512];
        let (length, peer) = udp.recv_from(&mut bytes).await.unwrap();
        let question = Message::from_vec(&bytes[..length]).unwrap();
        assert_eq!(
            question.queries,
            [Query::query(name.clone(), RecordType::A)]
        );
        assert!(question.queries[0].name().is_fqdn());
        let mut truncated = reply(&question);
        truncated.metadata.truncation = true;
        udp.send_to(&truncated.to_vec().unwrap(), peer)
            .await
            .unwrap();
        let (mut connection, _) = tcp.accept().await.unwrap();
        let length = usize::from(connection.read_u16().await.unwrap());
        let mut over_tcp = vec![0; length];
        connection.read_exact(&mut over_tcp).await.unwrap();
        assert_eq!(over_tcp, bytes[..length]);
        let mut exact = reply(&question);
        exact.add_answer(Record::from_rdata(
            name.clone(),
            60,
            RData::A(A(Ipv4Addr::new(203, 0, 113, 1))),
        ));
        let encoded = exact.to_vec().unwrap();
        connection
            .write_u16(u16::try_from(encoded.len()).unwrap())
            .await
            .unwrap();
        connection.write_all(&encoded).await.unwrap();
    };
    let mut budget = Budget::default();
    let observe = ask(endpoint, (&name, RecordType::A), &mut budget, &|| true);
    let (answer, ()) = tokio::time::timeout(std::time::Duration::from_secs(2), async {
        tokio::join!(observe, exchange)
    })
    .await
    .unwrap();
    assert_eq!(answer.unwrap().answers.len(), 1);
    assert_eq!(budget.answers, 1);
    assert!(udp.try_recv_from(&mut [0; 512]).is_err());
}

#[test]
fn h111_a_negative_family_requires_an_applicable_soa() {
    let name = Name::from_ascii("photos.apps.example.net.").unwrap();
    let packet = Message::new(16, MessageType::Query, OpCode::Query);
    let mut empty = reply(&packet);
    assert!(validate_answer(&empty, &name, RecordType::AAAA).is_err());
    let zone = Name::from_ascii("apps.example.net.").unwrap();
    let other = Name::from_ascii("other.example.net.").unwrap();
    let soa = RData::SOA(SOA::new(zone.clone(), zone.clone(), 1, 300, 300, 3000, 60));
    empty.add_authority(Record::from_rdata(other, 60, soa.clone()));
    assert!(validate_answer(&empty, &name, RecordType::AAAA).is_err());
    empty.add_authority(Record::from_rdata(zone, 60, soa));
    assert!(validate_answer(&empty, &name, RecordType::AAAA).is_ok());
}

#[test]
fn h111_a_small_wire_reply_can_still_exceed_the_decoded_answer_budget() {
    let label = "a".repeat(60);
    let name = Name::from_ascii(format!("{label}.{label}.{label}.apps.example.net.")).unwrap();
    let request = Message::new(16, MessageType::Query, OpCode::Query);
    let mut answer = reply(&request);
    for _ in 0..64 {
        answer.add_answer(Record::from_rdata(
            name.clone(),
            60,
            RData::TXT(TXT::new(vec!["x".repeat(120)])),
        ));
    }
    let wire = answer.to_vec().unwrap();
    let rebuilt = Message::from_vec(&wire).unwrap();
    assert!(wire.len() < super::MAX_BYTES);
    assert_eq!(rebuilt.answers.len(), 64);
    assert!(Budget::default().retain(wire.len(), &rebuilt).is_err());
}

#[tokio::test]
async fn h111_a_closed_authorization_window_stops_tcp_fallback() {
    let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let endpoint = tcp.local_addr().unwrap();
    let udp = tokio::net::UdpSocket::bind(endpoint).await.unwrap();
    let name = Name::from_ascii("photos.apps.example.net.").unwrap();
    let open = AtomicBool::new(true);
    let responder = async {
        let mut bytes = [0; 512];
        let (length, peer) = udp.recv_from(&mut bytes).await.unwrap();
        let mut truncated = reply(&Message::from_vec(&bytes[..length]).unwrap());
        truncated.metadata.truncation = true;
        open.store(false, Ordering::SeqCst);
        udp.send_to(&truncated.to_vec().unwrap(), peer)
            .await
            .unwrap();
    };
    let mut budget = Budget::default();
    let active = || open.load(Ordering::SeqCst);
    let observe = ask(endpoint, (&name, RecordType::A), &mut budget, &active);
    let (answer, ()) = tokio::time::timeout(std::time::Duration::from_secs(2), async {
        tokio::join!(observe, responder)
    })
    .await
    .unwrap();
    assert!(answer.is_err());
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(25), tcp.accept())
            .await
            .is_err()
    );
}
