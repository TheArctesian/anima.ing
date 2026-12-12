use std::net::Ipv4Addr;

use hickory_resolver::proto::rr::{Record, rdata::A};
use tokio::net::TcpListener;

use super::{
    Budget, Message, MessageType, Name, OpCode, Query, RData, RecordType, ask, internal_name,
    parse, within,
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
    let observe = ask(endpoint, &name, RecordType::A, &mut budget);
    let (answer, ()) = tokio::time::timeout(std::time::Duration::from_secs(2), async {
        tokio::join!(observe, exchange)
    })
    .await
    .unwrap();
    assert_eq!(answer.unwrap().answers.len(), 1);
    assert_eq!(budget.answers, 1);
    assert!(udp.try_recv(&mut [0; 512]).is_err());
}
